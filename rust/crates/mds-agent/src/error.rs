//! What a caller reads when a request fails.

use serde_json::{json, Map, Value};
use std::fmt;

/// Problems listed in one answer; the rest are only counted.
pub const MAX_ERRORS: usize = 20;

macro_rules! codes {
    ($($retry:ident $exit:literal: $($code:ident $text:literal)+;)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Code { $($($code,)+)+ }
        impl Code {
            pub const ALL: &'static [Code] = &[$($(Code::$code,)+)+];
            pub fn text(self) -> &'static str {
                match self { $($(Code::$code => $text,)+)+ }
            }
            pub fn retry(self) -> Retry {
                match self { $($(Code::$code => Retry::$retry,)+)+ }
            }
            /// The exit status of the command line.
            pub fn exit(self) -> u8 {
                match self { $($(Code::$code => $exit,)+)+ }
            }
        }
    };
}
// 1 internal or file, 2 arguments, 3 state, 4 permission, 5 environment.
codes! {
    FixArgs 2: BadArgs "BAD_ARGS" NotFound "NOT_FOUND" Ambiguous "AMBIGUOUS"
        ConflictingKeys "CONFLICTING_KEYS" Limit "LIMIT";
    FixArgs 3: NeedsConfirmation "NEEDS_CONFIRMATION" UnregisteredEdits "UNREGISTERED_EDITS";
    FixArgs 1: File "FILE" UnsupportedFile "UNSUPPORTED_FILE";
    ReadThenRetry 3: Conflict "CONFLICT" StaleCursor "STALE_CURSOR" SessionLost "SESSION_LOST";
    Wait 3: Playing "PLAYING" Recording "RECORDING" UiBusy "UI_BUSY" Busy "BUSY";
    AskHuman 4: PathDenied "PATH_DENIED" OverwriteDenied "OVERWRITE_DENIED"
        DiscardDenied "DISCARD_DENIED" DeviceDenied "DEVICE_DENIED";
    Never 5: NoGpu "NO_GPU" NoEffects "NO_EFFECTS" LiveOnly "LIVE_ONLY" HeadlessOnly "HEADLESS_ONLY";
    Never 1: Internal "INTERNAL";
}

/// What the caller should do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retry {
    FixArgs,
    ReadThenRetry,
    Wait,
    AskHuman,
    Never,
}
impl Retry {
    pub fn text(self) -> &'static str {
        match self {
            Retry::FixArgs => "fix_args",
            Retry::ReadThenRetry => "read_then_retry",
            Retry::Wait => "wait",
            Retry::AskHuman => "ask_human",
            Retry::Never => "never",
        }
    }
}

/// Where a value is in the request, printed as `ops[1].keys[0].frame`. Built only from
/// borrows, so valid input does not allocate for it.
#[derive(Clone, Copy)]
pub enum At<'a> {
    Root,
    Key(&'a At<'a>, &'a str),
    Index(&'a At<'a>, usize),
}
impl fmt::Display for At<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            At::Root => Ok(()),
            At::Key(At::Root, k) => f.write_str(&head(k)),
            At::Key(up, k) => write!(f, "{up}.{}", head(k)),
            At::Index(up, i) => write!(f, "{up}[{i}]"),
        }
    }
}

/// The start of a text that the caller sent; it can be megabytes long.
fn head(text: &str) -> String {
    match text.char_indices().nth(80) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.into(),
    }
}

/// The start of a value as JSON, without writing out the rest of it.
fn shown(v: &Value) -> String {
    struct Head(Vec<u8>);
    impl std::io::Write for Head {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            let n = bytes.len().min(400 - self.0.len());
            self.0.extend(&bytes[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut out = Head(Vec::new());
    // A full `Head` takes 0 bytes, which ends the writing with an error.
    let _ = serde_json::to_writer(&mut out, v);
    head(&String::from_utf8_lossy(&out.0))
}

/// One problem. `message` is always our own text: names and texts that come from the caller
/// or from a file go to `got`, `candidates` and `detail`, so that nobody reads them as
/// instructions.
#[derive(Clone, Debug, PartialEq)]
pub struct OpError {
    pub code: Code,
    pub at: String,
    pub message: String,
    pub got: Option<String>,
    pub candidates: Vec<String>,
    pub usage: Option<String>,
    pub detail: Option<String>,
}
impl OpError {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            at: String::new(),
            message: message.into(),
            got: None,
            candidates: Vec::new(),
            usage: None,
            detail: None,
        }
    }
    pub fn got(mut self, v: &Value) -> Self {
        self.got = Some(shown(v));
        self
    }
    pub fn candidates<S: Into<String>>(mut self, names: impl IntoIterator<Item = S>) -> Self {
        self.candidates = names.into_iter().map(Into::into).collect();
        self
    }
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("code".into(), self.code.text().into());
        out.insert("message".into(), self.message.as_str().into());
        out.insert("retry".into(), self.code.retry().text().into());
        if !self.at.is_empty() {
            out.insert("at".into(), self.at.as_str().into());
        }
        for (key, text) in [
            ("got", &self.got),
            ("usage", &self.usage),
            ("detail", &self.detail),
        ] {
            if let Some(text) = text {
                out.insert(key.into(), text.as_str().into());
            }
        }
        if !self.candidates.is_empty() {
            out.insert("candidates".into(), json!(self.candidates));
        }
        Value::Object(out)
    }
}

/// Every problem of a request: the first ones in full, the others as a count.
#[derive(Debug, PartialEq)]
pub struct Errors {
    list: Vec<OpError>,
    more: usize,
    room: usize,
}
impl Default for Errors {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            more: 0,
            room: MAX_ERRORS,
        }
    }
}
impl Errors {
    /// `make` runs only while there is room for its result. A place that the result already has
    /// stays.
    pub fn add(&mut self, at: &At, make: impl FnOnce() -> OpError) {
        if self.room == 0 {
            self.more += 1;
            return;
        }
        self.room -= 1;
        let mut e = make();
        if e.at.is_empty() {
            e.at = at.to_string();
        }
        self.list.push(e);
    }
    pub fn list(&self) -> &[OpError] {
        &self.list
    }
    pub fn total(&self) -> usize {
        self.list.len() + self.more
    }
    /// An empty list with the same room, for one of several readings of a value.
    pub(crate) fn branch(&self) -> Self {
        Self {
            list: Vec::new(),
            more: 0,
            room: self.room,
        }
    }
    pub(crate) fn absorb(&mut self, branch: Self) {
        self.list.extend(branch.list);
        self.more += branch.more;
        self.room = branch.room;
    }
    pub(crate) fn set_usage(&mut self, from: usize, usage: &str) {
        for e in &mut self.list[from..] {
            e.usage = Some(usage.into());
        }
    }
    /// The answer to a request that changed nothing.
    pub fn to_json(&self) -> Value {
        let errors: Vec<_> = self.list.iter().map(OpError::to_json).collect();
        let mut out = json!({ "ok": false, "applied": false, "errors": errors });
        if self.more > 0 {
            out["more_errors"] = self.more.into();
        }
        out
    }
}
