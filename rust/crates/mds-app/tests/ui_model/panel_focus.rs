//! 描画したパネルの入力欄にフォーカスを与え、次のパスでキーを送る。
use super::common::*;
use egui::accesskit::{Action, ActionRequest, Node, NodeId, TreeId};
use egui::{Event, Key, Modifiers, RawInput, Role};
use mds_app::editor::Editor;
use mds_app::ui::{self, accessory_panel, edit, morph_panel};
use mds_doc::{Command, GlobalTrack, SelectAll};
use mds_formats::pmx::Pmx;

struct Panel {
    name: &'static str,
    egui: egui::Context,
    editor: Editor,
}

impl Panel {
    fn new(name: &'static str) -> Self {
        Self::scene(
            name,
            matches!(
                name,
                "light-panel" | "shadow-panel" | "accessory-panel" | "camera-panel"
            ),
        )
    }

    fn scene(name: &'static str, camera: bool) -> Self {
        let mut e = editor();
        let mut status = String::new();
        match name {
            "morph-panel" => {
                // 通常の fixture にない列も含め、4 列すべてで編集できる状態にする。
                let bytes = std::fs::read(fixtures().join("morph4.pmx")).unwrap();
                let mut pmx = Pmx::read(&bytes).unwrap();
                for (m, panel) in pmx.morphs.iter_mut().zip(1..=4) {
                    m.panel = panel;
                }
                e.apply(Command::LoadModel {
                    path: "morph4.pmx".into(),
                    data: pmx.write().unwrap(),
                })
                .unwrap();
                e.doc.pmm.settings.options[5] = 1;
                for lane in 0..4 {
                    let morph = morph_panel::lane_morphs(&e.doc, lane)[0].0;
                    morph_panel::pick(&mut ctx(&mut e, &mut status), lane, morph).unwrap();
                }
            }
            _ if !camera => load_model(&mut e, "chain8.pmx"),
            _ => {
                accessory_panel::load_file(
                    &mut ctx(&mut e, &mut status),
                    r".\tri.x",
                    &fixtures().join("script/inputs/tri.x"),
                )
                .unwrap();
                let slot = e.doc.pmm.accessories[0].slot;
                frame(&mut e, 10);
                e.apply(Command::RegisterGlobalKeys(vec![GlobalTrack::Accessory(
                    slot,
                )]))
                .unwrap();
            }
        }
        if e.doc.pmm.settings.options[0] == 0 {
            e.apply(Command::SelectAll(SelectAll::Bone)).unwrap();
            e.apply(Command::Copy).unwrap();
            frame(&mut e, 31);
            e.apply(Command::SelectBones(vec![0])).unwrap();
        } else {
            e.apply(Command::Copy).unwrap();
            frame(&mut e, 31);
        }
        let egui = egui::Context::default();
        egui.enable_accesskit();
        let mut panel = Self {
            name,
            egui,
            editor: e,
        };
        panel.draw(vec![]);
        panel
    }

    fn draw(&mut self, events: Vec<Event>) -> Vec<(NodeId, Node)> {
        let area = ui::AREAS.iter().find(|a| a.name == self.name).unwrap();
        let mut status = String::new();
        let mut raw = RawInput {
            events,
            ..RawInput::default()
        };
        raw.viewports.get_mut(&raw.viewport_id).unwrap().focused = Some(true);
        ui::split_tab_input(&self.egui, &mut raw);
        let mut out = self.egui.run_ui(raw, |ui| {
            let mut c = ctx(&mut self.editor, &mut status);
            c.egui = Some(ui.ctx().clone());
            ui::keys(ui, &mut c);
            (area.show)(ui, &mut c);
        });
        out.textures_delta.clear();
        assert!(status.is_empty(), "{} {status}", self.name);
        let mut nodes = out.platform_output.accesskit_update.unwrap().nodes;
        nodes.sort_by_key(|(_, n)| {
            n.bounds()
                .map(|b| (b.y0.round() as i32, b.x0.round() as i32))
        });
        nodes
    }

    fn fields(&mut self) -> Vec<NodeId> {
        self.draw(vec![])
            .into_iter()
            .filter(|(_, n)| {
                matches!(n.role(), Role::SpinButton | Role::TextInput)
                    || n.label() == Some("拡大縮小")
            })
            .map(|(id, n)| {
                assert!(!n.is_disabled(), "{} {n:?}", self.name);
                id
            })
            .collect()
    }

    fn focused(&self) -> Option<NodeId> {
        self.egui
            .memory(|m| m.focused().map(|id| id.accesskit_id()))
    }

    fn focus(&mut self, target_node: NodeId) {
        self.draw(vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Focus,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })]);
        assert_eq!(self.focused(), Some(target_node), "{}", self.name);
    }

    fn tab(&mut self, shift: bool) {
        let modifiers = if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::NONE
        };
        let mut release = press(Key::Tab, modifiers);
        if let Event::Key { pressed, .. } = &mut release {
            *pressed = false;
        }
        self.draw(vec![press(Key::Tab, modifiers), release]);
    }

    fn registered(&self) -> bool {
        let doc = &self.editor.doc;
        if doc.pmm.settings.options[0] == 0 {
            !doc.pmm.models[0].bone_keys.records().is_empty()
        } else {
            !doc.pmm.camera.records().is_empty()
        }
    }
}

// input_sequence_test.cpp の 15 項目。照明等はカメラモードで F と Enter の
// 正の対照も実行し、非表示やコピー領域が空の場合の見かけ上の成功を除く。
#[test]
fn focused_controls_keep_paste_and_register_out_of_the_scene() {
    for (name, indices) in [
        ("play", &[0, 1][..]),          // 409, 410
        ("timeline", &[0, 2, 3, 4]),    // 417, 425, 426, 424
        ("light-panel", &[0, 5]),       // 461, 466
        ("accessory-panel", &[0, 7]),   // 478, 485
        ("morph-panel", &[0, 1, 2, 3]), // 506, 511, 516, 521
        ("shadow-panel", &[0]),         // 561
    ] {
        for index in indices.iter().copied().map(Some).chain([None]) {
            let mut p = Panel::new(name);
            if let Some(i) = index {
                let fields = p.fields();
                p.focus(fields[i]);
            }
            assert!(!p.registered());
            p.draw(vec![
                press(Key::F, Modifiers::NONE),
                press(Key::Enter, Modifiers::NONE),
            ]);
            assert_eq!(
                edit::current(&p.egui).is_some(),
                index.is_none(),
                "F {name} {index:?}"
            );
            assert_eq!(p.registered(), index.is_none(), "Enter {name} {index:?}");
        }
    }
}

// PumpPanelFocusChain は描画順でなくコントロール番号順で循環する。
// カメラは位置 XYZ、回転 XYZ の順で、距離欄はカメラモードだけにある。
#[test]
fn tab_and_shift_tab_stay_in_the_edit_group() {
    for (name, camera, order) in [
        ("play", false, &[0, 1][..]),
        ("timeline", false, &[2, 3]),
        ("light-panel", true, &[0, 1, 2, 3, 4, 5]),
        ("accessory-panel", true, &[0, 1, 2, 3, 4, 5, 6, 7]),
        ("camera-panel", false, &[0, 2, 4, 1, 3, 5]),
        ("camera-panel", true, &[1, 3, 5, 2, 4, 6, 7]),
    ] {
        let mut p = Panel::scene(name, camera);
        let fields = p.fields();
        for (i, &field) in order.iter().enumerate() {
            for shift in [false, true] {
                p.focus(fields[field]);
                p.tab(shift);
                let next = if shift { i + order.len() - 1 } else { i + 1 } % order.len();
                assert_eq!(
                    p.focused(),
                    Some(fields[order[next]]),
                    "{name} camera={camera} i={i} shift={shift}"
                );
            }
        }
    }
}

#[test]
fn tab_selects_the_whole_value_and_commits_on_exit() {
    let mut p = Panel::new("light-panel");
    let fields = p.fields();
    p.focus(fields[5]);
    p.tab(false);
    p.draw(vec![Event::Text("17".to_owned())]);
    p.tab(false);
    let nodes = p.draw(vec![]);
    let value = nodes
        .iter()
        .find(|(id, _)| *id == fields[0])
        .unwrap()
        .1
        .value()
        .unwrap();
    assert_eq!(value.trim(), "17");
}

#[test]
fn tab_enters_the_edit_groups_from_buttons_and_combos() {
    for shift in [false, true] {
        let mut play = Panel::new("play");
        let fields = play.fields();
        let button = play
            .draw(vec![])
            .into_iter()
            .find(|(_, n)| n.role() == Role::Button)
            .unwrap()
            .0;
        play.focus(button);
        play.tab(shift);
        assert_eq!(play.focused(), Some(fields[0]), "408");

        for camera in [false, true] {
            let mut timeline = Panel::scene("timeline", camera);
            let nodes = timeline.draw(vec![]);
            let by_name = |label| {
                nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(label))
                    .unwrap()
                    .0
            };
            let start = nodes
                .iter()
                .filter(|(_, n)| n.role() == Role::SpinButton)
                .nth(2)
                .unwrap()
                .0;
            timeline.focus(by_name("範囲選択"));
            timeline.tab(shift);
            if !camera {
                assert_eq!(timeline.focused(), Some(by_name("拡大縮小")), "415");
                timeline.tab(shift);
            }
            assert_eq!(timeline.focused(), Some(start), "425");
        }

        let mut bone = Panel::scene("bone-panel", true);
        let combos = bone
            .draw(vec![])
            .into_iter()
            .filter(|(_, n)| n.role() == Role::ComboBox)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        bone.focus(combos[0]);
        bone.tab(shift);
        assert_eq!(bone.focused(), Some(combos[1]), "449");
        bone.tab(shift);
        assert_eq!(bone.focused(), Some(combos[0]), "450");

        let mut acc = Panel::new("accessory-panel");
        let fields = acc.fields();
        let combos = acc
            .draw(vec![])
            .into_iter()
            .filter(|(_, n)| n.role() == Role::ComboBox)
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        acc.focus(combos[1]);
        acc.tab(shift);
        assert_eq!(acc.focused(), Some(combos[2]), "474");
        acc.tab(shift);
        assert_eq!(acc.focused(), Some(fields[0]), "475");
    }
}

#[test]
fn tab_keeps_a_typed_frame_beyond_the_slider_range() {
    let mut p = Panel::new("timeline");
    let current = p.fields()[0];
    for (number, reverse) in [(100_000, false), (9_999_999, true)] {
        p.focus(current);
        p.tab(false);
        p.draw(vec![Event::Text(number.to_string())]);
        p.tab(reverse);
        p.draw(vec![]);
        assert_eq!(p.focused(), Some(current));
        assert_eq!(p.editor.current_frame(), number);
    }
}

#[test]
fn tab_does_not_leave_frame_morph_or_shadow_edits() {
    for (name, count) in [("timeline", 2), ("morph-panel", 4), ("shadow-panel", 1)] {
        let mut p = Panel::new(name);
        let fields = p.fields();
        for &field in &fields[..count] {
            for shift in [false, true] {
                p.focus(field);
                p.tab(shift);
                assert_eq!(p.focused(), Some(field), "{name} shift={shift}");
            }
        }
    }
}

#[test]
fn tab_from_opacity_commits_the_clamped_value_and_returns_to_position() {
    let mut p = Panel::new("accessory-panel");
    p.editor
        .apply(Command::AccessoryEdit {
            field: 7,
            value: 0.5,
        })
        .unwrap();
    let fields = p.fields();
    p.focus(fields[7]);
    p.draw(vec![Event::Text("12.50".to_owned())]);
    p.tab(false);
    assert_eq!(p.focused(), Some(fields[0]));
    let nodes = p.draw(vec![]);
    let value = nodes
        .iter()
        .find(|(id, _)| *id == fields[7])
        .unwrap()
        .1
        .value()
        .unwrap();
    assert_eq!(value, "1.00");
    assert_eq!(
        p.editor.doc.pmm.accessories[0].state.opacity_visible >> 1,
        0
    );
}

#[test]
fn holding_tab_advances_once() {
    let mut p = Panel::new("play");
    let fields = p.fields();
    p.focus(fields[0]);
    p.draw(vec![press(Key::Tab, Modifiers::NONE)]);
    assert_eq!(p.focused(), Some(fields[1]));
    p.draw(vec![press(Key::Tab, Modifiers::NONE)]);
    assert_eq!(p.focused(), Some(fields[1]));
}

#[test]
fn rapid_text_and_tabs_stay_in_their_fields() {
    let mut p = Panel::new("play");
    let fields = p.fields();
    p.focus(fields[1]);
    p.tab(false);
    let mut events = Vec::new();
    for (text, modifiers) in [("15", Modifiers::NONE), ("158", Modifiers::SHIFT)] {
        events.extend(text.chars().map(|c| Event::Text(c.to_string())));
        let tab = press(Key::Tab, modifiers);
        let mut release = tab.clone();
        if let Event::Key { pressed, .. } = &mut release {
            *pressed = false;
        }
        events.extend([tab, release]);
    }
    p.draw(events);
    for _ in 0..4 {
        p.draw(vec![]);
    }
    assert_eq!(p.editor.options.start_frame, 15);
    assert_eq!(p.editor.options.stop_frame, 158);
    assert_eq!(p.focused(), Some(fields[0]));
}

#[test]
fn queued_edit_precedes_new_input_and_expires_on_focus_loss() {
    let ctx = egui::Context::default();
    let mut raw = RawInput {
        events: vec![press(Key::Tab, Modifiers::NONE), Event::Paste("12".into())],
        ..RawInput::default()
    };
    ui::split_tab_input(&ctx, &mut raw);
    assert_eq!(raw.events, vec![press(Key::Tab, Modifiers::NONE)]);
    raw.events = vec![
        Event::Text("3".into()),
        press(Key::Tab, Modifiers::SHIFT),
        Event::Text("4".into()),
    ];
    ui::split_tab_input(&ctx, &mut raw);
    assert_eq!(
        raw.events,
        vec![Event::Paste("12".into()), Event::Text("3".into())]
    );
    raw.events.clear();
    raw.focused = false;
    ui::split_tab_input(&ctx, &mut raw);
    assert!(raw.events.is_empty());
    raw.focused = true;
    ui::split_tab_input(&ctx, &mut raw);
    assert!(raw.events.is_empty());
}

#[test]
fn losing_and_regaining_focus_in_one_batch_discards_the_pending_paste() {
    let mut p = Panel::new("play");
    let fields = p.fields();
    p.focus(fields[0]);
    let tab = press(Key::Tab, Modifiers::NONE);
    let mut release = tab.clone();
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    p.draw(vec![tab, release, Event::Paste("88".into())]);
    p.draw(vec![
        Event::WindowFocused(false),
        Event::WindowFocused(true),
        Event::Text("37".into()),
    ]);
    p.tab(false);
    assert_eq!(p.editor.options.stop_frame, 37);
}
