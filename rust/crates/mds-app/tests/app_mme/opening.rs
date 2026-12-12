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
