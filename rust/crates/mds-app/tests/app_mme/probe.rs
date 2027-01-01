use super::{fixtures, overlay, read_png, score, stage, vkd3d_lib};
use std::path::Path;
use std::{fs, process::Command};

fn run(pmm: &Path, out: &Path, frames: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .env("MDS_VKD3D_LIB", vkd3d_lib())
        .arg("--mds-mme-dump")
        .arg(pmm)
        .arg(out)
        .args(frames)
        .output()
        .unwrap()
}

fn stage_standard_material_scene(
    scene: &str,
    family: &str,
    members: &[&str],
) -> Option<std::path::PathBuf> {
    if mds_render::Gpu::new().expect("device").is_none()
        || mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()).is_err()
    {
        eprintln!("SKIP: no wgpu adapter or vkd3d-shader");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("mds-material-{scene}-{}", std::process::id()));
    fs::create_dir_all(dir.join("out")).unwrap();
    let data = fixtures().join("mme").join(family);
    let project = format!("{scene}.pmm");
    fs::copy(data.join(&project), dir.join(project)).unwrap();
    let mapping = format!("{scene}.emm");
    let assignments = fs::read_to_string(data.join(&mapping)).unwrap();
    let mut staged = String::new();
    for line in assignments.lines() {
        if let Some((object, effect)) = line
            .split_once(" = ")
            .filter(|(_, name)| name.ends_with(".fx"))
        {
            staged.push_str(&format!("{object} = {}", dir.join(effect).display()));
        } else {
            staged.push_str(line);
        }
        staged.push_str("\r\n");
    }
    fs::write(dir.join(mapping), staged).unwrap();
    for file in members {
        let local = data.join(file);
        let source = if local.is_file() {
            local
        } else {
            fixtures().join(file)
        };
        fs::copy(source, dir.join(file)).unwrap();
    }
    Some(dir)
}

#[test]
fn fixed_function_fallback_samples_shared_toon01() {
    let scene = "16-object-ss";
    let Some(dir) =
        stage_standard_material_scene(scene, "shared-toon", &["solid8.pmx", "16-object-ss.fx"])
    else {
        return;
    };
    let result = run(&dir.join(format!("{scene}.pmm")), &dir.join("out"), &["0"]);
    assert!(result.status.success(), "{result:?}");
    let image = read_png(&dir.join("out/16-object-ss-0.png"));
    let center = (180 * 640 + 320) * 4;
    assert_eq!(&image[center..center + 4], &[115, 94, 74, 255]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn standard_accessory_keeps_effect_lighting_without_a_shadow_map() {
    let Some(dir) = stage_standard_material_scene(
        "both",
        "accessory-shadow",
        &["signals.fx", "chain8.pmx", "chain8.pmd", "shadow_floor.x"],
    ) else {
        return;
    };
    let pmm = dir.join("both.pmm");
    let original = fs::read(&pmm).unwrap();
    assert_eq!(&original[4276..4281], &[1, 0xec, 0x51, 0x38, 0x3c]);
    let out = dir.join("out");
    for (mode, distance, floor) in [
        (1, 0.01125_f32, 97),
        (3, 0.01125, 97),
        (1, -0.1, 97),
        (1, 0.0, 97),
        (1, 8875.0, 97),
        (0, 0.01125, 255),
    ] {
        let mut input = original.clone();
        input[4276] = mode;
        input[4277..4281].copy_from_slice(&distance.to_le_bytes());
        fs::write(&pmm, input).unwrap();
        let result = run(&pmm, &out, &["0"]);
        assert!(result.status.success(), "{result:?}");
        let image = read_png(&out.join("both-0.png"));
        for (x, y) in [(380, 270), (390, 310)] {
            let offset = (y * 640 + x) * 4;
            assert_eq!(
                &image[offset..offset + 4],
                &[floor, floor, floor, 255],
                "mode {mode}, distance {distance}"
            );
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn standard_accessory_addition_saturates_per_sample_across_shadow_switch() {
    let scene = "qxswitchkeepadd";
    let Some(dir) = stage_standard_material_scene(
        scene,
        "accessory-shadow",
        &["qmat.fx", "chain8.pmx", "chain8.pmd", "shadow_floor.x"],
    ) else {
        return;
    };
    let gpu = mds_render::Gpu::new().expect("device").unwrap();
    if !(gpu.adapter.starts_with("llvmpipe (LLVM 20.1.2,") && gpu.adapter.ends_with("|Vulkan")) {
        eprintln!("SKIP: the fixed pixel locations use Vulkan llvmpipe (LLVM 20.1.2)");
        fs::remove_dir_all(dir).unwrap();
        return;
    }
    let pmm = dir.join(format!("{scene}.pmm"));
    let out = dir.join("out");
    let mut input = fs::read(&pmm).unwrap();
    assert_eq!(input[3352], 1);
    for additive in [1, 0] {
        input[3352] = additive;
        fs::write(&pmm, &input).unwrap();
        let result = run(&pmm, &out, &["0", "2", "3"]);
        assert!(result.status.success(), "{result:?}");
        for frame in [2, 3] {
            let image = read_png(&out.join(format!("{scene}-{frame}.png")));
            for (x, y, gray) in [(180, 127, 191), (540, 68, 218)] {
                let offset = (y * 640 + x) * 4;
                assert_eq!(
                    &image[offset..offset + 4],
                    &[gray, gray, gray, 255],
                    "{additive}: {frame}, {x}, {y}"
                );
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn standard_accessory_preserves_shared_sample_depths_with_an_additive_model() {
    let scene = "qxdadd";
    let Some(dir) = stage_standard_material_scene(
        scene,
        "accessory-shadow",
        &["qfull.fx", "chain8.pmx", "chain8.pmd", "shadow_floor.x"],
    ) else {
        return;
    };
    let pmm = dir.join(format!("{scene}.pmm"));
    let out = dir.join("out");
    let mut project = mds_formats::pmm::Pmm::read(&fs::read(&pmm).unwrap()).unwrap();
    let gpu = mds_render::Gpu::new().expect("device").unwrap();
    let calibrated =
        gpu.adapter.starts_with("llvmpipe (LLVM 20.1.2,") && gpu.adapter.ends_with("|Vulkan");
    for (split, expected) in [(0, [255, 255, 255, 255]), (1, [97, 255, 97, 255])] {
        project.physics.accessory_render_order = split;
        fs::write(&pmm, project.write().unwrap()).unwrap();
        let result = run(&pmm, &out, &["0"]);
        assert!(result.status.success(), "{result:?}");
        let image = read_png(&out.join("qxdadd-0.png"));
        for (x, y) in [(421, 262), (426, 238), (446, 258)] {
            let at = (y * 640 + x) * 4;
            assert_eq!(&image[at..at + 4], &expected, "{split}: {x}, {y}");
        }
        if split == 0 && calibrated {
            let at = (233 * 640 + 160) * 4;
            assert_eq!(&image[at..at + 4], &[176, 176, 176, 255]);
            let mut editor = mds_app::editor::Editor::open(&pmm).unwrap();
            editor.mme.vkd3d = Some(vkd3d_lib());
            let (device, queue) = (gpu.device(), gpu.queue());
            let mut viewport = mds_app::viewport::Viewport::new(device, queue).unwrap();
            for (samples, gray) in [(1, 97), (4, 176), (1, 97)] {
                let (texture, _, _) = viewport.draw(&editor, [640, 360], samples).unwrap();
                let pixels = super::window::read(device, queue, texture);
                assert_eq!(&pixels[at..at + 4], &[gray, gray, gray, 255], "{samples}x");
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn standard_accessory_shadow_lighting_transforms_the_normal_with_translation() {
    let scene = "qxdroof";
    let Some(dir) = stage_standard_material_scene(
        scene,
        "accessory-shadow",
        &[
            "qnone.fx",
            "chain8.pmx",
            "chain8.pmd",
            "shadow_floor.x",
            "raised_floor.x",
        ],
    ) else {
        return;
    };
    let out = dir.join("out");
    let result = run(&dir.join(format!("{scene}.pmm")), &out, &["0"]);
    assert!(result.status.success(), "{result:?}");
    let image = read_png(&out.join("qxdroof-0.png"));
    let center = (180 * 640 + 320) * 4;
    assert_eq!(&image[center..center + 4], &[98, 98, 98, 255]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn diagnostic_png_preserves_the_effect_alpha() {
    if mds_render::Gpu::new().expect("device").is_none()
        || mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()).is_err()
    {
        eprintln!("SKIP: no wgpu adapter or vkd3d-shader");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-app-mme-alpha-{}", std::process::id()));
    stage("post", &dir, Path::new(""));
    let fx = dir.join("mmegold/post.fx");
    let source = fs::read_to_string(&fx).unwrap();
    let pmm = dir.join("post.pmm");
    let out = dir.join("out");
    for (alpha, expected) in [("0.0", 0), ("0.5", 128), ("0.75", 191), ("1.0", 255)] {
        let color = format!("return float4(0.25, 0.5, 0.75, {alpha});");
        let shader = source.replace("return tex2D(WorkSamp, i.Tex);", &color);
        let pass = r#"pass Final < string Script = "Draw=Buffer;"; > {"#;
        let shader = shader.replace(pass, &format!("{pass} AlphaBlendEnable = false;"));
        assert!(shader.contains(&color) && shader.contains("AlphaBlendEnable = false;"));
        fs::write(&fx, shader).unwrap();
        for (mode, code, saved_alpha) in [
            ("--mds-mme-dump", 0, expected),
            ("--mds-frame-dump", 0, expected),
            ("--mds-frame-dump-4096", 1, expected),
            ("--frame-dump", 0, 255),
        ] {
            let mode_out = out.join(mode.trim_start_matches('-')).join(alpha);
            fs::create_dir_all(&mode_out).unwrap();
            let result = Command::new(env!("CARGO_BIN_EXE_mds-app"))
                .env("MDS_VKD3D_LIB", vkd3d_lib())
                .arg(mode)
                .arg(&pmm)
                .arg(&mode_out)
                .arg("0")
                .output()
                .unwrap();
            assert_eq!(result.status.code(), Some(code), "{mode}: {result:?}");
            if code == 1 {
                assert!(String::from_utf8_lossy(&result.stderr).contains("4096"));
            }
            let pixels = read_png(&mode_out.join("post-0.png"));
            assert_eq!(&pixels[..4], &[64, 128, 191, saved_alpha], "{mode}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

// C++ の行・列順と %.9g 表記。実行時行列は mmegold の相対許容値で比較する。
fn check_probe(actual: &str, native: &str) {
    assert_eq!(actual.lines().count(), native.lines().count());
    for (line, gold) in actual.lines().zip(native.lines()) {
        if !gold.starts_with("param ") {
            assert_eq!(line, gold);
            continue;
        }
        let got: Vec<_> = line.split_whitespace().collect();
        let want: Vec<_> = gold.split_whitespace().collect();
        assert_eq!(&got[..6], &want[..6]);
        assert_eq!(got.len(), want.len());
        for (x, y) in got[6..].iter().zip(&want[6..]) {
            let (x, y) = (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap());
            assert!((x - y).abs() <= 1e-5 * y.abs().max(1.0), "{line}\n{gold}");
        }
    }
}

#[test]
fn native_mme_dump_writes_the_rendered_frame_and_its_effects() {
    if mds_render::Gpu::new().expect("device").is_none()
        || mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()).is_err()
    {
        eprintln!("SKIP: no wgpu adapter or vkd3d-shader");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-app-mme-probe-{}", std::process::id()));
    stage("control", &dir, Path::new(""));
    let pmm = dir.join("control.pmm");
    let out = dir.join("frames");
    assert!(!run(&pmm, &out, &["0"]).status.success());
    fs::create_dir(&out).unwrap();
    let result = run(&pmm, &out, &["0", "15"]);
    let log = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "{log}");
    assert!(
        log.contains("Loading effect file:") && log.contains("\r\n"),
        "{log}"
    );
    let gold = fixtures().join("mmegold");
    for frame in [0, 15] {
        let name = format!("control-{frame}.mme.txt");
        check_probe(
            &fs::read_to_string(out.join(&name)).unwrap(),
            &fs::read_to_string(gold.join(name)).unwrap(),
        );
        let image = format!("control-{frame}.png");
        let s = score(
            &read_png(&out.join(&image)),
            &read_png(&gold.join(image)),
            &overlay(),
        );
        assert!(s.passes(), "{s:?}");
    }
    assert!(!out.join("control-14.png").exists());
    // 同じファイルを 2 モデルに割り当てた Windows 版の測定では 2 インスタンスになる。
    let emm = dir.join("control.emm");
    let mut assignments = fs::read_to_string(&emm).unwrap();
    let effect = assignments
        .lines()
        .find_map(|l| l.strip_prefix("Pmd0 = ").filter(|p| p.ends_with(".fx")))
        .unwrap();
    assignments.push_str(&format!("Pmd1 = {effect}\r\n"));
    fs::write(emm, assignments).unwrap();
    let result = run(&pmm, &out, &["0"]);
    assert!(result.status.success(), "{result:?}");
    check_probe(
        &fs::read_to_string(out.join("control-0.mme.txt")).unwrap(),
        include_str!("control-instances.mme.txt"),
    );

    // C++ の 0、3、30 フレームで採取した TIME と ELAPSEDTIME。
    stage("post", &dir, Path::new(""));
    let fx = dir.join("mmegold/post.fx");
    let source = fs::read_to_string(&fx).unwrap().replace(
        "float2 ViewportSize",
        "float t : TIME;\nfloat dt : ELAPSEDTIME;\nint Big = 2147483646;\nint Pair[2] = { 16777217, -16777219 };\nbool2 Flags = { true, false };\nrow_major float2x3 R = { 1, 2, 3, 4, 5, 6 };\ncolumn_major float2x3 C = { 7, 8, 9, 10, 11, 12 };\nfloat2 ViewportSize",
    );
    fs::write(fx, source).unwrap();
    let result = run(&dir.join("post.pmm"), &out, &["0", "3", "30"]);
    assert!(result.status.success(), "{result:?}");
    for (f, time, delta) in [
        (0, "0", "0"),
        (3, "0.100000001", "0.0333333313"),
        (30, "1", "0.0333333611"),
    ] {
        let probe = fs::read_to_string(out.join(format!("post-{f}.mme.txt"))).unwrap();
        assert!(probe.contains("param Big - 0 2 1x1x0 2147483646\n"));
        assert!(probe.contains("param Pair - 0 2 1x1x2 16777217 -16777219\n"));
        assert!(probe.contains("param Flags - 1 1 1x2x0 1 0\n"));
        assert!(probe.contains("param R - 2 3 2x3x0 1 2 3 4 5 6\n"));
        assert!(probe.contains("param C - 2 3 2x3x0 7 8 9 10 11 12\n"));
        assert!(probe.contains(&format!("frame {f} {time}\n")));
        assert!(probe.contains(&format!("param t TIME 0 3 1x1x0 {time}\n")));
        assert!(probe.contains(&format!("param dt ELAPSEDTIME 0 3 1x1x0 {delta}\n")));
    }
    fs::remove_file(dir.join("control.emm")).unwrap();
    fs::write(out.join("control-0.png"), b"replace").unwrap();
    let result = run(&pmm, &out, &["0", "1"]);
    let check_failure = |result: &std::process::Output| {
        assert_eq!(result.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.contains("frame 0: no MME effect loaded"));
        assert!(stderr.contains("mds-frame-dump: render or save failed"));
    };
    check_failure(&result);
    assert!(!read_png(&out.join("control-0.png")).is_empty());
    assert!(!out.join("control-1.png").exists());
    assert_eq!(
        fs::read_to_string(out.join("control-0.mme.txt")).unwrap(),
        "mds-mme-probe 1\nframe 0 0\nobject chain8.pmx effect - class 0 render 0 shown 1\nobject morph4.pmx effect - class 0 render 0 shown 1\n"
    );
    let retry = dir.join("retry-no-effect");
    fs::create_dir(&retry).unwrap();
    check_failure(&run(&pmm, &retry, &["0", "1"]));
    assert_eq!(fs::read_dir(&retry).unwrap().count(), 2);
    for name in ["control-0.png", "control-0.mme.txt"] {
        assert_eq!(
            fs::read(retry.join(name)).unwrap(),
            fs::read(out.join(name)).unwrap(),
            "{name}"
        );
    }
    // ファイルが見つからない割当は C++ のダイアログガードで描画前に終了する。
    stage("control", &dir, Path::new(""));
    let fx = dir.join("mmegold/control.fx");
    fs::remove_file(fx).unwrap();
    let result = run(&pmm, &out, &["1"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr)
        .contains("The following effect files do not exist:"));
    assert!(!out.join("control-1.png").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn post_processing_uses_the_material_of_its_owner() {
    if mds_render::Gpu::new().expect("device").is_none()
        || mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()).is_err()
    {
        eprintln!("SKIP: no wgpu adapter or vkd3d-shader");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-post-mat-{}", std::process::id()));
    let out = dir.join("out");
    stage("control", &dir, Path::new(""));
    stage("ray", &dir, Path::new(""));
    fs::create_dir(&out).unwrap();
    // 旧 x64 版でモデル順と割り当てを変えて計測した。光沢は各オブジェクトで異なる。
    for (model, power) in [("chain8.pmx", 12.5), ("morph4.pmx", 19.75)] {
        let path = dir.join(model);
        let mut pmx = mds_formats::pmx::Pmx::read(&fs::read(&path).unwrap()).unwrap();
        pmx.materials[0].specular_power = power;
        fs::write(path, pmx.write().unwrap()).unwrap();
    }
    fs::write(
        dir.join("ray.x"),
        b"xof 0303txt 0032\n\
        Mesh triangle { 3; 0;0;0;,1;0;0;,0;1;0;; 1; 3;0,1,2;;\n\
        MeshMaterialList { 1; 1; 0;;\n\
        Material { 0.1;0.25;0.55;0.75;;42.75;0;0;0;;0;0;0;; } } }\n",
    )
    .unwrap();
    let fx = dir.join("mmegold/post.fx");
    let source = fs::read_to_string(&fx).unwrap().replace(
        "float2 ViewportSize",
        "float power : SPECULARPOWER;\nfloat4 colorDiffuse : DIFFUSE;\nint SubsetCount;\nbool use_toon;\nfloat2 ViewportSize",
    );
    fs::write(&fx, source).unwrap();
    for (scene, owner, power, color, toon) in [
        ("control", "Pmd0", "12.5", "0.75 0.75 0.75 1", 1),
        ("control", "Pmd1", "19.75", "0.75 0.75 0.75 1", 1),
        (
            "ray",
            "Acs0",
            "42.75",
            "0.100000009 0.25 0.550000012 0.75",
            0,
        ),
    ] {
        let emm = dir.join(format!("{scene}.emm"));
        let mapping = fs::read_to_string(&emm).unwrap();
        let header = mapping.split_once("[Effect]").unwrap().0;
        fs::write(
            &emm,
            format!(
                "{header}[Effect]\r\nDefault = none\r\n{owner} = {}\r\n",
                fx.display()
            ),
        )
        .unwrap();
        let result = run(&dir.join(format!("{scene}.pmm")), &out, &["0", "3"]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        for frame in [0, 3] {
            let probe = fs::read_to_string(out.join(format!("{scene}-{frame}.mme.txt"))).unwrap();
            for field in [
                format!("power SPECULARPOWER 0 3 1x1x0 {power}"),
                format!("colorDiffuse DIFFUSE 1 3 1x4x0 {color}"),
                "SubsetCount - 0 2 1x1x0 1".into(),
                format!("use_toon - 0 1 1x1x0 {toon}"),
            ] {
                assert!(
                    probe.contains(&format!("param {field}\n")),
                    "{owner}: {field}\n{probe}"
                );
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn hidden_effects_follow_their_controls_without_binding_a_draw_matrix() {
    if mds_render::Gpu::new().expect("device").is_none()
        || mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()).is_err()
    {
        eprintln!("SKIP: no wgpu adapter or vkd3d-shader");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-post-hidden-{}", std::process::id()));
    stage("control", &dir, Path::new(""));
    let emm = dir.join("control.emm");
    let map = fs::read_to_string(&emm).unwrap();
    fs::write(emm, format!("{map}Pmd0.show = false\r\n")).unwrap();
    let result = run(&dir.join("control.pmm"), &dir, &["0", "15"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for frame in [0, 15] {
        let name = format!("control-{frame}.mme.txt");
        let probe = fs::read_to_string(dir.join(&name)).unwrap();
        let original = fs::read_to_string(fixtures().join("mmegold").join(name)).unwrap();
        let params = |text: &str| {
            text.lines()
                .filter(|l| l.contains(" CONTROLOBJECT "))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let expected = params(&original);
        assert!(expected.contains("BodyPos CONTROLOBJECT"));
        check_probe(&params(&probe), &expected);
        assert!(probe.contains("class 0 render 0 shown 0\n"));
        assert!(probe.contains("WORLDVIEWPROJECTION 2 3 4x4x0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0\n"));
    }
    fs::remove_dir_all(dir).unwrap();
}

fn control_scene(tag: &str) -> Option<std::path::PathBuf> {
    if mds_render::Gpu::new().expect("device").is_none()
        || mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()).is_err()
    {
        eprintln!("SKIP: no wgpu adapter or vkd3d-shader");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("mds-mme-{tag}-{}", std::process::id()));
    stage("control", &dir, Path::new(""));
    Some(dir)
}

#[test]
fn bad_subset_keeps_the_whole_effect_but_a_missing_file_is_fatal() {
    let Some(dir) = control_scene("subset") else {
        return;
    };
    let emm = dir.join("control.emm");
    let pmm = dir.join("control.pmm");
    let map = fs::read_to_string(&emm).unwrap();
    let bad = dir.join("bad.fx");
    fs::write(&bad, "float4 missing( : COLOR0 ;").unwrap();
    fs::write(&emm, format!("{map}Pmd0[0] = {}\r\n", bad.display())).unwrap();
    let report = dir.join("control-0.mme.txt");
    let result = run(&pmm, &dir, &["0"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let probe = fs::read_to_string(&report).unwrap();
    let native = fs::read_to_string(fixtures().join("mmegold/control-0.mme.txt")).unwrap();
    check_probe(&probe, &native);
    let trace = dir.join("trace.bin");
    let result = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .env("MDS_VKD3D_LIB", vkd3d_lib())
        .arg("--mds-trace")
        .arg(&pmm)
        .arg(&trace)
        .arg("1")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(trace.metadata().unwrap().len() > 0);
    fs::remove_file(bad).unwrap();
    fs::write(&report, "old").unwrap();
    assert!(!run(&pmm, &dir, &["0"]).status.success());
    assert_eq!(fs::read_to_string(report).unwrap(), "old");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn clearing_a_subset_keeps_the_previous_instance_in_the_snapshot() {
    let Some(dir) = control_scene("rebind") else {
        return;
    };
    let emm = dir.join("control.emm");
    let map = fs::read_to_string(&emm).unwrap();
    for (row, expected) in [
        ("Pmd0[0] = none".to_string(), ["0 0 0", "4 1 0"]),
        (
            format!("Pmd0[2] = {}", dir.join("mmegold/control.fx").display()),
            ["4 1 0", "0 0 0"],
        ),
    ] {
        fs::write(&emm, format!("{map}{row}\r\n")).unwrap();
        let result = run(&dir.join("control.pmm"), &dir, &["0"]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let probe = fs::read_to_string(dir.join("control-0.mme.txt")).unwrap();
        let body: Vec<_> = probe
            .lines()
            .filter_map(|l| l.strip_prefix("param BodyPos CONTROLOBJECT 1 3 1x3x0 "))
            .collect();
        assert_eq!(body, expected, "{row}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn relative_effects_open_from_the_executable_and_keep_the_stored_spelling() {
    let Some(dir) = control_scene("path") else {
        return;
    };
    let app = dir.join("app");
    let pwd = dir.join("pwd");
    let folder = app.join("fx");
    let nested = folder.join("fx");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(&pwd).unwrap();
    let exe = app.join("mds-app.exe");
    fs::copy(env!("CARGO_BIN_EXE_mds-app"), &exe).unwrap();
    let run = || {
        Command::new(&exe)
            .current_dir(&pwd)
            .env("MDS_VKD3D_LIB", vkd3d_lib())
            .arg("--mds-mme-dump")
            .arg(dir.join("control.pmm"))
            .arg(&dir)
            .arg("0")
            .output()
            .unwrap()
    };
    let emm = dir.join("control.emm");
    let map = fs::read_to_string(&emm).unwrap();
    let initial = map.rsplit("Pmd0 = ").next().unwrap().trim();
    let text = fs::read(dir.join("mmegold/control.fx")).unwrap();
    fs::write(&emm, map.replace(initial, "fx\\ConTROL.FX")).unwrap();
    fs::write(
        folder.join("control.fx"),
        [b"float WhichPath=11;\n".as_slice(), &text].concat(),
    )
    .unwrap();
    assert!(!run().status.success());
    fs::write(
        nested.join("control.fx"),
        [b"float WhichPath=12;\n".as_slice(), &text].concat(),
    )
    .unwrap();
    let result = run();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let probe = fs::read_to_string(dir.join("control-0.mme.txt")).unwrap();
    assert!(probe.contains("object chain8.pmx effect fx/ConTROL.FX class"));
    assert!(probe.contains("\neffect fx/ConTROL.FX class"));
    assert!(probe.contains("param WhichPath - 0 3 1x1x0 12\n"));
    fs::remove_file(folder.join("control.fx")).unwrap();
    assert!(!run().status.success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn prior_instances_and_occupied_temporary_paths_obey_probe_write_order() {
    let Some(dir) = control_scene("replaced") else {
        return;
    };
    fs::copy(dir.join("mmegold/control.fx"), dir.join("chain8.fx")).unwrap();
    let pmm = dir.join("control.pmm");
    let text = dir.join("control-0.mme.txt");
    let png = dir.join("control-0.png");
    let first = png.with_added_extension("tmp");
    let second = text.with_added_extension("tmp");
    fs::write(&text, "old").unwrap();
    fs::create_dir(&first).unwrap();
    assert!(!run(&pmm, &dir, &["0"]).status.success());
    assert!(!png.exists());
    assert_eq!(fs::read_to_string(&text).unwrap(), "old");
    fs::remove_dir(first).unwrap();
    fs::create_dir(&second).unwrap();
    assert!(!run(&pmm, &dir, &["0"]).status.success());
    assert!(png.is_file());
    assert_eq!(fs::read_to_string(&text).unwrap(), "old");
    fs::remove_dir(&second).unwrap();
    fs::write(&second, "keep").unwrap();
    let result = run(&pmm, &dir, &["0"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read_to_string(second).unwrap(), "keep");
    let probe = fs::read_to_string(&text).unwrap();
    let snapshots: Vec<_> = probe.split("\neffect ").skip(1).collect();
    assert_eq!(snapshots.len(), 2);
    for (entry, name, body) in [
        (snapshots[0], "chain8.fx", "0 0 0"),
        (snapshots[1], "mmegold/control.fx", "4 1 0"),
    ] {
        assert!(entry.starts_with(name), "{entry}");
        assert!(entry.contains(&format!("param BodyPos CONTROLOBJECT 1 3 1x3x0 {body}\n")));
    }
    fs::remove_dir_all(dir).unwrap();
}

/// 旧版の非対話出力は、シェーダーの不一致だけで SAS を拒否しなくても、
/// MikuMikuEffect のダイアログを検出すると終了 1 で既存の出力を保つ。
#[test]
fn shader_dialog_stops_native_output_even_on_a_subset() {
    let Some(dir) = control_scene("shader-dialog") else {
        return;
    };
    let emm = dir.join("control.emm");
    let whole = fs::read_to_string(&emm).unwrap();
    let (objects, effects) = whole.split_once("[Effect]").unwrap();
    let subset = format!(
        "{objects}[Effect]{}",
        effects.replace("Pmd0 = ", "Pmd0[0] = ")
    );
    let file = dir.join("mmegold/control.fx");
    let original = fs::read(&file).unwrap();
    let shader = b"PixelShader = compile ps_3_0 PS();";
    let pos = original
        .windows(shader.len())
        .position(|w| w == shader)
        .unwrap();
    let dialog = "Error: vs_3_0 or ps_3_0 may not be used with any other shader versions. (pass: P0, technique: Main)";
    let out = dir.join("out");
    fs::create_dir_all(&out).unwrap();
    let report = out.join("report.txt");
    let log = dir.join("MMEffect.txt");
    let previous = b"Existing documentation must survive.\r\n";
    for (map, replacement) in [
        (&whole, "PixelShader = compile ps_2_0 PS();"),
        (&subset, ""),
    ] {
        fs::write(&emm, map).unwrap();
        let mut fx = original.clone();
        fx.splice(pos..pos + shader.len(), replacement.bytes());
        fs::write(&file, fx).unwrap();
        let sentinel = replacement.is_empty();
        if sentinel {
            fs::write(&log, previous).unwrap();
            fs::write(&report, previous).unwrap();
        }
        for command in [
            "mme-dump",
            "frame-dump",
            "frame-dump-4096",
            "trace",
            "msaa-probe",
            "edge-probe",
            "ground-probe",
            "mesh-dump",
        ] {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_mds-app"));
            cmd.current_dir(&dir)
                .env("MDS_VKD3D_LIB", vkd3d_lib())
                .arg(format!("--mds-{command}"))
                .arg(dir.join("control.pmm"));
            match command {
                "trace" => {
                    cmd.arg(&report).arg("1");
                }
                "msaa-probe" => {
                    cmd.arg(&report);
                }
                "edge-probe" | "ground-probe" => {
                    cmd.arg(&report).arg("0");
                }
                "mesh-dump" => {
                    cmd.arg(&out).arg(fixtures().join("golden2/floor.x"));
                }
                _ => {
                    cmd.arg(&out).arg("0");
                }
            }
            let result = cmd.output().unwrap();
            let err = String::from_utf8_lossy(&result.stderr);
            assert_eq!(result.status.code(), Some(1), "{command}: {err}");
            assert!(err.contains(dialog), "{command}: {err}");
            assert_eq!(
                fs::read_dir(&out).unwrap().count(),
                usize::from(sentinel),
                "{command}"
            );
            if sentinel {
                assert_eq!(fs::read(&report).unwrap(), previous);
                assert_eq!(fs::read(&log).unwrap(), previous);
            } else {
                assert!(!log.exists());
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

/// ScriptExternal の前と後で平面テクスチャのキューブ面を指定すると、旧版では
/// 処理を止めるダイアログではなく、一度だけログを出して効果を無効にする。
#[test]
fn script_failure_is_latched_but_keeps_the_native_dump_and_bound_parameters() {
    let Some(dir) = control_scene("run-failed") else {
        return;
    };
    stage("post", &dir, Path::new(""));
    let fx = dir.join("mmegold/post.fx");
    let source = fs::read_to_string(&fx).unwrap();
    for (name, index) in [("Work", 0), ("Small", 7)] {
        let cmd = format!("RenderColorTarget0={name}");
        let modified = source
            .replace(&format!("texture2D {name} :"), &format!("texture {name} :"))
            .replace(&format!("{cmd};"), &format!("{cmd}[0];"));
        fs::write(&fx, modified).unwrap();
        let result = run(&dir.join("post.pmm"), &dir, &["0", "1"]);
        let err = String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success(), "{err}");
        assert_eq!(
            err.matches(&format!(
                "Error: invalid render target: {cmd}  (technique: Post)"
            ))
            .count(),
            1,
            "{err}"
        );
        let expected = format!("Error: script run failed, effect disabled (runFailed latch): script command, command {index} (RenderColorTarget0), hr=0x00000001");
        assert_eq!(err.matches(&expected).count(), 1, "{err}");
        for frame in 0..=1 {
            let probe = fs::read_to_string(dir.join(format!("post-{frame}.mme.txt"))).unwrap();
            assert!(
                probe.contains("effect mmegold/post.fx class 1 order 2 errors 1"),
                "{probe}"
            );
            assert!(
                probe.contains("param ViewportSize VIEWPORTPIXELSIZE 1 3 1x2x0 640 360"),
                "{probe}"
            );
            assert!(dir.join(format!("post-{frame}.png")).is_file());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

/// 旧版の 2×1 の描画先を 3 要素の配列へ読み出した値。赤のビット位置が
/// 異なる 2 形式で、両画素の RGBA と余りのゼロが一致する。
#[test]
fn texture_value_preserves_both_ten_bit_orders_and_zero_fills_the_tail() {
    let Some(dir) = control_scene("texture-value") else {
        return;
    };
    stage("post", &dir, Path::new(""));
    let fx = dir.join("mmegold/post.fx");
    let expected = "0.748778105 0.49755621 0.247311831 0.666666687";
    for format in ["A2R10G10B10", "A2B10G10R10"] {
        fs::write(
            &fx,
            include_str!("texture-value.fx").replace("A2R10G10B10", format),
        )
        .unwrap();
        let result = run(&dir.join("post.pmm"), &dir, &["0"]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let probe = fs::read_to_string(dir.join("post-0.mme.txt")).unwrap();
        assert_eq!(
            probe
                .lines()
                .find(|l| l.starts_with("param Samples "))
                .unwrap(),
            format!("param Samples TEXTUREVALUE 1 3 1x4x3 {expected} {expected} 0 0 0 0"),
            "{format}"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
