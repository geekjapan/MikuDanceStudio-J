//! physics_model_dialog.cpp の編集スロット。削除時はコンボの項目だけ詰める。
//! 追加時は最初の空き番号を再利用し、OK 時には番号順に実体を詰める。

use super::{FixedSjis, Joint, PhysicsDialog, Rigid};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Slots {
    pub(super) order: Vec<usize>,
    free: BTreeSet<usize>,
    // PMX の名前と拡張情報を引き継ぐ元レコード。追加分は範囲外の番号を使う。
    sources: Vec<usize>,
}

impl Slots {
    pub(super) fn new(count: usize) -> Self {
        Self {
            order: (0..count).collect(),
            sources: (0..count).collect(),
            ..Self::default()
        }
    }

    fn add<T>(
        &mut self,
        records: &mut Vec<T>,
        make: fn(usize, Option<&T>) -> T,
    ) -> Result<usize, String> {
        // x64 版 kMaxEditRecords。配列末尾を越えて書き込まない。
        let i = if let Some(i) = self.free.pop_first() {
            records[i] = make(i, Some(&records[i]));
            self.sources[i] = usize::MAX;
            i
        } else {
            let i = records.len();
            if i >= 100_000 {
                return Err("the physics model dialog is full".into());
            }
            records.push(make(i, None));
            self.sources.push(usize::MAX);
            i
        };
        self.order.push(i);
        Ok(i)
    }

    fn remove(&mut self, current: &mut Option<usize>, remove: impl Fn(usize) -> bool) {
        self.order.retain(|&i| {
            if remove(i) {
                self.free.insert(i);
                false
            } else {
                true
            }
        });
        // 元の削除通知は項目が空のときと、先頭がスロット 0 のときだけ
        // 編集中のインデックスも変更する。空きスロットへの変更は OK 時に破棄される。
        match self.order.first() {
            None => *current = None,
            Some(0) => *current = Some(0),
            _ => {}
        }
    }

    pub(super) fn compact<T>(&mut self, records: &mut Vec<T>) -> Vec<usize> {
        let mut i = 0;
        records.retain(|_| {
            let keep = !self.free.contains(&i);
            i += 1;
            keep
        });
        self.sources
            .iter()
            .enumerate()
            .filter_map(|(i, &source)| (!self.free.contains(&i)).then_some(source))
            .collect()
    }
}

/// この二つはダイアログを閉じても実行中のスクリプト内では保持される。
#[derive(Default)]
pub(in crate::script) struct Clipboard {
    body: Option<Rigid>,
    joint: Option<Joint>,
}

// sprintf_s は終端までだけ上書きする。削除された番号を再利用するときに
// 末尾のバイトも PMD へ保存される。生成名は最大 11 バイト。
fn name(text: String, old: Option<&FixedSjis<20>>) -> FixedSjis<20> {
    let mut raw = old.map_or([0; 20], |s| s.raw);
    raw[..text.len()].copy_from_slice(text.as_bytes());
    raw[text.len()] = 0;
    FixedSjis { text, raw }
}

fn new_body(i: usize, old: Option<&Rigid>) -> Rigid {
    Rigid {
        name: name(format!("BODY_{i}"), old.map(|r| &r.name)),
        bone: 0,
        group: 0,
        // AddRigidBody はグループ番号を初期化するが衝突マスクは変更しない。
        mask: old.map_or(u16::MAX, |r| r.mask),
        shape: 0,
        size: [2.0; 3],
        position: [0.0; 3],
        rotation: [0.0; 3],
        mass: 1.0,
        linear_damping: 0.5,
        angular_damping: 0.5,
        restitution: 0.0,
        friction: 0.5,
        mode: 0,
    }
}

fn new_joint(i: usize, old: Option<&Joint>) -> Joint {
    Joint {
        name: name(format!("JOINT_{i}"), old.map(|j| &j.name)),
        rigid_a: 0,
        rigid_b: 0,
        position: [0.0; 3],
        rotation: [0.0; 3],
        translation_min: [0.0; 3],
        translation_max: [0.0; 3],
        rotation_min: [0.0; 3],
        rotation_max: [0.0; 3],
        spring_translation: [0.0; 3],
        spring_rotation: [0.0; 3],
    }
}

impl PhysicsDialog {
    /// BodyComboIndex が指す保存順で両端の剛体番号を書き直す。
    pub(super) fn compact(
        &mut self,
        rigids: &mut Vec<Rigid>,
        joints: &mut Vec<Joint>,
    ) -> Result<[Vec<usize>; 2], String> {
        let mut remap = vec![None; rigids.len()];
        let mut next = 0;
        for (i, dest) in remap.iter_mut().enumerate() {
            if !self.bodies.free.contains(&i) {
                *dest = Some(next);
                next += 1;
            }
        }
        let ids = [self.bodies.compact(rigids), self.joints.compact(joints)];
        for j in joints {
            for link in [&mut j.rigid_a, &mut j.rigid_b] {
                // 旧版で -1 のまま保存される端点は、再読込できないため確定前に拒否。
                *link = remap
                    .get(*link as usize)
                    .copied()
                    .flatten()
                    .ok_or("a joint has no rigid body")?;
            }
        }
        Ok(ids)
    }

    pub(super) fn records(
        &mut self,
        id: u16,
        rigids: &mut Vec<Rigid>,
        joints: &mut Vec<Joint>,
        clip: &mut Clipboard,
    ) -> Result<(), String> {
        match id {
            685 => {
                self.collect_body(rigids)?;
                self.body = Some(self.bodies.add(rigids, new_body)?);
                self.show_body(rigids);
            }
            735 => {
                self.collect_joint(joints)?;
                self.joint = Some(self.joints.add(joints, new_joint)?);
                self.show_joint(joints);
            }
            706 => {
                let slot = self.body.ok_or("no rigid body")?;
                self.joints.remove(&mut self.joint, |i| {
                    let j = &joints[i];
                    j.rigid_a == slot as u32 || j.rigid_b == slot as u32
                });
                self.bodies.remove(&mut self.body, |i| i == slot);
                self.show_body(rigids);
                self.show_joint(joints);
            }
            737 => {
                let slot = self.joint.ok_or("no joint")?;
                self.joints.remove(&mut self.joint, |i| i == slot);
                self.show_joint(joints);
            }
            724 => {
                self.collect_body(rigids)?;
                clip.body = self.body.map(|i| rigids[i].clone());
            }
            725 => {
                // 貼付け先の名前、グループ、衝突マスク、反発力、摩擦を残す。
                let r = &mut rigids[self.body.ok_or("no rigid body")?];
                let src = clip.body.as_ref();
                r.bone = src.map_or(0, |s| s.bone);
                r.mode = src.map_or(0, |s| s.mode);
                r.mass = src.map_or(0.0, |s| s.mass);
                r.linear_damping = src.map_or(0.0, |s| s.linear_damping);
                r.angular_damping = src.map_or(0.0, |s| s.angular_damping);
                r.position = src.map_or([0.0; 3], |s| s.position);
                r.rotation = src.map_or([0.0; 3], |s| s.rotation);
                r.size = src.map_or([0.0; 3], |s| s.size);
                r.shape = src.map_or(0, |s| s.shape);
                self.show_body(rigids);
            }
            738 => {
                self.collect_joint(joints)?;
                clip.joint = self.joint.map(|i| joints[i].clone());
            }
            739 => {
                let j = &mut joints[self.joint.ok_or("no joint")?];
                let mut src = clip.joint.clone().unwrap_or_else(|| new_joint(0, None));
                std::mem::swap(&mut src.name, &mut j.name);
                *j = src;
                self.show_joint(joints);
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
