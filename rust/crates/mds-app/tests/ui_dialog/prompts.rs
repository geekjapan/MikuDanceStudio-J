//! The two pmm load prompts and the drawing of every dialog.

use super::Rig;
use egui::{Event, Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use mds_app::editor::Editor;
use mds_app::ui::dialog::{self, LoadChoice, Prompt};
use mds_app::ui::file::{on_close, Close, Closing};
use mds_app::ui::Ctx;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn escape() -> Vec<Event> {
    vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]
}

#[test]
fn the_missing_model_prompt_names_the_model() {
    let rig = Rig::new(Editor::empty());
    let prompt = Prompt::MissingModel {
        model_name: "ミク",
        source_name: "miku.pmd",
    };
    dialog::ask(&rig.egui, prompt);
    assert_eq!(rig.shown(), Some("IDD_PMM_MISSING_MODEL"));
    // `kJpQuoted` of `pmm_load_v2.cpp`: the name between double quotes.
    assert_eq!(
        dialog::prompt_message(&rig.egui).as_deref(),
        Some("\"ミク\"")
    );
    assert_eq!(dialog::take_choice(&rig.egui), None);
}

#[test]
fn the_mismatch_prompt_says_when_it_is_the_second_file() {
    let rig = Rig::new(Editor::empty());
    for (again, want) in [
        (false, "\"ミク\""),
        (
            true,
            "このモデルの構造もpmm保存時の\"ミク\"のものと異なります",
        ),
    ] {
        dialog::ask(
            &rig.egui,
            Prompt::ModelMismatch {
                model_name: "ミク",
                source_name: "a.pmd",
                again,
            },
        );
        assert_eq!(rig.shown(), Some("IDD_PMM_MODEL_MISMATCH"));
        assert_eq!(dialog::prompt_message(&rig.egui).as_deref(), Some(want));
    }
}

/// The close button returns 2 from `DialogBoxParamA`, which the loaders treat as stopping the
/// whole load (`DialogFuncStub`, `late_ports.cpp:314`).
#[test]
fn closing_a_prompt_aborts_the_load() {
    for name in ["IDD_PMM_MISSING_MODEL", "IDD_PMM_MODEL_MISMATCH"] {
        let mut rig = Rig::new(Editor::empty());
        rig.run(&format!("dlg:{name}")).unwrap();
        rig.draw(Vec::new());
        assert_eq!(rig.shown(), Some(name));
        rig.draw(escape());
        assert_eq!(rig.shown(), None, "{name}");
        assert_eq!(dialog::take_choice(&rig.egui), Some(LoadChoice::Abort));
        assert_eq!(dialog::take_choice(&rig.egui), None, "once");
    }
}

#[test]
fn every_dialog_draws_and_escape_closes_it() {
    let names = [
        "IDD_CENTER_POSITION_BIAS",
        "IDD_SCREEN_SIZE",
        "IDD_AVI_OUTPUT",
        "IDD_FRAME_SHIFT",
        "IDD_REGISTER_BLINKING",
        "IDD_BONE_FRAME_MULTIPLY",
        "IDD_MORPH_MULTIPLY",
        "IDD_EDGE_THICKNESS",
        "IDD_GRAVITY",
        "IDD_PHYSICS_FRAME_CONVERSION",
        "IDD_PMM_MISSING_MODEL",
        "IDD_PMM_MODEL_MISMATCH",
    ];
    for name in names {
        let mut rig = Rig::open("swing600.pmm");
        rig.run(&format!("dlg:{name}"))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        rig.draw(Vec::new());
        rig.draw(Vec::new());
        assert_eq!(rig.shown(), Some(name));
        rig.draw(escape());
        assert_eq!(rig.shown(), None, "{name}");
    }
    for name in ["IDD_CAMERA_FRAME_MULTIPLY", "IDD_CAMERA_NUMERIC_INPUT"] {
        let mut rig = Rig::open("camera3.pmm");
        rig.editor
            .apply(mds_doc::Command::SelectCameraMode)
            .unwrap();
        rig.run(&format!("dlg:{name}"))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        rig.draw(Vec::new());
        assert_eq!(rig.shown(), Some(name));
        rig.draw(escape());
        assert_eq!(rig.shown(), None, "{name}");
    }
}

#[test]
fn closing_asks_only_about_unsaved_edits_and_shows_a_hidden_window_first() {
    let mut rig = Rig::new(Editor::empty());
    for (modified, hidden, expected) in [
        (false, false, Close::Quit),
        (false, true, Close::Quit),
        (true, false, Close::Ask),
        (true, true, Close::Restore),
    ] {
        rig.editor.modified = modified;
        assert_eq!(
            rig.with(|c| on_close(c, hidden)),
            expected,
            "modified {modified}, hidden {hidden}"
        );
    }
}

/// One `App::logic` as eframe runs it for a hidden window: the commands it sends. `answer` is
/// what the user chooses in the question; `None` when the pass must not ask.
fn logic(
    rig: &mut Rig,
    closing: &mut Closing,
    now_ms: u64,
    [close, minimized, covered]: [bool; 3],
    answer: Option<bool>,
) -> Vec<ViewportCommand> {
    let mut input = egui::RawInput::default();
    let window = input.viewports.entry(ViewportId::ROOT).or_default();
    window.minimized = Some(minimized);
    window.occluded = Some(covered);
    if close {
        window.events.push(ViewportEvent::Close);
    }
    let egui = rig.egui.clone();
    let mut asked = false;
    let mut output = egui.run_logic(&input, |egui| {
        let ctx = Ctx {
            editor: &mut rig.editor,
            now_ms,
            egui: Some(egui.clone()),
            viewport: None,
            status: &mut rig.status,
        };
        closing.logic(&ctx, |_| {
            asked = true;
            answer.expect("asked too early")
        });
    });
    assert_eq!(asked, answer.is_some(), "the question at {now_ms} ms");
    output
        .viewport_commands
        .remove(&ViewportId::ROOT)
        .unwrap_or_default()
}

/// What brings a hidden window back.
const RESTORE: [ViewportCommand; 3] = [
    ViewportCommand::CancelClose,
    ViewportCommand::Minimized(false),
    ViewportCommand::Focus,
];

#[test]
fn a_hidden_window_with_unsaved_edits_comes_back_and_then_asks_once() {
    const MINIMIZED: [bool; 2] = [true, false];
    const COVERED: [bool; 2] = [false, true];
    const SHOWN: [bool; 2] = [false; 2];
    for hidden in [MINIMIZED, COVERED] {
        let mut rig = Rig::new(Editor::empty());
        let mut closing = Closing::default();
        let mut pass = |rig: &mut Rig, now, close, [m, c]: [bool; 2], answer| {
            logic(rig, &mut closing, now, [close, m, c], answer)
        };

        // A saved scene closes: nothing cancels the request.
        assert_eq!(pass(&mut rig, 0, true, hidden, None), []);

        rig.editor.modified = true;
        // The second round: a cancelled question leaves nothing behind.
        for start in [100, 5000] {
            assert_eq!(pass(&mut rig, start, true, hidden, None), RESTORE);
            assert_eq!(pass(&mut rig, start + 100, false, hidden, None), []);
            // Shown: the request comes again, for the question.
            assert_eq!(
                pass(&mut rig, start + 200, false, SHOWN, None),
                [ViewportCommand::Close]
            );
            assert_eq!(
                pass(&mut rig, start + 300, true, SHOWN, Some(false)),
                [ViewportCommand::CancelClose]
            );
            assert_eq!(pass(&mut rig, start + 400, false, SHOWN, None), []);
        }
        // OK: nothing cancels the request.
        assert_eq!(pass(&mut rig, 9000, true, SHOWN, Some(true)), []);
    }
}

#[test]
fn a_window_that_stays_hidden_asks_after_the_wait() {
    let mut rig = Rig::new(Editor::empty());
    rig.editor.modified = true;
    let repaints = Arc::new(Mutex::new(Vec::new()));
    let log = repaints.clone();
    rig.egui
        .set_request_repaint_callback(move |info| log.lock().unwrap().push(info.delay));
    let mut closing = Closing::default();
    let mut pass = |now, close, answer| {
        repaints.lock().unwrap().clear();
        let commands = logic(&mut rig, &mut closing, now, [close, false, true], answer);
        (commands, repaints.lock().unwrap().clone())
    };
    assert_eq!(pass(0, true, None).0, RESTORE);
    // Asking again meanwhile does not extend the wait.
    let half = Closing::RESTORE_MS / 2;
    assert_eq!(pass(half, true, None).0, RESTORE);
    // egui follows the pass of a command with two at once.
    assert_eq!(pass(half, false, None).0, []);
    // Then nothing else wakes a hidden window: the wait orders the pass that ends it.
    let (commands, repaints) = pass(half, false, None);
    assert_eq!(commands, []);
    let left = Duration::from_millis(Closing::RESTORE_MS - half);
    assert!(
        matches!(repaints[..], [delay] if !delay.is_zero() && delay <= left),
        "{repaints:?}"
    );
    let end = Closing::RESTORE_MS;
    assert_eq!(pass(end - 1, false, None).0, []);
    assert_eq!(pass(end, false, None).0, [ViewportCommand::Close]);
    assert_eq!(
        pass(end, true, Some(false)).0,
        [ViewportCommand::CancelClose]
    );
    // Cancelled: the hidden window rests again.
    assert_eq!(pass(end + 1, false, None).0, []);
    assert_eq!(pass(end + 2, false, None), (vec![], vec![]));
}
