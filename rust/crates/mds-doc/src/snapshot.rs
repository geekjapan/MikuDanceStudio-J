//! What the copies of a document share, so that keeping one to come back to costs little: the
//! model files and the undo rings here, and the key pools ([`mds_formats::key_pool`]).

use crate::history::{Entry, History};
use crate::{Document, ModelFile};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::{pmd, pmx};
use std::collections::BTreeSet;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

/// Shared by its clones until one of them is written.
#[derive(Clone, Debug, Default)]
pub struct Shared<T>(Arc<T>);

impl<T> Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}

impl ModelFile {
    /// Both are the same loaded file, which no edit of either has touched since they were one.
    /// `false` does not mean that the content differs.
    pub fn shares(&self, other: &ModelFile) -> bool {
        match (self, other) {
            (ModelFile::Pmx(a), ModelFile::Pmx(b)) => Arc::ptr_eq(a, b),
            (ModelFile::Pmd(a), ModelFile::Pmd(b)) => Arc::ptr_eq(a, b),
            (ModelFile::Missing, ModelFile::Missing) => true,
            _ => false,
        }
    }
}

/// The storage of documents, each counted once however many of them share it.
#[derive(Default)]
pub struct Storage(BTreeSet<usize>);

impl Storage {
    /// About how many bytes `doc` takes that no document before it did.
    pub fn add(&mut self, doc: &Document) -> usize {
        let p = &doc.pmm;
        let mut bytes = self.pool(&p.camera)
            + self.pool(&p.light)
            + self.pool(&p.self_shadow)
            + self.pool(&p.gravity)
            + size_of_val(&p.accessories[..]);
        for a in &p.accessories {
            bytes += self.pool(&a.keys);
        }
        for m in &p.models {
            bytes += self.pool(&m.bone_keys) + self.pool(&m.morph_keys);
            bytes += self.pool(&m.display_keys);
            // Not shared: the tables of the model, a name of about 40 bytes for each row.
            bytes += (m.bone_names.len() + m.morph_names.len()) * 100;
            bytes += size_of_val(&m.bone_pose[..]) + size_of_val(&m.morph_pose[..]);
        }
        for file in &doc.models {
            bytes += match file {
                ModelFile::Pmx(p) => self.once(Arc::as_ptr(p).addr(), || pmx_bytes(p)),
                ModelFile::Pmd(p) => self.once(Arc::as_ptr(p).addr(), || pmd_bytes(p)),
                ModelFile::Missing => 0,
            };
        }
        for e in &doc.edit.models {
            let ring = &e.history;
            bytes += self.once(Arc::as_ptr(&ring.0).addr(), || ring_bytes(ring));
            bytes += e.physics_pose.as_ref().map_or(0, |p| size_of_val(&p[..]));
        }
        bytes
    }

    fn once(&mut self, at: usize, bytes: impl FnOnce() -> usize) -> usize {
        match self.0.insert(at) {
            true => bytes(),
            false => 0,
        }
    }

    fn pool<K: Key>(&mut self, pool: &KeyPool<K>) -> usize {
        let parts = pool.storage().into_iter();
        parts.map(|(at, bytes)| self.once(at, || bytes)).sum()
    }
}

fn pmx_bytes(p: &pmx::Pmx) -> usize {
    use pmx::Offsets::*;
    let morphs = p.morphs.iter().map(|m| match &m.offsets {
        Group(v) => size_of_val(&v[..]),
        Vertex(v) => size_of_val(&v[..]),
        Bone(v) => size_of_val(&v[..]),
        Uv(v) => size_of_val(&v[..]),
        Material(v) => size_of_val(&v[..]),
        Impulse(v) => size_of_val(&v[..]),
        None => 0,
    });
    let uvs = p.vertices.iter().map(|v| size_of_val(&v.extra_uv[..]));
    size_of_val(&p.vertices[..])
        + size_of_val(&p.indices[..])
        + size_of_val(&p.bones[..])
        + p.trailing.len()
        + morphs.sum::<usize>()
        + uvs.sum::<usize>()
}

fn pmd_bytes(p: &pmd::Pmd) -> usize {
    size_of_val(&p.vertices[..])
        + size_of_val(&p.indices[..])
        + size_of_val(&p.bones[..])
        + p.trailing.len()
        + p.morphs
            .iter()
            .map(|m| size_of_val(&m.offsets[..]))
            .sum::<usize>()
}

fn ring_bytes(ring: &History) -> usize {
    let entry = |e: &Entry| match e {
        Entry::Empty => 0,
        Entry::BonePose(pose) | Entry::BonePoseWithFrame { pose, .. } => size_of_val(&pose[..]),
        Entry::Pose { pose, after, .. } => size_of_val(&pose[..]) + size_of_val(&after[..]),
        Entry::BoneKeys { pose, keys, .. } | Entry::ChainedBoneKeys { pose, keys, .. } => {
            size_of_val(&pose[..]) + size_of_val(&keys[..])
        }
    };
    ring.undo.iter().chain(&ring.redo).map(entry).sum()
}
