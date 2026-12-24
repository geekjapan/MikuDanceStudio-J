//! `light.set` and `shadow.set`. With a frame they write a key there; without one they change what
//! is on screen.

use super::super::handles::fail;
use super::super::read::{scene, shared};
use super::super::values;
use super::keys::{put_key, shadow_mode};
use super::pose::{keys_at, nothing_given, with};
use super::{refused, step, Draft, Fail, Op, Step, When};
use mds_agent::args;
use mds_agent::args::{Rule, Types};
use mds_agent::error::Code;
use mds_agent::real;
use mds_agent::spec::{ColorPart, Frame, ShadowMode, Vec3Part};
use mds_doc::keys::{Keys, Line};
use mds_doc::{Command, Document, GlobalTrack, Track};
use mds_formats::pmm::{LightKey, SelfShadowKey};
use mds_render::ShadowMapSize;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[step::<LightSet>(), step::<ShadowSet>()];

args! {
    /// 照明の色と向きを変える。省いた項目と null の成分は変えない
    pub struct LightSet where [Rule::AnyOf(&["color", "direction", "frame"])] {
        /// 色。画面の目盛り n は n/256
        color: Option<ColorPart>,
        /// 光が進む向き。長さはそのまま入る。Y が 0 以上だと地面影は出ない
        direction: Option<Vec3Part>,
        /// キーを登録するフレーム。省くと、登録せずに今の画面の値を変える。カメラモードの絵はキーから描く
        frame: Option<Frame>,
    }
    /// 影の地図の一辺、px
    pub enum MapSize {
        2048 => Normal,
        4096 => Fine,
    }
    /// セルフ影の方式と範囲を変える。影はキーから描くので、絵を変えるには frame を渡す。有効と無効は display.set の self_shadow
    pub struct ShadowSet {
        /// 方式
        mode: Option<ShadowMode>,
        /// 影が付く範囲。画面の目盛り。初期値は 8875
        range: Option<real!(0.0, 9999.0)>,
        /// キーを登録するフレーム。省いた項目はそのフレームの系列の値になる。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
        /// 影の細かさ。4096 は画面の「美影」。PMM に入らず、history.restore で戻らない
        map_size: Option<MapSize>,
        /// 影の地図を絵に重ねる。PMM に入らず、history.restore で戻らない
        show_map: Option<bool>,
    }
}

fn track(track: GlobalTrack) -> Line {
    Line {
        model: None,
        track: Track::Global(track),
    }
}

fn frame_now(doc: &Document) -> u32 {
    doc.pmm.timeline.current_frame.max(0) as u32
}

impl Step for LightSet {
    const NAME: &'static str = "light.set";
    const RETURNS: &'static str =
        "{changed:bool, value:LightValue, key?:{frame:Frame, replaced:bool}, unregistered?:bool}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
        scene::light_type(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let line = track(GlobalTrack::Light);
        let frame = self.frame.map(|frame| frame as u32);
        let mut key = match frame {
            Some(frame) => match keys_at(draft.tx.screen(), line, &[frame])? {
                Keys::Light(mut keys) => keys.remove(0),
                _ => unreachable!("the track is that of the light"),
            },
            None => {
                draft.tx.here(None).map_err(refused)?;
                let [r, g, b, x, y, z] = draft.tx.doc().pmm.light_state;
                LightKey {
                    color: [r, g, b],
                    direction: [x, y, z],
                    ..Default::default()
                }
            }
        };
        let parts = self.color.iter().flatten().zip(&mut key.color);
        let parts = parts.chain(self.direction.iter().flatten().zip(&mut key.direction));
        parts.for_each(|(given, now)| *now = given.unwrap_or(*now));
        let (color, direction) = (key.color, key.direction);
        // At this size or below it has no usable length as an `f32`.
        if self.direction.is_some() && direction.iter().all(|v| v.abs() <= 1e-15) {
            let message = "すべて 0 の向きは使えません";
            return Err(fail(Code::BadArgs, "direction", message));
        }
        if direction[1] >= 0.0 {
            let message = "Y が 0 以上なので、地面影は出ません";
            draft.warn("NO_GROUND_SHADOW", message, Some("direction"));
        }
        let more = match frame {
            Some(frame) => {
                json!({ "key": put_key(draft, line, frame, Keys::Light(vec![key]))? })
            }
            None => {
                let set = draft.tx.run(Command::SetLight { color, direction });
                set.map_err(|e| refused(e.to_string()))?;
                let doc = draft.tx.doc();
                let other = scene::is_light_unregistered(&doc.pmm, frame_now(doc))?;
                if other && doc.pmm.settings.options[0] != 0 {
                    draft.not_drawn();
                }
                json!({ "unregistered": other })
            }
        };
        let value = scene::light_value(color, direction);
        Ok(with(json!({ "value": value }), more))
    }
}

impl Step for ShadowSet {
    const NAME: &'static str = "shadow.set";
    const RETURNS: &'static str = "{changed:bool, value:ShadowValue, key?:{frame:Frame, replaced:bool}, unregistered?:bool, map_size:2048|4096, show_map:bool, drawn:bool, not_drawn_because?:str}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
        scene::shadow_type(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let values = self.mode.is_some() || self.range.is_some() || self.frame.is_some();
        if !values && self.map_size.is_none() && self.show_map.is_none() {
            return Err(nothing_given(""));
        }
        draft.tx.over_playback();
        let line = track(GlobalTrack::SelfShadow);
        let frame = self.frame.map(|frame| frame as u32);
        let mut key = match frame {
            Some(frame) => match keys_at(draft.tx.screen(), line, &[frame])? {
                Keys::Shadow(mut keys) => keys.remove(0),
                _ => unreachable!("the track is that of the self shadow"),
            },
            None => {
                draft.tx.here(None).map_err(refused)?;
                let doc = draft.tx.doc();
                SelfShadowKey {
                    mode: doc.edit.self_shadow_mode,
                    distance: doc.pmm.physics_interval,
                    ..Default::default()
                }
            }
        };
        key.mode = self.mode.as_ref().map_or(key.mode, shadow_mode);
        if let Some(range) = self.range {
            key.distance = values::shadow_distance(range, key.distance);
        }
        let (mode, distance) = (key.mode, key.distance);
        if values && mode == 1 && distance >= 0.1 {
            let message = "mode1 で range が 0 だと、影は付きません";
            draft.warn("NO_SHADOW", message, Some("range"));
        }
        let more = match frame {
            Some(frame) => {
                json!({ "key": put_key(draft, line, frame, Keys::Shadow(vec![key]))? })
            }
            None => {
                let set = draft.tx.run(Command::SetSelfShadow { mode, distance });
                set.map_err(|e| refused(e.to_string()))?;
                let doc = draft.tx.doc();
                let other = scene::is_shadow_unregistered(doc, frame_now(doc))?;
                if other && values {
                    draft.not_drawn();
                }
                json!({ "unregistered": other })
            }
        };
        let map = &mut draft.beside.shadow_map;
        map.shown = self.show_map.unwrap_or(map.shown);
        map.size = match self.map_size {
            None => map.size,
            Some(MapSize::Normal) => ShadowMapSize::Texels2048,
            Some(MapSize::Fine) => ShadowMapSize::Texels4096,
        };
        let map = *map;
        let mut out = json!({ "value": scene::shadow_value(mode, distance) });
        // With a key the screen has it from the end of the step on.
        if frame.is_some() {
            draft.tx.here(None).map_err(refused)?;
        }
        out = with(
            out,
            scene::shadow_drawn(draft.tx.doc(), draft.beside.frame, map),
        );
        Ok(with(out, more))
    }
}
