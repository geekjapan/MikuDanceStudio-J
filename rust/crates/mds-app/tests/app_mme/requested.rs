//! PMM 読み込み中のダイアログと、最初の描画が決めるテクスチャ・影を確認する。
use super::{fixtures, read_png, stage, vkd3d_lib, H, W};
use mds_formats::pmm::Pmm;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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

#[test]
fn effect_and_standard_materials_use_the_saved_shadow_before_playback() {
    let Some(dir) = effect_scene("shadow") else {
        return;
    };
    let root = fixtures();
    fs::copy(root.join("chain8.pmd"), dir.join("chain8.pmd")).unwrap();
    fs::copy(
        root.join("golden2/shadow_floor.x"),
        dir.join("shadow_floor.x"),
    )
    .unwrap();
    let fx = root.join("mme/effects/objects.fx");
    let mapping = format!(
        "[Info]\nVersion = 3\n[Object]\nPmd0 = chain8.pmx\nPmd1 = chain8.pmd\nAcs0 = shadow_floor.x\n[Effect]\nDefault = none\nPmd0 = {}\n",
        fx.display()
    );
    fs::write(dir.join("shadow.emm"), mapping).unwrap();
    let mut pmm = Pmm::read(&fs::read(root.join("golden2/selfshadow.pmm")).unwrap()).unwrap();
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
