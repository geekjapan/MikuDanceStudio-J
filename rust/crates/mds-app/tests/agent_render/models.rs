//! A dancer whose hair swings: made here because its size is part of what is measured.

use mds_app::editor::Editor;
use mds_doc::{Command, GlobalTrack};
use mds_formats::pmx::Pmx;
use mds_formats::text::{FixedSjis, PmxText};
use mds_formats::vmd::{BoneKey, Vmd};
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};

pub struct Shape {
    /// The locks of hair, and the bones of each. The physics moves them.
    pub locks: usize,
    pub joints: usize,
    /// Each bone carries a ball of so many rings.
    pub rings: usize,
    /// How many textures of 2048 x 2048 the materials share.
    pub textures: usize,
}

/// 4,114 vertices and 31 bodies.
pub const DANCER: Shape = Shape {
    locks: 6,
    joints: 5,
    rings: 10,
    textures: 0,
};
/// 98,496 vertices, 175,712 faces, 301 bodies and 304 materials.
pub const HEAVY: Shape = Shape {
    locks: 50,
    joints: 6,
    rings: 17,
    textures: 4,
};

/// What the balls at the ends of the first locks shine in, on black.
pub const TIPS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [1.0, 1.0, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 1.0, 1.0],
];

fn text(s: &str) -> PmxText {
    PmxText {
        raw: s.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        text: s.into(),
    }
}

/// The name of the last bone of lock `lock`.
pub fn tip(shape: &Shape, lock: usize) -> String {
    format!("髪{lock:02}_{}", shape.joints - 1)
}

/// One bone and what hangs on it.
struct Part {
    name: String,
    at: [f32; 3],
    parent: i32,
    color: [f32; 3],
    radius: f32,
}

fn parts(shape: &Shape) -> Vec<Part> {
    let mut parts = Vec::new();
    for (name, y, parent) in [
        ("全ての親", 0.0, -1),
        ("センター", 8.0, 0),
        ("上半身", 11.0, 1),
        ("頭", 16.0, 2),
    ] {
        parts.push(Part {
            name: name.into(),
            at: [0.0, y, 0.0],
            parent,
            color: [0.55; 3],
            radius: 0.8,
        });
    }
    for lock in 0..shape.locks {
        let angle = lock as f32 / shape.locks as f32 * TAU + 0.2;
        for joint in 0..shape.joints {
            let shines = joint + 1 == shape.joints && shape.textures == 0;
            let above = parts.len() as i32 - 1;
            parts.push(Part {
                name: format!("髪{lock:02}_{joint}"),
                at: [
                    angle.sin() * 1.6,
                    16.0 - 1.1 * joint as f32,
                    -angle.cos() * 1.6,
                ],
                parent: if joint == 0 { 3 } else { above },
                color: match TIPS.get(lock).filter(|_| shines) {
                    Some(color) => *color,
                    None => [0.35, 0.35, 0.4],
                },
                radius: if shines { 0.15 } else { 0.25 },
            });
        }
    }
    parts
}

fn pmx(shape: &Shape, chain: &Path) -> Pmx {
    let mut p = Pmx::read(&std::fs::read(chain).unwrap()).unwrap();
    let (bone, body) = (p.bones[1].clone(), p.rigids[5].clone());
    let (vertex, material) = (p.vertices[0].clone(), p.materials[0].clone());
    let joint = p.joints.as_ref().unwrap()[0].clone();
    // The widths of the numbers in the file.
    p.globals[2..8].copy_from_slice(&[4, 2, 2, 2, 2, 2]);
    p.name = text("dancer");
    p.bones.clear();
    p.rigids.clear();
    p.vertices.clear();
    p.indices.clear();
    p.materials.clear();
    p.morphs.clear();
    p.textures = (0..shape.textures)
        .map(|i| text(&format!("tex{i}.png")))
        .collect();
    let mut joints = Vec::new();
    for (i, part) in parts(shape).iter().enumerate() {
        let (at, hair) = (part.at, i > 3);
        let mut b = bone.clone();
        (b.name, b.name_en) = (text(&part.name), text(&part.name));
        (b.position, b.parent, b.layer) = (at, part.parent, 0);
        b.flags = if hair { 0x1a } else { 0x1e };
        b.tail_offset = [0.0, 0.5, 0.0];
        p.bones.push(b);

        if i >= 3 {
            let mut r = body.clone();
            r.name = text(&format!("r{i}"));
            (r.bone, r.position, r.shape) = (i as i32, at, 0);
            r.size = [if hair { 0.2 } else { 0.8 }, 0.0, 0.0];
            (r.mode, r.group) = (hair.into(), hair.into());
            // The hair does not push the hair.
            r.mask = if hair { 0xfffd } else { 0xffff };
            (r.mass, r.linear_damping, r.angular_damping) = (0.5, 0.5, 0.8);
            p.rigids.push(r);
        }
        if hair {
            let first = part.parent == 3;
            let mut j = joint.clone();
            j.name = text(&format!("j{i}"));
            (j.rigid_a, j.rigid_b) = (part.parent - 3, i as i32 - 3);
            j.position = [at[0], at[1] + if first { 0.0 } else { 0.55 }, at[2]];
            (j.rotation_min, j.rotation_max) = ([-0.8; 3], [0.8; 3]);
            (j.translation_min, j.translation_max) = ([0.0; 3], [0.0; 3]);
            j.spring_rotation = [2.0; 3];
            joints.push(j);
        }

        let (rings, base) = (shape.rings, p.vertices.len() as i32);
        for y in 0..=rings {
            for x in 0..=rings {
                let uv = [x, y].map(|v| v as f32 / rings as f32);
                let (around, down) = (uv[0] * TAU, uv[1] * PI);
                let normal = [
                    down.sin() * around.cos(),
                    down.cos(),
                    down.sin() * around.sin(),
                ];
                let mut v = vertex.clone();
                v.position = std::array::from_fn(|k| at[k] + normal[k] * part.radius);
                (v.normal, v.uv, v.weight_kind) = (normal, uv, 0);
                v.bones = [i as i32, 0, 0, 0];
                v.weights = [1.0, 0.0, 0.0, 0.0];
                p.vertices.push(v);
            }
        }
        let row = rings as i32 + 1;
        for y in 0..rings as i32 {
            for x in 0..rings as i32 {
                let a = base + y * row + x;
                p.indices
                    .extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
            }
        }
        let plain = shape.textures == 0;
        let mut m = material.clone();
        m.name = text(&format!("m{i}"));
        (m.ambient, m.specular) = (part.color, [0.0; 3]);
        // Without light on it the color is the same all over a ball.
        m.diffuse = if plain {
            [0.0, 0.0, 0.0, 1.0]
        } else {
            [0.4, 0.4, 0.4, 1.0]
        };
        m.flags = if plain { 1 } else { 0x1f };
        (m.edge_color, m.edge_size) = ([0.0, 0.0, 0.0, 1.0], 1.0);
        m.texture = if plain {
            -1
        } else {
            (i % shape.textures) as i32
        };
        (m.shared_toon, m.toon) = (0, -1);
        m.face_vertex_count = (rings * rings * 6) as i32;
        p.materials.push(m);
    }
    p.joints = Some(joints);
    for frame in &mut p.frames {
        frame.entries.clear();
    }
    p.frames[0].entries.push((0, 0));
    p
}

/// Sways the body and turns the head for 600 frames.
fn motion(editor: &Editor) -> Vec<u8> {
    let model = &editor.doc.pmm.models[0];
    let mut header = [0u8; 30];
    header[..25].copy_from_slice(b"Vocaloid Motion Data 0002");
    let mut bones = Vec::new();
    for frame in (0..=600).step_by(5) {
        let t = frame as f32;
        let turn = (t * 0.11).sin() * 0.5;
        let mut key = |bone: usize, position, rotation| {
            let name = &model.bone_names[bone];
            let mut raw = [0u8; 15];
            let n = name.raw.len().min(15);
            raw[..n].copy_from_slice(&name.raw[..n]);
            let text = name.text.clone();
            bones.push(BoneKey {
                name: FixedSjis { raw, text },
                frame,
                position,
                rotation,
                interpolation: [20; 64],
            });
        };
        let sway = [(t * 0.15).sin() * 3.0, (t * 0.3).sin().abs(), 0.0];
        key(1, sway, [0.0, 0.0, 0.0, 1.0]);
        key(3, [0.0; 3], [0.0, turn.sin(), 0.0, turn.cos()]);
    }
    let mut raw = model.name.raw.clone();
    raw.resize(20, 0);
    let vmd = Vmd {
        header,
        model_name: mds_formats::text::Sjis::from_raw(raw),
        bones,
        morphs: vec![],
        cameras: Some(vec![]),
        lights: Some(vec![]),
        shadows: Some(vec![]),
        ik: Some(vec![]),
        trailing: vec![],
    };
    vmd.write().unwrap()
}

fn texture(i: usize) -> Vec<u8> {
    let side = 2048u32;
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let c = if (x / 64 + y / 64) % 2 == 0 { 230 } else { 160 };
            let grain = (x ^ y) as u8 / 8;
            pixels.extend([c, c.min(255 - i as u8 * 20), 200 - grain, 255]);
        }
    }
    mds_render::encode_png(side, side, &pixels)
}

/// The project with the dancer of `shape`, in the folder `dir` that has `chain8.pmx`.
pub fn project(dir: &Path, shape: &Shape) -> PathBuf {
    let model = dir.join("dancer.pmx");
    std::fs::write(&model, pmx(shape, &dir.join("chain8.pmx")).write().unwrap()).unwrap();
    for i in 0..shape.textures {
        std::fs::write(dir.join(format!("tex{i}.png")), texture(i)).unwrap();
    }
    let mut e = Editor::empty();
    e.apply(Command::NewScene).unwrap();
    e.load_model(&model).unwrap();
    let vmd = motion(&e);
    e.apply(Command::LoadMotion(vmd)).unwrap();
    for command in [
        Command::SetRenderSize {
            width: 1280,
            height: 720,
        },
        Command::SelectCameraMode,
        Command::SetCamera {
            position: [0.0, 12.0, 0.0],
            rotation: [0.0; 3],
            distance: -40.0,
            fov: 30.0,
            perspective: false,
        },
        Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]),
    ] {
        e.apply(command).unwrap();
    }
    let path = dir.join("dancer.pmm");
    e.save_as(&path).unwrap();
    path
}
