//! `selection.get`.

use super::{op, shared, Fail, Op, Reading, View};
use crate::agent::lines;
use crate::agent::sight::Sight;
use crate::ui::timeline::{active, camera_mode, marks, panel_in, selected_rows, Panel};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_doc::Track;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<SelectionGet>()];

args! {
    /// 画面で選択中のモデル、ボーン、モーフ、アクセサリ、キー、編集ツールを返す
    pub struct SelectionGet {
        /// 1 回に返すキーの数
        limit: Int<1, 1000> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

/// What is selected, but for the keys. `panel` is that of a window.
pub fn value(sight: &Sight, panel: Option<&Panel>) -> Value {
    let doc = sight.doc();
    let p = &doc.pmm;
    let model = active(doc);
    let (mut bones, mut primary, mut morphs) = (Vec::new(), None, [const { None }; 4]);
    if let Some(m) = model {
        let (names, selection) = (sight.bones(m), &p.models[m].selection);
        let chosen = p.models[m].bone_pose.iter().enumerate();
        bones = chosen
            .filter(|(_, b)| b.flags[2] != 0)
            .map(|(i, _)| names.label(i))
            .collect();
        let index = |i: i32, len: usize| usize::try_from(i).ok().filter(|i| *i < len);
        primary = index(selection.selected_bone, names.len()).map(|i| names.label(i));
        let names = sight.morphs(m);
        morphs = selection
            .selected_morphs
            .map(|i| index(i, names.len()).map(|i| names.label(i)));
    }
    let [eyebrow, eye, lip, other] = morphs;
    let id = model.map(|m| sight.model(m));
    let rows = panel.map(|panel| {
        let rows = selected_rows(doc, panel).into_iter();
        let rows = rows.map(|track| lines::label(sight, lines::of_shown(doc, track)));
        rows.collect::<Vec<_>>()
    });
    json!({
        "target": if camera_mode(doc) { Some("camera".into()) } else { id.clone() },
        "model": id,
        "bones": bones,
        "primary_bone": primary,
        "morphs": { "eyebrow": eyebrow, "eye": eye, "lip": lip, "other": other },
        // The PMM can name a slot without an accessory.
        "accessory": sight.handles.accessory(p.selected_accessory_slot),
        "rows": rows,
        "tool": match p.timeline.edit_mode {
            0 => "select",
            1 => "box",
            3 => "rotate",
            4 => "move",
            _ => "none",
        },
    })
}

impl Reading for SelectionGet {
    const NAME: &'static str = "selection.get";
    const RETURNS: &'static str = "{target:camera|Model, model:Model|null, bones:[Bone], primary_bone:Bone|null, morphs:{eyebrow:Morph|null, eye:Morph|null, lip:Morph|null, other:Morph|null}, accessory:Acc|null, rows:[Track]|null, tool:select|box|move|rotate|none, keys:[{track:Track, frames:[int]}], keys_total:int, next?:str}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Track Acc);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let mut out = value(view, panel_in(view.egui).as_ref());
        view.spend(&out);
        let doc = view.doc();
        let marks = marks(doc);
        let line = |track: Track| lines::of_shown(doc, track);
        let mut last = None;
        let page = view.page(&marks, self.limit, &self.cursor, |(track, frame)| {
            if last.replace(*track) != Some(*track) {
                view.spend(&json!({ "track": lines::label(view, line(*track)), "frames": [] }));
            }
            Ok(json!(frame))
        })?;
        let mut keys: Vec<Value> = Vec::new();
        let mut last = None;
        for ((track, _), frame) in marks[page.start..].iter().zip(page.items) {
            if last.replace(*track) != Some(*track) {
                keys.push(json!({ "track": lines::label(view, line(*track)), "frames": [] }));
            }
            let frames = keys.last_mut().and_then(|k| k["frames"].as_array_mut());
            frames
                .into_iter()
                .for_each(|frames| frames.push(frame.clone()));
        }
        out["keys"] = keys.into();
        out["keys_total"] = marks.len().into();
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}
