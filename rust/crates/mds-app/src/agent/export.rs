//! How one `export` writes its files: every name is checked before anything is made, and
//! everything is made before the first file is written. What takes long becomes a job, which
//! publishes its files when it is done.

use super::edit::warning;
use super::grants::{not_written, Writing};
use super::handles::{fail, Handles};
use super::job::{End, Job, Jobs, Progress, Stop};
use super::read::{Gpu, Source};
use super::render::{Film, Studio, Take, Undrawn};
use super::{values, Fail};
use crate::editor::Editor;
use crate::file::{Outputs, Pending, Written};
use crate::revision::Conn;
use mds_agent::error::Code;
use serde_json::{json, Value};
use std::cell::{Cell, OnceCell};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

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
    /// Whether an operation of the request becomes a job. No other can: only one runs at a time.
    pub job: Cell<bool>,
    /// A person at the window would wait, too, for what is drawn here.
    pub shared: bool,
}

impl Plan<'_> {
    /// Whether the operation that asks may become the job of this request.
    pub fn takes_job(&self) -> bool {
        !self.job.replace(true)
    }

    /// Draws `take`, or leaves it to a job.
    pub fn film(&self, take: Take) -> Result<Result<Film, Undrawn>, Fail> {
        if !self.shared {
            return Ok(self.studio.draw(self.editor, take));
        }
        let message = "画面に接続している間は、image.save は 1 回の export に 1 つです";
        let later = self.studio.later(self.editor, take)?;
        Ok(Err(Undrawn {
            why: fail(Code::Limit, "", message),
            later: Some(later),
        }))
    }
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
type After = Box<dyn FnOnce(&mut Editor, &mut Conn) -> Result<Value, Fail>>;

pub struct Made {
    pub work: Work,
    /// `written` and `backups` come into it, for a job when that has ended.
    pub result: Value,
    /// What the scene is once the files are there. The operations after this one write it as it is
    /// then, and what this gives comes into the result. A job has none.
    pub after: Option<After>,
}

pub enum Work {
    /// Writes each of [`Output::files`] with its index.
    Now(Write),
    Later(Later),
}

/// Writes the files of a job.
pub type Record = Box<dyn FnOnce(Pending, &Progress) -> Result<Ran, Halt> + Send>;

/// A job that writes the files.
pub struct Later {
    /// What it counts to.
    pub total: u32,
    /// Whether what it has written when it is stopped is of use.
    pub keeps: bool,
    /// The name of the list of the files in the result.
    pub list: &'static str,
    pub run: Record,
}

/// What a job left to publish.
pub struct Ran {
    pub pending: Pending,
    /// The last of it was not done.
    pub partial: bool,
    pub warnings: Vec<Value>,
    /// Goes into the result.
    pub told: Value,
}

/// Why a job has nothing to publish.
pub enum Halt {
    Stopped,
    Failed(Fail),
}

impl From<Fail> for Halt {
    fn from(e: Fail) -> Halt {
        Halt::Failed(e)
    }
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
    let pending = writing.outputs();
    let pending = pending.prepare(output.files, output.overwrite);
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
    conn: &mut Conn,
    writing: &Writing,
    jobs: &mut Jobs,
) -> Result<Value, Fail> {
    let (mut pending, mut result) = (ready.pending, ready.contents.result);
    let write = match ready.contents.work {
        Work::Now(write) => write,
        Work::Later(later) => return begin(later, pending, result, writing, jobs),
    };
    write(editor, &mut pending).map_err(unwritten)?;
    let written = writing.outputs().commit_output(pending);
    let written = written.map_err(not_written)?;
    if let Some(path) = ready.project {
        editor.saved_in(path);
    }
    if let Some(after) = ready.contents.after {
        let more = after(editor, conn)?;
        for (key, value) in more.as_object().into_iter().flatten() {
            result[key] = value.clone();
        }
    }
    name(&mut result, "written", &written);
    Ok(result)
}

pub fn unwritten(detail: String) -> Fail {
    let mut e = fail(Code::File, "", "ファイルに書けません");
    e.detail = Some(detail);
    e
}

/// How many files of one export are named.
pub const NAMED: usize = 20;

/// The published files, and the old ones that are left of those that they took the place of.
fn name(result: &mut Value, list: &str, written: &[Written]) {
    let paths = |of: fn(&Written) -> Option<&PathBuf>| -> Vec<Value> {
        let paths = written.iter().filter_map(of);
        paths.map(|p| values::path(p)).collect()
    };
    result[list] = paths(|w| Some(&w.path)).into();
    let backups = paths(|w| w.backup.as_ref());
    if !backups.is_empty() {
        result["backups"] = json!(backups);
    }
}

/// Starts the job that goes on with `later`, and says so.
fn begin(
    later: Later,
    pending: Pending,
    result: Value,
    writing: &Writing,
    jobs: &mut Jobs,
) -> Result<Value, Fail> {
    let id = jobs.next();
    let mut told = result.clone();
    (told["job"], told["state"]) = (json!(id), "running".into());
    told["total"] = later.total.into();
    let (outputs, start) = (writing.share(), told.clone());
    let (list, run) = (later.list, later.run);
    let work = move |progress: &Progress| match run(pending, progress) {
        Ok(ran) => publish(ran, start, list, &outputs, progress),
        Err(Halt::Stopped) => End::Cancelled(None),
        Err(Halt::Failed(e)) => End::Failed(e),
    };
    let job = Job::start(id, later.total, later.keeps, work);
    jobs.begin(job.map_err(|e| unwritten(e.to_string()))?);
    Ok(told)
}

fn publish(
    ran: Ran,
    mut result: Value,
    list: &str,
    outputs: &Mutex<Outputs>,
    progress: &Progress,
) -> End {
    let synced = ran.pending.sync();
    // It can come until the names are there.
    if progress.stop() == Some(Stop::Discard) {
        return End::Cancelled(None);
    }
    let mut outputs = outputs.lock().unwrap_or_else(PoisonError::into_inner);
    let mut written = match synced.and_then(|()| outputs.commit_output(ran.pending)) {
        Ok(written) => written,
        Err(e) => return End::Failed(not_written(e)),
    };
    drop(outputs);
    let mut warnings = ran.warnings;
    let all = written.len();
    if all > NAMED {
        let message = format!("{list} は全部で {all} 件です。先頭の {NAMED} 件です");
        warnings.push(warning("TRUNCATED", &message, Some(list.into())));
        written.truncate(NAMED);
    }
    name(&mut result, list, &written);
    match result["warnings"].as_array_mut() {
        Some(told) => told.extend(warnings),
        None => result["warnings"] = warnings.into(),
    }
    for (key, value) in ran.told.as_object().into_iter().flatten() {
        result[key] = value.clone();
    }
    match ran.partial {
        true => {
            result["state"] = "cancelled".into();
            End::Cancelled(Some(result))
        }
        false => {
            result["state"] = "done".into();
            End::Done(result)
        }
    }
}
