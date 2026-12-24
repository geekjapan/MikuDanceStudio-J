//! `keys.set`: the values of `keys.get` back into a track.

use super::{has_file, key_edit, keys_fault, refuse_base, Done};
use super::{Draft, Fail, Step};
use crate::agent::handles::fail;
use crate::agent::lines;
use crate::agent::sight::{broken_track, Sight};
use crate::agent::values;
use mds_agent::args::Types;
use mds_agent::error::Code;
use mds_agent::spec::{self, BoneAt, BoneCurve, CameraCurve, ChildBone, Curve, KeysSet};
use mds_agent::spec::{IkSwitch, ParentBone, ParentLink, ShadowMode};
use mds_doc::keys::{opacity_byte, Keys, Lane, Line};
use mds_doc::Track;
use mds_formats::pmm::{AccessoryKey, BoneKey, CameraKey, DisplayKey};
use mds_formats::pmm::{GravityKey, LightKey, SelfShadowKey};
use mds_math::Quat;
use serde_json::{json, Value};

/// More candidates would not help a caller to choose.
const CANDIDATES: usize = 20;

/// The values that go into the keys of one track, and what there is to say of them.
struct Setting<'a> {
    sight: &'a Sight<'a>,
    line: Line,
    /// The place of the key in the request.
    i: usize,
    /// What the curves of each key become, if they are of a bone.
    lanes: Vec<[Lane; 4]>,
    /// Whether some key moves a bone that the window does not, and has a morph outside the slider.
    unmovable: bool,
    out_of_slider: bool,
}

/// `at` for a wrong part of key `i`.
fn bad(code: Code, i: usize, at: &str, message: &str, got: Value) -> Fail {
    let mut e = fail(code, &format!("keys[{i}].{at}"), message);
    *e = e.got(&got);
    e
}

/// The control points of a curve; `None` is for the automatic ones.
fn points(curve: &Curve) -> Option<[u8; 4]> {
    match curve {
        Curve::Linear => Some([20, 20, 107, 107]),
        Curve::Auto => None,
        Curve::Points(points) => Some(points.map(|p| p as u8)),
    }
}

impl Setting<'_> {
    /// The model slot and the bone to be attached to.
    fn parent(&self, parent: &BoneAt, at: &str) -> Result<[i32; 2], Fail> {
        let sight = self.sight;
        let located = |mut e: Fail, field: &str| {
            e.at = format!("keys[{}].{at}.{field}", self.i);
            e
        };
        let model = Some(parent.model.clone());
        let model = sight.handles.find_model(sight.doc(), &model);
        let model = model.map_err(|e| located(e, "model"))?;
        let bone = &parent.bone;
        let bone = sight.bones(model).find(&bone.0, bone.number());
        let bone = bone.map_err(|e| located(e, "bone"))?;
        let slot = sight.doc().pmm.models[model].slot;
        Ok([i32::from(slot), bone as i32])
    }

    fn parent_or_none(&self, parent: &Option<BoneAt>) -> Result<[i32; 2], Fail> {
        match parent {
            Some(parent) => self.parent(parent, "parent"),
            None => Ok([-1, 0]),
        }
    }

    fn bone(&mut self, given: &spec::BoneKey, key: &mut BoneKey) -> Result<(), Fail> {
        let (Some(m), Track::Bone(b)) = (self.line.model, self.line.track) else {
            unreachable!("a bone key goes onto the track of a bone");
        };
        let b = b as usize;
        if let Some(position) = given.position {
            self.unmovable |= position != [0.0; 3] && !self.sight.is_movable(m, b);
            key.position = position;
        }
        if let Some(degrees) = given.rotation_deg {
            key.rotation = values::bone_rotation(degrees, key.rotation);
        }
        if let Some(q) = given.rotation_quat {
            let length = q.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>();
            key.rotation = match length {
                // As `keys.get` gives them; the last digits are not to change.
                n if (n - 1.0).abs() <= 1e-3 => q,
                n if n > 1e-12 && n.is_finite() => {
                    let scale = n.sqrt();
                    Quat(q.map(|v| (f64::from(v) / scale) as f32)).normalize().0
                }
                _ => {
                    let message = "長さが 0 に近く、回転になりません";
                    let at = "rotation_quat";
                    return Err(bad(Code::BadArgs, self.i, at, message, json!(q)));
                }
            };
        }
        if let Some(on) = given.physics {
            if !self.sight.is_physical(m, b) {
                let message = "剛体が付いていないボーンです";
                return Err(bad(Code::BadArgs, self.i, "physics", message, json!(on)));
            }
            key.physics_disabled = u8::from(!on);
        }
        Ok(())
    }

    fn bone_curves(&mut self, at: usize, curve: &BoneCurve, key: &mut BoneKey) {
        let each = match curve {
            BoneCurve::All(curve) => [Some(curve); 4],
            BoneCurve::Each(c) => [&c.x, &c.y, &c.z, &c.rotation].map(Option::as_ref),
        };
        for (c, curve) in each.into_iter().enumerate() {
            let Some(curve) = curve else { continue };
            match points(curve) {
                None => self.lanes[at][c] = Lane::Auto,
                Some(points) => {
                    self.lanes[at][c] = Lane::Given;
                    for (row, point) in points.into_iter().enumerate() {
                        key.interpolation[4 * row + c] = point;
                    }
                }
            }
        }
    }

    fn display(&self, given: &spec::DisplayKey, key: &mut DisplayKey) -> Result<(), Fail> {
        let Some(m) = self.line.model else {
            unreachable!("a display key goes onto the track of a model");
        };
        if let Some(visible) = given.visible {
            key.visible = visible.into();
        }
        let model = &self.sight.doc().pmm.models[m];
        key.ik_enabled.resize(model.ik_bones.len(), 1);
        key.selectors.resize(model.selector_bones.len(), [-1, 0]);
        for (n, switch) in given.ik.iter().flatten().enumerate() {
            let chain = self.chain(m, switch, &format!("ik[{n}]"))?;
            key.ik_enabled[chain] = switch.enabled.into();
        }
        for (n, link) in given.outside_parent.iter().flatten().enumerate() {
            let at = format!("outside_parent[{n}]");
            let selector = self.selector(m, link, &at)?;
            key.selectors[selector] = match &link.parent {
                None => [-1, 0],
                Some(ParentBone::Ground) => [-2, 0],
                Some(ParentBone::Bone(parent)) => self.parent(parent, &format!("{at}.parent"))?,
            };
        }
        Ok(())
    }

    fn find_bone(&self, m: usize, bone: &spec::Bone, at: &str) -> Result<usize, Fail> {
        let found = self.sight.bones(m).find(&bone.0, bone.number());
        found.map_err(|mut e| {
            e.at = format!("keys[{}].{at}.bone", self.i);
            e
        })
    }

    /// The names of the bones of `some`, the whole model as `root`.
    fn names(&self, m: usize, some: &[i32]) -> Vec<String> {
        let some = some.iter().take(CANDIDATES);
        some.map(|bone| self.sight.child_bone(m, *bone)).collect()
    }

    /// The IK chain that a switch means.
    fn chain(&self, m: usize, switch: &IkSwitch, at: &str) -> Result<usize, Fail> {
        let all = &self.sight.doc().pmm.models[m].ik_bones;
        let bone = self.find_bone(m, &switch.bone, at)?;
        let chains = all.iter().enumerate();
        let chains = chains.filter(|(_, ik)| usize::try_from(**ik) == Ok(bone));
        let chains: Vec<usize> = chains.map(|(i, _)| i).collect();
        let bad = |code, field: &str, message, got| {
            bad(code, self.i, &format!("{at}.{field}"), message, got)
        };
        let numbers = (0..chains.len()).map(|n| n.to_string());
        match (&chains[..], switch.chain) {
            ([], _) => {
                let message = "IK ボーンではありません";
                let mut e = bad(Code::BadArgs, "bone", message, json!(switch.bone.0));
                *e = e.candidates(self.names(m, all));
                Err(e)
            }
            ([one], None) => Ok(*one),
            (_, None) => {
                let message = "このボーンには IK が複数あります。chain で選びます";
                let mut e = bad(Code::Ambiguous, "bone", message, json!(switch.bone.0));
                *e = e.candidates(numbers);
                Err(e)
            }
            (all, Some(n)) => {
                let one = usize::try_from(n).ok().and_then(|n| all.get(n));
                one.copied().ok_or_else(|| {
                    let message = "この番号の IK はありません";
                    let mut e = bad(Code::NotFound, "chain", message, json!(n));
                    *e = e.candidates(numbers);
                    e
                })
            }
        }
    }

    /// The place of a bone among those that can hang on an outside parent.
    fn selector(&self, m: usize, link: &ParentLink, at: &str) -> Result<usize, Fail> {
        let all = &self.sight.doc().pmm.models[m].selector_bones;
        let bone = match &link.bone {
            ChildBone::Root => -1,
            ChildBone::Bone(bone) => self.find_bone(m, bone, at)? as i32,
        };
        all.iter().position(|b| *b == bone).ok_or_else(|| {
            let message = "外部親を受けられないボーンです。受けられるのは、モデル全体 (root) と、移動か IK のボーンです";
            let got = json!(self.sight.child_bone(m, bone));
            let mut e = bad(Code::BadArgs, self.i, &format!("{at}.bone"), message, got);
            *e = e.candidates(self.names(m, all));
            e
        })
    }

    fn camera(&self, given: &spec::CameraKey, key: &mut CameraKey) -> Result<(), Fail> {
        let models = &self.sight.doc().pmm.models;
        // Tied to a bone, the panel shows Z with the other sign.
        let is_tied =
            |key: &CameraKey| models.iter().any(|m| i32::from(m.slot) == key.parent_model);
        let was_tied = is_tied(key);
        if let Some(parent) = &given.parent {
            [key.parent_model, key.parent_bone] = self.parent_or_none(parent)?;
        }
        let tied = is_tied(key);
        match given.position {
            Some([x, y, z]) => key.eye = [x, y, if tied { 0.0 - z } else { z }],
            None if tied != was_tied => key.eye[2] = 0.0 - key.eye[2],
            None => {}
        }
        if let Some(degrees) = given.rotation_deg {
            key.target = values::camera_rotation(degrees, key.target);
        }
        if let Some(distance) = given.distance {
            key.distance = 0.0 - distance;
        }
        if let Some(fov) = given.fov_deg {
            key.fov = fov as i32;
        }
        if let Some(on) = given.orthographic {
            key.perspective = on.into();
        }
        let each = match &given.curve {
            None => [None; 6],
            Some(CameraCurve::All(curve)) => [Some(curve); 6],
            Some(CameraCurve::Each(c)) => {
                [&c.x, &c.y, &c.z, &c.rotation, &c.distance, &c.fov].map(Option::as_ref)
            }
        };
        for (c, curve) in each.into_iter().enumerate() {
            let Some(curve) = curve else { continue };
            // The window has no automatic interpolation for the camera: its button gives a straight
            // way.
            let points = points(curve).unwrap_or([20, 20, 107, 107]);
            for (row, point) in key.interpolation.iter_mut().zip(points) {
                row[c] = point;
            }
        }
        Ok(())
    }

    fn accessory(&self, given: &spec::AccessoryKey, key: &mut AccessoryKey) -> Result<(), Fail> {
        let visible = given.visible.unwrap_or(key.opacity_visible & 1 != 0);
        key.opacity_visible = match given.opacity {
            Some(opacity) => opacity_byte(opacity, visible),
            None => key.opacity_visible & !1 | u8::from(visible),
        };
        if let Some(shadow) = given.shadow {
            key.shadow = shadow.into();
        }
        if let Some(parent) = &given.parent {
            [key.parent_model, key.parent_bone] = self.parent_or_none(parent)?;
        }
        key.position = given.position.unwrap_or(key.position);
        if let Some(degrees) = given.rotation_deg {
            for (radians, given) in key.rotation.iter_mut().zip(degrees) {
                *radians = values::radians(given, *radians);
            }
        }
        key.scale = given.scale.unwrap_or(key.scale);
        Ok(())
    }

    /// Puts the given values into `keys`, which are what the track has at the same frames.
    fn fill(&mut self, given: &spec::Keys, order: &[usize], keys: &mut Keys) -> Result<(), Fail> {
        macro_rules! each {
            ($given:ident, $keys:ident, |$one:ident, $key:ident, $at:ident| $put:expr) => {
                for ($at, (i, $key)) in order.iter().zip($keys.iter_mut()).enumerate() {
                    self.i = *i;
                    let $one = &$given[*i];
                    $put
                }
            };
        }
        match (given, keys) {
            (spec::Keys::Bone(given), Keys::Bone(keys)) => each!(given, keys, |one, key, at| {
                self.bone(one, key)?;
                if let Some(curve) = &one.curve {
                    self.bone_curves(at, curve, key);
                }
            }),
            (spec::Keys::Morph(given), Keys::Morph(keys)) => each!(given, keys, |one, key, _at| {
                key.value = one.value.unwrap_or(key.value);
                let outside = one.value.is_some_and(|v| !(0.0..=1.0).contains(&v));
                self.out_of_slider |= outside;
            }),
            (spec::Keys::Display(given), Keys::Display(keys)) => {
                each!(given, keys, |one, key, _at| self.display(one, key)?);
            }
            (spec::Keys::Camera(given), Keys::Camera(keys)) => {
                each!(given, keys, |one, key, _at| self.camera(one, key)?);
            }
            (spec::Keys::Light(given), Keys::Light(keys)) => {
                each!(given, keys, |one, key, _at| light(one, key));
            }
            (spec::Keys::Shadow(given), Keys::Shadow(keys)) => {
                each!(given, keys, |one, key, _at| shadow(one, key));
            }
            (spec::Keys::Gravity(given), Keys::Gravity(keys)) => {
                each!(given, keys, |one, key, _at| gravity(one, key));
            }
            (spec::Keys::Accessory(given), Keys::Accessory(keys)) => {
                each!(given, keys, |one, key, _at| self.accessory(one, key)?);
            }
            _ => unreachable!("the track decides about the kind of both"),
        }
        Ok(())
    }
}

fn light(given: &spec::LightKey, key: &mut LightKey) {
    key.color = given.color.unwrap_or(key.color);
    key.direction = given.direction.unwrap_or(key.direction);
}

fn shadow(given: &spec::ShadowKey, key: &mut SelfShadowKey) {
    key.mode = match given.mode {
        None => key.mode,
        Some(ShadowMode::Off) => 0,
        Some(ShadowMode::Mode1) => 1,
        Some(ShadowMode::Mode2) => 2,
    };
    if let Some(range) = given.range {
        key.distance = values::shadow_distance(range, key.distance);
    }
}

fn gravity(given: &spec::GravityKey, key: &mut GravityKey) {
    key.acceleration = given.acceleration.unwrap_or(key.acceleration);
    key.direction = given.direction.unwrap_or(key.direction);
    key.noise = given.noise.map_or(key.noise, |noise| noise as i32);
    key.noise_enabled = given.noise_enabled.map_or(key.noise_enabled, u8::from);
}

/// The frames of the keys, in the order of the request.
fn frames(keys: &spec::Keys) -> Vec<u32> {
    macro_rules! of {
        ($($kind:ident)+) => {
            match keys {
                $(spec::Keys::$kind(keys) => keys.iter().map(|key| key.frame as u32).collect(),)+
            }
        };
    }
    of!(Bone Morph Display Camera Light Shadow Gravity Accessory)
}

impl Step for KeysSet {
    const NAME: &'static str = "keys.set";
    const RETURNS: &'static str = "KeyEdit";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let line = lines::one_track(&sight, &self.track, &self.model, "track")?;
        if let Some(model) = line.model {
            has_file(sight.doc(), model)?;
        }
        refuse_base(&sight, line, "track")?;
        let given = frames(&self.keys);
        let mut order: Vec<usize> = (0..given.len()).collect();
        order.sort_by_key(|&i| given[i]);
        let frames: Vec<u32> = order.iter().map(|&i| given[i]).collect();
        // What a key does not say is what the track has there.
        let keys = sight.doc().keys_at(line, &frames);
        let mut keys = keys.ok_or_else(broken_track)?;
        let mut setting = Setting {
            sight: &sight,
            line,
            i: 0,
            lanes: vec![Default::default(); frames.len()],
            unmovable: false,
            out_of_slider: false,
        };
        setting.fill(&self.keys, &order, &mut keys)?;
        let Setting {
            lanes,
            unmovable,
            out_of_slider,
            ..
        } = setting;
        if unmovable {
            let message = "画面では移動できないボーンに、0 以外の position を入れました";
            draft.warn("NOT_MOVABLE", message, Some("keys"));
        }
        if out_of_slider {
            let message = "画面のスライダーの範囲（0 から 1）の外の値を入れました";
            draft.warn("OUT_OF_SLIDER", message, Some("keys"));
        }
        let mut done = Done::new(draft, Vec::new());
        if !frames.is_empty() {
            let put = draft.tx.bench().put_keys(line, keys, &lanes);
            put.map_err(keys_fault)?;
        }
        done.matched = frames.len();
        done.count(draft, line, &frames);
        Ok(done.answer(draft, json!({})))
    }
}
