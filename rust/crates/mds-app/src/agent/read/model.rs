//! `model.get`.

use super::{comment, model_file, op, parts, shared, Fail, Op, Reading, View};
use crate::agent::values::{path, real};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::spec::Model;
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_doc::ModelFile;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<ModelGet>()];

args! {
    /// 返す部分。ik は IK の入切、outside_parents は外部親、english は英名とコメント、toons はトゥーン、
    /// groups は表示枠
    pub enum ModelPart {
        "ik" => Ik,
        "outside_parents" => OutsideParents,
        "english" => English,
        "toons" => Toons,
        "groups" => Groups,
    }
    /// モデル 1 体の状態(表示、IK、外部親、描画順、欠損)と、求めれば英名、トゥーン、表示枠を返す
    pub struct ModelGet {
        /// モデル
        model: Option<Model>,
        /// 返す部分
        include: Option<Vec<ModelPart>> = ["ik", "outside_parents"],
        /// 1 回に返す英名と表示枠の数
        limit: Int<1, 500> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

impl Reading for ModelGet {
    const NAME: &'static str = "model.get";
    const RETURNS: &'static str = "{model:Model, name:str, name_en:str, path:str, format:pmd|pmx|null, missing:bool, bones:int, morphs:int, visible:bool, shadow:bool, additive:bool, edge_thickness:real, draw_index:int, calculate_index:int, last_frame:Frame, ik?:[IkSwitch], outside_parents?:[{bone:Bone|root, parent:OutsideParent}], english?:EnglishNames, toons?:[ToonFile], groups?:[{group:str, name:str, bones:int}], file_dirty:bool, next?:str}";

    fn outputs(types: &mut Types) {
        shared!(types: Model Frame IkSwitch Bone OutsideParent EnglishNames ToonFile);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let doc = view.doc();
        let m = view.opened.handles.find_model(doc, &self.model)?;
        let (model, file) = (&doc.pmm.models[m], &doc.models[m]);
        let mut out = json!({
            "model": view.model(m),
            "name": model.name.text,
            "name_en": model.name_en.text,
            "path": path(&model_file(doc, view.editor.mme.dir(), m)),
            "format": match file {
                ModelFile::Pmd(_) => Some("pmd"),
                ModelFile::Pmx(_) => Some("pmx"),
                ModelFile::Missing => None,
            },
            "missing": matches!(file, ModelFile::Missing),
            "bones": model.bone_names.len(),
            "morphs": model.morph_names.len(),
            "visible": model.selection.load_complete != 0,
            "shadow": model.toon != 0,
            "additive": model.post_load != 0,
            "edge_thickness": real(model.edge_scale),
            "draw_index": model.selection.combo_index.saturating_sub(1),
            "calculate_index": model.display_order,
            "last_frame": model.selection.max_frame,
            "file_dirty": doc.has_unsaved_file(m),
        });
        view.sees([Scope::Shown(Shown::Visible(model.slot))]);
        let mut listed = Vec::new();
        let usual = [ModelPart::Ik, ModelPart::OutsideParents];
        for part in parts(&self.include, &usual) {
            let (key, value) = match part {
                ModelPart::Ik => {
                    let all = 0..model.ik_pose.len() as u32;
                    view.sees(all.map(|i| Scope::Shown(Shown::Ik(model.slot, i))));
                    ("ik", ik(view, m))
                }
                ModelPart::OutsideParents => {
                    let all = 0..model.selector_pose.len() as u32;
                    view.sees(all.map(|i| Scope::Shown(Shown::Parent(model.slot, i))));
                    ("outside_parents", outside_parents(view, m))
                }
                ModelPart::English => (
                    "english",
                    english(view, m, self.cursor.is_none(), &mut listed),
                ),
                ModelPart::Toons => ("toons", toons(file)),
                ModelPart::Groups => {
                    listed.extend(groups(file).into_iter().map(|g| ("/groups", g)));
                    ("groups", json!([]))
                }
            };
            out[key] = value;
        }
        view.spend(&out);
        let page = view.page(&listed, self.limit, &self.cursor, |(_, v)| Ok(v.clone()))?;
        for ((list, _), value) in listed[page.start..].iter().zip(page.items) {
            let list = out.pointer_mut(list).and_then(Value::as_array_mut);
            list.into_iter().for_each(|list| list.push(value.clone()));
        }
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

fn ik(view: &View, m: usize) -> Value {
    let model = &view.doc().pmm.models[m];
    let switches = model.ik_bones.iter().zip(&model.ik_pose).enumerate();
    let switches = switches.map(|(i, (&bone, on))| {
        let before = model.ik_bones[..i].iter().filter(|b| **b == bone);
        json!({ "bone": view.bones(m).label(bone.max(0) as usize), "enabled": *on != 0,
            "chain": before.count() })
    });
    switches.collect()
}

/// Only what is attached now: a large model has hundreds of bones that could be.
fn outside_parents(view: &View, m: usize) -> Value {
    let model = &view.doc().pmm.models[m];
    let all = model.selector_bones.iter().zip(&model.selector_pose);
    let all = all.map(|(&bone, &[_, _, to, to_bone])| (bone, view.outside_parent([to, to_bone])));
    let attached = all.filter(|(_, parent)| !parent.is_null());
    let attached = attached
        .map(|(bone, parent)| json!({ "bone": view.child_bone(m, bone), "parent": parent }));
    attached.collect()
}

/// The lists of a model that are long, item by item, each with the place of its list.
type Listed = Vec<(&'static str, Value)>;

/// The names go to `listed`, and only the first page has the comment.
fn english(view: &View, m: usize, first: bool, listed: &mut Listed) -> Value {
    let doc = view.doc();
    let mut out = json!({ "name": doc.pmm.models[m].name_en.text });
    let Some(names) = doc.models[m].english_names() else {
        return out;
    };
    let [bones, morphs, groups] = names.lists;
    let given = |list: Vec<String>| {
        let list = list.into_iter().enumerate();
        list.filter(|(_, name)| !name.is_empty())
    };
    if first {
        out["comment"] = comment(view, &names.comment, "english.comment").into();
    }
    for list in ["bones", "morphs", "groups"] {
        out[list] = json!([]);
    }
    listed.extend(given(bones).map(|(i, name)| {
        let name = json!({ "bone": view.bones(m).label(i), "name": name });
        ("/english/bones", name)
    }));
    listed.extend(given(morphs).map(|(i, name)| {
        // The list leaves out the first morph.
        let name = json!({ "morph": view.morphs(m).label(i + 1), "name": name });
        ("/english/morphs", name)
    }));
    listed.extend(given(groups).map(|(i, name)| {
        let name = json!({ "group": format!("#{i}"), "name": name });
        ("/english/groups", name)
    }));
    out
}

fn toons(file: &ModelFile) -> Value {
    let ModelFile::Pmd(p) = file else {
        return json!([]);
    };
    let toons = p.extension.iter().flat_map(|e| &e.toon_textures);
    let toons = toons.enumerate();
    toons
        .map(|(i, toon)| json!({ "slot": i + 1, "file": toon.text }))
        .collect()
}

/// The Japanese names of the groups that a person can rename.
pub fn group_names(file: &ModelFile) -> Vec<&str> {
    match file {
        ModelFile::Pmx(p) => p.frames.iter().skip(2).map(|f| &*f.name.text).collect(),
        ModelFile::Pmd(p) => p.bone_groups.iter().map(|name| &*name.text).collect(),
        ModelFile::Missing => Vec::new(),
    }
}

/// The groups that a person can rename, under the numbers of the English names.
fn groups(file: &ModelFile) -> Vec<Value> {
    let bones = |i: usize| match file {
        ModelFile::Pmx(p) => {
            let entries = p.frames[i + 2].entries.iter();
            entries.filter(|e| e.0 == 0).count()
        }
        ModelFile::Pmd(p) => {
            let bones = p.bone_frames.iter();
            bones.filter(|b| usize::from(b.group) == i + 1).count()
        }
        ModelFile::Missing => 0,
    };
    let names = group_names(file).into_iter().enumerate();
    let group = |(i, name)| json!({ "group": format!("#{i}"), "name": name, "bones": bones(i) });
    names.map(group).collect()
}
