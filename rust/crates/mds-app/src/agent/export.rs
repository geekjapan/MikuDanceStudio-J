//! How one `export` writes its files: every name is checked before the first is written.

use super::grants::{not_written, Writing};
use super::handles::{fail, Handles};
use super::{values, Fail};
use crate::editor::Editor;
use crate::file::{Pending, Written};
use mds_agent::error::Code;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// What an operation sees while it says what it will write.
pub struct Plan<'a> {
    pub editor: &'a Editor,
    pub handles: &'a Handles,
    /// The file of the project, once the operations before this one are done.
    pub path: Option<PathBuf>,
}

type Write = Box<dyn FnOnce(&Editor, &mut Pending) -> Result<(), String>>;

/// What an operation will write.
pub struct Output {
    /// They appear together or not at all.
    pub files: Vec<PathBuf>,
    pub overwrite: bool,
    /// The file that the project is saved in from then on.
    pub project: Option<PathBuf>,
    /// Writes each of `files` with its index.
    pub write: Write,
    /// `written` and `backups` come into it.
    pub result: Value,
}

pub type Planned = Result<Output, Fail>;

/// An operation of the request whose names are free.
pub struct Ready {
    pending: Pending,
    project: Option<PathBuf>,
    write: Write,
    result: Value,
}

/// Checks the files of `output`. `taken`: those of the operations before it.
pub fn check(
    output: Output,
    writing: &Writing,
    taken: &mut BTreeSet<PathBuf>,
) -> Result<Ready, Fail> {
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
        write: output.write,
        result: output.result,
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

pub fn write(ready: Ready, editor: &mut Editor, writing: &mut Writing) -> Result<Value, Fail> {
    let mut pending = ready.pending;
    (ready.write)(editor, &mut pending).map_err(|detail| {
        let mut e = fail(Code::File, "", "ファイルに書けません");
        e.detail = Some(detail);
        e
    })?;
    let written = writing.outputs.commit_output(pending);
    let written = written.map_err(not_written)?;
    if let Some(path) = ready.project {
        editor.saved_in(path);
    }
    let mut result = ready.result;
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
