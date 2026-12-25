//! The cases that show that the operations work: one file for each pull request, with one line
//! here.

pub mod ac10;
mod ac10_values;
pub mod ac11;
pub mod ac12;
pub mod ac13;
pub mod ac14;
pub mod ac15;
pub mod ac16;
pub mod ac17;
pub mod ac18;
pub mod ac19;
pub mod ac20;
pub mod ac21;
pub mod ac22;
pub mod ac23;
pub mod ac24;
mod ac_f1;
pub mod commands;
pub mod extras;

use mds_agent::rpc::Verb;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

pub fn cases() -> impl Iterator<Item = &'static Case> {
    [
        ac10::CASES,
        ac11::CASES,
        ac12::CASES,
        ac13::CASES,
        ac14::CASES,
        ac15::CASES,
        ac16::CASES,
        ac17::CASES,
        ac18::CASES,
        ac19::CASES,
        ac20::CASES,
        ac22::CASES,
        ac23::CASES,
        ac24::CASES,
    ]
    .into_iter()
    .flatten()
}

pub fn elsewhere() -> impl Iterator<Item = &'static Elsewhere> {
    [
        ac10::ELSEWHERE,
        ac11::ELSEWHERE,
        ac12::ELSEWHERE,
        ac13::ELSEWHERE,
        ac14::ELSEWHERE,
        ac15::ELSEWHERE,
        ac16::ELSEWHERE,
        ac17::ELSEWHERE,
        ac18::ELSEWHERE,
        ac19::ELSEWHERE,
        ac20::ELSEWHERE,
        ac21::ELSEWHERE,
        ac22::ELSEWHERE,
        ac23::ELSEWHERE,
        ac24::ELSEWHERE,
    ]
    .into_iter()
    .flatten()
}

/// Dialog controls whose argument changes nothing here, in `row`, with the reason.
pub const WITHOUT_EFFECT: &[Elsewhere] = ac20::WITHOUT_EFFECT;

/// One operation on a copy of some fixtures.
pub struct Case {
    /// The rows of the GUI inventory and the dialog controls that it stands in for.
    pub rows: &'static [&'static str],
    pub fields: &'static [&'static str],
    pub verb: Verb,
    pub edits: bool,
    /// Of `tests/fixtures/rust`; a `*` at the end takes all that start so.
    pub files: &'static [&'static str],
    pub project: Option<&'static str>,
    /// What a person did in the project before the session began.
    pub person: Option<fn(&mut mds_app::editor::Editor)>,
    /// The edits that come before this one, each with one operation.
    pub before: &'static [&'static str],
    /// The session was started with `--allow-overwrite`.
    pub overwrite: bool,
    /// The operation with its arguments. `{dir}` is the folder of the copies.
    pub args: &'static str,
    /// Looks at the result.
    pub check: fn(&Value),
}

impl Case {
    /// A reading. The rest is up to `..`.
    pub const READ: Case = Case {
        rows: &[],
        fields: &[],
        verb: Verb::Read,
        edits: false,
        files: &["swing600.pmm", "chain8*", "morph4.pmx"],
        project: Some("swing600.pmm"),
        person: None,
        before: &[],
        overwrite: false,
        args: "",
        check: |_| {},
    };

    /// An edit or an export.
    pub const EDIT: Case = Case {
        verb: Verb::Edit,
        edits: true,
        ..Case::READ
    };
}

/// A pair of a row and an operation that no case can show, with who shows it or why nobody can.
#[derive(Clone, Copy)]
pub struct Elsewhere {
    pub row: &'static str,
    pub op: &'static str,
    pub why: &'static str,
}

/// Something in the sources, with the operations that do it or the reason why none does.
pub struct Extra {
    pub what: &'static str,
    pub ops: &'static [&'static str],
    pub why: &'static str,
}

/// A folder with copies of fixtures, removed at the end.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(name: &str, files: &[&str]) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let id = std::process::id();
        let dir = std::env::temp_dir().join(format!("mds-agent-{id}-{number}-{name}"));
        std::fs::create_dir_all(&dir).unwrap();
        // As the answers will name it.
        let scratch = Scratch(dir.canonicalize().unwrap());
        for pattern in files {
            scratch.copy(pattern);
        }
        scratch
    }

    fn copy(&self, pattern: &str) {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        let from = fixtures.join(pattern);
        let start = from.file_name().unwrap().to_str().unwrap();
        let mut found = false;
        for file in std::fs::read_dir(from.parent().unwrap()).unwrap() {
            let file = file.unwrap();
            let name = file.file_name().into_string().unwrap();
            let fits = match start.strip_suffix('*') {
                Some(start) => name.starts_with(start),
                None => name == start,
            };
            if fits && file.path().is_file() {
                std::fs::copy(file.path(), self.0.join(name)).unwrap();
                found = true;
            }
        }
        assert!(found, "no fixture {pattern}");
    }

    /// `text` with the name of this folder for `{dir}`.
    pub fn fill(&self, text: &str) -> String {
        let dir = serde_json::to_string(&self.0).unwrap();
        text.replace("{dir}", dir.trim_matches('"'))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A project with `chain8.pmx` as its only model.
pub fn one_model(scratch: &Scratch) -> PathBuf {
    let path = scratch.0.join("one.pmm");
    let mut editor = mds_app::editor::Editor::empty();
    editor.apply(mds_doc::Command::NewScene).unwrap();
    editor.load_model(&scratch.0.join("chain8.pmx")).unwrap();
    editor.save_as(&path).unwrap();
    path
}
