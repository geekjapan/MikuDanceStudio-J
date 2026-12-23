//! Where a client finds the running windows: one file per window with its port and token. Who may
//! read the file may connect, so only the user may.

use crate::net::{hex, random, unhex, Token};
use serde_json::{json, Value};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Error, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The user's folder for these files. It depends on nothing but the home directory: MCP clients
/// start their servers without `XDG_RUNTIME_DIR` and the like, and would look elsewhere.
pub fn folder() -> io::Result<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::home_dir().map(|home| home.join("Library/Application Support"))
    } else {
        std::env::home_dir().map(|home| home.join(".local/state"))
    };
    let base = base
        .filter(|base| base.is_absolute())
        .ok_or_else(|| Error::new(ErrorKind::NotFound, "the user has no home directory"))?;
    Ok(base.join("MikuDanceStudio-J").join("sessions"))
}

/// On Windows the files inherit the access list of `%LOCALAPPDATA%`.
#[cfg(not(unix))]
fn make_private(_: &Path) -> io::Result<()> {
    Ok(())
}
#[cfg(unix)]
fn make_private(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let found = fs::symlink_metadata(folder)?;
    if !found.is_dir() {
        return Err(ErrorKind::NotADirectory.into());
    }
    if found.permissions().mode() & 0o077 != 0 {
        // Fails for a folder of another user.
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn new_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.write(true).create_new(true).open(path)
}

/// A running window that accepts connections.
pub struct Endpoint {
    pub pid: u32,
    pub port: u16,
    pub token: Token,
}
impl Endpoint {
    fn parse(text: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Self {
            pid: v["pid"].as_u64()?.try_into().ok()?,
            port: v["port"].as_u64()?.try_into().ok()?,
            token: Token(unhex(&v["token"])?),
        })
    }
}

/// This process's file; gone on drop.
pub struct Published {
    path: PathBuf,
    /// Locked until the process ends, however it ends. A file of its own, because Windows does not
    /// let others read a locked one.
    lock: File,
}
impl Published {
    pub fn new(folder: &Path, port: u16, token: &Token) -> io::Result<Self> {
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.recursive(true).create(folder)?;
        make_private(folder)?;
        // Not the process ID: a client may be removing the file of a dead process that had it.
        let path = folder.join(hex(&random()?)).with_extension("json");
        let lock = new_file(&path.with_extension("lock"))?;
        let published = Self { path, lock };
        published.lock.lock()?;
        let text = json!({ "pid": std::process::id(), "port": port, "token": hex(&token.0) });
        new_file(&published.path)?.write_all(text.to_string().as_bytes())?;
        Ok(published)
    }
}
impl Drop for Published {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        let _ = fs::remove_file(self.path.with_extension("lock"));
    }
}

/// The running windows. Removes what a killed one left.
pub fn running(folder: &Path) -> io::Result<Vec<Endpoint>> {
    let entries = match make_private(folder).and_then(|()| fs::read_dir(folder)) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut found = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let lock = path.with_extension("lock");
        let dead = match File::open(&lock) {
            // Shared, so that clients looking at the same moment do not take each other for a window.
            Ok(file) => file.try_lock_shared().is_ok(),
            Err(e) => e.kind() == ErrorKind::NotFound,
        };
        if dead {
            let _ = fs::remove_file(&path);
            let _ = fs::remove_file(&lock);
        } else if let Ok(text) = fs::read_to_string(&path) {
            // A file that is just being written does not parse yet.
            found.extend(Endpoint::parse(&text));
        }
    }
    Ok(found)
}
