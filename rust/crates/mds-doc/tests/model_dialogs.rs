//! 旧版のモデル設定画面をスクリプトで操作するときの状態遷移を確認する。
use mds_doc::script::Runner;

fn step(r: &mut Runner, command: &str) -> Result<(), String> {
    r.step(command, &mut |name| {
        let fixtures =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        std::fs::read(fixtures.join(name)).ok()
    })
    .map(|_| ())
}

fn commands(r: &mut Runner, lines: &[&str]) {
    for line in lines {
        step(r, line).unwrap_or_else(|error| panic!("{line}: {error}"));
    }
}

#[test]
fn without_a_selected_model_neither_window_opens() {
    let mut r = Runner::new();
    for command in ["english open", "physics model open"] {
        assert!(step(&mut r, command).is_err());
        assert!(!r.model_dialog_open());
        assert!(r.doc.edit.physics_scratch.is_none());
    }
}

#[test]
fn entering_a_name_commits_immediately_and_reopening_keeps_uncommitted_text() {
    let mut r = Runner::new();
    commands(
        &mut r,
        &[
            "load model chain8.pmd",
            "english open",
            "dialog click 667",
            "dialog edit 667 Enter",
            "dialog text 667 Pending",
            "english open",
        ],
    );
    assert_eq!(r.doc.pmm.models[0].name_en.text, "Enter");
    assert!(step(&mut r, "dialog click 999").is_err());
    commands(&mut r, &["dialog cancel"]);
    assert_eq!(r.doc.pmm.models[0].name_en.text, "Pending");
    assert!(!r.model_dialog_open());
}

#[test]
fn two_modeless_windows_allow_saving_but_dialog_commands_are_ambiguous() {
    for pair in [
        ["english open", "physics model open"],
        ["physics model open", "english open"],
    ] {
        let mut r = Runner::new();
        commands(
            &mut r,
            &["load model chain8.pmd", pair[0], pair[1], "save pmm ok.pmm"],
        );
        assert!(!r.modal());
        assert!(!r.out["ok.pmm"].is_empty());
        assert!(r.doc.edit.physics_scratch.is_some());
        assert!(step(&mut r, "dialog cancel").unwrap_err().contains("both"));
        assert!(step(&mut r, "dialog text 667 X")
            .unwrap_err()
            .contains("both"));
    }
}

#[test]
fn invalid_physics_selection_does_not_collect_edits_or_close_the_window() {
    let mut r = Runner::new();
    commands(
        &mut r,
        &[
            "load model chain8.pmd",
            "physics model open",
            "dialog edit 718 4.75",
            "physics model open",
            "dialog text 718 8.25",
        ],
    );
    assert!(step(&mut r, "dialog select 704 99").is_err());
    assert_eq!(r.doc.edit.physics_scratch.as_ref().unwrap().0[0].mass, 4.75);
    commands(&mut r, &["dialog click 801"]);
    assert_eq!(r.doc.edit.physics_scratch.as_ref().unwrap().0[0].mass, 8.25);
    assert!(step(&mut r, "dialog select 736 99").is_err());
    commands(&mut r, &["dialog cancel"]);
    assert!(r.doc.edit.physics_scratch.is_none());
    assert!(!r.model_dialog_open());
}
