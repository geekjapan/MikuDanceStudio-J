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

#[test]
fn first_paint_visibility_and_effect_match_the_windows_l2_prefix() {
    use mds_formats::pmm::Pmm;
    use sha2::{Digest, Sha256};
    use std::fs;

    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let tmp = std::env::temp_dir().join(format!("mds-trace-first-paint-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    // Diagnostics resolve relative EMM effects beside the executable.
    let app = Path::new(env!("CARGO_BIN_EXE_mds-app"));
    let staged_app = tmp.join(app.file_name().unwrap());
    fs::copy(app, &staged_app).unwrap();
    for name in ["chain8_ik.pmx", "morph4.pmx", "chain8.pmx", "chain8.pmd"] {
        fs::copy(fixtures.join(name), tmp.join(name)).unwrap();
    }
    fs::copy(
        fixtures.join("l2/first-paint-display.fx"),
        tmp.join("display.fx"),
    )
    .unwrap();

    let sha256 = |data: &[u8]| -> String {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let source = fs::read(fixtures.join("swing600-golden.pmm")).unwrap();
    let windows = fs::read(fixtures.join("l2/swing600-golden-600.trace")).unwrap();
    let first_after_prefix = windows
        .windows(b"\n18 ".len())
        .position(|line| line == b"\n18 ")
        .expect("Windows L2 frame 18");
    let expected = &windows[..=first_after_prefix];
    assert_eq!(
        sha256(expected),
        "9242353f2812eee7646048e133b6406dacbf7b9706b19e2abf5ead044880b823"
    );

    for (group, normalized, input_sha) in [
        (
            "motion",
            false,
            "edc89122d69e902eff513845db4d7b91bce4704bc0ee53f538da74aa36e1ceb0",
        ),
        (
            "normalized",
            true,
            "abd737c512c5f15f8f7e55763068871e63ba9914bda1906d8f1578e4d573e79f",
        ),
    ] {
        let mut pmm = Pmm::read(&source).unwrap();
        if normalized {
            for (index, model) in pmm.models.iter_mut().enumerate() {
                model.selection.combo_index = (index + 1) as u8;
            }
        }
        let model = &mut pmm.models[0];
        model.selection.load_complete = 1;
        model.display_keys.heads_mut()[0].visible = 0;
        let key = model.display_keys.get_mut(1).unwrap();
        key.frame = 2;
        key.visible = 1;
        let input = pmm.write().unwrap();
        assert_eq!(sha256(&input), input_sha, "{group} PMM");

        for (label, effect) in [("fx", true), ("plain", false)] {
            let scene = tmp.join(format!("{group}-{label}.pmm"));
            let output = scene.with_extension("trace");
            fs::write(&scene, &input).unwrap();
            if effect {
                fs::write(
                    scene.with_extension("emm"),
                    concat!(
                        "[Info]\nVersion = 3\n[Object]\n",
                        "Pmd0 = chain8_ik.pmx\nPmd1 = morph4.pmx\nPmd2 = chain8.pmx\nPmd3 = chain8.pmd\n",
                        "[Effect]\nDefault = none\nPmd0 = display.fx\n",
                    ),
                )
                .unwrap();
            }
            let status = Command::new(&staged_app)
                .current_dir(&tmp)
                .arg("--mds-trace")
                .arg(scene.file_name().unwrap())
                .arg(&output)
                .arg("18")
                .status()
                .unwrap();
            assert!(status.success(), "{group}/{label}");
            assert!(
                fs::read(&output).unwrap() == expected,
                "Windows L2 {group}/{label}"
            );
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}
