use mds_edit::{
    BoneClip, BoneExtra, BoneInfo, BoneTarget, DisplayClip, Extra, IkChain, MorphClip, MorphInfo,
    Rig, Selector, Tracks,
};
use mds_formats::pmm::{BoneKey, DisplayKey, MorphKey};

pub const WINDOW: u32 = 24;
/// Shift-JIS 右b and 左b.
const BONE_NAMES: [&[u8]; 2] = [b"\x89\x45b", b"\x8D\xB6b"];
const ROOT: &[u8] = b"\x83\x8B\x81\x5B\x83\x67";

/// `BuildModel` of the harness: bone0 moves and has a rigid body, bone1 is
/// the IK bone and a fixed-axis bone.
pub fn rig() -> Rig {
    let bone = |i: usize| BoneInfo {
        name: BONE_NAMES[i].to_vec(),
        ..BoneInfo::new("")
    };
    let rigid = BoneInfo {
        rigid_body: true,
        ..bone(0)
    };
    let twist = BoneInfo {
        writes_position: false,
        twist: true,
        translation: [1.0, 0.25, 0.0],
        ..bone(1)
    };
    Rig {
        bones: vec![rigid, twist],
        morphs: ["morph0", "morph1"]
            .map(|n| MorphInfo {
                name: n.into(),
                value: 0.0,
            })
            .to_vec(),
        ik_chains: vec![IkChain {
            bone: 1,
            enabled: 1,
        }],
        selectors: vec![
            Selector {
                bone: -1i32 as u32,
                linked_model: -1,
                linked_bone: 0,
            },
            Selector {
                bone: 0,
                linked_model: 2,
                linked_bone: 1,
            },
        ],
        pmx: true,
        load_complete: 1,
        auto_interpolation: false,
    }
}

pub fn extra() -> Extra {
    Extra {
        bones: vec![
            BoneExtra {
                physics_rotation: [0.0, 0.6, 0.0, 0.8],
                ..BoneExtra::default()
            },
            BoneExtra {
                axis: [0.48, 0.6, 0.64],
                ..BoneExtra::default()
            },
        ],
        ..Extra::default()
    }
}

/// The model state the commands change.
#[derive(Clone)]
pub struct Model {
    pub tracks: Tracks,
    pub rig: Rig,
    pub extra: Extra,
}

/// `BoneClip` of the harness.
fn bone_clip(name: &[u8], frame: u32) -> BoneClip {
    let mut interpolation = [0u8; 16];
    for (j, b) in interpolation.iter_mut().enumerate() {
        *b = (7 * j as u32 + frame) as u8;
    }
    BoneClip {
        name: name.to_vec(),
        frame: 0,
        rotation: if frame % 2 == 1 {
            [-0.3, 0.1, -0.2, 0.9273618]
        } else {
            [0.1, 0.2, 0.3, 0.9273618]
        },
        position: [1.5 * frame as f32, 0.5, -0.25],
        physics_disabled: (frame & 1) as u8,
        interpolation,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Op {
    pub kind: Kind,
    pub target: usize,
    pub frame: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    PasteBone,
    PasteMorph,
    PasteDisplay,
    RegisterBone,
    RegisterMorph,
    RegisterDisplay,
    SelectBone,
    Delete,
    PasteMirrored,
    PasteToSelected,
}

impl Kind {
    pub const NAMES: [(Self, &'static str); 10] = [
        (Self::PasteBone, "paste-bone"),
        (Self::PasteMorph, "paste-morph"),
        (Self::PasteDisplay, "paste-display"),
        (Self::RegisterBone, "register-bone"),
        (Self::RegisterMorph, "register-morph"),
        (Self::RegisterDisplay, "register-display"),
        (Self::SelectBone, "select-bone"),
        (Self::Delete, "delete"),
        (Self::PasteMirrored, "paste-mirrored"),
        (Self::PasteToSelected, "paste-to-selected"),
    ];
}

/// One command, as the harness's `Apply`/`Paste` replays the UI handler.
pub fn apply(m: &mut Model, op: Op) -> Result<(), mds_edit::Error> {
    let f = op.frame;
    let Model {
        tracks: t,
        rig,
        extra,
    } = m;
    let paste =
        |t: &mut Tracks, bones: &[BoneClip], morphs: &[MorphClip], displays: &[DisplayClip]| {
            t.paste_with(rig, extra, bones, morphs, displays, f as i32)
        };
    match op.kind {
        Kind::PasteBone => paste(t, &[bone_clip(BONE_NAMES[op.target], f)], &[], &[])?,
        Kind::PasteMorph => paste(
            t,
            &[],
            &[MorphClip {
                name: format!("morph{}", op.target).into_bytes(),
                frame: 0,
                value: 0.25 * (f + 1) as f32,
            }],
            &[],
        )?,
        Kind::PasteDisplay => paste(
            t,
            &[],
            &[],
            &[DisplayClip {
                frame: 0,
                visible: if f == 1 { 0 } else { 1 },
                ik: vec![(BONE_NAMES[1].to_vec(), (f & 1) as u8)],
                selectors: vec![
                    (ROOT.to_vec(), -2, f as i32),
                    (BONE_NAMES[0].to_vec(), -2, f as i32),
                ],
            }],
        )?,
        Kind::PasteMirrored => {
            let clip = bone_clip(BONE_NAMES[op.target], f);
            t.paste_bones(rig, extra, &[clip], f as i32, BoneTarget::Mirrored)?;
        }
        Kind::PasteToSelected => {
            let clip = bone_clip(BONE_NAMES[1 - op.target], f);
            let target = BoneTarget::Selected(op.target as i32);
            t.paste_bones(rig, extra, &[clip], f as i32, target)?;
        }
        Kind::RegisterBone => {
            extra.bones[0].physics_translation = [0.5 + f as f32, 1.5, -2.0];
            let mut selected = vec![false; rig.bones.len()];
            selected[op.target] = true;
            t.register_selected_bone_keys_with(rig, extra, &selected, f)?;
        }
        Kind::RegisterMorph => {
            t.clear_marks();
            t.register_morph_current(rig, op.target as i32, f)?;
        }
        Kind::RegisterDisplay => {
            t.clear_marks();
            t.register_display_current(rig, f)?;
        }
        // A timeline click marks the one key at that frame of the track.
        Kind::SelectBone => {
            t.clear_marks();
            let mut i = op.target as u32;
            for _ in 0..WINDOW {
                let k = t.bone.get(i).cloned().unwrap_or_default();
                if k.frame == f {
                    t.bone.get_mut(i).unwrap().allocated = 1;
                    break;
                }
                i = k.next;
                if i == 0 {
                    break;
                }
            }
        }
        Kind::Delete => t.delete_marked(rig)?,
    }
    Ok(())
}

fn hex(f: f32) -> String {
    format!("{:x}", f.to_bits())
}

/// The record lines of `StateLines` in the harness: b0..b23, m0..m23,
/// d0..d23, r0..r1, g.
pub fn state_lines(m: &Model) -> Vec<String> {
    let (t, rig) = (&m.tracks, &m.rig);
    let mut out = Vec::new();
    for i in 0..WINDOW {
        let k: BoneKey = t.bone.get(i).cloned().unwrap_or_default();
        let ip: String = k.interpolation.iter().map(|b| format!("{b:02x}")).collect();
        out.push(format!(
            "b{i} f{} p{} n{} a{} d{} i{ip} x{}.{}.{} q{}.{}.{}.{}",
            k.frame,
            k.previous,
            k.next,
            k.allocated,
            k.physics_disabled,
            hex(k.position[0]),
            hex(k.position[1]),
            hex(k.position[2]),
            hex(k.rotation[0]),
            hex(k.rotation[1]),
            hex(k.rotation[2]),
            hex(k.rotation[3]),
        ));
    }
    for i in 0..WINDOW {
        let k: MorphKey = t.morph.get(i).cloned().unwrap_or_default();
        out.push(format!(
            "m{i} f{} p{} n{} a{} v{}",
            k.frame,
            k.previous,
            k.next,
            k.allocated,
            hex(k.value)
        ));
    }
    for i in 0..WINDOW {
        let k: DisplayKey = t.display.get(i).cloned().unwrap_or(DisplayKey {
            visible: 1,
            ik_enabled: vec![1; rig.ik_chains.len()],
            selectors: vec![[-1, 0]; rig.selectors.len()],
            ..DisplayKey::default()
        });
        let ik: Vec<String> = k.ik_enabled.iter().map(|b| b.to_string()).collect();
        let sel: Vec<String> = k
            .selectors
            .iter()
            .map(|s| format!("{}:{}", s[0], s[1]))
            .collect();
        out.push(format!(
            "d{i} f{} p{} n{} a{} v{} k{} s{}",
            k.frame,
            k.previous,
            k.next,
            k.allocated,
            k.visible,
            ik.join("."),
            sel.join(".")
        ));
    }
    for (i, (b, e)) in rig.bones.iter().zip(&m.extra.bones).enumerate() {
        let (x, q) = (b.translation, b.rotation);
        out.push(format!(
            "r{i} d{} x{}.{}.{} q{}.{}.{}.{}",
            e.physics_disabled,
            hex(x[0]),
            hex(x[1]),
            hex(x[2]),
            hex(q[0]),
            hex(q[1]),
            hex(q[2]),
            hex(q[3]),
        ));
    }
    out.push(format!("g c{} x{}", t.search_cursor, t.max_frame));
    out
}

/// What the harness's `Snapshot` keeps: frame, links and mark of every
/// window record, and the cursor.
pub fn snapshot(t: &Tracks) -> Vec<u32> {
    let mut v = Vec::with_capacity(WINDOW as usize * 3 * 4 + 1);
    for i in 0..WINDOW {
        let b = t.bone.get(i).cloned().unwrap_or_default();
        v.extend([b.frame, b.previous, b.next, b.allocated.into()]);
    }
    for i in 0..WINDOW {
        let m = t.morph.get(i).cloned().unwrap_or_default();
        v.extend([m.frame, m.previous, m.next, m.allocated.into()]);
    }
    for i in 0..WINDOW {
        let d = t.display.get(i).cloned().unwrap_or_default();
        v.extend([d.frame, d.previous, d.next, d.allocated.into()]);
    }
    v.push(t.search_cursor);
    v
}

/// The harness cuts a transition when the cursor or a link leaves the window.
pub fn leaves_window(t: &Tracks) -> bool {
    fn out<K: mds_formats::key_pool::Key>(p: &mds_formats::key_pool::KeyPool<K>) -> bool {
        let far = |i: u32, k: &K| k.next() >= WINDOW || (i >= WINDOW && k.frame() != 0);
        p.heads().iter().enumerate().any(|(i, k)| far(i as u32, k))
            || p.records().iter().any(|(i, k)| far(*i, k))
    }
    t.search_cursor >= WINDOW || out(&t.bone) || out(&t.morph) || out(&t.display)
}
