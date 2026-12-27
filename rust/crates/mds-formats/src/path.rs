//! Filesystem lookup for Windows asset names without changing stored paths, and the readers of
//! asset files, which stay inside the [`Access`] in force.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

/// The largest input file, the largest decoded image, and the most `#include`s and text of one
/// effect (a file counts each time it is included) under a restricted [`Access`].
pub const MAX_INPUT: u64 = 512 << 20;
pub const MAX_IMAGE: u64 = 256 << 20;
pub const MAX_INCLUDES: usize = 4096;
pub const MAX_EFFECT: usize = 16 << 20;

/// What reading for an asset may touch: everything (the default, for what a person or a script
/// loads), or the folders an agent was given, within the limits above.
///
/// [`Access::enter`] puts it in force on the thread; the readers of this module ask it. Whoever
/// loads an asset keeps [`Access::current`] with it and enters that again for every later read,
/// so an asset is read under the access it was loaded with, whoever causes the read.
#[derive(Clone, Debug, Default)]
pub struct Access(Option<Arc<Scope>>);

#[derive(Debug)]
struct Scope {
    /// Each folder as given and as the file system resolves it.
    roots: Arc<[(PathBuf, PathBuf)]>,
    refused: Mutex<BTreeSet<Refusal>>,
}

/// A read that did not happen.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Refusal {
    /// The path the asset names, absolute; not where a link leads.
    pub path: PathBuf,
    pub reason: Reason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    /// Outside every folder of the access.
    Outside,
    /// A network path, a device or an alternate stream. Refused by its text: on Windows, asking
    /// about such a path can already open a connection.
    Name,
    /// Larger than [`MAX_INPUT`].
    InputSize,
    /// Decodes to more than [`MAX_IMAGE`].
    ImageSize,
    /// An effect over [`MAX_INCLUDES`] or [`MAX_EFFECT`].
    Includes,
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Reason::Outside | Reason::Name => "outside the folders that may be read",
            _ => "over the limit for assets",
        })
    }
}

/// The error of a refused read holds its reason.
impl std::error::Error for Reason {}

/// Whether the access in force made the read fail, and not the file system.
pub fn is_refusal(error: &io::Error) -> bool {
    error.get_ref().is_some_and(|e| e.is::<Reason>())
}

/// The same grant, not the same folders.
impl PartialEq for Access {
    fn eq(&self, other: &Access) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}

impl Eq for Access {}

thread_local! {
    static IN_FORCE: RefCell<Access> = const { RefCell::new(Access(None)) };
}

impl Access {
    /// Reads inside `roots`, which must exist, and nowhere else.
    pub fn within<P: AsRef<Path>>(roots: impl IntoIterator<Item = P>) -> io::Result<Access> {
        let roots = roots
            .into_iter()
            .map(|r| Ok((std::path::absolute(&r)?, fs::canonicalize(&r)?)))
            .collect::<io::Result<_>>()?;
        Ok(Access::to(roots))
    }

    fn to(roots: Arc<[(PathBuf, PathBuf)]>) -> Access {
        Access(Some(Arc::new(Scope {
            roots,
            refused: Mutex::default(),
        })))
    }

    /// What both this and one for `roots` allow.
    pub fn narrowed<P: AsRef<Path>>(
        &self,
        roots: impl IntoIterator<Item = P>,
    ) -> io::Result<Access> {
        let narrow = Access::within(roots)?;
        let Some(whole) = &self.0 else {
            return Ok(narrow);
        };
        let wanted = narrow.0.iter().flat_map(|scope| scope.roots.iter());
        let both = wanted.flat_map(|wanted| {
            whole.roots.iter().filter_map(move |root| {
                // Of a folder and one inside it, the one inside.
                let inner = wanted.1.starts_with(&root.1).then_some(wanted);
                inner.or_else(|| root.1.starts_with(&wanted.1).then_some(root))
            })
        });
        Ok(Access::to(both.cloned().collect()))
    }

    /// The same folders with a list of refusals of its own, for work beside this one's.
    pub fn apart(&self) -> Access {
        self.0
            .as_ref()
            .map_or_else(Access::default, |scope| Access::to(scope.roots.clone()))
    }

    /// The access in force on this thread.
    pub fn current() -> Access {
        IN_FORCE.with_borrow(Access::clone)
    }

    /// Whether a file of that name is inside, whether it is there or not. For one that is to be
    /// written: nothing is recorded.
    pub fn holds(&self, path: &Path) -> Result<(), Reason> {
        match &self.0 {
            Some(scope) => scope.permit(path).map(drop),
            None => Ok(()),
        }
    }

    /// Runs `f` with this access in force instead of the current one.
    pub fn enter<R>(&self, f: impl FnOnce() -> R) -> R {
        struct Restore(Access);
        impl Drop for Restore {
            fn drop(&mut self) {
                IN_FORCE.set(std::mem::take(&mut self.0));
            }
        }
        let _restore = Restore(IN_FORCE.replace(self.clone()));
        f()
    }

    /// The reads refused since the last call, each path once per reason. Clones share the list.
    pub fn take_refused(&self) -> Vec<Refusal> {
        self.0.as_ref().map_or_else(Vec::new, |s| {
            std::mem::take(&mut *s.refused.lock().unwrap_or_else(PoisonError::into_inner))
                .into_iter()
                .collect()
        })
    }
}

impl Scope {
    /// The file `path` leads to, when it may be read, or why the system does not find it.
    fn permit(&self, path: &Path) -> Result<io::Result<PathBuf>, Reason> {
        let whole = absolute(path);
        let text = path.as_os_str().as_encoded_bytes();
        let network = text.len() > 1 && text[..2].iter().all(|b| b"/\\".contains(b));
        let device = matches!(
            whole.components().next(),
            Some(Component::Prefix(p)) if !matches!(p.kind(), Prefix::Disk(_))
        );
        // The names above a folder that was given are not the asset's, nor is where it is.
        let below = self
            .roots
            .iter()
            .flat_map(|(given, real)| [given, real])
            .find_map(|root| whole.strip_prefix(root).ok());
        if below.is_none() && (network || device)
            || below.unwrap_or(&whole).components().any(reserved)
        {
            return Err(Reason::Name);
        }
        let (place, found) = real_path(&whole);
        match self.roots.iter().any(|(_, root)| place.starts_with(root)) {
            true => Ok(found.map(|()| place)),
            false => Err(Reason::Outside),
        }
    }

    fn refuse(&self, path: &Path, reason: Reason) -> io::Error {
        let mut clean = PathBuf::new();
        for part in absolute(path).components() {
            match part {
                Component::ParentDir => drop(clean.pop()),
                part => clean.push(part),
            }
        }
        self.refused
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(Refusal {
                path: clean,
                reason,
            });
        let kind = match reason {
            Reason::Outside | Reason::Name => io::ErrorKind::PermissionDenied,
            _ => io::ErrorKind::FileTooLarge,
        };
        io::Error::new(kind, reason)
    }

    fn open(&self, path: &Path) -> io::Result<File> {
        let real = self.permit(path).map_err(|r| self.refuse(path, r))??;
        let meta = fs::metadata(&real)?;
        // Opening a pipe would wait for its writer.
        if !meta.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a file"));
        }
        if meta.len() > MAX_INPUT {
            return Err(self.refuse(path, Reason::InputSize));
        }
        File::open(real)
    }
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// A DOS device or an alternate stream. The names are refused on every system, so that an asset
/// is not readable on one and refused on another.
fn reserved(part: Component) -> bool {
    let Component::Normal(name) = part else {
        return false;
    };
    let name = name.to_string_lossy();
    let stem = name.split('.').next().unwrap_or("").trim_end();
    let stem = stem.to_ascii_uppercase();
    let port = |s: &str| {
        let mut digits = s.chars();
        matches!(digits.next(), Some('0'..='9' | '¹' | '²' | '³')) && digits.next().is_none()
    };
    name.contains(':')
        || matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$"
        )
        || ["COM", "LPT"]
            .iter()
            .any(|p| stem.strip_prefix(p).is_some_and(port))
}

/// `path` with its links resolved. Where the system does not find it, the error, and the place
/// with the rest of the name kept: the answer about a path outside does not tell whether the
/// file exists. That place is only a name. After `none/..` it can be a link nobody resolved.
fn real_path(path: &Path) -> (PathBuf, io::Result<()>) {
    let error = match fs::canonicalize(path) {
        Ok(real) => return (real, Ok(())),
        Err(e) => e,
    };
    let mut missing = Vec::new();
    let mut at = path;
    let mut real = loop {
        let (Some(parent), Some(last)) = (at.parent(), at.components().next_back()) else {
            return (path.to_path_buf(), Err(error));
        };
        missing.push(last);
        at = parent;
        if let Ok(real) = fs::canonicalize(at) {
            break real;
        }
    };
    for part in missing.into_iter().rev() {
        match part {
            Component::ParentDir => drop(real.pop()),
            part => real.push(part),
        }
    }
    (real, Err(error))
}

/// [`fs::read`] under the access in force.
pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    let Access(Some(scope)) = Access::current() else {
        return fs::read(path);
    };
    let mut data = Vec::new();
    scope
        .open(path)?
        .take(MAX_INPUT + 1)
        .read_to_end(&mut data)?;
    match data.len() as u64 > MAX_INPUT {
        true => Err(scope.refuse(path, Reason::InputSize)),
        false => Ok(data),
    }
}

/// [`File::open`] under the access in force.
pub fn open(path: &Path) -> io::Result<File> {
    match Access::current().0 {
        Some(scope) => scope.open(path),
        None => File::open(path),
    }
}

/// [`Path::is_file`] for the file an asset names, under the access in force.
pub fn is_file(path: &Path) -> bool {
    let Access(Some(scope)) = Access::current() else {
        return path.is_file();
    };
    match scope.permit(path) {
        Ok(real) => real.is_ok_and(|p| p.is_file()),
        Err(reason) => {
            scope.refuse(path, reason);
            false
        }
    }
}

/// When the file was written, `None` for one the access in force refuses. That is no refusal to
/// report: the file was not asked for.
pub fn modified(path: &Path) -> Option<SystemTime> {
    let real = match Access::current().0 {
        Some(scope) => scope.permit(path).ok()?.ok()?,
        None => path.to_path_buf(),
    };
    fs::metadata(real).and_then(|m| m.modified()).ok()
}

/// `find` with its refusals apart from those of the access in force.
fn apart<T>(scope: &Scope, find: impl FnOnce() -> T) -> (T, Vec<Refusal>) {
    let access = Access::to(scope.roots.clone());
    let found = access.enter(find);
    (found, access.take_refused())
}

/// Looks for a file in several places. The refused ones count only when `find` ends with nothing:
/// a refusal beside a file that was found would tell that the refused one exists.
pub fn search<T>(find: impl FnOnce() -> Option<T>) -> io::Result<T> {
    let missing = io::Error::from(io::ErrorKind::NotFound);
    let Access(Some(scope)) = Access::current() else {
        return find().ok_or(missing);
    };
    let (found, refused) = apart(&scope, find);
    found.ok_or_else(|| {
        let refused = refused.iter();
        refused.fold(missing, |_, r| scope.refuse(&r.path, r.reason))
    })
}

/// `find` without a record of what it is refused, for a path that is read later.
pub fn unrecorded<T>(find: impl FnOnce() -> T) -> T {
    match Access::current().0 {
        Some(scope) => apart(&scope, find).0,
        None => find(),
    }
}

/// Refuses the image of `file` when it decodes to more than [`MAX_IMAGE`] under the access in
/// force. `size` is not asked otherwise; `None` leaves the file to its decoder.
pub fn check_image(file: &Path, size: impl FnOnce() -> Option<u64>) -> io::Result<()> {
    let Access(Some(scope)) = Access::current() else {
        return Ok(());
    };
    match size() {
        Some(n) if n > MAX_IMAGE => Err(scope.refuse(file, Reason::ImageSize)),
        _ => Ok(()),
    }
}

/// Refuses the effect `file` when `includes` or the bytes of its `text` are too many under the
/// access in force.
pub fn check_effect(file: &Path, includes: usize, text: usize) -> io::Result<()> {
    match Access::current().0 {
        Some(scope) if includes > MAX_INCLUDES || text > MAX_EFFECT => {
            Err(scope.refuse(file, Reason::Includes))
        }
        _ => Ok(()),
    }
}

/// Whether the names in `dir` may be listed under the access in force.
fn may_list(dir: &Path) -> bool {
    Access::current()
        .0
        .is_none_or(|scope| scope.permit(dir).is_ok())
}

// APFS also matches canonical equivalents, including the Kelvin sign for ASCII K.
#[cfg(target_os = "macos")]
fn case_insensitive_apfs(dir: &Path) -> bool {
    let Ok(path) = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()) else {
        return false;
    };
    let mut info = std::mem::MaybeUninit::<libc::statfs>::zeroed();
    // SAFETY: path is NUL-terminated and statfs fills info before it is read.
    unsafe {
        libc::statfs(path.as_ptr(), info.as_mut_ptr()) == 0
            && info
                .assume_init_ref()
                .f_fstypename
                .map(|b| b as u8)
                .starts_with(b"apfs\0")
            && libc::pathconf(path.as_ptr(), libc::_PC_CASE_SENSITIVE) == 0
    }
}

#[cfg(all(test, target_os = "macos"))]
thread_local! {
    static LISTINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Resolves `rel` below `base`. Parts match without case, `\` counts as `/`. An exact-case
/// entry wins over a case-folded one, so the result does not depend on the file system.
pub fn resolve_ci(base: &Path, rel: &str) -> Option<PathBuf> {
    walk_ci(base, rel).filter(|p| is_file(p))
}

/// [`resolve_ci`] below the first of `bases` that has the file, and which one that is.
pub fn resolve_first_ci(bases: [&Path; 2], rel: &str) -> io::Result<(usize, PathBuf)> {
    search(|| {
        let mut found = bases.iter().map(|base| resolve_ci(base, rel)).enumerate();
        found.find_map(|(i, path)| Some((i, path?)))
    })
}

fn walk_ci(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut cur = if base.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        base.to_path_buf()
    };
    for part in rel.replace('\\', "/").split('/') {
        match part {
            "" | "." => {}
            ".." => {
                // step out of a real directory name, so paths read `Shader/x` and not `Shadow/../Shader/x`
                if matches!(
                    cur.components().next_back(),
                    Some(std::path::Component::Normal(_))
                ) {
                    cur.pop();
                } else {
                    cur.push("..");
                }
            }
            p => {
                if !may_list(&cur) {
                    cur.push(p);
                    continue;
                }
                let ascii = p.is_ascii();
                #[cfg(target_os = "macos")]
                if ascii && case_insensitive_apfs(&cur) {
                    let child = cur.join(p);
                    match fs::symlink_metadata(&child) {
                        Ok(meta)
                            if !meta.is_symlink()
                                && fs::canonicalize(&child)
                                    .is_ok_and(|real| real.file_name() == child.file_name()) =>
                        {
                            cur = child;
                            continue;
                        }
                        Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
                        _ => {}
                    }
                }
                let want = p.to_lowercase();
                // Of two ASCII names, only one of the same length can differ in case alone.
                let other = |s: &str| ascii && s.len() != p.len() && s.is_ascii();
                let mut folded: Option<std::ffi::OsString> = None;
                let mut exact = None;
                #[cfg(all(test, target_os = "macos"))]
                LISTINGS.set(LISTINGS.get() + 1);
                for e in fs::read_dir(&cur).ok()? {
                    let name = e.ok()?.file_name();
                    let s = name.to_string_lossy();
                    if s == p {
                        exact = Some(name.clone());
                        break;
                    }
                    if !other(&s)
                        && s.to_lowercase() == want
                        && folded.as_ref().is_none_or(|f| name < *f)
                    {
                        folded = Some(name.clone());
                    }
                }
                cur.push(exact.or(folded)?);
            }
        }
    }
    Some(cur)
}

/// Keeps an existing host path intact, otherwise uses [`resolve_ci`] with its root or drive prefix.
pub fn resolve_path_ci(path: &Path) -> Option<PathBuf> {
    // Let the OS resolve symlinks and parent components before attempting case-folded lookup.
    if is_file(path) {
        return Some(path.to_path_buf());
    }
    if !may_list(path) {
        return None;
    }
    let root = path.ancestors().last().unwrap_or(Path::new("."));
    let relative = path.strip_prefix(root).ok()?.to_string_lossy();
    resolve_ci(root, &relative)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrower_access_never_reaches_further() {
        let name = format!("mds-formats-narrow-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        for part in ["whole/part", "other"] {
            fs::create_dir_all(dir.join(part)).unwrap();
            fs::write(dir.join(part).join("a.x"), b"mesh").unwrap();
        }
        let whole = Access::within([dir.join("whole")]).unwrap();
        fs::write(dir.join("whole/a.x"), b"mesh").unwrap();
        let reads = |access: &Access| {
            ["whole/a.x", "whole/part/a.x", "other/a.x"]
                .map(|file| access.enter(|| read(&dir.join(file)).is_ok()))
        };
        let part = whole.narrowed([dir.join("whole/part")]).unwrap();
        assert_eq!(reads(&part), [false, true, false]);
        // Asking for more gives what there was, and for something else nothing at all.
        assert_eq!(reads(&whole.narrowed([&dir]).unwrap()), [true, true, false]);
        assert_eq!(
            reads(&whole.narrowed([dir.join("other")]).unwrap()),
            [false; 3]
        );
        assert_eq!(
            reads(&Access::default().narrowed([&dir]).unwrap()),
            [true; 3]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn windows_components_and_parent_lookup() {
        let dir = std::env::temp_dir().join(format!("mds-formats-path-{}", std::process::id()));
        fs::create_dir_all(dir.join("Sub/Deep")).unwrap();
        fs::write(dir.join("Sub/Mesh.X"), b"mesh").unwrap();
        assert_eq!(
            resolve_ci(&dir, "sub\\mesh.x"),
            Some(dir.join("Sub/Mesh.X"))
        );
        assert_eq!(
            resolve_ci(&dir.join("Sub/Deep"), "..\\MESH.x"),
            Some(dir.join("Sub/Mesh.X"))
        );
        let candidate = dir.join("sub/mesh.x");
        let expected = if candidate.is_file() {
            candidate.clone()
        } else {
            dir.join("Sub/Mesh.X")
        };
        assert_eq!(resolve_path_ci(&candidate), Some(expected));
        assert_eq!(resolve_ci(&dir, "sub"), None);
        assert_eq!(resolve_ci(&dir, "missing.x"), None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn exact_and_missing_names_do_not_scan_a_case_insensitive_folder() {
        let dir = std::env::temp_dir().join(format!("mds-formats-lookup-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Mesh.X");
        fs::write(&file, b"mesh").unwrap();
        let before = LISTINGS.get();
        assert_eq!(resolve_ci(&dir, "Mesh.X"), Some(file.clone()));
        if case_insensitive_apfs(&dir) {
            assert_eq!(LISTINGS.get(), before);
        }
        assert_eq!(resolve_ci(&dir, "mesh.x"), Some(file.clone()));
        fs::remove_file(file).unwrap();
        let before = LISTINGS.get();
        assert_eq!(resolve_ci(&dir, "mesh.x"), None);
        if case_insensitive_apfs(&dir) {
            assert_eq!(LISTINGS.get(), before);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    /// `in/a.bin` and `out/b.bin` below a new folder, and an access to `in`.
    fn fenced(name: &str) -> (PathBuf, Access) {
        let dir = std::env::temp_dir().join(format!("mds-formats-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (folder, file) in [("in/Sub", "in/A.bin"), ("out", "out/b.bin")] {
            fs::create_dir_all(dir.join(folder)).unwrap();
            fs::write(dir.join(file), file).unwrap();
        }
        let access = Access::within([dir.join("in")]).unwrap();
        (dir, access)
    }

    fn refusal(path: impl Into<PathBuf>, reason: Reason) -> Refusal {
        Refusal {
            path: path.into(),
            reason,
        }
    }

    #[test]
    fn an_access_reads_inside_its_folders_only() {
        let (dir, access) = fenced("fence");
        let (inside, outside) = (dir.join("in"), dir.join("out/b.bin"));
        access.enter(|| {
            assert_eq!(read(&inside.join("Sub/../A.bin")).unwrap(), b"in/A.bin");
            assert_eq!(
                resolve_ci(&inside, "sub\\..\\a.BIN"),
                Some(inside.join("A.bin"))
            );
            assert_eq!(
                read(&inside.join("none")).unwrap_err().kind(),
                io::ErrorKind::NotFound
            );
            assert!(!is_file(&inside.join("Sub")) && read(&inside.join("Sub")).is_err());
        });
        assert_eq!(access.take_refused(), []);
        access.enter(|| {
            assert_eq!(resolve_ci(&inside, "..\\out\\b.bin"), None);
            assert_eq!(resolve_path_ci(&outside), None);
            assert!(open(&inside.join("../out/b.bin")).is_err() && !is_file(&outside));
            // Whether the file is there is not told.
            for file in ["b.bin", "none"] {
                let error = read(&dir.join("out").join(file)).unwrap_err();
                assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
            }
        });
        // The five ways to `b.bin` are one refusal.
        assert_eq!(
            access.take_refused(),
            [
                refusal(&outside, Reason::Outside),
                refusal(dir.join("out/none"), Reason::Outside)
            ]
        );
        assert_eq!(access.take_refused(), []);
        assert_eq!(read(&outside).unwrap(), b"out/b.bin");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_access_ends_with_its_scope_even_after_a_panic() {
        let (dir, access) = fenced("scope");
        let outside = dir.join("out/b.bin");
        access.enter(|| {
            Access::default().enter(|| assert!(read(&outside).is_ok()));
            assert!(read(&outside).is_err());
            Access::current().enter(|| assert!(read(&outside).is_err()));
        });
        let caught = std::panic::catch_unwind(|| access.enter(|| panic!("in the scope")));
        assert!(caught.is_err() && read(&outside).is_ok());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn names_that_reach_past_the_file_system_are_refused_unasked() {
        let (dir, access) = fenced("names");
        let inside = dir.join("in");
        let network = [
            "//server/share/a.png",
            "\\\\server\\share\\a.png",
            "\\\\?\\C:\\a.png",
            "\\\\.\\pipe\\a",
        ];
        let names = [
            "NUL",
            "nul.png",
            "Com1.txt",
            "lpt9",
            "COM\u{b9}",
            "aux /a.png",
            "CONIN$",
            "A.bin:stream",
            "A.bin::$DATA",
            // On Windows this is a place outside.
            #[cfg(not(windows))]
            "C:/a.png",
        ];
        let paths = network
            .iter()
            .map(PathBuf::from)
            .chain(names.iter().map(|n| inside.join(n)));
        for path in paths {
            assert!(access.enter(|| read(&path)).is_err(), "{path:?}");
            let refused = access.take_refused();
            assert_eq!(refused.len(), 1, "{path:?}");
            assert_eq!(refused[0].reason, Reason::Name, "{path:?}");
        }
        for name in ["console.png", "com10", "common", "auxiliary.fx", "lpt"] {
            fs::write(inside.join(name), name).unwrap();
            let bytes = access.enter(|| read(&inside.join(name))).unwrap();
            assert_eq!(bytes, name.as_bytes());
        }
        fs::remove_dir_all(dir).unwrap();
    }

    /// Whatever is outside, and whether it is there, a file that is found leaves no refusal.
    #[test]
    fn a_search_names_the_places_outside_when_the_file_is_nowhere_else() {
        let (dir, access) = fenced("search");
        let (inside, sub, out) = (dir.join("in"), dir.join("in/Sub"), dir.join("out"));
        fs::write(sub.join("b.bin"), b"sub").unwrap();
        let first = |bases, name: &str| access.enter(|| resolve_first_ci(bases, name));
        assert_eq!(
            first([&inside, &sub], "a.bin").unwrap(),
            (0, inside.join("A.bin"))
        );
        for outer in [&dir, &out] {
            let found = first([outer, &sub], "b.bin").unwrap();
            assert_eq!(found, (1, sub.join("b.bin")));
        }
        assert_eq!(access.take_refused(), []);
        for name in ["b.bin", "none"] {
            assert!(is_refusal(&first([&out, &inside], name).unwrap_err()));
            assert_eq!(
                access.take_refused(),
                [refusal(out.join(name), Reason::Outside)]
            );
        }
        let error = first([&inside, &sub], "none").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!is_refusal(&error));
        access.enter(|| unrecorded(|| assert!(!is_file(&out.join("b.bin")))));
        assert_eq!(access.take_refused(), []);
        fs::remove_dir_all(dir).unwrap();
    }

    /// A share on Windows; here the same folder with two slashes.
    #[cfg(unix)]
    #[test]
    fn a_folder_given_by_a_network_name_is_read_by_that_name() {
        let (dir, _) = fenced("share");
        let share = PathBuf::from(format!("/{}", dir.display()));
        let access = Access::within([share.join("in")]).unwrap();
        access.enter(|| {
            assert_eq!(read(&share.join("in/A.bin")).unwrap(), b"in/A.bin");
            assert!(read(&share.join("in/../out/b.bin")).is_err());
            assert!(read(Path::new("//server/share/a.png")).is_err());
        });
        let reasons = access.take_refused().into_iter().map(|r| r.reason);
        assert_eq!(
            reasons.collect::<BTreeSet<_>>(),
            [Reason::Outside, Reason::Name].into()
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_limits_hold_only_under_an_access() {
        let (dir, access) = fenced("limits");
        let file = dir.join("in/A.bin");
        let set = |len| {
            let file = File::options().write(true).open(&file).unwrap();
            file.set_len(len).unwrap();
        };
        let checks = || {
            let image = |n| check_image(&file, || Some(n)).is_ok();
            let text = |n| check_effect(&file, 1, n).is_ok();
            let includes = |n| check_effect(&file, n, 0).is_ok();
            [
                open(&file).is_ok(),
                image(MAX_IMAGE),
                image(MAX_IMAGE + 1),
                includes(MAX_INCLUDES),
                includes(MAX_INCLUDES + 1),
                text(MAX_EFFECT),
                text(MAX_EFFECT + 1),
            ]
        };
        set(MAX_INPUT);
        assert_eq!(
            access.enter(checks),
            [true, true, false, true, false, true, false]
        );
        set(MAX_INPUT + 1);
        assert_eq!(
            access.enter(checks),
            [false, true, false, true, false, true, false]
        );
        assert_eq!(
            access.enter(|| read(&file)).unwrap_err().kind(),
            io::ErrorKind::FileTooLarge
        );
        assert_eq!(
            access.take_refused(),
            [Reason::InputSize, Reason::ImageSize, Reason::Includes].map(|r| refusal(&file, r))
        );
        assert_eq!(checks(), [true; 7]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn links_count_as_the_place_they_lead_to() {
        use std::os::unix::fs::symlink;
        let (dir, access) = fenced("links");
        let inside = dir.join("in");
        symlink(dir.join("out"), inside.join("folder")).unwrap();
        symlink(dir.join("out/b.bin"), inside.join("file.bin")).unwrap();
        symlink("/dev/zero", inside.join("zero")).unwrap();
        symlink(inside.join("A.bin"), dir.join("back")).unwrap();
        symlink(&inside, dir.join("root")).unwrap();
        for name in ["folder/b.bin", "file.bin", "zero"] {
            let path = inside.join(name);
            assert!(access.enter(|| read(&path)).is_err());
            assert_eq!(access.enter(|| resolve_ci(&inside, name)), None);
            assert_eq!(access.take_refused(), [refusal(path, Reason::Outside)]);
        }
        // The system does not find these, so the links behind them are nobody's answer.
        for name in [
            "none/../file.bin",
            "A.bin/../file.bin",
            "none/../folder/b.bin",
        ] {
            let path = inside.join(name);
            assert!(access.enter(|| read(&path)).is_err(), "{name}");
            assert!(access.enter(|| open(&path)).is_err(), "{name}");
            assert!(!access.enter(|| is_file(&path)), "{name}");
            assert_eq!(access.enter(|| modified(&path)), None, "{name}");
        }
        access.take_refused();
        let linked = Access::within([dir.join("root")]).unwrap();
        for access in [&access, &linked] {
            for path in [
                dir.join("back"),
                dir.join("root/A.bin"),
                inside.join("A.bin"),
            ] {
                assert_eq!(access.enter(|| read(&path)).unwrap(), b"in/A.bin");
            }
            assert_eq!(access.take_refused(), []);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn exact_host_path_keeps_symlink_parent_semantics() {
        let dir = std::env::temp_dir().join(format!("mds-formats-symlink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("models")).unwrap();
        fs::create_dir_all(dir.join("assets/sub")).unwrap();
        std::os::unix::fs::symlink(dir.join("assets/sub"), dir.join("models/link")).unwrap();
        fs::write(dir.join("assets/toon.bmp"), b"target image").unwrap();
        fs::write(dir.join("models/toon.bmp"), b"wrong image").unwrap();
        let candidate = dir.join("models/link/../toon.bmp");
        assert_eq!(fs::read(&candidate).unwrap(), b"target image");
        let resolved = resolve_path_ci(&candidate).unwrap();
        assert_eq!(fs::read(&resolved).unwrap(), b"target image");
        assert_eq!(resolved, candidate);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn exact_case_wins_then_lexical_fallback() {
        let dir = std::env::temp_dir().join(format!("mds-formats-case-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for name in ["Mesh.X", "mesh.x"] {
            fs::write(dir.join(name), name).unwrap();
        }
        assert_eq!(resolve_ci(&dir, "mesh.x"), Some(dir.join("mesh.x")));
        assert_eq!(resolve_ci(&dir, "MESH.X"), Some(dir.join("Mesh.X")));
        fs::remove_dir_all(dir).unwrap();
    }

    /// The Kelvin sign is three bytes long, its small letter one.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn names_of_other_lengths_can_differ_in_case_alone() {
        let dir = std::env::temp_dir().join(format!("mds-formats-length-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for name in ["\u{212a}1.x", "k2.x", "Mesh.X", "mesh.x1"] {
            fs::write(dir.join(name), name).unwrap();
        }
        for (asked, there) in [
            ("k1.x", Some("\u{212a}1.x")),
            ("\u{212a}2.x", Some("k2.x")),
            ("mesh.x", Some("Mesh.X")),
            ("mesh.", None),
        ] {
            let found = there.map(|name| dir.join(name));
            assert_eq!(resolve_ci(&dir, asked), found, "{asked}");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
