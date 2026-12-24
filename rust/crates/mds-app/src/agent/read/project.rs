//! `project.get`.

use super::{can_type, file_name, op, shared, Fail, Op, Reading, View};
use crate::agent::values::path;
use mds_agent::args;
use mds_agent::args::Types;
use mds_doc::ModelFile;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<ProjectGet>()];

args! {
    /// プロジェクト全体の要約を返す。最初に呼ぶ
    pub struct ProjectGet {}
}

impl Reading for ProjectGet {
    const NAME: &'static str = "project.get";
    const RETURNS: &'static str = "{revision:int, base:str, path:str|null, unsaved:bool, unsaved_model_files:[Model], mode:model|camera, frame:Frame, last_frame:Frame, render_size:[int,int], models:[{model:Model,name:str,file:str,missing:bool}], accessories:[{accessory:Acc,name:str}], playing:bool, job:{job:str,state:running|done|failed|cancelled,done:int,total:int}|null, can:Can, gui:GuiState|null, blocked?:[str]}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Acc Frame);
        can_type(types);
        types.insert(
            "GuiState",
            "起動中の画面の状態。画面がないときは null".into(),
        );
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let doc = view.doc();
        let p = &doc.pmm;
        let models = p.models.iter().zip(&doc.models).enumerate();
        let models = models.map(|(i, (m, file))| {
            json!({ "model": view.model(i), "name": m.name.text, "file": file_name(&m.path.text),
                "missing": matches!(file, ModelFile::Missing) })
        });
        let accessories = p.accessories.iter();
        let accessories = accessories
            .map(|a| json!({ "accessory": view.accessory(a.slot), "name": a.name.text }));
        // The document has one flag for all of its models.
        let edited = (0..p.models.len()).filter(|_| doc.edit.enhanced_model_dirty);
        view.block(&view.opened.source.blocked);
        Ok(json!({
            "revision": view.opened.revision,
            "base": view.opened.base,
            "path": view.editor.path.as_deref().map(path),
            "unsaved": view.editor.modified,
            "unsaved_model_files": edited.map(|i| view.model(i)).collect::<Vec<_>>(),
            "mode": mode(view),
            "frame": view.editor.current_frame(),
            "last_frame": p.timeline.last_registered_frame,
            "render_size": view.editor.output_size(),
            "models": models.collect::<Vec<_>>(),
            "accessories": accessories.collect::<Vec<_>>(),
            "playing": view.editor.playing(),
            "job": view.job.map(|job| job.status()),
            "can": view.can(),
            "gui": null,
        }))
    }
}

pub(super) fn mode(view: &View) -> &'static str {
    match crate::ui::timeline::camera_mode(view.doc()) {
        true => "camera",
        false => "model",
    }
}
