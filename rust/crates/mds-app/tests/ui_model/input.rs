//! 旧版と同様に、アプリが受け取った入力だけを再生する。
use super::common::*;
use egui::{Event, Key, Modifiers, RawInput};
use mds_app::editor::Editor;
use mds_app::ui::{self, edit, model_panel, timeline};
use mds_doc::Command;

fn input(main: bool, active: bool, events: Vec<Event>) -> RawInput {
    let mut raw = RawInput {
        focused: main,
        events,
        ..RawInput::default()
    };
    raw.viewports.get_mut(&raw.viewport_id).unwrap().focused = Some(active);
    raw
}

fn dispatch(editor: &mut Editor, input: RawInput, editing: bool) -> egui::Context {
    let egui = egui::Context::default();
    let mut status = String::new();
    egui.run_ui(input, |ui| {
        if editing {
            ui.text_edit_singleline(&mut String::new()).request_focus();
        }
        let mut c = ctx(editor, &mut status);
        c.egui = Some(egui.clone());
        timeline::pass(ui, &mut c);
        model_panel::pass(ui, &mut c);
        ui::keys(ui, &mut c);
    })
    .textures_delta
    .clear();
    egui
}

// tests/background_hotkeys_test.cpp の 2 × 3 × 2 × 2 × 2 通り。
#[test]
fn background_shortcuts_use_focus_and_panel_state_even_when_minimized() {
    let mut e = editor();
    load_model(&mut e, "chain8.pmx");
    e.apply(Command::SetBonePose {
        bone: 1,
        translation: [0., 1., 0.],
        rotation: [0., 0., 0., 1.],
    })
    .unwrap();
    for minimized in [false, true] {
        for key in [Key::D, Key::A, Key::S] {
            for main in [false, true] {
                for active in [false, true] {
                    for editing in [false, true] {
                        e.apply(Command::SelectBones(vec![0])).unwrap();
                        let mut raw = input(main, active, vec![press(key, Modifiers::NONE)]);
                        raw.viewports.get_mut(&raw.viewport_id).unwrap().minimized =
                            Some(minimized);
                        let egui = dispatch(&mut e, raw, editing);
                        let expected = (main || active) && !editing;
                        let selected = selected_bones(&e);
                        let case = format!(
                            "{key:?} min={minimized} main={main} active={active} edit={editing}"
                        );
                        let want = match (key, expected) {
                            (Key::S, true) => vec![1],
                            (Key::A, true) => (0..8).collect(),
                            _ => vec![0],
                        };
                        assert_eq!(selected, want, "{case}");
                        assert_eq!(
                            edit::current(&egui).is_some(),
                            expected && key == Key::D,
                            "{case}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn save_keeps_the_edit_focus_exception_but_needs_an_active_window() {
    let dir = std::env::temp_dir().join(format!("mds-key-save-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut e = editor_in(dir.clone());
    let file = dir.join("scratch.pmm");
    for (main, active) in [(false, false), (false, true), (true, false)] {
        std::fs::write(&file, b"keep").unwrap();
        let raw = input(main, active, vec![press(Key::S, Modifiers::CTRL)]);
        dispatch(&mut e, raw, true);
        let expected = if main || active {
            e.doc.save().unwrap()
        } else {
            b"keep".to_vec()
        };
        assert!(
            std::fs::read(&file).unwrap() == expected,
            "main={main} active={active}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn navigation_requires_a_focused_window() {
    for (main, active) in [(false, false), (true, false), (false, true)] {
        for key in [Key::Tab, Key::IntlBackslash, Key::ArrowRight] {
            let mut e = editor();
            load_model(&mut e, "chain8.pmx");
            dispatch(
                &mut e,
                input(main, active, vec![press(key, Modifiers::NONE)]),
                false,
            );
            if key == Key::ArrowRight {
                assert_eq!(e.current_frame(), u32::from(main || active));
            } else {
                assert_eq!(
                    model_panel::combo_cursor(&e.doc),
                    if main || active { 0 } else { 1 }
                );
            }
        }
    }
}

#[test]
fn insert_needs_main_focus_but_fullscreen_needs_the_viewport() {
    use mds_app::ui::view;
    for (main, active) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut e = editor();
        load_model(&mut e, "chain8.pmx");
        frame(&mut e, 8);
        e.apply(Command::SelectBones(vec![0])).unwrap();
        run(&mut e, "key:Enter@model-mode").unwrap();
        frame(&mut e, 2);
        let raw = input(
            main,
            active,
            vec![
                press(Key::I, Modifiers::NONE),
                press(Key::Enter, Modifiers::ALT),
            ],
        );
        let egui = dispatch(&mut e, raw, false);
        let pool = e.doc.pmm.models[0].bone_keys.records();
        assert_eq!(pool[0].1.frame, if main { 9 } else { 8 });
        assert_eq!(view::options(&egui, &e).fullscreen, active);
    }
}
