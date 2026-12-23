//! The per-model undo and redo rings of `src/model/model_keyframe_edit.cpp`
//! (`UndoModelEdit` VA 0x004A1870, `RedoModelEdit` VA 0x004A2490) and the
//! button and Ctrl+Z/Ctrl+X tails around them (`command_frame_edit.cpp`
//! 400/401, `key_ladder.cpp`).
//!
//! An entry holds the saved pose of some bones and, for key edits, the bone
//! key records the edit touched as they were before it (`AppendBoneKeyToUndo`
//! order is irrelevant: each index is held once). A record that was never
//! used is `None`.

use mds_formats::key_pool::KeyPool;
use mds_formats::pmm::{BoneKey, Model};

/// Ring depth.
pub const SLOTS: usize = 30;

/// `BonePoseSnapshot`: one bone of the saved pose and its
/// `bonePhysicsState` byte (the "edited, not registered" mark).
#[derive(Clone, Debug, PartialEq)]
pub struct PoseSnapshot {
    pub bone: u32,
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
    pub edited: u8,
}

/// `UndoOperation`
#[derive(Clone, Debug, Default)]
pub enum Entry {
    #[default]
    Empty,
    /// `PushBoneEditUndo` (VA 0x0042D6E0): the selected bones before a pose
    /// edit.
    BonePose(Vec<PoseSnapshot>),
    /// A key edit: every bone's pose, the touched records, and the frame.
    BoneKeys {
        frame: u32,
        pose: Vec<PoseSnapshot>,
        keys: Vec<(u32, Option<BoneKey>)>,
    },
    /// 範囲変更の削除側。直後の登録側とまとめて戻す。
    ChainedBoneKeys {
        frame: u32,
        pose: Vec<PoseSnapshot>,
        keys: Vec<(u32, Option<BoneKey>)>,
    },
    /// `SnapshotPoseBeforeFrameChange` (VA 0x004A0080): every bone's pose and
    /// the frame at the time of the snapshot.
    BonePoseWithFrame { frame: u32, pose: Vec<PoseSnapshot> },
}

#[derive(Clone, Debug, Default)]
pub struct History {
    pub undo: [Entry; SLOTS],
    /// Only `Empty`, `BonePose` and `BoneKeys` (with an empty pose: redo
    /// does not restore the pose, the C++ re-seeks instead).
    pub redo: [Entry; SLOTS],
    pub cursor: usize,
    pub latest: usize,
    /// Ctrl+Z / Ctrl+X always use undoDirty / redoDirty.
    pub undo_dirty: bool,
    pub redo_dirty: bool,
    /// RefreshFrameContext sets 400 and 401 without changing either dirty bit.
    /// Undo and redo can then update just one button, so keep both states.
    pub undo_button: bool,
    pub redo_button: bool,
    /// The number of the entry in each slot, which tells the entries since a copy of the ring
    /// from those before. 0 once something else was pushed where the entry was undone.
    numbers: [u64; SLOTS],
    /// The last number given.
    pub(crate) pushed: u64,
}

/// The saved pose of `bones` as an undo snapshot.
pub fn snapshot(m: &Model, bones: impl Iterator<Item = usize>) -> Vec<PoseSnapshot> {
    bones
        .map(|i| {
            let p = &m.bone_pose[i];
            PoseSnapshot {
                bone: i as u32,
                translation: p.translation,
                rotation: p.rotation,
                edited: p.flags[1],
            }
        })
        .collect()
}

/// `CaptureAndApplyPose`: returns what it overwrites.
fn apply_pose(m: &mut Model, pose: &[PoseSnapshot]) -> Vec<PoseSnapshot> {
    let before = snapshot(m, pose.iter().map(|s| s.bone as usize));
    for s in pose {
        let p = &mut m.bone_pose[s.bone as usize];
        p.translation = s.translation;
        p.rotation = s.rotation;
        p.flags[1] = s.edited;
    }
    before
}

fn restore_keys(pool: &mut KeyPool<BoneKey>, keys: &[(u32, Option<BoneKey>)]) {
    let heads = pool.heads().len() as u32;
    for (i, k) in keys.iter().rev() {
        match k {
            Some(k) if *i < heads => pool.heads_mut()[*i as usize] = k.clone(),
            Some(k) => {
                pool.insert(*i, k.clone());
            }
            None => {
                pool.remove(*i);
            }
        }
    }
}

impl History {
    fn set_undo(&mut self, enabled: bool) {
        self.undo_dirty = enabled;
        self.undo_button = enabled;
    }

    fn set_redo(&mut self, enabled: bool) {
        self.redo_dirty = enabled;
        self.redo_button = enabled;
    }

    /// AdvanceUndo updates the ring. The caller controls the buttons.
    pub(crate) fn advance(&mut self, entry: Entry) {
        while self.latest != self.cursor {
            self.numbers[self.latest] = 0;
            self.latest = (self.latest + SLOTS - 1) % SLOTS;
        }
        self.cursor = (self.cursor + 1) % SLOTS;
        self.latest = self.cursor;
        self.undo[self.cursor] = entry;
        self.pushed += 1;
        self.numbers[self.cursor] = self.pushed;
        self.undo_dirty = true;
        self.redo_dirty = false;
    }

    pub(crate) fn sync_buttons(&mut self) {
        self.undo_button = self.undo_dirty;
        self.redo_button = self.redo_dirty;
    }

    /// An edit that enables undo and disables redo.
    pub fn push(&mut self, entry: Entry) {
        self.advance(entry);
        self.sync_buttons();
    }

    /// The ring for a model whose bone keys are again those of `then`, an earlier state of this
    /// ring: what it held, and the poses since. The key entries since name records that are gone.
    pub(crate) fn rebased(&self, then: &History) -> History {
        let mut out = then.clone();
        let back = |slot: usize| (self.latest + SLOTS - slot) % SLOTS;
        let mut undone = 0;
        for slot in (1..=SLOTS).map(|n| (self.latest + n) % SLOTS) {
            let entry = &self.undo[slot];
            let pose = matches!(entry, Entry::BonePose(_) | Entry::BonePoseWithFrame { .. });
            if self.numbers[slot] <= then.pushed || !pose {
                continue;
            }
            out.push(entry.clone());
            out.redo[out.cursor] = self.redo[slot].clone();
            out.numbers[out.cursor] = self.numbers[slot];
            undone += usize::from(back(slot) < back(self.cursor));
        }
        if undone > 0 {
            out.cursor = (out.cursor + SLOTS - undone) % SLOTS;
            out.set_undo(!matches!(out.undo[out.cursor], Entry::Empty));
            out.set_redo(true);
        }
        // A number more than any before, so that this counts as a change of the ring.
        out.pushed = self.pushed + 1;
        out
    }

    /// 削除後の SeekModelFrame が作る姿勢は、古い側の枠だけが上書きされた後の
    /// Undo でも必要になる。登録直前のレコードをポーズ用のコピーで復元する。
    pub(crate) fn push_range(
        &mut self,
        m: &Model,
        file: &crate::ModelFile,
        frame: u32,
        mode: u8,
        [removed, inserted]: [Vec<(u32, Option<BoneKey>)>; 2],
    ) {
        let original = snapshot(m, 0..m.bone_pose.len());
        let mut after_delete = original.clone();
        if let Some(mut model) = crate::refresh::model_pose(m, file) {
            restore_keys(&mut model.bone_keys, &inserted);
            mds_pose::keys::seek_model_frame(&mut model, frame, i32::from(mode));
            for (key, bone) in after_delete.iter_mut().zip(model.bones) {
                key.translation = bone.trans;
                key.rotation = bone.rot_quat;
            }
        }
        self.push(Entry::ChainedBoneKeys {
            frame,
            pose: original,
            keys: removed,
        });
        self.push(Entry::BoneKeys {
            frame,
            pose: after_delete,
            keys: inserted,
        });
    }

    /// `UndoModelEdit` and the button tail. Returns the frame to move to.
    pub fn undo(&mut self, m: &mut Model) -> Option<u32> {
        let mut frame = None;
        for _ in 0..SLOTS {
            let c = self.cursor;
            self.redo[c] = match &self.undo[c] {
                Entry::Empty => break,
                Entry::BonePose(pose) => Entry::BonePose(apply_pose(m, pose)),
                Entry::BonePoseWithFrame { frame: f, pose } => {
                    frame = Some(*f);
                    Entry::BonePose(apply_pose(m, pose))
                }
                Entry::BoneKeys {
                    frame: f,
                    pose,
                    keys,
                }
                | Entry::ChainedBoneKeys {
                    frame: f,
                    pose,
                    keys,
                } => {
                    frame = Some(*f);
                    apply_pose(m, pose);
                    let before = keys
                        .iter()
                        .map(|(i, _)| (*i, m.bone_keys.get(*i).cloned()))
                        .collect();
                    restore_keys(&mut m.bone_keys, keys);
                    Entry::BoneKeys {
                        frame: *f,
                        pose: Vec::new(),
                        keys: before,
                    }
                }
            };
            self.cursor = (c + SLOTS - 1) % SLOTS;
            if !matches!(self.undo[self.cursor], Entry::ChainedBoneKeys { .. }) {
                break;
            }
        }
        if matches!(self.undo[self.cursor], Entry::Empty) || self.cursor == self.latest {
            self.set_undo(false);
        }
        self.set_redo(true);
        frame
    }

    /// `RedoModelEdit` and the button tail. Returns the frame to move to.
    pub fn redo(&mut self, m: &mut Model) -> Option<u32> {
        let mut frame = None;
        for _ in 0..SLOTS {
            self.cursor = (self.cursor + 1) % SLOTS;
            let c = self.cursor;
            match &self.redo[c] {
                Entry::Empty => {
                    self.set_redo(false);
                    break;
                }
                Entry::BonePose(pose) => {
                    apply_pose(m, pose);
                }
                Entry::BoneKeys { keys, .. } => {
                    restore_keys(&mut m.bone_keys, keys);
                    frame = match &self.undo[c] {
                        Entry::BoneKeys { frame, .. }
                        | Entry::ChainedBoneKeys { frame, .. }
                        | Entry::BonePoseWithFrame { frame, .. } => Some(*frame),
                        _ => None,
                    };
                }
                Entry::BonePoseWithFrame { .. } | Entry::ChainedBoneKeys { .. } => {
                    unreachable!("redo holds only poses and keys")
                }
            }
            if !matches!(self.undo[c], Entry::ChainedBoneKeys { .. }) {
                break;
            }
        }
        if self.cursor == self.latest {
            self.set_redo(false);
        }
        self.set_undo(true);
        frame
    }
}
