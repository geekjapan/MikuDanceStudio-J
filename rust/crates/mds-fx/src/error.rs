use std::fmt;
use std::path::PathBuf;

/// An error that names the original source file and line.
///
/// `line` is 1-based; 0 means the error has no line (for example an unreadable file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FxError {
    pub path: PathBuf,
    pub line: u32,
    pub message: String,
    /// The access in force refused a file of the effect or its size: reading it again cannot help.
    pub refused: bool,
}

impl FxError {
    pub fn new(path: impl Into<PathBuf>, line: u32, message: impl Into<String>) -> Self {
        FxError {
            path: path.into(),
            line,
            message: message.into(),
            refused: false,
        }
    }

    /// [`FxError::new`] for a file that was not read because of `error`.
    pub(crate) fn unread(
        path: impl Into<PathBuf>,
        line: u32,
        message: impl Into<String>,
        error: &std::io::Error,
    ) -> Self {
        FxError {
            refused: mds_formats::path::is_refusal(error),
            ..FxError::new(path, line, message)
        }
    }
}

impl fmt::Display for FxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(f, "{}:{}: {}", self.path.display(), self.line, self.message)
        } else {
            write!(f, "{}: {}", self.path.display(), self.message)
        }
    }
}

impl std::error::Error for FxError {}
