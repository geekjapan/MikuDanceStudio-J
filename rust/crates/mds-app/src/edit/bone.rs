//! How a bone gets another pose: from the values of its six boxes, and by turning or moving the
//! selected bones by an angle or a way. The window takes these from the pixels of a drag.

use crate::ui::camera_panel::euler_degrees;
use mds_doc::{Document, ModelFile};
use mds_formats::pmm;
use mds_math::{Mat4, Quat, Vec3};
use mds_pose::model::{flag, kind, Model};

/// `kPiLit` of the edit handlers.
const PI_LIT: f64 = 3.141592025756836;

/// `ComposeEulerToBone`: `Rz * Rx * Ry` with the readout's signs.
fn quaternion_of(deg: [f64; 3]) -> [f32; 4] {
    let ex = (deg[0] * PI_LIT / 180.0) as f32;
    let ey = (-deg[1] * PI_LIT / 180.0) as f32;
    let ez = (PI_LIT * -deg[2] / 180.0) as f32;
    let r = Mat4::multiply(&Mat4::rotation_z(ez), &Mat4::rotation_x(ex));
    Quat::from_matrix(&Mat4::multiply(&r, &Mat4::rotation_y(ey))).0
}

/// The translation and the rotation of `pose` with `values` in the boxes for the position and the
/// angles. `None` is a box left alone: without a new angle the stored quaternion stays.
pub(crate) fn typed(pose: &pmm::BonePose, values: [Option<f64>; 6]) -> ([f32; 3], [f32; 4]) {
    let translation = std::array::from_fn(|i| values[i].map_or(pose.translation[i], |v| v as f32));
    let rotation = if values[3..].iter().any(Option::is_some) {
        let degrees = euler_degrees(pose.rotation);
        quaternion_of(std::array::from_fn(|i| {
            values[3 + i].unwrap_or(f64::from(degrees[i]))
        }))
    } else {
        pose.rotation
    };
    (translation, rotation)
}

/// One bone as picking and the drags read it: the live `BoneRecord` fields and the document's
/// saved pose and selection mark.
#[derive(Clone, Debug, Default)]
pub struct BoneState {
    pub parent: i32,
    pub kind: u8,
    pub flags: u16,
    pub rigid: bool,
    pub physics_disabled: bool,
    /// The rest position.
    pub position: [f32; 3],
    pub tail_bone: i32,
    /// The fixed axis (PMX).
    pub axis: [f32; 3],
    /// The PMX local X and Z axes, zero without them.
    pub local_axes: [f32; 6],
    /// The SJIS name.
    pub name: Vec<u8>,
    pub mat_init: [f32; 16],
    pub mat_world: [f32; 16],
    pub selected: bool,
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
}

/// The selected model in model mode.
#[derive(Clone, Debug, Default)]
pub struct Rig {
    /// `physicsMode == 2`: a PMX model.
    pub pmx: bool,
    /// `PlaybackPhysicsMode`.
    pub physics_mode: u8,
    pub selected_bone: i32,
    pub bones: Vec<BoneState>,
}

impl Rig {
    /// The model at `i` of `doc` with the matrices of `live`, `None` when that is another one.
    pub(crate) fn new(doc: &Document, i: usize, live: &Model) -> Option<Rig> {
        let m = &doc.pmm.models[i];
        if live.bones.len() != m.bone_pose.len() || m.bone_names.len() != m.bone_pose.len() {
            return None;
        }
        let pmx_bones = match doc.models.get(i) {
            Some(ModelFile::Pmx(p)) => Some(&p.bones),
            _ => None,
        };
        let bones = live
            .bones
            .iter()
            .zip(&m.bone_pose)
            .enumerate()
            .map(|(k, (b, p))| BoneState {
                parent: b.parent,
                kind: b.kind,
                flags: b.flags,
                rigid: b.has_rigid_body != 0,
                physics_disabled: b.physics_disabled != 0,
                position: b.position,
                tail_bone: b.tail_bone,
                axis: b.axis,
                local_axes: pmx_bones.and_then(|a| a.get(k)).map_or([0.0; 6], |x| {
                    let [a, z] = x.local_axes;
                    [a[0], a[1], a[2], z[0], z[1], z[2]]
                }),
                name: m.bone_names[k].raw.clone(),
                mat_init: b.mat_init.0,
                mat_world: b.mat_world.0,
                selected: p.flags[2] != 0,
                translation: p.translation,
                rotation: p.rotation,
            })
            .collect();
        Some(Rig {
            pmx: live.pmx,
            physics_mode: doc.pmm.physics.playback_mode,
            selected_bone: m.selection.selected_bone,
            bones,
        })
    }

    pub(crate) fn selected(&self) -> Option<&BoneState> {
        usize::try_from(self.selected_bone)
            .ok()
            .and_then(|i| self.bones.get(i))
    }

    /// `IsSelectedRoot` (`frame_modes_bone.cpp:102`).
    pub(crate) fn selected_root(&self, i: usize, exclude_selected: bool) -> bool {
        let b = &self.bones[i];
        if !b.selected || (exclude_selected && i as i32 == self.selected_bone) {
            return false;
        }
        if b.kind != kind::MOVE && b.kind != kind::IK {
            return false;
        }
        usize::try_from(b.parent).map_or(true, |p| !self.bones.get(p).is_some_and(|p| p.selected))
    }
}

/// `BoneWorldPoint` (`frame_modes_bone.cpp:124`): the rest position through `matInit`.
pub fn world_point(b: &BoneState) -> [f32; 3] {
    let m = &b.mat_init;
    let p = b.position;
    std::array::from_fn(|j| m[j] * p[0] + m[4 + j] * p[1] + m[8 + j] * p[2] + m[12 + j])
}

/// `TransformBoneVector` (`frame_modes_bone.cpp:117`): `v` times the upper 3x3 of `m`.
fn transform(m: &[f32; 16], v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|j| m[j] * v[0] + m[4 + j] * v[1] + m[8 + j] * v[2])
}

/// A bone's new saved pose.
pub type Pose = (u32, [f32; 3], [f32; 4]);

/// `BoneLocalAxes` (`frame_modes_bone.cpp:318`): the local-axis basis of the selected bone, rows
/// X, Y, Z. Identity, unless the bone has PMX local axes, or is an arm, elbow, wrist or finger
/// bone, whose X follows the bone towards its tail in the XY plane.
pub fn local_axes(rig: &Rig) -> [f32; 16] {
    let mut out = Mat4::IDENTITY.0;
    let Some(b) = rig.selected() else {
        return out;
    };
    let la = b.local_axes;
    if !(la[0] == 0.0 && la[1] == 0.0 && la[2] == 0.0) && rig.pmx {
        let a = Vec3([la[0], la[1], la[2]]).normalize().0;
        let bz = Vec3([la[3], la[4], la[5]]).normalize().0;
        let c = Vec3([
            bz[1] * a[2] - bz[2] * a[1],
            bz[2] * a[0] - bz[0] * a[2],
            bz[0] * a[1] - bz[1] * a[0],
        ])
        .normalize()
        .0
        .map(|v| -v);
        let e = Vec3([
            c[2] * a[1] - c[1] * a[2],
            a[2] * c[0] - c[2] * a[0],
            a[0] * c[1] - c[0] * a[1],
        ])
        .normalize()
        .0;
        out[..3].copy_from_slice(&a);
        out[4..7].copy_from_slice(&c);
        out[8..11].copy_from_slice(&e);
    } else if arm_name(&b.name) {
        let Some(p) = usize::try_from(b.tail_bone)
            .ok()
            .and_then(|t| rig.bones.get(t))
        else {
            return out;
        };
        let dx = p.position[0] - b.position[0];
        let dy = p.position[1] - b.position[1];
        let len = (dx * dx + dy * dy).sqrt();
        out[0] = dx / len;
        out[1] = dy / len;
        out[4] = -out[1];
        out[5] = out[0];
    }
    out
}

/// The SJIS names `BoneLocalAxes` compares with (`.rdata 0x52B7F0..0x52B81C`): 右手首, 右ひじ,
/// 右腕 and the left ones whole, or 指 anywhere.
fn arm_name(name: &[u8]) -> bool {
    const NAMES: [&[u8]; 6] = [
        b"\x89\x45\x8E\xE8\x8E\xF1",
        b"\x89\x45\x82\xD0\x82\xB6",
        b"\x89\x45\x98\x72",
        b"\x8D\xB6\x8E\xE8\x8E\xF1",
        b"\x8D\xB6\x82\xD0\x82\xB6",
        b"\x8D\xB6\x98\x72",
    ];
    NAMES.contains(&name) || name.windows(2).any(|w| w == b"\x8E\x77")
}

/// A direction of the world on the axes of the selected bone.
pub(crate) fn world_axis(b: &BoneState, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let w = &b.mat_world;
    [
        w[1] * y + w[0] * x + w[2] * z,
        w[6] * z + w[4] * x + w[5] * y,
        w[10] * z + w[9] * y + w[8] * x,
    ]
}

/// Row `r` of [`local_axes`] on the axes of the selected bone.
pub(crate) fn local_axis(rig: &Rig, b: &BoneState, r: usize) -> [f32; 3] {
    let (basis, i) = (local_axes(rig), &b.mat_init);
    let (mx, my, mz) = (basis[4 * r], basis[4 * r + 1], basis[4 * r + 2]);
    let world = [
        i[8] * mz + i[0] * mx + i[4] * my,
        i[9] * mz + i[1] * mx + i[5] * my,
        i[10] * mz + i[6] * my + i[2] * mx,
    ];
    Vec3(world_axis(b, world)).normalize().0
}

/// The world direction of `amount` along row `r` of [`local_axes`].
pub(crate) fn local_way(rig: &Rig, b: &BoneState, r: usize, amount: f32) -> [f32; 3] {
    let basis = local_axes(rig);
    let local = std::array::from_fn(|j| basis[r * 4 + j] * amount);
    transform(&b.mat_init, local)
}

/// The axis that the selected bone alone turns about, if it has one.
pub(crate) fn fixed_axis(rig: &Rig, b: &BoneState) -> Option<[f32; 3]> {
    let fixed =
        b.flags & flag::FIXED_AXIS != 0 && (b.kind == kind::UNDER_IK || b.kind == kind::FIXED_AXIS);
    if !fixed {
        return None;
    }
    if rig.pmx {
        return Some(b.axis);
    }
    let tail = usize::try_from(b.tail_bone).ok();
    let t = tail.and_then(|t| rig.bones.get(t))?;
    let way = std::array::from_fn(|k| t.position[k] - b.position[k]);
    Some(Vec3(way).normalize().0)
}

/// The selected bone turned about `axis`, which is on its own axes, or about its fixed one, and
/// every other selected root bone turned about its world point. The C++ takes the angle of the
/// drag for the half of a quaternion, so they turn by twice `half`.
pub(crate) fn turn(rig: &Rig, axis: [f32; 3], half: f32) -> Vec<Pose> {
    let Some(b) = rig.selected() else {
        return Vec::new();
    };
    let sel = rig.selected_bone as usize;
    let axis = fixed_axis(rig, b).unwrap_or(axis);
    // The full drag angle: the instruction stream has no half-angle multiply (0x476D6D).
    let (s, c) = (half.sin(), half.cos());
    let dq = Quat([s * axis[0], s * axis[1], s * axis[2], c]);
    let mut out = vec![(
        sel as u32,
        b.translation,
        Quat::multiply(Quat(b.rotation), dq).0,
    )];
    let pivot = world_point(b);
    let inv = Quat([-dq.0[0], -dq.0[1], -dq.0[2], dq.0[3]]);
    for (k, ch) in rig.bones.iter().enumerate() {
        if !rig.selected_root(k, true) {
            continue;
        }
        let point = world_point(ch);
        let off = [
            point[0] - pivot[0],
            point[1] - pivot[1],
            point[2] - pivot[2],
            0.0,
        ];
        let r2 = Quat::multiply(Quat::multiply(inv, Quat(off)), dq).0;
        let t = std::array::from_fn(|j| ch.translation[j] + (r2[j] - off[j]));
        out.push((k as u32, t, Quat::multiply(Quat(ch.rotation), dq).0));
    }
    out
}

/// `ApplySelectedRootTranslation` (`frame_modes_bone.cpp:132`): `delta` through each selected
/// root bone's `matWorld` onto its translation, as poses from `base` (the poses so far).
fn move_roots(rig: &Rig, base: &mut [[f32; 3]], delta: [f32; 3]) {
    for (i, b) in rig.bones.iter().enumerate() {
        if rig.selected_root(i, false) {
            let local = transform(&b.mat_world, delta);
            base[i] = std::array::from_fn(|j| base[i][j] + local[j]);
        }
    }
}

fn moved(rig: &Rig, translations: &[[f32; 3]]) -> Vec<Pose> {
    rig.bones
        .iter()
        .zip(translations)
        .enumerate()
        .filter(|(_, (b, t))| b.translation != **t)
        .map(|(i, (b, t))| (i as u32, *t, b.rotation))
        .collect()
}

/// The selected root bones moved by each of `ways` in the world.
pub(crate) fn shift(rig: &Rig, ways: &[[f32; 3]]) -> Vec<Pose> {
    let mut t: Vec<[f32; 3]> = rig.bones.iter().map(|b| b.translation).collect();
    for way in ways {
        move_roots(rig, &mut t, *way);
    }
    moved(rig, &t)
}
