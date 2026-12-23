//! `history.list`.

use super::{op, shared, Fail, Op, Reading, View};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<HistoryList>()];

args! {
    /// 戻せる版（revision）と、モデルごとの取消・やり直しの可否を返す
    pub struct HistoryList {
        /// 新しい順に返す版の数
        limit: Int<1, 32> = 10,
    }
}

impl Reading for HistoryList {
    const NAME: &'static str = "history.list";
    const RETURNS: &'static str = "{revision:int, checkpoints:[{revision:int,ops:[str],by:agent|human}], models:[{model:Model,can_undo:bool,can_redo:bool}]}";
    fn outputs(types: &mut Types) {
        shared!(types: Model);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let checkpoints = view.editor.checkpoints().into_iter();
        let checkpoints = checkpoints.take(self.limit as usize).map(|c| {
            let by = if c.ops.is_some() { "agent" } else { "human" };
            json!({ "revision": c.revision, "ops": c.ops.unwrap_or_default(), "by": by })
        });
        let models = view.doc().edit.models.iter().enumerate();
        let models = models.map(|(i, m)| {
            json!({ "model": view.model(i), "can_undo": m.history.undo_dirty,
                "can_redo": m.history.redo_dirty })
        });
        Ok(json!({
            "revision": view.opened.revision,
            "checkpoints": checkpoints.collect::<Vec<_>>(),
            "models": models.collect::<Vec<_>>(),
        }))
    }
}
