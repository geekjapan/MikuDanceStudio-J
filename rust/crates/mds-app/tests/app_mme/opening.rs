//! 読み込み時と再生中で表示状態と画面の縦横比が異なる場合の検証。
use super::{check_index, check_parameter, effect_scene, read_png, shadow_project, vkd3d_lib};
use mds_formats::pmm::Pmm;
use std::fs;
use std::path::Path;
use std::process::Command;

fn scene(dir: &Path) -> Pmm {
    let fx = dir.join("opening.fx");
    let extra = r#"
        float2 VP : VIEWPORTPIXELSIZE;
        bool Visible : CONTROLOBJECT < string name = "(self)"; >;
    "#;
    fs::write(&fx, format!("{extra}\n{}", include_str!("shadows.fx"))).unwrap();
    let mut pmm = shadow_project(dir, "Pmd0", &fx);
    pmm.timeline.edit_mode = 2;
    pmm.view.ground_grid = 0;
    pmm.view.ground_shadow = 1;
    pmm.models[0].selection.load_complete = 1;
    pmm.models[0].display_keys.heads_mut()[0].visible = 0;
    pmm
}

fn draw(dir: &Path, pmm: &Pmm, frames: &[&str], viewport: &str) {
    let file = dir.join("shadow.pmm");
    fs::write(&file, pmm.write().unwrap()).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .env("MDS_VKD3D_LIB", vkd3d_lib())
        .env("MDS_FRAME_DUMP_PICTURE_VIEWPORT", viewport)
        .arg("--mds-mme-dump")
        .arg(file)
        .arg(dir)
        .args(frames)
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
}

fn viewport(dir: &Path, frame: u32, size: &str) {
    check_parameter(
        dir,
        frame,
        &format!("param VP VIEWPORTPIXELSIZE 1 3 1x2x0 {size}"),
    );
}

#[test]
fn a_hidden_first_frame_keeps_the_opening_draw_but_updates_controls() {
    let Some(dir) = effect_scene("first-paint") else {
        return;
    };
    let mut pmm = scene(&dir);
    let keys = &mut pmm.models[0].display_keys;
    let mut show = keys.heads()[0].clone();
    show.frame = 2;
    show.previous = 0;
    show.next = 0;
    show.visible = 1;
    show.allocated = 1;
    keys.heads_mut()[0].next = 1;
    keys.insert(1, show).unwrap();
    draw(&dir, &pmm, &["1", "5"], "259,95,2552,1383");
    viewport(&dir, 1, "2293 1288");
    viewport(&dir, 5, "640 360");
    for name in ["Ground", "Edge", "Depth"] {
        check_index(&dir, 1, name, 1);
    }
    for (frame, visible) in [(1, 0), (5, 1)] {
        check_parameter(
            &dir,
            frame,
            &format!("param Visible CONTROLOBJECT 0 1 1x1x0 {visible}"),
        );
        let bytes = read_png(&dir.join(format!("shadow-{frame}.png")));
        assert_eq!(
            bytes.chunks_exact(4).any(|p| p[..3] == [0, 255, 0]),
            visible != 0
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn only_a_saved_visible_model_binds_the_opening_projection() {
    let Some(dir) = effect_scene("saved-projection") else {
        return;
    };
    let mut pmm = scene(&dir);
    pmm.settings.render_width = 640;
    pmm.settings.render_height = 480;
    for (load, head, visible) in [(1, 2, true), (0, 0, false), (2, 0, false)] {
        pmm.models[0].selection.load_complete = load;
        pmm.models[0].display_keys.heads_mut()[0].visible = head;
        draw(&dir, &pmm, &["0"], "11,13,811,613");
        viewport(&dir, 0, if visible { "800 600" } else { "0 0" });
        check_index(&dir, 0, "Depth", if visible { 1 } else { -1 });
        let probe = fs::read_to_string(dir.join("shadow-0.mme.txt")).unwrap();
        let wvp = probe.lines().find(|s| s.starts_with("param WVP ")).unwrap();
        let yy: f32 = wvp
            .split_ascii_whitespace()
            .nth(11)
            .unwrap()
            .parse()
            .unwrap();
        let expected = if visible { 0.15508461 } else { 0.0 };
        assert!((yy - expected).abs() < 1.0e-5, "{wvp}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_current_object_uses_the_combined_draw_order() {
    let Some(dir) = effect_scene("current-object") else {
        return;
    };
    let mut pmm = scene(&dir);
    pmm.models[0].display_keys.heads_mut()[0].visible = 1;
    pmm.models[0].edge_scale = 8.0;
    // 2 は PMD、3 は後描きアクセサリーの番号と重なる。
    // 255 でも影マップは全スロットを調べる。
    for (combo, split, body, depth) in [
        (0, 0, false, false),
        (0, 1, true, true),
        (1, 0, true, true),
        (2, 0, false, false),
        (3, 0, false, false),
        (254, 0, true, true),
        (255, 0, false, true),
    ] {
        pmm.models[0].selection.combo_index = combo;
        pmm.physics.accessory_render_order = split;
        draw(&dir, &pmm, &["0"], "0,0,800,450");
        viewport(&dir, 0, if depth { "640 360" } else { "0 0" });
        check_index(&dir, 0, "Depth", if depth { 1 } else { -1 });
        for name in ["Ground", "Edge"] {
            check_index(&dir, 0, name, if body { 1 } else { -1 });
        }
        check_parameter(&dir, 0, "param Visible CONTROLOBJECT 0 1 1x1x0 1");
        let image = read_png(&dir.join("shadow-0.png"));
        let green = image
            .chunks_exact(4)
            .filter(|p| p[..3] == [0, 255, 0])
            .count();
        assert_eq!(green > 5000, body, "combo={combo}, split={split}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_unbound_opening_draw_leaves_the_effect_at_its_defaults() {
    let Some(dir) = effect_scene("order-zero") else {
        return;
    };
    let mut pmm = scene(&dir);
    pmm.models[0].selection.combo_index = 0;
    for split in [0, 1] {
        pmm.physics.accessory_render_order = split;
        draw(&dir, &pmm, &["0"], "20,25,820,475");
        viewport(&dir, 0, if split == 0 { "0 0" } else { "800 450" });
        check_index(&dir, 0, "Depth", if split == 0 { -1 } else { 1 });
        check_parameter(&dir, 0, "param Visible CONTROLOBJECT 0 1 1x1x0 0");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repeated_accessory_order_preserves_the_owner_world_and_the_draws_light_matrix() {
    let Some(dir) = effect_scene("accessory-order") else {
        return;
    };
    let fx = dir.join("world.fx");
    fs::write(
        &fx,
        format!("float4x4 Space : WORLD;\n{}", include_str!("shadows.fx")),
    )
    .unwrap();
    let mut pmm = shadow_project(&dir, "Acs1", &fx);
    pmm.timeline.edit_mode = 2;
    pmm.view.ground_grid = 0;
    pmm.view.ground_shadow = 1;
    let first = &mut pmm.accessories[0];
    first.state.shadow = 1;
    first.keys.heads_mut()[0].shadow = 1;
    let mut second = first.clone();
    second.slot = 1;
    let name = "second.x";
    fs::copy(dir.join("shadow_floor.x"), dir.join(name)).unwrap();
    second.path.text = format!(r".\{name}");
    second.path.raw.fill(0);
    second.path.raw[..second.path.text.len()].copy_from_slice(second.path.text.as_bytes());
    second.name.text = name.into();
    second.name.raw.fill(0);
    second.name.raw[..name.len()].copy_from_slice(name.as_bytes());
    second.list_name = second.name.clone();
    second.state.scale = 0.25;
    second.state.position = [1.5, 3., -1.5];
    second.keys.heads_mut()[0].scale = second.state.scale;
    second.keys.heads_mut()[0].position = second.state.position;
    pmm.accessories.push(second);
    let emm = dir.join("shadow.emm");
    let mapping = fs::read_to_string(&emm).unwrap();
    fs::write(
        emm,
        mapping.replace("[Effect]", "Acs1 = second.x\n[Effect]"),
    )
    .unwrap();

    // 先描きの場合と本体が描画順から外れた場合は、地面影の投影が最後に残る。
    for (order, split, projected, light_x) in [
        (1, 0, false, -0.05131522),
        (0, 0, false, -0.082104355),
        (0, 1, true, -0.05131522),
        (255, 0, true, -0.05131522),
    ] {
        pmm.physics.accessory_render_order = split;
        pmm.accessories[1].order = order;
        draw(&dir, &pmm, &["0"], "0,0,640,360");
        let probe = fs::read_to_string(dir.join("shadow-0.mme.txt")).unwrap();
        let value = |prefix: &str, index: usize| {
            probe
                .lines()
                .find(|s| s.starts_with(prefix))
                .unwrap()
                .split_ascii_whitespace()
                .nth(6 + index)
                .unwrap()
                .parse::<f32>()
                .unwrap()
        };
        let shear = if projected { -1.25 } else { 0.0 };
        check_index(&dir, 0, "Ground", 1);
        assert!((value("param Space ", 0) - 2.5).abs() < 1e-5, "{probe}");
        assert!((value("param Space ", 4) - shear).abs() < 1e-5, "{probe}");
        assert!((value("param LV ", 0) - light_x).abs() < 1e-5, "{probe}");
    }
    fs::remove_dir_all(dir).unwrap();
}
