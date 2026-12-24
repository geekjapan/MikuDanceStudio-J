//! Playing, the time without a window, and how the window draws.

use super::ac12::{done, edit, open, refused, saved, warned};
use super::{Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::audio;
use mds_app::editor::Editor;
use mds_app::ui::{physics, view};
use mds_doc::{Command, GlobalTrack};
use mds_formats::path::Access;
use serde_json::{json, Value};

pub const ELSEWHERE: &[Elsewhere] = &[];

const PLAY: &str = r#"{"op":"playback.set","playing":true}"#;

pub const CASES: &[Case] = &[
    Case {
        rows: &["ctl:408", "key:P"],
        args: PLAY,
        check: |out| {
            let state = &out["state"];
            assert_eq!(
                (&out["changed"], &state["playing"], &state["frame"]),
                (&json!(true), &json!(true), &json!(0))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:409", "ctl:410", "ctl:411", "ctl:413", "ctl:414"],
        args: r#"{"op":"playback.set","start_frame":10,"stop_frame":40,"from_current":true,
            "stop_at_playhead":true,"loop":true}"#,
        check: |out| {
            assert_eq!(
                out["state"],
                json!({ "playing": false, "frame": 0, "start_frame": 10, "stop_frame": 40,
                    "end_frame": 40, "from_current": true, "stop_at_playhead": true,
                    "loop": true })
            );
        },
        ..Case::EDIT
    },
    Case {
        before: &[PLAY],
        args: r#"{"op":"playback.advance","frames":30}"#,
        check: |out| {
            assert_eq!(
                (&out["frame"], &out["seconds"], &out["playing"]),
                (&json!(30), &json!(1), &json!(true))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:211", "ctl:551", "menu:215", "ctl:557", "menu:221"],
        args: r#"{"op":"display.set","information":true,"coordinate_axis":false,
            "ground_shadow":false}"#,
        check: |out| {
            let state = &out["state"];
            assert_eq!(
                (
                    &state["information"],
                    &state["coordinate_axis"],
                    &state["ground_shadow"]
                ),
                (&json!(true), &json!(false), &json!(false))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:254", "menu:279", "menu:286"],
        args: r#"{"op":"display.set","ground_shadow_transparent":false,"self_shadow":false,
            "outline_color":[1,0,0.5]}"#,
        check: |out| {
            let state = &out["state"];
            assert_eq!(state["outline_color"], json!([1, 0, 0.5019608]));
            assert_eq!(
                (&state["ground_shadow_transparent"], &state["self_shadow"]),
                (&json!(false), &json!(false))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_GROUND_SHADOW_COLOR", "menu:248"],
        fields: &["IDD_GROUND_SHADOW_COLOR:625", "IDD_GROUND_SHADOW_COLOR:626"],
        args: r#"{"op":"display.set","ground_shadow_brightness":1.5}"#,
        check: |out| {
            assert_eq!(out["not_effective"][0]["field"], "ground_shadow_brightness");
            assert_eq!(out["state"]["ground_shadow_brightness"], 0);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:234"],
        args: r#"{"op":"display.set","fps_limit":"unlimited"}"#,
        check: |out| assert_eq!(out["state"]["fps_limit"], "unlimited"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:235"],
        before: &[r#"{"op":"display.set","fps_limit":60}"#],
        args: r#"{"op":"display.set","fps_limit":30}"#,
        check: |out| assert_eq!(out["state"]["fps_limit"], 30),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:236"],
        args: r#"{"op":"display.set","fps_limit":60}"#,
        check: |out| assert_eq!(out["state"]["fps_limit"], 60),
        ..Case::EDIT
    },
    Case {
        rows: &[
            "menu:214", "key:V", "menu:277", "menu:298", "menu:287", "menu:299", "ctl:552",
        ],
        args: r#"{"op":"display.set","transparent_models":true,"antialias":false,"mipmap":false,
            "wireframe":true,"low_power":true}"#,
        check: |out| {
            let state = &out["state"];
            for (name, on) in [
                ("transparent_models", true),
                ("antialias", false),
                ("mipmap", false),
                ("wireframe", true),
                ("low_power", true),
            ] {
                assert_eq!(state[name], on, "{name}");
            }
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:283", "key:Shift+V"],
        args: r#"{"op":"display.set","hide_models":true}"#,
        check: |out| assert_eq!(out["not_effective"][0]["field"], "hide_models"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:264"],
        args: r#"{"op":"display.set","rigid_bodies":true}"#,
        check: |out| assert_eq!(out["state"]["rigid_bodies"], true),
        ..Case::EDIT
    },
];

const SWING: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx"];

fn swing(name: &str) -> (Scratch, Session) {
    let scratch = Scratch::new(name, SWING);
    let session = open(&scratch, &scratch.0.join("swing600.pmm"));
    (scratch, session)
}

fn set(name: &str, value: Value) -> Value {
    json!({ "op": "display.set", name: value })
}

fn play(session: &mut Session, args: Value) -> Value {
    let mut op = args;
    op["op"] = "playback.set".into();
    done(session, json!([op]))[0].clone()
}

fn advance(session: &mut Session, frames: u32, fps: f32) -> Value {
    let op = json!({ "op": "playback.advance", "frames": frames, "fps": fps });
    done(session, json!([op]))[0].clone()
}

/// The code and the place of the only error of `op`.
fn no(session: &mut Session, op: Value) -> (String, String) {
    let answer = edit(session, json!([op]));
    let (code, at) = refused(&answer);
    (code.into(), at.into())
}

fn bits(on: bool) -> [bool; 7] {
    [on; 7]
}

/// The switches that no document holds.
fn switches(session: &Session) -> [bool; 7] {
    let (editor, egui) = session.scene().unwrap();
    let o = view::options(egui, editor);
    [
        o.transparent_models,
        o.hide_models,
        o.wireframe,
        !o.antialias,
        !o.mipmap,
        o.low_power,
        physics::bodies_shown(egui, editor),
    ]
}

/// All of what `display.set` can change.
fn everything() -> Value {
    json!({ "op": "display.set", "information": true, "coordinate_axis": false,
        "ground_shadow": false, "ground_shadow_brightness": 1.25,
        "ground_shadow_transparent": false, "self_shadow": false, "outline_color": [1, 1, 1],
        "fps_limit": 60, "transparent_models": true, "hide_models": true, "wireframe": true,
        "antialias": false, "mipmap": false, "low_power": true, "rigid_bodies": true })
}

/// What a person sees of it, in the document and in the window.
fn shown(session: &Session) -> (Vec<u8>, bool, String, [bool; 7]) {
    let (editor, egui) = session.scene().unwrap();
    let options = format!("{:?}", view::options(egui, editor));
    (saved(session), editor.modified, options, switches(session))
}

#[test]
fn a_display_that_fails_or_is_tried_changes_no_window() {
    let (_scratch, mut session) = swing("display-fails");
    let before = shown(&session);
    let ops = json!([everything(), { "op": "model.delete", "model": "m9" }]);
    let answer = edit(&mut session, ops);
    assert_eq!(answer["applied"], false, "{answer}");
    assert_eq!(refused(&answer), ("NOT_FOUND", "model"));
    assert_eq!(shown(&session), before);
    let tried = session.call(
        Verb::Edit,
        &json!({ "ops": [everything()], "dry_run": true }),
    );
    let result = &tried["results"][0];
    assert_eq!(result["changed"], true, "{tried}");
    assert_eq!(result["state"]["rigid_bodies"], true);
    assert_eq!(shown(&session), before);

    // The later one sees the earlier one, and one that changes nothing says so.
    let out = done(&mut session, json!([everything(), everything()]));
    assert_eq!(
        (&out[0]["changed"], &out[1]["changed"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(out[0]["state"], out[1]["state"]);
    assert_eq!(switches(&session), bits(true));
    let (editor, egui) = session.scene().unwrap();
    let o = view::options(egui, editor);
    assert_eq!(
        (
            o.ground_shadow_gray,
            o.ground_shadow_position,
            &*o.ground_shadow_text
        ),
        (1.25, 125, "1.25")
    );
    assert!(editor.modified);
}

/// The way back takes the values of the document, also in the menus of the window, and leaves the
/// others.
#[test]
fn the_way_back_leaves_the_switches_of_the_window() {
    let (_scratch, mut session) = swing("display-back");
    let menu = |session: &Session| {
        let (editor, egui) = session.scene().unwrap();
        let o = view::options(egui, editor);
        (
            o.info,
            o.axes,
            o.ground_shadow,
            o.ground_shadow_transparent,
            o.self_shadow,
            o.fps_limit,
        )
    };
    let (bytes, first) = (saved(&session), menu(&session));
    done(&mut session, json!([everything()]));
    let whole = json!({ "start_frame": 5, "stop_frame": 50, "from_current": true,
        "stop_at_playhead": true, "loop": true });
    play(&mut session, whole);
    assert_eq!(menu(&session), (true, false, false, false, false, 60.0));
    assert!(saved(&session) != bytes);
    let out = done(
        &mut session,
        json!([{ "op": "history.restore", "revision": 1 }]),
    );
    assert_eq!(out[0]["restored"], 2);
    assert!(saved(&session) == bytes);
    assert_eq!(menu(&session), first);
    assert_eq!(switches(&session), bits(true));
    let options = session.scene().unwrap().0.options;
    assert_eq!((options.start_frame, options.looped), (0, false));
}

/// Hidden models show themselves in two cases, and the answer names the one it is.
#[test]
fn hidden_models_need_a_playback_and_a_shadow() {
    let (scratch, mut session) = swing("display-hidden");
    let hide = |session: &mut Session| {
        let out = done(session, json!([set("hide_models", json!(true))]));
        let idle = out[0]["not_effective"].as_array().unwrap();
        idle.first()
            .map(|i| i["reason"].as_str().unwrap().to_owned())
    };
    assert!(hide(&mut session).unwrap().contains("再生中か"));
    play(&mut session, json!({ "playing": true }));
    assert_eq!(hide(&mut session), None);
    done(&mut session, json!([set("self_shadow", json!(false))]));
    assert!(hide(&mut session).unwrap().contains("セルフ影"));

    // Without a tool that selects, they hide at rest too. The shadow is that of the frame on screen.
    for (mode, hidden) in [(0, false), (1, false), (2, true), (3, true), (4, true)] {
        let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
        for (frame, mode) in [(0, 1), (10, 0)] {
            let distance = 0.01;
            for command in [
                Command::SelectCameraMode,
                Command::SetFrame(frame),
                Command::SetSelfShadow { mode, distance },
                Command::RegisterGlobalKeys(vec![GlobalTrack::SelfShadow]),
            ] {
                editor.apply(command).unwrap();
            }
        }
        editor.apply(Command::SetEditMode(mode)).unwrap();
        editor.seek(0).unwrap();
        editor.pump(0).unwrap();
        let mut session = Session::over(editor, Access::default());
        assert_eq!(hide(&mut session).is_none(), hidden, "{mode}");
        play(&mut session, json!({ "playing": true }));
        advance(&mut session, 9, 30.0);
        assert_eq!(hide(&mut session), None);
        advance(&mut session, 3, 30.0);
        assert!(hide(&mut session).unwrap().contains("セルフ影"));
    }
}

/// Every bone and every body, to the bit.
fn poses(editor: &Editor) -> String {
    let physics = &editor.physics;
    let bones = physics.scene.models.iter().map(|m| &m.bones);
    let bones: Vec<_> = bones.collect();
    format!("{bones:?} {:?}", physics.body_poses())
}

/// The poses of a window whose passes come at the same times, however the calls divide them and
/// whatever may be edited in between.
#[test]
fn an_advance_is_the_playing_of_the_window() {
    for (range, fps, steps) in [
        (json!({}), 30.0, vec![30]),
        (json!({}), 60.0, vec![60]),
        (json!({}), 50.0, vec![1; 50]),
        (
            json!({ "start_frame": 20, "stop_frame": 30, "loop": true }),
            50.0,
            vec![7, 20, 14],
        ),
        (
            json!({ "start_frame": 580, "stop_at_playhead": true }),
            50.0,
            vec![50],
        ),
        (json!({ "from_current": true }), 30.0, vec![3, 3, 3]),
    ] {
        let scratch = Scratch::new("advance", SWING);
        let path = scratch.0.join("swing600.pmm");
        let mut session = open(&scratch, &path);
        let mut window = Editor::open(&path).unwrap();
        window.pump(0).unwrap();
        assert!(poses(&window) == poses(session.scene().unwrap().0));

        let mut args = range.clone();
        args["playing"] = true.into();
        play(&mut session, args);
        let number = |name: &str| range[name].as_i64().unwrap_or(0) as i32;
        let o = &mut window.options;
        o.looped = range["loop"] == true;
        o.stop_at_playhead = range["stop_at_playhead"] == true;
        o.from_current = range["from_current"] == true;
        o.start_frame = number("start_frame");
        o.stop_frame = range["stop_frame"]
            .as_i64()
            .map_or(o.stop_frame, |f| f as i32);
        window.toggle_play(0).unwrap();

        let (mut now, mut last) = (0, Value::Null);
        for (n, count) in steps.iter().enumerate() {
            let tried = session.call(
                Verb::Edit,
                &json!({ "ops": [{ "op": "playback.advance", "frames": count, "fps": fps }],
                    "dry_run": true }),
            );
            last = advance(&mut session, *count, fps as f32);
            assert_eq!(tried["results"][0], last, "{range}");
            let from = now;
            for i in 1..=*count {
                if !window.playing() {
                    break;
                }
                now = from + (f64::from(i) * 1000.0 / fps).ceil() as u64;
                window.pump(now).unwrap();
            }
            let (editor, _) = session.scene().unwrap();
            assert_eq!(
                (&last["frame"], &last["playing"]),
                (&json!(window.shown_frame()), &json!(window.playing()))
            );
            assert!(poses(editor) == poses(&window), "{range} {fps} {n}");
            if !window.playing() {
                continue;
            }
            done(&mut session, json!([set("wireframe", json!(n % 2 == 0))]));
            done(&mut session, json!([set("information", json!(n % 2 == 0))]));
            let (editor, _) = session.scene().unwrap();
            assert!(poses(editor) == poses(&window), "{range} {fps} {n}, edited");
        }
        assert!(poses(&window) != poses(&Editor::open(&path).unwrap()));
        let looped = if range["loop"] == true { 2 } else { 0 };
        assert_eq!(
            last["looped"].as_i64().unwrap().min(looped),
            looped.min(1),
            "{last}"
        );
        if range["start_frame"] == 580 {
            // 19 frames and the pass beyond them.
            assert_eq!(
                last,
                json!({ "changed": true, "frame": 599, "looped": 0, "playing": false,
                    "seconds": 0.64, "warnings": [] })
            );
        }
    }
}

/// One frame a call shows every frame, and any division of the calls is the same time.
#[test]
fn a_frame_a_call_leaves_no_frame_out() {
    let (_scratch, mut session) = swing("advance-single");
    // The time before the start is no part of the playback.
    advance(&mut session, 1, 30.0);
    play(&mut session, json!({ "playing": true }));
    let mut seconds = 0.0;
    for frame in 1..=100 {
        let out = advance(&mut session, 1, 30.0);
        seconds += out["seconds"].as_f64().unwrap();
        assert_eq!(out["frame"], frame);
    }
    assert!((seconds - 3.334).abs() < 1e-6, "{seconds}");
    // What is only tried takes no time.
    let trial = json!({ "ops": [{ "op": "playback.advance", "frames": 1 }], "dry_run": true });
    session.call(Verb::Edit, &trial);
    for tens in 11..=50 {
        assert_eq!(advance(&mut session, 10, 30.0)["frame"], tens * 10);
    }
    play(&mut session, json!({ "playing": false }));

    // After the jump back it goes on frame by frame, in one call or in many.
    let range = json!({ "start_frame": 20, "stop_frame": 31, "loop": true, "playing": true });
    play(&mut session, range);
    let frames = (0..36).map(|_| advance(&mut session, 1, 30.0)["frame"].clone());
    let round: Vec<_> = (21..31).chain([20]).collect();
    let rounds = round.iter().cycle().take(36);
    assert_eq!(
        frames.collect::<Vec<_>>(),
        rounds.map(|f| json!(f)).collect::<Vec<_>>()
    );
    play(&mut session, json!({ "playing": false }));
    play(&mut session, json!({ "playing": true }));
    let out = advance(&mut session, 36, 30.0);
    assert_eq!((&out["frame"], &out["looped"]), (&json!(23), &json!(3)));

    // At rest too.
    play(&mut session, json!({ "playing": false }));
    let seconds = (0..30).map(|_| advance(&mut session, 1, 30.0)["seconds"].as_f64().unwrap());
    assert!((seconds.sum::<f64>() - 1.0).abs() < 0.0011);
}

/// The end frame itself may be passed before it shows, as in the window. The help says to put the
/// end one frame later, and then it always shows.
#[test]
fn an_end_one_frame_later_shows_the_last_frame() {
    let (_scratch, mut session) = swing("advance-end");
    for looped in [false, true] {
        for last in [1, 2, 3, 10, 39] {
            let range = json!({ "stop_frame": last + 1, "loop": looped, "playing": true });
            play(&mut session, range);
            for frame in 1..=last {
                let out = advance(&mut session, 1, 30.0);
                assert_eq!(
                    (&out["frame"], &out["playing"], &out["looped"]),
                    (&json!(frame), &json!(true), &json!(0)),
                    "{last}"
                );
            }
            play(&mut session, json!({ "playing": false }));
        }
        let range = json!({ "stop_frame": 39, "loop": looped, "playing": true });
        play(&mut session, range);
        assert_eq!(advance(&mut session, 38, 30.0)["frame"], 38);
        let out = advance(&mut session, 1, 30.0);
        assert_eq!(
            (&out["frame"], &out["playing"], &out["looped"]),
            (&json!(0), &json!(looped), &json!(i32::from(looped)))
        );
        play(&mut session, json!({ "playing": false }));
    }
}

/// Without a playback the hair goes on, and the frame stays.
#[test]
fn time_goes_by_at_rest_too() {
    let (scratch, mut session) = swing("advance-rest");
    let mut window = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
    window.pump(0).unwrap();
    let before = saved(&session);
    let out = advance(&mut session, 90, 30.0);
    assert_eq!(
        (&out["frame"], &out["seconds"], &out["playing"]),
        (&json!(0), &json!(3), &json!(false))
    );
    for i in 1..=90 {
        window
            .pump((f64::from(i) * 1000.0 / 30.0).ceil() as u64)
            .unwrap();
    }
    let (editor, _) = session.scene().unwrap();
    assert!(poses(editor) == poses(&window));
    assert!(saved(&session) == before && !editor.modified);
}

/// What the window greys out while it plays is refused, and the rest goes on.
#[test]
fn a_playing_scene_takes_only_what_the_window_does() {
    let mut files = SWING.to_vec();
    files.extend([
        "golden2/cube.bmp",
        "media/wav/pcm16_mono_11025.wav",
        "swing600.vmd",
    ]);
    let scratch = Scratch::new("while-playing", &files);
    let mut session = open(&scratch, &scratch.0.join("swing600.pmm"));
    let picture = scratch.0.join("cube.bmp");
    done(
        &mut session,
        json!([{ "op": "background.set", "picture": picture }]),
    );
    play(&mut session, json!({ "playing": true }));
    advance(&mut session, 10, 30.0);
    let (before, still) = (shown(&session), poses(session.scene().unwrap().0));

    let wave = scratch.0.join("pcm16_mono_11025.wav");
    let playing = |at: &str| ("PLAYING".to_owned(), at.to_owned());
    for (op, at) in [
        (
            json!({ "op": "background.set", "picture": picture, "black": true }),
            "picture",
        ),
        (json!({ "op": "background.set", "movie": picture }), "movie"),
        (
            json!({ "op": "audio.set", "path": wave, "volume": 3 }),
            "path",
        ),
        (
            json!({ "op": "playback.set", "start_frame": 3, "loop": true }),
            "start_frame",
        ),
        (
            json!({ "op": "playback.set", "playing": true, "stop_frame": 3 }),
            "stop_frame",
        ),
        (
            json!({ "op": "playback.set", "from_current": true }),
            "from_current",
        ),
        (
            json!({ "op": "playback.set", "stop_at_playhead": true }),
            "stop_at_playhead",
        ),
    ] {
        assert_eq!(no(&mut session, op.clone()), playing(at), "{op}");
    }
    let motion = json!([{ "op": "motion.load", "path": scratch.0.join("swing600.vmd"),
        "model": "m1" }]);
    for ops in [motion, json!([{ "op": "history.restore", "revision": 1 }])] {
        let answer = edit(&mut session, ops);
        assert_eq!(answer["errors"][0]["code"], "PLAYING", "{answer}");
    }
    assert_eq!(shown(&session), before);

    let out = done(
        &mut session,
        json!([
            everything(),
            { "op": "background.set", "picture_visible": false, "black": true,
                "screen_capture": "full" },
            { "op": "audio.set", "volume": 30, "muted": true, "play_on_seek": false },
            { "op": "keys.options", "physics": false, "auto_interpolation": false },
        ]),
    );
    audio::set_muted(false);
    for i in 0..4 {
        assert_eq!(out[i]["changed"], true, "{out}");
    }
    let out = play(&mut session, json!({ "loop": true }));
    assert_eq!(
        (
            &out["changed"],
            &out["state"]["playing"],
            &out["state"]["frame"]
        ),
        (&json!(true), &json!(true), &json!(10))
    );
    assert!(poses(session.scene().unwrap().0) == still);
    assert_eq!(advance(&mut session, 5, 30.0)["frame"], 15);
    // Back at rest they work as ever.
    play(&mut session, json!({ "playing": false }));
    done(&mut session, json!([{ "op": "audio.set", "path": wave }]));
}

#[test]
fn playing_starts_and_stops_as_asked() {
    let (_scratch, mut session) = swing("play");
    let frame = |session: &Session| session.scene().unwrap().0.current_frame();
    let out = play(&mut session, json!({ "playing": false }));
    assert_eq!(out["changed"], false);
    let out = play(&mut session, json!({ "stop_frame": 0 }));
    assert_eq!(
        (&out["state"]["stop_frame"], &out["state"]["end_frame"]),
        (&json!(0), &json!(599))
    );
    play(&mut session, json!({ "start_frame": 30, "playing": true }));
    assert_eq!(
        play(&mut session, json!({ "playing": true }))["changed"],
        false
    );
    advance(&mut session, 12, 30.0);
    play(&mut session, json!({ "playing": false }));
    assert_eq!(frame(&session), 0);

    // The settings hold for the stop that comes with them.
    play(&mut session, json!({ "playing": true }));
    advance(&mut session, 13, 30.0);
    let stop = json!({ "op": "playback.set", "playing": false, "stop_at_playhead": true,
        "start_frame": 7, "stop_frame": 5 });
    let before = saved(&session);
    let tried = session.call(Verb::Edit, &json!({ "ops": [stop], "dry_run": true }));
    assert!(saved(&session) == before && session.scene().unwrap().0.playing());
    let out = done(&mut session, json!([stop]));
    assert_eq!(tried["results"], out);
    assert_eq!(out[0]["state"]["frame"], 43);
    assert_eq!(warned(&out[0]), ["EMPTY_RANGE"]);
    assert_eq!(frame(&session), 43);
    // The end is that of the last key, too.
    for (start, stop, empty) in [(599, 0, false), (600, 0, true), (600, 600, false)] {
        let out = play(
            &mut session,
            json!({ "start_frame": start, "stop_frame": stop }),
        );
        assert_eq!(warned(&out).len(), usize::from(empty), "{out}");
    }
    play(&mut session, json!({ "start_frame": 7 }));

    // From the current frame, and the whole of it in one try.
    let start = json!({ "op": "playback.set", "playing": true, "from_current": true,
        "stop_frame": 0 });
    let tried = session.call(Verb::Edit, &json!({ "ops": [start], "dry_run": true }));
    assert!(!session.scene().unwrap().0.playing());
    let out = done(&mut session, json!([start]));
    assert_eq!(
        (&tried["results"], &out[0]["state"]["frame"]),
        (&out, &json!(43))
    );
    let alone = edit(&mut session, json!([start, everything()]));
    assert_eq!(refused(&alone).0, "BAD_ARGS");
}

/// A camera track that no file has: the playback fails, and the scene is there again.
#[test]
fn a_playback_that_fails_brings_the_scene_back() {
    let scratch = Scratch::new("play-fails", SWING);
    let start = |broken: bool| {
        let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
        for frame in [30, 60, 90] {
            for command in [
                Command::SelectCameraMode,
                Command::SetFrame(frame),
                Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]),
            ] {
                editor.apply(command).unwrap();
            }
        }
        editor.seek(0).unwrap();
        editor.pump(0).unwrap();
        editor.options.stop_at_playhead = true;
        if broken {
            let index = editor.doc.pmm.camera.track(0).nth(1).unwrap().next;
            editor.doc.pmm.camera.get_mut(index).unwrap().previous = 77;
        }
        Session::over(editor, Access::default())
    };
    play(&mut start(false), json!({ "playing": true }));
    let mut session = start(true);
    let before = saved(&session);
    // Past the broken key it does not even start, and the range is as it was.
    let late = json!({ "op": "playback.set", "playing": true, "start_frame": 80 });
    let look = |session: &mut Session| {
        let read = json!({ "reads": [{ "op": "history.list" }] });
        session.call(Verb::Read, &read)
    };
    let read = look(&mut session);
    let answer = edit(&mut session, json!([late]));
    assert_eq!(answer["applied"], false, "{answer}");
    assert!(!session.scene().unwrap().0.playing());
    assert!(saved(&session) == before);
    // It left no revision, and the agent still knows what is there.
    assert_eq!(look(&mut session), read);
    let range = json!({ "op": "playback.set", "start_frame": 5 });
    let ops = json!({ "ops": [range], "base": read["base"] });
    let answer = session.call(Verb::Edit, &ops);
    assert_eq!(answer["ok"], true, "{answer}");
    play(&mut session, json!({ "start_frame": 0 }));
    play(&mut session, json!({ "playing": true }));
    let answer = edit(
        &mut session,
        json!([{ "op": "playback.advance", "frames": 60 }]),
    );
    let error = &answer["errors"][0];
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .ends_with("再生は止めました"),
        "{answer}"
    );
    let (editor, _) = session.scene().unwrap();
    assert!(!editor.playing() && editor.current_frame() == 0);
    assert!(saved(&session) == before);
}

#[test]
fn nothing_plays_or_stops_under_the_hand_of_a_person() {
    let scratch = Scratch::new("play-held", SWING);
    for playing in [false, true] {
        let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
        if playing {
            editor.toggle_play(0).unwrap();
        }
        editor.held = true;
        let mut session = Session::over(editor, Access::default());
        let before = shown(&session);
        for op in [
            json!({ "op": "playback.set", "playing": !playing }),
            json!({ "op": "playback.advance", "frames": 1 }),
            everything(),
        ] {
            let answer = edit(&mut session, json!([op]));
            assert_eq!(answer["errors"][0]["code"], "UI_BUSY", "{answer}");
        }
        assert_eq!(shown(&session), before);
        assert_eq!(session.scene().unwrap().0.playing(), playing);
    }
}
