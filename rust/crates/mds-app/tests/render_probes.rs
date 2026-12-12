use std::path::PathBuf;
use std::process::Command;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust")
}

fn command(option: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mds-app"));
    cmd.arg(option);
    cmd
}

#[test]
fn msaa_reads_the_shifted_gpu_samples() {
    let scene = fixtures().join("swing600.pmm");
    let out = std::env::temp_dir().join(format!("mds-msaa-{}.txt", std::process::id()));
    let make = || {
        let mut cmd = command("--mds-msaa-probe");
        cmd.arg(&scene).arg(&out);
        cmd
    };
    std::fs::write(&out, b"previous").unwrap();
    assert!(!make().arg("0").status().unwrap().success());
    assert_eq!(std::fs::read(&out).unwrap(), b"previous");
    if mds_render::Gpu::new().unwrap().is_none() {
        eprintln!("skipping GPU portion: no wgpu adapter");
    } else {
        assert!(make().status().unwrap().success());
        let measured = std::fs::read_to_string(&out).unwrap();
        let windows = std::fs::read_to_string(fixtures().join("golden2/msaa.txt")).unwrap();
        let mismatch = measured
            .lines()
            .zip(windows.lines())
            .position(|(m, w)| m != w);
        assert!(measured == windows, "MSAA probe mismatch at {mismatch:?}");
    }
    std::fs::remove_file(out).unwrap();
}

#[test]
fn edge_and_ground_reports_match_the_native_draws_and_transforms() {
    if mds_render::Gpu::new().unwrap().is_none() {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-probes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let root = fixtures();
    let golden = root.join("golden2");
    for from in [&root.join("accessory"), &root, &golden] {
        for item in std::fs::read_dir(from).unwrap() {
            let path = item.unwrap().path();
            if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| matches!(e, "pmm" | "pmx" | "pmd" | "x" | "png" | "bmp"))
            {
                std::fs::copy(&path, dir.join(path.file_name().unwrap())).unwrap();
            }
        }
    }
    let out = dir.join("report.txt");
    for (kind, scene, frames) in [
        ("edge", "accessory", &["0", "30"][..]),
        ("edge", "background", &["0"]),
        ("edge", "groundshadow", &["0", "30"]),
        ("edge", "perspective", &["0", "30"]),
        ("edge", "selfshadow", &["0", "30"]),
        ("edge", "skin", &["0", "30"]),
        ("edge", "swing600-golden", &["0", "150", "300", "599"]),
        ("ground", "groundshadow", &["0", "30"]),
    ] {
        let expected = std::fs::read_to_string(golden.join(format!("{scene}.{kind}.txt"))).unwrap();
        let result = command(&format!("--mds-{kind}-probe"))
            .arg(dir.join(format!("{scene}.pmm")))
            .arg(&out)
            .args(frames)
            .env("MDS_FRAME_DUMP_PICTURE_VIEWPORT", "259,94,2544,1378")
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{scene}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let got = std::fs::read_to_string(&out).unwrap();
        assert_eq!(got, expected, "{scene}.{kind}");
        std::fs::remove_file(&out).unwrap();
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn failed_probes_do_not_replace_the_report_or_input() {
    let dir = std::env::temp_dir().join(format!("mds-probes-fail-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pmm = dir.join("broken.pmm");
    let out = dir.join("report.txt");
    std::fs::write(&pmm, b"incomplete").unwrap();
    std::fs::write(&out, b"previous").unwrap();
    for kind in ["msaa", "edge", "ground"] {
        for path in [&pmm, &out] {
            let mut cmd = command(&format!("--mds-{kind}-probe"));
            cmd.arg(&pmm).arg(path);
            if kind != "msaa" {
                cmd.arg("0");
            }
            let result = cmd.output().unwrap();
            assert_eq!(result.status.code(), Some(1), "{result:?}");
            assert_eq!(std::fs::read(&out).unwrap(), b"previous");
            assert_eq!(std::fs::read(&pmm).unwrap(), b"incomplete");
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
