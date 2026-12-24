//! The keys: every track, any frame, without a mark, the clipboard or the frame of the person.

use super::ac10::{open, program, read, renamed};
use super::ac11::args;
use super::{one_model, Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::path::Access;
use mds_formats::pmm::Pmm;
use serde_json::{json, Value};
use std::path::Path;

pub const ELSEWHERE: &[Elsewhere] = &[];

const CAMERA: &[&str] = &["camera3.pmm", "chain8*", "morph4.pmx", "accessory/cube.x"];
const CUBE: &str = r#"{"op":"accessory.load","path":"{dir}/cube.x","as":"box"}"#;

/// `camera3.pmm` for an edit.
const SCENE: Case = Case {
    files: CAMERA,
    project: Some("camera3.pmm"),
    ..Case::EDIT
};

/// `[matched, added, replaced, removed]`
fn counts(out: &Value) -> [u64; 4] {
    ["matched", "added", "replaced", "removed"].map(|name| out[name].as_u64().unwrap())
}

/// In model mode at frame 100, with values that no key has on both models.
fn posed(editor: &mut Editor) {
    let slots: Vec<_> = editor.doc.pmm.models.iter().map(|m| m.slot).collect();
    for command in [
        Command::SelectModel(slots[1]),
        Command::SetFrame(100),
        Command::SelectModel(slots[0]),
        Command::SetFrame(100),
        Command::SelectModel(slots[1]),
        Command::SetMorph {
            morph: 0,
            value: 0.75,
        },
        Command::SetMorph {
            morph: 1,
            value: 0.5,
        },
        Command::SelectModel(slots[0]),
        Command::SelectBones(vec![1]),
        Command::SetBonePose {
            bone: 1,
            translation: [7.0, 8.0, 9.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        },
        Command::SetIkEnabled {
            chain: 0,
            on: false,
        },
    ] {
        editor.apply(command).unwrap();
    }
}

/// In camera mode at frame 100, with values that no key has.
fn lit(editor: &mut Editor) {
    editor.apply(Command::SelectCameraMode).unwrap();
    editor.apply(Command::SetFrame(100)).unwrap();
    let mut camera = editor.doc.camera_controls();
    camera.distance = -12.0;
    for command in [
        Command::SetCamera {
            position: [1.0, 2.0, 3.0],
            rotation: camera.rotation,
            distance: camera.distance,
            fov: 40.0,
            perspective: false,
        },
        Command::SetLight {
            color: [0.25; 3],
            direction: [0.0, -1.0, 0.0],
        },
        Command::SetSelfShadow {
            mode: 2,
            distance: 0.05,
        },
        Command::SetGravity {
            acceleration: 5.0,
            noise: 3,
            direction: [1.0, 0.0, 0.0],
            noise_enabled: true,
        },
    ] {
        editor.apply(command).unwrap();
    }
}

fn one_registered(out: &Value) {
    assert_eq!(
        (&out["matched"], &out["frame"]),
        (&json!(1), &json!(100)),
        "{out}"
    );
    let [_, added, replaced, _] = counts(out);
    assert_eq!(added + replaced, 1, "{out}");
}

const REGISTER: Case = Case {
    person: Some(posed),
    check: one_registered,
    ..SCENE
};
const REGISTER_LIT: Case = Case {
    person: Some(lit),
    check: one_registered,
    ..SCENE
};

pub const CASES: &[Case] = &[
    Case {
        args: r#"{"op":"keys.set","track":"camera","keys":[
            {"frame":300,"position":[1,2,3],"rotation_deg":[10,-20,30],"distance":40,"fov_deg":60,
             "orthographic":true,"parent":{"model":"m1","bone":"頭"},"curve":{"x":[1,2,3,4],"fov":"auto"}},
            {"frame":200,"position":[0,1,2]}]}"#,
        check: |out| {
            assert_eq!(counts(out), [2, 1, 1, 0], "{out}");
            assert_eq!(out["tracks"], json!([{ "track": "camera", "keys": 2 }]));
            assert_eq!(out["last_frame"], 599);
        },
        ..SCENE
    },
    Case {
        args: r##"{"op":"keys.set","model":"m1","track":"display","keys":[{"frame":10,"visible":false,
            "ik":[{"bone":"髪ＩＫ","enabled":false,"chain":0}],
            "outside_parent":[{"bone":"root","parent":{"model":"m2","bone":"#1"}},
                {"bone":"センター","parent":"ground"}]}]}"##,
        check: |out| assert_eq!(counts(out), [1, 1, 0, 0], "{out}"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:229", "key:H"],
        args: r#"{"op":"keys.register","model":"m2","tracks":["morph:*"]}"#,
        check: |out| {
            assert_eq!((&out["matched"], &out["frame"]), (&json!(4), &json!(100)));
        },
        ..REGISTER
    },
    Case {
        args: r#"{"op":"keys.register","model":"m1","tracks":"unregistered","curve":"keep","physics":false}"#,
        check: |out| {
            // The bone and the IK switch.
            let tracks: Vec<_> = out["tracks"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| &t["track"])
                .collect();
            assert_eq!(tracks, ["display", "bone:センター"]);
        },
        ..REGISTER
    },
    Case {
        rows: &["key:Enter@camera-mode"],
        args: r#"{"op":"keys.register","tracks":["camera","light","shadow","gravity"]}"#,
        check: |out| assert_eq!(counts(out), [4, 4, 0, 0], "{out}"),
        ..REGISTER_LIT
    },
    Case {
        rows: &[
            "mouse:timeline-name-rect-click",
            "ctl:500",
            "key:Enter@model-mode",
        ],
        args: r#"{"op":"keys.register","model":"m1","tracks":["bone:センター"]}"#,
        ..REGISTER
    },
    Case {
        rows: &["menu:266"],
        args: r#"{"op":"keys.register","tracks":["gravity"]}"#,
        ..REGISTER_LIT
    },
    Case {
        rows: &["ctl:438"],
        args: r#"{"op":"keys.register","model":"m1","tracks":["display"]}"#,
        ..REGISTER
    },
    Case {
        rows: &["ctl:524"],
        args: r#"{"op":"keys.register","model":"m2","tracks":["morph:まばたき"]}"#,
        ..REGISTER
    },
    Case {
        rows: &["ctl:525", "ctl:526", "ctl:527"],
        args: r#"{"op":"keys.register","model":"m2","tracks":["morph:あ"]}"#,
        ..REGISTER
    },
    Case {
        rows: &["ctl:452"],
        args: r#"{"op":"keys.register","tracks":["camera"],"curve":"linear"}"#,
        ..REGISTER_LIT
    },
    Case {
        rows: &["ctl:468"],
        args: r#"{"op":"keys.register","tracks":["light"]}"#,
        ..REGISTER_LIT
    },
    Case {
        rows: &["ctl:487"],
        before: &[CUBE],
        args: r#"{"op":"keys.register","tracks":["accessory:box"]}"#,
        ..REGISTER_LIT
    },
    Case {
        rows: &["ctl:565"],
        args: r#"{"op":"keys.register","tracks":["shadow"]}"#,
        ..REGISTER_LIT
    },
    Case {
        rows: &["menu:226"],
        args: r#"{"op":"keys.delete","model":"m2","select":{"tracks":["morph:@lip"]}}"#,
        check: |out| {
            assert_eq!(
                (counts(out), &out["reset"]),
                ([11, 0, 0, 8], &json!(3)),
                "{out}"
            );
        },
        ..SCENE
    },
    Case {
        rows: &["menu:228"],
        args: r#"{"op":"keys.delete","model":"m2","select":{"tracks":["morph:@eye"]}}"#,
        check: |out| assert_eq!(counts(out), [5, 0, 0, 4], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["menu:231"],
        before: &[],
        args: r#"{"op":"keys.delete","model":"m2","select":{"tracks":["morph:@vertex"]}}"#,
        check: |out| assert_eq!(counts(out), [16, 0, 0, 12], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["ctl:423", "key:Delete"],
        args: r#"{"op":"keys.delete","model":"m1","select":[{"tracks":["bone:*"],"frames":[100,599]},
            {"tracks":["light"],"to":300}],"curve":"keep"}"#,
        check: |out| assert_eq!(out["reset"], 1, "{out}"),
        ..SCENE
    },
    Case {
        rows: &["mouse:timeline-key-drag"],
        args: r#"{"op":"keys.move","model":"m1","select":{"tracks":["bone:*","camera"],"from":599},"by":25}"#,
        check: |out| {
            assert_eq!(out["moved_by"], json!({ "min": 25, "max": 25 }));
            assert_eq!(
                (&out["last_frame"], &out["fixed"]),
                (&json!(624), &json!(0))
            );
        },
        ..SCENE
    },
    Case {
        args: r#"{"op":"keys.move","select":{"tracks":["camera"],"to":200},"by":500,"fit":"clamp"}"#,
        check: |out| {
            assert_eq!(out["moved_by"], json!({ "min": 199, "max": 199 }));
            assert_eq!(out["fixed"], 1);
        },
        ..SCENE
    },
    Case {
        rows: &["ctl:420", "key:Ctrl+C", "ctl:421", "key:Ctrl+V"],
        args: r#"{"op":"keys.copy","model":"m1","select":{"tracks":["bone:*","display","camera","light"]},
            "to_frame":600,"to_model":"m3"}"#,
        check: |out| {
            let [matched, added, ..] = counts(out);
            assert_eq!(
                (matched, &out["last_frame"]),
                (added, &json!(1199)),
                "{out}"
            );
            assert!(out["skipped"][0]["reason"] == "no_match", "{out}");
        },
        ..SCENE
    },
    Case {
        rows: &["ctl:422"],
        args: r#"{"op":"keys.copy","model":"m1","select":{"tracks":["bone:*","display"]},"to_frame":700,"mirror":true}"#,
        check: |out| {
            let skipped = json!([{ "track": "display", "reason": "not_applicable" }]);
            assert_eq!(out["skipped"], skipped);
        },
        ..SCENE
    },
    Case {
        rows: &["menu:250", "key:F"],
        args: r#"{"op":"keys.copy","model":"m1","select":{"tracks":["bone:髪1","bone:髪2"]},"to_frame":700,"onto":"bone:頭"}"#,
        check: |out| {
            let [matched, added, ..] = counts(out);
            assert_eq!(out["merged"], matched - added, "{out}");
            assert_eq!(out["tracks"][0]["track"], "bone:頭");
        },
        ..SCENE
    },
    Case {
        rows: &["ctl:430", "ctl:431"],
        before: &[r#"{"op":"keys.set","track":"camera","keys":[{"frame":200,"curve":[1,2,3,4]}]}"#],
        args: r#"{"op":"keys.curve","model":"m1","select":{"tracks":["bone:センター"],"from":100},
            "from":{"track":"camera","frame":200}}"#,
        check: |out| assert_eq!(counts(out), [6, 0, 6, 0], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["ctl:432"],
        before: &[r#"{"op":"keys.set","track":"camera","keys":[{"frame":200,"curve":[1,2,3,4]}]}"#],
        args: r#"{"op":"keys.curve","select":{"tracks":["camera"]},"curve":"linear"}"#,
        check: |out| assert_eq!(counts(out), [3, 0, 2, 0], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["ctl:433"],
        before: &[
            r#"{"op":"keys.set","track":"camera","keys":[{"frame":200,"curve":{"x":[1,2,3,4]}}]}"#,
        ],
        args: r#"{"op":"keys.curve","select":{"tracks":["camera"],"from":300},"channels":["fov"],
            "from":{"track":"camera","frame":200,"channel":"x"}}"#,
        check: |out| assert_eq!(counts(out), [1, 0, 1, 0], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["mouse:curve-point-drag"],
        args: r#"{"op":"keys.curve","model":"m1","select":{"tracks":["bone:センター"]},
            "curve":[64,0,null,null],"channels":["rotation"]}"#,
        check: |out| assert_eq!(counts(out)[2], 7, "{out}"),
        ..SCENE
    },
    Case {
        rows: &["dlg:IDD_CAMERA_FRAME_MULTIPLY", "menu:242"],
        fields: &[
            "IDD_CAMERA_FRAME_MULTIPLY:686",
            "IDD_CAMERA_FRAME_MULTIPLY:687",
            "IDD_CAMERA_FRAME_MULTIPLY:688",
            "IDD_CAMERA_FRAME_MULTIPLY:689",
            "IDD_CAMERA_FRAME_MULTIPLY:690",
            "IDD_CAMERA_FRAME_MULTIPLY:691",
            "IDD_CAMERA_FRAME_MULTIPLY:692",
            "IDD_CAMERA_FRAME_MULTIPLY:693",
            "IDD_CAMERA_FRAME_MULTIPLY:694",
            "IDD_CAMERA_FRAME_MULTIPLY:695",
            "IDD_CAMERA_FRAME_MULTIPLY:696",
            "IDD_CAMERA_FRAME_MULTIPLY:697",
            "IDD_CAMERA_FRAME_MULTIPLY:698",
            "IDD_CAMERA_FRAME_MULTIPLY:699",
            "IDD_CAMERA_FRAME_MULTIPLY:700",
            "IDD_CAMERA_FRAME_MULTIPLY:701",
        ],
        args: r#"{"op":"keys.scale","select":{"tracks":["camera"]},"position":{"scale":[2,3,4],"add":[1,2,3]},
            "rotation_deg":{"scale":[1.5,0.5,2],"add":[10,20,30]},"distance":{"scale":2,"add":10},
            "fov_deg":{"scale":0.5,"add":7}}"#,
        check: |out| assert_eq!(counts(out), [3, 0, 3, 0], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["dlg:IDD_BONE_FRAME_MULTIPLY", "menu:251", "key:R"],
        fields: &[
            "IDD_BONE_FRAME_MULTIPLY:686",
            "IDD_BONE_FRAME_MULTIPLY:687",
            "IDD_BONE_FRAME_MULTIPLY:688",
            "IDD_BONE_FRAME_MULTIPLY:689",
            "IDD_BONE_FRAME_MULTIPLY:690",
            "IDD_BONE_FRAME_MULTIPLY:691",
            "IDD_BONE_FRAME_MULTIPLY:692",
            "IDD_BONE_FRAME_MULTIPLY:693",
            "IDD_BONE_FRAME_MULTIPLY:694",
            "IDD_BONE_FRAME_MULTIPLY:695",
            "IDD_BONE_FRAME_MULTIPLY:696",
            "IDD_BONE_FRAME_MULTIPLY:697",
        ],
        args: r#"{"op":"keys.scale","model":"m1","select":{"tracks":["bone:センター"]},
            "position":{"scale":[2,3,4],"add":[1,2,3]},"rotation_deg":{"scale":[1.5,0.5,2],"add":[10,20,30]}}"#,
        check: |out| assert_eq!(counts(out), [7, 0, 7, 0], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["dlg:IDD_MORPH_MULTIPLY", "menu:252"],
        fields: &["IDD_MORPH_MULTIPLY:686", "IDD_MORPH_MULTIPLY:687"],
        args: r#"{"op":"keys.scale","model":"m2","select":{"tracks":["morph:あ"]},"value":{"scale":0.5,"add":0.25}}"#,
        check: |out| assert_eq!(counts(out)[0], 5, "{out}"),
        ..SCENE
    },
    Case {
        rows: &["dlg:IDD_CENTER_POSITION_BIAS", "menu:219", "key:D"],
        fields: &[
            "IDD_CENTER_POSITION_BIAS:601",
            "IDD_CENTER_POSITION_BIAS:602",
            "IDD_CENTER_POSITION_BIAS:603",
        ],
        args: r#"{"op":"keys.offset_center","model":"m1","select":{"tracks":["bone:@root","bone:センター"]},"offset":[1,2,-3]}"#,
        check: |out| {
            assert_eq!(counts(out), [2, 0, 2, 0], "{out}");
            assert_eq!(out["skipped"][0]["track"], "bone:センター");
        },
        ..SCENE
    },
    Case {
        rows: &["dlg:IDD_PHYSICS_FRAME_CONVERSION", "menu:275"],
        fields: &["IDD_PHYSICS_FRAME_CONVERSION:669"],
        args: r#"{"op":"keys.physics","model":"m1","select":{"tracks":["bone:@physics","bone:頭"]},"enabled":false}"#,
        check: |out| assert_eq!(counts(out), [41, 0, 40, 0], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["dlg:IDD_FRAME_SCALE", "ctl:424"],
        fields: &[
            "IDD_FRAME_SCALE:686",
            "IDD_FRAME_SCALE:687",
            "IDD_FRAME_SCALE:605",
            "IDD_FRAME_SCALE:688",
            "IDD_FRAME_SCALE:689",
            "IDD_FRAME_SCALE:690",
        ],
        args: r#"{"op":"keys.retime","model":"m1","from":50,"to":350,"scale":0.02,
            "tracks":["bone:*","morph:*","display"],"curve":"keep"}"#,
        check: |out| {
            assert_eq!(
                (&out["new_to"], &out["last_frame"]),
                (&json!(56), &json!(500))
            );
            let [_, added, replaced, removed] = counts(out);
            assert_eq!((added, replaced), (0, 0));
            assert!(removed > 0 && out["merged"] == removed, "{out}");
        },
        ..SCENE
    },
    Case {
        rows: &["menu:255", "key:I"],
        args: r#"{"op":"keys.shift_frames","model":"m1","tracks":["bone:*","camera"],"action":"insert","at":100,"count":30}"#,
        check: |out| assert_eq!(out["last_frame"], 629, "{out}"),
        ..SCENE
    },
    Case {
        rows: &["menu:256", "key:K"],
        args: r#"{"op":"keys.shift_frames","model":"m1","tracks":["bone:*"],"action":"delete","at":0,"count":100}"#,
        check: |out| {
            assert_eq!(
                (&out["head_overwritten"], &out["last_frame"]),
                (&json!(5), &json!(500))
            );
            assert_eq!(counts(out)[3], 7, "{out}");
        },
        ..SCENE
    },
    Case {
        rows: &["menu:257", "key:U"],
        args: r#"{"op":"keys.shift_frames","tracks":["light"],"action":"insert","at":301}"#,
        check: |out| assert_eq!(counts(out), [1, 0, 0, 0], "{out}"),
        ..SCENE
    },
    Case {
        rows: &["menu:258", "key:J"],
        args: r#"{"op":"keys.shift_frames","model":"m2","tracks":["morph:*"],"action":"delete","at":100}"#,
        ..SCENE
    },
    Case {
        rows: &["menu:222"],
        args: r#"{"op":"keys.prune","model":"m1"}"#,
        check: |out| {
            assert_eq!(
                out["removed_by"],
                json!({ "bone": 7, "morph": 0, "display": 0 })
            );
            assert_eq!(counts(out), [7, 0, 0, 7]);
        },
        ..SCENE
    },
    Case {
        rows: &["ctl:499", "ctl:530", "key:]"],
        args: r#"{"op":"keys.options","physics":false,"auto_interpolation":false}"#,
        check: |out| {
            assert_eq!(
                (&out["physics"], &out["auto_interpolation"]),
                (&json!(false), &json!(false))
            );
        },
        ..Case::EDIT
    },
];

fn edit(session: &mut Session, ops: Value) -> Value {
    session.call(Verb::Edit, &json!({ "ops": ops }))
}

fn done(session: &mut Session, op: Value) -> Value {
    let answer = edit(session, json!([op]));
    assert_eq!(answer["ok"], true, "{answer}");
    answer["results"][0].clone()
}

/// The code and the place of the only problem of `op`, which changes nothing.
fn refused(session: &mut Session, op: Value) -> (String, String) {
    let bytes = |s: &Session| s.scene().unwrap().0.doc.save().unwrap();
    let before = bytes(session);
    let answer = edit(session, json!([op]));
    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(answer["errors"].as_array().unwrap().len(), 1, "{answer}");
    assert!(bytes(session) == before, "{op}");
    let e = &answer["errors"][0];
    let text = |name: &str| e[name].as_str().unwrap_or_default().to_owned();
    let at = text("at");
    let at = at.strip_prefix("ops[0].").unwrap_or(&at);
    (text("code"), at.into())
}

fn scene(name: &str) -> (Scratch, Session) {
    let scratch = Scratch::new(name, CAMERA);
    let session = open(&scratch, Some(&scratch.0.join("camera3.pmm")));
    (scratch, session)
}

fn pmm(session: &Session) -> Pmm {
    Pmm::read(&session.scene().unwrap().0.doc.save().unwrap()).unwrap()
}

/// Every key of the scene with all that an answer says of it.
fn all_keys(session: &mut Session, models: &[&str]) -> Vec<Value> {
    let mut tracks = Vec::new();
    let mut get = |model: Option<&str>, tracks_wanted: Value| {
        let mut op = json!({ "op": "keys.get", "select": { "tracks": tracks_wanted },
            "curves": "all", "quat": true, "limit": 1000 });
        if let Some(model) = model {
            op["model"] = model.into();
        }
        let answer = read(session, json!([op]))[0].clone();
        assert_eq!(answer["next"], Value::Null);
        tracks.extend(answer["tracks"].as_array().unwrap().clone());
    };
    get(None, json!(["camera", "light", "shadow", "gravity"]));
    for model in models {
        get(Some(model), json!(["display", "bone:*"]));
        // Not every model has a morph.
        if *model == "m2" {
            get(Some(model), json!(["morph:*"]));
        }
    }
    tracks
}

/// The camera of one frame is put right in a project that is there. In the file that comes out
/// nothing else is another one, and another process finds it so.
#[test]
fn one_camera_key_changes_and_no_other() {
    let scratch = Scratch::new("one-key", CAMERA);
    let [path, out, plain] =
        ["camera3.pmm", "out.pmm", "plain.pmm"].map(|name| scratch.0.join(name));
    let key = json!({ "frame": 200, "position": [1, 12, -3], "rotation_deg": [5, 180, 0], "fov_deg": 45 });
    let set = json!({ "op": "keys.set", "track": "camera", "keys": [key] });
    let save =
        |path: &Path| json!({ "export": { "ops": [{ "op": "project.save", "path": path }] } });
    // A save alone changes the text after the end of the paths.
    let steps = json!({ "steps": [save(&plain), { "edit": { "ops": [set] } }, save(&out)] });
    let project = ["--project", path.to_str().unwrap()];
    let run = args(&["run", "-"], &scratch.0, &project);
    let (lines, code) = program(&run, &steps.to_string());
    assert_eq!((lines.len(), code), (3, 0), "{lines:?}");
    assert_eq!(counts(&lines[1]["results"][0]), [1, 0, 1, 0]);

    let models = ["m1", "m2", "m3", "m4"];
    let keys = |path: &Path| all_keys(&mut open(&scratch, Some(path)), &models);
    let (before, after) = (keys(&path), keys(&out));
    assert_eq!(before.len(), after.len());
    for (before, after) in before.iter().zip(&after) {
        if before["track"] != "camera" {
            assert_eq!(before, after);
        }
    }
    let [before, after] =
        [&plain, &out].map(|path| Pmm::read(&std::fs::read(path).unwrap()).unwrap());
    let lines = |pmm: &Pmm| {
        let mut pmm = pmm.clone();
        let mut keys = pmm.camera.records().iter();
        let place = keys.find(|(_, k)| k.frame == 200).unwrap().0;
        let key = pmm.camera.get_mut(place).unwrap();
        let was = (key.eye, key.fov);
        (key.eye, key.target, key.fov) = ([0.0; 3], [0.0; 3], 0);
        (was, format!("{pmm:#?}"))
    };
    let (was, all_before) = lines(&before);
    let (now, all_after) = lines(&after);
    assert_ne!(was, now);
    assert_eq!(now, ([1.0, 12.0, -3.0], 45));
    let differ = all_before
        .lines()
        .zip(all_after.lines())
        .filter(|(a, b)| a != b);
    assert_eq!(differ.collect::<Vec<_>>(), []);

    // Another process sees the same.
    let key = before.camera.track(0).find(|k| k.frame == 200).unwrap();
    let distance = -key.distance as i64;
    let get = json!({ "reads": [{ "op": "keys.get", "select": { "tracks": ["camera"], "frames": [200] } }] });
    let project = ["--project", out.to_str().unwrap()];
    let (lines, _) = program(
        &args(
            &["read"],
            &scratch.0,
            &[&project[..], &["--args", &get.to_string()]].concat(),
        ),
        "",
    );
    let key = &lines[0]["results"][0]["tracks"][0]["keys"][0];
    assert_eq!(
        (
            &key["position"],
            &key["rotation_deg"],
            &key["fov_deg"],
            &key["distance"]
        ),
        (
            &json!([1, 12, -3]),
            &json!([5, 180, 0]),
            &json!(45),
            &json!(distance)
        )
    );
}

/// What `keys.get` gives, `keys.set` puts back: over the same keys, and where there is none.
#[test]
fn the_keys_that_are_read_can_be_written() {
    let (_scratch, mut session) = scene("round");
    let s = &mut session;
    let models = ["m1", "m2"];
    let mut set = json!({ "op": "keys.set", "model": "m1", "track": "display", "keys": [{ "frame": 30,
        "visible": false, "ik": [{ "bone": "髪ＩＫ", "enabled": false }],
        "outside_parent": [{ "bone": "root", "parent": { "model": "m2", "bone": "#1" } }, { "bone": "センター", "parent": "ground" }] }] });
    done(s, set.clone());
    done(
        s,
        json!({ "op": "keys.set", "track": "camera", "keys": [{ "frame": 77, "rotation_deg": [0.1, 721.3, -5],
        "parent": { "model": "m1", "bone": "頭" }, "position": [1, 2, 30], "curve": { "x": [1, 2, 3, 4] } }] }),
    );
    done(
        s,
        json!({ "op": "keys.set", "track": "gravity", "keys": [{ "frame": 5, "noise": -4, "noise_enabled": true }] }),
    );
    // Those of the fixture have a range that no panel gives.
    done(
        s,
        json!({ "op": "keys.set", "track": "shadow", "keys": [{ "frame": 0, "range": 8875 }, { "frame": 300, "range": 0.5 }] }),
    );
    let keys = all_keys(s, &models);
    let before = pmm(s);
    let back = |keys: &[Value]| {
        let ops = keys.iter().map(|track| {
            let mut op = json!({ "op": "keys.set" });
            for name in ["track", "model", "keys"] {
                if track.get(name).is_some() {
                    op[name] = track[name].clone();
                }
            }
            op
        });
        ops.collect::<Vec<_>>()
    };
    for op in back(&keys) {
        let out = done(s, op.clone());
        assert_eq!(
            (counts(&out)[1..].to_vec(), &out["changed"]),
            (vec![0; 3], &json!(false)),
            "{op}"
        );
    }
    // In degrees, too.
    for (model, tracks) in [("m1", json!(["bone:*"])), ("m2", json!(["bone:*"]))] {
        let get = json!([{ "op": "keys.get", "model": model, "select": { "tracks": tracks }, "limit": 1000 }]);
        for op in back(read(s, get)[0]["tracks"].as_array().unwrap()) {
            assert_eq!(done(s, op.clone())["changed"], false, "{op}");
        }
    }
    for model in models {
        done(
            s,
            json!({ "op": "keys.delete", "model": model, "select": { "tracks": ["bone:*", "display"] } }),
        );
    }
    done(
        s,
        json!({ "op": "keys.delete", "model": "m2", "select": { "tracks": ["morph:*"] } }),
    );
    done(
        s,
        json!({ "op": "keys.delete", "select": { "tracks": ["camera", "light", "shadow", "gravity"] } }),
    );
    assert_ne!(all_keys(s, &models), keys);
    let ops = back(&keys);
    let answer = edit(s, json!(ops));
    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(all_keys(s, &models), keys);
    // Values and curves, to the last bit.
    let after = pmm(s);
    for (a, b) in before.models.iter().zip(&after.models) {
        for head in 0..a.bone_names.len() as u32 {
            let values = |m: &mds_formats::pmm::Model| {
                let keys = m.bone_keys.track(head);
                let keys = keys.map(|k| {
                    (
                        k.frame,
                        // The others have none to tell, as in the window.
                        (head < 2).then_some(k.position),
                        k.rotation.map(f32::to_bits),
                        k.interpolation,
                        k.physics_disabled,
                    )
                });
                keys.collect::<Vec<_>>()
            };
            assert_eq!(values(a), values(b));
        }
    }
    let camera = |p: &Pmm| {
        p.camera
            .track(0)
            .map(|k| {
                (
                    k.frame,
                    k.eye,
                    k.target,
                    k.distance,
                    k.interpolation,
                    k.parent_bone,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(camera(&before), camera(&after));

    // Only what a key names changes.
    set["keys"] = json!([{ "frame": 30, "visible": true }]);
    done(s, set);
    let display = |s: &mut Session| {
        let get = json!([{ "op": "keys.get", "model": "m1", "select": { "tracks": ["display"], "frames": [30] } }]);
        read(s, get)[0]["tracks"][0]["keys"][0].clone()
    };
    let key = display(s);
    assert_eq!(
        (&key["visible"], &key["ik"][0]["enabled"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(key["outside_parent"].as_array().unwrap().len(), 2);
}

/// A new key without values is what the track shows there.
#[test]
fn a_key_without_values_keeps_the_picture() {
    let (_scratch, mut session) = scene("bare");
    let s = &mut session;
    for frame in [1, 33, 137, 250, 420, 700] {
        let ask = json!([
            { "op": "pose.get", "source": "keyed", "model": "m1", "bones": "all", "frame": frame },
            { "op": "camera.get", "frame": frame },
            { "op": "scene.get", "parts": ["light", "shadow"], "frame": frame },
        ]);
        let shown = |s: &mut Session| {
            let out = read(s, ask.clone());
            json!([
                out[0]["poses"],
                out[1]["at"]["value"],
                out[2]["light"]["at"]["value"],
                out[2]["shadow"]["at"]["value"]
            ])
        };
        let before = shown(s);
        for bone in ["センター", "頭", "髪3"] {
            let track = format!("bone:{bone}");
            done(
                s,
                json!({ "op": "keys.set", "model": "m1", "track": track, "keys": [{ "frame": frame }] }),
            );
        }
        for track in ["camera", "light", "shadow", "gravity"] {
            done(
                s,
                json!({ "op": "keys.set", "track": track, "keys": [{ "frame": frame }] }),
            );
        }
        let after = shown(s);
        // An evaluation of the new key and one between the old ones round in another place.
        fn near(a: &Value, b: &Value) -> bool {
            match (a, b) {
                (Value::Number(a), Value::Number(b)) => {
                    (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1.0
                }
                (Value::Array(a), Value::Array(b)) => a.iter().zip(b).all(|(a, b)| near(a, b)),
                (Value::Object(a), Value::Object(b)) => {
                    a.iter().all(|(k, a)| k == "fov_deg" || near(a, &b[k]))
                }
                _ => a == b,
            }
        }
        assert!(near(&before, &after), "{frame}: {before} {after}");
    }
}

/// Where its outside parent changes, a bone holds a key and does not go on to the next one. A new
/// key there holds the same.
#[test]
fn a_key_without_values_keeps_what_an_outside_parent_holds() {
    let (_scratch, mut session) = scene("held");
    let s = &mut session;
    let parent = |frame: u32, parent: Value| json!({ "frame": frame, "outside_parent": [{ "bone": "センター", "parent": parent }] });
    let display = [
        parent(30, json!({ "model": "m2", "bone": "#1" })),
        parent(60, json!("ground")),
    ];
    let set = |track: &str, keys: Value| json!({ "op": "keys.set", "model": "m1", "track": track, "keys": keys });
    let at = |frame: u32, x: u32| json!({ "frame": frame, "position": [x, 0, 0] });
    for op in [
        json!({ "op": "keys.delete", "model": "m1", "select": { "tracks": ["bone:センター"] } }),
        set("bone:センター", json!([at(0, 0), at(100, 10)])),
        set("display", json!(display)),
        set("bone:センター", json!([{ "frame": 20 }, { "frame": 40 }])),
    ] {
        done(s, op);
    }
    let keys = keys_of(s, "m1", "bone:センター", "position");
    // The one at 20 is before the change, where the next key was still the one at 100.
    let x: Vec<_> = keys.iter().map(|(_, position)| &position[0]).collect();
    assert_eq!(x, [0, 0, 10, 10], "{keys:?}");
}

/// The computed curve of a key reaches into the keys beside it, but not over a curve that is given.
#[test]
fn a_given_curve_stays_beside_a_computed_one() {
    let (_scratch, mut session) = scene("auto");
    let s = &mut session;
    let given = json!([[1, 2, 3, 4], [5, 6, 7, 8]]);
    let key = |frame: u32, x: u32, curve: &Value| json!({ "frame": frame, "position": [x, 0, 0], "curve": curve });
    let keys = [
        key(610, 0, &given[0]),
        key(620, 5, &json!("auto")),
        key(630, 9, &given[1]),
    ];
    let set = json!({ "op": "keys.set", "model": "m1", "track": "bone:センター", "keys": keys });
    done(s, set);
    let get = json!([{ "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:センター"], "from": 610 }, "curves": "all" }]);
    let keys = read(s, get)[0]["tracks"][0]["keys"].clone();
    // Registered one after the other, the second was the last one of the track.
    assert_eq!(keys[0]["curve"]["x"], json!([1, 2, 64, 127]));
    assert_eq!(keys[1]["curve"]["x"], json!([64, 0, 64, 127]));
    assert_eq!(keys[2]["curve"], json!([5, 6, 7, 8]));
}

/// The original cuts the track at a deleted head of the light, the self shadow and the gravity.
#[test]
fn a_deleted_first_key_keeps_the_others() {
    let (_scratch, mut session) = scene("heads");
    let s = &mut session;
    done(
        s,
        json!({ "op": "keys.set", "track": "gravity", "keys": [{ "frame": 0, "acceleration": 3 }, { "frame": 40 }] }),
    );
    done(
        s,
        json!({ "op": "keys.set", "track": "light", "keys": [{ "frame": 0, "color": [1, 0, 0] }] }),
    );
    let before = all_keys(s, &[]);
    let select = json!({ "tracks": ["camera", "light", "shadow", "gravity"], "frames": [0] });
    let out = done(s, json!({ "op": "keys.delete", "select": select }));
    assert_eq!((counts(&out)[3], &out["reset"]), (0, &json!(4)));
    let after = all_keys(s, &[]);
    for (before, after) in before.iter().zip(&after) {
        assert_eq!(
            before["keys"].as_array().unwrap()[1..],
            after["keys"].as_array().unwrap()[1..]
        );
    }
    let light = after.iter().find(|t| t["track"] == "light").unwrap();
    assert_eq!(light["keys"][0]["color"], json!([0.602, 0.602, 0.602]));
    assert_eq!(light["keys"].as_array().unwrap().len(), 3);
}

/// The person keeps the marks, the selection, the frame and the values without a key.
#[test]
fn the_person_keeps_what_they_have() {
    let scratch = Scratch::new("person", CAMERA);
    let mut editor = Editor::open(&scratch.0.join("camera3.pmm")).unwrap();
    posed(&mut editor);
    editor.apply(Command::Copy).unwrap();
    let access = Access::within([&scratch.0]).unwrap();
    let s = &mut Session::over(editor, access);
    let kept = |s: &Session| {
        let doc = &s.scene().unwrap().0.doc;
        let p = &doc.pmm;
        let m = &p.models[0];
        let marks: Vec<_> = m
            .bone_keys
            .records()
            .iter()
            .filter(|(_, k)| k.allocated != 0)
            .map(|(_, k)| k.frame)
            .collect();
        (
            marks,
            format!("{:?} {:?}", m.selection.selected_bone, m.bone_pose[1]),
            format!(
                "{:?}",
                (
                    p.timeline.current_frame,
                    p.selected_model_slot,
                    p.settings.options[0]
                )
            ),
            format!("{:?}", doc.edit.model_clipboard),
        )
    };
    let before = kept(s);
    for op in [
        json!({ "op": "keys.set", "model": "m1", "track": "bone:頭", "keys": [{ "frame": 7 }] }),
        json!({ "op": "keys.scale", "model": "m1", "select": { "tracks": ["bone:頭"] }, "rotation_deg": { "scale": [1, 1, 2] } }),
        json!({ "op": "keys.copy", "model": "m1", "select": { "tracks": ["bone:頭"] }, "to_frame": 900, "onto": "bone:首" }),
        json!({ "op": "keys.copy", "model": "m1", "select": { "tracks": ["bone:頭"], "to": 50 }, "to_frame": 3, "to_model": "m3" }),
        json!({ "op": "keys.set", "track": "camera", "keys": [{ "frame": 7 }] }),
        json!({ "op": "keys.delete", "select": { "tracks": ["camera"], "frames": [7] } }),
        json!({ "op": "keys.curve", "model": "m1", "select": { "tracks": ["bone:首"] }, "curve": [1, 2, 3, 4] }),
    ] {
        assert_eq!(done(s, op.clone())["changed"], true, "{op}");
        assert_eq!(kept(s), before, "{op}");
    }
    // With the keys that the person marked. Those of the bones that moved keep their marks.
    let out = done(
        s,
        json!({ "op": "keys.scale", "select": "selected", "position": { "add": [1, 0, 0] } }),
    );
    assert!(counts(&out)[0] > 0, "{out}");
    assert_eq!(kept(s), before);
}

/// `keys.register` finds what the person did not register, and nothing else.
#[test]
fn what_is_not_registered_is_found() {
    let scratch = Scratch::new("unregistered", CAMERA);
    let there = |person: fn(&mut Editor)| {
        let mut editor = Editor::open(&scratch.0.join("camera3.pmm")).unwrap();
        person(&mut editor);
        Session::over(editor, Access::within([&scratch.0]).unwrap())
    };
    let tracks = |out: &Value| {
        let tracks = out["tracks"].as_array().unwrap().iter();
        tracks
            .map(|t| t["track"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let register =
        |model: &str| json!({ "op": "keys.register", "model": model, "tracks": "unregistered" });
    let s = &mut there(posed);
    let out = done(s, register("m1"));
    assert_eq!(tracks(&out), ["display", "bone:センター"]);
    let key = read(
        s,
        json!([{ "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:センター"], "frames": [100] } }]),
    );
    assert_eq!(key[0]["tracks"][0]["keys"][0]["position"], json!([7, 8, 9]));
    // Now it is.
    assert_eq!(counts(&done(s, register("m1"))), [0; 4]);
    // The other model went back to its keys when the frame changed.
    let s = &mut there(lit);
    let out = done(s, register("m1"));
    assert_eq!(tracks(&out), ["camera", "light", "shadow", "gravity"]);
    assert_eq!(counts(&done(s, register("m1"))), [0; 4]);
    let camera = read(s, json!([{ "op": "camera.get" }]))[0]["at"].clone();
    assert_eq!(
        (&camera["value"]["distance"], &camera["keyed"]),
        (&json!(12), &json!(true))
    );
    // In model mode the camera is a view of the window.
    let s = &mut there(posed);
    let answer = done(s, json!({ "op": "keys.register", "tracks": ["camera"] }));
    assert_eq!(answer["warnings"][0]["code"], "CURRENT_NOT_TRACK");
}

/// What cannot be done says where and why, and leaves everything as it was.
#[test]
fn wrong_keys_are_refused() {
    let (scratch, mut session) = scene("wrong");
    let s = &mut session;
    let bone = json!({ "tracks": ["bone:センター"] });
    let of = |code: &str, at: &str| (code.to_owned(), at.to_owned());
    for (op, code, at) in [
        (
            json!({ "op": "keys.set", "model": "m1", "track": "bone:頭", "keys": [{ "frame": 1, "physics": true }] }),
            "BAD_ARGS",
            "keys[0].physics",
        ),
        (
            json!({ "op": "keys.set", "model": "m1", "track": "bone:頭", "keys": [{ "frame": 1 }, { "frame": 0, "rotation_quat": [0, 0, 0, 0] }] }),
            "BAD_ARGS",
            "keys[1].rotation_quat",
        ),
        (
            json!({ "op": "keys.set", "track": "light", "keys": [{ "frame": 10 }, { "frame": 10.0 }] }),
            "BAD_ARGS",
            "keys[1].frame",
        ),
        (
            json!({ "op": "keys.set", "track": "light", "keys": [{ "frame": 10.0 }, { "frame": 10.0 }] }),
            "BAD_ARGS",
            "keys[1].frame",
        ),
        (
            json!({ "op": "keys.set", "model": "m1", "track": "bone:ない", "keys": [] }),
            "NOT_FOUND",
            "track",
        ),
        (
            json!({ "op": "keys.set", "track": "bone:頭", "keys": [] }),
            "AMBIGUOUS",
            "model",
        ),
        (
            json!({ "op": "keys.set", "track": "camera", "keys": [{ "frame": 1, "parent": { "model": "m1", "bone": "ない" } }] }),
            "NOT_FOUND",
            "keys[0].parent.bone",
        ),
        (
            json!({ "op": "keys.set", "track": "camera", "keys": [{ "frame": 1, "parent": { "model": "m9" } }] }),
            "NOT_FOUND",
            "keys[0].parent.model",
        ),
        (
            json!({ "op": "keys.set", "model": "m1", "track": "display", "keys": [{ "frame": 1, "ik": [{ "bone": "頭", "enabled": true }] }] }),
            "BAD_ARGS",
            "keys[0].ik[0].bone",
        ),
        (
            json!({ "op": "keys.set", "model": "m1", "track": "display", "keys": [{ "frame": 1, "ik": [{ "bone": "髪ＩＫ", "enabled": true, "chain": 1 }] }] }),
            "NOT_FOUND",
            "keys[0].ik[0].chain",
        ),
        (
            json!({ "op": "keys.set", "model": "m1", "track": "display", "keys": [{ "frame": 1, "outside_parent": [{ "bone": "頭", "parent": null }] }] }),
            "BAD_ARGS",
            "keys[0].outside_parent[0].bone",
        ),
        (
            json!({ "op": "keys.delete", "model": "m1", "select": { "tracks": ["camera"] } }),
            "BAD_ARGS",
            "model",
        ),
        (
            json!({ "op": "keys.delete", "select": { "tracks": ["bone:*"] } }),
            "AMBIGUOUS",
            "model",
        ),
        (
            json!({ "op": "keys.move", "model": "m1", "select": { "tracks": ["bone:センター"], "frames": [100] }, "by": 100 }),
            "CONFLICTING_KEYS",
            "by",
        ),
        (
            json!({ "op": "keys.move", "model": "m1", "select": bone, "by": -100 }),
            "CONFLICTING_KEYS",
            "by",
        ),
        (
            json!({ "op": "keys.move", "model": "m1", "select": bone, "by": 9_999_999 }),
            "BAD_ARGS",
            "by",
        ),
        (
            json!({ "op": "keys.copy", "model": "m1", "select": bone, "to_frame": 9_999_900 }),
            "BAD_ARGS",
            "to_frame",
        ),
        (
            json!({ "op": "keys.copy", "model": "m1", "select": bone, "to_frame": 1, "onto": "camera" }),
            "BAD_ARGS",
            "onto",
        ),
        (
            json!({ "op": "keys.copy", "model": "m1", "select": bone, "to_frame": 1, "onto": "bone:頭", "mirror": true }),
            "BAD_ARGS",
            "onto",
        ),
        (
            json!({ "op": "keys.copy", "select": { "tracks": ["camera"] }, "to_frame": 1, "to_model": "m1" }),
            "BAD_ARGS",
            "to_model",
        ),
        (
            json!({ "op": "keys.curve", "model": "m1", "select": bone, "curve": "linear", "channels": ["fov"] }),
            "BAD_ARGS",
            "channels",
        ),
        (
            json!({ "op": "keys.curve", "model": "m1", "select": bone, "from": { "track": "camera", "frame": 201 } }),
            "NOT_FOUND",
            "from.frame",
        ),
        (
            json!({ "op": "keys.curve", "model": "m1", "select": bone, "from": { "track": "bone:頭", "model": "m9", "frame": 0 } }),
            "NOT_FOUND",
            "from.model",
        ),
        (
            json!({ "op": "keys.curve", "model": "m1", "select": bone, "from": { "track": "light", "frame": 0 } }),
            "BAD_ARGS",
            "from.track",
        ),
        (
            json!({ "op": "keys.scale", "model": "m1", "select": bone, "distance": { "add": 1 } }),
            "BAD_ARGS",
            "distance",
        ),
        (
            json!({ "op": "keys.scale", "select": { "tracks": ["camera"] }, "position": { "scale": [3e38, 3e38, 3e38] , "add": [3e38, 3e38, 3e38]} }),
            "BAD_ARGS",
            "",
        ),
        (
            json!({ "op": "keys.scale", "select": { "tracks": ["camera"] }, "fov_deg": { "add": 100 } }),
            "BAD_ARGS",
            "fov_deg",
        ),
        (
            json!({ "op": "keys.retime", "model": "m1", "from": 10, "to": 500, "scale": 100_000 }),
            "BAD_ARGS",
            "scale",
        ),
        (
            json!({ "op": "keys.retime", "model": "m1", "from": 10, "to": 10, "scale": 2 }),
            "BAD_ARGS",
            "",
        ),
        (
            json!({ "op": "keys.shift_frames", "model": "m1", "tracks": ["bone:*"], "action": "insert", "at": 0, "count": 9_999_999 }),
            "BAD_ARGS",
            "count",
        ),
        (
            json!({ "op": "keys.shift_frames", "model": "m1", "tracks": ["camera"], "action": "insert", "at": 0 }),
            "BAD_ARGS",
            "model",
        ),
    ] {
        assert_eq!(
            refused(s, op.clone()),
            if at.is_empty() {
                (code.into(), refused(s, op.clone()).1)
            } else {
                of(code, at)
            },
            "{op}"
        );
    }
    // The amount that a move may have.
    let moved = json!({ "op": "keys.move", "model": "m1", "select": { "tracks": ["bone:センター"], "frames": [100] }, "by": 100 });
    let answer = edit(s, json!([moved]));
    let limit: i64 = answer["errors"][0]["candidates"][0]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let mut fits = moved.clone();
    fits["by"] = (limit + 1).into();
    assert_eq!(refused(s, fits.clone()).0, "CONFLICTING_KEYS");
    fits["by"] = limit.into();
    assert_eq!(
        done(s, fits)["moved_by"],
        json!({ "min": limit, "max": limit })
    );

    // All that is wrong in one answer.
    let twice = json!([{ "op": "keys.set", "track": "light", "keys": [{ "frame": 1 }, { "frame": 2 }, { "frame": 1 },
        { "frame": 2, "color": [2, 0, 0] }] }]);
    let errors = edit(s, twice)["errors"].clone();
    let at: Vec<_> = errors
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["at"].as_str().unwrap())
        .collect();
    assert_eq!(
        at,
        [
            "ops[0].keys[2].frame",
            "ops[0].keys[3].frame",
            "ops[0].keys[3].color[0]"
        ]
    );

    // A model without its file has bones that nobody knows.
    let mut editor = Editor::open(&scratch.0.join("camera3.pmm")).unwrap();
    editor.doc.models[1] = mds_doc::ModelFile::Missing;
    let access = Access::within([&scratch.0]).unwrap();
    let s = &mut Session::over(editor, access);
    for op in [
        json!({ "op": "keys.set", "track": "morph:あ", "keys": [{ "frame": 1 }] }),
        json!({ "op": "keys.delete", "select": { "tracks": ["morph:*"] } }),
        json!({ "op": "keys.prune" }),
        json!({ "op": "keys.register", "tracks": ["morph:*"] }),
    ] {
        let mut op = op;
        op["model"] = "m2".into();
        assert_eq!(refused(s, op), of("FILE", "model"));
    }
}

/// The frame of each key of a track, with its `value`.
fn keys_of(s: &mut Session, model: &str, track: &str, value: &str) -> Vec<(u64, Value)> {
    let get = json!([{ "op": "keys.get", "model": model, "select": { "tracks": [track] } }]);
    let tracks = read(s, get)[0]["tracks"].clone();
    let keys = tracks[0]["keys"].as_array().unwrap().iter();
    keys.map(|key| (key["frame"].as_u64().unwrap(), key[value].clone()))
        .collect()
}

/// The first morph of a PMD is the shape without the others.
#[test]
fn the_base_morph_of_a_pmd_takes_no_key() {
    let scratch = Scratch::new("pmd", &["chain8*", "morph4.pmx", "skin/skin.pmd"]);
    let project = one_model(&scratch);
    let s = &mut open(&scratch, Some(&project));
    done(
        s,
        json!({ "op": "model.load", "path": scratch.0.join("skin.pmd"), "as": "old" }),
    );
    let set = |track: &str| json!({ "op": "keys.set", "model": "old", "track": track, "keys": [{ "frame": 10, "value": 0.5 }] });
    let register =
        |track: &str| json!({ "op": "keys.register", "model": "old", "tracks": [track] });
    for (op, at) in [(set("morph:#0"), "track"), (register("morph:#0"), "tracks")] {
        assert_eq!(refused(s, op), ("BAD_ARGS".into(), at.into()));
    }
    assert_eq!(counts(&done(s, set("morph:#1"))), [1, 1, 0, 0]);
    assert_eq!(counts(&done(s, register("morph:#1")))[0], 1);
}

/// Two bones of one name are two: neither a copy nor a stretch takes one for the other.
#[test]
fn bones_of_one_name_keep_their_own_keys() {
    let scratch = Scratch::new("equal", &["chain8.pmx"]);
    let project = renamed(&scratch, &["腕", "腕"]);
    let s = &mut open(&scratch, Some(&project));
    let of = [("bone:#0", 1), ("bone:#1", 2)];
    for (track, x) in of {
        let key = json!([{ "frame": 10, "position": [x, 0, 0] }]);
        done(
            s,
            json!({ "op": "keys.set", "model": "m1", "track": track, "keys": key }),
        );
    }
    let both = json!({ "tracks": ["bone:*"], "from": 1 });
    let out = done(
        s,
        json!({ "op": "keys.copy", "model": "m1", "select": both, "to_frame": 20 }),
    );
    assert_eq!(counts(&out), [2, 2, 0, 0]);
    let expect = |s: &mut Session, frames: [u64; 3]| {
        for (track, x) in of {
            let keys = keys_of(s, "m1", track, "position");
            let expected = [0, x, x].map(|x| json!([x, 0, 0]));
            assert_eq!(keys, Vec::from_iter(frames.into_iter().zip(expected)));
        }
    };
    expect(s, [0, 10, 20]);
    done(
        s,
        json!({ "op": "keys.retime", "model": "m1", "from": 5, "to": 15, "scale": 2 }),
    );
    expect(s, [0, 15, 30]);
}

/// A key that a cut from the first frame brings to frame 0 goes into the one there, and its record
/// is free. The window leaves the links of the record in it. What takes it next, for any track, is
/// not to bring those along.
#[test]
fn the_record_of_a_key_that_went_into_the_first_one_is_free() {
    let scratch = Scratch::new("cut", CAMERA);
    let set = |model: &str, track: &str, value: &str, keys: &[(u32, Value)]| {
        let keys = keys.iter();
        let keys: Vec<_> = keys
            .map(|(frame, v)| json!({ "frame": frame, value: v }))
            .collect();
        json!({ "op": "keys.set", "model": model, "track": track, "keys": keys })
    };
    let at = |x: u32| json!([x, 0, 0]);
    let turned = |y: u32| json!([0, y, 0]);
    let before = [
        json!({ "op": "keys.delete", "model": "m1", "select": { "tracks": ["bone:*"] } }),
        json!({ "op": "keys.delete", "model": "m2", "select": { "tracks": ["morph:*"] } }),
        set(
            "m1",
            "bone:センター",
            "position",
            &[(10, at(1)), (40, at(2)), (80, at(3))],
        ),
        set(
            "m1",
            "bone:頭",
            "rotation_deg",
            &[(10, turned(5)), (1000, turned(20))],
        ),
        set(
            "m2",
            "morph:あ",
            "value",
            &[(10, json!(0.25)), (40, json!(0.5)), (80, json!(0.75))],
        ),
        set("m2", "morph:い", "value", &[(35, json!(1))]),
    ];
    let cut = |model: &str, tracks: &str| json!({ "op": "keys.shift_frames", "model": model, "tracks": [tracks], "action": "delete", "at": 0, "count": 10 });
    let cuts = [cut("m1", "bone:*"), cut("m2", "morph:*")];
    let after = [
        json!({ "op": "keys.copy", "model": "m1", "select": { "tracks": ["bone:センター"], "frames": [0] },
            "to_frame": 20, "onto": "bone:上半身" }),
        json!({ "op": "keys.retime", "model": "m1", "from": 590, "to": 610, "scale": 2, "tracks": ["bone:*"] }),
        json!({ "op": "keys.copy", "model": "m2", "select": { "tracks": ["morph:い"], "frames": [25] }, "to_frame": 60 }),
    ];
    let start = || Editor::open(&scratch.0.join("camera3.pmm")).unwrap();
    let over = |editor: Editor| Session::over(editor, Access::within([&scratch.0]).unwrap());
    let all = |parts: &[&[Value]]| json!(parts.concat());
    let run = |s: &mut Session, ops: Value| {
        let answer = edit(s, ops);
        assert_eq!(answer["ok"], true, "{answer}");
    };

    // In one edit, in an edit for each, and where the person had cut.
    let mut one = over(start());
    run(&mut one, all(&[&before, &cuts, &after]));
    let mut each = over(start());
    for op in [&before[..], &cuts, &after].concat() {
        done(&mut each, op);
    }
    let mut person = over(start());
    run(&mut person, json!(before));
    let mut editor = start();
    editor.doc = person.scene().unwrap().0.doc.clone();
    for (model, morph) in [(0, false), (1, true)] {
        let slot = editor.doc.pmm.models[model].slot;
        editor.apply(Command::SelectModel(slot)).unwrap();
        editor.apply(Command::SetFrame(0)).unwrap();
        for _ in 0..10 {
            let insert = false;
            editor.apply(Command::FrameLine { morph, insert }).unwrap();
        }
    }
    let mut person = over(editor);
    // The records themselves are no change of the agent, and no step to undo.
    let none = json!({ "op": "keys.delete", "model": "m1", "select": { "tracks": ["bone:*"], "frames": [9] } });
    assert_eq!(done(&mut person, none)["changed"], false);
    let steps = |s: &Session| s.scene().unwrap().0.doc.edit.models[0].history.cursor;
    let before = steps(&person);
    done(
        &mut person,
        set("m1", "display", "visible", &[(3, json!(false))]),
    );
    assert_eq!(steps(&person), before);
    run(&mut person, json!(after));

    for (how, s) in [
        ("one", &mut one),
        ("each", &mut each),
        ("person", &mut person),
    ] {
        let center = [(0, at(1)), (30, at(2)), (70, at(3))];
        assert_eq!(
            keys_of(s, "m1", "bone:センター", "position"),
            center,
            "{how}"
        );
        let head = [(0, turned(5)), (1010, turned(20))];
        assert_eq!(keys_of(s, "m1", "bone:頭", "rotation_deg"), head, "{how}");
        let upper = keys_of(s, "m1", "bone:上半身", "frame");
        assert_eq!(upper, [(0, json!(0)), (20, json!(20))], "{how}");
        let a = [(0, json!(0.25)), (30, json!(0.5)), (70, json!(0.75))];
        assert_eq!(keys_of(s, "m2", "morph:あ", "value"), a, "{how}");
        let i = [(0, json!(0)), (25, json!(1)), (60, json!(1))];
        assert_eq!(keys_of(s, "m2", "morph:い", "value"), i, "{how}");
        for m in &pmm(s).models {
            m.bone_keys.validate_tracks().unwrap();
            m.morph_keys.validate_tracks().unwrap();
        }
        // What goes from the one track stays in the other.
        let out = done(
            s,
            json!({ "op": "keys.delete", "model": "m1", "select": { "tracks": ["bone:上半身"], "from": 1 } }),
        );
        assert_eq!(counts(&out)[3], 1, "{how}: {out}");
        assert_eq!(
            keys_of(s, "m1", "bone:センター", "position"),
            center,
            "{how}"
        );
    }
}

/// A display key that comes to frame 0 goes over the first one.
#[test]
fn a_display_key_that_goes_over_the_first_one_counts_as_merged() {
    let (_scratch, mut session) = scene("display");
    let s = &mut session;
    done(
        s,
        json!({ "op": "keys.set", "model": "m1", "track": "display",
            "keys": [{ "frame": 3, "visible": false }, { "frame": 4 }] }),
    );
    let before = keys_of(s, "m1", "display", "visible").len() as u64;
    let out = done(
        s,
        json!({ "op": "keys.retime", "model": "m1", "from": 0, "to": 10, "scale": 0.1, "tracks": ["display"] }),
    );
    let after = keys_of(s, "m1", "display", "visible");
    assert_eq!(out["merged"], 2, "{out}");
    assert_eq!(counts(&out)[3], before - after.len() as u64, "{out}");
    let out = done(
        s,
        json!({ "op": "keys.retime", "model": "m1", "from": 0, "to": 10, "scale": 2, "tracks": ["display"] }),
    );
    assert_eq!(out["merged"], 0, "{out}");
}

/// A key past the last frame that an argument can name goes back by all that is asked.
#[test]
fn a_key_out_of_the_range_can_be_moved_back() {
    let scratch = Scratch::new("far", CAMERA);
    let mut editor = Editor::open(&scratch.0.join("camera3.pmm")).unwrap();
    let camera = &mut editor.doc.pmm.camera;
    let last = camera.records().last().unwrap().0;
    camera.get_mut(last).unwrap().frame = 50_000_000;
    let s = &mut Session::over(editor, Access::within([&scratch.0]).unwrap());
    let out = done(
        s,
        json!({ "op": "keys.move", "select": { "tracks": ["camera"], "from": 401 }, "by": -45_000_000 }),
    );
    assert_eq!(
        (&out["matched"], &out["moved_by"], &out["last_frame"]),
        (
            &json!(1),
            &json!({ "min": -45_000_000, "max": -45_000_000 }),
            &json!(5_000_000)
        ),
        "{out}"
    );
}

/// The window loses the outside parent of the whole model when it copies or stretches its keys.
#[test]
fn the_parent_of_a_model_goes_with_the_display_key() {
    let (_scratch, mut session) = scene("root");
    let s = &mut session;
    done(
        s,
        json!({ "op": "keys.set", "model": "m1", "track": "display", "keys": [{ "frame": 30,
            "outside_parent": [{ "bone": "root", "parent": { "model": "m2", "bone": "#1" } }] }] }),
    );
    let parents = |s: &mut Session, frame: u32, model: &str| {
        let get = json!([{ "op": "keys.get", "model": model, "select": { "tracks": ["display"], "frames": [frame] } }]);
        read(s, get)[0]["tracks"][0]["keys"][0]["outside_parent"].clone()
    };
    let here = parents(s, 30, "m1");
    assert_eq!(here[0]["bone"], "root", "{here}");
    let select = json!({ "tracks": ["display"], "frames": [30] });
    done(
        s,
        json!({ "op": "keys.copy", "model": "m1", "select": select, "to_frame": 50, "to_model": "m3" }),
    );
    done(
        s,
        json!({ "op": "keys.retime", "model": "m1", "from": 10, "to": 40, "scale": 2 }),
    );
    assert_eq!(
        [parents(s, 50, "m1"), parents(s, 50, "m3")],
        [here.clone(), here]
    );
}
