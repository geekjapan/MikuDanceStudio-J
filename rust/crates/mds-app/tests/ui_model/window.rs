//! The panels drawn into an egui pass with no window: they draw in every state, and the key left
//! of Z (egui's `IntlBackslash`) cycles the model combo like Tab.

use super::common::*;
use egui::{Event, Key, Modifiers, RawInput};
use mds_app::editor::Editor;
use mds_app::ui::{bone_panel, model_panel, morph_panel, Ctx};

fn pass(e: &mut Editor, events: Vec<Event>, f: impl Fn(&mut egui::Ui, &mut Ctx)) {
    let mut status = String::new();
    let egui = egui::Context::default();
    let input = RawInput {
        events,
        ..RawInput::default()
    };
    let mut out = egui.run_ui(input, |ui| f(ui, &mut ctx(e, &mut status)));
    out.textures_delta.clear();
}

fn draw_all(e: &mut Editor) {
    pass(e, Vec::new(), |ui, c| {
        model_panel::show(ui, c);
        bone_panel::show(ui, c);
        morph_panel::show(ui, c);
    });
}

#[test]
fn the_panels_draw_in_camera_mode_and_with_models() {
    let mut e = editor();
    draw_all(&mut e);
    load_model(&mut e, "morph4.pmx");
    draw_all(&mut e);
    load_model(&mut e, "chain8_ik.pmx");
    draw_all(&mut e);
    e.apply(mds_doc::Command::SelectCameraMode).unwrap();
    draw_all(&mut e);
    run(&mut e, "ctl:408").unwrap();
    draw_all(&mut e);
}

#[test]
fn the_key_left_of_z_steps_the_combo() {
    let mut e = editor();
    load_model(&mut e, "chain8.pmx");
    load_model(&mut e, "morph4.pmx");
    let key = |shift| {
        vec![Event::Key {
            key: Key::IntlBackslash,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                shift,
                ..Modifiers::default()
            },
        }]
    };
    pass(&mut e, key(false), model_panel::pass);
    assert_eq!(
        model_panel::combo_cursor(&e.doc),
        0,
        "forward from the last model wraps to camera"
    );
    pass(&mut e, key(true), model_panel::pass);
    assert_eq!(model_panel::combo_cursor(&e.doc), 2, "Shift steps back");
}

// tests/input_sequence_test.cpp と同じ一回の入力処理に複数のキーを渡す。
fn press(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn keyboard(e: &mut Editor, events: Vec<Event>) {
    pass(e, events, |ui, c| {
        c.egui = Some(ui.ctx().clone());
        mds_app::ui::keys(ui, c);
        assert!(c.status.is_empty(), "{}", c.status);
    });
}

#[test]
fn ctrl_z_and_enter_register_the_restored_frame_in_either_event_order() {
    use mds_doc::{history::Entry, Command};
    for mods in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        for reverse in [false, true] {
            let mut e = editor();
            load_model(&mut e, "chain8.pmx");
            e.apply(Command::SelectBones(vec![0])).unwrap();
            e.doc.pmm.timeline.current_frame = 99;
            let h = &mut e.doc.edit.models[0].history;
            h.undo[0] = Entry::BoneKeys {
                frame: 47,
                pose: vec![],
                keys: vec![],
            };
            h.undo_dirty = true;
            let mut events = vec![press(Key::Z, mods), press(Key::Enter, mods)];
            if reverse {
                events.reverse();
            }
            keyboard(&mut e, events);
            assert_eq!(e.current_frame(), 47);
            let pool = &e.doc.pmm.models[0].bone_keys;
            assert_eq!(pool.records().len(), 1);
            assert_eq!(pool.records()[0].1.frame, 47);
        }
    }
}

#[test]
fn p_updates_playback_before_enter_checks_if_it_can_register() {
    for reverse in [false, true] {
        let mut e = editor();
        let mut events = vec![
            press(Key::P, Modifiers::NONE),
            press(Key::Enter, Modifiers::NONE),
        ];
        if reverse {
            events.reverse();
        }
        e.doc.pmm.camera.heads_mut()[0].selected = 0;
        keyboard(&mut e, events.clone());
        assert!(e.playing());
        assert_eq!(e.doc.pmm.camera.heads()[0].selected, 0);
        keyboard(&mut e, events);
        assert!(!e.playing());
        assert_eq!(e.doc.pmm.camera.heads()[0].selected, 1);
    }
}

#[test]
fn a_s_d_are_model_shortcuts_and_panel_text_focus_blocks_enter() {
    let mut e = editor();
    keyboard(
        &mut e,
        [Key::A, Key::S, Key::D]
            .map(|k| press(k, Modifiers::NONE))
            .to_vec(),
    );
    assert_ne!(e.doc.pmm.settings.options[0], 0);
    load_model(&mut e, "chain8.pmx");
    e.doc.pmm.timeline.current_frame = 10;
    e.apply(mds_doc::Command::SelectBones(vec![0])).unwrap();
    pass(
        &mut e,
        vec![
            press(Key::F, Modifiers::NONE),
            press(Key::Enter, Modifiers::NONE),
        ],
        |ui, c| {
            ui.text_edit_singleline(&mut String::new()).request_focus();
            assert!(ui.ctx().egui_wants_keyboard_input());
            mds_app::ui::keys(ui, c);
        },
    );
    assert!(e.doc.pmm.models[0].bone_keys.records().is_empty());
}

#[test]
fn rotate_and_select_all_straddle_the_registration() {
    for reverse in [false, true] {
        let mut e = editor();
        load_model(&mut e, "chain8.pmx");
        e.doc.pmm.timeline.current_frame = 17;
        e.apply(mds_doc::Command::SelectBones(vec![0])).unwrap();
        let mut events = [Key::X, Key::Enter, Key::A].map(|key| press(key, Modifiers::NONE));
        if reverse {
            events.reverse();
        }
        keyboard(&mut e, events.into());
        let m = e.doc.selected_model().unwrap();
        assert_eq!(m.bone_keys.records().len(), 1);
        assert_eq!(m.bone_keys.records()[0].1.frame, 17);
        assert!(m.bone_pose.iter().all(|b| b.flags[2] != 0));
        assert_eq!(e.doc.pmm.timeline.edit_mode, 0);
    }
}

#[test]
fn ctrl_v_and_f_paste_and_open_the_second_paste_prompt_in_the_same_pass() {
    use mds_app::ui::edit;
    use mds_doc::{Command, SelectAll};
    for mods in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        for reverse in [false, true] {
            let mut e = editor();
            load_model(&mut e, "chain8.pmx");
            e.apply(Command::SelectAll(SelectAll::Bone)).unwrap();
            e.apply(Command::Copy).unwrap();
            frame(&mut e, 31);
            let mut events = [Key::V, Key::F].map(|key| press(key, mods));
            if reverse {
                events.reverse();
            }
            pass(&mut e, events.into(), |ui, c| {
                c.egui = Some(ui.ctx().clone());
                mds_app::ui::keys(ui, c);
                assert!(c.status.is_empty(), "{}", c.status);
                assert!(edit::current(ui.ctx()).unwrap().message.is_some());
            });
            let m = e.doc.selected_model().unwrap();
            assert_eq!(m.bone_keys.records().len(), m.bone_pose.len());
            assert!(m.bone_keys.records().iter().all(|(_, k)| k.frame == 31));
        }
    }
}

#[test]
fn ctrl_v_precedes_ctrl_c_even_when_copy_arrives_first() {
    use mds_doc::{Command, SelectAll};
    for reverse in [false, true] {
        let mut e = editor();
        load_model(&mut e, "chain8.pmx");
        e.apply(Command::SelectAll(SelectAll::Bone)).unwrap();
        frame(&mut e, 31);
        e.apply(Command::SelectAll(SelectAll::Bone)).unwrap();
        let mut events = [Key::V, Key::C].map(|k| press(k, Modifiers::CTRL));
        if reverse {
            events.reverse();
        }
        keyboard(&mut e, events.into());
        assert!(e
            .doc
            .selected_model()
            .unwrap()
            .bone_keys
            .records()
            .is_empty());
        keyboard(&mut e, vec![press(Key::V, Modifiers::CTRL)]);
        assert_eq!(e.doc.selected_model().unwrap().bone_keys.records().len(), 8);
    }
}

#[test]
fn shift_does_not_block_edit_modes_and_modifiers_do_not_block_select_all() {
    use mds_doc::Command;
    for (key, mode) in [(Key::X, 3), (Key::Z, 4)] {
        let mut e = editor();
        load_model(&mut e, "chain8.pmx");
        e.apply(Command::SelectBones(vec![0])).unwrap();
        frame(&mut e, 17);
        e.apply(Command::SelectBones(vec![0])).unwrap();
        keyboard(
            &mut e,
            vec![
                press(Key::Enter, Modifiers::SHIFT),
                press(key, Modifiers::SHIFT),
            ],
        );
        assert_eq!(e.doc.pmm.timeline.edit_mode, mode);
        assert_eq!(e.doc.selected_model().unwrap().bone_keys.records().len(), 1);
        for mods in [
            Modifiers::CTRL,
            Modifiers::SHIFT,
            Modifiers::COMMAND | Modifiers::SHIFT,
        ] {
            e.apply(Command::SelectBones(vec![0])).unwrap();
            keyboard(&mut e, vec![press(Key::A, mods)]);
            assert!(e
                .doc
                .selected_model()
                .unwrap()
                .bone_pose
                .iter()
                .all(|b| b.flags[2] != 0));
        }
    }
}

#[test]
fn recording_ignores_play_and_paste_keys_without_a_message() {
    use mds_app::ui::{
        dialog::{AviFormat, AviSettings},
        edit,
    };
    let mut e = editor();
    load_model(&mut e, "chain8.pmx");
    e.apply(mds_doc::Command::SelectAll(mds_doc::SelectAll::Bone))
        .unwrap();
    e.apply(mds_doc::Command::Copy).unwrap();
    let path = std::env::temp_dir().join(format!("mds-keys-{}.avi", std::process::id()));
    let settings = AviSettings {
        start_frame: 0,
        end_frame: 3,
        fps: 30.0,
        width: 160,
        height: 90,
        include_wave: false,
        format: AviFormat::UncompressedAvi,
    };
    match e.start_recording(&settings, &path) {
        Err(err) if err == "no wgpu adapter" => {
            eprintln!("SKIP: {err}");
            return;
        }
        result => result.unwrap(),
    }
    for keys in [
        vec![Key::P],
        vec![Key::F],
        vec![Key::P, Key::F],
        vec![Key::F, Key::P],
    ] {
        let events = keys
            .into_iter()
            .map(|k| press(k, Modifiers::NONE))
            .collect();
        pass(&mut e, events, |ui, c| {
            c.egui = Some(ui.ctx().clone());
            *c.status = "recording".into();
            mds_app::ui::keys(ui, c);
            assert_eq!(c.status.as_str(), "recording");
            assert!(c.editor.recording.is_some());
            assert!(c.editor.playback.is_none());
            assert!(edit::current(ui.ctx()).is_none());
        });
    }
    e.stop_recording().unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn paste_prompt_follows_play_and_stop_in_both_key_orders() {
    use mds_app::ui::edit;
    use mds_doc::{Command, SelectAll};
    for playing in [false, true] {
        for reverse in [false, true] {
            for accept in [false, true] {
                let mut e = editor();
                load_model(&mut e, "chain8.pmx");
                e.apply(Command::SelectAll(SelectAll::Bone)).unwrap();
                e.apply(Command::Copy).unwrap();
                assert_eq!(e.doc.edit.model_clipboard.bones.len(), 8);
                frame(&mut e, 31);
                e.apply(Command::SelectBones(vec![1])).unwrap();
                if playing {
                    e.toggle_play(0).unwrap();
                }
                let mut events = [Key::P, Key::F].map(|k| press(k, Modifiers::NONE));
                if reverse {
                    events.reverse();
                }
                pass(&mut e, events.into(), |ui, c| {
                    c.egui = Some(ui.ctx().clone());
                    mds_app::ui::keys(ui, c);
                    assert!(c.status.is_empty(), "{}", c.status);
                    assert_eq!(c.editor.playing(), !playing);
                    assert!(edit::current(ui.ctx()).is_some_and(|v| v.message.is_some()));
                    let before = c.editor.doc.save().unwrap();
                    if accept {
                        edit::submit(c).unwrap();
                    } else {
                        edit::close(ui.ctx());
                        assert!(c.editor.doc.save().unwrap() == before);
                    }
                    assert!(edit::current(ui.ctx()).is_none());
                });
                if accept && !playing {
                    assert!(!e
                        .doc
                        .selected_model()
                        .unwrap()
                        .bone_keys
                        .records()
                        .is_empty());
                }
            }
        }
    }
}
