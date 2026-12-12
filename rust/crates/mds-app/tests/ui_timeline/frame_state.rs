//! 旧版のフレーム編集・前後のボタンと Ctrl+Z / Ctrl+X の区別。
use super::rig::Rig;
use mds_doc::Command;

fn model() -> Rig {
    // 3 行目までで chain8.pmx を読み込み、編集履歴は空。
    Rig::replay("bones", 3)
}

fn controls(r: &mut Rig) -> [bool; 4] {
    let ctx = r.ctx();
    ["ctl:400", "ctl:401", "key:Ctrl+Z", "key:Ctrl+X"].map(|id| ctx.enabled(id))
}

#[test]
fn empty_history_enables_only_the_undo_button() {
    let mut r = model();
    assert_eq!(controls(&mut r), [false; 4]);
    r.editor.seek(20).unwrap();
    let saved = r.save();
    assert_eq!(controls(&mut r), [true, false, false, false]);
    assert!(r.run("key:Ctrl+Z").is_err());
    r.run("ctl:400").unwrap();
    assert_eq!(r.save(), saved);
    assert_eq!(controls(&mut r), [false, true, false, true]);
    r.run("ctl:401").unwrap();
    assert_eq!(r.save(), saved);
    assert_eq!(controls(&mut r), [true, false, true, false]);
    r.run("ctl:400").unwrap();
    assert!(!r.ctx().enabled("ctl:400"));
}

#[test]
fn redo_button_follows_selection_but_the_shortcut_follows_history() {
    for reselect in [false, true] {
        let mut r = model();
        register(&mut r, 24);
        r.run("ctl:400").unwrap();
        r.run("ctl:419").unwrap();
        assert_eq!(controls(&mut r), [true, false, false, true]);
        assert!(r.run("ctl:401").is_err());
        if reselect {
            r.editor.apply(Command::SelectCameraMode).unwrap();
            assert_eq!(controls(&mut r), [false; 4]);
            r.editor.apply(Command::SelectModel(0)).unwrap();
            assert_eq!(controls(&mut r), [false, true, false, true]);
            r.run("ctl:401").unwrap();
        } else {
            r.run("key:Ctrl+X").unwrap();
        }
        assert_eq!(r.editor.current_frame(), 24);
        assert_eq!(controls(&mut r), [true, false, true, false]);
    }
}

#[test]
fn step_remembers_the_departure_but_frame_edit_remembers_the_target() {
    for (op, to, restored) in [("ctl:418", 4, 5), ("ctl:419", 6, 5), ("ctl:417", 6, 6)] {
        let mut r = model();
        r.editor.seek(5).unwrap();
        r.editor.apply(Command::SelectBones(vec![1])).unwrap();
        r.editor
            .apply(Command::SetBonePose {
                bone: 1,
                translation: [2.0, 3.0, 4.0],
                rotation: [0.0, 0.0, 0.0, 1.0],
            })
            .unwrap();
        if op == "ctl:417" {
            r.editor.seek(to).unwrap();
        } else {
            r.run(op).unwrap();
        }
        assert_eq!(r.editor.current_frame(), to);
        r.run("ctl:400").unwrap();
        assert_eq!(r.editor.current_frame(), restored, "{op}");
        assert_eq!(
            r.editor.doc.pmm.models[0].bone_pose[1].translation,
            [2.0, 3.0, 4.0]
        );
        r.run("ctl:401").unwrap();
        assert_eq!(r.editor.current_frame(), restored);
    }
}

#[test]
fn zero_still_clears_selection_and_99999_can_be_stepped_past() {
    let mut r = model();
    r.editor.apply(Command::SelectBones(vec![1])).unwrap();
    r.run("ctl:418").unwrap();
    assert_eq!(r.editor.current_frame(), 0);
    assert_eq!(r.editor.doc.pmm.models[0].bone_pose[1].flags[2], 0);
    assert_eq!(controls(&mut r), [true, false, false, false]);
    for last in [99_999, 9_999_999] {
        r.editor.seek(last).unwrap();
        r.run("ctl:419").unwrap();
        assert_eq!(r.editor.current_frame(), last + 1);
        r.run("ctl:555").unwrap();
        super::draw(&mut r);
        assert_eq!(r.editor.current_frame(), last + 1);
        assert_eq!(r.panel().goto, last + 1);
        r.run("ctl:418").unwrap();
        assert_eq!(r.editor.current_frame(), last);
    }
}

#[test]
fn camera_follow_does_not_force_the_undo_button() {
    let mut r = model();
    r.editor.apply(Command::SetFollowCamera(true)).unwrap();
    r.editor.seek(20).unwrap();
    assert_eq!(controls(&mut r), [false; 4]);
    r.editor.apply(Command::SetFollowCamera(false)).unwrap();
    r.editor.apply(Command::ClickFrame(5)).unwrap();
    assert_eq!(controls(&mut r), [true, false, false, false]);
    r.editor.apply(Command::SelectModel(0)).unwrap();
    assert_eq!(controls(&mut r), [false; 4]);
}

fn register(r: &mut Rig, frame: u32) {
    r.editor.seek(frame).unwrap();
    r.editor.apply(Command::SelectBones(vec![1])).unwrap();
    r.editor.apply(Command::RegisterBoneKeys).unwrap();
}

#[test]
fn full_ring_can_still_be_undone_by_button_after_a_step() {
    let mut r = model();
    for frame in 1..=30 {
        register(&mut r, frame);
    }
    for _ in 0..30 {
        r.run("ctl:400").unwrap();
    }
    assert_eq!(r.editor.current_frame(), 1);
    assert_eq!(controls(&mut r), [false, true, false, true]);
    r.run("ctl:419").unwrap();
    assert_eq!(controls(&mut r), [true, false, false, true]);
    // 全枠が埋まっていれば、ボタンを押しても次の枠は空にならない。
    // 旧版は 400 を有効のままにし、undoDirty は立て直さない。
    for frame in [30, 29] {
        r.run("ctl:400").unwrap();
        assert_eq!(r.editor.current_frame(), frame);
        assert_eq!(controls(&mut r), [true, true, false, true]);
    }
}

fn ctrl(r: &mut Rig, key: egui::Key) {
    let modifiers = egui::Modifiers::COMMAND;
    let input = egui::RawInput {
        events: [true, false]
            .map(|pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            })
            .into(),
        ..Default::default()
    };
    r.egui
        .clone()
        .run_ui(input, |ui| mds_app::ui::keys(ui, &mut r.ctx()))
        .drop_without_applying_deltas();
}

#[test]
fn ctrl_x_keeps_redo_button_disabled_even_with_more_history() {
    let mut r = model();
    for frame in [12, 24] {
        register(&mut r, frame);
    }
    r.run("ctl:400").unwrap();
    r.run("ctl:400").unwrap();
    r.run("ctl:419").unwrap();
    ctrl(&mut r, egui::Key::Z);
    assert!(r.status.is_empty());
    assert_eq!(controls(&mut r), [true, false, false, true]);
    ctrl(&mut r, egui::Key::X);
    assert_eq!(r.editor.current_frame(), 12);
    assert_eq!(controls(&mut r), [true, false, true, true]);
    ctrl(&mut r, egui::Key::X);
    assert_eq!(r.editor.current_frame(), 24);
    assert_eq!(controls(&mut r), [true, false, true, false]);
}

#[test]
fn steps_set_or_clear_pending_physics_reset_like_refresh_timeline() {
    let mut r = model();
    let doc = &mut r.editor.doc;
    for mode in [0, 1, 2, 3] {
        for forward in [false, true] {
            for pending in [false, true] {
                doc.pmm.physics.playback_mode = mode;
                doc.edit.physics_reset_pending = pending;
                doc.apply(Command::StepFrame { forward }).unwrap();
                assert_eq!(
                    doc.edit.physics_reset_pending,
                    mode == 3 || !forward && pending
                );
            }
        }
    }
}

#[test]
fn follow_preserves_buttons_when_an_unregistered_pose_is_snapshotted() {
    let mut r = model();
    r.editor.apply(Command::SetFollowCamera(true)).unwrap();
    // 未登録姿勢を持つ PMM を開いた直後と同じく履歴は空。
    r.editor.doc.pmm.models[0].bone_pose[1].flags[1] = 1;
    r.editor.apply(Command::SelectBones(vec![1])).unwrap();
    r.run("ctl:419").unwrap();
    // SnapshotPoseBeforeFrameChange は履歴を進める。追従中の
    // RefreshFrameContext は 400/401 の表示を変更せずに戻る。
    assert_eq!(controls(&mut r), [false, false, true, false]);
    ctrl(&mut r, egui::Key::Z);
    assert_eq!(r.editor.current_frame(), 0);
}
