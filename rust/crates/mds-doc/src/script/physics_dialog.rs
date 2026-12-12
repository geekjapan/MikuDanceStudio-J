//! The physics model dialog of menu 262 (`PhysicsModelDlgProc`,
//! `src/window/physics_model_dialog.cpp`) as the script's `dialog` lines
//! drive it: the text of each edit box, the records it shows, and the
//! collect and fill steps between them and
//! [`EditState::physics_scratch`](crate::EditState::physics_scratch).
//!
//! 追加・削除後のコンボ順と編集レコード番号は `records` で別々に扱う。

mod records;
pub(super) use records::Clipboard;
use records::Slots;

use super::dialogs::{Action::*, DialogInput};
use super::{atof, Host};
use crate::{Command, Document, ModelFile, PhysicsField, PI_LIT};
use mds_formats::pmd::{Joint, Rigid};
use mds_formats::text::FixedSjis;
use std::collections::HashMap;

/// `kPiF` (0x40490FDB) of `ReadEditDegrees`.
const PI_F: f32 = std::f32::consts::PI;
/// `kPiShort` (0x40490FD8) of the displays and the Y angle limits.
const PI_SHORT: f32 = f32::from_bits(0x4049_0FD8);

const BODY_NAME: u16 = 705;
const SIZE: u16 = 709;
const POSITION: u16 = 712;
const ROTATION: u16 = 715;
const MASS: u16 = 718;
/// Linear damping, angular damping, restitution, friction.
const DAMPING: u16 = 720;
const SPHERE: u16 = 726;
const PHYSICAL: u16 = 729;
const BONE_FOLLOW: u16 = 730;
const ALIGN: u16 = 731;
const JOINT_NAME: u16 = 740;
const JOINT_POSITION: u16 = 744;
const JOINT_ROTATION: u16 = 754;
const SPRING_LINEAR: u16 = 748;
const SPRING_ANGULAR: u16 = 751;
/// The linear upper and lower limits, X Y Z.
const LINEAR_UPPER: [u16; 3] = [757, 759, 761];
const LINEAR_LOWER: [u16; 3] = [747, 758, 760];
const ANGULAR_UPPER: [u16; 3] = [763, 765, 767];
const ANGULAR_LOWER: [u16; 3] = [762, 764, 766];
const BODY_LIST: u16 = 704;
const JOINT_LIST: u16 = 736;

/// The edits of `CollectBodyEdits` (693-735), in its order.
const BODY_EDITS: [u16; 16] = [
    BODY_NAME, 709, 710, 711, 712, 713, 714, 715, 716, 717, MASS, 720, 721, 722, 723, 719,
];
/// The edits of `CollectJointEdits` (782-830), in its order.
const JOINT_EDITS: [u16; 25] = [
    JOINT_NAME, 744, 745, 746, 754, 755, 756, 757, 759, 761, 747, 758, 760, 763, 765, 767, 762,
    764, 766, 748, 749, 750, 751, 752, 753,
];

/// The edits the collect steps read, and the ones a script may type into.
fn typed(id: u16) -> bool {
    BODY_EDITS.contains(&id) || JOINT_EDITS.contains(&id)
}

/// The SJIS bytes of a name edit (`GetWindowTextA(.., 100)`).
fn name_bytes(text: &str) -> Vec<u8> {
    crate::charset::control_bytes(text, 99)
}

/// `strcpy_s(name, 20, text)`: the bytes after the NUL stay.
fn set_name(f: &mut FixedSjis<20>, raw: &[u8]) -> Result<(), String> {
    if raw.len() >= 20 {
        return Err("a name longer than its buffer (strcpy_s fails)".into());
    }
    f.raw[..raw.len()].copy_from_slice(raw);
    f.raw[raw.len()] = 0;
    f.text = mds_formats::text::decode_sjis(&f.raw);
    Ok(())
}

#[derive(Default)]
pub(super) struct PhysicsDialog {
    /// The edit texts; an edit never set holds "" (the template's).
    texts: HashMap<u16, String>,
    /// `selectedRigidIndex` and `selectedJointIndex`.
    body: Option<usize>,
    joint: Option<usize>,
    bodies: Slots,
    joints: Slots,
    /// The bone-alignment check box (731).
    align: bool,
    /// The joint page radio (801) is checked.
    joint_page: bool,
    /// 上限と下限の両方を補正したときは二度通知する。
    angle_warnings: usize,
}

fn f2(v: f32) -> String {
    format!("{:.2}", f64::from(v))
}

impl PhysicsDialog {
    /// `InitPhysicsModelDialog` (574-691) on the selected model.
    pub(super) fn open(doc: &mut Document) -> Result<PhysicsDialog, String> {
        let i = doc.active().ok_or("no model selected")?;
        let (rigids, joints) = doc.models[i].physics_records().map_err(super::e)?;
        // The bones' edit transforms are neutralized (677-682); OK and
        // cancel seek them back.
        for p in &mut doc.pmm.models[i].bone_pose {
            p.translation = [0.0; 3];
            p.rotation = [0.0, 0.0, 0.0, 1.0];
        }
        let mut d = PhysicsDialog {
            bodies: Slots::new(rigids.len()),
            joints: Slots::new(joints.len()),
            body: (!rigids.is_empty()).then_some(0),
            joint: (!joints.is_empty()).then_some(0),
            ..PhysicsDialog::default()
        };
        d.show_body(&rigids);
        d.show_joint(&joints);
        doc.edit.physics_scratch = Some((rigids, joints));
        Ok(d)
    }

    fn set(&mut self, id: u16, text: String) {
        self.texts.insert(id, text);
    }

    fn text(&self, id: u16) -> &str {
        self.texts.get(&id).map_or("", String::as_str)
    }

    /// `ReadEditFloat`.
    fn float(&self, id: u16) -> f32 {
        atof(self.text(id), 256) as f32
    }

    /// `ReadEditDegrees`.
    fn degrees(&self, id: u16) -> f32 {
        self.float(id) / 180.0 * PI_F
    }

    /// `ReadEditFloatClamped`: below 0.1 the box becomes "0.1".
    fn clamped(&mut self, id: u16) -> f32 {
        if atof(self.text(id), 256) < 0.1 {
            self.set(id, "0.1".into());
        }
        self.float(id)
    }

    /// The validated Y angle limits (`CollectJointEdits` 812-824,
    /// `CheckYAngleLimit` 329-348): ten characters (256 on Enter), -90 and
    /// 90 excluded (80 or -80 instead, with a message box), over `kPiShort`.
    fn y_limit(&mut self, id: u16, max: usize) -> f32 {
        let mut v = atof(self.text(id), max) as f32;
        if v <= -90.0 || v >= 90.0 {
            self.angle_warnings += 1;
            let (value, text) = if v > -90.0 {
                (80.0, "80.00")
            } else {
                (-80.0, "-80.00")
            };
            v = value;
            self.set(id, text.into());
        }
        v / 180.0 * PI_SHORT
    }

    /// `UpdateShapeControls` (886-944): the size edits of the shape.
    fn show_shape(&mut self, shape: u8, r: Option<&Rigid>) {
        let shown = match shape {
            0 => 1,
            1 => 3,
            _ => 2,
        };
        match r {
            Some(r) => (0..shown).for_each(|a| self.set(SIZE + a as u16, f2(r.size[a]))),
            None if shape == 0 => self.set(SIZE, String::new()),
            None => {}
        }
    }

    /// `ApplyBodyRecordToEdits` (992-1053).
    fn show_body(&mut self, rigids: &[Rigid]) {
        let Some(r) = self.body.and_then(|i| rigids.get(i)) else {
            self.show_shape(0, None);
            (POSITION..DAMPING + 4).for_each(|id| self.set(id, String::new()));
            return;
        };
        self.set(BODY_NAME, r.name.text.clone());
        self.show_shape(r.shape, Some(r));
        for a in 0..3 {
            self.set(POSITION + a as u16, f2(r.position[a]));
            self.set(ROTATION + a as u16, f2(r.rotation[a] / PI_SHORT * 180.0));
        }
        self.set(MASS, format!("{:.3}", f64::from(r.mass)));
        let damping = [
            r.linear_damping,
            r.angular_damping,
            r.restitution,
            r.friction,
        ];
        for (k, v) in damping.into_iter().enumerate() {
            self.set(DAMPING + k as u16, format!("{:.3}", f64::from(v)));
        }
        // 719 は PMD マスクを反転させた 1 始まりのリスト。
        self.set(
            719,
            (0..16)
                .filter(|&bit| r.mask & (1 << bit) == 0)
                .map(|bit| format!("{} ", bit + 1))
                .collect(),
        );
        self.align = r.mode == 2;
    }

    /// `ApplyJointRecordToEdits` (1062-1121).
    fn show_joint(&mut self, joints: &[Joint]) {
        let Some(j) = self.joint.and_then(|i| joints.get(i)) else {
            (JOINT_POSITION..=767).for_each(|id| self.set(id, String::new()));
            return;
        };
        let deg = |v: f32| f2(v / PI_SHORT * 180.0);
        self.set(JOINT_NAME, j.name.text.clone());
        for a in 0..3 {
            self.set(
                JOINT_POSITION + a as u16,
                format!("{:.4}", f64::from(j.position[a])),
            );
            self.set(JOINT_ROTATION + a as u16, deg(j.rotation[a]));
            self.set(LINEAR_UPPER[a], f2(j.translation_max[a]));
            self.set(LINEAR_LOWER[a], f2(j.translation_min[a]));
            self.set(ANGULAR_UPPER[a], deg(j.rotation_max[a]));
            self.set(ANGULAR_LOWER[a], deg(j.rotation_min[a]));
            self.set(SPRING_LINEAR + a as u16, f2(j.spring_translation[a]));
            self.set(SPRING_ANGULAR + a as u16, f2(j.spring_rotation[a]));
        }
    }

    /// One body edit into `r`, as the collect step reads it, or with
    /// `enter` as Enter in it commits it (`PhysicsEditSubclassProc`
    /// 360-560, which also clamps the mass).
    fn read_body(&mut self, r: &mut Rigid, id: u16, enter: bool) -> Result<(), String> {
        match id {
            BODY_NAME => {
                let mut raw = name_bytes(self.text(id));
                if enter && raw.len() > 20 {
                    raw.truncate(19);
                }
                set_name(&mut r.name, &raw)?;
            }
            709..=711 => r.size[usize::from(id - SIZE)] = self.clamped(id),
            712..=714 => r.position[usize::from(id - POSITION)] = self.float(id),
            715..=717 => r.rotation[usize::from(id - ROTATION)] = self.degrees(id),
            MASS if enter => r.mass = self.clamped(id),
            MASS => r.mass = self.float(id),
            // PhysicsEditSubclassProc は 719 を処理しない。確定は一覧切替や
            // OK の CollectBodyEdits のみ。削除直前の Enter は反映されない。
            719 if enter => {}
            719 => {
                let mut mask = 0;
                for token in super::edit_text(self.text(id), 100).split(' ') {
                    let group = super::atol(token, 100);
                    if (1..=16).contains(&group) {
                        mask |= 1 << (group - 1);
                    }
                }
                r.mask = !mask;
            }
            720 => r.linear_damping = self.float(id),
            721 => r.angular_damping = self.float(id),
            722 => r.restitution = self.float(id),
            723 => r.friction = self.float(id),
            _ => return Err(format!("edit {id} is not a body edit")),
        }
        Ok(())
    }

    /// One joint edit into `j`, as [`PhysicsDialog::read_body`].
    fn read_joint(&mut self, j: &mut Joint, id: u16, enter: bool) -> Result<(), String> {
        let axis = |ids: [u16; 3]| ids.iter().position(|&x| x == id);
        match id {
            JOINT_NAME => {
                let mut raw = name_bytes(self.text(id));
                if enter && raw.len() > 20 {
                    raw.truncate(19);
                }
                set_name(&mut j.name, &raw)?;
            }
            744..=746 => j.position[usize::from(id - JOINT_POSITION)] = self.float(id),
            754..=756 => j.rotation[usize::from(id - JOINT_ROTATION)] = self.degrees(id),
            748..=750 => j.spring_translation[usize::from(id - SPRING_LINEAR)] = self.float(id),
            751..=753 => j.spring_rotation[usize::from(id - SPRING_ANGULAR)] = self.float(id),
            765 => j.rotation_max[1] = self.y_limit(id, if enter { 256 } else { 10 }),
            764 => j.rotation_min[1] = self.y_limit(id, if enter { 256 } else { 10 }),
            _ => {
                if let Some(a) = axis(LINEAR_UPPER) {
                    j.translation_max[a] = self.float(id);
                } else if let Some(a) = axis(LINEAR_LOWER) {
                    j.translation_min[a] = self.float(id);
                } else if let Some(a) = axis(ANGULAR_UPPER) {
                    j.rotation_max[a] = self.degrees(id);
                } else if let Some(a) = axis(ANGULAR_LOWER) {
                    j.rotation_min[a] = self.degrees(id);
                } else {
                    return Err(format!("edit {id} is not a joint edit"));
                }
            }
        }
        Ok(())
    }

    /// `CollectBodyEdits` (693-735).
    fn collect_body(&mut self, rigids: &mut [Rigid]) -> Result<(), String> {
        let Some(r) = self.body.and_then(|i| rigids.get_mut(i)) else {
            return Ok(());
        };
        BODY_EDITS
            .iter()
            .try_for_each(|&id| self.read_body(r, id, false))
    }

    /// `CollectJointEdits` (782-830).
    fn collect_joint(&mut self, joints: &mut [Joint]) -> Result<(), String> {
        let Some(j) = self.joint.and_then(|i| joints.get_mut(i)) else {
            return Ok(());
        };
        JOINT_EDITS
            .iter()
            .try_for_each(|&id| self.read_joint(j, id, false))
    }

    /// A drag on the viewport tool (`EditModeRecord`,
    /// `frame_modes_bone.cpp` 158-224) on the selected body, or the
    /// selected joint on the joint page, then `EchoRecord` of the new value
    /// into its edit: `%3.2f`, the rotation in degrees, a joint position
    /// `%5.4f`.
    pub(super) fn drag(
        &mut self,
        doc: &mut Document,
        field: PhysicsField,
        axis: u8,
        dy: i32,
    ) -> Result<(), String> {
        let joint = self.joint_page;
        let Some(index) = (if joint { self.joint } else { self.body }) else {
            return Ok(());
        };
        // On the joint page Shift moves the joint too (`frame_modes_bone.cpp:196-204`).
        let field = match field {
            PhysicsField::Size if joint => PhysicsField::Position,
            f => f,
        };
        let cmd = Command::EditPhysicsRecord {
            joint,
            index: index as u32,
            field,
            axis,
            dy,
        };
        doc.apply(cmd).map_err(super::e)?;
        let (rigids, joints) = doc.edit.physics_scratch.as_ref().ok_or("closed")?;
        let a = usize::from(axis);
        let deg = |v: f32| format!("{:3.2}", f64::from(v) / PI_LIT * 180.0);
        let (id, text) = match (joint, field) {
            (true, PhysicsField::Rotation) => (JOINT_ROTATION, deg(joints[index].rotation[a])),
            (true, _) => (
                JOINT_POSITION,
                format!("{:5.4}", f64::from(joints[index].position[a])),
            ),
            (false, PhysicsField::Rotation) => (ROTATION, deg(rigids[index].rotation[a])),
            (false, PhysicsField::Position) => (
                POSITION,
                format!("{:3.2}", f64::from(rigids[index].position[a])),
            ),
            (false, PhysicsField::Size) => {
                (SIZE, format!("{:3.2}", f64::from(rigids[index].size[a])))
            }
        };
        self.set(id + u16::from(axis), text);
        Ok(())
    }

    /// One `dialog` line. `Ok(true)` when it closed the dialog.
    pub(super) fn run(
        &mut self,
        host: &mut impl Host,
        input: DialogInput<'_>,
        clip: &mut Clipboard,
    ) -> Result<bool, String> {
        if matches!((input.id, input.action), (735, Click)) && self.bodies.order.is_empty() {
            let (caption, text) = if host.english() {
                ("add joint", "There is no Body.\nPlease add body first.")
            } else {
                (
                    "ジョイント追加",
                    "剛体が一つもありません\n先に剛体を追加して下さい",
                )
            };
            host.dialog_message(caption, text)?;
            return Ok(false);
        }
        let doc = host.borrow_mut();
        let i = doc.active_model().map_err(super::e)?;
        let (rigids, joints) = doc
            .edit
            .physics_scratch
            .as_mut()
            .ok_or("the physics model dialog is closed")?;
        let closed = self.run_on(input, rigids, joints, &doc.models[i], clip)?;
        for _ in 0..std::mem::take(&mut self.angle_warnings) {
            let (caption, text) = if host.english() {
                ("angle limit", "y-axis limit must between -90 to 90")
            } else {
                (
                    "Joint角度制限",
                    "Bulletの仕様上、y軸の角度制限は-90<y<90の間しか設定できません",
                )
            };
            host.dialog_message(caption, text)?;
        }
        if !closed {
            return Ok(false);
        }
        let doc = host.borrow_mut();
        // OK とキャンセルはどちらもポーズを戻し、OK だけ物理ワールドを再構築する。
        doc.seek(i);
        let (mut rigids, mut joints) = doc.edit.physics_scratch.take().unwrap();
        if matches!(input.action, Confirm) {
            doc.edit.physics_sources = Some(self.compact(&mut rigids, &mut joints)?);
            let result = host.apply_command(Command::SetPhysicsModel { rigids, joints });
            host.borrow_mut().edit.physics_sources = None;
            result?;
        }
        Ok(true)
    }

    fn run_on(
        &mut self,
        input: DialogInput<'_>,
        rigids: &mut Vec<Rigid>,
        joints: &mut Vec<Joint>,
        model: &ModelFile,
        clip: &mut Clipboard,
    ) -> Result<bool, String> {
        let control = input.id;
        if (self.body.is_none() && (705..=731).contains(&control))
            || (self.joint.is_none() && (737..=767).contains(&control))
            || (control == ALIGN
                && self
                    .body
                    .and_then(|i| rigids.get(i))
                    .is_some_and(|r| r.mode == 0))
        {
            return Err(input.disabled());
        }
        // PhysicsModelDlgProc は追加・削除などを LOWORD だけで処理した後、
        // CBN_SELCHANGE と他の通知を分ける。IDOK と IDCANCEL は後者のみ。
        let action = match (control, input.action) {
            (685 | 706 | 724..=731 | 735 | 737..=739 | 800 | 801, Select(_)) => Click,
            _ => input.action,
        };
        match (control, action) {
            (c, Edit { text, enter }) if typed(c) => {
                self.set(c, text.to_string());
                if !enter {
                    return Ok(false);
                }
                if BODY_EDITS.contains(&c) {
                    if let Some(r) = self.body.and_then(|i| rigids.get_mut(i)) {
                        self.read_body(r, c, true)?;
                    }
                } else if let Some(j) = self.joint.and_then(|i| joints.get_mut(i)) {
                    self.read_joint(j, c, true)?;
                }
            }
            (c @ (685 | 706 | 724 | 725 | 735 | 737 | 738 | 739), Click) => {
                self.records(c, rigids, joints, clip)?
            }
            (c, Select(item)) => {
                let missing = || input.missing_item();
                let bone_position = |index: usize| match model {
                    ModelFile::Pmx(p) => p.bones.get(index).map(|b| b.position),
                    ModelFile::Pmd(p) => p.bones.get(index).map(|b| b.position),
                    ModelFile::Missing => None,
                };
                match c {
                    BODY_LIST => {
                        let slot = *self.bodies.order.get(item).ok_or_else(missing)?;
                        self.collect_body(rigids)?;
                        self.body = Some(slot);
                        self.show_body(rigids);
                    }
                    JOINT_LIST => {
                        let slot = *self.joints.order.get(item).ok_or_else(missing)?;
                        self.collect_joint(joints)?;
                        self.joint = Some(slot);
                        self.show_joint(joints);
                    }
                    707 => {
                        // 関連ボーンの先頭は「なし」。原点ボーン 743 にはこの項目がない。
                        if item > 0 && (bone_position(item - 1).is_none() || item > 32768) {
                            return Err(missing());
                        }
                        rigids[self.body.ok_or("no rigid body")?].bone = (item as i32 - 1) as i16;
                    }
                    708 => {
                        if item >= 16 {
                            return Err(missing());
                        }
                        rigids[self.body.ok_or("no rigid body")?].group = item as u8;
                    }
                    741 | 742 => {
                        let slot = *self.bodies.order.get(item).ok_or_else(missing)?;
                        let j = &mut joints[self.joint.ok_or("no joint")?];
                        if c == 741 {
                            j.rigid_a = slot as u32;
                        } else {
                            j.rigid_b = slot as u32;
                        }
                    }
                    743 => {
                        let position = bone_position(item).ok_or_else(missing)?;
                        joints[self.joint.ok_or("no joint")?].position = position;
                        for (a, v) in position.into_iter().enumerate() {
                            self.set(JOINT_POSITION + a as u16, format!("{:.4}", f64::from(v)));
                        }
                    }
                    _ => {}
                }
            }
            // The page radios (1500-1507) collect the page they leave.
            (800, Click) => {
                self.collect_joint(joints)?;
                self.joint_page = false;
            }
            (801, Click) => {
                self.collect_body(rigids)?;
                self.joint_page = true;
            }
            (c @ SPHERE..=ALIGN, Click) => {
                let r = self
                    .body
                    .and_then(|i| rigids.get_mut(i))
                    .ok_or("no rigid body is shown")?;
                match c {
                    // 0x2D6..0x2D8 (1466-1477).
                    SPHERE..=728 => {
                        r.shape = (c - SPHERE) as u8;
                        let shape = r.shape;
                        let r = r.clone();
                        self.show_shape(shape, Some(&r));
                    }
                    // 0x2D9..0x2DB (1478-1500); the check box toggles first.
                    PHYSICAL => r.mode = if self.align { 2 } else { 1 },
                    BONE_FOLLOW => r.mode = 0,
                    ALIGN => {
                        self.align = !self.align;
                        r.mode = match r.mode {
                            2 => 1,
                            1 => 2,
                            m => m,
                        };
                    }
                    _ => {}
                }
            }
            // OK (1515-1540) and cancel (1541-1556): both seek the model.
            (_, Confirm) => {
                self.collect_body(rigids)?;
                self.collect_joint(joints)?;
                return Ok(true);
            }
            (_, Cancel) => return Ok(true),
            _ => {}
        }
        Ok(false)
    }
}
