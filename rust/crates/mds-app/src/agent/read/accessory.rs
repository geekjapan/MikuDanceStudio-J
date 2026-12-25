//! `accessory.list`.

use super::{
    at_frame, broken_track, camera, differs, has_key, op, shared, Fail, Op, Reading, View,
};
use crate::agent::values::{self, opacity, real, reals};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::spec::{Acc, Frame};
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_formats::pmm::{self, AccessoryState};
use mds_scene::frame::Accessory;
use mds_scene::track::evaluate_accessory;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<AccessoryList>()];

args! {
    /// アクセサリの一覧と、現在値、指定フレームの系列の値を返す。並びは描画順
    pub struct AccessoryList {
        /// 1 つだけ読むアクセサリ
        accessory: Option<Acc>,
        /// 系列を読むフレーム。省略は現在フレーム
        frame: Option<Frame>,
        /// 1 回に返す数
        limit: Int<1, 1000> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

pub fn value_type(types: &mut Types) {
    types.insert("AccessoryValue", "{position:Vec3, rotation_deg:Vec3, scale:real, opacity:real, visible:bool, shadow:bool, parent:BoneAt|null}".into());
}

impl Reading for AccessoryList {
    const NAME: &'static str = "accessory.list";
    const RETURNS: &'static str = "{accessories:[{accessory:Acc, name:str, path:str, missing:bool, order:int, before_models:bool, additive:bool, at:{frame:Frame, keyed:bool, value:AccessoryValue}, current:AccessoryValue, unregistered:bool, keys:int}], next?:str}";
    fn outputs(types: &mut Types) {
        shared!(types: Acc Frame Vec3 BoneAt);
        value_type(types);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let (doc, now) = (view.doc(), view.editor.current_frame());
        let p = &doc.pmm;
        let frame = self.frame.map_or(now, |f| f as u32);
        let mut order: Vec<usize> = (0..p.accessories.len()).collect();
        order.sort_by_key(|&i| p.accessories[i].order);
        if let Some(one) = &self.accessory {
            let one = view.opened.handles.find_accessory(doc, one);
            let one = one.map_err(|mut e| {
                e.at = "accessory".into();
                e
            })?;
            order.retain(|&i| i == one);
        }
        let page = view.page(&order, self.limit, &self.cursor, |&i| {
            let a = &p.accessories[i];
            view.sees([Scope::Shown(Shown::Accessory(a.slot))]);
            let of = |a: &Accessory| value(a, view.bone_at(a.parent_model, a.parent_bone));
            let (path, found) = view.asset(&a.path.text);
            Ok(json!({
                "accessory": view.accessory(a.slot),
                "name": a.name.text,
                "path": values::path(&path),
                "missing": !found,
                "order": a.order,
                "before_models": i32::from(a.order) < p.physics.accessory_render_order,
                "additive": a.state.additive != 0,
                "at": at_frame(frame, has_key(&a.keys, frame), of(&keyed(a, frame)?)),
                "current": of(&state(a.slot, &a.state)),
                "unregistered": is_unregistered(a, now)?,
                "keys": a.keys.track(0).count(),
            }))
        })?;
        let mut out = json!({ "accessories": page.items });
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

fn keyed(a: &pmm::Accessory, frame: u32) -> Result<Accessory, Fail> {
    evaluate_accessory(&a.keys, a.slot, f64::from(frame)).ok_or_else(broken_track)
}

/// Whether what is on screen at the frame `now` is not what the keys say.
pub fn is_unregistered(a: &pmm::Accessory, now: u32) -> Result<bool, Fail> {
    Ok(is_other(&state(a.slot, &a.state), &keyed(a, now)?))
}

pub fn state(slot: u8, s: &AccessoryState) -> Accessory {
    Accessory {
        slot,
        visible: s.opacity_visible & 1,
        shadow_enabled: u8::from(s.shadow == 1),
        parent_model: s.parent_model,
        parent_bone: s.parent_bone,
        position: s.position,
        rotation: s.rotation,
        scale: s.scale,
        opacity: opacity(s.opacity_visible),
    }
}

/// `AccessoryValue`.
pub fn value(a: &Accessory, parent: Value) -> Value {
    json!({
        "position": reals(&a.position),
        "rotation_deg": camera::plain_degrees(a.rotation),
        "scale": real(a.scale),
        "opacity": real(a.opacity),
        "visible": a.visible != 0,
        "shadow": a.shadow_enabled != 0,
        "parent": parent,
    })
}

fn is_other(a: &Accessory, b: &Accessory) -> bool {
    let numbers = |a: &Accessory| {
        let ([x, y, z], [u, v, w]) = (a.position, a.rotation);
        [x, y, z, u, v, w, a.scale, a.opacity]
    };
    let rest = |a: &Accessory| {
        let parent = (a.parent_model >= 0).then_some((a.parent_model, a.parent_bone));
        (a.visible != 0, a.shadow_enabled != 0, parent)
    };
    // The window takes whole percents from the keys, and one less of half of them.
    let from_key = opacity(mds_doc::save::opacity_visible(b.opacity, 0));
    let same_opacity = a.opacity == from_key || (a.opacity - b.opacity).abs() < 0.01;
    let (mut left, right) = (numbers(a), numbers(b));
    if same_opacity {
        left[7] = right[7];
    }
    differs(&left, &right) || rest(a) != rest(b)
}
