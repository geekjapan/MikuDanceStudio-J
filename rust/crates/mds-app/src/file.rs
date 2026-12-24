//! The file side of File > New, Open, Save, Save As and Exit, without the dialogs (those are in
//! [`crate::ui::file`]): reading a PMM into a document, writing it, and the unsaved-changes
//! prompts of the C++ (`CmdResetState`, `CmdOpenScene` and `CmdSaveScene` in
//! `src/window/command_impl.cpp`, `WM_CLOSE` in `src/window/wndproc.cpp`).

use crate::editor::Editor;
use crate::scene::{read_model, PmxIssue};
use mds_doc::{Document, ModelFile, ProjectAsset, ProjectModel};
use std::collections::HashMap;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{absolute, Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// 旧ツールの FullPath が終端文字込みで確保する UTF-16 の長さ。
pub(crate) const TOOL_PATH_LIMIT: usize = 4 * 260;

pub(crate) fn full_tool_path(path: &Path) -> Result<PathBuf, String> {
    let absolute = absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // GetFullPathNameW はファイルの有無やシンボリックリンクを調べずに .. を取り除く。
    let mut full = PathBuf::new();
    for part in absolute.components() {
        if part == Component::ParentDir {
            full.pop();
        } else {
            full.push(part);
        }
    }
    Ok(full)
}

pub(crate) fn wide_len(p: &Path) -> usize {
    p.to_string_lossy().encode_utf16().count()
}

/// A PMM and the model files it names; model paths resolve against `dir` as
/// [`read_model`] does. Rejects a negative current frame, as `SceneSession::Load` does.
pub fn load(data: &[u8], dir: &Path) -> Result<Document, String> {
    load_with(data, |p| read_model(dir, p).ok())
}

/// [`load`] with the model files from `model`.
pub(crate) fn load_with(
    data: &[u8],
    model: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Result<Document, String> {
    let doc = Document::load(data, model).map_err(|e| e.to_string())?;
    if doc.pmm.timeline.current_frame < 0 {
        return Err("negative current frame".into());
    }
    Ok(doc)
}

pub fn read(path: &Path) -> Result<Document, String> {
    let data = mds_formats::path::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    load(&data, path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// A PMM on its way into the application (`LoadSceneFile`), whose models are not found yet. What
/// becomes of one that is missing or has other bones is for the caller: the window asks the
/// person ([`crate::ui::file`]), and an agent says it beforehand.
#[derive(Clone)]
pub(crate) struct Opening {
    pub path: PathBuf,
    /// Its models are [`ModelFile::Missing`] until [`Opening::model`] is installed, but for those
    /// of a PMM 0001, which cannot be read without them.
    pub doc: Document,
}

impl Opening {
    /// `legacy` gets the slot, the name and the stored path of a model that a PMM 0001 lacks, and
    /// returns the file to use instead.
    pub fn read(
        path: &Path,
        data: &[u8],
        mut legacy: impl FnMut(u8, &[u8; 20], &str) -> Option<String>,
    ) -> Result<Opening, String> {
        let dir = path.parent().unwrap_or(Path::new("."));
        let doc = Document::load_for_model_dialogs(
            data,
            |name| read_model(dir, name).ok(),
            |asset| match asset {
                ProjectAsset::MissingLegacyModel { slot, name, path } => {
                    Ok(legacy(slot, name, path))
                }
                ProjectAsset::Accessory(_) => Ok(None),
            },
        )
        .map_err(|e| format!("{}: {e}", path.display()))?;
        if doc.pmm.timeline.current_frame < 0 {
            return Err(format!("{}: negative current frame", path.display()));
        }
        Ok(Opening {
            path: path.to_owned(),
            doc,
        })
    }

    /// The model at `index` from its own file, or from `file`.
    pub fn model(
        &self,
        index: usize,
        file: Option<&Path>,
        english: bool,
    ) -> Result<ProjectModel, String> {
        let m = &self.doc.pmm.models[index];
        let data = match file {
            Some(p) => mds_formats::path::read(p).map_err(|e| format!("{}: {e}", p.display()))?,
            None => read_model(self.path.parent().unwrap_or(Path::new(".")), &m.path.text)?,
        };
        let name = file.map(|p| p.to_string_lossy());
        let model = ProjectModel::read(m, name.as_deref(), &data).map_err(|e| e.to_string())?;
        if let ModelFile::Pmx(p) = model.file() {
            if let Some(issue) = PmxIssue::check(p.version, p.globals[0]) {
                return Err(issue.message(english).into());
            }
        }
        Ok(model)
    }

    /// `running`: in a program that already shows a scene.
    pub fn open(self, running: bool) -> Result<Editor, String> {
        Editor::open_document(&self.path, self.doc, running)
    }
}

/// `SaveSceneFile` (`src/io/pmm_save.cpp`) without the `.emm` beside it.
pub fn write(doc: &Document, path: &Path) -> Result<(), String> {
    let bytes = doc.save().map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Replaces an output after its full contents have been written in the same directory.
pub(crate) fn write_atomic(
    out: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> Result<(), String>,
) -> Result<(), String> {
    let temporary = write_temporary(out, write)?;
    fs::rename(&temporary, out).map_err(|e| {
        let _ = fs::remove_file(temporary);
        format!("{}: {e}", out.display())
    })
}

/// The full contents of `out`, synced to a temporary beside it. A failure leaves no file.
fn write_temporary(
    out: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let (temporary, file) = temporary_output(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut writer = BufWriter::new(file);
    let written = write(&mut writer)
        .and_then(|()| writer.flush().map_err(|e| e.to_string()))
        .and_then(|()| writer.get_ref().sync_all().map_err(|e| e.to_string()));
    drop(writer);
    match written {
        Ok(()) => Ok(temporary),
        Err(e) => {
            let _ = fs::remove_file(temporary);
            Err(format!("{}: {e}", out.display()))
        }
    }
}

/// 逐次書き込み用。既存ファイルが別名で参照されていても、元の内容を切り詰めない。
pub(crate) fn create_output(out: &Path) -> io::Result<File> {
    let (temporary, file) = temporary_output(out)?;
    if let Err(e) = fs::rename(&temporary, out) {
        drop(file);
        let _ = fs::remove_file(temporary);
        return Err(e);
    }
    Ok(file)
}

// Skip names left by an interrupted run or selected by another caller.
fn temporary_output(out: &Path) -> io::Result<(PathBuf, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
        // Do not append to a valid name that already reaches the filesystem's
        // component length limit. Keep the temporary on the same filesystem.
        let path = out.with_file_name(format!(".mds-{}-{suffix}.tmp", std::process::id()));
        if path == out {
            continue;
        }
        match File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
}

/// The files one agent session has written, and whether it may replace any others.
pub struct Outputs {
    allow_overwrite: bool,
    /// By canonical path, as the session left them.
    written: HashMap<PathBuf, Stamp>,
}

/// Files that appear together: written to temporaries, then published by
/// [`Outputs::commit_output`]. Dropping it removes what was not published.
pub struct Pending {
    overwrite: bool,
    outs: Vec<PathBuf>,
    /// The index into `outs` and the temporary holding its contents.
    temporaries: Vec<(usize, PathBuf)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Written {
    pub path: PathBuf,
    /// Where the file that was there is now, unless this session had written it.
    pub backup: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OutputError {
    /// These names are taken, and nothing was written. `needs_grant`: asking to overwrite is not
    /// enough, the session must have been started with permission to.
    Exists {
        paths: Vec<PathBuf>,
        needs_grant: bool,
    },
    File(String),
}

impl std::fmt::Display for OutputError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            OutputError::Exists { paths, .. } => {
                let names: Vec<_> = paths.iter().map(|p| p.display().to_string()).collect();
                write!(f, "already exists: {}", names.join(", "))
            }
            OutputError::File(e) => f.write_str(e),
        }
    }
}

/// Tells a file from its later versions without reading it (a recording can be many GB). Not
/// the Unix change time: the links made while publishing move it.
#[derive(PartialEq, Eq)]
struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
}

impl Stamp {
    fn of(m: &Metadata) -> Stamp {
        Stamp {
            len: m.len(),
            modified: m.modified().ok(),
            created: m.created().ok(),
        }
    }

    /// Whether the file still has the contents it was stamped with. Not by the creation time: a
    /// rename may give it that of the file it replaced.
    fn unchanged(&self, now: &Metadata) -> bool {
        self.len == now.len() && self.modified == now.modified().ok()
    }
}

/// A published file, and the way back while its companions may still fail.
struct Published {
    out: PathBuf,
    /// As it was published; a companion takes time, and someone may change the file meanwhile.
    stamp: Stamp,
    saved: Option<Saved>,
}

/// The file that was at a published name.
struct Saved {
    path: PathBuf,
    /// Its stamp under `path` if this session had written it; anyone else's stays as the backup.
    own: Option<Stamp>,
}

impl Outputs {
    pub fn new(allow_overwrite: bool) -> Outputs {
        Outputs {
            allow_overwrite,
            written: HashMap::new(),
        }
    }

    /// Checks every name before anything is written: all of `outs` are free, or `overwrite` is
    /// asked for and allowed.
    pub fn prepare(&self, outs: Vec<PathBuf>, overwrite: bool) -> Result<Pending, OutputError> {
        self.check(outs.iter(), overwrite)?;
        Ok(Pending {
            overwrite,
            outs,
            temporaries: Vec::new(),
        })
    }

    fn check<'a>(
        &self,
        outs: impl Iterator<Item = &'a PathBuf>,
        overwrite: bool,
    ) -> Result<(), OutputError> {
        let mut taken = Vec::new();
        let mut needs_grant = false;
        for out in outs {
            let fail =
                |e: &dyn std::fmt::Display| OutputError::File(format!("{}: {e}", out.display()));
            let found = match fs::symlink_metadata(out) {
                Ok(m) => m,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(fail(&e)),
            };
            // Renaming over a link would replace the link; following it could leave the folder
            // the caller checked.
            if found.is_symlink() {
                return Err(fail(&"is a link; name the file it points to"));
            }
            if !found.is_file() {
                return Err(fail(&"is not a file"));
            }
            let own = self.owns(out, &found);
            if overwrite && (own || self.allow_overwrite) {
                // A rename needs only the folder's permission, so ask for the file's own.
                OpenOptions::new()
                    .write(true)
                    .open(out)
                    .map_err(|e| fail(&e))?;
            } else {
                taken.push(out.clone());
                needs_grant |= !own && !self.allow_overwrite;
            }
        }
        if taken.is_empty() {
            return Ok(());
        }
        Err(OutputError::Exists {
            paths: taken,
            needs_grant,
        })
    }

    /// Whether this session wrote `out` and nobody changed it since.
    fn owns(&self, out: &Path, now: &Metadata) -> bool {
        fs::canonicalize(out)
            .ok()
            .and_then(|path| self.written.get(&path))
            .is_some_and(|stamp| *stamp == Stamp::of(now))
    }

    /// Publishes what `pending` has written: all of it, or on an error none of it. Each name
    /// changes in one step, so a process killed here leaves the old file or the new one there;
    /// killed between two names, it leaves the first published.
    pub fn commit_output(&mut self, pending: Pending) -> Result<Vec<Written>, OutputError> {
        let published = self.publish(&pending)?;
        Ok(published.into_iter().map(|p| self.keep(p)).collect())
    }

    fn keep(&mut self, Published { out, stamp, saved }: Published) -> Written {
        let backup = saved.and_then(|Saved { path, own }| {
            // The backup is the file itself where there are links: what someone wrote into it
            // just before the rename is only there.
            let unneeded = own.is_some_and(|own| {
                fs::symlink_metadata(&path).is_ok_and(|now| own.unchanged(&now))
            });
            if unneeded {
                let _ = fs::remove_file(&path);
            }
            (!unneeded).then_some(path)
        });
        self.remember(&out, stamp);
        Written { path: out, backup }
    }

    /// `out` is the session's own for as long as it matches `stamp`.
    fn remember(&mut self, out: &Path, stamp: Stamp) {
        if let (Ok(path), Ok(m)) = (fs::canonicalize(out), fs::symlink_metadata(out)) {
            let created = m.created().ok();
            self.written.insert(path, Stamp { created, ..stamp });
        }
    }

    fn publish(&mut self, pending: &Pending) -> Result<Vec<Published>, OutputError> {
        let written = || {
            let files = pending.temporaries.iter();
            files.map(|(i, temporary)| (&pending.outs[*i], temporary))
        };
        self.check(written().map(|(out, _)| out), pending.overwrite)?;
        let mut done = Vec::new();
        for (out, temporary) in written() {
            match self.publish_one(temporary, out, pending.overwrite) {
                Ok(published) => done.push(published),
                Err(mut error) => {
                    for published in done.into_iter().rev() {
                        let name = published.out.display().to_string();
                        let original = published.saved.as_ref().map(|s| s.path.clone());
                        if let Err(e) = self.undo(published) {
                            let original = original.map_or(String::new(), |path| {
                                format!("; the original is {}", path.display())
                            });
                            error = OutputError::File(format!(
                                "{error}; {name}: could not be put back: {e}{original}"
                            ));
                        }
                    }
                    return Err(error);
                }
            }
        }
        Ok(done)
    }

    fn undo(&mut self, Published { out, stamp, saved }: Published) -> io::Result<()> {
        if fs::symlink_metadata(&out).is_ok_and(|now| !stamp.unchanged(&now)) {
            return Err(io::Error::other("it was changed after it was published"));
        }
        let Some(Saved { path, own }) = saved else {
            return fs::remove_file(out);
        };
        fs::rename(path, &out)?;
        if let Some(stamp) = own {
            self.remember(&out, stamp);
        }
        Ok(())
    }

    fn publish_one(
        &self,
        temporary: &Path,
        out: &Path,
        overwrite: bool,
    ) -> Result<Published, OutputError> {
        let fail = |e: io::Error| match e.kind() {
            // Someone took the name after the check.
            io::ErrorKind::AlreadyExists => OutputError::Exists {
                paths: vec![out.to_path_buf()],
                needs_grant: !self.allow_overwrite,
            },
            _ => OutputError::File(format!("{}: {e}", out.display())),
        };
        let stamp = Stamp::of(&fs::symlink_metadata(temporary).map_err(fail)?);
        // The name may have changed hands since the check, so what is there now decides.
        let found = fs::symlink_metadata(out)
            .ok()
            .filter(|m| overwrite && m.is_file())
            .map(|m| (self.owns(out, &m), m))
            .filter(|(own, _)| *own || self.allow_overwrite);
        let (own, found) = match found {
            Some(found) => found,
            None => {
                publish_new(temporary, out).map_err(fail)?;
                return Ok(Published {
                    out: out.to_path_buf(),
                    stamp,
                    saved: None,
                });
            }
        };
        fs::set_permissions(temporary, found.permissions()).map_err(fail)?;
        let path = save_original(out, SystemTime::now()).map_err(fail)?;
        let backup = replace(temporary, out, &found, &path)
            .inspect_err(|_| {
                let _ = fs::remove_file(&path);
            })
            .map_err(fail)?;
        let own = own.then_some(backup);
        Ok(Published {
            out: out.to_path_buf(),
            stamp,
            saved: Some(Saved { path, own }),
        })
    }
}

impl Pending {
    /// Writes the contents of the `i`th name; the name itself does not appear yet.
    pub fn write(
        &mut self,
        i: usize,
        write: impl FnOnce(&mut BufWriter<File>) -> Result<(), String>,
    ) -> Result<(), OutputError> {
        let temporary = write_temporary(&self.outs[i], write).map_err(OutputError::File)?;
        self.temporaries.push((i, temporary));
        Ok(())
    }

    /// One more name, for a file that shows only while the others are made. Returns its index.
    pub fn add(&mut self, out: PathBuf) -> usize {
        self.outs.push(out);
        self.outs.len() - 1
    }

    /// The file that becomes the `i`th name, for contents that come bit by bit. [`Pending::sync`]
    /// goes before they are published.
    pub fn open(&mut self, i: usize) -> Result<File, OutputError> {
        let out = &self.outs[i];
        let (temporary, file) = temporary_output(out)
            .map_err(|e| OutputError::File(format!("{}: {e}", out.display())))?;
        self.temporaries.push((i, temporary));
        Ok(file)
    }

    pub fn sync(&self) -> Result<(), OutputError> {
        self.temporaries.iter().try_for_each(|(i, temporary)| {
            let file = OpenOptions::new().write(true).open(temporary);
            let synced = file.and_then(|file| file.sync_all());
            synced.map_err(|e| OutputError::File(format!("{}: {e}", self.outs[*i].display())))
        })
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        for (_, temporary) in &self.temporaries {
            let _ = fs::remove_file(temporary);
        }
    }
}

/// Gives `temporary` the name `out`, or fails with `AlreadyExists`. `temporary` may stay as a
/// second name.
fn publish_new(temporary: &Path, out: &Path) -> io::Result<()> {
    match fs::hard_link(temporary, out) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(e),
        // FAT and some network folders have no hard links.
        Err(_) => publish_by_claim(temporary, out),
    }
}

/// [`publish_new`] without links: an empty file takes the name first, and is what a process
/// killed here leaves.
fn publish_by_claim(temporary: &Path, out: &Path) -> io::Result<()> {
    drop(File::create_new(out)?);
    fs::rename(temporary, out).inspect_err(|_| {
        let _ = fs::remove_file(out);
    })
}

/// Renames `temporary` over the file `found` at `out`, now saved as `backup`, or fails with
/// `AlreadyExists` if it changed: where the backup is a copy, that took as long as the file is
/// large. Returns the stamp of the backup.
fn replace(temporary: &Path, out: &Path, found: &Metadata, backup: &Path) -> io::Result<Stamp> {
    let saved = Stamp::of(&fs::symlink_metadata(backup)?);
    if Stamp::of(&fs::symlink_metadata(out)?) != Stamp::of(found) {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(temporary, out)?;
    Ok(saved)
}

/// A second name for the file at `out`, which keeps its own: `<name>.bak-<UTC time>`.
fn save_original(out: &Path, now: SystemTime) -> io::Result<PathBuf> {
    let mut base = out.file_name().unwrap_or_default().to_os_string();
    base.push(format!(".bak-{}", utc(now)));
    let mut n = 0;
    loop {
        let mut name = base.clone();
        if n > 0 {
            name.push(format!("-{n}"));
        }
        let path = out.with_file_name(name);
        let saved = match fs::hard_link(out, &path) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => copy_new(out, &path),
            linked => linked,
        };
        match saved {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// A copy with the permissions and, where the folder can store it, the modification time.
fn copy_new(from: &Path, to: &Path) -> io::Result<()> {
    let mut from = File::open(from)?;
    let found = from.metadata()?;
    let mut file = File::create_new(to)?;
    // The permissions first: a private file must not be readable while it is copied.
    file.set_permissions(found.permissions())
        .and_then(|()| io::copy(&mut from, &mut file))
        .and_then(|_| {
            let _ = found.modified().and_then(|time| file.set_modified(time));
            file.sync_all()
        })
        .inspect_err(|_| {
            let _ = fs::remove_file(to);
        })
}

/// `20261223T062233Z`.
fn utc(time: SystemTime) -> String {
    let secs = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (mut days, s) = (secs / 86_400, secs % 86_400);
    let leap = |y: u64| y.is_multiple_of(4) && !y.is_multiple_of(100) || y.is_multiple_of(400);
    let mut year = 1970;
    while days >= 365 + u64::from(leap(year)) {
        days -= 365 + u64::from(leap(year));
        year += 1;
    }
    let february = 28 + u64::from(leap(year));
    let mut month = 1;
    for len in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30] {
        if days < len {
            break;
        }
        days -= len;
        month += 1;
    }
    let (day, h, m, s) = (days + 1, s / 3600, s / 60 % 60, s % 60);
    format!("{year}{month:02}{day:02}T{h:02}{m:02}{s:02}Z")
}

/// How many bytes this user can still write into `folder`.
#[cfg(unix)]
pub fn free_space(folder: &Path) -> io::Result<u64> {
    let of = rustix::fs::statvfs(folder)?;
    Ok(of.f_bavail.saturating_mul(of.f_frsize))
}

/// How many bytes this user can still write into `folder`.
#[cfg(windows)]
pub fn free_space(folder: &Path) -> io::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let name: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the name ends in a zero, `free` is there for the call, and the others may be null.
    let done = unsafe {
        GetDiskFreeSpaceExW(
            name.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    match done {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(free),
    }
}

/// An OK/Cancel question the C++ asks before it drops the scene (`MB_OKCANCEL`, English texts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    /// File > New asks every time (`CmdResetState`, 0x46DE02).
    New,
    /// File > Open asks when the scene is modified (`CmdOpenScene`, 0x46DE66).
    Open,
    /// Closing the window asks when the scene is modified (`MainWndProc`, `WM_CLOSE`).
    Quit,
}

impl Prompt {
    /// `(caption, text)`, or `None` when the C++ asks nothing and goes ahead.
    pub fn text(self, modified: bool) -> Option<(&'static str, &'static str)> {
        match self {
            Prompt::New => Some(("new", "The existing state will be annulled.\n\nAre you OK?")),
            Prompt::Open if modified => Some((
                "open file data",
                "There is a change point not preserved.\n\nAre you OK?",
            )),
            Prompt::Quit if modified => Some((
                "quit",
                "There is a change point not preserved.\n\nDo you realy quit?",
            )),
            Prompt::Open | Prompt::Quit => None,
        }
    }

    /// [`Prompt::text`] in the interface language: Japanese unless `english`
    /// (`kCaptionNewJp`, `kMsgNewJp`, `kMsgOpenDirtyJp` of `command_impl.cpp`,
    /// `kMsgQuitModifiedJp` of `wndproc.cpp`).
    pub fn text_in(self, modified: bool, english: bool) -> Option<(&'static str, &'static str)> {
        let en = self.text(modified)?;
        if english {
            return Some(en);
        }
        Some(match self {
            Prompt::New => ("新規作成", "現在の状態は破棄されます\n\nよろしいですか？"),
            Prompt::Open => (
                "ファイルを開く",
                "保存していない変更点があります\n\nこのままロードしてよろしいですか？",
            ),
            Prompt::Quit => (
                "終了",
                "保存していない変更点があります\n\n終了してよろしいですか？",
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts_follow_the_cpp_gates() {
        assert!(Prompt::New.text(false).is_some());
        assert!(Prompt::Open.text(false).is_none() && Prompt::Open.text(true).is_some());
        assert!(Prompt::Quit.text(false).is_none() && Prompt::Quit.text(true).is_some());
    }

    #[test]
    fn a_taken_name_is_never_published_over() {
        let dir = std::env::temp_dir().join(format!("mds-file-claim-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let [new, old, out] = ["new", "old", "out"].map(|n| dir.join(n));
        fs::write(&new, "new").unwrap();
        fs::write(&old, "old").unwrap();
        for publish in [publish_new, publish_by_claim, copy_new] {
            let error = publish(&new, &old).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&old).unwrap(), b"old");
        }
        copy_new(&new, &out).unwrap();
        assert_eq!(fs::read(&out).unwrap(), b"new");
        fs::remove_file(&out).unwrap();
        publish_by_claim(&new, &out).unwrap();
        assert_eq!(fs::read(&out).unwrap(), b"new");
        // The temporary is gone: the claimed name goes too.
        fs::remove_file(&out).unwrap();
        assert!(publish_by_claim(&new, &out).is_err());
        assert!(!out.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_name_that_changed_hands_after_the_check_is_not_replaced() {
        let dir = std::env::temp_dir().join(format!("mds-file-hands-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let [new, own, other] = ["new", "own", "other"].map(|n| dir.join(n));
        fs::write(&new, "new").unwrap();
        let mut outputs = Outputs::new(false);
        let mut pending = outputs.prepare(vec![own.clone()], false).unwrap();
        let write = |w: &mut BufWriter<File>| w.write_all(b"old").map_err(|e| e.to_string());
        pending.write(0, write).unwrap();
        outputs.commit_output(pending).unwrap();
        for out in [&own, &other] {
            fs::write(out, "human").unwrap();
            let error = outputs.publish_one(&new, out, true).err();
            let taken = OutputError::Exists {
                paths: vec![out.clone()],
                needs_grant: true,
            };
            assert_eq!(error, Some(taken));
            assert_eq!(fs::read(out).unwrap(), b"human");
        }
        #[cfg(unix)]
        {
            let link = dir.join("link");
            std::os::unix::fs::symlink(&other, &link).unwrap();
            assert!(Outputs::new(true).publish_one(&new, &link, true).is_err());
            assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        }
        fs::remove_dir_all(dir).unwrap();
    }

    /// Saving the original can take long, and someone saves the file meanwhile.
    #[test]
    fn a_file_changed_while_it_is_backed_up_is_not_replaced() {
        let dir = std::env::temp_dir().join(format!("mds-file-late-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let [new, out, path] = ["new", "out", "saved"].map(|n| dir.join(n));
        fs::write(&new, "new").unwrap();
        fs::write(&out, "old").unwrap();
        let found = fs::symlink_metadata(&out).unwrap();
        copy_new(&out, &path).unwrap();
        fs::write(&out, "human").unwrap();
        let error = replace(&new, &out, &found, &path).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&out).unwrap(), b"human");
        let found = fs::symlink_metadata(&out).unwrap();
        assert!(replace(&new, &out, &found, &path).is_ok());
        assert_eq!(fs::read(&out).unwrap(), b"new");
        fs::remove_dir_all(dir).unwrap();
    }

    /// Someone writes to the files between their publication and the end of the commit.
    #[test]
    fn what_someone_wrote_during_the_commit_is_kept() {
        let dir = std::env::temp_dir().join(format!("mds-file-during-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let out = dir.join("out");
        let mut outputs = Outputs::new(false);
        let publish = |outputs: &mut Outputs, text: &str| {
            let mut pending = outputs.prepare(vec![out.clone()], true).unwrap();
            let write = |w: &mut BufWriter<File>| w.write_all(text.as_bytes());
            pending
                .write(0, |w| write(w).map_err(|e| e.to_string()))
                .unwrap();
            outputs.publish(&pending).unwrap().remove(0)
        };
        let first = publish(&mut outputs, "one");
        assert_eq!(outputs.keep(first).backup, None);
        // Into the session's old file, by someone who had it open.
        let published = publish(&mut outputs, "two");
        let saved = published.saved.as_ref().unwrap().path.clone();
        fs::write(&saved, "human").unwrap();
        assert_eq!(outputs.keep(published).backup, Some(saved.clone()));
        assert_eq!(fs::read(&saved).unwrap(), b"human");
        // Into the new file, which is then no longer the session's own.
        let published = publish(&mut outputs, "new three");
        fs::write(&out, "human").unwrap();
        assert_eq!(outputs.keep(published).backup, None);
        assert!(!outputs.owns(&out, &fs::metadata(&out).unwrap()));
        assert!(outputs.prepare(vec![out.clone()], true).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    /// Without hard links the original is saved as a copy, and that copy is what comes back.
    #[test]
    fn a_copy_put_back_is_still_the_sessions_own() {
        let dir = std::env::temp_dir().join(format!("mds-file-copy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir(&dir).unwrap();
        let [out, path] = ["out", "saved"].map(|n| dir.join(n));
        fs::write(&out, "own").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&out, fs::Permissions::from_mode(0o600)).unwrap();
        }
        let before = fs::metadata(&out).unwrap();
        let mut outputs = Outputs::new(false);
        let key = fs::canonicalize(&out).unwrap();
        outputs.written.insert(key, Stamp::of(&before));
        // Long enough for the copy's times to differ.
        std::thread::sleep(std::time::Duration::from_millis(50));
        copy_new(&out, &path).unwrap();
        fs::write(&out, "new").unwrap();
        let own = Some(Stamp::of(&fs::metadata(&path).unwrap()));
        let saved = Some(Saved { path, own });
        let out_again = out.clone();
        let stamp = Stamp::of(&fs::metadata(&out).unwrap());
        outputs.undo(Published { out, stamp, saved }).unwrap();
        let after = fs::metadata(&out_again).unwrap();
        assert_eq!(fs::read(&out_again).unwrap(), b"own");
        assert_eq!(after.permissions(), before.permissions());
        assert_eq!(after.modified().unwrap(), before.modified().unwrap());
        assert!(outputs.owns(&out_again, &after));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn backup_times_are_utc() {
        let at = |s| utc(UNIX_EPOCH + std::time::Duration::from_secs(s));
        assert_eq!(at(0), "19700101T000000Z");
        assert_eq!(at(951_782_400), "20000229T000000Z");
        assert_eq!(at(1_798_006_953), "20261223T062233Z");
        assert_eq!(at(1_735_689_599), "20241231T235959Z");
    }

    #[test]
    fn prompts_speak_japanese_by_default() {
        assert_eq!(Prompt::New.text_in(false, false).unwrap().0, "新規作成");
        assert_eq!(Prompt::New.text_in(false, true), Prompt::New.text(false));
        assert!(Prompt::Quit.text_in(false, false).is_none());
    }
}
