//! `accessory.set` and `accessory.order`.

use super::super::edit::Draft;
use super::super::handles::fail;
use super::super::read::{accessory, shared};
use super::super::sight::Sight;
use super::super::values;
use super::keys::{parent_bone, put_key};
use super::pose::{keys_at, nothing_given, twice, with};
use super::{refused, step, Fail, Op, Step};
use mds_agent::args;
use mds_agent::args::{Int, Nullable, Real, Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{Acc, BoneAt, Frame, Unit, Vec3Part};
use mds_doc::keys::{opacity_byte, Keys, Line};
use mds_doc::retarget::Target;
use mds_doc::{Command, GlobalTrack, Track};
use mds_formats::pmm::AccessoryKey;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[step::<AccessorySet>(), step::<AccessoryOrder>()];

args! {
    /// アクセサリの指定した項目を変える。省いた項目と null の軸は変えない。絵はキーから描くので、動きや見た目を変えるには frame を渡す
    pub struct AccessorySet {
        /// アクセサリ
        accessory: Acc,
        /// 位置。親があるときは親ボーンから
        position: Option<Vec3Part>,
        /// 度
        rotation_deg: Option<Vec3Part>,
        /// 倍率。3 軸共通
        scale: Option<Real>,
        /// 不透明度。0.01 単位に丸める
        opacity: Option<Unit>,
        /// 表示する
        visible: Option<bool>,
        /// 地面影を付ける
        shadow: Option<bool>,
        /// 付けるボーン。null は地面
        parent: Option<Nullable<BoneAt>>,
        /// 加算で描く。キーではなく、全フレームに効く
        additive: Option<bool>,
        /// 名前。キーではなく、全フレームに効く。Shift_JIS で 99 バイトまで
        name: Option<String>,
        /// キーを登録するフレーム。省いた項目はそのフレームの系列の値になる。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// アクセサリを描く順と、モデルより先に描く数を変える
    pub struct AccessoryOrder where [Rule::AnyOf(&["order", "before_models"])] {
        /// 先に描く順に、全部を 1 回ずつ
        order: Option<Vec<Acc>>,
        /// 先頭からこの数だけを、モデルより先に描く。エフェクトを使う絵だけで効く
        before_models: Option<Int<0, 255>>,
    }
}

fn edited(e: mds_doc::Error) -> Fail {
    refused(e.to_string())
}

fn find(draft: &Draft, acc: &Acc, at: String) -> Result<usize, Fail> {
    let found = draft.handles.find_accessory(draft.tx.screen(), acc);
    found.map_err(|mut e| {
        e.at = at;
        e
    })
}

/// The slots in the order of drawing.
fn drawn(draft: &Draft) -> Vec<u8> {
    let list = draft.tx.screen().pmm.accessories.iter();
    let mut list: Vec<_> = list.map(|a| (a.order, a.slot)).collect();
    list.sort_unstable();
    list.into_iter().map(|(_, slot)| slot).collect()
}

impl AccessorySet {
    fn has_values(&self) -> bool {
        self.position.is_some()
            || self.rotation_deg.is_some()
            || self.scale.is_some()
            || self.opacity.is_some()
            || self.visible.is_some()
            || self.shadow.is_some()
            || self.parent.is_some()
    }

    /// Names the accessory in `slot`, in the list and in the file.
    fn rename(&self, draft: &mut Draft, slot: u8, name: &str) -> Result<(), Fail> {
        let bad = |message| {
            let mut e = fail(Code::BadArgs, "name", message);
            *e = e.got(&json!(name));
            e
        };
        if name.is_empty() {
            return Err(bad("空の名前は使えません"));
        }
        let order = drawn(draft);
        let name = name.to_string();
        let command = Command::RenameAccessory { slot, name };
        let renamed = draft.tx.run(command);
        renamed.map_err(|_| bad("名前が長すぎます。Shift_JIS で 99 バイトまでです"))?;
        // The OK of the dialog.
        let done = draft.tx.run(Command::SetAccessoryOrder(order));
        done.map_err(edited)?;
        let list = draft.tx.doc().pmm.accessories.iter();
        let kept = list.filter(|a| a.slot == slot).map(|a| &a.name.text);
        match kept.eq([self.name.as_ref().expect("given")]) {
            true => Ok(()),
            false => Err(bad("Shift_JIS にない文字は使えません")),
        }
    }

    /// Puts the given values into `key`. `parent` is a slot and a bone.
    fn fill(&self, key: &mut AccessoryKey, parent: Option<[i32; 2]>) {
        let position = self.position.iter().flatten().zip(&mut key.position);
        position.for_each(|(given, now)| *now = given.unwrap_or(*now));
        let rotation = self.rotation_deg.iter().flatten().zip(&mut key.rotation);
        for (given, now) in rotation {
            *now = given.map_or(*now, |degrees| values::radians(degrees, *now));
        }
        key.scale = self.scale.unwrap_or(key.scale);
        let visible = self.visible.unwrap_or(key.opacity_visible & 1 != 0);
        key.opacity_visible = match self.opacity {
            Some(opacity) => opacity_byte(opacity, visible),
            None => key.opacity_visible & !1 | u8::from(visible),
        };
        key.shadow = self.shadow.map_or(key.shadow, u8::from);
        if let Some(parent) = parent {
            [key.parent_model, key.parent_bone] = parent;
        }
    }
}

impl Step for AccessorySet {
    const NAME: &'static str = "accessory.set";
    const RETURNS: &'static str = "{changed:bool, value:AccessoryValue, additive:bool, name:str, key?:{frame:Frame, replaced:bool}, unregistered?:bool}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame Vec3 BoneAt);
        accessory::value_type(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let has_values = self.has_values();
        if !has_values && (self.additive.is_some() || self.name.is_some()) {
            if self.frame.is_some() {
                let message = "additive と name はキーに入りません。frame を渡さずに変えます";
                return Err(fail(Code::BadArgs, "frame", message));
            }
        } else if !has_values && self.frame.is_none() {
            return Err(nothing_given(""));
        }
        let i = find(draft, &self.accessory, "accessory".into())?;
        let slot = draft.tx.screen().pmm.accessories[i].slot;
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let parent = match &self.parent {
            None => None,
            Some(None) => Some([-1, 0]),
            Some(Some(to)) => Some(parent_bone(&sight, to, "parent")?),
        };
        let target = Some(Target::Accessory(slot));
        draft.tx.here(target).map_err(refused)?;
        if let Some(on) = self.additive {
            let command = Command::SetAccessoryAdditive(on);
            draft.tx.run(command).map_err(edited)?;
        }
        if let Some(name) = &self.name {
            self.rename(draft, slot, name)?;
        }
        let line = Line {
            model: None,
            track: Track::Global(GlobalTrack::Accessory(slot)),
        };
        let list = &draft.tx.doc().pmm.accessories;
        let a = list.iter().find(|a| a.slot == slot).expect("found above");
        let (s, name) = (a.state.clone(), a.name.text.clone());
        let additive = s.additive != 0;
        let mut key = match self.frame {
            Some(frame) => match keys_at(draft.tx.doc(), line, &[frame as u32])? {
                Keys::Accessory(mut keys) => keys.remove(0),
                _ => unreachable!("the track is that of an accessory"),
            },
            None => AccessoryKey {
                opacity_visible: s.opacity_visible,
                parent_model: s.parent_model,
                parent_bone: s.parent_bone,
                position: s.position,
                rotation: s.rotation,
                scale: s.scale,
                shadow: s.shadow,
                ..Default::default()
            },
        };
        self.fill(&mut key, parent);
        let mut state = s;
        state.opacity_visible = key.opacity_visible;
        (state.parent_model, state.parent_bone) = (key.parent_model, key.parent_bone);
        (state.position, state.rotation) = (key.position, key.rotation);
        (state.scale, state.shadow) = (key.scale, key.shadow);
        let more = match self.frame {
            Some(frame) => {
                let keys = Keys::Accessory(vec![key]);
                json!({ "key": put_key(draft, line, frame as u32, keys)? })
            }
            None => {
                if has_values {
                    let percent = values::opacity(state.opacity_visible) * 100.0;
                    let command = Command::SetAccessory {
                        slot,
                        visible: state.opacity_visible & 1 != 0,
                        // It cuts off what is below a percent.
                        opacity: (percent.round() + 0.5) / 100.0,
                        shadow: state.shadow != 0,
                        parent_model: state.parent_model,
                        parent_bone: state.parent_bone,
                        position: state.position,
                        rotation: state.rotation,
                        scale: state.scale,
                    };
                    draft.tx.run(command).map_err(edited)?;
                }
                let doc = draft.tx.doc();
                let now = doc.pmm.timeline.current_frame.max(0) as u32;
                let list = &doc.pmm.accessories;
                let a = list.iter().find(|a| a.slot == slot).expect("found above");
                let other = accessory::is_unregistered(a, now)?;
                if other && has_values {
                    draft.not_drawn();
                }
                json!({ "unregistered": other })
            }
        };
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let parent = sight.bone_at(state.parent_model, state.parent_bone);
        let value = accessory::value(&accessory::state(slot, &state), parent);
        let out = json!({ "value": value, "additive": additive, "name": name });
        Ok(with(out, more))
    }
}

impl Step for AccessoryOrder {
    const NAME: &'static str = "accessory.order";
    const RETURNS: &'static str = "{changed:bool, order:[Acc], before_models:int}";
    fn outputs(types: &mut Types) {
        shared!(types: Acc);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let mut order = drawn(draft);
        if let Some(given) = &self.order {
            let mut slots = Vec::new();
            for (i, acc) in given.iter().enumerate() {
                let at = format!("order[{i}]");
                let found = find(draft, acc, at.clone())?;
                let slot = draft.tx.screen().pmm.accessories[found].slot;
                if slots.contains(&slot) {
                    return Err(twice(at, &acc.0));
                }
                slots.push(slot);
            }
            let left = order.iter().filter(|slot| !slots.contains(slot));
            let left: Vec<String> = left.filter_map(|s| draft.handles.accessory(*s)).collect();
            if !left.is_empty() {
                let message = "全部のアクセサリを 1 回ずつ並べます。足りないものがあります";
                let mut e = fail(Code::BadArgs, "order", message);
                *e = e.candidates(left);
                return Err(e);
            }
            order = slots;
        }
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        if self.order.is_some() {
            let command = Command::SetAccessoryOrder(order.clone());
            draft.tx.run(command).map_err(edited)?;
        }
        if let Some(count) = self.before_models {
            if count as usize > order.len() {
                let message = format!("アクセサリは {} 個です", order.len());
                let mut e = fail(Code::BadArgs, "before_models", &message);
                *e = e.got(&json!(count));
                return Err(e);
            }
            let command = Command::SetAccessoryRenderSplit(count as i32);
            draft.tx.run(command).map_err(edited)?;
            if !draft.beside.effects {
                let message = "before_models はエフェクトを使う絵だけで効きます。今の場面では、モデルの後に全部を描きます";
                draft.warn("ORDER_NOT_SHOWN", message, Some("before_models"));
            }
        }
        let order = order
            .iter()
            .filter_map(|slot| draft.handles.accessory(*slot));
        Ok(json!({
            "order": order.collect::<Vec<_>>(),
            "before_models": draft.tx.doc().pmm.physics.accessory_render_order,
        }))
    }
}
