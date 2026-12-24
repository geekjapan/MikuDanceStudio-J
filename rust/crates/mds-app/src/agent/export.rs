//! How one `export` writes its files: every name is checked before anything is made, and
//! everything is made before the first file is written.

use super::grants::{not_written, Writing};
use super::handles::{fail, Handles};
use super::read::{Gpu, Source};
use super::render::Studio;
use super::{values, Fail};
use crate::editor::Editor;
use crate::file::{Pending, Written};
use mds_agent::error::Code;
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// What an operation sees while it says what it will write.
pub struct Plan<'a> {
    pub editor: &'a Editor,
    pub handles: &'a Handles,
    /// The file of the project, once the operations before this one are done.
    pub path: Option<PathBuf>,
    pub source: &'a Source,
    pub gpu: &'a OnceCell<Option<Gpu>>,
    pub studio: &'a Studio,
    /// [`check`] asks it for every file; an operation can ask before, for its fault to come first.
    pub writing: &'a Writing,
}

/// What an operation will write.
pub struct Output {
    /// They appear together or not at all.
    pub files: Vec<PathBuf>,
    pub overwrite: bool,
    /// The file that the project is saved in from then on.
    pub project: Option<PathBuf>,
    /// Makes what is written. It runs when the names of every operation are free, for it can
    /// take long.
    pub make: Make,
}

pub type Make = Box<dyn FnOnce(&Plan) -> Result<Made, Fail>>;
type Write = Box<dyn FnOnce(&Editor, &mut Pending) -> Result<(), String>>;

pub struct Made {
    /// Writes each of [`Output::files`] with its index.
    pub write: Write,
    /// `written` and `backups` come into it.
    pub result: Value,
}

pub type Planned = Result<Output, Fail>;

/// An operation of the request whose names are free, with its contents: [`Make`], then [`Made`].
pub struct Ready<T> {
    pending: Pending,
    project: Option<PathBuf>,
    contents: T,
}

/// Checks the files of `output`. `taken`: those of the operations before it.
pub fn check(
    output: Output,
    writing: &Writing,
    taken: &mut BTreeSet<PathBuf>,
) -> Result<Ready<Make>, Fail> {
    for file in &output.files {
        writing.check(file)?;
        if !taken.insert(place(file)) {
            let message = "1 回の export で、同じファイルに 2 回書こうとしています";
            let mut e = fail(Code::BadArgs, "", message);
            *e = e.got(&values::path(file));
            return Err(e);
        }
    }
    let pending = writing.outputs.prepare(output.files, output.overwrite);
    Ok(Ready {
        pending: pending.map_err(not_written)?,
        project: output.project,
        contents: output.make,
    })
}

pub fn make(ready: Ready<Make>, plan: &Plan) -> Result<Ready<Made>, Fail> {
    Ok(Ready {
        pending: ready.pending,
        project: ready.project,
        contents: (ready.contents)(plan)?,
    })
}

/// The same for two names of one file.
fn place(file: &Path) -> PathBuf {
    let folder = file.parent().and_then(|dir| dir.canonicalize().ok());
    let name = file.file_name().unwrap_or_default();
    let name = match cfg!(any(windows, target_os = "macos")) {
        true => name.to_string_lossy().to_lowercase().into(),
        false => name.to_owned(),
    };
    folder.unwrap_or_default().join(name)
}

pub fn write(
    ready: Ready<Made>,
    editor: &mut Editor,
    writing: &mut Writing,
) -> Result<Value, Fail> {
    let mut pending = ready.pending;
    (ready.contents.write)(editor, &mut pending).map_err(|detail| {
        let mut e = fail(Code::File, "", "ファイルに書けません");
        e.detail = Some(detail);
        e
    })?;
    let written = writing.outputs.commit_output(pending);
    let written = written.map_err(not_written)?;
    if let Some(path) = ready.project {
        editor.saved_in(path);
    }
    let mut result = ready.contents.result;
    let paths = |of: fn(&Written) -> Option<&PathBuf>| -> Vec<Value> {
        let paths = written.iter().filter_map(of);
        paths.map(|p| values::path(p)).collect()
    };
    result["written"] = paths(|w| Some(&w.path)).into();
    let backups = paths(|w| w.backup.as_ref());
    if !backups.is_empty() {
        result["backups"] = json!(backups);
    }
    Ok(result)
}
