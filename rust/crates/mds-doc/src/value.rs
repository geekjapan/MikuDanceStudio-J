//! The values on screen: the pose, the morphs, the camera and so on as the person sees them now.
//! A key may hold them or not. One that differs from what the keys say at the current frame is not
//! registered yet, and goes when the frame changes.

use crate::history::{snapshot, PoseSnapshot};
use crate::{camera, refresh, scope, CameraPoseRequest, Document};
use mds_formats::pmm::{self, Pmm};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Value {
    /// The pose of a bone of the model in a slot.
    Bone(u8, u32),
    Morph(u8, u32),
    /// The switch of an IK chain.
    Ik(u8, u32),
    /// An outside parent.
    Parent(u8, u32),
    /// Whether a model is shown.
    Visible(u8),
    Camera,
    /// Where the picture stands in model mode besides the camera.
    View,
    /// What that is taken from. No key holds it, and it is the same in every mode.
    Reference,
    Light,
    SelfShadow,
    Gravity,
    Accessory(u8),
}

impl Value {
    /// The slot of the model that it is a value of.
    pub fn model(self) -> Option<u8> {
        match self {
            Value::Bone(slot, _)
            | Value::Morph(slot, _)
            | Value::Ik(slot, _)
            | Value::Parent(slot, _)
            | Value::Visible(slot) => Some(slot),
            _ => None,
        }
    }
}

fn eq(a: &[f32], b: &[f32]) -> bool {
    let mut pairs = a.iter().zip(b);
    pairs.all(|(a, b)| a == b || a.to_bits() == b.to_bits())
}

fn of_model(slot: u8, m: &pmm::Model) -> impl Iterator<Item = Value> {
    let each =
        move |n: usize, value: fn(u8, u32) -> Value| (0..n as u32).map(move |i| value(slot, i));
    each(m.bone_pose.len(), Value::Bone)
        .chain(each(m.morph_pose.len(), Value::Morph))
        .chain(each(m.ik_pose.len(), Value::Ik))
        .chain(each(m.selector_pose.len(), Value::Parent))
        .chain([Value::Visible(slot)])
}

/// `value`, one of both models. With `mark` the "edited" mark of a bone counts.
fn same_in_model(a: &pmm::Model, b: &pmm::Model, value: Value, mark: bool) -> bool {
    match value {
        Value::Bone(_, n) => {
            let (a, b) = (&a.bone_pose[n as usize], &b.bone_pose[n as usize]);
            eq(&a.translation, &b.translation)
                && eq(&a.rotation, &b.rotation)
                && (!mark || a.flags[..2] == b.flags[..2])
        }
        Value::Morph(_, n) => {
            let n = n as usize;
            eq(&a.morph_pose[n..=n], &b.morph_pose[n..=n])
        }
        Value::Ik(_, n) => a.ik_pose[n as usize] == b.ik_pose[n as usize],
        Value::Parent(_, n) => a.selector_pose[n as usize] == b.selector_pose[n as usize],
        _ => a.selection.load_complete == b.selection.load_complete,
    }
}

fn same_accessory(a: &pmm::Accessory, b: &pmm::Accessory) -> bool {
    let (s, t) = (&a.state, &b.state);
    // Another one may have come into the slot.
    a.path == b.path
        && (s.opacity_visible, s.shadow) == (t.opacity_visible, t.shadow)
        && (s.parent_model, s.parent_bone) == (t.parent_model, t.parent_bone)
        && eq(&s.position, &t.position)
        && eq(&s.rotation, &t.rotation)
        && eq(&[s.scale], &[t.scale])
}

/// What the keys alone show ([`Document::keyed`]).
pub(crate) struct Keyed {
    pub(crate) doc: Document,
    globals: bool,
}

impl Keyed {
    /// Whether `value` of `doc` is what the keys say. In model mode without camera follow the
    /// camera, the light and so on follow no key.
    pub(crate) fn has(&self, doc: &Document, value: Value) -> bool {
        let follows = self.globals && value != Value::Reference;
        (follows || value.model().is_some()) && doc.same_value(&self.doc, value, false)
    }
}

impl Document {
    /// Whether both have the same thing with the same value.
    pub(crate) fn same_value(&self, other: &Document, value: Value, mark: bool) -> bool {
        let (p, q) = (&self.pmm, &other.pmm);
        match value {
            Value::Camera => {
                let (a, b) = (&p.appearance, &q.appearance);
                let no_distance = self.is_seen_from_parent() && other.is_seen_from_parent();
                eq(&p.camera_state[..3], &q.camera_state[..3])
                    && (no_distance || eq(&p.camera_state[5..6], &q.camera_state[5..6]))
                    && eq(&p.camera_state[6..], &q.camera_state[6..])
                    && eq(&[p.settings.camera_fov], &[q.settings.camera_fov])
                    && p.camera_perspective == q.camera_perspective
                    && a.camera_parent_model == b.camera_parent_model
                    && a.camera_parent_bone == b.camera_parent_bone
            }
            Value::View => {
                let (a, b) = (&p.appearance, &q.appearance);
                // Camera mode has them from the camera.
                let model_mode = !self.camera_mode() && !other.camera_mode();
                let no_offset = self.is_seen_from_parent() && other.is_seen_from_parent();
                a.suppress_camera_transform == b.suppress_camera_transform
                    && (!model_mode
                        || (no_offset || eq(&p.camera_state[3..5], &q.camera_state[3..5]))
                            && eq(&a.camera_attachment_basis, &b.camera_attachment_basis))
            }
            Value::Reference => {
                p.timeline.camera_reference_mode == q.timeline.camera_reference_mode
            }
            Value::Light => eq(&p.light_state, &q.light_state),
            Value::SelfShadow => {
                self.edit.self_shadow_mode == other.edit.self_shadow_mode
                    && eq(&[p.physics_interval], &[q.physics_interval])
            }
            Value::Gravity => {
                let (a, b) = (&p.physics, &q.physics);
                eq(&[a.gravity_magnitude], &[b.gravity_magnitude])
                    && eq(&a.gravity_direction, &b.gravity_direction)
                    && a.gravity_noise == b.gravity_noise
                    && a.gravity_noise_enabled == b.gravity_noise_enabled
            }
            Value::Accessory(slot) => {
                let of = |p| scope::accessory(p, slot);
                matches!((of(p), of(q)), (Some(i), Some(j))
                    if same_accessory(&p.accessories[i], &q.accessories[j]))
            }
            Value::Bone(slot, _)
            | Value::Morph(slot, _)
            | Value::Ik(slot, _)
            | Value::Parent(slot, _)
            | Value::Visible(slot) => {
                let of = |p| scope::model(p, slot);
                self.same_model(other, slot)
                    && matches!((of(p), of(q)), (Some(i), Some(j))
                        if same_in_model(&p.models[i], &q.models[j], value, mark))
            }
        }
    }

    /// The values of the scene, and those of the models that are in both.
    pub(crate) fn values_with(&self, other: &Document) -> Vec<Value> {
        let p = &self.pmm;
        let mut values = vec![
            Value::Camera,
            Value::View,
            Value::Reference,
            Value::Light,
            Value::SelfShadow,
            Value::Gravity,
        ];
        let accessories = p.accessories.iter().map(|a| a.slot);
        let kept = accessories.filter(|slot| scope::accessory(&other.pmm, *slot).is_some());
        values.extend(kept.map(Value::Accessory));
        for m in &p.models {
            if self.same_model(other, m.slot) {
                values.extend(of_model(m.slot, m));
            }
        }
        values
    }

    /// The values on screen that are not the same in both, the "edited" mark of a bone included,
    /// of what is in both.
    pub fn changed_values(&self, other: &Document) -> Vec<Value> {
        let mut values = self.values_with(other);
        let (p, q) = (&self.pmm, &other.pmm);
        let mut models = (None, 0, 0);
        values.retain(|v| match v.model() {
            None => !self.same_value(other, *v, true),
            Some(slot) => {
                // The values of a model stand together.
                if models.0 != Some(slot) {
                    let of = |p| scope::model(p, slot).expect("in both");
                    models = (Some(slot), of(p), of(q));
                }
                !same_in_model(&p.models[models.1], &q.models[models.2], *v, true)
            }
        });
        values
    }

    /// Takes `value` over from `from`, which has the same thing.
    pub(crate) fn put_value(&mut self, value: Value, from: &Document) {
        let camera_mode = self.camera_mode();
        let (p, q) = (&mut self.pmm, &from.pmm);
        match value {
            Value::Camera => {
                p.camera_state[..3].copy_from_slice(&q.camera_state[..3]);
                p.camera_state[5..].copy_from_slice(&q.camera_state[5..]);
                p.camera_perspective = q.camera_perspective;
                p.settings.camera_fov = q.settings.camera_fov;
                let (a, b) = (&mut p.appearance, &q.appearance);
                a.camera_parent_model = b.camera_parent_model;
                a.camera_parent_bone = b.camera_parent_bone;
                self.edit.centered = from.edit.centered;
                // There the view is the camera, and in model mode it is the person's.
                if camera_mode {
                    self.put_value(Value::View, from);
                }
            }
            Value::Reference => {
                p.timeline.camera_reference_mode = q.timeline.camera_reference_mode;
            }
            Value::View => {
                let (a, b) = (&mut p.appearance, &q.appearance);
                p.camera_state[3..5].copy_from_slice(&q.camera_state[3..5]);
                a.camera_attachment_basis = b.camera_attachment_basis;
                a.suppress_camera_transform = b.suppress_camera_transform;
            }
            Value::Light => p.light_state = q.light_state,
            Value::SelfShadow => {
                p.physics_interval = q.physics_interval;
                self.edit.self_shadow_mode = from.edit.self_shadow_mode;
            }
            Value::Gravity => {
                let (a, b) = (&mut p.physics, &q.physics);
                a.gravity_magnitude = b.gravity_magnitude;
                a.gravity_direction = b.gravity_direction;
                a.gravity_noise = b.gravity_noise;
                a.gravity_noise_enabled = b.gravity_noise_enabled;
            }
            Value::Accessory(slot) => {
                let of = |p: &Pmm| scope::accessory(p, slot);
                if let (Some(i), Some(j)) = (of(p), of(q)) {
                    let state = &mut p.accessories[i].state;
                    // The content holds it.
                    let additive = state.additive;
                    *state = q.accessories[j].state.clone();
                    state.additive = additive;
                }
            }
            Value::Bone(slot, _)
            | Value::Morph(slot, _)
            | Value::Ik(slot, _)
            | Value::Parent(slot, _)
            | Value::Visible(slot) => {
                let of = |p: &Pmm| scope::model(p, slot);
                if let (Some(i), Some(j)) = (of(p), of(q)) {
                    put_in_model(&mut p.models[i], &q.models[j], value);
                }
            }
        }
    }

    /// Everything on screen as `from` has it, which has the same models and accessories.
    pub(crate) fn put_values(&mut self, from: &Document) {
        for value in self.values_with(from) {
            self.put_value(value, from);
        }
    }

    /// The values on screen that are not as in `before` and not what the keys say either: more than
    /// a change of frame led to them. The view, which no save needs, is not among them.
    pub fn set_since(&self, before: &Document) -> Vec<Value> {
        let mut values = self.changed_values(before);
        let slots: Vec<u8> = values.iter().filter_map(|v| v.model()).collect();
        let keyed = self.by_keys(&slots);
        let of_view = |v: &Value| matches!(v, Value::View | Value::Reference);
        values.retain(|v| !of_view(v) && !keyed.has(self, *v));
        values
    }

    /// What the keys show at the current frame of the models in `slots`, the camera, the light and
    /// so on. The other models stay as they are.
    pub(crate) fn by_keys(&self, slots: &[u8]) -> Keyed {
        let mut doc = self.clone();
        let (frame, mode) = (doc.frame(), doc.pmm.physics.playback_mode);
        for (m, file) in doc.pmm.models.iter_mut().zip(&doc.models) {
            if slots.contains(&m.slot) {
                refresh::seek_model(m, file, frame, mode);
                m.bone_pose.iter_mut().for_each(|b| b.flags[1] = 0);
            }
        }
        let globals = doc.follows_global_keys();
        if globals {
            doc.pmm.camera_state[3..5].fill(0.0);
            doc.pmm.appearance.suppress_camera_transform = 0;
            doc.refresh_global_tracks();
            if !doc.camera_mode() {
                // A model whose file is missing gives none.
                if let Ok(anchors) = camera::saved_camera_anchors(&doc, CameraPoseRequest::Current)
                {
                    doc.post_model_reload(anchors);
                }
            }
        }
        Keyed { doc, globals }
    }

    /// The same as camera mode has it, whatever the mode is.
    pub(crate) fn scene_by_keys(&self) -> Keyed {
        let mut doc = self.clone();
        doc.pmm.settings.options[0] = 1;
        doc.by_keys(&[])
    }

    /// The pose of a bone as an undo ring holds it.
    pub(crate) fn bone_snapshot(&self, value: Value) -> Option<PoseSnapshot> {
        let Value::Bone(slot, bone) = value else {
            return None;
        };
        let m = &self.pmm.models[scope::model(&self.pmm, slot)?];
        snapshot(m, [bone as usize].into_iter()).pop()
    }
}

fn put_in_model(a: &mut pmm::Model, b: &pmm::Model, value: Value) {
    match value {
        Value::Bone(_, n) => {
            let n = n as usize;
            let (a, b) = (&mut a.bone_pose[n], &b.bone_pose[n]);
            (a.translation, a.rotation) = (b.translation, b.rotation);
            a.flags[..2].copy_from_slice(&b.flags[..2]);
        }
        Value::Morph(_, n) => a.morph_pose[n as usize] = b.morph_pose[n as usize],
        Value::Ik(_, n) => a.ik_pose[n as usize] = b.ik_pose[n as usize],
        Value::Parent(_, n) => a.selector_pose[n as usize] = b.selector_pose[n as usize],
        _ => a.selection.load_complete = b.selection.load_complete,
    }
}
