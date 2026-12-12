use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/l1/resolve")
        .join(name)
}

fn run(dir: &Path, args: &[&str]) -> i32 {
    let result = Command::new(env!("CARGO_BIN_EXE_mds_scene_cli"))
        .current_dir(dir)
        .args(["scene.pmm", "output.pmm"])
        .args(args)
        .output()
        .unwrap();
    assert!(result.stdout.is_empty());
    assert_eq!(
        fs::read(dir.join("scene.pmm")).unwrap(),
        fs::read(fixture("scene.pmm")).unwrap()
    );
    assert!(!dir.join("output.pmm").exists());
    result.status.code().unwrap()
}

fn setup(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("mds trace {name} {}", std::process::id()));
    fs::create_dir(&d).unwrap();
    fs::copy(fixture("scene.pmm"), d.join("scene.pmm")).unwrap();
    d
}

#[test]
fn missing_model_root_and_reselection() {
    let dir = setup("lookup");
    let options = ["--trace", "a.trace", "--frames", "4"];
    let out = dir.join("a.trace");
    assert_eq!(run(&dir, &options), 3);
    assert!(!out.exists());
    fs::create_dir(dir.join("assets")).unwrap();
    fs::copy(fixture("recovered.pmd"), dir.join("assets/lost.pmd")).unwrap();
    let root = [options.as_slice(), &["--root", "assets"]].concat();
    assert_eq!(run(&dir, &root), 0);
    let expected = fs::read(fixture("native.trace")).unwrap();
    assert_eq!(fs::read(&out).unwrap(), expected);
    fs::remove_file(&out).unwrap();
    let choose = [root.as_slice(), &["--reselect", "1", "bad.pmd"]].concat();
    assert_eq!(run(&dir, &choose), 3);
    assert!(!out.exists());
    let choose = [
        options.as_slice(),
        &[
            "--reselect",
            "1",
            "assets/lost.pmd",
            "--seconds",
            "2.5",
            "--frame",
            "40",
        ],
    ]
    .concat();
    for _ in 0..2 {
        assert_eq!(run(&dir, &choose), 0);
        assert_eq!(fs::read(&out).unwrap(), expected);
        assert!(!dir.join("a.trace.tmp").exists());
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn rejects_bad_arguments_and_preserves_other_files() {
    let dir = setup("failure");
    fs::copy(fixture("recovered.pmd"), dir.join("lost.pmd")).unwrap();
    let out = dir.join("a.trace");
    for n in ["", "-1", "abc", "2147483648"] {
        assert_eq!(run(&dir, &["--trace", "a.trace", "--frames", n]), 2);
    }
    assert_eq!(run(&dir, &["--trace", "a.trace"]), 2);
    assert_eq!(run(&dir, &["--frames", "4"]), 2);
    assert_eq!(run(&dir, &["--trace", "scene.pmm", "--frames", "4"]), 2);
    assert!(!out.exists());
    let tmp = dir.join("a.trace.tmp");
    fs::write(&tmp, b"other").unwrap();
    fs::write(&out, b"keep").unwrap();
    assert_eq!(run(&dir, &["--trace", "a.trace", "--frames", "4"]), 7);
    assert_eq!(fs::read(&tmp).unwrap(), b"other");
    assert_eq!(fs::read(&out).unwrap(), b"keep");
    fs::remove_file(tmp).unwrap();
    fs::create_dir(dir.join("folder")).unwrap();
    assert_eq!(run(&dir, &["--trace", "folder", "--frames", "4"]), 7);
    assert!(!dir.join("folder.tmp").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn both_trace_commands_refuse_to_replace_the_input() {
    let dir = setup("alias");
    let args = ["--trace", "./scene.pmm", "--frames", "4"];
    assert_eq!(run(&dir, &args), 2);
    let result = Command::new(env!("CARGO_BIN_EXE_mds-scene"))
        .current_dir(&dir)
        .args([
            "trace",
            "scene.pmm",
            "--frames",
            "4",
            "--out",
            "./scene.pmm",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(
        fs::read(dir.join("scene.pmm")).unwrap(),
        fs::read(fixture("scene.pmm")).unwrap()
    );
    fs::remove_dir_all(dir).unwrap();
}
