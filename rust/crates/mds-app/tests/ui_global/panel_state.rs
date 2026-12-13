use crate::support::{run, saved};
use mds_app::editor::Editor;
use mds_doc::Document;

// UiPanel と kOptFlagRadios、command_frame_register.cpp の順。options[0] は操作モード。
const BUTTONS: [[&str; 2]; 6] = [
    ["ctl:453", "ctl:454"],
    ["ctl:469", "ctl:470"],
    ["ctl:488", "ctl:489"],
    ["ctl:502", "ctl:503"],
    ["ctl:528", "ctl:529"],
    ["ctl:566", "ctl:567"],
];

#[test]
fn panel_buttons_round_trip_through_pmm() {
    let mut editor = Editor::empty();
    let mut failures = Vec::new();
    for (index, buttons) in BUTTONS.iter().enumerate() {
        for (value, id) in buttons.iter().enumerate() {
            let mut expected = editor.doc.pmm.settings.options;
            expected[index + 1] = 1 - value as u8;
            editor.doc.pmm.settings.options = expected;
            expected[index + 1] = value as u8;
            let result = run(&mut editor, id);
            let loaded = Document::load(&saved(&editor), |_| None).unwrap();
            let actual = loaded.pmm.settings.options;
            if result.is_err() || actual != expected || editor.modified {
                failures.push(format!("{id} {result:?} {actual:?}, expected {expected:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn side_headers_follow_the_loaded_project_in_the_same_window() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    use mds_app::ui::AREAS;

    let egui = egui::Context::default();
    egui.enable_accesskit();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("panel-state-{}.pmm", std::process::id()));
    for (index, buttons) in BUTTONS.iter().enumerate() {
        let area = AREAS
            .iter()
            .find(|a| (a.actions)().iter().any(|b| b.id == buttons[0]))
            .unwrap();
        let mut editor = Editor::empty();
        editor.doc.pmm.settings.options[0] = u8::from(!matches!(index, 3 | 4));
        let draw = |editor: &mut Editor, events| {
            let mut out = egui.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let (_, status) = crate::support::with_ctx(editor, |ctx| {
                        ctx.egui = Some(ui.ctx().clone());
                        area.show_side(ui, ctx);
                    });
                    assert!(status.is_empty(), "{status}");
                },
            );
            out.textures_delta.clear();
            out.platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .into_iter()
                .find(|(_, node)| node.role() == egui::Role::DisclosureTriangle)
                .unwrap()
        };
        for open in [true, false] {
            let (target_node, header) = draw(&mut editor, vec![]);
            assert_eq!(header.is_expanded(), Some(open), "{}", area.name);
            draw(
                &mut editor,
                vec![egui::Event::AccessKitActionRequest(ActionRequest {
                    action: Action::Click,
                    target_tree: TreeId::ROOT,
                    target_node,
                    data: None,
                })],
            );
            editor.mme.switches.auto_save = false;
            editor.save_as(&path).unwrap();
            editor = Editor::open(&path).unwrap();
            assert_eq!(
                editor.doc.pmm.settings.options[index + 1],
                u8::from(!open),
                "{}",
                area.name
            );
        }
        assert_eq!(
            draw(&mut editor, vec![]).1.is_expanded(),
            Some(true),
            "{}",
            area.name
        );
    }
    std::fs::remove_file(path).unwrap();
}
