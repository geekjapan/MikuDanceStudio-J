//! PMM 読み込み中のダイアログと、最初の描画が決めるテクスチャ・影を確認する。
use super::{fixtures, read_png, stage, vkd3d_lib, H, W};
use mds_formats::pmm::Pmm;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "opening.rs"]
mod opening;
#[path = "shadows.rs"]
mod shadows;

const FLAGS: [&str; 2] = ["--mds-frame-dump", "--mds-frame-dump-4096"];
const DIAGNOSTICS: [&str; 3] = [FLAGS[0], FLAGS[1], "--mds-mme-dump"];

fn scene(name: &str) -> Option<PathBuf> {
    if mds_render::Gpu::new().expect("device").is_none() {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("mds-requested-{name}-{}", std::process::id()));
    stage("anime", &dir, Path::new(""));
    Some(dir)
}

fn effect_scene(name: &str) -> Option<PathBuf> {
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return None;
    }
    scene(name)
}

fn render(dir: &Path, flag: &str, name: &str, frames: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .env("MDS_VKD3D_LIB", vkd3d_lib())
        .arg(flag)
        .arg(dir.join(format!("{name}.pmm")))
        .arg(dir)
        .args(frames)
        .output()
        .unwrap()
}

fn trace(dir: &Path, dest: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .env("MDS_VKD3D_LIB", vkd3d_lib())
        .env("VK_DRIVER_FILES", "/dev/null")
        .arg("--mds-trace")
        .arg(dir.join("anime.pmm"))
        .arg(dest)
        .arg("2")
        .output()
        .unwrap()
}

#[test]
fn mapping_dialog_keeps_existing_png_and_trace() {
    let Some(dir) = scene("mapping") else { return };
    let target = dir.join("anime-0.png");
    fs::write(&target, b"keep").unwrap();
    for (model, error) in [
        ("absent.pmx", "Failed to load effect mapping"),
        ("chain8.pmx", "effect files do not exist"),
    ] {
        let mapping = format!(
            "[Info]\nVersion = 3\n[Object]\nPmd0 = {model}\n[Effect]\nDefault = none\nPmd0 = missing.fx\n"
        );
        fs::write(dir.join("anime.emm"), mapping).unwrap();
        let dest = dir.join("test.trace");
        fs::write(&dest, b"keep").unwrap();
        let result = trace(&dir, &dest);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains(error));
        assert_eq!(fs::read(&dest).unwrap(), b"keep");
        for flag in DIAGNOSTICS {
            let run = render(&dir, flag, "anime", &["0"]);
            let stderr = String::from_utf8_lossy(&run.stderr);
            assert_eq!(run.status.code(), Some(1), "{stderr}");
            assert!(stderr.contains(error), "{stderr}");
            assert_eq!(fs::read(&target).unwrap(), b"keep");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn first_requested_frame_uses_the_texture_at_the_saved_cursor() {
    let Some(dir) = effect_scene("texture") else {
        return;
    };
    let path = dir.join("anime.pmm");
    let mut pmm = Pmm::read(&fs::read(&path).unwrap()).unwrap();
    let center = ((H / 2 * W + W / 2) * 4) as usize;
    for (saved, first, rgb) in [(0, "4", [255, 0, 0]), (15, "0", [0, 0, 255])] {
        pmm.timeline.current_frame = saved;
        fs::write(&path, pmm.write().unwrap()).unwrap();
        for flag in FLAGS {
            let run = render(&dir, flag, "anime", &[first]);
            // 影がない場合も 4096 版は最初の PNG を保存してから終了する。
            assert_eq!(
                run.status.code(),
                Some(i32::from(flag == FLAGS[1])),
                "{run:?}"
            );
            let output = dir.join(format!("anime-{first}.png"));
            let pixels = read_png(&output);
            assert_eq!(&pixels[center..center + 3], &rgb, "{flag}, saved {saved}");
            fs::remove_file(output).unwrap();
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

fn shadow_project(dir: &Path, owner: &str, fx: &Path) -> Pmm {
    let root = fixtures();
    fs::copy(root.join("chain8.pmd"), dir.join("chain8.pmd")).unwrap();
    fs::copy(
        root.join("golden2/shadow_floor.x"),
        dir.join("shadow_floor.x"),
    )
    .unwrap();
    let mapping = format!(
        "[Info]\nVersion = 3\n[Object]\nPmd0 = chain8.pmx\nPmd1 = chain8.pmd\nAcs0 = shadow_floor.x\n[Effect]\nDefault = none\n{owner} = {}\n",
        fx.display()
    );
    fs::write(dir.join("shadow.emm"), mapping).unwrap();
    Pmm::read(&fs::read(root.join("golden2/selfshadow.pmm")).unwrap()).unwrap()
}

#[test]
fn effect_and_standard_materials_use_the_saved_shadow_before_playback() {
    let Some(dir) = effect_scene("shadow") else {
        return;
    };
    let mut pmm = shadow_project(&dir, "Pmd0", &fixtures().join("mme/effects/objects.fx"));
    let next = pmm.self_shadow.heads()[0].next;
    pmm.self_shadow.get_mut(next).unwrap().mode = 0;
    let mut images = Vec::new();
    for saved in [0, 30] {
        pmm.timeline.current_frame = saved;
        fs::write(dir.join("shadow.pmm"), pmm.write().unwrap()).unwrap();
        let run = render(&dir, FLAGS[0], "shadow", &["0", "30"]);
        assert!(run.status.success(), "{run:?}");
        for frame in [0, 30] {
            let output = dir.join(format!("shadow-{frame}.png"));
            images.push(read_png(&output));
            fs::remove_file(output).unwrap();
        }
    }
    assert!(images[0] != images[2]);
    assert!(images[1] == images[2] && images[1] == images[3]);
    fs::remove_dir_all(dir).unwrap();
}

fn shadow_probe(dir: &Path, pmm: &Pmm, frames: &[&str]) {
    fs::write(dir.join("shadow.pmm"), pmm.write().unwrap()).unwrap();
    let run = render(dir, "--mds-mme-dump", "shadow", frames);
    assert!(run.status.success(), "{run:?}");
}

fn check_index(dir: &Path, frame: u32, param: &str, expected: i32) {
    check_parameter(dir, frame, &format!("param {param} - 0 2 1x1x0 {expected}"));
}

fn check_parameter(dir: &Path, frame: u32, expected: &str) {
    let probe = fs::read_to_string(dir.join(format!("shadow-{frame}.mme.txt"))).unwrap();
    assert!(
        probe.lines().any(|s| s == expected),
        "expected {expected} in {probe}"
    );
}

#[test]
fn self_shadow_runs_the_object_ss_loop_for_each_toon_model() {
    let Some(dir) = effect_scene("object-ss") else {
        return;
    };
    let fx = fixtures().join("mme/effects/objects.fx");
    for (i, owner) in ["Pmd0", "Pmd1"].into_iter().enumerate() {
        let mut pmm = shadow_project(&dir, owner, &fx);
        for (toon, index) in [(1, 1), (0, 0), (2, 0)] {
            pmm.models[i].toon = toon;
            shadow_probe(&dir, &pmm, &["0"]);
            check_index(&dir, 0, "Idx", index);
            check_parameter(&dir, 0, "param EdgeColor EDGECOLOR 1 3 1x4x0 0 0 0 1");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn self_shadow_switches_passes_between_load_and_playback() {
    let Some(dir) = effect_scene("shadow-pass") else {
        return;
    };
    let fx = dir.join("passes.fx");
    fs::write(&fx, include_bytes!("object-ss.fx")).unwrap();
    let mut pmm = shadow_project(&dir, "Pmd0", &fx);
    pmm.view.ground_grid = 0;
    pmm.settings.options[0] = 1;
    pmm.appearance.follow_camera = 1;
    let next = pmm.self_shadow.heads()[0].next;
    let key = pmm.self_shadow.get_mut(next).unwrap();
    key.frame = 2;
    key.mode = 0;
    for (edit, plain) in [(1, 1), (2, -1)] {
        pmm.timeline.edit_mode = edit;
        shadow_probe(&dir, &pmm, &["0", "2"]);
        check_index(&dir, 0, "Plain", plain);
        check_index(&dir, 0, "Lit", 1);
        check_index(&dir, 2, "Plain", 1);
        for (frame, color) in [(0, [0, 255, 0]), (2, [255, 0, 0])] {
            let pixels = read_png(&dir.join(format!("shadow-{frame}.png")));
            assert!(
                pixels.chunks_exact(4).any(|p| p[..3] == color),
                "frame {frame}"
            );
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn self_shadow_uses_the_saved_accessory_then_its_keys() {
    let Some(dir) = effect_scene("shadow-accessory") else {
        return;
    };
    let fx = dir.join("passes.fx");
    fs::write(&fx, include_bytes!("object-ss.fx")).unwrap();
    let mut pmm = shadow_project(&dir, "Acs0", &fx);
    pmm.timeline.edit_mode = 2;
    for (saved, key, first, second) in [(1, 0, "Lit", "Plain"), (0, 1, "Plain", "Lit")] {
        pmm.accessories[0].state.shadow = saved;
        pmm.accessories[0].keys.heads_mut()[0].shadow = key;
        shadow_probe(&dir, &pmm, &["0", "1"]);
        check_index(&dir, 0, first, 1);
        check_index(&dir, 0, second, -1);
        check_index(&dir, 1, second, 1);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn self_shadow_without_a_matching_technique_still_binds_the_edge() {
    let Some(dir) = effect_scene("shadow-edge") else {
        return;
    };
    let fx = dir.join("edge.fx");
    let source = include_str!("object-ss.fx").replace("object_ss", "edge");
    fs::write(&fx, source).unwrap();
    let mut pmm = shadow_project(&dir, "Pmd0", &fx);
    pmm.timeline.edit_mode = 2;
    shadow_probe(&dir, &pmm, &["0"]);
    check_index(&dir, 0, "Plain", -1);
    check_index(&dir, 0, "Lit", 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn self_shadow_in_the_window_follows_edit_mode_without_changing_the_project() {
    let Some(dir) = effect_scene("shadow-window") else {
        return;
    };
    let fx = dir.join("passes.fx");
    fs::write(&fx, include_bytes!("object-ss.fx")).unwrap();
    let mut pmm = shadow_project(&dir, "Pmd0", &fx);
    pmm.view.ground_grid = 0;
    pmm.timeline.edit_mode = 1;
    let file = dir.join("shadow.pmm");
    fs::write(&file, pmm.write().unwrap()).unwrap();
    let mut editor = mds_app::editor::Editor::open(&file).unwrap();
    // GUI と同じく、最初の描画前にモデルの姿勢とカメラを同期する。
    editor.pump(0).unwrap();
    editor.mme.vkd3d = Some(vkd3d_lib());
    let gpu = mds_render::Gpu::new().unwrap().unwrap();
    let (device, queue) = (gpu.device(), gpu.queue());
    let mut window = mds_app::viewport::Viewport::new(device, queue).unwrap();
    let mut check = |editor: &mds_app::editor::Editor, color: [u8; 3]| {
        let before = editor.doc.pmm.write().unwrap();
        let (texture, _, _) = window.draw(editor, [W, H], 4).unwrap();
        let pixels = super::window::read(device, queue, texture);
        assert!(pixels.chunks_exact(4).any(|p| p[..3] == color), "{color:?}");
        assert!(editor.doc.pmm.write().unwrap() == before);
    };
    check(&editor, [255, 0, 0]);
    editor.toggle_play(0).unwrap();
    check(&editor, [0, 255, 0]);
    editor.toggle_play(0).unwrap();
    check(&editor, [255, 0, 0]);
    editor.apply(mds_doc::Command::SetEditMode(2)).unwrap();
    check(&editor, [0, 255, 0]);
    let saved = dir.join("saved.pmm");
    editor.save_as(&saved).unwrap();
    let restored = mds_app::editor::Editor::open(&saved).unwrap();
    assert_eq!(restored.doc.pmm.self_shadow_mode, pmm.self_shadow_mode);
    assert_eq!(restored.doc.pmm.models[0].toon, pmm.models[0].toon);
    assert_eq!(
        restored.doc.pmm.accessories[0].state.shadow,
        pmm.accessories[0].state.shadow
    );
    assert!(restored.mme.active());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn failed_effect_load_keeps_every_requested_output() {
    let Some(dir) = effect_scene("badfx") else {
        return;
    };
    let file = dir.join("mmegold/anime.fx");
    let good = fs::read_to_string(&file).unwrap();
    let bad_shader = good.replace("return tex2D(AnimSamp, i.Tex);", "return UnboundColor;");
    assert_ne!(bad_shader, good);
    let bad_texture = good
        .replace("Anim : ANIMATEDTEXTURE", "Anim")
        .replace("blink.gif", "broken.png");
    fs::write(dir.join("mmegold/broken.png"), b"bad image").unwrap();
    for frame in [0, 3] {
        fs::write(dir.join(format!("anime-{frame}.png")), b"keep").unwrap();
        fs::write(dir.join(format!("anime-{frame}.mme.txt")), b"keep").unwrap();
    }
    fs::write(dir.join("mmegold/broken.gif"), b"bad GIF").unwrap();
    let bad_gif = good.replace("blink.gif", "broken.gif");
    let dest = dir.join("test.trace");
    let output = trace(&dir, &dest);
    assert!(output.status.success(), "{output:?}");
    assert!(!fs::read(&dest).unwrap().is_empty());
    fs::write(&dest, b"keep").unwrap();
    for fx in [
        "float4 missing( : COLOR0 ;",
        "#include \"not-there.fxh\"",
        &bad_shader,
        &bad_texture,
        &bad_gif,
    ] {
        fs::write(&file, fx).unwrap();
        let output = trace(&dir, &dest);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(fs::read(&dest).unwrap(), b"keep");
        for flag in DIAGNOSTICS {
            let result = render(&dir, flag, "anime", &["0", "3"]);
            let log = String::from_utf8_lossy(&result.stderr);
            assert_eq!(result.status.code(), Some(1), "{log}");
            assert!(log.contains("Failed to load effect file"), "{log}");
            for frame in [0, 3] {
                for suffix in ["png", "mme.txt"] {
                    assert_eq!(
                        fs::read(dir.join(format!("anime-{frame}.{suffix}"))).unwrap(),
                        b"keep"
                    );
                }
            }
        }
    }
    fs::remove_file(dir.join("anime.emm")).unwrap();
    fs::write(dir.join("chain8.fx"), b"float4 missing( : COLOR0 ;").unwrap();
    let result = render(&dir, FLAGS[0], "anime", &["0"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert_eq!(fs::read(dir.join("anime-0.png")).unwrap(), b"keep");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_broken_neighbor_is_reported_before_the_emm_override() {
    let Some(dir) = effect_scene("auto-override") else {
        return;
    };
    fs::write(dir.join("chain8.fx"), b"float nope(;").unwrap();
    let files = ["anime-0.png", "anime-0.mme.txt", "previous.trace"];
    for name in files {
        fs::write(dir.join(name), b"keep").unwrap();
    }
    for flag in DIAGNOSTICS {
        let output = render(&dir, flag, "anime", &["0"]);
        let log = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{flag}: {log}");
        assert!(log.contains("chain8.fx"), "{log}");
    }
    let output = trace(&dir, &dir.join("previous.trace"));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    for name in files {
        assert_eq!(fs::read(dir.join(name)).unwrap(), b"keep");
    }
    fs::remove_dir_all(dir).unwrap();
}
