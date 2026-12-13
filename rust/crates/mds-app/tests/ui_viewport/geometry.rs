use crate::{chain_pmd, startup, viewport, Rig};
use egui::{Color32, Rect, Shape};
use mds_app::ui::viewport::RecordTarget;

#[derive(Default)]
struct Picture {
    axes: Vec<Rect>,
    vertices: Vec<egui::Pos2>,
    clip: Option<Rect>,
    bodies: Vec<(egui::Pos2, Color32)>,
}

fn picture(r: &mut Rig, pointer: [f32; 2]) -> Picture {
    picture_with_window(r, pointer, false)
}

fn picture_with_window(r: &mut Rig, pointer: [f32; 2], covered: bool) -> Picture {
    // 旧試験で採取した座標と投影倍率を維持する。余白ありの配置は別途確認する。
    r.e.doc.pmm.settings.render_width = 784;
    r.e.doc.pmm.settings.render_height = 560;
    draw_picture(r, pointer, covered)
}

#[test]
fn letterboxed_tools_follow_the_picture_instead_of_the_panel_edge() {
    let mut r = Rig::new(chain_pmd());
    r.select(&[0]);
    r.e.doc.pmm.settings.render_width = 640;
    r.e.doc.pmm.settings.render_height = 360;
    draw_picture(&mut r, [320., 250.], false);
    let v = r.e.doc.edit.viewport.unwrap();
    let bottom = v.hide_bottom as f32;
    let right = v.hide_left as f32;
    assert!(bottom < 550.);
    let axis = draw_picture(&mut r, [right - 69., bottom - 65.], false);
    assert_eq!(r.state().hovered, 10);
    assert_eq!(axis.axes.len(), 1);
    assert!(draw_picture(&mut r, [right - 69., bottom + 10.], false)
        .axes
        .is_empty());
    assert_eq!(r.state().hovered, 0);
}

fn draw_picture(r: &mut Rig, pointer: [f32; 2], covered: bool) -> Picture {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800., 600.),
        )),
        events: vec![egui::Event::PointerMoved(pointer.into())],
        ..Default::default()
    };
    let mut out = r.egui.clone().run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            r.with(|ctx| viewport::show(ui, ctx));
        });
        if covered {
            let out = egui::Window::new("重なり")
                .fixed_pos([650., 478.])
                .fixed_size([111., 62.])
                .show(ui.ctx(), |ui| ui.set_min_size(egui::vec2(100., 50.)))
                .unwrap();
            if out.response.rect.contains(pointer.into()) {
                assert_eq!(
                    ui.ctx().layer_id_at(pointer.into()),
                    Some(out.response.layer_id)
                );
            }
        }
    });
    out.textures_delta.clear();
    let mut picture = Picture::default();
    for item in out.shapes {
        match item.shape {
            Shape::Mesh(mesh)
                if mesh
                    .vertices
                    .iter()
                    .any(|v| v.color == Color32::from_rgb(255, 0, 9)) =>
            {
                assert!(mesh.indices.len() < 168 * 3);
                for face in mesh.indices.chunks_exact(3) {
                    let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[face[i] as usize].pos);
                    assert!((b.x - a.x) * (c.y - a.y) > (c.x - a.x) * (b.y - a.y));
                }
                assert!(mesh.is_valid());
                for color in [
                    Color32::from_rgb(255, 0, 9),
                    Color32::from_rgb(0, 11, 255),
                    Color32::from_rgb(10, 255, 0),
                ] {
                    assert!(mesh.vertices.iter().any(|v| v.color == color));
                }
                picture.axes.push(mesh.calc_bounds());
                picture.clip = Some(item.clip_rect);
                picture.vertices.extend(mesh.vertices.iter().map(|v| v.pos));
            }
            Shape::LineSegment { points, stroke }
                if stroke.width == 1.
                    && [
                        Color32::RED,
                        Color32::from_rgb(155, 255, 0),
                        Color32::from_rgb(255, 75, 75),
                    ]
                    .contains(&stroke.color) =>
            {
                picture.bodies.push((points[0], stroke.color));
            }
            _ => {}
        }
    }
    picture
}

#[test]
fn the_bone_operation_axis_follows_the_selected_bone_only_on_the_model_tools() {
    let mut r = Rig::new(chain_pmd());
    r.select(&[0]);
    assert!(picture(&mut r, [320., 250.]).axes.is_empty());
    let original = picture(&mut r, [727., 533.]);
    assert_eq!(r.state().hovered, 10);
    assert_eq!(original.axes.len(), 1);
    let bounds = original.axes[0];
    assert!(bounds.width() > 70. && bounds.height() > 70., "{bounds:?}");
    r.select(&[3]);
    let other = picture(&mut r, [727., 567.]);
    assert_eq!(r.state().hovered, 13);
    assert_eq!(other.axes.len(), 1);
    // axis.x の先頭頂点を、起動時カメラでボーン 0 と 3 に投影する。
    for (p, y) in [(&original, 0f32), (&other, 3f32)] {
        let rect = p.clip.unwrap();
        let scale = ((y - 10.).powi(2) + 45f32.powi(2)).sqrt() * 0.03;
        let zoom = rect.height() / (2. * 15f32.to_radians().tan() * (45. - 0.026 * scale));
        let pos = rect.center() + egui::vec2(2.47875 * scale, 10. - y - 0.02523 * scale) * zoom;
        let nearest = p
            .vertices
            .iter()
            .map(|v| v.distance(pos))
            .fold(f32::MAX, f32::min);
        assert!(nearest < 0.005, "y={y} {pos:?} {rect:?} {nearest}");
    }
    assert!(picture(&mut r, [450., 200.]).axes.is_empty());
    let mut camera = Rig::new(startup());
    picture(&mut camera, [727., 533.]);
    assert!(picture(&mut camera, [727., 533.]).axes.is_empty());
}

#[test]
fn the_dialog_previews_the_edit_buffer_and_highlights_joint_endpoints() {
    let mut r = Rig::new(chain_pmd());
    r.run("menu:262");
    let (bodies, joints) = r.e.doc.edit.physics_scratch.as_ref().unwrap();
    assert!(bodies.len() >= 3 && !joints.is_empty());
    assert_ne!(joints[0].rigid_a, joints[0].rigid_b);
    let edit = |r: &mut Rig, joint| {
        viewport::set_record_target(&r.egui, Some(RecordTarget { joint, index: 0 }));
        picture(r, [727., 533.])
    };
    let first = edit(&mut r, false);
    assert!(first.axes.is_empty());
    let selected = |p: &Picture| p.bodies.iter().find(|s| s.1 == Color32::RED).unwrap().0;
    assert!(first
        .bodies
        .iter()
        .any(|s| s.1 == Color32::from_rgb(155, 255, 0)));
    r.e.doc.edit.physics_scratch.as_mut().unwrap().0[0].position[0] += 1.;
    let changed = edit(&mut r, false);
    assert!((selected(&changed).x - selected(&first).x - 23.).abs() < 2.);
    let link = edit(&mut r, true);
    assert_eq!(link.axes.len(), 1);
    assert!(!link.bodies.iter().any(|s| s.1 == Color32::RED));
    assert!(link
        .bodies
        .iter()
        .any(|s| s.1 == Color32::from_rgb(255, 75, 75)));
    viewport::set_record_target(&r.egui, None);
    assert!(picture(&mut r, [727., 533.]).axes.is_empty());
    r.e.doc.edit.physics_scratch = None;
    assert!(picture(&mut r, [400., 200.]).bodies.is_empty());
}

#[test]
fn fixed_axes_skip_the_mesh_and_global_axes_discard_the_bone_rotation() {
    use mds_pose::model::{flag, kind};
    let mut r = Rig::new(crate::chain());
    r.select(&[0]);
    let tool = [727., 533.];
    picture(&mut r, tool);
    for (kind, flags, visible) in [
        (kind::FIXED_AXIS, 0, false),
        (kind::UNDER_IK, flag::FIXED_AXIS | 1, false),
        (kind::UNDER_IK, 0, true),
        (kind::MOVE, 0, true),
    ] {
        let bone = &mut r.e.physics.scene.models[0].bones[0];
        bone.kind = kind;
        bone.flags = flags;
        assert_eq!(!picture(&mut r, tool).axes.is_empty(), visible);
    }
    let rest = picture(&mut r, tool);
    r.apply(mds_doc::Command::SetPhysicsMode(0));
    r.apply(mds_doc::Command::SetBonePose {
        bone: 0,
        translation: [0.; 3],
        rotation: [0., 0., 0.6, 0.8],
    });
    let local = picture(&mut r, tool);
    assert!(local.axes[0].left() < rest.axes[0].left() - 30.);
    r.run("key:L");
    let global = picture(&mut r, tool);
    assert_eq!(global.vertices, rest.vertices);
}

#[test]
fn all_six_tools_keep_the_axis_while_dragging_away_and_release_it() {
    use crate::{input, KeyState};
    let mut r = Rig::new(chain_pmd());
    r.select(&[0]);
    for tool in 9..=14 {
        let start = [
            690. + 40. * ((tool - 9) % 3) as f32,
            if tool < 12 { 535. } else { 575. },
        ];
        r.pass(input(Some(start), KeyState::Pressed, false));
        assert_eq!(r.state().drag, viewport::drag_mode(tool));
        assert_eq!(picture(&mut r, [410., 250.]).axes.len(), 1);
        assert_eq!(r.state().hovered, 0);
        r.pass(input(Some([410., 250.]), KeyState::Released, false));
        assert!(picture(&mut r, [410., 250.]).axes.is_empty());
    }
}

#[test]
fn the_physics_preview_remains_visible_during_playback_without_bone_tools() {
    let mut r = Rig::new(chain_pmd());
    r.run("menu:262");
    r.e.toggle_play(0).unwrap();
    assert!(r.e.playing());
    let scene = picture(&mut r, [727., 533.]);
    assert!(!scene.bodies.is_empty());
    assert!(scene.axes.is_empty());
}

#[test]
fn a_window_above_the_tool_row_prevents_the_bone_axis_from_appearing() {
    let mut r = Rig::new(chain_pmd());
    r.select(&[0]);
    let pointer = [727., 533.];
    picture(&mut r, pointer);
    assert_eq!(picture(&mut r, pointer).axes.len(), 1);
    picture_with_window(&mut r, pointer, true);
    picture_with_window(&mut r, pointer, true);
    let covered = picture_with_window(&mut r, pointer, true);
    assert_eq!(r.state().hovered, 0);
    assert!(covered.axes.is_empty());
}
