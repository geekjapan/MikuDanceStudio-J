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
    let run = |kind: &str, scene: &str, frames: &[&str]| {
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
        std::fs::remove_file(&out).unwrap();
        got
    };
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
        assert_eq!(run(kind, scene, frames), expected, "{scene}.{kind}");
    }
    // WriteEdgeProbe は非表示も含む全スロット、WriteGroundProbe は実際の描画だけ。
    let mut project =
        mds_formats::pmm::Pmm::read(&std::fs::read(dir.join("perspective.pmm")).unwrap()).unwrap();
    for m in &mut project.models[..2] {
        m.selection.load_complete = 0;
        m.display_keys.heads_mut()[0].visible = 0;
    }
    std::fs::write(dir.join("third.pmm"), project.write().unwrap()).unwrap();
    let full = std::fs::read_to_string(golden.join("perspective.edge.txt")).unwrap();
    assert_eq!(run("edge", "third", &["0", "30"]), full);
    let report = run("ground", "third", &["0", "30"]);
    let draws: Vec<_> = report
        .lines()
        .filter(|row| row.contains(" body ") || row.contains(" edge "))
        .map(|row| row.split_whitespace().nth(3).unwrap())
        .collect();
    assert_eq!(draws, ["2"; 4]);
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

#[test]
fn incorrect_probe_arguments_name_the_right_command_and_destination() {
    for kind in ["msaa", "edge", "ground"] {
        let flag = format!("--mds-{kind}-probe");
        let result = command(&flag).output().unwrap();
        assert_eq!(result.status.code(), Some(1));
        let message = String::from_utf8_lossy(&result.stderr);
        assert!(
            message.contains(&format!("{flag} <pmm> <out>")),
            "{message}"
        );
    }
}

#[cfg(unix)]
#[test]
fn native_diagnostics_reject_a_256_unit_input_before_replacing_outputs() {
    let dir = std::env::temp_dir().join(format!("mds-long-input-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let suffix = "星🌟.pmm";
    let padding = 256 - dir.join(suffix).to_str().unwrap().encode_utf16().count();
    let pmm = dir.join(format!("{}{suffix}", "a".repeat(padding)));
    let root = fixtures();
    for model in ["chain8_ik.pmx", "chain8.pmx", "chain8.pmd", "morph4.pmx"] {
        std::fs::copy(root.join(model), dir.join(model)).unwrap();
    }
    std::fs::copy(root.join("swing600.pmm"), &pmm).unwrap();
    let report = dir.join("report.txt");
    for (flag, args) in [
        ("--mds-msaa-probe", &[][..]),
        ("--mds-edge-probe", &["0"]),
        ("--mds-ground-probe", &["0"]),
        ("--mds-trace", &["1"]),
    ] {
        std::fs::write(&report, b"old").unwrap();
        let result = command(flag)
            .arg(&pmm)
            .arg(&report)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1), "{flag} {result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("too long"),
            "{flag} {result:?}"
        );
        assert_eq!(std::fs::read(&report).unwrap(), b"old");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
