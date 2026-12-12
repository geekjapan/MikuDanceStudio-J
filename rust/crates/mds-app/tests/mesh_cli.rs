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
