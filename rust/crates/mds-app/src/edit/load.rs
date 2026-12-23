//! The commands that bring a file into the scene, with the path as the document keeps it.

use mds_doc::Command;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// A file that could not be read.
#[derive(Debug)]
pub(crate) struct Unread {
    pub path: PathBuf,
    pub error: io::Error,
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.error)
    }
}

/// For the status line.
impl From<Unread> for String {
    fn from(e: Unread) -> String {
        e.to_string()
    }
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>, Unread> {
    mds_formats::path::read(path).map_err(|error| Unread {
        path: path.into(),
        error,
    })
}

/// `path` with backslashes, as the C++ dialogs return it. The document takes the name of an
/// accessory from what follows the last one; the file is found again either way.
pub(crate) fn stored(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\")
}

/// `LoadAccessoryFile` of a `.x`.
pub(crate) fn accessory(path: &Path) -> Result<Command, Unread> {
    Ok(Command::LoadAccessory {
        path: stored(path),
        data: read(path)?,
    })
}

/// `LoadAccessoryFile` of a `.vac` (`ui_dropfiles.cpp:211`): the mesh it names is the file of
/// that name beside it (`LoadAccessoryObject`, `src/render/accessory.cpp:461`).
pub(crate) fn vac(path: &Path) -> Result<Command, Unread> {
    let vac = read(path)?;
    let name = mds_formats::text::decode_sjis(&mds_doc::vac_mesh_name(&vac));
    let mesh = path.with_file_name(name.replace('\\', "/"));
    let resolved = mds_formats::path::resolve_path_ci(&mesh).unwrap_or_else(|| mesh.clone());
    Ok(Command::LoadVac {
        path: stored(path),
        vac,
        mesh_path: stored(&mesh),
        mesh: read(&resolved)?,
    })
}

/// `LoadAviFile`.
pub(crate) fn movie(path: &Path) -> Result<Command, Unread> {
    Ok(Command::LoadBackgroundMovie {
        path: stored(path),
        data: read(path)?,
    })
}

pub(crate) fn picture(path: &Path) -> Result<Command, Unread> {
    Ok(Command::LoadBackgroundPicture {
        path: stored(path),
        data: read(path)?,
    })
}

/// `LoadWaveFile`.
pub(crate) fn wave(path: &Path) -> Result<Command, Unread> {
    Ok(Command::LoadWave {
        path: path.to_string_lossy().into_owned(),
        data: read(path)?,
    })
}
