//! Compare the shipped CLI with the Windows application's captured L2 trace.
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

fn trace(pmm: &Path, out: &Path, frames: &str) -> ExitStatus {
    Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .arg("--mds-trace")
        .arg(pmm)
        .arg(out)
        .arg(frames)
        .status()
        .unwrap()
}

#[test]
fn writes_the_cpp_trace_and_preserves_files_on_failure() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let scene = fixtures.join("swing600.pmm");
    let tmp = std::env::temp_dir().join(format!("mds-app-trace-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let out = tmp.join("output.trace");
    std::fs::write(&out, "previous trace").unwrap();
    for bad in ["0", "100001", "-1", "0000001"] {
        assert!(!trace(&scene, &out, bad).success());
    }
    let input = tmp.join("input.PMM");
    std::fs::copy(&scene, &input).unwrap();
    let before = std::fs::read(&input).unwrap();
    assert!(!trace(&input, &input, "1").success());
    assert_eq!(std::fs::read(&input).unwrap(), before);
    std::fs::write(&input, "corrupt input").unwrap();
    assert!(!trace(&input, &out, "1").success());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "previous trace");
    assert!(trace(&scene, &out, "600").success());
    assert!(
        std::fs::read(&out).unwrap()
            == std::fs::read(fixtures.join("l2/swing600-600.trace")).unwrap()
    );
    std::fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn missing_or_corrupt_accessories_leave_the_previous_trace_intact() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let tmp = std::env::temp_dir().join(format!("mds-trace-assets-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    for name in ["accessory.pmm", "cube.bmp"] {
        std::fs::copy(fixtures.join("golden2").join(name), tmp.join(name)).unwrap();
    }
    std::fs::copy(fixtures.join("chain8.pmx"), tmp.join("chain8.pmx")).unwrap();
    std::fs::copy(fixtures.join("accessory/cube.x"), tmp.join("cube.x")).unwrap();
    let scene = tmp.join("accessory.pmm");
    let out = tmp.join("scene.trace");
    let floor = tmp.join("floor.x");
    std::fs::write(&out, b"old").unwrap();
    assert!(!trace(&scene, &out, "1").success());
    assert_eq!(std::fs::read(&out).unwrap(), b"old");
    std::fs::write(&floor, b"xof broken").unwrap();
    assert!(!trace(&scene, &out, "1").success());
    assert_eq!(std::fs::read(&out).unwrap(), b"old");
    std::fs::copy(fixtures.join("golden2/floor.x"), &floor).unwrap();
    assert!(trace(&scene, &out, "1").success());
    let expected = std::fs::read(&out).unwrap();
    assert_ne!(expected, b"old");
    // A suffix on a 250-character basename would exceed NAME_MAX.
    let long = tmp.join("a".repeat(250));
    assert!(trace(&scene, &long, "1").success());
    assert_eq!(std::fs::read(long).unwrap(), expected);
    std::fs::remove_dir_all(tmp).unwrap();
}
