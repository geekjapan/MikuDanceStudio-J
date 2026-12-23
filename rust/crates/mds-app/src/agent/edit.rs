//! What the operations of one `edit` work on, and how several of them run as one.

use super::handles::{fail, Handles, Names};
use super::read::Source;
use super::Fail;
use crate::editor::Editor;
use crate::revision::Conn;
use crate::transact::{Refused, Tx};
use mds_agent::error::Code;
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_doc::Document;
use mds_formats::path::Access;
use serde_json::{json, Value};

/// The scene as the steps so far left it. Nothing of it is in the editor before the last one.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the first operations on it are those of AC-12")
)]
pub struct Draft<'a, 'd> {
    pub tx: &'a mut Tx<'d>,
    pub handles: &'a mut Handles,
    pub warnings: Vec<Value>,
}

/// The editor, for an operation that is the only one of its edit.
pub struct Stage<'a> {
    pub editor: &'a mut Editor,
    pub conn: &'a mut Conn,
    /// Kept only when the edit is.
    pub handles: Handles,
    pub access: &'a Access,
    /// What came from which file, each from its revision on.
    pub sources: &'a [(u64, Source)],
    /// Set when the scene is from another file now.
    pub source: Option<Source>,
    /// Set to end the session.
    pub closing: bool,
    pub warnings: Vec<Value>,
}

impl Stage<'_> {
    pub fn is_dry(&self) -> bool {
        self.conn.dry_run
    }

    pub fn refused(&self, refused: Refused) -> Fail {
        why(refused, self.editor, &self.handles)
    }
}

pub fn warning(code: &str, message: &str, at: Option<String>) -> Value {
    let mut warning = json!({ "code": code, "message": message });
    if let Some(at) = at {
        warning["at"] = at.into();
    }
    warning
}

pub type Step = Box<dyn FnOnce(&mut Draft) -> Result<Value, Fail>>;

/// Runs all of `steps`, or changes nothing and says which one failed, if it was one.
pub fn steps(
    editor: &mut Editor,
    conn: &mut Conn,
    handles: &mut Handles,
    steps: Vec<Step>,
) -> Result<Vec<Value>, (Option<usize>, Fail)> {
    let mut failed = None;
    let done = editor.transact(conn, |tx| {
        let mut results = Vec::new();
        for (i, step) in steps.into_iter().enumerate() {
            let mut draft = Draft {
                tx: &mut *tx,
                handles: &mut *handles,
                warnings: Vec::new(),
            };
            let done = step(&mut draft);
            let mut warnings = draft.warnings;
            let mut result = done.map_err(|e| {
                failed = Some((Some(i), e));
                String::new()
            })?;
            let lost = tx.dropped().len();
            if lost > 0 {
                let message = format!("画面上の値 {lost} 個は、キーに登録しなかったので残りません");
                warnings.push(warning("NOT_KEPT", &message, None));
            }
            result["changed"] = tx.close()?.into();
            result["warnings"] = warnings.into();
            results.push(result);
        }
        Ok(results)
    });
    done.map_err(|refused| match (refused, failed) {
        (Refused::Failed(_), Some(failed)) => failed,
        (refused, _) => (None, why(refused, editor, handles)),
    })
}

/// Why nothing may be edited now.
pub fn busy(editor: &Editor) -> Option<Fail> {
    let (code, message) = if editor.recording.is_some() {
        (Code::Recording, "録画が終わるまで待ちます")
    } else if editor.playing() {
        (Code::Playing, "再生が止まるまで待ちます")
    } else if editor.held {
        (Code::UiBusy, "人が操作しています。終わるまで待ちます")
    } else {
        return None;
    };
    Some(fail(code, "", message))
}

fn why(refused: Refused, editor: &Editor, handles: &Handles) -> Fail {
    let with = |code, message, detail| {
        let mut e = fail(code, "", message);
        e.detail = Some(detail);
        e
    };
    match refused {
        Refused::Busy => busy(editor).unwrap_or_else(|| fail(Code::Busy, "", "今は編集できません")),
        Refused::Conflict(scopes) => {
            let message = "読んだ後に、ほかの人が変えたものがあります。読み直し、その応答の base を edit に渡します";
            let mut e = fail(Code::Conflict, "", message);
            let names = scopes.iter().take(20);
            let names = names.map(|s| scope_name(*s, &editor.doc, handles));
            *e = e.candidates(names);
            e
        }
        Refused::Failed(detail) => with(Code::File, "場面を変えられません", detail),
        Refused::Panicked(detail) => {
            let message = "処理の途中で異常が起きました。同じ呼出しは、また失敗します";
            with(Code::Internal, message, detail)
        }
    }
}

/// What a caller has to read again, as it writes it itself.
fn scope_name(scope: Scope, doc: &Document, handles: &Handles) -> String {
    let model = |slot| handles.model(slot).unwrap_or(format!("slot {slot}"));
    let accessory = |slot| handles.accessory(slot).unwrap_or(format!("slot {slot}"));
    let of = |slot, line: &dyn Fn(usize) -> String| {
        let index = doc.pmm.models.iter().position(|m| m.slot == slot);
        format!("{} {}", model(slot), index.map_or("".into(), line))
    };
    let bone = |slot, bone: u32| {
        of(slot, &|m| {
            format!("bone:{}", Names::bones(doc, m).label(bone as usize))
        })
    };
    match scope {
        Scope::Objects => "objects".into(),
        Scope::Model(slot) => model(slot),
        Scope::Accessory(slot) | Scope::Shown(Shown::Accessory(slot)) => accessory(slot),
        Scope::Camera | Scope::Shown(Shown::Camera) => "camera".into(),
        Scope::Light | Scope::Shown(Shown::Light) => "light".into(),
        Scope::SelfShadow | Scope::Shown(Shown::SelfShadow) => "shadow".into(),
        Scope::Gravity | Scope::Shown(Shown::Gravity) => "gravity".into(),
        Scope::Media => "media".into(),
        Scope::Settings => "settings".into(),
        Scope::Playback => "playback".into(),
        Scope::KeyOptions => "keys.options".into(),
        Scope::Effects => "effects".into(),
        Scope::Shown(Shown::Bone(slot, i)) => bone(slot, i),
        Scope::Shown(Shown::Morph(slot, i)) => of(slot, &|m| {
            format!("morph:{}", Names::morphs(doc, m).label(i as usize))
        }),
        Scope::Shown(Shown::Ik(slot, _) | Shown::Parent(slot, _) | Shown::Visible(slot)) => {
            of(slot, &|_| "display".into())
        }
    }
}
