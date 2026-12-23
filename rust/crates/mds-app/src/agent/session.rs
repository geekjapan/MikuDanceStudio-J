//! One open scene, and the verbs a caller can use on it.

use super::handles::{fail, Handles};
use super::read::{file_fault, size, Gpu, Opened, View, ROOM};
use super::{ops, values, Fail, Op, Prepared};
use crate::editor::Editor;
use crate::file;
use crate::scene::read_model;
use mds_agent::args::{self, Types};
use mds_agent::error::{At, Code, Errors, OpError, Retry};
use mds_agent::rpc::Verb;
use mds_agent::spec::{self, Step};
use mds_doc::Command;
use mds_formats::path::{Access, Reason};
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

/// A scene without a window. One that did not open answers every call with why.
pub struct Session {
    scene: Result<Scene, Fail>,
    gpu: OnceCell<Option<Gpu>>,
}

struct Scene {
    editor: Editor,
    egui: egui::Context,
    access: Access,
    opened: Opened,
}

impl Session {
    /// Opens `project`, or a new scene, and reads nothing outside `access`.
    pub fn open(project: Option<&Path>, access: Access) -> Session {
        let scene = guarded(|| Session::load(project, access));
        Session {
            scene: scene.unwrap_or_else(|mut e| {
                if let Some(path) = project {
                    *e = e.got(&values::path(path));
                }
                Err(e)
            }),
            gpu: OnceCell::new(),
        }
    }

    fn load(project: Option<&Path>, access: Access) -> Result<Scene, Fail> {
        let scene = access.enter(|| match project {
            Some(path) => open_project(path),
            None => new_scene().map_err(|e| broken(e, None)),
        });
        let (mut editor, stamp, wave) = scene?;
        // What a window does before it shows the first frame. Without it no bone is where the keys
        // put it.
        let shown = access.enter(|| editor.pump(0));
        shown.map_err(|e| broken(e, project))?;
        let opened = Opened {
            handles: Handles::new(&editor.doc),
            revision: 1,
            base: format!("{:016x}.1", RandomState::new().hash_one(())),
            stamp,
            blocked: access.take_refused().into_iter().map(|r| r.path).collect(),
            wave,
        };
        Ok(Scene {
            editor,
            egui: egui::Context::default(),
            access,
            opened,
        })
    }

    /// The editor, and the context that holds the display switches of a window.
    pub fn scene(&self) -> Option<(&Editor, &egui::Context)> {
        let scene = self.scene.as_ref().ok()?;
        Some((&scene.editor, &scene.egui))
    }

    /// Answers `verb` with `{"ok":true,…}` or with the errors.
    pub fn call(&mut self, verb: Verb, params: &Value) -> Value {
        let answer = guarded(|| match verb {
            Verb::Read => self.read(params),
            Verb::Help => help(params, ROOM),
            _ => Err(only(fail(
                Code::BadArgs,
                "",
                "この動詞はまだ使えません。使えるのは read と help です",
            ))),
        });
        let answer = answer.unwrap_or_else(|e| Err(only(e)));
        answer.unwrap_or_else(|errors| errors.to_json())
    }

    fn read(&self, params: &Value) -> Result<Value, Errors> {
        let mut errors = Errors::default();
        let read = args::read::<spec::Read>("read", params, &At::Root, &mut errors);
        let summary = || Step {
            op: "project.get".into(),
            args: json!({}),
        };
        let steps = read.map(|r| r.reads.unwrap_or_else(|| vec![summary()]));
        let steps = steps.unwrap_or_default();
        let list = At::Key(&At::Root, "reads");
        let mut prepared: Vec<Option<Prepared>> = Vec::new();
        for (i, step) in steps.iter().enumerate() {
            let at = At::Index(&list, i);
            prepared.push(match ops().find(|op| op.name == step.op) {
                Some(op) => (op.prepare)(&step.args, &at, &mut errors),
                None => {
                    errors.add(&At::Key(&at, "op"), || unknown(&step.op));
                    None
                }
            });
        }
        if errors.total() > 0 {
            return Err(errors);
        }
        let scene = self.scene.as_ref().map_err(|e| only(e.clone()))?;
        let view = View::new(
            &scene.editor,
            &scene.egui,
            &scene.opened,
            &scene.access,
            &self.gpu,
        );
        let mut results = Vec::new();
        scene.access.enter(|| {
            for (i, (step, prepared)) in steps.iter().zip(prepared).enumerate() {
                let Some(prepared) = prepared else { continue };
                match view.run(&step.op, &step.args, prepared) {
                    Ok(result) => results.push(result),
                    Err(e) => errors.add(&At::Root, || placed(*e, &At::Index(&list, i), &step.op)),
                }
            }
        });
        if errors.total() > 0 {
            return Err(errors);
        }
        Ok(json!({ "ok": true, "base": scene.opened.base, "results": results }))
    }
}

/// `f`, or the fault that a panic in it is. The process goes on, with the edits that nobody saved.
fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, Fail> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|panic| {
        let mut e = fail(
            Code::Internal,
            "",
            "処理の途中で異常が起きました。同じ呼出しは、また失敗します",
        );
        let text = panic.downcast_ref::<String>().map(String::as_str);
        let text = text.or(panic.downcast_ref::<&str>().copied());
        e.detail = text.map(Into::into);
        e
    })
}

/// `e` of the operation `op`, whose arguments are at `at`.
fn placed(mut e: OpError, at: &At, op: &str) -> OpError {
    e.at = match e.at.as_str() {
        "" => at.to_string(),
        inner => format!("{at}.{inner}"),
    };
    if e.code.retry() == Retry::FixArgs {
        let op = ops().find(|o| o.name == op);
        e.usage = op.map(|op| (op.usage)(&mut Types::new()));
    }
    e
}

fn only(e: Fail) -> Errors {
    let mut errors = Errors::default();
    errors.add(&At::Root, || *e);
    errors
}

fn unknown(name: &str) -> OpError {
    let word = name.split_once('.').map_or(name, |(family, _)| family);
    let near = ops().filter(|op| op.name.split('.').any(|part| part == word));
    let e = OpError::new(
        Code::BadArgs,
        "この動詞にない操作です。help で一覧を見られます",
    );
    e.got(&json!(name)).candidates(near.map(|op| op.name))
}

/// The editor, the stamp of its file and the name of its sound.
type Fresh = (Editor, u64, Option<String>);

fn new_scene() -> Result<Fresh, String> {
    let mut editor = Editor::empty();
    // `Document::startup` alone has no light: every model would be black.
    editor.apply(Command::NewScene)?;
    editor.modified = false;
    Ok((editor, 0, None))
}

fn open_project(path: &Path) -> Result<Fresh, Fail> {
    let fault = |e: &std::io::Error| file_fault("", path, e);
    let data = mds_formats::path::read(path).map_err(|e| fault(&e))?;
    let changed = mds_formats::path::modified(path);
    let mut stamp = DefaultHasher::new();
    (path, data.len(), changed).hash(&mut stamp);
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut missing = Vec::new();
    let doc = file::load_with(&data, |stored| {
        let model = read_model(dir, stored).ok();
        if model.is_none() {
            missing.push(stored.to_owned());
        }
        model
    });
    // Before the fault of the load: a PMM 0001 does not load without its first model.
    if !missing.is_empty() {
        // A name that only Windows can read is refused elsewhere, and no flag helps there.
        let denied = |reason| reason == Reason::Outside || cfg!(windows) && reason == Reason::Name;
        let outside = Access::current().take_refused().into_iter();
        let outside = outside.filter(|r| denied(r.reason));
        let outside: Vec<_> = outside.map(|r| r.path.display().to_string()).collect();
        let (code, message, files) = match outside.is_empty() {
            true => (
                Code::File,
                "PMM が使うモデルを読めません。--project なしで起動し、file.inspect で PMM の models を調べます",
                missing,
            ),
            false => (
                Code::PathDenied,
                "PMM が使うモデルが、読取りを許可したフォルダーの外です。起動時の --read-root で許可します",
                outside,
            ),
        };
        let mut e = fail(code, "", message);
        *e = e.got(&values::path(path));
        e.detail = Some(files.join("\n"));
        return Err(e);
    }
    let doc = doc.map_err(|e| broken(e, Some(path)))?;
    let wave = Some(&doc.pmm.wave).filter(|w| w.enabled != 0);
    let wave = wave.map(|w| w.path.text.clone());
    let editor = Editor::open_document(path, doc, false).map_err(|e| broken(e, Some(path)))?;
    Ok((editor, stamp.finish(), wave))
}

fn broken(detail: String, path: Option<&Path>) -> Fail {
    let mut e = fail(Code::UnsupportedFile, "", "場面を開けません");
    if let Some(path) = path {
        *e = e.got(&values::path(path));
    }
    e.detail = Some(detail);
    e
}

/// The arguments of the verbs that work, for a caller without the descriptions of the MCP tools.
fn verbs() -> Value {
    let types = &mut Types::new();
    json!({
        "read": args::usage::<spec::Read>("read", types),
        "help": args::usage::<spec::Help>("help", types),
    })
}

/// The operations asked for, in full as far as they go into `room`.
fn help(params: &Value, room: usize) -> Result<Value, Errors> {
    let mut errors = Errors::default();
    let help = args::read::<spec::Help>("help", params, &At::Root, &mut errors).ok_or(errors)?;
    if help
        == (spec::Help {
            ops: None,
            search: None,
        })
    {
        let list: Vec<_> = ops().map(short).collect();
        return Ok(json!({ "ok": true, "verbs": verbs(), "ops": list }));
    }
    let mut errors = Errors::default();
    let names = help.ops.unwrap_or_default();
    let list = At::Key(&At::Root, "ops");
    for (i, name) in names.iter().enumerate() {
        if !ops().any(|op| op.name == name) {
            errors.add(&At::Index(&list, i), || OpError {
                code: Code::NotFound,
                ..unknown(name)
            });
        }
    }
    if errors.total() > 0 {
        return Err(errors);
    }
    let word = help.search.map(|word| word.to_lowercase());
    let found = |op: &&Op| {
        let text = || {
            let usage = (op.usage)(&mut Types::new());
            format!("{} {} {usage} {}", op.name, op.about(), op.returns).to_lowercase()
        };
        names.iter().any(|name| name == op.name)
            || word.as_ref().is_some_and(|word| text().contains(word))
    };
    let found: Vec<_> = ops().filter(found).collect();
    let mut shown: Vec<_> = found.iter().map(|op| short(op)).collect();
    let mut types = Types::new();
    let mut length = size(&json!(shown));
    let mut out = json!({ "ok": true });
    for (op, shown) in found.iter().zip(&mut shown) {
        let mut known = types.clone();
        (op.outputs)(&mut known);
        let mut whole = shown.clone();
        whole["usage"] = (op.usage)(&mut known).into();
        whole["returns"] = op.returns.into();
        whole["when"] = "いつでも".into();
        length += size(&whole) - size(shown) + size(&json!(known)) - size(&json!(types));
        if length > room {
            let message = "長いので、usage と returns は途中の操作までです。残りは、ops に名前を渡して調べます";
            out["warnings"] = json!([{ "code": "TRUNCATED", "message": message, "at": "ops" }]);
            break;
        }
        (*shown, types) = (whole, known);
    }
    out["ops"] = shown.into();
    out["types"] = json!(types);
    Ok(out)
}

/// What a list of operations says of one.
fn short(op: &Op) -> Value {
    json!({ "op": op.name, "verb": op.verb.name(), "about": op.about() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_leaves_out_the_forms_that_do_not_fit() {
        let look = json!({ "search": "a" });
        let whole = help(&look, usize::MAX).unwrap();
        assert!(whole.get("warnings").is_none());
        let some = help(&look, 6000).unwrap();
        // The warning comes on top.
        assert!(size(&some) < 6400, "{}", size(&some));
        assert_eq!(some["warnings"][0]["code"], "TRUNCATED");
        let (some, whole) = [&some, &whole].map(|v| v["ops"].as_array().unwrap()).into();
        assert_eq!(some.len(), whole.len());
        let full = some.iter().zip(whole).take_while(|(a, b)| a == b).count();
        assert!((1..some.len()).contains(&full), "{full}");
        for (some, whole) in some.iter().zip(whole).skip(full) {
            assert_eq!(
                (&some["op"], &some["about"]),
                (&whole["op"], &whole["about"])
            );
            assert!(some.get("usage").is_none());
        }
    }
}
