//! The rigid bodies and joints of a model file as the physics model dialog edits them, for the
//! window and for an agent.

use mds_formats::pmd::{Joint, Rigid};
use mds_formats::text::{decode_sjis, FixedSjis};

/// The truncated pi (`3.141592f`) that the edits of the dialog show degrees with, and that it reads
/// the y angle limits of a joint with.
#[allow(clippy::approx_constant)]
pub(crate) const PI_SHORT: f32 = 3.141592;

/// Both lists, bone-relative like in a PMD ([`mds_doc::ModelFile::physics_records`]).
pub(crate) type Records = (Vec<Rigid>, Vec<Joint>);
/// The row of the model file behind each record, for what only a PMX holds. Added records have
/// none and come after the others. `None` until one is deleted.
pub(crate) type Sources = Option<[Vec<usize>; 2]>;

/// The new body of `AddRigidBody`: a sphere of size 2 and mass 1 that follows bone 0, in no group
/// (`mask` is the PMD no-collapse mask, so all bits set).
pub(crate) fn new_body(n: usize) -> Rigid {
    let mut raw = [0u8; 20];
    let text = format!("BODY_{n}");
    raw[..text.len()].copy_from_slice(text.as_bytes());
    Rigid {
        name: FixedSjis { raw, text },
        bone: 0,
        group: 0,
        mask: 0xFFFF,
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

pub(crate) fn new_joint(n: usize) -> Joint {
    let mut raw = [0u8; 20];
    let text = format!("JOINT_{n}");
    raw[..text.len()].copy_from_slice(text.as_bytes());
    Joint {
        name: FixedSjis { raw, text },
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

/// What `paste` takes from the copied body: not its name, groups, restitution and friction.
pub(crate) fn copy_body(to: &mut Rigid, from: &Rigid) {
    (to.bone, to.mode, to.mass) = (from.bone, from.mode, from.mass);
    (to.linear_damping, to.angular_damping) = (from.linear_damping, from.angular_damping);
    (to.position, to.rotation) = (from.position, from.rotation);
    (to.size, to.shape) = (from.size, from.shape);
}

/// All but the name.
pub(crate) fn copy_joint(to: &mut Joint, from: &Joint) {
    let name = to.name.clone();
    *to = Joint {
        name,
        ..from.clone()
    };
}

fn of_rows<'a>(records: &Records, sources: &'a mut Sources) -> &'a mut [Vec<usize>; 2] {
    let rows = || [records.0.len(), records.1.len()].map(|n| (0..n).collect());
    sources.get_or_insert_with(rows)
}

/// Deletes body `b` and its joints. The others name the same bodies as before.
pub(crate) fn remove_body(records: &mut Records, sources: &mut Sources, b: usize) {
    let [body_rows, joint_rows] = of_rows(records, sources);
    if b < body_rows.len() {
        body_rows.remove(b);
    }
    let (rigids, joints) = records;
    rigids.remove(b);
    let keep = |j: &Joint| j.rigid_a as usize != b && j.rigid_b as usize != b;
    let mut each = joints.iter();
    joint_rows.retain(|_| each.next().is_some_and(keep));
    joints.retain(keep);
    for j in joints {
        for r in [&mut j.rigid_a, &mut j.rigid_b] {
            *r -= u32::from(*r as usize > b);
        }
    }
}

pub(crate) fn remove_joint(records: &mut Records, sources: &mut Sources, j: usize) {
    let [_, joint_rows] = of_rows(records, sources);
    if j < joint_rows.len() {
        joint_rows.remove(j);
    }
    records.1.remove(j);
}

/// `sprintf_s` / `strcpy_s` of the typed text, cut to the buffer (the rest of the buffer keeps its
/// bytes). The ANSI edit box holds the text in Shift-JIS (cp932); a character it has no code for
/// reads back as `?`.
pub(crate) fn set_name(name: &mut FixedSjis<20>, typed: &str) {
    if name.text == typed {
        return;
    }
    let sjis = shift_jis(typed);
    let bytes = &sjis[..sjis.len().min(19)];
    name.raw[..bytes.len()].copy_from_slice(bytes);
    name.raw[bytes.len()] = 0;
    name.text = decode_sjis(&name.raw);
}

/// `text` in Shift-JIS, `?` for a character cp932 has no code for (`WideCharToMultiByte`'s
/// default character).
fn shift_jis(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars() {
        let mut buf = [0; 4];
        let (bytes, _, unmapped) = encoding_rs::SHIFT_JIS.encode(c.encode_utf8(&mut buf));
        match unmapped {
            true => out.push(b'?'),
            false => out.extend_from_slice(&bytes),
        }
    }
    out
}
