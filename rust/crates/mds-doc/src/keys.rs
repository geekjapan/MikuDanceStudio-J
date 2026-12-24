//! The keys of the document by track, for whoever names them instead of marking them.

use crate::scope::Content;
use crate::{bulk, not, Document, Error, GlobalTrack, Track};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmm::{AccessoryKey, BoneKey, CameraKey, DisplayKey};
use mds_formats::pmm::{GravityKey, LightKey, MorphKey, SelfShadowKey};
use mds_ops::BoneFacts;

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
}

/// The keys of the track of `head` in the order of their frames, each with its place in the pool.
fn track<K: Key>(pool: &KeyPool<K>, head: u32) -> impl Iterator<Item = (u32, &K)> {
    let mut at = head;
    pool.track(head).map(move |key| {
        let i = std::mem::replace(&mut at, key.next());
        (i, key)
    })
}

impl Document {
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
