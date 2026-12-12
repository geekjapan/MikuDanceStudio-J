//! Win32 のメッセージ列に対応する入力を、ウィンドウのイベント処理順で与える。
use super::{fixtures, Rig};
use egui::accesskit::{Action, ActionData, ActionRequest, Node, NodeId, TreeId};
use egui::{Event, Key, Modifiers, RawInput, Role};
use mds_app::editor::Editor;
use mds_app::ui::{self, dialog, edit, help, model_panel, timeline, view};
use mds_doc::{Command, Document};

fn draw(rig: &mut Rig, events: Vec<Event>) -> Vec<(NodeId, Node)> {
    let egui = rig.egui.clone();
    egui.enable_accesskit();
    let mut input = RawInput {
        events,
        ..Default::default()
    };
    input.viewports.get_mut(&input.viewport_id).unwrap().focused = Some(true);
    let mut out = egui.run_ui(input, |ui| {
        rig.with(|c| {
            edit::pass(ui, c);
            view::pass(ui, c);
            timeline::pass(ui, c);
            model_panel::pass(ui, c);
            ui::keys(ui, c);
            dialog::show(ui, c);
        })
    });
    out.textures_delta.clear();
    assert!(rig.status.is_empty(), "{}", rig.status);
    let mut nodes = out.platform_output.accesskit_update.unwrap().nodes;
    nodes.sort_by_key(|(_, n)| {
        n.bounds()
            .map(|r| (r.y0.round() as i32, r.x0.round() as i32))
    });
    nodes
}

fn key_event(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn press(rig: &mut Rig, key: Key) {
    let mut release = key_event(key, Modifiers::NONE);
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    draw(rig, vec![key_event(key, Modifiers::NONE), release]);
}

fn request(target_node: NodeId, action: Action, data: Option<ActionData>) -> Event {
    Event::AccessKitActionRequest(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node,
        data,
    })
}

// option_dialog_test.cpp の TestGravity。方向欄の Enter からスライダーへ、
// 続いてスライダーから文字列へ、実際に両方向の変化を読む。
#[test]
fn gravity_edits_and_sliders_update_the_same_axis() {
    for axis in 0..3 {
        let mut rig = Rig::new(Editor::new(Document::startup(), None).unwrap());
        rig.editor.doc.pmm.physics.gravity_direction = [0.; 3];
        rig.run("dlg:IDD_GRAVITY").unwrap();
        draw(&mut rig, vec![]);
        let nodes = draw(&mut rig, vec![]);
        let ids = |role| {
            nodes
                .iter()
                .filter(|(_, n)| n.role() == role && !n.is_disabled())
                .map(|(id, _)| *id)
                .collect::<Vec<_>>()
        };
        let fields = ids(Role::TextInput);
        let sliders = ids(Role::Slider);
        assert_eq!((fields.len(), sliders.len()), (4, 3));
        let field = fields[axis + 1];
        draw(&mut rig, vec![request(field, Action::Focus, None)]);
        assert_eq!(
            rig.egui.memory(|m| m.focused().map(|id| id.accesskit_id())),
            Some(field)
        );
        draw(
            &mut rig,
            vec![
                key_event(Key::A, Modifiers::CTRL | Modifiers::COMMAND),
                Event::Text("0.25".into()),
            ],
        );
        press(&mut rig, Key::Enter);
        let nodes = draw(&mut rig, vec![]);
        let mut expected = [0.; 3];
        expected[axis] = 0.25;
        assert_eq!(rig.editor.doc.pmm.physics.gravity_direction, expected);
        for (i, id) in sliders.iter().enumerate() {
            let slider = &nodes.iter().find(|(n, _)| n == id).unwrap().1;
            assert_eq!(slider.numeric_value(), Some(f64::from(expected[i]) * 100.));
        }
        draw(
            &mut rig,
            vec![request(
                sliders[axis],
                Action::SetValue,
                Some(ActionData::NumericValue(-50.)),
            )],
        );
        expected[axis] = -0.5;
        let nodes = draw(&mut rig, vec![]);
        let edit = &nodes.iter().find(|(id, _)| *id == field).unwrap().1;
        assert_eq!(edit.value(), Some("-0.50"));
        assert_eq!(rig.editor.doc.pmm.physics.gravity_direction, expected);
        assert_eq!(rig.shown(), Some("IDD_GRAVITY"));
    }
}

fn order_scene() -> Rig {
    let mut e = Editor::new(Document::startup(), None).unwrap();
    for name in ["chain8.pmx", "morph4.pmx"] {
        e.apply(Command::LoadModel {
            path: name.into(),
            data: std::fs::read(fixtures().join(name)).unwrap(),
        })
        .unwrap();
    }
    e.apply(Command::SelectCameraMode).unwrap();
    for (i, m) in e.doc.pmm.models.iter_mut().enumerate() {
        m.slot = [7, 99][i];
        m.selection.combo_index = [1, 2][i];
        m.display_order = [1, 0][i];
        m.name.text = ["first-jp", "second-jp"][i].into();
        m.name_en.text = ["first-en", "second-en"][i].into();
    }
    Rig::new(e)
}

// TestModelOrder のスロット 7 と 99。描画順はコンボのラベルを使い、
// 計算順だけが言語に応じてモデルの日本語名と英語名を切り替える。
#[test]
fn order_lists_follow_the_combo_or_the_language_and_keep_distinct_indices() {
    for english in [false, true] {
        for calc in [false, true] {
            let mut rig = order_scene();
            help::set_english(&rig.egui, english);
            let rows = if calc {
                if english {
                    ["second-en", "first-en"].map(str::to_string)
                } else {
                    ["second-jp", "first-jp"].map(str::to_string)
                }
            } else {
                [1, 2].map(|i| model_panel::combo_text(&rig.editor.doc, i))
            };
            let id = if calc {
                "dlg:IDD_MODEL_CALCULATE_ORDER"
            } else {
                "dlg:IDD_MODEL_DRAW_ORDER"
            };
            rig.run(id).unwrap();
            assert_eq!(rig.with(|c| dialog::list_rows(c)), rows);
            rig.with(|c| {
                dialog::select_row(c, 1).unwrap();
                for up in [true, false, true] {
                    dialog::move_selected(c, up).unwrap();
                }
                assert_eq!(dialog::list_rows(c), [rows[1].clone(), rows[0].clone()]);
            });
            rig.ok().unwrap();
            let orders = |rig: &Rig| {
                rig.editor
                    .doc
                    .pmm
                    .models
                    .iter()
                    .map(|m| (m.slot, m.selection.combo_index, m.display_order))
                    .collect::<Vec<_>>()
            };
            let applied = orders(&rig);
            assert_eq!(
                applied,
                if calc {
                    [(7, 1, 0), (99, 2, 1)]
                } else {
                    [(7, 2, 1), (99, 1, 0)]
                }
            );
            rig.run(id).unwrap();
            rig.with(|c| {
                dialog::select_row(c, 1).unwrap();
                dialog::move_selected(c, true).unwrap();
            });
            rig.cancel();
            assert_eq!(orders(&rig), applied);
            assert_eq!(rig.shown(), None);
        }
    }
}

fn accessories() -> Rig {
    let mut rig = order_scene();
    for name in ["a", "b"] {
        rig.editor
            .apply(Command::LoadAccessory {
                path: format!("C:\\acc\\{name}.x"),
                data: std::fs::read(fixtures().join("accessory/cube.x")).unwrap(),
            })
            .unwrap();
    }
    let p = &mut rig.editor.doc.pmm;
    p.accessories[0].slot = 254;
    p.accessories[1].slot = 7;
    p.selected_accessory_slot = 254;
    rig
}

// dialog_order_arrays_test.cpp の配列を同時に保持するケース。
// 画面のボタンではなく二つのアクションを直接呼んで両方の作業領域を作る。
#[test]
fn closing_an_order_workspace_preserves_the_other_draft_and_reopens_from_the_document() {
    let mut rig = accessories();
    rig.run("dlg:IDD_MODEL_DRAW_ORDER").unwrap();
    rig.with(|c| {
        dialog::select_row(c, 1).unwrap();
        dialog::move_selected(c, true).unwrap();
    });
    let models = rig.with(|c| dialog::list_rows(c));
    rig.run("dlg:IDD_ACCESSORY_ORDER").unwrap();
    rig.with(|c| {
        dialog::select_row(c, 1).unwrap();
        dialog::move_selected(c, true).unwrap();
    });
    for (i, name) in ["first row", "second row"].into_iter().enumerate() {
        rig.with(|c| dialog::select_row(c, i)).unwrap();
        rig.type_into(0, name);
        rig.with(dialog::rename_selected).unwrap();
    }
    assert_eq!(rig.editor.doc.pmm.accessories[0].slot, 254);
    rig.ok().unwrap();
    let p = &rig.editor.doc.pmm;
    assert_eq!(p.selected_accessory_slot, 7);
    assert_eq!(
        p.accessories
            .iter()
            .map(|a| (a.slot, a.order, a.name.text.as_str()))
            .collect::<Vec<_>>(),
        [(7, 0, "first row"), (254, 1, "second row")]
    );
    assert_eq!(rig.shown(), Some("IDD_MODEL_DRAW_ORDER"));
    assert_eq!(rig.with(|c| dialog::list_rows(c)), models);
    rig.cancel();
    rig.run("dlg:IDD_ACCESSORY_ORDER").unwrap();
    assert_eq!(
        rig.with(|c| dialog::list_rows(c)),
        ["first row", "second row"]
    );
    rig.with(|c| {
        dialog::select_row(c, 1).unwrap();
        dialog::move_selected(c, true).unwrap();
    });
    rig.run("dlg:IDD_MODEL_DRAW_ORDER").unwrap();
    assert_eq!(
        rig.with(|c| dialog::list_rows(c)),
        ["first-jp", "second-jp"]
    );
    rig.cancel();
    assert_eq!(
        rig.with(|c| dialog::list_rows(c)),
        ["second row", "first row"]
    );
    rig.cancel();
    assert_eq!(rig.shown(), None);
}

#[test]
fn enter_in_model_order_lists_is_not_ok_or_a_frame_command() {
    for name in ["IDD_MODEL_DRAW_ORDER", "IDD_MODEL_CALCULATE_ORDER"] {
        let mut rig = order_scene();
        rig.editor.seek(17).unwrap();
        rig.run(&format!("dlg:{name}")).unwrap();
        draw(&mut rig, vec![]);
        press(&mut rig, Key::Enter);
        assert_eq!(rig.shown(), Some(name));
        assert!(rig.editor.doc.pmm.camera.records().is_empty());
        press(&mut rig, Key::ArrowRight);
        assert_eq!(rig.editor.current_frame(), 17);
        press(&mut rig, Key::Escape);
        assert_eq!(rig.shown(), None);
    }
}

#[test]
fn accessory_default_button_renames_only_outside_the_count_box() {
    for english in [false, true] {
        let mut rig = accessories();
        help::set_english(&rig.egui, english);
        rig.run("dlg:IDD_ACCESSORY_ORDER").unwrap();
        rig.with(|c| dialog::select_row(c, 1)).unwrap();
        draw(&mut rig, vec![]);
        let fields = draw(&mut rig, vec![])
            .into_iter()
            .filter(|(_, n)| n.role() == Role::TextInput)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        assert_eq!(fields.len(), 2);
        for (id, text) in fields.into_iter().zip(["new-name", "do-not-change"]) {
            draw(&mut rig, vec![request(id, Action::Focus, None)]);
            assert_eq!(
                rig.egui.memory(|m| m.focused().map(|id| id.accesskit_id())),
                Some(id)
            );
            rig.type_into(0, text);
            press(&mut rig, Key::Enter);
            assert_eq!(rig.shown(), Some("IDD_ACCESSORY_ORDER"));
            assert_eq!(rig.with(|c| dialog::list_rows(c)), ["a.x", "new-name"]);
        }
        rig.cancel();
        rig.run("dlg:IDD_ACCESSORY_ORDER").unwrap();
        assert_eq!(rig.with(|c| dialog::list_rows(c)), ["a.x", "b.x"]);
    }
}

#[test]
fn modal_keys_do_not_reach_the_timeline_fullscreen_or_save() {
    let dir = std::env::temp_dir().join(format!("mds-modal-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("scratch.pmm");
    std::fs::write(&file, b"unchanged").unwrap();
    let mut rig = Rig::new(Editor::new(Document::startup(), Some(file.clone())).unwrap());
    rig.editor.seek(31).unwrap();
    rig.run("key:Alt+Enter").unwrap();
    rig.fill("dlg:IDD_SCREEN_SIZE", &["640", "360"]);
    draw(&mut rig, vec![key_event(Key::S, Modifiers::CTRL)]);
    let bytes = std::fs::read(&file).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert!(bytes == b"unchanged");
    press(&mut rig, Key::Escape);
    assert_eq!(rig.shown(), None);
    assert!(view::options(&rig.egui, &rig.editor).fullscreen);
    rig.fill("dlg:IDD_SCREEN_SIZE", &["640", "360"]);
    press(&mut rig, Key::Enter);
    assert_eq!(rig.shown(), None);
    assert_eq!(rig.editor.doc.pmm.settings.render_width, 640);
    assert!(rig.editor.doc.pmm.camera.records().is_empty());
}

fn model_scene() -> Rig {
    let mut e = Editor::new(Document::startup(), None).unwrap();
    e.apply(Command::LoadModel {
        path: "chain8.pmx".into(),
        data: std::fs::read(fixtures().join("chain8.pmx")).unwrap(),
    })
    .unwrap();
    Rig::new(e)
}

#[test]
fn tab_and_the_key_left_of_z_leave_the_english_name_editor_on_its_model() {
    for key in [Key::Tab, Key::IntlBackslash] {
        let mut rig = model_scene();
        rig.run("dlg:IDD_ENGLISH_NAMES").unwrap();
        press(&mut rig, key);
        assert_eq!(model_panel::combo_cursor(&rig.editor.doc), 1, "{key:?}");
        assert_eq!(rig.shown(), Some("IDD_ENGLISH_NAMES"));
    }
}

#[test]
fn paste_confirmation_takes_enter_or_escape_without_registering_a_bone() {
    fn start() -> Rig {
        let mut rig = model_scene();
        rig.editor
            .apply(Command::SelectAll(mds_doc::SelectAll::Bone))
            .unwrap();
        rig.editor.apply(Command::Copy).unwrap();
        rig.editor.seek(31).unwrap();
        rig.editor.apply(Command::SelectBones(vec![0])).unwrap();
        press(&mut rig, Key::F);
        assert!(edit::current(&rig.egui).is_some());
        rig
    }
    for key in [Key::Enter, Key::Escape] {
        let mut expected = start();
        let mut rig = start();
        if key == Key::Enter {
            expected.with(edit::submit).unwrap();
        }
        press(&mut rig, key);
        assert!(edit::current(&rig.egui).is_none());
        assert!(rig.saved() == expected.saved(), "{key:?}");
    }
}

#[test]
fn modal_focus_does_not_move_to_a_background_button() {
    let mut rig = order_scene();
    rig.run("dlg:IDD_MODEL_DRAW_ORDER").unwrap();
    let egui = rig.egui.clone();
    for event in [None, None, Some(Key::Tab), Some(Key::Enter)] {
        let input = RawInput {
            events: event
                .into_iter()
                .map(|k| key_event(k, Modifiers::NONE))
                .collect(),
            ..Default::default()
        };
        egui.run_ui(input, |ui| {
            rig.with(|c| {
                ui::keys(ui, c);
                let background = ui.button("背後のボタン");
                dialog::show(ui, c);
                assert!(
                    !background.has_focus() && !background.clicked(),
                    "{event:?}"
                );
            })
        })
        .textures_delta
        .clear();
    }
}

#[test]
fn closing_a_modal_restores_the_modeless_dialog_without_forwarding_escape() {
    let mut rig = model_scene();
    rig.run("dlg:IDD_ENGLISH_NAMES").unwrap();
    rig.type_into(0, "new model");
    rig.run("dlg:IDD_SCREEN_SIZE").unwrap();
    press(&mut rig, Key::Escape);
    assert_eq!(rig.shown(), Some("IDD_ENGLISH_NAMES"));
    assert_eq!(rig.field(0), "new model");
    rig.run("dlg:IDD_GRAVITY").unwrap();
    rig.egui.memory_mut(|m| m.stop_text_input());
    press(&mut rig, Key::IntlBackslash);
    assert_eq!(model_panel::combo_cursor(&rig.editor.doc), 1);
    rig.cancel();
    assert_eq!(rig.shown(), Some("IDD_ENGLISH_NAMES"));
    rig.cancel();
    assert_eq!(rig.shown(), None);
}

#[test]
fn enter_on_order_buttons_moves_the_selected_row_without_renaming() {
    let mut rig = accessories();
    help::set_english(&rig.egui, true);
    rig.run("dlg:IDD_ACCESSORY_ORDER").unwrap();
    rig.with(|c| dialog::select_row(c, 1)).unwrap();
    draw(&mut rig, vec![]);
    for (label, rows) in [("up", ["b.x", "a.x"]), ("down", ["a.x", "b.x"])] {
        let nodes = draw(&mut rig, vec![]);
        let id = nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap()
            .0;
        draw(&mut rig, vec![request(id, Action::Focus, None)]);
        assert_eq!(
            rig.egui.memory(|m| m.focused().map(|id| id.accesskit_id())),
            Some(id)
        );
        rig.type_into(0, "do-not-change");
        press(&mut rig, Key::Enter);
        assert_eq!(rig.with(|c| dialog::list_rows(c)), rows);
        assert_eq!(rig.shown(), Some("IDD_ACCESSORY_ORDER"));
    }
}

#[test]
fn ground_shadow_edit_keeps_the_slider_and_the_projected_material_separate() {
    let bytes = std::fs::read(fixtures().join("golden2/groundshadow.pmm")).unwrap();
    let open = |bytes: &[u8]| {
        let doc = mds_app::file::load(bytes, &fixtures()).unwrap();
        Editor::new(doc, Some(fixtures().join("groundshadow.pmm"))).unwrap()
    };
    let mut rig = Rig::new(open(&bytes));
    let original = rig.saved();
    rig.run("dlg:IDD_GROUND_SHADOW_COLOR").unwrap();
    let value = |r: &Rig| view::options(&r.egui, &r.editor).ground_shadow_gray;
    assert_eq!(value(&rig), 0.0);
    draw(&mut rig, vec![]);
    let nodes = draw(&mut rig, vec![]);
    let id = |role| nodes.iter().find(|(_, n)| n.role() == role).unwrap().0;
    let slider = id(Role::Slider);
    let field = id(Role::TextInput);
    for position in [0, 1, 29, 50, 100, 199, 200] {
        draw(
            &mut rig,
            vec![request(
                slider,
                Action::SetValue,
                Some(ActionData::NumericValue(f64::from(position))),
            )],
        );
        let nodes = draw(&mut rig, vec![]);
        let edit = &nodes.iter().find(|(id, _)| *id == field).unwrap().1;
        let expected = f64::from(position) / 100.0;
        assert_eq!(edit.value().unwrap(), format!("{expected:.2}"));
        assert_eq!(value(&rig), expected as f32);
        assert!(rig.saved() == original);
    }
    for (text, expected) in [
        ("1.2345678", 1.23456),
        ("-0.25", -0.25),
        ("  .75x", 0.75),
        ("1e-2", 0.01),
        ("abc", 0.0),
        ("2.5", 2.5),
    ] {
        let previous = value(&rig);
        draw(&mut rig, vec![request(field, Action::Focus, None)]);
        draw(
            &mut rig,
            vec![
                key_event(Key::A, Modifiers::CTRL | Modifiers::COMMAND),
                Event::Text(text.into()),
            ],
        );
        assert_eq!(value(&rig), previous);
        press(&mut rig, Key::Enter);
        assert_eq!(value(&rig), expected, "{text}");
        rig.run("menu:248").unwrap();
        let nodes = draw(&mut rig, vec![]);
        let bar = &nodes.iter().find(|(id, _)| *id == slider).unwrap().1;
        assert_eq!(bar.numeric_value(), Some(200.0));
        assert!(rig.saved() == original);
    }
    draw(&mut rig, vec![request(field, Action::Focus, None)]);
    draw(&mut rig, vec![Event::Text("9".into())]);
    draw(&mut rig, vec![request(slider, Action::Focus, None)]);
    assert_eq!(value(&rig), 2.5);
    assert!(!rig.editor.modified);
    let Some(gpu) = mds_render::Gpu::new().unwrap() else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let pixels = |e: &Editor| {
        e.with_stage([320, 180], &[[0., 0.]], |frame, stage| {
            assert_eq!(
                stage.ground_shadow.unwrap().ambient,
                e.doc.pmm.physics.projected_shadow_ambient
            );
            mds_render::render_frame_with(&gpu, frame, stage)
        })
        .unwrap()
        .unwrap()
    };
    let before = pixels(&open(&bytes));
    assert!(before == pixels(&rig.editor));
    assert!(before == pixels(&open(&rig.saved())));
    assert_eq!(rig.editor.doc.pmm.physics.projected_shadow_ambient, 0.5);
    rig.editor.doc.pmm.physics.projected_shadow_ambient = 2.0;
    assert!(before != pixels(&open(&rig.saved())));
}
