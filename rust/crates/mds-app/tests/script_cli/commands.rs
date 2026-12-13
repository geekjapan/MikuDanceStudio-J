//! 旧 x64 版と製品の --mds-script で、入力可否と確定した記録を照合する。
use super::{entries, hash, invoke, stage};
use std::fs;
use std::path::Path;
use std::process::Command;

/// 後続の明示保存も実行されたら検出できるよう、既存ファイルを置いておく。
fn check_refused_steps(id: &str, cases: &[(&str, &str)]) {
    let root = std::env::temp_dir().join(format!("mds-script-{id}-{}", std::process::id()));
    let exe = stage(&root, "script3");
    let script = root.join("cmd.txt");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    let saved = out.join("after.pmm");
    fs::write(&saved, b"unchanged").unwrap();
    for (commands, message) in cases {
        fs::write(&script, format!("{commands}\nsave pmm after.pmm\n")).unwrap();
        let result = invoke(&exe, &script, &out);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(1), "{commands}: {stderr}");
        let last = commands.lines().count();
        assert!(
            stderr.lines().any(
                |line| line.starts_with(&format!("mds-script: line {last} ("))
                    && line.ends_with(message)
            ),
            "{commands}: {stderr}"
        );
        assert_eq!(fs::read(&saved).unwrap(), b"unchanged");
        assert_eq!(entries(&out).as_slice(), std::slice::from_ref(&saved));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn timeline_drag_requires_a_visible_selected_key_in_the_start_column() {
    let selected = "frame 10\nregister camera\nselect all camera";
    let folded =
        "load model chain8.pmx\nframe 10\nselect bone センター\nregister bone\nselect all bone";
    check_refused_steps("drag-column", &[
        (&format!("{selected}\ndrag 11 5"), "no selected key at frame 11 in the timeline (the column is empty)"),
        (&format!("{selected}\ndrag 0 1"), "frame 0 is not among the 12 timeline columns from frame 4"),
        (&format!("{folded}\ndrag 16 1"), "frame 16 is not among the 12 timeline columns from frame 4"),
        (&format!("{folded}\ndrag 11 5"), "no selected key at frame 11 in the timeline (the column is empty)"),
        ("load model chain8.pmx\ndrag 0 1", "no selected key at frame 0 in the timeline (cells 0:0/0/-10 1:-10/0/0 2:0/0/-2 3:0/0/-2)"),
        ("drag 11 2.5", "the drag distance is a whole number of frames"),
    ]);
}

#[test]
fn camera_mode_retains_the_slot_but_disables_model_only_actions() {
    let camera = "load model chain8.pmx\nselect camera";
    check_refused_steps(
        "camera-mode",
        &[
            (
                &format!("{camera}\nregister display"),
                "no model is selected (select model)",
            ),
            (
                &format!("{camera}\nregister morph 2"),
                "no model is selected (select model)",
            ),
            (
                &format!("{camera}\nselect all bone"),
                "menu item 217 is disabled",
            ),
            (
                &format!("{camera}\nselect all display"),
                "menu item 218 is disabled",
            ),
            (
                &format!("{camera}\nselect all morph"),
                "menu item 220 is disabled",
            ),
            (
                &format!("{camera}\nselect morph 1 あ"),
                "no model is selected (select model)",
            ),
            (
                &format!("{camera}\nselect bone センター"),
                "no model is selected (select model)",
            ),
            (
                &format!("{camera}\nenglish open"),
                "the English name dialog did not open (camera mode?)",
            ),
            (
                &format!("{camera}\nphysics model open"),
                "the physics model dialog did not open (camera mode?)",
            ),
            (
                &format!("{camera}\ndelete model"),
                "control 437 is disabled",
            ),
            (
                &format!("{camera}\noutside parent open"),
                "control 442 is disabled",
            ),
            ("bias 1 2 3", "menu item 219 is disabled"),
            ("multiply morph 1 0", "menu item 252 is disabled"),
            ("physics frames on", "menu item 275 is disabled"),
            ("paste different", "menu item 250 is disabled"),
        ],
    );
}

#[test]
fn script_diagnostics_identify_the_missing_item_and_dialog() {
    check_refused_steps(
        "diagnostics",
        &[
            (
                "load model chain8.pmx\naccessory parent chain8 センター",
                "combo 475 has no item \"センター\"",
            ),
            ("select model absent", "combo 436 has no item \"absent\""),
            (
                "select accessory absent",
                "combo 471 has no item \"absent\"",
            ),
            (
                "accessory parent absent -",
                "combo 474 has no item \"absent\"",
            ),
            (
                "load model chain8.pmx\nselect bone absent",
                "the selected model has no bone \"absent\"",
            ),
            (
                "load model chain8.pmx\nselect morph 1 absent",
                "combo 509 has no item \"absent\"",
            ),
            ("camera reference 3", "the camera reference is 0, 1, or 2"),
            (
                "dialog click 1",
                "no dialog is open (english open, physics model open)",
            ),
            (
                "physics drag move x none 3",
                "the physics model dialog is not open (physics model open)",
            ),
            ("toon 0 tex.bmp", "the toon slot is 1..10"),
            ("toon 1 tex.bmp", "the handler did not open its dialog"),
            ("stop", "playback is not running (play)"),
            (
                "play 0 300\nplay 1 30",
                "playback is already running (stop)",
            ),
        ],
    );
}

#[test]
fn playback_checks_the_first_edit_or_menu_before_the_handler() {
    let play = "play 0 300";
    let model = "load model chain8.pmx\nplay 0 300";
    check_refused_steps(
        "play-menus",
        &[
            (
                &format!("{play}\nsave pmm mid.pmm"),
                "menu item 208 is disabled",
            ),
            (
                &format!("{play}\nsave vmd mid.vmd"),
                "menu item 210 is disabled",
            ),
            (&format!("{play}\nnew"), "menu item 204 is disabled"),
            (
                &format!("{play}\nload model chain8.pmx"),
                "control 435 is disabled",
            ),
            (&format!("{play}\nselect camera"), "control 436 is disabled"),
            (
                &format!("{play}\nselect all camera"),
                "menu item 237 is disabled",
            ),
            (&format!("{play}\ncopy"), "control 420 is disabled"),
            (
                &format!("{play}\ncamera position 1 2 3"),
                "control 544 is disabled",
            ),
            (
                &format!("{play}\nlight color 1 2 3"),
                "control 461 is disabled",
            ),
            (
                &format!("{play}\nregister camera"),
                "control 452 is disabled",
            ),
            (
                &format!("{play}\nregister light"),
                "control 468 is disabled",
            ),
            (
                &format!("{play}\nregister display"),
                "no model is selected (select model)",
            ),
            (
                &format!("{model}\nregister display"),
                "control 438 is disabled",
            ),
            (
                &format!("{model}\nregister bone"),
                "control 500 is disabled",
            ),
            (
                &format!("{model}\nregister morph 0"),
                "control 525 is disabled",
            ),
            (
                &format!("{model}\nselect all bone"),
                "menu item 217 is disabled",
            ),
        ],
    );
}

#[test]
fn dialog_steps_check_controls_and_the_current_window() {
    let english = "load model lips.pmd\nenglish open";
    let physics = "load model lips.pmd\nphysics model open";
    let order = "load model chain8.pmx\nmodel draw order open";
    check_refused_steps(
        "dialog-controls",
        &[
            (
                &format!("{english}\nselect camera"),
                "control 436 is disabled",
            ),
            (
                &format!("{english}\ndelete model"),
                "the handler asked no question (no model in the combo, or a dialog is open)",
            ),
            (
                &format!("{english}\ndialog click 999"),
                "the dialog has no control 999",
            ),
            (
                &format!("{english}\ndialog select 669 999"),
                "combo 669 has no item 999",
            ),
            (&format!("{physics}\nplay 0 120"), "control 408 is disabled"),
            (
                &format!("{physics}\ndialog click 999"),
                "the dialog has no control 999",
            ),
            (
                &format!("{physics}\ndialog click 730\ndialog click 731"),
                "dialog control 731 is disabled",
            ),
            (
                &format!("{order}\ndialog select 628 9"),
                "list 628 has no item 9",
            ),
            (&format!("{order}\ndialog ok"), "the dialog is still open"),
            (
                &format!("{order}\ndialog click 632\ndialog cancel"),
                "the dialog is closed",
            ),
        ],
    );
}

#[test]
fn script_playback_restores_the_previous_physics_mode() {
    let root = std::env::temp_dir().join(format!("mds-script-restore-{}", std::process::id()));
    let exe = stage(&root, "script");
    let script = root.join("cmd.txt");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(
        &script,
        "play 0 300\nphysics mode 1\nstop\nsave pmm after.pmm\n",
    )
    .unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        hash(&fs::read(out.join("after.pmm")).unwrap()),
        "e507586d349dbaa84a54ef7c48be10eb967a64950d2bd58aa70723bdaa5e421d"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn script_rejects_a_pmx_save_and_reports_the_missing_toon() {
    check_refused_steps(
        "save-pmx-box",
        &[
            (
                "load model chain8.pmx\nsave pmd after.pmd",
                "message box: 拡張モデル保存: PMXモデルは拡張モデル保存できません",
            ),
            (
                "load model chain8.pmx\ntoon 1 toonx.bmp",
                "message box: トゥーンテクスチャ: ﾃｸｽﾁｬﾌｧｲﾙ：toonx.bmpが見つかりません。",
            ),
        ],
    );
}

#[test]
fn paste_different_follows_the_last_clipboard_and_playback_transition() {
    check_refused_steps("paste-other", &[
        ("load model chain8.pmx\nselect all bone\ncopy\nplay 0 120\nstop\npaste different", "menu item 250 is disabled"),
        ("play 0 120\nstop\nselect camera\npaste different", "menu item 250 is disabled"),
        ("load model chain8.pmx\nselect all display\ncopy\nselect camera\nselect model chain8\npaste different", "menu item 250 is disabled"),
    ]);
}

#[test]
fn first_model_dialog_during_playback_advances_the_script_clock() {
    check_refused_steps(
        "dialog-clock",
        &[
            (
                "load model chain8.pmx\nplay 0 300\nenglish open\nstop",
                "playback is not running (play)",
            ),
            (
                "load model lips.pmd\nplay 0 300\nphysics model open\nstop",
                "playback is not running (play)",
            ),
            (
                "load model chain8.pmx\nenglish open\nnew\ndialog ok",
                "no dialog is open (english open, physics model open)",
            ),
        ],
    );
}

#[test]
fn model_dialog_boxes_and_combos_check_the_actual_notification() {
    let physics = "load model lips.pmd\nphysics model open";
    check_refused_steps("model-notification", &[
        ("load model lips.pmd\nenglish open\ndialog click 1", "message box: モデル拡張: 編集結果は'拡張モデル保存'で新しいモデルとして保存して下さい"),
        (&format!("{physics}\ndialog select 707 999"), "combo 707 has no item 999"),
        (&format!("{physics}\ndialog select 708 16"), "combo 708 has no item 16"),
        (&format!("{physics}\ndialog select 741 999"), "combo 741 has no item 999"),
    ]);
}

/// 旧 x64 版の出力全体を照合する。短い名前への変更時に残る NUL 以降も含む。
fn check_script_files(id: &str, before: &str, after: &str, cases: &[(&str, &str, &str)]) {
    let root = std::env::temp_dir().join(format!("mds-script-{id}-{}", std::process::id()));
    let exe = stage(&root, "script3");
    let script = root.join("cmd.txt");
    for (i, (commands, name, expected)) in cases.iter().enumerate() {
        let out = root.join(format!("out-{i}"));
        fs::create_dir(&out).unwrap();
        let commands = format!("{before}{commands}{after}");
        fs::write(&script, &commands).unwrap();
        let result = invoke(&exe, &script, &out);
        assert!(
            result.status.success(),
            "{commands}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            hash(&fs::read(out.join(name)).unwrap()),
            *expected,
            "{commands}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn model_dialog_survives_a_project_load_and_camera_keeps_the_slot() {
    check_script_files("model-window", "", "", &[
        ("load model lips.pmd\nenglish open\nload pmm camera3.pmm\ndialog ok\nsave pmm after.pmm\n", "after.pmm", "5d9e23ea0f95d543f9dfc66f9b314a9f8c95b8b4dab3348bfb9e7e0f2e3f592c"),
        ("load model chain8.pmx\nselect camera\nsave pmd refused gone.pmd\nsave pmm after.pmm\n", "messages.tsv", "440f3788c72ba2817a00a74cc93eb7d60b6cb5ca8d19f2d7e099c12b05c02372"),
    ]);
}

const OPEN_PHYSICS: &str = "load model lips.pmd\nphysics model open\n";
const SAVE_PHYSICS: &str = "\ndialog ok\nsave pmd edited.pmd\nsave pmm after.pmm\n";

#[test]
fn physics_dialog_actions_write_the_legacy_body_and_joint_records() {
    check_script_files(
        "physics-records",
        OPEN_PHYSICS,
        SAVE_PHYSICS,
        &[
            (
                "dialog click 685",
                "edited.pmd",
                "0af0d4b482a2a9e15ada28460415cac89d41cb7bdbf3ae19f4704b8f0c3b5f8d",
            ),
            (
                "dialog click 706",
                "edited.pmd",
                "16f2c6db51f382a03e27a13bec7945afdeae2e4318893e231e6a177d855b2ee2",
            ),
            (
                "dialog click 724\ndialog select 704 3\ndialog click 725",
                "edited.pmd",
                "851a8f22159da9562b9442347963340e8aa81aba34a4325f49341a92c51ed069",
            ),
            (
                "dialog click 725",
                "edited.pmd",
                "ccfcff82785ca9caeee54ac7e2ab1a309494bb1f90a241ba2b65f1d5b4f2bffc",
            ),
            (
                "dialog click 735",
                "edited.pmd",
                "a9a780a03377f32f5cab1fceb5259223519d436dbdf75f1fa42a68dd799dcd78",
            ),
            (
                "dialog click 737",
                "edited.pmd",
                "60a1528af72d1a4f5e57bff2879ca0e653e5e1fee14597bd65cd5f2b1916ef03",
            ),
            (
                "dialog click 738\ndialog select 736 2\ndialog click 739",
                "edited.pmd",
                "bb75a9aaab08eeb54ece2e1fef1938e79e3d347f75566e633f02ea0bb30fc26f",
            ),
            (
                "dialog click 739",
                "edited.pmd",
                "46fc08c51e71abc2018e63fe50f41ea56ef223a0dc169a27afed923486126a61",
            ),
            (
                "dialog select 708 2",
                "edited.pmd",
                "f916604090a8f28d2dc91868a07f4138bb54b30008025f52b5aa1bdf043dedff",
            ),
            (
                "dialog select 741 2",
                "edited.pmd",
                "36b4f7306122b743b33d73250815a8ce6e52e9ab892c14208fd5ed66d00dc110",
            ),
            (
                "dialog select 742 3",
                "edited.pmd",
                "3c9b0104594134babee9bef9e21b376146535c9b1cfd9de8f5e2196f7ecd03ab",
            ),
            (
                "dialog select 743 2",
                "edited.pmd",
                "d5db5758474076eebfeeec7206c7aba90eac978c257b67729655f30a58cb0abd",
            ),
            (
                "dialog edit 719 \"1 3 5\"",
                "edited.pmd",
                "e19064250c090a80fc24d97359769f335f407e7c4ac6b9bd899ddb0ec577091e",
            ),
            (
                "dialog text 718 2\ndialog click 685\ndialog text 705 temp",
                "edited.pmd",
                "5fc6225ae15621a68850c70ef4c248e222261f1813cd2effa859fc9d3f084661",
            ),
        ],
    );
}

#[test]
fn relative_output_path_is_resolved_before_an_out_input_is_reported() {
    let root = std::env::temp_dir().join(format!("mds-script-out-input-{}", std::process::id()));
    let exe = stage(&root, "script");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(
        root.join("cmd.txt"),
        "load pmm out/missing.pmm\nsave pmm after.pmm\n",
    )
    .unwrap();
    let result = super::launch(&exe, Path::new("cmd.txt"), Path::new("Data/../out"), &root);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    let path = stderr
        .trim_end()
        .split_once("input file not found: ")
        .unwrap()
        .1;
    assert!(Path::new(path).ends_with("out/missing.pmm"), "{path}");
    assert!(
        !Path::new(path)
            .components()
            .any(|c| c == std::path::Component::ParentDir),
        "{path}"
    );
    assert!(entries(&out).is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn physics_dialog_reuses_slots_and_preserves_the_clipboard_and_mask() {
    check_script_files("physics-slots", OPEN_PHYSICS, SAVE_PHYSICS, &[
        ("dialog click 724\ndialog cancel\nphysics model open\ndialog select 704 3\ndialog click 725", "edited.pmd", "851a8f22159da9562b9442347963340e8aa81aba34a4325f49341a92c51ed069"),
        ("dialog click 738\ndialog cancel\nphysics model open\ndialog select 736 2\ndialog click 739", "edited.pmd", "bb75a9aaab08eeb54ece2e1fef1938e79e3d347f75566e633f02ea0bb30fc26f"),
        ("dialog select 704 2\ndialog click 706\ndialog click 685\ndialog select 704 2\ndialog edit 718 0.6", "edited.pmd", "e8d629836291467b5a328d877f760958935c565087f111232558250f7fcb8a9a"),
        ("dialog select 704 2\ndialog edit 719 \"1 2 16\"\ndialog click 706\ndialog click 685", "edited.pmd", "fbb376aff640752425ce0c9d9bbe5b17528249ad06b48ab0a491b3d8523d99c0"),
        ("dialog click 706\ndialog click 685\ndialog click 735\ndialog select 741 2", "edited.pmd", "406550ac92a25390c39ca4cd87bed0caa67bb58e14a90c676438aa93710967e7"),
        ("dialog click 737\ndialog click 735", "edited.pmd", "248c7b939551a49cf8944da170071d50445de036ec5b68c8c2e8882b896d6e94"),
        ("dialog click 685\ndialog click 735\ndialog select 741 1\ndialog select 742 2\ndialog select 743 1", "edited.pmd", "4e03318f43b8527227b199118407cff1546011df33a21f758a615cc37f970a2d"),
        ("dialog text 719 \"0 3 17 15 16\"\ndialog select 704 1\ndialog select 707 0\ndialog select 708 15", "edited.pmd", "a52c8fff5a03a0287c1bbdd1d0fc76f929731ce24d4e5000d8e4826da3156f68"),
        ("dialog text 765 100", "edited.pmd", "5b2bb343f0223705169ccd0c3233703ca3f07ca47e1af307366c7e4d84d8401e"),
        ("dialog edit 740 edited\ndialog click 737\ndialog click 735", "edited.pmd", "248c7b939551a49cf8944da170071d50445de036ec5b68c8c2e8882b896d6e94"),
        ("dialog text 765 100", "messages.tsv", "a56fdfbafdfc5fc1cbb239bd51d9484bb36b23d92d1ea5f378acafbaf91d7495"),
    ]);
}

#[test]
fn physics_dialog_warnings_stop_unsolicited_edits_and_dangling_links() {
    let physics = "load model lips.pmd\nphysics model open";
    let message =
        "message box: Joint角度制限: Bulletの仕様上、y軸の角度制限は-90<y<90の間しか設定できません";
    check_refused_steps(
        "physics-warnings",
        &[
            (&format!("{physics}\ndialog edit 765 100"), message),
            (
                &format!("{physics}\ndialog text 764 -90\ndialog click 735"),
                message,
            ),
            // 先頭の剛体がない状態で 735 の初期値 0 を確定すると両端が無効になる。
            (
                &format!("{physics}\ndialog click 706\ndialog click 735\ndialog ok"),
                "a joint has no rigid body",
            ),
        ],
    );
}

#[test]
fn refused_pmd_keeps_inputs_and_leaves_no_scratch_model() {
    let root = std::env::temp_dir().join(format!("mds-script-pmd-input-{}", std::process::id()));
    let exe = stage(&root, "script3");
    let input = root.join("edited.pmd");
    let script = root.join("cmd.txt");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(
        &script,
        "load model lips.pmd\nselect camera\nsave pmd refused edited.pmd\nsave pmm after.pmm\n",
    )
    .unwrap();
    let result = invoke(&exe, &script, &out);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("the handler wrote "));
    assert!(!input.exists());
    assert!(entries(&out).is_empty());

    fs::write(&input, b"previous").unwrap();
    for (save, hint) in [
        ("save pmd", "save under another name"),
        ("save pmd refused", "use another name"),
    ] {
        fs::write(
            &script,
            format!(
                "load model chain8.pmx\nselect camera\n{save} edited.pmd\nsave pmm after.pmm\n"
            ),
        )
        .unwrap();
        let result = invoke(&exe, &script, &out);
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr)
            .trim_end()
            .ends_with(hint));
        assert_eq!(fs::read(&input).unwrap(), b"previous");
        assert!(entries(&out).is_empty());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dialog_diagnostics_keep_padded_control_and_item_numbers() {
    let physics = "load model lips.pmd\nphysics model open";
    check_refused_steps(
        "dialog-spelling",
        &[
            (
                &format!("{physics}\ndialog select 000707 000999"),
                "combo 000707 has no item 000999",
            ),
            (
                &format!("{physics}\ndialog click 0731"),
                "dialog control 0731 is disabled",
            ),
            (
                "load model lips.pmd\nenglish open\ndialog select 0669 0999",
                "combo 0669 has no item 0999",
            ),
            (
                "load model chain8.pmx\nmodel draw order open\ndialog select 0628 001",
                "list 0628 has no item 001",
            ),
            (
                "load model chain8.pmx\noutside parent open\ndialog select 0669 0999",
                "combo 0669 has no item 0999",
            ),
        ],
    );
}

#[test]
fn reloading_the_project_replaces_the_shadow_range_edit() {
    check_script_files(
        "shadow-reload",
        "",
        "",
        &[(
            "shadow range 3000\nload pmm camera3.pmm\nregister shadow\nsave pmm after.pmm\n",
            "after.pmm",
            "3398b5b06f354ef58781aa8da1cb8576cc50410e0ede7da04aa881278ea26d20",
        )],
    );
}

#[test]
fn select_model_uses_the_row_returned_by_the_combo_box() {
    // camera3 の先頭行は chain8、コンボ番号 1 が記録されているのは次の morph4。
    check_script_files(
        "model-combo",
        "",
        "",
        &[(
            "load pmm camera3.pmm\nselect camera\nselect model chain8\nsave pmm after.pmm\n",
            "after.pmm",
            "157c632b9ebb75ad8fbc9c9605127117eb06b7331ddc58159fa11924a2ffd8ef",
        )],
    );
}

#[test]
fn outside_parent_apply_recognizes_the_control_id_on_select() {
    check_script_files("parent-command", "", "", &[
        ("load model chain8.pmx\noutside parent open\ndialog select 630 1\ndialog cancel\nsave pmm after.pmm\n", "after.pmm", "63674b88e32c10cac4e29089f62b748559011a3cef774b956dd617b04154e311"),
    ]);
}

#[test]
fn outside_parent_bakes_the_physics_pose_before_saving() {
    let root = std::env::temp_dir().join(format!("mds-parent-pose-{}", std::process::id()));
    let exe = stage(&root, "script3");
    let script = root.join("cmd.txt");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(
        &script,
        "settle 0
load pmm swing600.pmm
load model lips.pmd
physics mode 2
frame 30
trace pose.trace
pump 5 33
camera reference 2
outside parent open
dialog select 669 1
dialog select 673 2
dialog select 677 6
dialog click 630
dialog click 632
dialog cancel
pump 2 33
save pmm first.pmm
load pmm out/first.pmm
frame 31
save pmm after.pmm
",
    )
    .unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for (file, frame) in [("first.pmm", 30), ("after.pmm", 31)] {
        let pmm = mds_formats::pmm::Pmm::read(&fs::read(out.join(file)).unwrap()).unwrap();
        assert_eq!(pmm.timeline.current_frame, frame);
        let model = pmm.models.last().unwrap();
        assert_eq!(model.selector_pose[1], [30, 0, 0, 6]);
        let bone = &model.bone_pose[0];
        // 旧 Win64 版で物理更新後の髪に取り付けた位置と回転。
        let expected = [
            -0.9898505,
            -4.5013604,
            3.5104027,
            -0.33513668,
            0.010177701,
            -0.04953037,
            0.9408117,
        ];
        for (actual, old) in bone
            .translation
            .into_iter()
            .chain(bone.rotation)
            .zip(expected)
        {
            assert!((actual - old).abs() < 1e-5, "{file}: {bone:?}");
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn shadow_range_input_is_refreshed_by_a_frame_command_even_without_moving() {
    check_script_files(
        "shadow-frame",
        "shadow range 500.173\n",
        "\nregister shadow\nsave pmm after.pmm\n",
        &[
            (
                "frame 0",
                "after.pmm",
                "e91d36b452e1c4452825cd4f340d5c17cb920bef382ddcc32f945637e7f4d513",
            ),
            (
                "step forward",
                "after.pmm",
                "a9f5305eb49cc381ca299abfe4eaaef06baa6922b3bd0a88b4153882afbd3918",
            ),
            (
                "select camera",
                "after.pmm",
                "b7e6bd5ae6671ba50d4376cc1089f822c222acd82a7514fddf8860fff8625577",
            ),
        ],
    );
}

#[test]
fn malformed_inputs_show_the_handler_error_in_the_selected_language() {
    let root = std::env::temp_dir().join(format!("mds-script-malformed-{}", std::process::id()));
    let exe = stage(&root, "script");
    let script = root.join("cmd.txt");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    let saved = out.join("after.pmm");
    fs::write(&saved, b"unchanged").unwrap();
    for (load, name, ja, en) in [
        ("model", "invalid.pmx", "ファイル読込: このファイルはPloygon Movie Maker用モデルファイルではありません", "open file: This file is not for Ploygon Movie Maker !!"),
        ("pmm", "invalid.pmm", "ファイル読込: このファイルはPolygon Movie Maker用ファイルではありません", "open file: This isn't the data for Polygon Movie Maker!"),
        ("wav", "invalid.wav", "WAVE: WAVE(PCM)ファイルではありません", "WAVE: This is not WAVE(PCM) file"),
        ("accessory", "invalid.x", "アクセサリ読込: xファイルが見つかりません", "load accessory: Cannot find xfile!!\n\nIf Japanese font is included in the filename,please rewrite it in English font."),
        ("accessory", r".\invalid.x", "アクセサリ読込: 正しいｘファイルではありません", "load accessory: This is not x_file.\n\nIf Japanese font is included in the filename,please rewrite it in English font."),
        ("accessory", r".\invalid.vac", "アクセサリ読込: 正しいｘファイルではありません", "load accessory: This is not x_file.\n\nIf Japanese font is included in the filename,please rewrite it in English font."),
    ] {
        fs::write(root.join(name.trim_start_matches(".\\")), b"invalid\n").unwrap();
        fs::write(&script, format!("load {load} {name}\nsave pmm after.pmm\n")).unwrap();
        for (language, message) in [(0, ja), (1, en)] {
            fs::write(
                root.join("Data/mmconfig.ini"),
                format!("0 0 2560 1410 0 640 360 250 {language}\n"),
            ).unwrap();
            let result = invoke(&exe, &script, &out);
            let stderr = String::from_utf8_lossy(&result.stderr).replace("\r\n", "\n");
            assert_eq!(result.status.code(), Some(1), "{name}: {stderr}");
            let expected = format!("mds-script: line 1 (load {load}): message box: {message}");
            assert!(stderr.trim_end().ends_with(&expected), "{name}: {stderr}");
            assert_eq!(fs::read(&saved).unwrap(), b"unchanged");
            assert_eq!(entries(&out).as_slice(), std::slice::from_ref(&saved));
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_input_keeps_the_script_spelling_below_the_exe_or_output_directory() {
    let root = std::env::temp_dir().join(format!("mds-script-scriptpath-{}", std::process::id()));
    let exe = stage(&root, "script");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    let script = root.join("cmd.txt");
    for (op, name) in [
        ("load background picture", r".\absent.bmp"),
        ("load background movie", r".\absent.avi"),
        ("load model", "./absent.pmx"),
        ("load pmm", r"out/.\absent.pmm"),
        ("load wav", r"missing\..\absent.wav"),
        ("answer file", "missing/../absent.vpd"),
        ("drop", "out/../absent.vmd"),
    ] {
        fs::write(&script, format!("{op} {name}\nsave pmm after.pmm\n")).unwrap();
        let result = invoke(&exe, &script, &out);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(1), "{name}: {stderr}");
        let path = stderr
            .trim_end()
            .split_once("input file not found: ")
            .unwrap()
            .1;
        assert!(Path::new(path).is_absolute(), "{path}");
        let (dir, suffix) = name
            .strip_prefix("out/")
            .map_or((&root, name), |s| (&out, s));
        let directory = dir.file_name().unwrap().to_str().unwrap();
        let expected = format!("{directory}{}{suffix}", std::path::MAIN_SEPARATOR);
        assert!(path.ends_with(&expected), "{path} != ...{expected}");
        assert!(entries(&out).is_empty());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn model_order_buttons_use_the_command_id_for_both_select_and_click() {
    check_script_files(
        "order-notify",
        "load model chain8.pmx\nload model morph4.pmx\n",
        "\nsave pmm after.pmm\n",
        &[
            (
                "model draw order open\ndialog select 628 1\ndialog select 630 0\ndialog click 632",
                "after.pmm",
                "6ac51b0f4b7be9b8509a5f4c00c0b861585cea7603eb60ab60e0ae7c7813f804",
            ),
            (
                "model calc order open\ndialog select 628 0\ndialog select 631 0\ndialog click 632",
                "after.pmm",
                "00168f8d0760b7772604a6dcfdcabc02caa94490a9c6da7a70ff337d83746834",
            ),
            (
                "model draw order open\ndialog select 628 0\ndialog select 632 0",
                "after.pmm",
                "d5ca4aa17d64addea6c7c40d38b429868b0d1e6eb0d451f440c417012c607bdb",
            ),
            (
                "model draw order open\ndialog select 628 0\ndialog select 2 0",
                "after.pmm",
                "c7ded90decf692105134f81d846d8d68e9290c69a7677377fd3012521a312c88",
            ),
        ],
    );
}

#[test]
fn vac_needs_a_path_and_the_referenced_mesh() {
    check_refused_steps(
        "vac-failure",
        &[(
            "load accessory tri2.vac",
            "message box: アクセサリ読込: xファイルが見つかりません",
        )],
    );
}

#[test]
fn a_model_name_search_does_not_treat_the_camera_label_as_a_model() {
    check_refused_steps(
        "camera-name",
        &[(
            "load model chain8.pmx\nselect model ｶﾒﾗ･照明･ｱｸｾｻﾘ",
            "combo 436 has no item \"ｶﾒﾗ･照明･ｱｸｾｻﾘ\"",
        )],
    );
}

#[test]
fn register_shadow_reads_the_panel_after_playback_model_load_and_paste() {
    check_script_files(
        "shadow-refresh",
        "shadow range 500.173\n",
        "\nregister shadow\nsave pmm after.pmm\n",
        &[
            (
                "play 0 120\nstop",
                "after.pmm",
                "e03b4aeaeb0f750862a5834dd340f6b4c69dc42f2a94b33953562b39e0fef711",
            ),
            (
                "load model chain8.pmx\nselect camera",
                "after.pmm",
                "5f205d89b616667a125d9d5a8ae2985442c75b5a18a7dea08254fb4a7bab8651",
            ),
            (
                "select all shadow\ncopy\npaste",
                "after.pmm",
                "e91d36b452e1c4452825cd4f340d5c17cb920bef382ddcc32f945637e7f4d513",
            ),
        ],
    );
}

#[test]
fn modeless_commands_check_the_notification_only_when_the_handler_does() {
    check_refused_steps(
        "english-select-ok",
        &[(
            "load model lips.pmd\nenglish open\ndialog select 1 0",
            "message box: モデル拡張: 編集結果は'拡張モデル保存'で新しいモデルとして保存して下さい",
        )],
    );
    check_script_files(
        "physics-select",
        OPEN_PHYSICS,
        SAVE_PHYSICS,
        &[
            (
                "dialog select 685 0",
                "edited.pmd",
                "0af0d4b482a2a9e15ada28460415cac89d41cb7bdbf3ae19f4704b8f0c3b5f8d",
            ),
            (
                "dialog select 706 0",
                "edited.pmd",
                "16f2c6db51f382a03e27a13bec7945afdeae2e4318893e231e6a177d855b2ee2",
            ),
        ],
    );
}

#[test]
fn english_combo_matches_the_camera_entry_case_insensitively() {
    let root = std::env::temp_dir().join(format!("mds-script-camera-entry-{}", std::process::id()));
    let exe = stage(&root, "script");
    let script = root.join("cmd.txt");
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(
        root.join("Data/mmconfig.ini"),
        b"0 0 2560 1410 0 640 360 250 1\n",
    )
    .unwrap();
    fs::write(
        &script,
        "load model chain8.pmx\nselect model CAMERA/LIGHT/ACCESSORY\nsave pmm after.pmm\n",
    )
    .unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        hash(&fs::read(out.join("after.pmm")).unwrap()),
        "275b1634154d5ae13f219e205385a85df803e1ba8c366126cbb39e6ea1e714e9"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn script_request_resolves_parent_components_before_checking_files() {
    let root = std::env::temp_dir().join(format!("mds-script-path-{}", std::process::id()));
    let out = root.join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(root.join("cmd.txt"), "# test\n").unwrap();
    // 存在しない中間ディレクトリも GetFullPathNameW は字句的に取り除く。
    let result = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .current_dir(&root)
        .args(["--mds-script", "missing/../cmd.txt", "missing/../out/"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read(out.join("manifest.tsv")).unwrap(),
        b"step\tfile\tsha256\n"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn empty_tool_arguments_are_rejected_before_accessing_files() {
    for args in [
        &["--mds-script", "", "out"][..],
        &["--mds-script", "missing.txt", ""],
        &["--mds-mesh-dump", "missing.pmm", "out", "a.x", ""],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_mds-app"))
            .args(args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success());
        assert!(
            stderr.contains(&format!("usage: mds-app {}", args[0])),
            "{stderr}"
        );
    }
}
