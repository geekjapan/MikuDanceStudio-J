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
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("frame 0: no MME effect loaded"));
    assert!(!read_png(&out.join("control-0.png")).is_empty());
    assert!(!out.join("control-1.png").exists());
    assert_eq!(fs::read_to_string(out.join("control-0.mme.txt")).unwrap(),
        "mds-mme-probe 1\nframe 0 0\nobject chain8.pmx effect - class 0 render 0 shown 1\nobject morph4.pmx effect - class 0 render 0 shown 1\n");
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
