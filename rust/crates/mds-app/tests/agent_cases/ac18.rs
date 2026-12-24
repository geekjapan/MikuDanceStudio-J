//! What the person sees selected, and the frame on screen. `ui_dialog` holds them against the
//! timeline, the panels and the keys of the window.

use super::ac10::read;
use super::ac12::{done, edit, refused, saved, warned};
use super::{Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::{Command, ModelFile, Track};
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The rows of the timeline are those of a window, which no case has.
pub const ELSEWHERE: &[Elsewhere] = &[Elsewhere {
    row: "mouse:timeline-name-click",
    op: "selection.set",
    why: "needs a window: ui_dialog::agent::selection::rows_are_those_of_the_timeline and rows_of_morphs_are_those_of_the_timeline",
}];

const FILES: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx", "accessory/cube.x"];
const CUBE: &str = r#"{"op":"accessory.load","path":"{dir}/cube.x","as":"box"}"#;
const SECOND: &str = r#"{"op":"accessory.load","path":"{dir}/cube.x","as":"lid"}"#;

fn does(editor: &mut Editor, commands: impl IntoIterator<Item = Command>) {
    for command in commands {
        editor.apply(command).unwrap();
    }
}

fn select_model(editor: &mut Editor, i: usize) {
    let slot = editor.doc.pmm.models[i].slot;
    does(editor, [Command::SelectModel(slot)]);
}

/// On the first model at frame 100, with two bones and two keys selected.
fn model(editor: &mut Editor) {
    select_model(editor, 0);
    let (track, from, to) = (Track::Bone(1), 100, 200);
    let commands = [
        Command::ClearKeySelection,
        Command::SetFrame(100),
        Command::SelectBones(vec![1, 2]),
        Command::SelectKeys { track, from, to },
    ];
    does(editor, commands);
}

/// In camera mode at frame 100, with the first model selected in the list.
fn camera(editor: &mut Editor) {
    model(editor);
    does(
        editor,
        [Command::ClearKeySelection, Command::SelectCameraMode],
    );
}

/// On the second model, with a morph for each of the four lists, and none selected.
fn morphs(editor: &mut Editor) {
    select_model(editor, 1);
    if let ModelFile::Pmx(file) = &mut editor.doc.models[1] {
        let morphs = &mut Arc::make_mut(file).morphs;
        (1..).zip(morphs).for_each(|(n, m)| m.panel = n);
    }
    editor.doc.pmm.models[1].selection.selected_morphs = [-1; 4];
    does(editor, [Command::ClearKeySelection]);
}

/// A pose without a key on bone 3.
fn posed(editor: &mut Editor) {
    model(editor);
    let pose = Command::SetBonePose {
        bone: 3,
        translation: [0.0; 3],
        rotation: [0.0, 0.6, 0.0, 0.8],
    };
    does(editor, [pose]);
}

const MODEL: Case = Case {
    person: Some(model),
    ..Case::EDIT
};
const CAMERA: Case = Case {
    person: Some(camera),
    ..Case::EDIT
};
const MORPHS: Case = Case {
    person: Some(morphs),
    ..Case::EDIT
};
const POSED: Case = Case {
    person: Some(posed),
    ..Case::EDIT
};
const BOXES: Case = Case {
    files: FILES,
    before: &[CUBE, SECOND],
    ..CAMERA
};

/// One operation whose result has `$want` at the pointer `$at`.
macro_rules! gives {
    ($of:expr; $rows:expr, $args:expr, $at:literal => $want:tt) => {
        Case {
            rows: &$rows,
            args: $args,
            check: |out| assert_eq!(out.pointer($at), Some(&json!($want)), "{out}"),
            ..$of
        }
    };
}

pub const CASES: &[Case] = &[
    // Bone 1 has four keys and bone 2 two in that range.
    gives!(MODEL; ["ctl:415", "ctl:425", "ctl:426", "ctl:434"],
        r##"{"op":"selection.set","keys":{"tracks":["bone:#1","bone:#2"],"from":100,"to":400},"mode":"replace_tracks"}"##,
        "/keys_total" => 6),
    // Those of bones 1, 4 and others at 100 and 200.
    gives!(MODEL; ["ctl:416"], r#"{"op":"selection.set","same_frames":true}"#,
        "/keys_total" => 5),
    gives!(MODEL; ["key:Up"], r##"{"op":"selection.set","bones":["#1"]}"##,
        "/bones" => ["センター"]),
    gives!(MODEL; ["key:Down"], r##"{"op":"selection.set","bones":["#3"]}"##,
        "/primary_bone" => "首"),
    gives!(MODEL; ["mouse:timeline-cell-click"],
        r##"{"op":"selection.set","keys":{"tracks":["bone:#2"],"frames":[150]}}"##,
        "/keys_total" => 1),
    gives!(MODEL; ["mouse:timeline-cell-click"], r#"{"op":"selection.set","keys":null}"#,
        "/keys_total" => 0),
    gives!(MODEL; ["mouse:bone-pick"], r##"{"op":"selection.set","bones":["#4"]}"##,
        "/primary_bone" => "頭"),
    gives!(MODEL; ["mouse:bone-box-select"],
        r##"{"op":"selection.set","bones":["#3","#4"],"primary_bone":"#1","mode":"add"}"##,
        "/primary_bone" => "センター"),
    gives!(CAMERA; ["mouse:rmb-dblclick", "ctl:436", "ctl:536", "key:Tab", "key:Shift+Tab", "key:VK226"],
        r#"{"op":"selection.set","target":"m2"}"#, "/target" => "m2"),
    // Model mode has another direction of the light than its key.
    gives!(MODEL; ["ctl:436", "ctl:536"],
        r#"{"op":"selection.set","target":"camera","discard_unregistered":true}"#,
        "/dropped" => ["light"]),
    gives!(CAMERA; ["menu:237"],
        r#"{"op":"selection.set","keys":{"tracks":["camera"]},"mode":"add"}"#, "/keys_total" => 1),
    gives!(CAMERA; ["menu:238"],
        r#"{"op":"selection.set","keys":{"tracks":["light"]},"mode":"add"}"#, "/keys_total" => 2),
    gives!(CAMERA; ["menu:239"],
        r#"{"op":"selection.set","keys":{"tracks":["shadow"]},"mode":"add"}"#, "/keys_total" => 2),
    gives!(CAMERA; ["menu:240"],
        r#"{"op":"selection.set","keys":{"tracks":["gravity"]},"mode":"add"}"#, "/keys_total" => 1),
    gives!(BOXES; ["menu:241"],
        r#"{"op":"selection.set","keys":{"tracks":["accessory:*"]},"mode":"add"}"#, "/keys_total" => 2),
    gives!(MODEL; ["menu:217"],
        r#"{"op":"selection.set","keys":{"tracks":["bone:*"]},"mode":"add"}"#, "/keys_total" => 70),
    gives!(MODEL; ["menu:218"],
        r#"{"op":"selection.set","keys":{"tracks":["display"]},"mode":"add"}"#, "/keys_total" => 6),
    gives!(MORPHS; ["menu:220"],
        r#"{"op":"selection.set","keys":{"tracks":["morph:*"]},"mode":"add"}"#, "/changed" => true),
    gives!(MODEL; ["menu:273"],
        r##"{"op":"selection.set","bones":["@physics"],"primary_bone":"#7"}"##,
        "/bones" => ["髪1", "髪2", "髪3"]),
    gives!(MODEL; ["menu:274"],
        r#"{"op":"selection.set","keys":{"tracks":["bone:@physics"],"physics":true}}"#,
        "/changed" => true),
    Case {
        before: &[r#"{"op":"selection.set","tool":"move"}"#],
        ..gives!(MODEL; ["ctl:490"], r#"{"op":"selection.set","tool":"select"}"#, "/tool" => "select")
    },
    gives!(MODEL; ["ctl:491"], r#"{"op":"selection.set","tool":"box"}"#, "/tool" => "box"),
    gives!(MODEL; ["ctl:492", "key:Z"], r#"{"op":"selection.set","tool":"move"}"#, "/tool" => "move"),
    gives!(MODEL; ["ctl:493", "key:X"], r#"{"op":"selection.set","tool":"rotate"}"#,
        "/tool" => "rotate"),
    gives!(MODEL; ["key:C", "mouse:rmb-dblclick"], r#"{"op":"selection.set","tool":"none"}"#,
        "/tool" => "none"),
    gives!(MODEL; ["ctl:494", "key:A"],
        r#"{"op":"selection.set","bones":["@operable"],"mode":"add","tool":"select"}"#,
        "/changed" => true),
    gives!(POSED; ["ctl:501", "key:S"],
        r#"{"op":"selection.set","bones":["@unregistered"],"primary_bone":null,"tool":"select"}"#,
        "/bones" => ["首"]),
    gives!(MORPHS; ["ctl:504", "ctl:507", "ctl:508"],
        r##"{"op":"selection.set","morphs":{"eyebrow":"#0"}}"##, "/morphs/eyebrow" => "まばたき"),
    gives!(MORPHS; ["ctl:509", "ctl:512", "ctl:513"],
        r#"{"op":"selection.set","morphs":{"eye":"あ"}}"#, "/morphs/eye" => "あ"),
    gives!(MORPHS; ["ctl:514", "ctl:517", "ctl:518"],
        r#"{"op":"selection.set","morphs":{"lip":"い"}}"#, "/morphs/lip" => "い"),
    gives!(MORPHS; ["ctl:519", "ctl:522", "ctl:523"],
        r#"{"op":"selection.set","morphs":{"other":"う"}}"#, "/morphs/other" => "う"),
    gives!(BOXES; ["ctl:471"], r#"{"op":"selection.set","accessory":"lid"}"#, "/accessory" => "a2"),
    gives!(MODEL; ["ctl:417", "ctl:553", "ctl:554", "key:G"], r#"{"op":"timeline.seek","to":137}"#,
        "/frame" => 137),
    gives!(MODEL; ["ctl:418", "key:Left"], r#"{"op":"timeline.seek","to":{"step":-1}}"#,
        "/frame" => 99),
    gives!(MODEL; ["ctl:419", "key:Right"], r#"{"op":"timeline.seek","to":{"step":3}}"#,
        "/frame" => 103),
    gives!(MODEL; ["ctl:532", "key:Ctrl+Right"],
        r#"{"op":"timeline.seek","to":{"key":"next","tracks":"selected_rows"}}"#, "/frame" => 150),
    gives!(MODEL; ["ctl:533", "key:Ctrl+Left"],
        r#"{"op":"timeline.seek","to":{"key":"previous","tracks":["bone:#3"]},"model":"m1"}"#,
        "/frame" => 0),
    gives!(MODEL; ["ctl:558"], r#"{"op":"timeline.seek","to":"first"}"#, "/frame" => 0),
    gives!(MODEL; ["ctl:559"], r#"{"op":"timeline.seek","to":"last"}"#, "/frame" => 599),
    gives!(MODEL; ["mouse:timeline-frame-strip-click"],
        r#"{"op":"timeline.seek","to":33,"keep_bone_selection":true}"#, "/frame" => 33),
    gives!(POSED; ["mouse:timeline-dblclick"],
        r#"{"op":"timeline.seek","to":100,"keep_bone_selection":true,"discard_unregistered":true}"#,
        "/unregistered_lost" => [{ "model": "m1", "tracks": ["bone:首"] }]),
];

fn scene(name: &str, person: fn(&mut Editor)) -> (Scratch, Session) {
    let scratch = Scratch::new(name, FILES);
    let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
    person(&mut editor);
    let session = Session::over(editor, Access::within([&scratch.0]).unwrap());
    (scratch, session)
}

fn set(mut args: Value) -> Value {
    args["op"] = "selection.set".into();
    args
}

fn seek(mut args: Value) -> Value {
    args["op"] = "timeline.seek".into();
    args
}

fn one(session: &mut Session, op: Value) -> Value {
    done(session, json!([op]))[0].clone()
}

fn frame(session: &Session) -> u32 {
    session.scene().unwrap().0.current_frame()
}

fn got(session: &mut Session) -> Value {
    read(session, json!([{ "op": "selection.get", "limit": 1000 }]))[0].clone()
}

/// The marked frames by track.
fn marks(session: &mut Session) -> BTreeMap<String, Value> {
    let keys = got(session)["keys"].clone();
    let keys = keys.as_array().unwrap().iter();
    keys.map(|k| (k["track"].as_str().unwrap().into(), k["frames"].clone()))
        .collect()
}

/// What each way does to the bones and to the marks that are there. `model` leaves bones 1 and 2
/// selected and the keys of bone 1 at 100 and 200 marked.
#[test]
fn a_mode_says_what_becomes_of_the_rest() {
    let (one_, two, three, four) = ("センター", "上半身", "首", "頭");
    for (mode, bones, left, primary) in [
        (
            "replace",
            json!(["#3", "#1"]),
            json!([one_, three]),
            json!(three),
        ),
        ("replace", json!([]), json!([]), json!(null)),
        ("add", json!(["#3"]), json!([one_, two, three]), json!(one_)),
        ("remove", json!(["#2"]), json!([one_]), json!(one_)),
        ("remove", json!(["#1", "#4"]), json!([two]), json!(null)),
    ] {
        let (_files, mut session) = scene("bones", model);
        let out = one(&mut session, set(json!({ "bones": bones, "mode": mode })));
        assert_eq!(
            (&out["bones"], &out["primary_bone"]),
            (&left, &primary),
            "{mode}"
        );
        assert_eq!(got(&mut session)["bones"], left);
    }
    // A set and one bone together, and the first one of the set in the box.
    let (_files, mut session) = scene("bones", model);
    let out = one(&mut session, set(json!({ "bones": ["@physics", "頭"] })));
    assert_eq!(out["bones"], json!([four, "髪1", "髪2", "髪3"]));
    assert_eq!(out["primary_bone"], "髪1");

    // The camera has a key at 0, and the display at 200.
    let keys = json!({ "tracks": ["bone:#1", "bone:#2"], "from": 200, "to": 300 });
    for (mode, first, second, others) in [
        ("replace", json!([200, 300]), json!([300]), false),
        ("replace_tracks", json!([200, 300]), json!([300]), true),
        ("add", json!([100, 200, 300]), json!([300]), true),
        ("remove", json!([100]), json!(null), true),
    ] {
        let (_files, mut session) = scene("marks", model);
        let both = json!({ "tracks": ["camera", "display"], "frames": [0, 200] });
        one(&mut session, set(json!({ "keys": both, "mode": "add" })));
        one(&mut session, set(json!({ "keys": keys, "mode": mode })));
        let now = marks(&mut session);
        let of = |track: &str| now.get(track).cloned().unwrap_or_default();
        assert_eq!(
            (of("bone:センター"), of("bone:上半身")),
            (first, second),
            "{mode}"
        );
        // Only those of the model go with it.
        assert_eq!(now.contains_key("display"), others, "{mode}");
        assert_eq!(of("camera"), json!([0]), "{mode}");
        one(&mut session, set(json!({ "keys": null })));
        assert_eq!(got(&mut session)["keys_total"], 0);
    }
}

/// What makes no sense is refused with its place, and nothing of the rest comes on screen.
#[test]
fn a_selection_comes_whole_or_not_at_all() {
    type Person = fn(&mut Editor);
    let there = json!({ "tracks": ["bone:#1"] });
    let cases: Vec<(Person, Value, (&str, &str))> = vec![
        (
            model,
            json!({ "bones": ["#1"], "mode": "replace_tracks" }),
            ("BAD_ARGS", "mode"),
        ),
        (
            model,
            json!({ "rows": ["display"], "mode": "replace_tracks" }),
            ("BAD_ARGS", "mode"),
        ),
        (
            model,
            json!({ "bones": ["#1"], "rows": ["bone:#2"] }),
            ("BAD_ARGS", "rows"),
        ),
        (
            model,
            json!({ "bones": ["#4"], "rows": ["display"] }),
            ("LIVE_ONLY", "rows"),
        ),
        (
            model,
            json!({ "bones": ["#4", "ない"] }),
            ("NOT_FOUND", "bones[1]"),
        ),
        (
            model,
            json!({ "bones": ["#4"], "primary_bone": "ない" }),
            ("NOT_FOUND", "primary_bone"),
        ),
        (
            model,
            json!({ "bones": ["#4"], "accessory": "a9" }),
            ("NOT_FOUND", "accessory"),
        ),
        (
            model,
            json!({ "bones": ["#4"], "target": "m9" }),
            ("NOT_FOUND", "target"),
        ),
        (
            model,
            json!({ "bones": ["#4"], "keys": { "tracks": ["bone:ない"] } }),
            ("NOT_FOUND", "keys.tracks[0]"),
        ),
        (
            morphs,
            json!({ "bones": ["*"], "morphs": { "eye": "#0" } }),
            ("BAD_ARGS", "morphs.eye"),
        ),
        (
            camera,
            json!({ "keys": there, "tool": "move" }),
            ("BAD_ARGS", "tool"),
        ),
        (
            posed,
            json!({ "bones": ["#4"], "target": "camera" }),
            ("UNREGISTERED_EDITS", ""),
        ),
    ];
    for (person, args, want) in cases {
        let (_files, mut session) = scene("refused", person);
        let was = (saved(&session), got(&mut session));
        let answer = edit(&mut session, json!([set(args.clone())]));
        assert_eq!(refused(&answer), want, "{args}");
        assert_eq!((saved(&session), got(&mut session)), was, "{args}");
    }
    // A scene without a model has nothing to select, and its camera still has keys.
    let empty = |editor: &mut Editor| *editor = Editor::empty();
    let (_files, mut session) = scene("empty", empty);
    let answer = edit(&mut session, json!([set(json!({ "bones": ["*"] }))]));
    assert_eq!(refused(&answer), ("NOT_FOUND", "bones"));
    let keys = json!({ "keys": { "tracks": ["camera"] } });
    assert_eq!(one(&mut session, set(keys))["keys_total"], 1);
}

/// The other operations go by neither the selection nor the frame, and neither of these two
/// operations is an edit: nothing to save, to take back or to read again.
#[test]
fn the_other_operations_do_not_see_them() {
    let edits = json!([
        { "op": "keys.set", "model": "m1", "track": "bone:#3",
            "keys": [{ "frame": 77, "position": [0, 1, 0] }] },
        { "op": "keys.move", "model": "m1", "select": { "tracks": ["bone:#1"], "from": 200 }, "by": 7 },
        { "op": "keys.delete", "model": "m1", "select": { "tracks": ["bone:#2"], "frames": [150] } },
        { "op": "pose.set", "model": "m1", "bones": [{ "bone": "#4", "position": [0, 2, 0] }], "frame": 50 },
    ]);
    let keys = json!([{ "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:*", "display"] }, "limit": 1000 }]);
    let mut results = Vec::new();
    for moves in [
        json!([]),
        json!([
            set(json!({ "target": "m2", "bones": ["*"], "tool": "rotate" })),
            seek(json!({ "to": 321 }))
        ]),
        json!([
            set(json!({ "bones": ["#4"], "keys": { "tracks": ["bone:*"] } })),
            seek(json!({ "to": { "key": "next", "tracks": ["bone:#1"] }, "model": "m1" })),
            set(json!({ "target": "camera", "discard_unregistered": true }))
        ]),
    ] {
        let (_files, mut session) = scene("others", model);
        let see = json!([{ "op": "history.list" }]);
        let before = read(&mut session, see.clone())[0].clone();
        let base = session.call(Verb::Read, &json!({ "reads": see }))["base"].clone();
        for op in moves.as_array().unwrap() {
            one(&mut session, op.clone());
        }
        assert_eq!(read(&mut session, see)[0], before);
        assert!(!session.scene().unwrap().0.modified);
        // What was read before is still what is there.
        let answer = session.call(Verb::Edit, &json!({ "ops": edits, "base": base }));
        assert_eq!(answer["ok"], true, "{answer}");
        results.push(read(&mut session, keys.clone())[0].clone());
    }
    assert!(results[0]["matched"].as_u64().unwrap() > 60);
    assert_eq!(results[1], results[0]);
    assert_eq!(results[2], results[0]);
}

/// Where each way of naming a frame goes, from 100, and what of the bones stays selected.
#[test]
fn a_seek_goes_where_it_says() {
    let key = |key: &str, tracks: Value| json!({ "to": { "key": key, "tracks": tracks } });
    for (mut args, to) in [
        (json!({ "to": 0 }), 0),
        (json!({ "to": "first" }), 0),
        (json!({ "to": "last" }), 599),
        (json!({ "to": { "step": 1 } }), 101),
        (json!({ "to": { "step": -1000 } }), 0),
        // The rows are those of the selected bones, 1 and 2.
        (key("next", json!("selected_rows")), 150),
        (key("previous", json!("selected_rows")), 0),
        (key("next", json!(["bone:#1"])), 200),
        (key("next", json!(["bone:#3"])), 120),
        (key("next", json!(["display"])), 200),
        (key("next", json!(["camera"])), 100),
    ] {
        let model_rows = args["to"]["tracks"][0]
            .as_str()
            .is_some_and(|t| t != "camera");
        if model_rows {
            args["model"] = "m1".into();
        }
        for keep in [false, true] {
            args["keep_bone_selection"] = keep.into();
            let (_files, mut session) = scene("goes", model);
            let answer = one(&mut session, seek(args.clone()));
            assert_eq!(
                (&answer["frame"], frame(&session)),
                (&json!(to), to),
                "{args}"
            );
            assert_eq!(answer["changed"], to != 100, "{args}");
            assert_eq!(answer["unregistered_lost"], json!([]));
            let stays = keep || args["to"]["key"].is_string();
            let bones = if stays {
                json!(["センター", "上半身"])
            } else {
                json!([])
            };
            assert_eq!(got(&mut session)["bones"], bones, "{args}");
        }
    }
    let (_files, mut session) = scene("wrong", model);
    for (args, want) in [
        (json!({ "to": 1, "model": "m1" }), ("BAD_ARGS", "model")),
        (
            json!({ "to": { "key": "next", "tracks": ["camera"] }, "model": "m1" }),
            ("BAD_ARGS", "model"),
        ),
        (
            json!({ "to": { "key": "next", "tracks": ["bone:ない"] }, "model": "m1" }),
            ("NOT_FOUND", "to.tracks[0]"),
        ),
    ] {
        let answer = edit(&mut session, json!([seek(args.clone())]));
        assert_eq!(refused(&answer), want, "{args}: {answer}");
        assert_eq!(frame(&session), 100);
    }
    // No key can stand there, and the box of the window still goes there.
    let out = one(&mut session, seek(json!({ "to": 10_000_000 })));
    assert_eq!(
        (warned(&out), frame(&session)),
        (vec!["BEYOND_KEYS"], 10_000_000)
    );
    let out = one(&mut session, seek(json!({ "to": 9_999_999 })));
    assert_eq!(warned(&out), Vec::<&str>::new());
}

/// What plays is not taken away from the person.
#[test]
fn nothing_moves_while_it_plays() {
    let (_files, mut session) = scene("plays", model);
    one(
        &mut session,
        json!({ "op": "playback.set", "playing": true }),
    );
    for op in [set(json!({ "bones": ["#4"] })), seek(json!({ "to": 5 }))] {
        let answer = edit(&mut session, json!([op]));
        assert_eq!(refused(&answer).0, "PLAYING", "{answer}");
    }
    assert_eq!(got(&mut session)["bones"], json!(["センター", "上半身"]));
}

/// A pose without a key goes only when the caller says so, and what follows sees the keys.
#[test]
fn a_pose_without_a_key_is_not_lost_by_accident() {
    let (_files, mut session) = scene("lost", posed);
    let was = saved(&session);
    let answer = edit(&mut session, json!([seek(json!({ "to": 200 }))]));
    assert_eq!(refused(&answer), ("UNREGISTERED_EDITS", ""));
    assert_eq!(answer["errors"][0]["candidates"], json!(["m1 bone:首"]));
    assert_eq!(saved(&session), was);

    let register = json!({ "op": "keys.register", "model": "m1", "tracks": "unregistered" });
    one(&mut session, register);
    let out = one(&mut session, seek(json!({ "to": 200 })));
    assert_eq!(out["unregistered_lost"], json!([]));

    let (_files, mut session) = scene("lost", posed);
    let sure = json!({ "to": 200, "discard_unregistered": true });
    let out = one(&mut session, seek(sure));
    assert_eq!(
        out["unregistered_lost"],
        json!([{ "model": "m1", "tracks": ["bone:首"] }])
    );
}
