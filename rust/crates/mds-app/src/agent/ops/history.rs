//! `history.undo`, `history.redo` and `history.restore`. `history.list` is a reading.

use super::super::handles::fail;
use super::{alone, Alone, Fail, Op, Stage};
use crate::agent::read::shared;
use mds_agent::args;
use mds_agent::args::{Int, Types, INT_MAX, INT_MIN};
use mds_agent::error::Code;
use mds_agent::spec::Model;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[
    alone::<HistoryUndo>(),
    alone::<HistoryRedo>(),
    alone::<HistoryRestore>(),
];

args! {
    /// モデルのボーン編集を GUI の取消と同じ単位で戻す。フレームが移ることがある
    pub struct HistoryUndo {
        /// モデル
        model: Option<Model>,
        /// 戻す回数
        steps: Int<1, 30> = 1,
    }
    /// history.undo で戻したボーン編集をやり直す
    pub struct HistoryRedo {
        /// モデル
        model: Option<Model>,
        /// やり直す回数
        steps: Int<1, 30> = 1,
    }
    /// エージェントの編集を、指定した revision より後の分だけまとめて戻す
    pub struct HistoryRestore {
        /// history.list か、前の応答の revision
        revision: Int<INT_MIN, INT_MAX>,
    }
}

impl Alone for HistoryUndo {
    const NAME: &'static str = "history.undo";
    const RETURNS: &'static str =
        "{changed:bool, undone:int, frame:Frame, can_undo:bool, can_redo:bool}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        turn(stage, &self.model, true, self.steps)
    }
}

impl Alone for HistoryRedo {
    const NAME: &'static str = "history.redo";
    const RETURNS: &'static str =
        "{changed:bool, redone:int, frame:Frame, can_undo:bool, can_redo:bool}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        turn(stage, &self.model, false, self.steps)
    }
}

fn turn(stage: &mut Stage, model: &Option<Model>, undo: bool, steps: i64) -> Result<Value, Fail> {
    let i = stage.handles.find_model(&stage.editor.doc, model)?;
    let slot = stage.editor.doc.pmm.models[i].slot;
    let dropped = match undo {
        true => 0,
        false => stage.editor.doc.dropped_by_redo(slot, steps as u32).len(),
    };
    let turned = (stage.editor).turn_back(stage.conn, slot, undo, steps as u32);
    let (done, doc) = turned.map_err(|e| stage.refused(e))?;
    if dropped > 0 {
        let message = format!(
            "キーのやり直しで画面がキーの値に戻り、登録していない値が {dropped} 件消えました。必要なら history.restore で前の revision へ戻せます"
        );
        stage.warn("UNREGISTERED_LOST", &message, "model");
    }
    let ring = &doc.edit.models[i].history;
    let mut out = json!({
        "changed": done > 0,
        "frame": doc.pmm.timeline.current_frame,
        "can_undo": ring.undo_dirty,
        "can_redo": ring.redo_dirty,
    });
    out[if undo { "undone" } else { "redone" }] = done.into();
    Ok(out)
}

impl Alone for HistoryRestore {
    const NAME: &'static str = "history.restore";
    const RETURNS: &'static str = "{changed:bool, revision:int, restored:int, frame:Frame}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        let known = stage.editor.within_reach();
        let Some(revision) = u64::try_from(self.revision)
            .ok()
            .filter(|r| known.contains(r))
        else {
            let near = stage.editor.checkpoints().into_iter().take(20);
            let message = "その revision へは戻れません。history.list で戻せるものを調べます";
            let mut e = fail(Code::NotFound, "revision", message);
            *e = e
                .got(&json!(self.revision))
                .candidates(near.map(|c| c.revision.to_string()));
            return Err(e);
        };
        let back = stage.editor.revert_to(stage.conn, revision);
        let (restored, frame) = back.map_err(|refused| {
            let mut e = stage.refused(refused);
            if e.code == Code::Conflict {
                e.message =
                    "戻す編集の後に、ほかの人が同じものを変えました。何も戻していません。人が戻した編集をもう一度入れるには、読み直し、その応答の base を渡します".into();
            }
            e
        })?;
        if restored > 0 {
            let then = stage
                .sources
                .iter()
                .rev()
                .find(|(from, _)| *from <= revision);
            stage.source = then.map(|(_, source)| source.clone());
        }
        Ok(json!({
            "changed": restored > 0,
            "revision": stage.editor.revision(),
            "restored": restored,
            "frame": frame,
        }))
    }
}
