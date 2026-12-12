//! 編集時の操作軸と物理モデルのプレビュー。録画用の画面には含めない。

use super::{flag, kind, local_axes, record_target, world_point, Ctx, Editor, Rig, State};
use crate::ui::physics;
use egui::{Color32, Mesh, Painter, Pos2, Rect, Stroke};
use mds_accessory::mesh::{self, XMesh};
use mds_math::Mat4;
use mds_render::View;
use std::sync::LazyLock;

static AXIS: LazyLock<XMesh> = LazyLock::new(|| {
    mesh::load(include_bytes!("../../../../../../res/assets/axis.x")).expect("axis.x")
});

const GREEN: Color32 = Color32::from_rgb(155, 255, 0);
const LINKED: Color32 = Color32::from_rgb(255, 75, 75);

fn segment(painter: &Painter, rect: Rect, a: [i32; 2], b: [i32; 2], color: Color32) {
    let point = |[x, y]: [i32; 2]| rect.min + egui::vec2(x as f32, y as f32);
    painter.line_segment([point(a), point(b)], Stroke::new(1.0, color));
}

pub(super) fn bodies(painter: &Painter, rect: Rect, editor: &Editor, size: [i32; 2]) {
    for s in physics::segments(editor, size) {
        segment(
            painter,
            rect,
            s.from,
            s.to,
            if s.dynamic { Color32::RED } else { GREEN },
        );
    }
}

fn bone_axis(rig: &Rig, state: State, editor: &Editor) -> Option<(Mat4, f32)> {
    if !(matches!(state.hovered, 9..=14) || matches!(state.drag, 4..=7 | 10..=12)) {
        return None;
    }
    let b = rig.selected()?;
    if b.kind == kind::FIXED_AXIS || (b.kind == kind::UNDER_IK && b.flags & flag::FIXED_AXIS != 0) {
        return None;
    }
    let p = world_point(b);
    let mut world = if state.coordinate == 1 {
        Mat4::IDENTITY
    } else {
        Mat4::multiply(&Mat4(local_axes(rig)), &Mat4(b.mat_init))
    };
    world.0[12..15].copy_from_slice(&p);

    let camera = editor.camera_frame();
    let frame = camera.world();
    let [x, y] = editor.camera_offset();
    let distance2 = [x, y, camera.distance]
        .into_iter()
        .enumerate()
        .map(|(i, origin)| {
            let d =
                p[0] * frame[0][i] + p[1] * frame[1][i] + p[2] * frame[2][i] + frame[3][i] - origin;
            d * d
        })
        .sum::<f32>();
    Some((world, distance2.sqrt() * (camera.fov_deg * 0.001)))
}

struct Projection<'a> {
    view: View,
    painter: &'a Painter,
    rect: Rect,
}

impl Projection<'_> {
    fn point(&self, world: &Mat4, p: [f32; 3]) -> Option<(Pos2, f32)> {
        let [x, y, z, w] = self.view.clip(physics::transform(world, p));
        if !(w > 0. && (0.0..=w).contains(&z)) {
            return None;
        }
        let p = self.rect.center()
            + 0.5 * egui::vec2(x / w * self.rect.width(), -y / w * self.rect.height());
        p.is_finite().then_some((p, z / w))
    }

    fn axis(&self, world: &Mat4, scale: f32) {
        let points: Vec<_> = AXIS
            .vertices
            .iter()
            .map(|v| self.point(world, v.position.map(|c| c * scale)))
            .collect();
        let mut faces = Vec::with_capacity(AXIS.face_material.len());
        for (face, &material) in AXIS.indices.chunks_exact(3).zip(&AXIS.face_material) {
            let [Some((a, za)), Some((b, zb)), Some((c, zc))] =
                [0, 1, 2].map(|i| points[face[i] as usize])
            else {
                continue;
            };
            // D3DCULL_CCW。白い輪郭の面は色付きの軸と逆向き。
            if (b.x - a.x) * (c.y - a.y) <= (c.x - a.x) * (b.y - a.y) {
                continue;
            }
            let [red, green, blue, _] = AXIS.materials[material as usize]
                .emissive
                .map(|v| (v * 255.).round() as u8);
            faces.push((za + zb + zc, [a, b, c], Color32::from_rgb(red, green, blue)));
        }
        // egui の描画層には深度面がないため、遠い三角形から描く。
        faces.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut mesh = Mesh::default();
        for (_, points, color) in faces {
            let start = mesh.vertices.len() as u32;
            for p in points {
                mesh.colored_vertex(p, color);
            }
            mesh.add_triangle(start, start + 1, start + 2);
        }
        if !mesh.is_empty() {
            self.painter.add(mesh);
        }
    }

    fn joint_box(&self, world: &Mat4) {
        let mut mesh = Mesh::default();
        for (half, color) in [(0.12, Color32::BLACK), (0.1, Color32::YELLOW)] {
            let start = mesh.vertices.len() as u32;
            for i in 0..8 {
                let p = std::array::from_fn(|k| {
                    if i & (1 << k) == 0 {
                        -half * 1.5
                    } else {
                        half * 1.5
                    }
                });
                let Some((at, _)) = self.point(world, p) else {
                    return;
                };
                mesh.colored_vertex(at, color);
            }
            for (a, b, c) in [(1, 2, 4), (2, 4, 1), (4, 1, 2)] {
                for d in [start, start + c] {
                    mesh.add_triangle(d, d + a, d + b);
                    mesh.add_triangle(d + a, d + b, d + a + b);
                }
            }
        }
        self.painter.add(mesh);
    }
}

pub(super) fn edit(
    painter: &Painter,
    rect: Rect,
    ctx: &Ctx,
    rig: &Rig,
    state: State,
    size: [i32; 2],
) {
    let editor = &*ctx.editor;
    let project = || Projection {
        view: editor.camera_view(size.map(|x| x as u32)),
        painter,
        rect,
    };
    let Some((bodies, joints)) = &editor.doc.edit.physics_scratch else {
        if let Some((world, scale)) = bone_axis(rig, state, editor) {
            project().axis(&world, scale);
        }
        return;
    };
    let project = project();
    let target = record_target(ctx);
    let selected_joint = target.filter(|t| t.joint).map(|t| t.index as usize);
    let selected_body = target.filter(|t| !t.joint).map(|t| t.index as usize);
    let link = selected_joint.and_then(|j| joints.get(j));
    for i in 0..bodies.len().max(joints.len()) {
        if let Some((r, bone)) = bodies
            .get(i)
            .and_then(|r| rig.bones.get(r.bone.max(0) as usize).map(|b| (r, b)))
        {
            let color = if Some(i) == selected_body {
                Color32::RED
            } else if link.is_some_and(|j| i == j.rigid_a as usize || i == j.rigid_b as usize) {
                LINKED
            } else {
                GREEN
            };
            let [x, y, z] = bone.position;
            let local = physics::record_matrix(r.rotation, r.position);
            let posed = Mat4::multiply(
                &Mat4::multiply(&local, &Mat4::translation(x, y, z)),
                &Mat4(bone.mat_init),
            );
            physics::project_shape(&project.view, size, &posed, r.shape, r.size, |a, b| {
                segment(painter, rect, a, b, color)
            });
        }
        let Some(j) = joints.get(i) else { continue };
        let world = physics::record_matrix(j.rotation, j.position);
        if Some(i) == selected_joint {
            project.axis(&world, 1.5);
        } else {
            project.joint_box(&world);
        }
    }
}
