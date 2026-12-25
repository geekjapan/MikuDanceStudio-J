//! `pose.get`.

use super::{op, shared, Fail, Op, Reading, View};
use crate::agent::handles::fail;
use crate::agent::values::{bone_degrees, reals};
use mds_agent::args::{Check, Int, Rule, Types};
use mds_agent::spec::{Bone, Frame, Model};
use mds_agent::{args, error::Code};
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_math::{Mat4, Quat};
use mds_pose::model::Bone as Posed;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<PoseGet>()];

const WORLD_IS_SHOWN: Rule = Rule::Check(Check {
    schema: r#"{"if":{"properties":{"world":{"const":true}},"required":["world"]},
        "then":{"properties":{"source":{"const":"displayed"}}}}"#,
    holds: |v| v["world"] != true || v["source"] == "displayed",
    message: "world は source が displayed のときだけ使えます",
});

args! {
    /// 読む姿勢。edited は編集中の値、keyed は frame のキーから求めた値、displayed は IK、付与、
    /// 物理を含む画面の姿勢
    pub enum PoseSource {
        "edited" => Edited,
        "keyed" => Keyed,
        "displayed" => Displayed,
    }
    /// 返すボーン。changed は初期姿勢と違うもの
    pub enum PoseBones {
        "changed" => Changed,
        "all" => All,
        _ => Some(Vec<Bone>),
    }
    /// ボーンの姿勢を返す。既定は初期姿勢と違うボーンだけ
    pub struct PoseGet where [
        Rule::When { field: "source", is: "keyed", or_absent: false, needs: &["frame"], bars: &[] },
        Rule::When { field: "source", is: "edited", or_absent: false, needs: &[], bars: &["frame"] },
        Rule::When { field: "source", is: "displayed", or_absent: false, needs: &[], bars: &["frame"] },
        WORLD_IS_SHOWN,
    ] {
        /// 読む姿勢
        source: PoseSource,
        /// モデル
        model: Option<Model>,
        /// 返すボーン
        bones: PoseBones = "changed",
        /// source が keyed のときのフレーム
        frame: Option<Frame>,
        /// source が displayed のとき、場面の中の位置も返す
        world: bool = false,
        /// 1 回に返す数
        limit: Int<1, 500> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

type Pose = ([f32; 3], [f32; 4]);

impl Reading for PoseGet {
    const NAME: &'static str = "pose.get";
    const RETURNS: &'static str = "{model:Model, source:edited|keyed|displayed, frame:Frame, poses:[{bone:Bone, index:int, position:Vec3, rotation_deg:Vec3, rotation_quat:Quat, unregistered?:bool, world_position?:Vec3}], stale?:bool, total:int, next?:str}";

    fn outputs(types: &mut Types) {
        shared!(types: Model Frame Bone Vec3 Quat);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let m = view.opened.handles.find_model(view.doc(), &self.model)?;
        let names = view.bones(m);
        let now = view.editor.current_frame();
        let (source, frame) = match self.source {
            PoseSource::Edited => ("edited", now),
            PoseSource::Keyed => ("keyed", self.frame.map_or(now, |f| f as u32)),
            PoseSource::Displayed => ("displayed", view.editor.shown_frame()),
        };
        let poses: Vec<Pose> = match self.source {
            PoseSource::Edited => {
                let bones = view.doc().pmm.models[m].bone_pose.iter();
                bones.map(|b| (b.translation, b.rotation)).collect()
            }
            PoseSource::Keyed => {
                let keyed = view.keyed(m, frame)?;
                let bones = keyed.bones.iter();
                bones.map(|b| (b.translation, b.rotation)).collect()
            }
            PoseSource::Displayed => {
                let bones = &view.posed(m)?.bones;
                let shown = (0..bones.len()).map(|i| displayed(bones, i));
                shown
                    .collect::<Option<_>>()
                    .ok_or_else(|| fail(Code::Internal, "", "画面の姿勢がまだ計算されていません"))?
            }
        };
        let chosen: Vec<usize> = match &self.bones {
            PoseBones::All => (0..names.len()).collect(),
            PoseBones::Changed => {
                let rest = ([0.0; 3], [0.0, 0.0, 0.0, 1.0]);
                let moved = |i: &usize| {
                    super::differs(&poses[*i].0, &rest.0) || super::turned(poses[*i].1, rest.1)
                };
                (0..names.len()).filter(moved).collect()
            }
            PoseBones::Some(bones) => {
                let find = |(i, bone): (usize, &Bone)| {
                    names.find(&bone.0, bone.number()).map_err(|mut e| {
                        e.at = format!("bones[{i}]");
                        e
                    })
                };
                bones
                    .iter()
                    .enumerate()
                    .map(find)
                    .collect::<Result<_, _>>()?
            }
        };
        let slot = view.doc().pmm.models[m].slot;
        let page = view.page(&chosen, self.limit, &self.cursor, |&i| {
            if matches!(self.source, PoseSource::Edited) {
                view.sees([Scope::Shown(Shown::Bone(slot, i as u32))]);
            }
            let (position, rotation) = poses[i];
            let mut out = json!({
                "bone": names.label(i),
                "index": i,
                "position": reals(&position),
                "rotation_deg": bone_degrees(rotation),
                "rotation_quat": reals(&rotation),
            });
            if matches!(self.source, PoseSource::Edited) && view.is_unregistered(m, i)? {
                out["unregistered"] = true.into();
            }
            if self.world {
                out["world_position"] = reals(&world_point(&view.posed(m)?.bones[i]));
            }
            Ok(out)
        })?;
        let mut out = json!({ "model": view.model(m), "source": source, "frame": frame,
            "poses": page.items, "total": chosen.len() });
        if matches!(self.source, PoseSource::Displayed) && view.editor.physics.settling() {
            out["stale"] = true.into();
        }
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

/// The rest position of the bone through its skinning matrix.
fn world_point(b: &Posed) -> [f32; 3] {
    let (m, p) = (&b.mat_init.0, b.position);
    std::array::from_fn(|c| m[c] * p[0] + m[4 + c] * p[1] + m[8 + c] * p[2] + m[12 + c])
}

/// The move and the rotation that lead from the parent's place on screen to the bone's: what the
/// bone would need as its own value, without IK, append or physics, to be there.
fn displayed(bones: &[Posed], i: usize) -> Option<Pose> {
    let b = &bones[i];
    let parent = usize::try_from(b.parent).ok().and_then(|p| bones.get(p));
    let own = match parent {
        Some(p) => Mat4::multiply(&b.mat_init, &p.mat_init.inverse()?.0),
        None => b.mat_init,
    };
    let (m, p) = (&own.0, b.position);
    let moved: [f32; 3] =
        std::array::from_fn(|c| m[c] * p[0] + m[4 + c] * p[1] + m[8 + c] * p[2] + m[12 + c]);
    // The rest position is only a point to turn about: what is left of it is rounding.
    let position = std::array::from_fn(|c| {
        let v = moved[c] - p[c];
        if v.abs() < 1e-5 {
            0.0
        } else {
            v
        }
    });
    let rotation = Quat::from_matrix(&own).normalize().0;
    Some((position, rotation))
}
