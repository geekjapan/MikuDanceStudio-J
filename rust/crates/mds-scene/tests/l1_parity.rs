//! Rust CLI output against the C++ traces in `tests/l1/`.
//! See `tests/l1/README.md` for the pinned sources and capture commands.

use mds_formats::pmm::Pmm;
use mds_scene::trace::write_scene_trace;
use mds_scene::{evaluate_scene_frame, load_scene};
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/rust")
        .join(name)
}

fn scene(name: &str) -> Pmm {
    load_scene(&std::fs::read(fixture(name)).unwrap()).unwrap()
}

/// `mds-trace-diff` semantics, then the stricter byte comparison.
fn assert_same_trace(actual: &[u8], expected: &[u8], what: &str) {
    let difference = mds_trace::diff(actual, expected).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(difference.is_none(), "{what}: {}", difference.unwrap());
    assert!(actual == expected, "{what}: traces differ in formatting");
}

const SECONDS: &str = "0,0.0166667,0.5,1.2345,3.3333,7.77,10,19.99,19.9999,25";

fn check_fixture(stem: &str) {
    let input = fixture(&format!("{stem}.pmm"));
    let dir = std::env::temp_dir().join(format!("mds-scene-{stem}-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    for (suffix, mode, value) in [
        ("600", "--frames", "600"),
        ("seconds", "--seconds", SECONDS),
        ("half-frames-40", "--half-frames", "40"),
    ] {
        let name = format!("{stem}-{suffix}.trace");
        let out = dir.join(&name);
        let result = Command::new(env!("CARGO_BIN_EXE_mds-scene"))
            .arg("trace")
            .arg(&input)
            .args([mode, value, "--out"])
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let actual = std::fs::read(&out).unwrap();
        let expected = std::fs::read(Path::new("tests/l1").join(&name)).unwrap();
        assert_same_trace(&actual, &expected, &name);
        std::fs::remove_file(out).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn swing600_matches_cpp() {
    check_fixture("swing600");
}

#[test]
fn camera3_matches_cpp() {
    check_fixture("camera3");
}

#[test]
fn failed_playback_preserves_the_previous_trace() {
    let dir = std::env::temp_dir().join(format!("mds-scene-failed-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let out = dir.join("previous.trace");
    std::fs::write(&out, b"previous").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_mds-scene"))
        .arg("trace")
        .arg(fixture("camera3.pmm"))
        .args(["--seconds", "1,0", "--out"])
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(7));
    assert_eq!(std::fs::read(&out).unwrap(), b"previous");
    std::fs::remove_file(out).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

/// Past the last key every track holds: frames 600..700 repeat frame 599.
#[test]
fn frames_after_the_last_key_hold() {
    for fixture in ["swing600.pmm", "camera3.pmm"] {
        let scene = scene(fixture);
        let last = evaluate_scene_frame(&scene, 599).unwrap();
        for frame in [600, 650, 699, 5000] {
            let mut held = evaluate_scene_frame(&scene, frame).unwrap();
            assert_eq!(held.frame, frame);
            held.frame = 599;
            assert_eq!(held, last, "{fixture} frame {frame}");
        }
    }
}

#[test]
fn broken_links_do_not_evaluate() {
    let mut scene = scene("swing600.pmm");
    // Bone 0 of model 0 links to record 62 at frame 599; make the record's
    // back link point elsewhere.
    let model = &mut scene.models[0];
    let next = model.bone_keys.heads()[0].next;
    assert_ne!(next, 0);
    model.bone_keys.get_mut(next).unwrap().previous = 9999;
    assert!(evaluate_scene_frame(&scene, 599).is_none());
    assert!(
        evaluate_scene_frame(&scene, 0).is_some(),
        "frame 0 never leaves the head"
    );
}

#[test]
fn trace_of_zero_frames_is_the_header() {
    let mut out = Vec::new();
    write_scene_trace(&mut out, &scene("swing600.pmm"), 0).unwrap();
    assert_eq!(out, b"mds-trace 1 L1\n");
}
