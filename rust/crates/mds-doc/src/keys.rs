//! The keys of the document by track, for whoever names them instead of marking them.
//!
//! What the window does by the marks runs as its own command on the keys that [`Bench::mark`]
//! marks. The rest is written here: many keys in one walk along their track, and copies that tell
//! two bones of one name.

use crate::global::{self, DEFAULT_CAMERA_CURVE};
use crate::retarget::{Bench, Edit, KeyOptions, Target};
use crate::scope::{same_pool, Content};
use crate::{bulk, model, not, Command, Document, Error, GlobalTrack, Track};
use mds_edit::{mirrored_bone, Batch, BoneClip, BoneTarget, MorphClip};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmm::{self, AccessoryKey, BoneKey, CameraKey, DisplayKey, Pmm};
use mds_formats::pmm::{GravityKey, LightKey, MorphKey, SelfShadowKey};
use mds_ops::{BoneFacts, RangeScale};
use mds_scene::frame::{evaluate_model, interpolate_bone_segment, interpolate_morph};
use mds_scene::track::{self, CameraMode, LightMode};
use std::collections::HashMap;

/// A track, with the index of its model in `pmm.models` if it is one of a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Line {
    pub model: Option<usize>,
    pub track: Track,
}

/// A key of any track.
#[derive(Clone, Copy, Debug)]
pub enum AnyKey<'a> {
    Bone(&'a BoneKey),
    Morph(&'a MorphKey),
    Display(&'a DisplayKey),
    Camera(&'a CameraKey),
    Light(&'a LightKey),
    Shadow(&'a SelfShadowKey),
    Gravity(&'a GravityKey),
    Accessory(&'a AccessoryKey),
}

/// `$body` with the key in `$key`, whatever its kind is.
macro_rules! any {
    ($any:expr, $key:ident => $body:expr) => {
        match $any {
            AnyKey::Bone($key) => $body,
            AnyKey::Morph($key) => $body,
            AnyKey::Display($key) => $body,
            AnyKey::Camera($key) => $body,
            AnyKey::Light($key) => $body,
            AnyKey::Shadow($key) => $body,
            AnyKey::Gravity($key) => $body,
            AnyKey::Accessory($key) => $body,
        }
    };
}

impl AnyKey<'_> {
    pub fn frame(&self) -> u32 {
        any!(self, key => key.frame)
    }

    /// Whether a person marked it on the timeline.
    pub fn is_marked(&self) -> bool {
        any!(self, key => key.mark() != 0)
    }

    /// Whether both hold the same, wherever they are.
    pub fn holds_same(&self, other: &AnyKey) -> bool {
        fn same<K: Content>(a: &K, b: &K) -> bool {
            let mut b = b.clone();
            b.relink(a.frame(), a.previous(), a.next());
            a.same(&b)
        }
        match (self, other) {
            (AnyKey::Bone(a), AnyKey::Bone(b)) => same(*a, *b),
            (AnyKey::Morph(a), AnyKey::Morph(b)) => same(*a, *b),
            (AnyKey::Display(a), AnyKey::Display(b)) => same(*a, *b),
            (AnyKey::Camera(a), AnyKey::Camera(b)) => same(*a, *b),
            (AnyKey::Light(a), AnyKey::Light(b)) => same(*a, *b),
            (AnyKey::Shadow(a), AnyKey::Shadow(b)) => same(*a, *b),
            (AnyKey::Gravity(a), AnyKey::Gravity(b)) => same(*a, *b),
            (AnyKey::Accessory(a), AnyKey::Accessory(b)) => same(*a, *b),
            _ => false,
        }
    }

    /// Whether the values between this key and `next`, the one after it, are neither: they move
    /// from the one to the other.
    pub fn leads_elsewhere(&self, next: &AnyKey) -> bool {
        match (self, next) {
            (AnyKey::Bone(a), AnyKey::Bone(b)) => {
                (a.position, a.rotation) != (b.position, b.rotation)
            }
            (AnyKey::Morph(a), AnyKey::Morph(b)) => a.value != b.value,
            (AnyKey::Camera(a), AnyKey::Camera(b)) => {
                (a.eye, a.target, a.distance, a.fov) != (b.eye, b.target, b.distance, b.fov)
            }
            (AnyKey::Light(a), AnyKey::Light(b)) => {
                (a.color, a.direction) != (b.color, b.direction)
            }
            (AnyKey::Shadow(a), AnyKey::Shadow(b)) => a.distance != b.distance,
            (AnyKey::Gravity(a), AnyKey::Gravity(b)) => {
                (a.acceleration, a.direction) != (b.acceleration, b.direction)
            }
            (AnyKey::Accessory(a), AnyKey::Accessory(b)) => {
                (a.position, a.rotation, a.scale) != (b.position, b.rotation, b.scale)
                    || a.opacity_visible != b.opacity_visible
            }
            _ => false,
        }
    }
}

/// Keys for one track, in the order of their frames. Their links mean nothing.
#[derive(Clone, Debug)]
pub enum Keys {
    Bone(Vec<BoneKey>),
    Morph(Vec<MorphKey>),
    Display(Vec<DisplayKey>),
    Camera(Vec<CameraKey>),
    Light(Vec<LightKey>),
    Shadow(Vec<SelfShadowKey>),
    Gravity(Vec<GravityKey>),
    Accessory(Vec<AccessoryKey>),
}

/// The curve of the key at the end of a straight way.
const LINEAR: [u8; 16] = [
    20, 20, 20, 20, 20, 20, 20, 20, 107, 107, 107, 107, 107, 107, 107, 107,
];

/// The byte of an accessory for an opacity from 0 to 1, in whole percent.
pub fn opacity_byte(opacity: f32, visible: bool) -> u8 {
    let percent = (opacity * 100.0).round();
    // It cuts off what is below a percent, and most hundredths are a little less in binary.
    crate::save::opacity_visible((percent + 0.5) / 100.0, visible.into())
}

fn corrupt() -> Error {
    Error::Edit(mds_edit::Error::Corrupt)
}

/// The keys of the track of `head` in the order of their frames, each with its place in the pool.
fn track<K: Key>(pool: &KeyPool<K>, head: u32) -> impl Iterator<Item = (u32, &K)> {
    let mut at = head;
    pool.track(head).map(move |key| {
        let i = std::mem::replace(&mut at, key.next());
        (i, key)
    })
}

/// Marks the keys of a track that `marked` says of their frame and of whether they are marked now.
fn mark_track<K: Content>(pool: &mut KeyPool<K>, head: u32, marked: impl Fn(u32, bool) -> bool) {
    let other = track(pool, head).filter_map(|(i, key)| {
        let now = key.mark() != 0;
        let then = marked(key.frame(), now);
        (then != now).then_some((i, then))
    });
    // Leaves a pool where nothing changes shared.
    for (i, then) in other.collect::<Vec<_>>() {
        let key = pool.get_mut(i).expect("listed above");
        key.set_mark(then.into());
    }
}

/// A track of the two keys around a frame alone, for the functions that walk there from its head.
fn around<K: Content>(left: &K, right: Option<&K>) -> KeyPool<K> {
    let (mut head, mut end) = (left.clone(), right.cloned());
    head.relink(left.frame(), 0, u32::from(end.is_some()));
    if let Some(end) = &mut end {
        end.relink(end.frame(), 0, 0);
    }
    let mut pool = KeyPool::new(2, vec![head]).expect("one head fits");
    if let Some(end) = end {
        pool.insert(1, end);
    }
    pool
}

/// The key of the track at each of `frames`, which are in order. `made` makes the one that is not
/// there from the last key before it and the first one after it.
fn at_frames<K: Content>(
    pool: &KeyPool<K>,
    head: u32,
    frames: &[u32],
    made: impl Fn(&K, Option<&K>, u32) -> Option<K>,
) -> Option<Vec<K>> {
    let mut left = pool.get(head)?;
    let next = |key: &K| match key.next() {
        0 => Some(None),
        i => pool.get(i).filter(|n| n.frame() > key.frame()).map(Some),
    };
    let mut right = next(left)?;
    let keys = frames.iter().map(|&frame| {
        while let Some(key) = right.filter(|key| key.frame() <= frame) {
            (left, right) = (key, next(key)?);
        }
        let mut key = match left.frame() == frame {
            true => left.clone(),
            false => made(left, right, frame)?,
        };
        key.relink(frame, 0, 0);
        key.set_mark(0);
        Some(key)
    });
    keys.collect()
}

fn camera_at(left: &CameraKey, right: Option<&CameraKey>, frame: u32) -> Option<CameraKey> {
    let c = track::evaluate_camera(&around(left, right), frame.into(), CameraMode::Seek)?;
    Some(CameraKey {
        eye: c.position,
        target: c.rotation,
        distance: c.distance,
        fov: c.fov as i32,
        perspective: c.perspective,
        parent_model: c.parent_model,
        parent_bone: c.parent_bone,
        interpolation: DEFAULT_CAMERA_CURVE,
        ..CameraKey::default()
    })
}

fn light_at(left: &LightKey, right: Option<&LightKey>, frame: u32) -> Option<LightKey> {
    let pool = around(left, right);
    let [r, g, b, x, y, z] = track::evaluate_light(&pool, frame.into(), LightMode::FrameSeek)?;
    Some(LightKey {
        color: [r, g, b],
        direction: [x, y, z],
        ..LightKey::default()
    })
}

fn shadow_at(
    left: &SelfShadowKey,
    right: Option<&SelfShadowKey>,
    frame: u32,
) -> Option<SelfShadowKey> {
    let (mode, distance) = track::evaluate_self_shadow(&around(left, right), frame.into())?;
    Some(SelfShadowKey {
        mode,
        distance,
        ..SelfShadowKey::default()
    })
}

fn gravity_at(left: &GravityKey, right: Option<&GravityKey>, frame: u32) -> Option<GravityKey> {
    let g = track::evaluate_gravity(&around(left, right), frame.into(), true)?;
    Some(GravityKey {
        acceleration: g.acceleration,
        direction: g.direction,
        noise: g.noise,
        noise_enabled: g.noise_enabled,
        ..GravityKey::default()
    })
}

fn accessory_at(
    left: &AccessoryKey,
    right: Option<&AccessoryKey>,
    frame: u32,
) -> Option<AccessoryKey> {
    let a = track::evaluate_accessory(&around(left, right), 0, frame.into())?;
    Some(AccessoryKey {
        opacity_visible: opacity_byte(a.opacity, a.visible != 0),
        shadow: a.shadow_enabled,
        parent_model: a.parent_model,
        parent_bone: a.parent_bone,
        position: a.position,
        rotation: a.rotation,
        scale: a.scale,
        ..AccessoryKey::default()
    })
}

fn bones_at(m: &pmm::Model, bone: u32, frames: &[u32]) -> Option<Vec<BoneKey>> {
    let is_it = |b: &i32| *b == bone as i32;
    let turns = |link: usize| {
        let mut links = m.display_keys.track(0).map(|key| key.selectors.get(link));
        let first = links.next();
        links.any(|link| Some(link) != first)
    };
    // Where the outside parent changes, a key takes the place of the way between two. Then the
    // model with this one bone tells.
    let mut links = (0..).zip(&m.selector_bones);
    let alone = links.any(|(link, b)| is_it(b) && turns(link)).then(|| {
        let mut one = m.clone();
        one.bone_names.truncate(1);
        one.morph_names.clear();
        for b in &mut one.selector_bones {
            *b = if is_it(b) { 0 } else { -1 };
        }
        one
    });
    at_frames(&m.bone_keys, bone, frames, |left, right, frame| {
        let mut key = BoneKey {
            interpolation: LINEAR,
            ..left.clone()
        };
        let pose = match (&alone, right) {
            (Some(one), _) => {
                let mut one = one.clone();
                one.bone_keys = around(left, right);
                evaluate_model(&one, frame)?.bones.pop()?
            }
            (None, Some(right)) => interpolate_bone_segment(left, right, frame)?,
            (None, None) => return Some(key),
        };
        (key.position, key.rotation) = (pose.translation, pose.rotation);
        key.physics_disabled = pose.physics_disabled;
        Some(key)
    })
}

impl Document {
    /// The keys of `line` at `frames`, which are in order. Where there is none, one that holds what
    /// the track shows there, with straight curves. `None` when the links of the track are broken.
    pub fn keys_at(&self, line: Line, frames: &[u32]) -> Option<Keys> {
        let p = &self.pmm;
        let model = line.model.and_then(|m| p.models.get(m));
        Some(match (line.track, model) {
            (Track::Bone(b), Some(m)) => Keys::Bone(bones_at(m, b, frames)?),
            (Track::Morph(n), Some(m)) => {
                let between = |l: &MorphKey, r: Option<&MorphKey>, frame| {
                    let mut key = l.clone();
                    if let Some(r) = r {
                        key.value = interpolate_morph(l.value, r.value, l.frame, r.frame, frame);
                    }
                    Some(key)
                };
                Keys::Morph(at_frames(&m.morph_keys, n, frames, between)?)
            }
            (Track::Display, Some(m)) => {
                let held = |l: &DisplayKey, _: Option<&DisplayKey>, _| Some(l.clone());
                Keys::Display(at_frames(&m.display_keys, 0, frames, held)?)
            }
            (Track::Global(GlobalTrack::Camera), _) => {
                Keys::Camera(at_frames(&p.camera, 0, frames, camera_at)?)
            }
            (Track::Global(GlobalTrack::Light), _) => {
                Keys::Light(at_frames(&p.light, 0, frames, light_at)?)
            }
            (Track::Global(GlobalTrack::SelfShadow), _) => {
                Keys::Shadow(at_frames(&p.self_shadow, 0, frames, shadow_at)?)
            }
            (Track::Global(GlobalTrack::Gravity), _) => {
                Keys::Gravity(at_frames(&p.gravity, 0, frames, gravity_at)?)
            }
            (Track::Global(GlobalTrack::Accessory(slot)), _) => {
                let a = p.accessories.iter().find(|a| a.slot == slot)?;
                Keys::Accessory(at_frames(&a.keys, 0, frames, accessory_at)?)
            }
            _ => return None,
        })
    }

    /// The tracks of the model at `to` that take the keys of `lines`, which are of one model: the
    /// same ones there, and in another model the first ones of the same name. With `mirrored` a
    /// bone is that of the other side, if it has one.
    pub fn counterparts(
        &self,
        lines: &[Line],
        to: usize,
        mirrored: bool,
    ) -> Result<Vec<Option<Line>>, Error> {
        let raw = |n: &mds_formats::text::Sjis| cstr(&n.raw).to_vec();
        let first = |names: &[mds_formats::text::Sjis]| {
            let mut first = HashMap::new();
            for (i, n) in (0..).zip(names) {
                first.entry(raw(n)).or_insert(i);
            }
            first
        };
        let m = &self.pmm.models[to];
        let (bones, morphs) = (first(&m.bone_names), first(&m.morph_names));
        let skeleton = self.skeletons[to].as_ref();
        let skeleton = skeleton.ok_or(not("the model file is missing"))?;
        let rig = mirrored.then(|| model::rig(m, skeleton, false));
        let counterpart = |line: &Line| {
            let same = line.model == Some(to);
            let from = &self.pmm.models[line.model?];
            let track = match line.track {
                Track::Bone(b) => {
                    let name = raw(from.bone_names.get(b as usize)?);
                    let other = rig.as_ref().and_then(|rig| {
                        let i = mirrored_bone(rig, &name)?;
                        (cstr(&rig.bones[i].name) != name).then_some(i as u32)
                    });
                    let own = same.then_some(b).or_else(|| bones.get(&name).copied());
                    Track::Bone(other.or(own)?)
                }
                Track::Morph(n) if same => Track::Morph(n),
                Track::Morph(n) => {
                    Track::Morph(*morphs.get(&raw(from.morph_names.get(n as usize)?))?)
                }
                track => track,
            };
            Some(Line {
                model: Some(to),
                track,
            })
        };
        Ok(lines.iter().map(counterpart).collect())
    }

    /// Marks those keys of `line`, and no other of its keys, that `marked` says of their frame and
    /// of whether they are marked now.
    pub fn mark_keys(&mut self, line: Line, marked: impl Fn(u32, bool) -> bool) {
        let p = &mut self.pmm;
        let model = line.model.and_then(|m| p.models.get_mut(m));
        match (line.track, model) {
            (Track::Bone(b), Some(m)) => mark_track(&mut m.bone_keys, b, marked),
            (Track::Morph(n), Some(m)) => mark_track(&mut m.morph_keys, n, marked),
            (Track::Display, Some(m)) => mark_track(&mut m.display_keys, 0, marked),
            (Track::Global(GlobalTrack::Camera), _) => mark_track(&mut p.camera, 0, marked),
            (Track::Global(GlobalTrack::Light), _) => mark_track(&mut p.light, 0, marked),
            (Track::Global(GlobalTrack::SelfShadow), _) => {
                mark_track(&mut p.self_shadow, 0, marked)
            }
            (Track::Global(GlobalTrack::Gravity), _) => mark_track(&mut p.gravity, 0, marked),
            (Track::Global(GlobalTrack::Accessory(slot)), _) => {
                if let Ok(a) = global::accessory(p, slot) {
                    mark_track(&mut a.keys, 0, marked);
                }
            }
            _ => {}
        }
    }

    /// The keys of `line` in the order of their frames, each with its place in the pool. None for
    /// a track that is not there.
    pub fn keys_of(&self, line: Line) -> Vec<(u32, AnyKey<'_>)> {
        fn all<'a, K: Key>(
            pool: &'a KeyPool<K>,
            head: u32,
            any: fn(&'a K) -> AnyKey<'a>,
        ) -> Vec<(u32, AnyKey<'a>)> {
            track(pool, head).map(|(i, key)| (i, any(key))).collect()
        }
        let p = &self.pmm;
        let model = line.model.and_then(|m| p.models.get(m));
        match (line.track, model) {
            (Track::Bone(b), Some(m)) => all(&m.bone_keys, b, AnyKey::Bone),
            (Track::Morph(n), Some(m)) => all(&m.morph_keys, n, AnyKey::Morph),
            (Track::Display, Some(m)) => all(&m.display_keys, 0, AnyKey::Display),
            (Track::Global(GlobalTrack::Camera), _) => all(&p.camera, 0, AnyKey::Camera),
            (Track::Global(GlobalTrack::Light), _) => all(&p.light, 0, AnyKey::Light),
            (Track::Global(GlobalTrack::SelfShadow), _) => all(&p.self_shadow, 0, AnyKey::Shadow),
            (Track::Global(GlobalTrack::Gravity), _) => all(&p.gravity, 0, AnyKey::Gravity),
            (Track::Global(GlobalTrack::Accessory(slot)), _) => {
                let accessory = p.accessories.iter().find(|a| a.slot == slot);
                accessory.map_or(Vec::new(), |a| all(&a.keys, 0, AnyKey::Accessory))
            }
            _ => Vec::new(),
        }
    }

    /// The frame of the last key of all tracks.
    pub fn last_key_frame(&self) -> u32 {
        fn last<K: Key>(pool: &KeyPool<K>) -> u32 {
            let mut last = 0;
            for (i, key) in pool.records() {
                // An old deletion may have left a key that no track has.
                let has = |k: &K| k.next() == *i;
                if key.frame() > last && pool.get(key.previous()).is_some_and(has) {
                    last = key.frame();
                }
            }
            last
        }
        let p = &self.pmm;
        let of_model = |m: &pmm::Model| {
            let some = last(&m.bone_keys).max(last(&m.morph_keys));
            some.max(last(&m.display_keys))
        };
        let models = p.models.iter().map(of_model);
        let scene = [
            last(&p.camera),
            last(&p.light),
            last(&p.self_shadow),
            last(&p.gravity),
        ];
        let accessories = p.accessories.iter().map(|a| last(&a.keys));
        models.chain(scene).chain(accessories).max().unwrap_or(0)
    }

    /// What the file of the model at `model` in `pmm.models` says of its bones.
    pub fn bone_facts(&self, model: usize) -> Result<Vec<BoneFacts>, Error> {
        let skeleton = self.skeletons[model].as_ref();
        let skeleton = skeleton.ok_or(not("the model file is missing"))?;
        let facts = bulk::facts(&self.models[model], &self.pmm.models[model], skeleton)?;
        Ok(facts.bones)
    }

    /// Whether a rigid body is attached to a bone of the model at `model`.
    pub fn has_rigid_body(&self, model: usize, bone: usize) -> bool {
        let skeleton = self.skeletons.get(model).and_then(Option::as_ref);
        skeleton.is_some_and(|s| s.bones.get(bone).is_some_and(|b| b.2))
    }
}

fn cstr(s: &[u8]) -> &[u8] {
    s.split(|&b| b == 0).next().unwrap_or_default()
}

/// What the curve of one lane of a bone key that is put on a track becomes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lane {
    /// That of the key in the same place, or else that of the key which is put.
    #[default]
    Kept,
    /// That of the key which is put.
    Given,
    /// What automatic interpolation gives, with the ends that it shares with the keys beside it.
    Auto,
}

/// [`write_with`] for keys that have no more to do.
fn write<K: Content>(
    pool: &mut KeyPool<K>,
    head: u32,
    free: &mut u32,
    keys: Vec<K>,
) -> Result<(), Error> {
    write_with(pool, head, free, keys, |_, _, _, _| Ok(()))
}

/// Writes `keys` into the track of `head` in one walk: over the keys of the same frames, and else
/// into the lowest free records. `free` is the first record that may be free. `then` runs for each
/// key while the later ones are still to come, with its index, its place and the key that was
/// there.
fn write_with<K: Content>(
    pool: &mut KeyPool<K>,
    head: u32,
    free: &mut u32,
    keys: Vec<K>,
    mut then: impl FnMut(&mut KeyPool<K>, usize, u32, Option<K>) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut at = head;
    for (i, mut key) in keys.into_iter().enumerate() {
        let frame = key.frame();
        let (now, previous, next) = loop {
            let here = pool.get(at).ok_or(corrupt())?;
            let (now, next) = (here.frame(), here.next());
            if next == 0 {
                break (now, here.previous(), next);
            }
            match pool.get(next).ok_or(corrupt())?.frame() {
                then if then <= now => return Err(corrupt()),
                then if then <= frame => at = next,
                _ => break (now, here.previous(), next),
            }
        };
        if now == frame {
            key.relink(frame, previous, next);
            let there = pool.get_mut(at).ok_or(corrupt())?;
            let old = std::mem::replace(there, key);
            then(pool, i, at, Some(old))?;
            continue;
        }
        if now > frame {
            return Err(corrupt());
        }
        let full = Error::Edit(mds_edit::Error::Full {
            pool: "keys",
            limit: pool.capacity(),
        });
        let fresh = pool.allocate_from_cursor(free).ok_or(full)?;
        key.relink(frame, at, next);
        pool.insert(fresh, key).ok_or(corrupt())?;
        for (near, forward) in [(at, true), (next, false)] {
            if let Some(near) = pool.get_mut(near).filter(|_| forward || next != 0) {
                let (frame, previous, next) = (near.frame(), near.previous(), near.next());
                match forward {
                    true => near.relink(frame, previous, fresh),
                    false => near.relink(frame, fresh, next),
                }
            }
        }
        at = fresh;
        then(pool, i, at, None)?;
    }
    Ok(())
}

/// The keys of one track, each by its place in the pool.
pub type Held = (Line, Vec<u32>);

/// Which keys go onto which track, for [`Bench::copy_keys`].
#[derive(Clone, Debug)]
pub struct Copies {
    pub from: Line,
    pub keys: Vec<u32>,
    pub to: Line,
}

/// A key on its way to the track of `to`.
struct Clip<K> {
    /// Its place in the pool. The window registers what it pastes in this order.
    place: u32,
    /// Of two for one frame of a track the one of the higher track stays, or the later one.
    rank: (u32, u32),
    to: u32,
    /// After the first one of all.
    frame: u32,
    key: K,
}

/// The clips in the order of their places without those that another one goes over, and how many
/// these were.
fn settled<K>(mut clips: Vec<Clip<K>>) -> (Vec<Clip<K>>, u32) {
    clips.sort_by_key(|c| (c.place, c.rank));
    let mut left: Vec<Clip<K>> = Vec::with_capacity(clips.len());
    let mut taken = HashMap::with_capacity(clips.len());
    let mut merged = 0;
    for clip in clips {
        let at = *taken.entry((clip.to, clip.frame)).or_insert(left.len());
        match left.get_mut(at) {
            None => left.push(clip),
            Some(other) => {
                merged += 1;
                if clip.rank > other.rank {
                    *other = clip;
                }
            }
        }
    }
    (left, merged)
}

/// What a display key has, by the place of the chains and of the attached bones in the model that
/// it goes to.
struct Display {
    visible: u8,
    ik: Vec<(usize, u8)>,
    links: Vec<(usize, [i32; 2])>,
}

/// The keys for one model.
#[derive(Default)]
struct ModelClips {
    bones: Vec<Clip<BoneKey>>,
    morphs: Vec<Clip<MorphKey>>,
    displays: Vec<Clip<Display>>,
}

fn paste<K: global::GlobalKey + Content>(
    pool: &mut KeyPool<K>,
    last: &mut i32,
    clips: Vec<Clip<K>>,
    first: u32,
) -> Result<u32, Error> {
    let (clips, merged) = settled(clips);
    let mut batch = global::Batch::of(pool);
    for clip in clips {
        let frame = first + clip.frame;
        global::insert_in(&mut batch, pool, frame, true, |k| {
            let links = (k.previous(), k.next());
            *k = clip.key;
            k.relink(frame, links.0, links.1);
        })?;
        *last = (*last).max(frame as i32);
    }
    Ok(merged)
}

impl Document {
    /// For each chain or attached bone of the model `to` the place of the one of `from` whose
    /// switch or link it takes.
    fn display_places(&self, from: usize, to: usize) -> [Vec<Option<usize>>; 2] {
        let (a, b) = (&self.pmm.models[from], &self.pmm.models[to]);
        let place = |theirs: &[i32], ours: &[i32]| {
            let name = |m: &pmm::Model, bone: i32| {
                let bone = usize::try_from(bone).ok()?;
                Some(cstr(&m.bone_names.get(bone)?.raw).to_vec())
            };
            let theirs: Vec<_> = theirs.iter().map(|&bone| name(a, bone)).collect();
            let ours = ours.iter().enumerate().map(|(i, &bone)| match from == to {
                true => Some(i),
                // The whole model has no name in either.
                false => theirs.iter().position(|n| *n == name(b, bone)),
            });
            ours.collect()
        };
        [
            place(&a.ik_bones, &b.ik_bones),
            place(&a.selector_bones, &b.selector_bones),
        ]
    }

    /// Adds the keys of `held` to `clips` for `to`, at the frames that `frame` gives.
    fn clip(
        &self,
        clips: &mut ModelClips,
        (line, keys): (Line, &[u32]),
        to: Line,
        frame: &impl Fn(u32) -> u32,
    ) -> Result<(), Error> {
        fn all<K: Content>(
            pool: &KeyPool<K>,
            (keys, rank, to): (&[u32], u32, u32),
            frame: &impl Fn(u32) -> u32,
        ) -> Result<Vec<Clip<K>>, Error> {
            let clip = |&place: &u32| {
                let key = pool.get(place).ok_or(corrupt())?.clone();
                Ok(Clip {
                    place,
                    rank: (rank, key.frame()),
                    to,
                    frame: frame(key.frame()),
                    key,
                })
            };
            keys.iter().map(clip).collect()
        }
        let wrong = || not("keys of another kind");
        let from = line.model.ok_or_else(wrong)?;
        let m = &self.pmm.models[from];
        match (line.track, to.track) {
            (Track::Bone(b), Track::Bone(to)) => {
                clips.bones.extend(all(&m.bone_keys, (keys, b, to), frame)?);
            }
            (Track::Morph(n), Track::Morph(to)) => {
                clips
                    .morphs
                    .extend(all(&m.morph_keys, (keys, n, to), frame)?);
            }
            (Track::Display, Track::Display) => {
                let to = to.model.ok_or_else(wrong)?;
                let [ik, links] = self.display_places(from, to);
                let models = &self.pmm.models;
                let link = |[slot, bone]: [i32; 2]| {
                    // As the paste of the window ties them.
                    let model = models.iter().find(|m| i32::from(m.slot) == slot);
                    match model.map(|m| m.bone_names.len() as i32) {
                        None if slot >= 0 => [-1, 0],
                        Some(bones) if bones < bone => [slot, 0],
                        _ => [slot, bone],
                    }
                };
                for clip in all(&m.display_keys, (keys, 0, 0), frame)? {
                    let k = &clip.key;
                    let of = |places: &[Option<usize>]| -> Vec<(usize, usize)> {
                        let places = places.iter().enumerate();
                        places.filter_map(|(i, from)| Some((i, (*from)?))).collect()
                    };
                    let ik = of(&ik).into_iter();
                    let ik = ik.map(|(i, from)| (i, k.ik_enabled.get(from).copied().unwrap_or(1)));
                    let links = of(&links).into_iter().map(|(i, from)| {
                        (i, link(k.selectors.get(from).copied().unwrap_or([-1, 0])))
                    });
                    let key = Display {
                        visible: k.visible,
                        ik: ik.collect(),
                        links: links.collect(),
                    };
                    clips.displays.push(Clip {
                        place: clip.place,
                        rank: clip.rank,
                        to: 0,
                        frame: clip.frame,
                        key,
                    });
                }
            }
            _ => return Err(wrong()),
        }
        Ok(())
    }

    /// Registers `clips` in the model at `i` from frame `first` on, as the paste of the window does,
    /// but with the values of the keys as they are.
    fn paste_clips(
        &mut self,
        i: usize,
        clips: ModelClips,
        first: u32,
        reflected: bool,
    ) -> Result<u32, Error> {
        let skeleton = self.skeletons[i].as_ref();
        let skeleton = skeleton.ok_or(not("the model file is missing"))?;
        let (m, edit) = (&mut self.pmm.models[i], &mut self.edit.models[i]);
        let physics = model::Physics {
            checkbox: true,
            mode: 0,
        };
        let rig = model::rig(m, skeleton, false);
        let extra = model::extra(m, skeleton, edit, physics);
        let (bones, a) = settled(clips.bones);
        let (morphs, b) = settled(clips.morphs);
        let (displays, c) = settled(clips.displays);
        let offset = first as i32;
        model::with_tracks(m, &mut edit.search_cursor, |t| {
            let mut t = Batch::new(t, &rig);
            if !bones.is_empty() {
                t.tracks.reset_bone_cursor(&rig);
            }
            for Clip { to, frame, key, .. } in bones {
                let clip = BoneClip {
                    name: Vec::new(),
                    frame,
                    rotation: key.rotation,
                    position: key.position,
                    physics_disabled: key.physics_disabled,
                    interpolation: key.interpolation,
                };
                let to = match reflected {
                    true => BoneTarget::Reflected(to),
                    false => BoneTarget::Exact(to),
                };
                t.register_bone_key_recording(&extra, &clip, offset, to, |_, _| {})?;
            }
            if !morphs.is_empty() {
                t.tracks.reset_morph_cursor(&rig);
            }
            for Clip { to, frame, key, .. } in morphs {
                let clip = MorphClip {
                    name: Vec::new(),
                    frame,
                    value: key.value,
                };
                t.register_morph_at(to as usize, &clip, offset)?;
            }
            if !displays.is_empty() {
                t.tracks.reset_display_cursor();
            }
            for Clip { frame, key, .. } in displays {
                t.register_display_at(first + frame, key.visible, &key.ik, &key.links)?;
            }
            Ok::<_, Error>(a + b + c)
        })
    }
}

impl Bench {
    /// Writes `keys` to `line`, each over the key of its frame or into the lowest free record, as if
    /// one after the other were registered. `lanes` is for the keys of a bone.
    pub fn put_keys(&mut self, line: Line, keys: Keys, lanes: &[[Lane; 4]]) -> Result<(), Error> {
        fn last<K: Key>(keys: &[K]) -> u32 {
            keys.last().map_or(0, |k| k.frame())
        }
        let doc = self.keys_mut(line.model)?;
        let mut free = 0;
        let p = &mut doc.pmm;
        if let Some(i) = line.model {
            let m = &mut p.models[i];
            let last = match (line.track, keys) {
                (Track::Bone(b), Keys::Bone(keys)) => {
                    let last = last(&keys);
                    let has_auto = lanes.iter().flatten().any(|lane| *lane == Lane::Auto);
                    let rig = match doc.skeletons[i].as_ref().filter(|_| has_auto) {
                        Some(skeleton) => Some(model::rig(m, skeleton, true)),
                        None if has_auto => return Err(not("the model file is missing")),
                        None => None,
                    };
                    write_with(&mut m.bone_keys, b, &mut free, keys, |pool, i, at, old| {
                        let Some(lanes) = lanes.get(i) else {
                            return Ok(());
                        };
                        for (lane, what) in lanes.iter().enumerate() {
                            match (what, &old, &rig) {
                                (Lane::Kept, Some(old), _) => {
                                    let key = pool.get_mut(at).ok_or(corrupt())?;
                                    for point in (lane..16).step_by(4) {
                                        key.interpolation[point] = old.interpolation[point];
                                    }
                                }
                                (Lane::Auto, _, Some(rig)) => {
                                    mds_edit::rebuild_interpolation(pool, rig, at, lane)?;
                                }
                                _ => {}
                            }
                        }
                        Ok(())
                    })?;
                    last
                }
                (Track::Morph(n), Keys::Morph(keys)) => {
                    let last = last(&keys);
                    write(&mut m.morph_keys, n, &mut free, keys)?;
                    last
                }
                (Track::Display, Keys::Display(keys)) => {
                    let last = last(&keys);
                    write(&mut m.display_keys, 0, &mut free, keys)?;
                    last
                }
                _ => return Err(not("keys of another kind")),
            };
            m.selection.max_frame = m.selection.max_frame.max(last);
            if free > 0 {
                doc.edit.models[i].search_cursor = free;
            }
            doc.bump_last_registered(i);
            return Ok(());
        }
        let last = match (line.track, keys) {
            (Track::Global(GlobalTrack::Camera), Keys::Camera(keys)) => {
                let last = last(&keys);
                write(&mut p.camera, 0, &mut free, keys)?;
                last
            }
            (Track::Global(GlobalTrack::Light), Keys::Light(keys)) => {
                let last = last(&keys);
                write(&mut p.light, 0, &mut free, keys)?;
                last
            }
            (Track::Global(GlobalTrack::SelfShadow), Keys::Shadow(keys)) => {
                let last = last(&keys);
                write(&mut p.self_shadow, 0, &mut free, keys)?;
                last
            }
            (Track::Global(GlobalTrack::Gravity), Keys::Gravity(keys)) => {
                let last = last(&keys);
                write(&mut p.gravity, 0, &mut free, keys)?;
                last
            }
            (Track::Global(GlobalTrack::Accessory(slot)), Keys::Accessory(keys)) => {
                let last = last(&keys);
                let a = global::accessory(p, slot)?;
                write(&mut a.keys, 0, &mut free, keys)?;
                last
            }
            _ => return Err(not("keys of another kind")),
        };
        let registered = &mut p.timeline.last_registered_frame;
        *registered = (*registered).max(last as i32);
        Ok(())
    }

    /// Computes the curves of the lanes of the bone keys at `places` as automatic interpolation
    /// does, in this order: with those of the keys beside them.
    pub fn rebuild_curves(&mut self, line: Line, places: &[(u32, [bool; 4])]) -> Result<(), Error> {
        let (Some(i), Track::Bone(_)) = (line.model, line.track) else {
            return Err(not("no curves to compute"));
        };
        let doc = self.keys_mut(line.model)?;
        let skeleton = doc.skeletons[i].as_ref();
        let skeleton = skeleton.ok_or(not("the model file is missing"))?;
        let m = &mut doc.pmm.models[i];
        let rig = model::rig(m, skeleton, true);
        for (place, lanes) in places {
            for lane in (0..4).filter(|&lane| lanes[lane]) {
                mds_edit::rebuild_interpolation(&mut m.bone_keys, &rig, *place, lane)?;
            }
        }
        Ok(())
    }

    /// Gives the keys at `places` of a bone or of the camera the curves that `curve` makes of a
    /// channel and its curve now, `[x1, y1, x2, y2]`. A bone has the channels x, y, z and rotation,
    /// the camera distance and field of view, too.
    pub fn write_curves(
        &mut self,
        line: Line,
        places: &[u32],
        curve: impl Fn(usize, [u8; 4]) -> [u8; 4],
    ) -> Result<(), Error> {
        let p = &mut self.keys_mut(line.model)?.pmm;
        for &place in places {
            match (line.track, line.model) {
                (Track::Bone(_), Some(i)) => {
                    let key = p.models[i].bone_keys.get_mut(place).ok_or(corrupt())?;
                    for c in 0..4 {
                        let new = curve(c, [0, 4, 8, 12].map(|row| key.interpolation[row + c]));
                        for (row, v) in new.into_iter().enumerate() {
                            key.interpolation[4 * row + c] = v;
                        }
                    }
                }
                (Track::Global(GlobalTrack::Camera), _) => {
                    let key = p.camera.get_mut(place).ok_or(corrupt())?;
                    for c in 0..6 {
                        let new = curve(c, key.interpolation.map(|row| row[c]));
                        for (row, v) in key.interpolation.iter_mut().zip(new) {
                            row[c] = v;
                        }
                    }
                }
                _ => return Err(not("a track without curves")),
            }
        }
        Ok(())
    }

    /// Goes to the mode of `held`, which are tracks of one model or of the scene, and marks these
    /// keys and no other.
    pub fn mark(&mut self, held: &[Held]) -> Result<(), Error> {
        fn set<K: Content>(pool: &mut KeyPool<K>, places: &[u32]) -> Result<(), Error> {
            for &place in places {
                pool.get_mut(place).ok_or(corrupt())?.set_mark(1);
            }
            Ok(())
        }
        let model = held.first().and_then(|(line, _)| line.model);
        let slot = model.map(|m| self.doc().pmm.models[m].slot);
        let frame = self.screen().frame();
        self.at(slot.map_or(Target::Scene, Target::Model), frame)?;
        let p = &mut self.keys_mut(model)?.pmm;
        for (line, places) in held {
            if line.model != model {
                return Err(not("keys of two modes"));
            }
            let m = line.model.map(|m| &mut p.models[m]);
            match (line.track, m) {
                (Track::Bone(_), Some(m)) => set(&mut m.bone_keys, places)?,
                (Track::Morph(_), Some(m)) => set(&mut m.morph_keys, places)?,
                (Track::Display, Some(m)) => set(&mut m.display_keys, places)?,
                (Track::Global(GlobalTrack::Camera), _) => set(&mut p.camera, places)?,
                (Track::Global(GlobalTrack::Light), _) => set(&mut p.light, places)?,
                (Track::Global(GlobalTrack::SelfShadow), _) => set(&mut p.self_shadow, places)?,
                (Track::Global(GlobalTrack::Gravity), _) => set(&mut p.gravity, places)?,
                (Track::Global(GlobalTrack::Accessory(slot)), _) => {
                    set(&mut global::accessory(p, slot)?.keys, places)?;
                }
                _ => return Err(not("a track without a model")),
            }
        }
        Ok(())
    }

    /// Deletes the marked keys. A marked head goes back to its first values and, unlike in the
    /// window, keeps the keys after it.
    pub fn delete_marked(&mut self, options: KeyOptions) -> Result<(), Error> {
        if self.doc().camera_mode() {
            return global::delete_selected(&mut self.keys_mut(None)?.pmm, false);
        }
        let first = |doc: &Document| {
            let keys = &doc.selected_model()?.bone_keys;
            let marked = keys.track(0).any(|k| k.allocated != 0);
            keys.get(0).map(|k| (marked, k.next == 0, k.interpolation))
        };
        let was = first(self.doc());
        self.apply_as(Edit::new(Command::DeleteSelectedKeys)?, Some(options))?;
        // The window takes the first key of the first bone for the one beside the only key of any
        // other bone, and straightens its curves.
        if let (Some((marked, _, curves)), Some((_, alone, now))) = (was, first(self.doc())) {
            if !(marked && alone) && now != curves {
                let doc = self.doc_mut();
                let i = doc.active_model()?;
                let key = doc.pmm.models[i].bone_keys.get_mut(0);
                key.ok_or(corrupt())?.interpolation = curves;
            }
        }
        Ok(())
    }

    /// Copies keys, all to one model or to the scene, so that the one at the frame `from` comes to
    /// the frame `to`. `mirrored` reflects the poses. Returns how many another one of them went
    /// over.
    pub fn copy_keys(
        &mut self,
        copies: &[Copies],
        [from, to]: [u32; 2],
        mirrored: bool,
    ) -> Result<u32, Error> {
        fn scene<K: Content>(
            clips: &mut Vec<Clip<K>>,
            pool: &KeyPool<K>,
            (keys, rank, from): (&[u32], u32, u32),
        ) -> Result<(), Error> {
            for &place in keys {
                let key = pool.get(place).ok_or(corrupt())?.clone();
                clips.push(Clip {
                    place,
                    rank: (rank, key.frame()),
                    to: 0,
                    frame: key.frame() - from,
                    key,
                });
            }
            Ok(())
        }
        for copy in copies {
            self.keys_mut(copy.from.model)?;
        }
        let model = copies.iter().find_map(|copy| copy.to.model);
        let doc = self.keys_mut(model)?;
        let mut clips = ModelClips::default();
        let (mut cameras, mut lights) = (Vec::new(), Vec::new());
        let (mut shadows, mut gravity) = (Vec::new(), Vec::new());
        let mut accessories: Vec<(u8, Vec<Clip<AccessoryKey>>)> = Vec::new();
        let p = &doc.pmm;
        for Copies {
            from: line,
            keys,
            to,
        } in copies
        {
            let keys = &keys[..];
            match (line.track, to.track) {
                (Track::Global(GlobalTrack::Accessory(a)), Track::Global(on)) => {
                    let GlobalTrack::Accessory(b) = on else {
                        return Err(not("keys of another kind"));
                    };
                    let i = accessories.iter().position(|(slot, _)| *slot == b);
                    let i = i.unwrap_or_else(|| {
                        accessories.push((b, Vec::new()));
                        accessories.len() - 1
                    });
                    let of = p.accessories.iter().find(|x| x.slot == a);
                    let of = of.ok_or(not("no accessory in that slot"))?;
                    scene(&mut accessories[i].1, &of.keys, (keys, a.into(), from))?;
                }
                (Track::Global(a), Track::Global(b)) if a == b => match a {
                    GlobalTrack::Camera => scene(&mut cameras, &p.camera, (keys, 0, from))?,
                    GlobalTrack::Light => scene(&mut lights, &p.light, (keys, 0, from))?,
                    GlobalTrack::SelfShadow => {
                        scene(&mut shadows, &p.self_shadow, (keys, 0, from))?;
                    }
                    _ => scene(&mut gravity, &p.gravity, (keys, 0, from))?,
                },
                _ if to.model == model => {
                    doc.clip(&mut clips, (*line, keys), *to, &|frame| frame - from)?;
                }
                _ => return Err(not("keys for two models")),
            }
        }
        // A paste of the window leaves the last frame of the scene behind the keys of a model.
        let mut frame = 0;
        let mut merged = 0;
        if let Some(i) = model {
            merged = doc.paste_clips(i, clips, to, mirrored)?;
            frame = doc.pmm.models[i].selection.max_frame;
        }
        let Pmm {
            camera,
            light,
            self_shadow,
            gravity: of_gravity,
            accessories: of_accessories,
            timeline,
            ..
        } = &mut doc.pmm;
        let last = &mut timeline.last_registered_frame;
        *last = (*last).max(frame as i32);
        merged += paste(camera, last, cameras, to)?;
        merged += paste(light, last, lights, to)?;
        merged += paste(self_shadow, last, shadows, to)?;
        merged += paste(of_gravity, last, gravity, to)?;
        for (slot, clips) in accessories {
            let a = of_accessories.iter_mut().find(|a| a.slot == slot);
            let a = a.ok_or(not("no accessory in that slot"))?;
            merged += paste(&mut a.keys, last, clips, to)?;
        }
        Ok(merged)
    }

    /// Stretches the keys of the model at `model` as [`Command::ScaleFrames`] does, but each on its
    /// own track, also of two of one name, and with the link of the whole model. Returns how many
    /// another one went over.
    pub fn retime_keys(
        &mut self,
        model: usize,
        p: &RangeScale,
        options: KeyOptions,
    ) -> Result<u32, Error> {
        p.validate().map_err(bulk::ops)?;
        let (start, end) = (p.start as u32, p.end as u32);
        let m = &self.doc().pmm.models[model];
        let mut tracks = Vec::new();
        if p.bones {
            tracks.extend((0..m.bone_names.len() as u32).map(Track::Bone));
        }
        if p.morphs {
            tracks.extend((0..m.morph_names.len() as u32).map(Track::Morph));
        }
        if p.display {
            tracks.push(Track::Display);
        }
        let held = tracks.into_iter().map(|track| {
            let line = Line {
                model: Some(model),
                track,
            };
            let keys = self.doc().keys_of(line).into_iter();
            // The first display key stays as it is.
            let keys = keys.filter(|(_, k)| {
                k.frame() >= start && (k.frame() != 0 || !matches!(track, Track::Display))
            });
            (line, keys.map(|(place, _)| place).collect::<Vec<_>>())
        });
        let held: Vec<Held> = held.filter(|(_, keys)| !keys.is_empty()).collect();
        if held.is_empty() {
            return Ok(0);
        }
        let mut clips = ModelClips::default();
        let frame = |f| mds_ops::scaled_relative(f, start, end, p.scale);
        for (line, keys) in &held {
            self.doc().clip(&mut clips, (*line, keys), *line, &frame)?;
        }
        // Of the bones and morphs the first key is one of `held`.
        let over_first = start == 0 && clips.displays.iter().any(|clip| clip.frame == 0);
        self.mark(&held)?;
        self.delete_marked(options)?;
        let doc = self.keys_mut(Some(model))?;
        let merged = doc.paste_clips(model, clips, start, false)?;
        doc.bump_last_registered(model);
        Ok(merged + u32::from(over_first))
    }

    /// Shifts every key of `morphs` but the first of each track by `by` frames, which must not
    /// lead past the last one. Those that would come to frame 0 or before it go.
    pub fn shift_morphs(&mut self, model: usize, morphs: &[u32], by: i32) -> Result<(), Error> {
        let doc = self.keys_mut(Some(model))?;
        mds_ops::shift_morph_frames(&mut doc.pmm, model, morphs, by).map_err(bulk::ops)?;
        let m = &mut doc.pmm.models[model];
        let keys = morphs.iter().flat_map(|&morph| m.morph_keys.track(morph));
        let last = keys.map(|key| key.frame).max().unwrap_or(0);
        m.selection.max_frame = m.selection.max_frame.max(last);
        doc.bump_last_registered(model);
        Ok(())
    }

    /// [`Command::FrameLine`] `count` times at the current frame.
    pub fn frame_lines(
        &mut self,
        morph: bool,
        insert: bool,
        count: u32,
        options: KeyOptions,
    ) -> Result<(), Error> {
        let pools = |doc: &Document| {
            let m = doc.selected_model()?;
            Some((m.bone_keys.clone(), m.morph_keys.clone()))
        };
        let before = pools(self.doc());
        let e = &mut self.doc_mut().edit;
        let theirs = std::mem::replace(&mut e.auto_interpolation, options.auto_interpolation);
        let done = self.doc_mut().frame_lines(morph, insert, count);
        self.doc_mut().edit.auto_interpolation = theirs;
        self.doc_mut().unlink_free_records();
        // The window leaves the last frame of the scene behind the keys of a model.
        if let (true, Some(was), Some(now)) = (insert, before, pools(self.doc())) {
            if !(same_pool(&was.0, &now.0) && same_pool(&was.1, &now.1)) {
                let i = self.doc().active_model()?;
                self.doc_mut().bump_last_registered(i);
            }
        }
        done
    }
}
