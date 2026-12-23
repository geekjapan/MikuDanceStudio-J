//! `bone.list`.

use super::{op, shared, Fail, Op, Reading, View};
use crate::agent::values::{real, reals};
use crate::ui::timeline::{bone_groups, keys_in};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::spec::Model;
use mds_doc::{ModelFile, Track};
use mds_pose::model::{flag, kind};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<BoneList>()];

args! {
    /// 選ぶボーン。edited は登録していない値がある、keyed は先頭以外のキーがある、physics は物理で動く、
    /// outside_parent は外部親を受けられるボーン
    pub enum BoneFilter {
        "edited" => Edited,
        "keyed" => Keyed,
        "movable" => Movable,
        "ik" => Ik,
        "physics" => Physics,
        "outside_parent" => OutsideParent,
    }
    /// ボーンの一覧(番号、名前、親、できる操作)を返す
    pub struct BoneList {
        /// モデル
        model: Option<Model>,
        /// 名前。* は任意の文字列に合う
        names: Option<Vec<String>>,
        /// 選ぶボーン
        only: Option<BoneFilter>,
        /// 初期位置、軸、付与なども返す
        detail: bool = false,
        /// 1 回に返す数
        limit: Int<1, 500> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

impl Reading for BoneList {
    const NAME: &'static str = "bone.list";
    const RETURNS: &'static str = "{model:Model, bones:[{index:int, name:str, track:Track, name_en?:str, pmm_name?:str, parent:int|null, movable:bool, ik:bool, physics:bool, visible:bool, group:str|null, rest_position?:Vec3, fixed_axis?:Vec3, local_axes?:[Vec3], append?:{bone:Bone, ratio:real, rotation:bool, translation:bool}, outside_parent?:bool, can_be_parent?:bool}], total:int, next?:str}";

    fn outputs(types: &mut Types) {
        shared!(types: Model Track Vec3 Bone);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let doc = view.doc();
        let m = view.opened.handles.find_model(doc, &self.model)?;
        let names = view.bones(m);
        let posed = &view.posed(m)?.bones;
        let mut chosen = Vec::new();
        for i in (0..names.len()).filter(|&i| names.wanted(i, &self.names)) {
            let fits = match self.only {
                None => true,
                Some(BoneFilter::Edited) => view.is_unregistered(m, i)?,
                Some(BoneFilter::Keyed) => keys_in(doc, Some(m), Track::Bone(i as u32)).len() > 1,
                Some(BoneFilter::Movable) => is_movable(view, m, i),
                Some(BoneFilter::Ik) => is_ik(view, m, i),
                Some(BoneFilter::Physics) => view.is_physical(m, i),
                Some(BoneFilter::OutsideParent) => takes_outside_parent(&posed[i]),
            };
            if fits {
                chosen.push(i);
            }
        }
        let groups = bone_groups(doc, m);
        let english = doc.models[m].english_names().map(|e| e.lists);
        let page = view.page(&chosen, self.limit, &self.cursor, |&i| {
            let b = &posed[i];
            let group = groups
                .iter()
                .find(|(_, bones, _)| bones.contains(&(i as u32)));
            let label = names.label(i);
            let mut out = json!({
                "index": i,
                "name": names.full(i),
                "track": format!("bone:{label}"),
                "parent": usize::try_from(b.parent).ok(),
                "movable": is_movable(view, m, i),
                "ik": is_ik(view, m, i),
                "physics": view.is_physical(m, i),
                "visible": b.flags & flag::VISIBLE != 0,
                "group": group.map(|(name, _, _)| name),
            });
            let english = english.as_ref().and_then(|[bones, ..]| bones.get(i));
            if let Some(name) = english.filter(|name| !name.is_empty()) {
                out["name_en"] = json!(name);
            }
            if let Some(cut) = names.cut(i) {
                out["pmm_name"] = cut.into();
            }
            if self.detail {
                detail(view, m, i, &mut out);
            }
            Ok(out)
        })?;
        let mut out = json!({ "model": view.model(m), "bones": page.items, "total": chosen.len() });
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

fn detail(view: &View, m: usize, i: usize, out: &mut Value) {
    let Ok(posed) = view.posed(m) else { return };
    let b = &posed.bones[i];
    out["rest_position"] = reals(&b.position);
    if b.flags & flag::FIXED_AXIS != 0 || b.kind == kind::FIXED_AXIS {
        out["fixed_axis"] = reals(&b.axis);
    }
    if let ModelFile::Pmx(p) = &view.doc().models[m] {
        let bone = &p.bones[i];
        if bone.flags & 0x800 != 0 {
            out["local_axes"] = bone.local_axes.iter().map(|a| reals(a)).collect();
        }
        if let Ok(parent) = usize::try_from(bone.inherit_parent) {
            if bone.flags & flag::INHERIT_MASK != 0 {
                out["append"] = json!({ "bone": view.bones(m).label(parent),
                    "ratio": real(bone.inherit_ratio),
                    "rotation": bone.flags & flag::ROT_INHERIT != 0,
                    "translation": bone.flags & flag::TRANS_INHERIT != 0 });
            }
        }
    }
    out["outside_parent"] = takes_outside_parent(b).into();
    out["can_be_parent"] = view.is_operable(m, i).into();
}

fn takes_outside_parent(b: &mds_pose::model::Bone) -> bool {
    b.kind == kind::MOVE || b.kind == kind::IK
}

/// Whether the window lets a person move the bone. A PMD says it by the kind.
pub(super) fn is_movable(view: &View, m: usize, i: usize) -> bool {
    match &view.doc().models[m] {
        ModelFile::Pmx(p) => p.bones[i].flags & flag::MOVABLE != 0,
        _ => view
            .posed(m)
            .is_ok_and(|m| takes_outside_parent(&m.bones[i])),
    }
}

fn is_ik(view: &View, m: usize, i: usize) -> bool {
    let mut chains = view.doc().pmm.models[m].ik_bones.iter();
    chains.any(|&bone| usize::try_from(bone) == Ok(i))
}
