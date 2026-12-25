//! `keys.get`.

use super::{camera, op, physics, Fail, Op, Reading, View};
use crate::agent::lines;
use crate::agent::values::{bone_degrees, camera_degrees, opacity, real, reals, shadow_range};
use mds_agent::args;
use mds_agent::args::{Arg, Int, Types};
use mds_agent::spec::{self, Model, Select};
use mds_doc::keys::{AnyKey, Line};
use mds_doc::Track;
use mds_formats::pmm::DisplayKey;
use mds_physics::Gravity;
use serde_json::{json, Map, Value};

pub(super) const OPS: &[Op] = &[op::<KeysGet>()];

args! {
    /// 返す補間曲線。nonlinear は直線の軸を省く。all は省かず、付けていない外部親も null で返すので、
    /// 別のキーへ写すときに使う
    pub enum CurveDetail {
        "nonlinear" => Nonlinear,
        "all" => All,
        "none" => None,
    }
    /// 系列とフレーム範囲を指定してキーの値と補間曲線を読む。並びは系列、フレームの順
    pub struct KeysGet {
        /// モデルの系列のモデル
        model: Option<Model>,
        /// 読むキー
        select: Select,
        /// 返す補間曲線
        curves: CurveDetail = "nonlinear",
        /// ボーンの rotation_deg の代わりに rotation_quat を返す
        quat: bool = false,
        /// 1 回に返すキーの数
        limit: Int<1, 1000> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

impl Reading for KeysGet {
    const NAME: &'static str = "keys.get";
    const RETURNS: &'static str =
        "{tracks:[{track:Track, model?:Model, keys:[KeyValue]}], matched:int, next?:str}";
    fn outputs(types: &mut Types) {
        // `KeyValue` and the keys it stands for.
        spec::KeysSet::define(types);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let held = lines::keys(view, &self.model, &self.select)?.into_iter();
        let found = held.flat_map(|(line, keys)| keys.into_iter().map(move |(_, key)| (line, key)));
        let found: Vec<(Line, AnyKey)> = found.collect();
        if found.iter().any(|(_, key)| key.frame() > 9_999_999) {
            let message = "9999999 を超えるフレームのキーがあります。画面では扱えません";
            view.warn("OUT_OF_RANGE_KEYS", message, Some("tracks".into()));
        }
        let head = |line: Line| {
            let mut head = json!({ "track": lines::label(view, line), "keys": [] });
            if let Some(m) = line.model {
                head["model"] = view.model(m).into();
            }
            head
        };
        let mut last = None;
        let page = view.page(&found, self.limit, &self.cursor, |(line, key)| {
            if last.replace(*line) != Some(*line) {
                view.spend(&head(*line));
                view.sees(lines::scope(view.doc(), *line));
            }
            Ok(self.value(view, *line, *key))
        })?;
        let mut tracks: Vec<Value> = Vec::new();
        let mut last = None;
        for ((line, _), key) in found[page.start..].iter().zip(page.items) {
            if last.replace(*line) != Some(*line) {
                tracks.push(head(*line));
            }
            let keys = tracks.last_mut().and_then(|t| t["keys"].as_array_mut());
            keys.into_iter().for_each(|keys| keys.push(key.clone()));
        }
        let mut out = json!({ "tracks": tracks, "matched": found.len() });
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

impl KeysGet {
    /// `KeyValue`.
    fn value(&self, view: &View, line: Line, key: AnyKey) -> Value {
        let mut out = match (key, line.model, line.track) {
            (AnyKey::Bone(k), Some(m), Track::Bone(b)) => {
                let mut out = json!({});
                if view.is_movable(m, b as usize) {
                    out["position"] = reals(&k.position);
                }
                match self.quat {
                    true => out["rotation_quat"] = reals(&k.rotation),
                    false => out["rotation_deg"] = bone_degrees(k.rotation),
                }
                if view.is_physical(m, b as usize) {
                    out["physics"] = (k.physics_disabled == 0).into();
                }
                let i = &k.interpolation;
                let curves = ["x", "y", "z", "rotation"].into_iter().enumerate();
                let curves = curves.map(|(c, name)| (name, [0, 4, 8, 12].map(|n| i[n + c])));
                self.curve(curves, &mut out);
                out
            }
            (AnyKey::Morph(k), ..) => json!({ "value": real(k.value) }),
            (AnyKey::Display(k), Some(m), _) => self.display(view, m, k),
            (AnyKey::Camera(k), ..) => {
                let parent = view.bone_at(k.parent_model, k.parent_bone);
                let mut out = json!({
                    "position": camera::position(k.eye, !parent.is_null()),
                    "rotation_deg": camera_degrees(k.target),
                    "distance": real(-k.distance),
                    "fov_deg": k.fov,
                    "orthographic": k.perspective == 1,
                    "parent": parent,
                });
                let curves = ["x", "y", "z", "rotation", "distance", "fov"];
                let curves = curves.into_iter().enumerate();
                let curves = curves.map(|(c, name)| (name, k.interpolation.map(|part| part[c])));
                self.curve(curves, &mut out);
                out
            }
            (AnyKey::Light(k), ..) => {
                json!({ "color": reals(&k.color), "direction": reals(&k.direction) })
            }
            (AnyKey::Shadow(k), ..) => {
                json!({ "mode": shadow_mode(k.mode), "range": shadow_range(k.distance) })
            }
            (AnyKey::Gravity(k), ..) => physics::gravity(&Gravity {
                magnitude: k.acceleration,
                noise: k.noise,
                direction: k.direction,
                noise_enabled: k.noise_enabled == 1,
            }),
            (AnyKey::Accessory(k), ..) => json!({
                "visible": k.opacity_visible & 1 != 0,
                "opacity": real(opacity(k.opacity_visible)),
                "shadow": k.shadow == 1,
                "parent": view.bone_at(k.parent_model, k.parent_bone),
                "position": reals(&k.position),
                "rotation_deg": camera::plain_degrees(k.rotation),
                "scale": real(k.scale),
            }),
            _ => json!({}),
        };
        out["frame"] = key.frame().into();
        out
    }

    fn display(&self, view: &View, m: usize, k: &DisplayKey) -> Value {
        let model = &view.doc().pmm.models[m];
        let bones = &model.ik_bones;
        let ik = bones.iter().zip(&k.ik_enabled).enumerate();
        let ik = ik.map(|(i, (&bone, on))| {
            let label = view.bones(m).label(bone.max(0) as usize);
            let mut out = json!({ "bone": label, "enabled": *on != 0 });
            if bones.iter().filter(|b| **b == bone).count() > 1 {
                out["chain"] = bones[..i].iter().filter(|b| **b == bone).count().into();
            }
            out
        });
        let links = model.selector_bones.iter().zip(&k.selectors);
        let links = links.map(|(&bone, &to)| (bone, view.outside_parent(to)));
        // A large model has hundreds of bones that could be attached.
        let links = links
            .filter(|(_, parent)| !parent.is_null() || matches!(self.curves, CurveDetail::All))
            .map(|(bone, parent)| json!({ "bone": view.child_bone(m, bone), "parent": parent }));
        json!({ "visible": k.visible != 0, "ik": ik.collect::<Vec<_>>(),
            "outside_parent": links.collect::<Vec<_>>() })
    }

    /// Adds the curves `x1, y1, x2, y2` of the channels.
    fn curve<'n>(&self, curves: impl Iterator<Item = (&'n str, [u8; 4])>, out: &mut Value) {
        let curves: Vec<_> = curves.collect();
        let show = |curve: [u8; 4]| match curve == [20, 20, 107, 107] {
            true => "linear".into(),
            false => json!(curve),
        };
        let all = matches!(self.curves, CurveDetail::All);
        let shown = curves.iter().map(|(name, curve)| (*name, show(*curve)));
        let shown: Vec<_> = shown.filter(|(_, c)| all || c != "linear").collect();
        if matches!(self.curves, CurveDetail::None) || shown.is_empty() {
            return;
        }
        let same = curves.iter().all(|(_, curve)| *curve == curves[0].1);
        out["curve"] = match same {
            true => shown[0].1.clone(),
            false => {
                let each = shown.into_iter().map(|(name, c)| (name.to_owned(), c));
                each.collect::<Map<_, _>>().into()
            }
        };
    }
}

pub(super) fn shadow_mode(mode: u8) -> &'static str {
    match mode {
        0 => "off",
        1 => "mode1",
        _ => "mode2",
    }
}
