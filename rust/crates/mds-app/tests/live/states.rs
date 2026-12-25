//! What the person is at, and what goes meanwhile.

use super::*;
use mds_app::record::{AviFormat, AviSettings};
use mds_app::ui::{dialog, edit, mocap};
use mds_render::Gpu as Device;

/// What the person is at, and how that begins and ends.
struct State {
    name: &'static str,
    begin: fn(&mut Rig),
    end: fn(&mut Rig),
    /// The answers to an edit that needs a scene at rest, to one that can always be, to an export
    /// and to a picture. `""`: it waits until the end.
    answers: [&'static str; 4],
}

fn record(rig: &mut Rig) {
    let settings = AviSettings {
        start_frame: 0,
        end_frame: 600,
        fps: 30.0,
        width: 16,
        height: 16,
        include_wave: false,
        format: AviFormat::PngSequence,
    };
    let path = rig.scratch.0.join("film.png");
    rig.editor.start_recording(&settings, &path).unwrap();
}

const STATES: [State; 8] = [
    State {
        name: "nothing",
        begin: |_| {},
        end: |_| {},
        answers: ["ok", "ok", "ok", "ok"],
    },
    State {
        name: "playback",
        begin: |rig| rig.person("ctl:408"),
        end: |rig| rig.person("ctl:408"),
        answers: ["PLAYING", "ok", "PLAYING", "PLAYING"],
    },
    State {
        name: "recording",
        begin: record,
        end: |rig| rig.editor.stop_recording().unwrap(),
        answers: ["RECORDING", "RECORDING", "RECORDING", "RECORDING"],
    },
    State {
        name: "motion capture",
        begin: |rig| mocap::update(&rig.egui, |s| s.stage = 1),
        end: |rig| mocap::update(&rig.egui, |s| s.stage = 0),
        answers: ["RECORDING", "RECORDING", "RECORDING", "ok"],
    },
    State {
        name: "form",
        begin: |rig| rig.person("menu:212"),
        end: |rig| edit::close(&rig.egui),
        answers: ["", "", "", "ok"],
    },
    State {
        name: "window beside",
        begin: |rig| rig.person("menu:266"),
        end: |rig| rig.with(|_, ctx| dialog::cancel(ctx)),
        answers: ["ok", "ok", "ok", "ok"],
    },
    State {
        name: "button",
        begin: |rig| rig.pass(&[button(true)]),
        end: |rig| rig.pass(&[button(false)]),
        answers: ["", "", "", "ok"],
    },
    State {
        name: "button with a key",
        begin: |rig| {
            rig.pass(&[button(true)]);
            rig.pass(&key(egui::Key::ArrowRight, egui::Modifiers::NONE));
        },
        end: |rig| rig.pass(&[button(false)]),
        answers: ["", "", "", "ok"],
    },
];

#[test]
fn every_verb_in_every_state() {
    let gpu = Device::new().unwrap().is_some();
    for state in &STATES {
        if !gpu && state.name == "recording" {
            eprintln!("SKIP: no wgpu adapter");
            continue;
        }
        println!("{}", state.name);
        let mut rig = Rig::new("states");
        rig.pass(&[]);
        let agents = [(); 3].map(|()| {
            let mut agent = rig.agent();
            rig.read(&mut agent);
            agent
        });
        let mut beside = rig.agent();
        (state.begin)(&mut rig);
        let calls = [
            ("edit", json!({ "ops": [red(0.25)] })),
            (
                "edit",
                json!({ "ops": [{ "op": "shadow.set", "map_size": 4096 }] }),
            ),
            (
                "export",
                json!({ "ops": [{ "op": "motion.save", "path": rig.scratch.0.join("out.vmd"),
                    "content": "model", "model": "m1" }] }),
            ),
        ];
        let mut waiting = Vec::new();
        for ((mut agent, (verb, params)), wanted) in
            agents.into_iter().zip(calls).zip(state.answers)
        {
            agent.send(verb, params);
            if wanted.is_empty() {
                waiting.push(agent);
            } else {
                let answer = rig.answer(&agent);
                assert_eq!(code(&answer), wanted, "{}: {answer}", state.name);
            }
        }
        // They hold nobody else up.
        for (verb, params) in [("read", json!({})), ("help", json!({})), ("job", json!({}))] {
            let answer = rig.call(&mut beside, verb, params);
            assert_eq!(code(&answer), "ok", "{}: {verb}: {answer}", state.name);
        }
        if gpu {
            let shot = json!({ "size": 64, "effects": false });
            let answer = rig.call(&mut beside, "render", shot);
            assert_eq!(code(&answer), state.answers[3], "{}: {answer}", state.name);
        }
        for agent in &waiting {
            rig.waits(agent);
            assert_ne!(rig.light()[0], 0.25);
        }
        (state.end)(&mut rig);
        for agent in &waiting {
            let answer = rig.answer(agent);
            assert_eq!(code(&answer), "ok", "{}: {answer}", state.name);
        }
        let done = rig.light()[0] == 0.25;
        assert_eq!(
            done,
            ["", "ok"].contains(&state.answers[0]),
            "{}",
            state.name
        );
    }
}

#[test]
fn an_edit_that_waited_too_long_never_runs() {
    std::thread::scope(|scope| {
        let waited = STATES.iter().filter(|state| state.answers[0].is_empty());
        for state in waited {
            scope.spawn(move || {
                let mut rig = Rig::new("late");
                rig.pass(&[]);
                let mut agent = rig.agent();
                rig.read(&mut agent);
                (state.begin)(&mut rig);
                let began = Instant::now();
                let answer = rig.edit(&mut agent, red(0.25));
                assert_eq!(code(&answer), "UI_BUSY", "{answer}");
                let named = message(&answer).contains("「出力画面サイズ変更」");
                assert_eq!(named, state.name == "form", "{answer}");
                assert!(began.elapsed() >= Duration::from_secs(9), "{answer}");
                (state.end)(&mut rig);
                rig.waits(&agent);
                assert_ne!(rig.light()[0], 0.25);
                // Only the next one does.
                let answer = rig.edit(&mut agent, red(0.5));
                assert_eq!(code(&answer), "ok", "{answer}");
                assert_eq!(rig.light()[0], 0.5);
            });
        }
    });
}

#[test]
fn an_edit_that_is_cancelled_while_it_waits_never_runs() {
    let mut rig = Rig::new("cancelled");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    rig.pass(&[button(true)]);
    agent.send("edit", json!({ "ops": [red(0.25)] }));
    rig.waits(&agent);
    let id = agent.next - 1;
    agent.say(
        json!({ "jsonrpc": "2.0", "method": "notifications/cancelled",
        "params": { "requestId": id } }),
    );
    assert!(rig.answer(&agent)["error"].is_object());
    rig.pass(&[button(false)]);
    rig.waits(&agent);
    assert_ne!(rig.light()[0], 0.25);
}

#[test]
fn a_window_that_stands_still_is_no_silence() {
    let mut rig = Rig::new("still");
    rig.pass(&[]);
    let mut agents = [(); 2].map(|()| rig.agent());
    for agent in &mut agents {
        rig.read(agent);
    }
    let file = "ファイルを読込";
    for name in [None, Some(file), None] {
        // There are no passes.
        let mut stands = || {
            let [reads, edits] = &mut agents;
            reads.send("read", json!({}));
            edits.send("edit", json!({ "ops": [red(0.25)] }));
            for agent in [reads, edits] {
                let answer = agent.answers.recv_timeout(SOON).unwrap();
                assert_eq!(code(&answer), "UI_BUSY", "{answer}");
                let named = message(&answer).contains(file);
                assert_eq!(named, name.is_some(), "{answer}");
            }
        };
        match name {
            // The person looks for a file.
            Some(name) => ui::native(name, stands),
            None => stands(),
        }
        for agent in &agents {
            rig.waits(agent);
        }
        assert_ne!(rig.light()[0], 0.25);
    }
}

#[test]
fn a_button_that_went_down_before_the_window_was_hidden_holds_nothing() {
    let mut rig = Rig::new("hidden");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    rig.pass(&[button(true)]);
    rig.hidden = true;
    assert_eq!(code(&rig.edit(&mut agent, red(0.25))), "ok");
    // It comes back, and nobody has said that the button is up.
    rig.hidden = false;
    rig.pass(&[]);
    assert_eq!(code(&rig.edit(&mut agent, red(0.5))), "ok");
    rig.pass(&[button(false), button(true)]);
    agent.send("edit", json!({ "ops": [red(0.75)] }));
    rig.waits(&agent);
    rig.pass(&[button(false)]);
    assert_eq!(code(&rig.answer(&agent)), "ok");
}
