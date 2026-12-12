//! Run the product entry point against the captured Windows mesh reports.
use std::path::{Path, PathBuf};
use std::process::Command;

fn command(scene: &Path, out: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mds-app"));
    cmd.arg("--mds-mesh-dump").arg(scene).arg(out);
    cmd
}

#[test]
fn validates_all_paths_before_replacing_any_report() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let scene = fixtures.join("swing600.pmm");
    let acc = fixtures.join("accessory");
    let out = std::env::temp_dir().join(format!("mds-mesh-cli-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let target = out.join("cube.x.txt");
    std::fs::write(&target, "old").unwrap();
    let cube = acc.join("cube.x");
    for bad in [acc.join("missing.x"), acc.clone(), PathBuf::new()] {
        assert!(!command(&scene, &out)
            .arg(&cube)
            .arg(bad)
            .status()
            .unwrap()
            .success());
    }
    assert!(!command(&scene, &out).status().unwrap().success());
    assert!(!command(&scene, &out.join("missing"))
        .arg(&cube)
        .status()
        .unwrap()
        .success());
    let invalid = out.join("invalid.PMM");
    std::fs::write(&invalid, "broken").unwrap();
    assert!(!command(&invalid, &out)
        .arg(&cube)
        .status()
        .unwrap()
        .success());
    std::fs::remove_file(invalid).unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"old");
    let expected: Vec<_> = std::fs::read_dir(acc.join("dump"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .collect();
    assert_eq!(expected.len(), 30);
    let mut cmd = command(&scene, &out);
    for file in &expected {
        cmd.arg(acc.join(file.file_stem().unwrap()));
    }
    assert!(cmd.status().unwrap().success());
    for file in &expected {
        let written = std::fs::read(out.join(file.file_name().unwrap())).unwrap();
        assert!(
            written == std::fs::read(file).unwrap(),
            "{}",
            file.display()
        );
    }
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), expected.len());
    std::fs::remove_dir_all(out).unwrap();
}

#[test]
fn a_missing_project_model_preserves_the_existing_mesh_report() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let out = std::env::temp_dir().join(format!("mds-mesh-cli-model-{}", std::process::id()));
    std::fs::create_dir(&out).unwrap();
    for name in ["swing600.pmm", "chain8.pmd", "chain8.pmx", "morph4.pmx"] {
        std::fs::copy(fixtures.join(name), out.join(name)).unwrap();
    }
    let scene = out.join("swing600.pmm");
    let cube = fixtures.join("accessory/cube.x");
    let target = out.join("cube.x.txt");
    std::fs::write(&target, b"old\n").unwrap();
    let run = || command(&scene, &out).arg(&cube).output().unwrap();
    let missing = run();
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("chain8_ik.pmx"));
    assert_eq!(std::fs::read(&target).unwrap(), b"old\n");

    std::fs::copy(fixtures.join("chain8_ik.pmx"), out.join("chain8_ik.pmx")).unwrap();
    let complete = run();
    assert!(complete.status.success(), "{complete:?}");
    assert_eq!(
        std::fs::read(&target).unwrap(),
        std::fs::read(fixtures.join("accessory/dump/cube.x.txt")).unwrap()
    );
    std::fs::remove_dir_all(out).unwrap();
}

#[test]
fn a_project_effect_dialog_prevents_the_mesh_dump() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let out = std::env::temp_dir().join(format!("mds-mesh-cli-fx-{}", std::process::id()));
    std::fs::create_dir(&out).unwrap();
    let scene = out.join("post.pmm");
    std::fs::copy(root.join("mmegold/post.pmm"), &scene).unwrap();
    for name in ["chain8.pmx", "morph4.pmx"] {
        std::fs::copy(root.join(name), out.join(name)).unwrap();
    }
    let map = std::fs::read_to_string(root.join("mmegold/post.emm")).unwrap();
    let emm = scene.with_extension("emm");
    let target = out.join("cube.x.txt");
    std::fs::write(&target, b"old\n").unwrap();
    let run = || {
        command(&scene, &out)
            .arg(root.join("accessory/cube.x"))
            .output()
            .unwrap()
    };
    for bad in [
        "not an effect map\n".to_owned(),
        map.replace(r"$(mmegold)\post.fx", ""),
        map.replace("Version = 3", "Version = 25"),
        map.replace(r"$(mmegold)\post.fx", "missing.fx"),
    ] {
        std::fs::write(&emm, bad).unwrap();
        let failed = run();
        assert_eq!(failed.status.code(), Some(1), "{failed:?}");
        assert_eq!(std::fs::read(&target).unwrap(), b"old\n");
    }
    std::fs::write(&emm, map.replace(r"$(mmegold)\post.fx", "none")).unwrap();
    let valid = run();
    assert!(valid.status.success(), "{valid:?}");
    assert_eq!(
        std::fs::read(&target).unwrap(),
        std::fs::read(root.join("accessory/dump/cube.x.txt")).unwrap()
    );
    std::fs::remove_dir_all(out).unwrap();
}
