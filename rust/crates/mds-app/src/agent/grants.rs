//! What a session may read and write. It is given when the program starts, and no operation can
//! give more.

use super::handles::fail;
use super::{values, Fail};
use crate::file::{OutputError, Outputs};
use mds_agent::error::Code;
use mds_formats::path::Access;
use serde_json::json;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub struct Grants {
    pub read: Access,
    /// Where files may be written.
    pub write: Access,
    /// Files that the session did not write itself may be replaced; a backup stays.
    pub overwrite: bool,
}

/// What the person who opened a window lets the agents do there.
pub struct Allowed {
    pub grants: Grants,
    /// To drop what is not saved.
    pub discard: bool,
    /// To open the sensor.
    pub device: bool,
}

/// New files in the same folders.
impl From<Access> for Grants {
    fn from(read: Access) -> Grants {
        Grants {
            write: read.clone(),
            read,
            overwrite: false,
        }
    }
}

/// The part of [`Grants`] for files that are written, with those that were.
#[derive(Clone)]
pub struct Writing {
    access: Access,
    /// A job writes its files, too.
    outputs: Arc<Mutex<Outputs>>,
}

impl Writing {
    pub fn new(access: Access, overwrite: bool) -> Writing {
        Writing {
            access,
            outputs: Arc::new(Mutex::new(Outputs::new(overwrite))),
        }
    }

    /// The same files that were written, and other folders.
    pub fn within(&self, access: Access) -> Writing {
        Writing {
            access,
            outputs: self.outputs.clone(),
        }
    }

    pub fn outputs(&self) -> MutexGuard<'_, Outputs> {
        self.outputs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn share(&self) -> Arc<Mutex<Outputs>> {
        self.outputs.clone()
    }

    /// Refuses a file that may not be written, or whose folder is not there.
    pub fn check(&self, path: &Path) -> Result<(), Fail> {
        let fault = |code, message| {
            let mut e = fail(code, "", message);
            *e = e.got(&values::path(path));
            Err(e)
        };
        if self.access.holds(path).is_err() {
            let message = "書込みを許可したフォルダーの外です。起動時の --write-root で許可します";
            return fault(Code::PathDenied, message);
        }
        match path.parent().is_some_and(Path::is_dir) {
            true => Ok(()),
            false => fault(Code::File, "書き出し先のフォルダーがありません"),
        }
    }
}

pub fn not_written(e: OutputError) -> Fail {
    match e {
        OutputError::Exists { paths, needs_grant } => {
            let (code, message) = match needs_grant {
                true => (
                    Code::OverwriteDenied,
                    "このセッションが作っていないファイルがあります。別の名前にするか、起動時の --allow-overwrite で許可します",
                ),
                false => (
                    Code::NeedsConfirmation,
                    "同じ名前のファイルがあります。置き換えるなら overwrite:true を渡します",
                ),
            };
            let mut e = fail(code, "", message);
            let paths = paths.iter().map(|p| values::path(p));
            *e = e.got(&json!(paths.collect::<Vec<_>>()));
            e
        }
        OutputError::File(detail) => {
            let mut e = fail(Code::File, "", "ファイルに書けません");
            e.detail = Some(detail);
            e
        }
    }
}
