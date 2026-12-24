//! Button 437 (delete model) through the action table: `script3/deletemodel.txt` with its
//! `delete model` lines pressed on the editor, every saved PMM equal to the C++ output.

use crate::common::{ctx, editor, fixtures, load_model, run};
use egui::accesskit::{Action, ActionRequest, NodeId, TreeId};
use egui::{Event, RawInput};
use mds_app::ui::{accessory_panel, AREAS};
use mds_doc::script::Runner;

fn read_input(path: &str) -> Option<Vec<u8>> {
    let name = path.trim_start_matches(".\\");
    ["script/inputs", "script2/inputs", "script3/inputs", ""]
        .iter()
        .find_map(|d| std::fs::read(fixtures().join(d).join(name)).ok())
}

#[test]
fn deletemodel_txt_saves_the_bytes_of_the_cpp_application() {
    let root = fixtures().join("script3");
    let script = std::fs::read_to_string(root.join("deletemodel.txt")).unwrap();
    let mut runner = Runner::new();
    let mut e = editor();
    let (mut files, mut pressed) = (0, 0);
    for (n, line) in script.lines().enumerate() {
        let at = format!("deletemodel.txt line {} ({line})", n + 1);
        let saved = if line.trim() == "delete model" {
            std::mem::swap(&mut e.doc, &mut runner.doc);
            let r = run(&mut e, "ctl:437");
            std::mem::swap(&mut e.doc, &mut runner.doc);
            r.unwrap_or_else(|x| panic!("{at}: {x}"));
            runner.pump(&mut |p| read_input(p)).unwrap();
            pressed += 1;
            Vec::new()
        } else {
            runner
                .run_line(line, &mut |p| read_input(p))
                .unwrap_or_else(|x| panic!("{at}: {x}"))
        };
        for s in saved.into_iter().filter(|s| !s.name.ends_with(".emm")) {
            let want = std::fs::read(root.join("expected/deletemodel").join(&s.name)).unwrap();
            assert!(
                s.bytes == want,
                "{at} {}: differs from the C++ output",
                s.name
            );
            files += 1;
        }
    }
    assert_eq!((pressed, files), (2, 3));
}

#[test]
fn the_button_needs_a_model_and_is_a_model_mode_action() {
    let mut e = editor();
    assert!(run(&mut e, "ctl:437").is_err(), "no model is loaded");
    let a = mds_app::actions::find("ctl:437").unwrap();
    assert!(a.needs_document);
    assert_eq!(a.only, mds_app::actions::Mode::Model);
}

#[test]
fn the_question_names_the_model_in_both_languages() {
    use mds_app::ui::model_panel::delete_question;
    let (caption, en) = delete_question("Miku", true);
    assert_eq!(caption, "モデル削除");
    assert!(en.starts_with("Trying to delete Model(Miku)."));
    assert!(delete_question("初音", false)
        .1
        .starts_with("モデル：初音を削除します"));
}

/// Every panel of the main window in one pass, with `label` of `panel` pressed in the next one.
fn press_in(e: &mut mds_app::editor::Editor, panel: &str, label: &str) {
    let egui = egui::Context::default();
    egui.enable_accesskit();
    let mut pass = |events: Vec<Event>| {
        let mut found: Option<NodeId> = None;
        let mut status = String::new();
        for area in AREAS.iter().filter(|a| a.name.ends_with("-panel")) {
            let events = if area.name == panel {
                events.clone()
            } else {
                Vec::new()
            };
            let input = RawInput {
                events,
                ..RawInput::default()
            };
            // Without `Ctx::egui` no question is asked.
            let mut out = egui.run_ui(input, |ui| (area.show)(ui, &mut ctx(e, &mut status)));
            out.textures_delta.clear();
            let nodes = out.platform_output.accesskit_update.unwrap().nodes;
            let button = nodes.iter().find(|(_, n)| n.label() == Some(label));
            found = found.or(button.filter(|_| area.name == panel).map(|(id, _)| *id));
        }
        assert!(status.is_empty(), "{status}");
        found
    };
    let target_node = pass(Vec::new()).expect("the button is shown");
    pass(vec![Event::AccessKitActionRequest(ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node,
        data: None,
    })]);
}

#[test]
fn the_window_goes_on_after_any_model_was_deleted() {
    let models = ["chain8.pmx", "morph4.pmx", "chain8_ik.pmx"];
    for count in 1..=models.len() {
        for gone in 0..count {
            let mut e = editor();
            for name in &models[..count] {
                load_model(&mut e, name);
            }
            let slot = e.doc.pmm.models[gone].slot;
            e.apply(mds_doc::Command::SelectModel(slot)).unwrap();
            press_in(&mut e, "model-panel", "delete");
            assert_eq!(e.doc.pmm.models.len(), count - 1);
            assert!(e.doc.pmm.models.iter().all(|m| m.slot != slot));
        }
    }
}

#[test]
fn the_window_goes_on_after_any_accessory_was_deleted() {
    for (count, gone) in [(1, 0), (2, 0), (2, 1)] {
        let mut e = editor();
        for _ in 0..count {
            let file = fixtures().join("script/inputs/tri.x");
            accessory_panel::load_file(&mut ctx(&mut e, &mut String::new()), r".\tri.x", &file)
                .unwrap();
        }
        let slot = e.doc.pmm.accessories[gone].slot;
        accessory_panel::select(&mut ctx(&mut e, &mut String::new()), slot).unwrap();
        press_in(&mut e, "accessory-panel", "削除");
        assert_eq!(e.doc.pmm.accessories.len(), count - 1);
        assert!(e.doc.pmm.accessories.iter().all(|a| a.slot != slot));
    }
}
