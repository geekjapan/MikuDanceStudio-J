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
