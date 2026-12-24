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
use std::collections::BTreeMap;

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
    /// A pose edit of an agent, which may come from another frame, model or mode than the person
    /// is in: every bone's pose before and after it, and the frame it shows.
    Pose {
        frame: u32,
        pose: Vec<PoseSnapshot>,
        after: Vec<PoseSnapshot>,
    },
}

impl Entry {
    /// Whether it holds a pose and no key record.
    pub(crate) fn poses(&self) -> bool {
        matches!(
            self,
            Entry::BonePose(_) | Entry::BonePoseWithFrame { .. } | Entry::Pose { .. }
        )
    }

    /// The pose that the step found.
    fn pose(&self) -> &[PoseSnapshot] {
        match self {
            Entry::Empty => &[],
            Entry::BonePose(pose)
            | Entry::BonePoseWithFrame { pose, .. }
            | Entry::Pose { pose, .. }
            | Entry::BoneKeys { pose, .. }
            | Entry::ChainedBoneKeys { pose, .. } => pose,
        }
    }

    fn pose_mut(&mut self) -> impl Iterator<Item = &mut PoseSnapshot> {
        let (pose, after) = match self {
            Entry::Empty => (None, None),
            Entry::BonePose(pose)
            | Entry::BonePoseWithFrame { pose, .. }
            | Entry::BoneKeys { pose, .. }
            | Entry::ChainedBoneKeys { pose, .. } => (Some(pose), None),
            Entry::Pose { pose, after, .. } => (Some(pose), Some(after)),
        };
        pose.into_iter().chain(after).flatten()
    }
}

/// Edits that were taken back, as the ring of one model may still know them.
#[derive(Clone, Debug)]
pub(crate) struct Gone {
    pub(crate) numbers: Vec<u64>,
    /// The entries that others made while the keys of the edits were there. Those that hold keys
    /// hang on them.
    pub(crate) stale: Vec<u64>,
    /// By the bone.
    pub(crate) poses: BTreeMap<u32, Vec<Left>>,
    /// The number of the last entry when they were taken back.
    pub(crate) until: u64,
}

/// A pose that an edit left on a bone.
#[derive(Clone, Debug)]
pub(crate) struct Left {
    /// The number of the last entry before the edit.
    pub(crate) since: u64,
    /// Where the person was.
    pub(crate) visit: u64,
    pub(crate) frame: u32,
    pub(crate) pose: PoseSnapshot,
    /// What stands there without the edit. The "edited" mark is the one from before, which stays
    /// when the pose goes to the keys.
    pub(crate) stands: PoseSnapshot,
    /// The same at the next visit of the frame, if the keys bring `pose` again.
    pub(crate) again: Option<PoseSnapshot>,
}

/// The pose that an entry holds, and where the person was when it was pushed.
#[derive(Clone, Copy)]
pub(crate) struct Found<'a> {
    pub(crate) number: u64,
    pub(crate) visit: u64,
    pub(crate) frame: u32,
    pub(crate) pose: &'a [PoseSnapshot],
}

/// What else is known of the entry in a slot.
#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    /// Tells the entries since a copy of the ring from those before. 0 once something else was
    /// pushed where the entry was undone.
    number: u64,
    /// [`crate::model::ModelEdit::visit`] and the frame when it was pushed. The frame in the entry
    /// may be the one that the person went to.
    visit: u64,
    frame: u32,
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
    marks: [Mark; SLOTS],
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

/// An entry of a ring.
#[derive(Clone, Copy)]
struct Step<'a> {
    ring: &'a History,
    slot: usize,
    undone: bool,
    /// Its keys are records that go.
    stale: bool,
}

impl Step<'_> {
    fn number(&self) -> u64 {
        self.ring.marks[self.slot].number
    }

    fn keys(&self) -> bool {
        !self.ring.undo[self.slot].poses()
    }
}

fn find<'a>(steps: &[Step<'a>], number: u64) -> Option<Step<'a>> {
    steps.iter().find(|s| s.number() == number).copied()
}

/// What the ring of a model would hold if some edits had never been, told from the rings before
/// and after each of them. An edit pushes the oldest entries out of the ring, and drops those that
/// were undone; what others did between two of the edits goes on from there.
///
/// No entry may be missing between two that stay: the keys of the older one would come among
/// records that they do not know. When it is not known what is missing, the older ones go.
pub(crate) struct Without<'a> {
    /// The entries of the edits.
    gone: &'a [u64],
    /// Those of others that hang on the keys of edits that were taken back before.
    stale: &'a [u64],
    /// Oldest first.
    steps: Vec<Step<'a>>,
    last: Option<&'a History>,
    /// The numbers from between the edits whose keys go, also of entries that were never seen.
    went: Vec<u64>,
}

impl<'a> Without<'a> {
    pub(crate) fn new(gone: &'a [u64], stale: &'a [u64]) -> Without<'a> {
        Without {
            gone,
            stale,
            steps: Vec::new(),
            last: None,
            went: Vec::new(),
        }
    }

    /// The edit left `ring`.
    pub(crate) fn edited(&mut self, ring: &'a History) {
        match self.last {
            Some(_) => self.last = Some(ring),
            None => self.others(ring, false),
        }
    }

    /// The others came to `ring`. An entry that only the edits undid or redid is as it was before
    /// them. `stale`: what they changed in the keys since the last edit is
    /// nothing in all, and goes.
    pub(crate) fn others(&mut self, ring: &'a History, stale: bool) {
        let now = ring.steps();
        let mut came = now.clone();
        came.retain(|s| {
            let known = find(&self.steps, s.number()).is_some();
            !known && !self.gone.contains(&s.number())
        });
        for s in &mut came {
            s.stale = s.keys() && self.stale.contains(&s.number());
        }
        let Some(last) = self.last.replace(ring) else {
            self.steps = came;
            return;
        };
        let was = last.steps();
        came.retain(|s| find(&was, s.number()).is_none());
        if stale {
            for s in came.iter_mut().filter(|s| s.number() > last.pushed) {
                s.stale = s.keys();
            }
            self.went.extend(last.pushed + 1..=ring.pushed);
        }
        // A step drops all that were undone, and pushes out the oldest of a full ring. So of the
        // entries that are no longer there, those before one that is were pushed out.
        let left = |s: &&Step| find(&now, s.number()).is_some();
        let oldest = was.iter().find(left).map(Step::number);
        let pushed = came.iter().any(|s| s.number() > last.pushed);
        if oldest.is_none() && ring.pushed - last.pushed >= SLOTS as u64 {
            // Either may have happened to all of them.
            self.steps.clear();
        }
        let mut again = false;
        // The newest that the edits had undone and the others then dropped.
        let mut lost = 0;
        self.steps.retain_mut(|s| {
            let number = s.number();
            if let Some(now) = find(&now, number) {
                let theirs = find(&was, number).is_none_or(|was| was.undone != now.undone);
                *s = Step {
                    stale: s.stale,
                    undone: if theirs { now.undone } else { s.undone },
                    ..now
                };
                // What is new drops all that is undone.
                return !(pushed && s.undone && !now.undone);
            }
            if find(&was, number).is_none() {
                // The edits had taken it out.
                return !(pushed && s.undone);
            }
            let out = oldest.is_some_and(|n| number < n);
            if !out && !s.undone && find(&was, number).is_some_and(|was| was.undone) {
                lost = lost.max(number);
            }
            again |= !out && !s.undone && s.keys();
            s.undone &= !out;
            out
        });
        if again && came.iter().any(|s| s.stale) {
            // The keys of a step that was undone came again with others that go.
            self.steps.clear();
        }
        self.steps.retain(|s| s.number() > lost);
        self.steps.extend(came);
        self.steps.sort_by_key(Step::number);
    }

    /// The ring, and the numbers of others whose keys went.
    pub(crate) fn ring(mut self) -> (History, Vec<u64>) {
        self.steps.retain(|s| !s.stale);
        // What the edits had taken out may come after a step that was undone since.
        let first = self.steps.iter().position(|s| s.undone);
        let first = first.unwrap_or(self.steps.len());
        let mut n = 0;
        self.steps.retain(|s| {
            n += 1;
            n <= first || s.undone
        });
        let undone = self.steps.len() - first;
        let mut out = History::default();
        for Step { ring, slot, .. } in &self.steps {
            out.push(ring.undo[*slot].clone());
            out.redo[out.cursor] = ring.redo[*slot].clone();
            out.marks[out.cursor] = ring.marks[*slot];
        }
        if undone > 0 {
            out.cursor = (out.cursor + SLOTS - undone) % SLOTS;
            out.set_undo(undone < self.steps.len().min(SLOTS));
            out.set_redo(true);
        }
        (out, self.went)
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

    /// Whether undos or redos lead from here to `after`, and nothing else.
    pub(crate) fn turned(&self, after: &History) -> bool {
        let at = |h: &History| (h.cursor, h.undo_dirty, h.redo_dirty);
        self.pushed == after.pushed && at(self) != at(after)
    }

    /// AdvanceUndo updates the ring. The caller controls the buttons.
    pub(crate) fn advance(&mut self, entry: Entry) {
        while self.latest != self.cursor {
            self.marks[self.latest].number = 0;
            self.latest = (self.latest + SLOTS - 1) % SLOTS;
        }
        self.cursor = (self.cursor + 1) % SLOTS;
        self.latest = self.cursor;
        self.undo[self.cursor] = entry;
        self.pushed += 1;
        self.marks[self.cursor].number = self.pushed;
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

    /// The entries after the number `since` were pushed at this visit and frame.
    pub(crate) fn stamp(&mut self, since: u64, visit: u64, frame: u32) {
        for mark in self.marks.iter_mut().filter(|m| m.number > since) {
            (mark.visit, mark.frame) = (visit, frame);
        }
    }

    /// Of which visit the pose is after an undo or redo. `None` for none that an entry knows.
    pub(crate) fn visit(&self, undo: bool) -> Option<u64> {
        if undo {
            return Some(self.marks[(self.cursor + 1) % SLOTS].visit);
        }
        let entry = &self.undo[self.cursor];
        let posed = matches!(entry, Entry::BonePose(_) | Entry::Pose { .. });
        posed.then_some(self.marks[self.cursor].visit)
    }

    /// The entries from the oldest to the newest.
    fn steps(&self) -> Vec<Step<'_>> {
        let back = |slot: usize| (self.latest + SLOTS - slot) % SLOTS;
        // A full ring that is undone to its end stands where it stood before.
        let none = self.cursor == self.latest && !self.undo_dirty && self.redo_dirty;
        let slots = (1..=SLOTS).map(|n| (self.latest + n) % SLOTS);
        let slots = slots.filter(|slot| {
            self.marks[*slot].number != 0 && !matches!(self.undo[*slot], Entry::Empty)
        });
        let step = |slot| Step {
            ring: self,
            slot,
            undone: none || back(slot) < back(self.cursor),
            stale: false,
        };
        slots.map(step).collect()
    }

    pub(crate) fn found(&self) -> impl Iterator<Item = Found<'_>> {
        self.steps().into_iter().map(|Step { ring, slot, .. }| {
            let mark = &ring.marks[slot];
            Found {
                number: mark.number,
                visit: mark.visit,
                frame: mark.frame,
                pose: ring.undo[slot].pose(),
            }
        })
    }

    /// The entries that stay hold whole poses, also what edits taken back left on them.
    pub(crate) fn mend(&mut self, gone: &Gone) {
        for slot in 0..SLOTS {
            let Mark {
                number,
                visit,
                frame,
            } = self.marks[slot];
            if number > gone.until {
                continue;
            }
            // The other way from there leads to the pose of another visit.
            let left = matches!(self.undo[slot], Entry::BonePoseWithFrame { .. });
            let redo = (!left).then(|| self.redo[slot].pose_mut());
            let undo = self.undo[slot].pose_mut();
            for p in undo.chain(redo.into_iter().flatten()) {
                let of = gone.poses.get(&p.bone).into_iter().flatten();
                let mut of = of.filter(|left| {
                    let same = left.pose.translation == p.translation;
                    number > left.since && same && left.pose.rotation == p.rotation
                });
                let stands = of.find_map(|left| {
                    let stands = match visit == left.visit {
                        true => Some(&left.stands),
                        false => left.again.as_ref().filter(|_| frame == left.frame),
                    };
                    Some((left, stands?))
                });
                if let Some((left, stands)) = stands {
                    let marked = p.edited == left.pose.edited;
                    let edited = if marked { stands.edited } else { p.edited };
                    *p = PoseSnapshot {
                        edited,
                        ..stands.clone()
                    };
                }
            }
        }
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
                Entry::Pose {
                    frame: f,
                    pose,
                    after,
                } => {
                    frame = Some(*f);
                    apply_pose(m, pose);
                    Entry::BonePose(after.clone())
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
                    if let Entry::Pose { frame: f, .. } = &self.undo[c] {
                        frame = Some(*f);
                    }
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
                Entry::BonePoseWithFrame { .. }
                | Entry::Pose { .. }
                | Entry::ChainedBoneKeys { .. } => {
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
