//! Motion from a sensor. That the keys are those of the window is in `tests/ui_dialog/agent.rs`.

use super::ac10::{program, renamed};
use super::ac12::{done, edit, open, refused, saved, warned};
use super::{one_model, Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::path::Access;
use mds_kinect::{Sensor, VirtualSensor};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Instant;

const DEVICE: &str = "needs Windows and a sensor or an .oni file: by hand. tests/live: a_sensor_needs_the_leave_of_the_person";

pub const ELSEWHERE: &[Elsewhere] = &[
    Elsewhere {
        row: "menu:296",
        op: "mocap.start",
        why: DEVICE,
    },
    Elsewhere {
        row: "drop:oni",
        op: "mocap.start",
        why: DEVICE,
    },
];

const START: &str = r#"{"op":"mocap.start","source":"virtual","model":"m1","sample_fps":300}"#;

pub const CASES: &[Case] = &[
    Case {
        rows: &["menu:293", "menu:294", "menu:295"],
        args: r#"{"op":"mocap.set","mirror":false,"reset_lost_bones":true,"show_performer":false}"#,
        check: |out| {
            assert_eq!(
                *out,
                json!({ "warnings": [], "changed": true, "running": false, "tracking": false,
                    "source": null, "model": null, "recording": null, "mirror": false,
                    "reset_lost_bones": true, "show_performer": false })
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:291"],
        args: START,
        check: |out| {
            assert_eq!(
                (&out["running"], &out["source"], &out["model"]),
                (&json!(true), &json!("virtual"), &json!("m1"))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:292"],
        before: &[START],
        args: r#"{"op":"mocap.record","start_frame":700,"countdown_ms":0,"max_samples":5}"#,
        check: |out| {
            // Three bones of chain8 have a name that a capture moves.
            assert_eq!(
                *out,
                json!({ "model": "m1", "from": 700, "to": 704, "samples": 5, "keys": 15,
                    "stopped_by": "limit" })
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:291"],
        before: &[START],
        args: r#"{"op":"mocap.stop","discard":true}"#,
        check: |out| assert_eq!(out["stopped"], true),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:292"],
        before: &[START],
        args: r#"{"op":"mocap.stop"}"#,
        check: |out| assert_eq!(out["stopped"], true),
        ..Case::EDIT
    },
];

/// The first `count` samples of the demonstration.
fn demo(count: usize) -> Vec<Value> {
    let mut sensor = VirtualSensor::demo();
    let samples = (0..count).map(|_| {
        assert!(sensor.is_tracking());
        let joints = (0..23).map(|id| {
            let mut at = [0f32; 3];
            sensor.joint(id, &mut at);
            json!(at)
        });
        joints.collect()
    });
    samples.collect()
}

fn write(scratch: &Scratch, samples: &[Value]) -> PathBuf {
    let path = scratch.0.join("samples.json");
    std::fs::write(&path, json!(samples).to_string()).unwrap();
    path
}

/// A project with one model, and a recording of `samples`.
fn with(name: &str, samples: &[Value]) -> (Scratch, Session, Value) {
    let scratch = Scratch::new(name, &["chain8.pmx"]);
    let session = open(&scratch, &one_model(&scratch));
    let source = json!({ "frames": write(&scratch, samples) });
    (scratch, session, source)
}

fn start(session: &mut Session, source: &Value) {
    done(
        session,
        json!([{ "op": "mocap.start", "source": source, "model": "m1" }]),
    );
}

/// Begins a recording without a countdown, unless `more` has one.
fn begin(session: &mut Session, more: Value) -> Value {
    let mut op = json!({ "op": "mocap.record", "start_frame": 10, "countdown_ms": 0 });
    op.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    done(session, json!([op]))[0].clone()
}

/// What the job of `mocap.record` ends with.
fn record(session: &mut Session, more: Value) -> Value {
    begin(session, more);
    let report = session.call(Verb::Job, &json!({ "wait_s": 25 }));
    assert_eq!(report["state"], "done", "{report}");
    report["result"].clone()
}

fn mocap(session: &mut Session) -> Value {
    let reads = json!({ "reads": [{ "op": "scene.get", "parts": ["mocap"] }] });
    let answer = session.call(Verb::Read, &reads);
    answer["results"][0]["mocap"].clone()
}

fn bone_keys(session: &Session) -> usize {
    let model = &session.scene().unwrap().0.doc.pmm.models[0];
    let tracks = 0..model.bone_keys.heads().len() as u32;
    // Without the key at frame 0 that every bone has.
    tracks
        .map(|bone| model.bone_keys.track(bone).count() - 1)
        .sum()
}

#[test]
fn the_same_recording_makes_the_same_keys() {
    let (_scratch, mut session, source) = with("same", &demo(60));
    let twice = [(); 2].map(|()| {
        start(&mut session, &source);
        let result = record(&mut session, json!({}));
        assert_eq!(
            result,
            json!({ "model": "m1", "from": 10, "to": 69, "samples": 60, "keys": 180,
                "stopped_by": "end_of_input" })
        );
        // It ends the tracking.
        assert_eq!(mocap(&mut session)["running"], false);
        let made = saved(&session);
        assert_eq!(bone_keys(&session), 180);
        // One step back.
        done(&mut session, json!([{ "op": "history.undo" }]));
        assert_eq!(bone_keys(&session), 0);
        made
    });
    assert!(twice[0] == twice[1]);
    // Another motion makes other keys.
    let mut other = demo(60);
    other.reverse();
    let (_scratch, mut session, source) = with("other", &other);
    start(&mut session, &source);
    record(&mut session, json!({}));
    assert!(saved(&session) != twice[1]);
}

/// Why each recording ends, and which samples become keys.
#[test]
fn a_recording_ends_where_its_input_does() {
    let lost = json!(null);
    let mut gap = demo(20);
    gap.insert(8, lost.clone());
    let mut late = demo(10);
    late.splice(0..0, vec![lost.clone(); 4]);
    let table = [
        // The samples, more arguments, and the frames, samples and reason of the result.
        (demo(20), json!({ "max_samples": 7 }), Some(16), 7, "limit"),
        (gap.clone(), json!({}), Some(17), 8, "lost_tracking"),
        (late.clone(), json!({}), Some(19), 10, "end_of_input"),
        // 100 ms are three samples at 30 a second, 101 ms are four.
        (
            demo(20),
            json!({ "countdown_ms": 100 }),
            Some(26),
            17,
            "end_of_input",
        ),
        (
            demo(20),
            json!({ "countdown_ms": 101 }),
            Some(25),
            16,
            "end_of_input",
        ),
        (
            gap,
            json!({ "countdown_ms": 500 }),
            None,
            0,
            "lost_tracking",
        ),
        (
            demo(3),
            json!({ "countdown_ms": 500 }),
            None,
            0,
            "end_of_input",
        ),
        (vec![lost; 5], json!({}), None, 0, "end_of_input"),
    ];
    for (samples, more, to, count, stopped_by) in table {
        let (_scratch, mut session, source) = with("ends", &samples);
        let before = saved(&session);
        start(&mut session, &source);
        let result = record(&mut session, more.clone());
        assert_eq!(
            result,
            json!({ "model": "m1", "from": 10, "to": to, "samples": count, "keys": 3 * count,
                "stopped_by": stopped_by }),
            "{more}"
        );
        assert_eq!(saved(&session) == before, count == 0, "{more}");
        // Who is lost in the countdown can come back.
        let running = count == 0 && stopped_by == "lost_tracking";
        assert_eq!(mocap(&mut session)["running"], running, "{more}");
        if running {
            // 11 of the 20 samples are left behind the gap.
            let again = record(&mut session, json!({}));
            assert_eq!(again["samples"], 12, "{again}");
        }
    }
}

/// An input without an end goes on until it is stopped, and other edits have to wait.
#[test]
fn a_recording_is_stopped_with_or_without_its_keys() {
    for (stop, registers) in [
        (json!({ "op": "mocap.stop" }), true),
        (json!({ "op": "mocap.stop", "discard": true }), false),
        (json!({ "cancel": true, "keep_partial": true }), true),
        (json!({ "cancel": true }), false),
    ] {
        let (_scratch, mut session, _) = with("stopped", &demo(1));
        start(&mut session, &json!("virtual"));
        assert_eq!(mocap(&mut session)["tracking"], false);
        let begun = begin(&mut session, json!({}));
        assert_eq!(
            (&begun["state"], &begun["total"]),
            (&json!("running"), &json!(12600))
        );
        let recorded = |session: &mut Session| {
            let state = mocap(session);
            state["recording"]["samples"].as_u64().unwrap()
        };
        while recorded(&mut session) < 3 {}
        let state = mocap(&mut session);
        assert_eq!(state["recording"]["state"], "recording", "{state}");
        assert_eq!(state["tracking"], true);
        // The options can change meanwhile, the scene cannot.
        let set = done(
            &mut session,
            json!([{ "op": "mocap.set", "mirror": false }]),
        );
        assert_eq!(
            (&set[0]["mirror"], &set[0]["running"]),
            (&json!(false), &json!(true))
        );
        let undo = edit(&mut session, json!([{ "op": "history.undo" }]));
        assert_eq!(refused(&undo).0, "RECORDING");
        let before = saved(&session);

        let result = if stop.get("op").is_some() {
            let out = done(&mut session, json!([stop]));
            assert_eq!(out[0]["stopped"], true);
            assert_eq!(out[0].get("registered").is_some(), registers, "{out}");
            assert_eq!(
                out[0].get("discarded_samples").is_some(),
                !registers,
                "{out}"
            );
            out[0]["registered"].clone()
        } else {
            let report = session.call(Verb::Job, &stop);
            let state = if registers { "done" } else { "cancelled" };
            assert_eq!(report["state"], state, "{report}");
            report["result"].clone()
        };
        assert_eq!(mocap(&mut session)["running"], false);
        if registers {
            assert_eq!(result["stopped_by"], "stop");
            let samples = result["samples"].as_u64().unwrap() as usize;
            assert!(samples >= 3);
            assert_eq!(bone_keys(&session), 3 * samples);
        } else {
            assert!(saved(&session) == before);
        }
        // The next edit is free again.
        done(
            &mut session,
            json!([{ "op": "keys.options", "physics": true }]),
        );
        let again = done(&mut session, json!([{ "op": "mocap.stop" }]));
        assert_eq!(again[0]["stopped"], false);
    }
}

/// A recording that is over by itself while it is being stopped. Its keys are made then, which
/// takes a while for the longest one.
#[test]
fn a_recording_is_stopped_at_its_very_end() {
    let samples: Vec<_> = demo(120).into_iter().cycle().take(12_600).collect();
    let (_scratch, mut session, source) = with("end", &samples);
    for round in 0..6 {
        let discard = round % 2 == 0;
        start(&mut session, &source);
        begin(&mut session, json!({}));
        while session.call(Verb::Job, &json!({}))["done"] != 12_600 {}
        let stop = json!([{ "op": "mocap.stop", "discard": discard }]);
        let out = done(&mut session, stop)[0].clone();
        let keys = bone_keys(&session);
        let state = session.call(Verb::Job, &json!({}))["state"].clone();
        assert_eq!(bone_keys(&session), keys, "{out}");
        if out["stopped"] == true && discard {
            assert_eq!(out["discarded_samples"], 12_600, "{out}");
            assert_eq!((keys, state), (0, json!("cancelled")));
            continue;
        }
        // One that was over before the call has its keys.
        if out["stopped"] == true {
            assert_eq!(out["registered"]["keys"], 37_800, "{out}");
        }
        assert_eq!((keys, state), (37_800, json!("done")), "{out}");
        done(&mut session, json!([{ "op": "history.undo" }]));
    }
}

/// The frame, the selection and the values that a person sees stay; an edit made before the
/// recording can still be told from it.
#[test]
fn a_recording_moves_nothing_else() {
    let scratch = Scratch::new("stays", &["chain8.pmx"]);
    let mut editor = Editor::open(&one_model(&scratch)).unwrap();
    editor.apply(Command::SetFrame(5)).unwrap();
    editor.apply(Command::SelectBones(vec![2, 4])).unwrap();
    let mut session = Session::over(editor, Access::within([&scratch.0]).unwrap());
    let source = json!({ "frames": write(&scratch, &demo(6)) });
    let there = |session: &Session| {
        let doc = &session.scene().unwrap().0.doc;
        (
            doc.pmm.timeline.current_frame,
            doc.selected_model().map(|m| m.slot),
            doc.pmm.models[0]
                .bone_pose
                .iter()
                .map(|p| p.flags[2])
                .collect::<Vec<_>>(),
            format!("{:?}", doc.pmm.models[0].bone_pose),
        )
    };
    let before = there(&session);
    start(&mut session, &source);
    begin(&mut session, json!({}));
    let report = session.call(Verb::Job, &json!({ "wait_s": 25 }));
    assert_eq!(report["result"]["samples"], 6, "{report}");
    let after = there(&session);
    assert_eq!(
        (&after.0, &after.1, &after.2),
        (&before.0, &before.1, &before.2)
    );
    // Frame 5 is before the first new key, whose value holds back to it.
    let list = json!({ "reads": [{ "op": "history.list" }] });
    let list = session.call(Verb::Read, &list);
    let revision = list["base"].as_str().unwrap().rsplit_once('.').unwrap().1;
    let revision: u64 = revision.parse().unwrap();
    let back = json!([{ "op": "history.restore", "revision": revision - 1 }]);
    done(&mut session, back);
    assert_eq!(bone_keys(&session), 0);
    assert_eq!(there(&session), before);
}

#[test]
fn what_cannot_be_recorded_is_refused() {
    let (scratch, mut session, source) = with("refused", &demo(5));
    let code = |session: &mut Session, op: Value| {
        let answer = edit(session, json!([op]));
        let (code, at) = refused(&answer);
        (code.to_owned(), at.to_owned())
    };
    let is = |code: &str, at: &str| (code.to_owned(), at.to_owned());

    let record = json!({ "op": "mocap.record", "start_frame": 10, "countdown_ms": 0 });
    assert_eq!(code(&mut session, record.clone()), is("BAD_ARGS", ""));
    for source in [json!("device"), json!({ "oni": scratch.0.join("a.oni") })] {
        let op = json!({ "op": "mocap.start", "source": source, "model": "m1" });
        assert_eq!(code(&mut session, op), is("LIVE_ONLY", "source"));
    }

    let bad = scratch.0.join("bad.json");
    let short = json!([[[0, 0, 0]]]);
    let mut far = demo(2);
    far[1][3][0] = json!(1e30);
    for content in ["", "[]", "{}", &short.to_string(), &json!(far).to_string()] {
        std::fs::write(&bad, content).unwrap();
        let op = json!({ "op": "mocap.start", "source": { "frames": bad }, "model": "m1" });
        assert_eq!(
            code(&mut session, op),
            is("UNSUPPORTED_FILE", "source.frames"),
            "{content}"
        );
    }
    for (path, fault) in [
        (scratch.0.join("none.json"), "FILE"),
        (PathBuf::from("/etc/hostname"), "PATH_DENIED"),
    ] {
        let op = json!({ "op": "mocap.start", "source": { "frames": path }, "model": "m1" });
        assert_eq!(code(&mut session, op).0, fault);
    }
    assert_eq!(mocap(&mut session)["running"], false);

    start(&mut session, &source);
    let op = json!({ "op": "mocap.start", "source": "virtual", "model": "m1" });
    assert_eq!(code(&mut session, op), is("RECORDING", ""));
    let last = json!({ "op": "mocap.record", "start_frame": 9_999_990, "max_samples": 11 });
    assert_eq!(code(&mut session, last), is("BAD_ARGS", "max_samples"));

    // A dry run says what would come, and does nothing.
    let dry = json!({ "ops": [record], "dry_run": true });
    let answer = session.call(Verb::Edit, &dry);
    let out = &answer["results"][0];
    assert_eq!(
        (&out["job"], &out["total"]),
        (&json!(null), &json!(5)),
        "{answer}"
    );
    assert_eq!(mocap(&mut session)["recording"], json!(null));

    // Another model where that of the tracking was is not its model.
    let chain = scratch.0.join("chain8.pmx");
    done(
        &mut session,
        json!([{ "op": "model.delete", "model": "m1" }]),
    );
    done(&mut session, json!([{ "op": "model.load", "path": chain }]));
    assert_eq!(code(&mut session, record), is("NOT_FOUND", ""));
    assert_eq!(mocap(&mut session)["model"], json!(null));
    let stopped = done(&mut session, json!([{ "op": "mocap.stop" }]));
    assert_eq!(stopped[0]["stopped"], true);
}

/// Joints on top of each other give a leg without a length: no number comes of that, so no key.
#[test]
fn a_performer_in_one_point_makes_no_keys() {
    let scratch = Scratch::new("point", &["chain8.pmx"]);
    let bones = [
        "センター",
        "上半身",
        "首",
        "左腕",
        "左ひじ",
        "左足",
        "左ひざ",
        "左肩",
    ];
    let mut session = open(&scratch, &renamed(&scratch, &bones));
    let before = saved(&session);
    let source = json!({ "frames": write(&scratch, &vec![json!(vec![[0.0; 3]; 23]); 5]) });
    start(&mut session, &source);
    begin(&mut session, json!({}));
    let report = session.call(Verb::Job, &json!({ "wait_s": 25 }));
    assert_eq!(report["state"], "failed", "{report}");
    assert_eq!(report["error"]["code"], "UNSUPPORTED_FILE", "{report}");
    assert!(saved(&session) == before);
    assert_eq!(mocap(&mut session)["running"], false);
}

/// A pose without a key is lost by the tracking, so somebody has to say so.
#[test]
fn an_unregistered_pose_is_given_up_only_when_asked() {
    let (_scratch, mut session, source) = with("loose", &demo(5));
    let keyed = saved(&session);
    done(
        &mut session,
        json!([{ "op": "pose.set", "model": "m1",
            "bones": [{ "bone": "#1", "position": [1, 2, 3] }] }]),
    );
    let posed = saved(&session);
    assert!(posed != keyed);
    let mut op = json!({ "op": "mocap.start", "source": source, "model": "m1" });
    let answer = edit(&mut session, json!([op]));
    assert_eq!(refused(&answer), ("UNREGISTERED_EDITS", ""));
    assert!(saved(&session) == posed);
    op["discard_unregistered"] = true.into();
    done(&mut session, json!([op]));
    let pose = &session.scene().unwrap().0.doc.pmm.models[0].bone_pose[1];
    assert_eq!(pose.translation, [0.0; 3]);
}

#[test]
fn a_model_without_the_standard_bones_is_told() {
    let scratch = Scratch::new("still", &["skin/skin.pmx", "chain8.pmx"]);
    let mut session = open(&scratch, &one_model(&scratch));
    let path = scratch.0.join("skin.pmx");
    let loaded = done(&mut session, json!([{ "op": "model.load", "path": path }]));
    let model = loaded[0]["model"].clone();
    let started = done(
        &mut session,
        json!([{ "op": "mocap.start", "source": "virtual", "model": model }]),
    );
    assert_eq!(warned(&started[0]), ["NO_STANDARD_BONES"]);
}

/// `run` waits for the recording, and still says that the countdown takes samples of a file.
#[test]
fn run_warns_of_samples_without_keys() {
    let (scratch, _, source) = with("skipped", &demo(20));
    let project = scratch.0.join("one.pmm");
    let args = ["--agent", "run", "-", "--project"].map(String::from);
    let dir = scratch.0.to_str().unwrap();
    let roots = [project.to_str().unwrap(), "--read-root", dir].map(String::from);
    let steps = json!({ "steps": [
        { "edit": { "ops": [{ "op": "mocap.start", "source": source, "model": "m1" }] } },
        { "edit": { "ops": [{ "op": "mocap.record", "start_frame": 0, "countdown_ms": 100 }] } },
    ] });
    let (lines, code) = program(&[&args[..], &roots].concat(), &steps.to_string());
    assert_eq!(code, 0, "{lines:?}");
    let result = &lines[1]["results"][0];
    assert_eq!(
        (&result["samples"], &result["changed"]),
        (&json!(17), &json!(true)),
        "{lines:?}"
    );
    assert_eq!(warned(result), ["SAMPLES_SKIPPED"], "{lines:?}");
}

/// The field test: 60 samples of the virtual sensor through the program, saved as PMM and VMD and
/// read back by another process.
#[test]
fn sixty_virtual_samples_come_back_from_pmm_and_vmd() {
    let scratch = Scratch::new("field", &["chain8.pmx"]);
    let project = one_model(&scratch);
    let dir = scratch.0.to_str().unwrap();
    let run = |project: &Path, steps: Value| {
        let project = project.to_str().unwrap();
        let args = [
            "--agent",
            "run",
            "-",
            "--project",
            project,
            "--read-root",
            dir,
            "--write-root",
            dir,
        ];
        let args: Vec<_> = args.into_iter().map(String::from).collect();
        let (lines, code) = program(&args, &json!({ "steps": steps }).to_string());
        assert_eq!(code, 0, "{lines:?}");
        lines
    };
    let (pmm, vmd) = (scratch.0.join("made.pmm"), scratch.0.join("made.vmd"));
    let began = Instant::now();
    let lines = run(
        &project,
        json!([
            { "edit": { "ops": [{ "op": "mocap.start", "source": "virtual", "model": "m1" }] } },
            { "edit": { "ops": [{ "op": "mocap.record", "start_frame": 0, "countdown_ms": 0,
                "max_samples": 60 }] } },
            { "export": { "ops": [
                { "op": "project.save", "path": pmm },
                { "op": "motion.save", "path": vmd, "content": "model", "model": "m1" },
            ] } },
        ]),
    );
    // 60 samples at 30 a second take their time.
    assert!(began.elapsed().as_secs_f64() > 59.0 / 30.0);
    let result = &lines[1]["results"][0];
    assert_eq!(
        (&result["samples"], &result["keys"], &result["stopped_by"]),
        (&json!(60), &json!(180), &json!("limit")),
        "{lines:?}"
    );
    // The answer is about the scene with the keys.
    let revision = |line: &Value| line["revision"].as_u64().unwrap();
    assert_eq!(revision(&lines[1]), revision(&lines[0]) + 1, "{lines:?}");
    assert_ne!(lines[1]["base"], lines[0]["base"], "{lines:?}");
    assert_eq!(lines[1]["base"], lines[2]["base"], "{lines:?}");

    let keys = |lines: &[Value]| lines.last().unwrap()["results"][0].clone();
    let read = json!({ "read": { "reads": [{ "op": "keys.get", "model": "m1",
        "select": { "tracks": ["bone:*"] }, "limit": 1000 }] } });
    let count = |keys: &Value| {
        let tracks = keys["tracks"].as_array().unwrap().iter();
        tracks
            .map(|t| t["keys"].as_array().unwrap().len())
            .sum::<usize>()
    };
    let from_pmm = keys(&run(&pmm, json!([read])));
    let load = json!({ "edit": { "ops": [{ "op": "motion.load", "path": vmd, "model": "m1" }] } });
    let from_vmd = keys(&run(&project, json!([load, read])));
    assert_eq!(from_pmm["tracks"], from_vmd["tracks"]);
    // Three bones move; each of the others has its first key.
    let bones = from_pmm["tracks"].as_array().unwrap().len();
    assert_eq!(count(&from_pmm), 180 + bones - 3, "{from_pmm}");
}
