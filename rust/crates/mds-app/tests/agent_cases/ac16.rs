//! The camera, the view, the light, the self shadow and the accessories. `ui_dialog` holds them
//! against the panels, the dialogs and the drags of the window.

use super::ac10::read;
use super::ac12::{done, edit, open, refused, saved, warned};
use super::{Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use serde_json::{json, Value};

pub const ELSEWHERE: &[Elsewhere] = &[];

const FILES: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx", "accessory/cube.x"];
const CUBE: &str = r#"{"op":"accessory.load","path":"{dir}/cube.x","as":"box"}"#;
const SECOND: &str = r#"{"op":"accessory.load","path":"{dir}/cube.x","as":"lid"}"#;
const TIE: &str = r##"{"op":"camera.set","parent":{"model":"m1","bone":"#1"}}"##;

/// In camera mode, with the first model selected in the list.
fn camera(editor: &mut Editor) {
    editor.apply(Command::SelectCameraMode).unwrap();
}

/// On the first model, with its second bone selected.
fn model(editor: &mut Editor) {
    let slot = editor.doc.pmm.models[0].slot;
    editor.apply(Command::SelectModel(slot)).unwrap();
    editor.apply(Command::SelectBones(vec![1])).unwrap();
}

const CAMERA: Case = Case {
    person: Some(camera),
    ..Case::EDIT
};
const MODEL: Case = Case {
    person: Some(model),
    ..Case::EDIT
};
const BOX: Case = Case {
    files: FILES,
    before: &[CUBE],
    ..CAMERA
};

/// One operation whose result has `$want` at the pointer `$at`.
macro_rules! gives {
    ($of:expr; $rows:expr, $fields:expr, $args:expr, $at:literal => $want:tt) => {
        Case {
            rows: &$rows,
            fields: &$fields,
            args: $args,
            check: |out| assert_eq!(out.pointer($at), Some(&json!($want)), "{out}"),
            ..$of
        }
    };
}

pub const CASES: &[Case] = &[
    gives!(CAMERA; ["ctl:544", "dlg:IDD_CAMERA_NUMERIC_INPUT", "menu:300"], ["IDD_CAMERA_NUMERIC_INPUT:637"],
        r#"{"op":"camera.set","position":[1.5,null,null]}"#, "/value/position/0" => 1.5),
    gives!(CAMERA; ["ctl:545"], ["IDD_CAMERA_NUMERIC_INPUT:638"],
        r#"{"op":"camera.set","position":[null,12.5,null]}"#, "/value/position/1" => 12.5),
    gives!(CAMERA; ["ctl:546"], ["IDD_CAMERA_NUMERIC_INPUT:639"],
        r#"{"op":"camera.set","position":[null,null,-3]}"#, "/value/position/2" => (-3)),
    gives!(CAMERA; ["ctl:547"], ["IDD_CAMERA_NUMERIC_INPUT:640"],
        r#"{"op":"camera.set","rotation_deg":[10,null,null]}"#, "/value/rotation_deg/0" => 10),
    gives!(CAMERA; ["ctl:548"], ["IDD_CAMERA_NUMERIC_INPUT:641"],
        r#"{"op":"camera.set","rotation_deg":[null,-20,null]}"#, "/value/rotation_deg/1" => (-20)),
    gives!(CAMERA; ["ctl:549"], ["IDD_CAMERA_NUMERIC_INPUT:642"],
        r#"{"op":"camera.set","rotation_deg":[null,null,30]}"#, "/value/rotation_deg/2" => 30),
    gives!(CAMERA; ["ctl:550"], ["IDD_CAMERA_NUMERIC_INPUT:644"],
        r#"{"op":"camera.set","distance":60}"#, "/value/distance" => 60),
    gives!(CAMERA; ["ctl:447", "ctl:448"], [],
        r#"{"op":"camera.set","fov_deg":45}"#, "/value/fov_deg" => 45),
    gives!(CAMERA; ["ctl:446"], [],
        r#"{"op":"camera.set","orthographic":true}"#, "/value/orthographic" => true),
    gives!(CAMERA; ["ctl:449", "ctl:450"], [], TIE, "/value/parent/model" => "m1"),
    Case {
        rows: &["ctl:451", "menu:302"],
        before: &[r#"{"op":"camera.set","position":[1,2,3],"rotation_deg":[4,5,6],"distance":7}"#],
        args: r#"{"op":"camera.set","position":[0,10,0],"rotation_deg":[0,0,0],"distance":45}"#,
        check: |out| {
            let value = &out["value"];
            assert_eq!(value["position"], json!([0, 10, 0]));
            assert_eq!(value["rotation_deg"], json!([0, 0, 0]));
            assert_eq!(value["distance"], 45);
        },
        ..CAMERA
    },
    Case {
        rows: &[
            "ctl:537", "ctl:538", "ctl:539", "ctl:540", "ctl:541", "ctl:542", "ctl:543",
        ],
        before: &[r#"{"op":"camera.set","position":[1,2,3],"rotation_deg":[4,5,6],"distance":7}"#],
        args: r#"{"op":"camera.set","position":[0,0,0],"rotation_deg":[0,0,0],"distance":0}"#,
        check: |out| assert_eq!(out["value"]["distance"], 0),
        ..CAMERA
    },
    gives!(MODEL; ["menu:247", "ctl:535"], [],
        r#"{"op":"camera.set","follow_in_model_mode":true}"#, "/changed" => true),
    gives!(CAMERA; ["mouse:tool-camera-move-x"], [],
        r#"{"op":"camera.move","move":[2,0,0]}"#, "/value/position/0" => 2),
    gives!(CAMERA; ["mouse:tool-camera-move-y", "mouse:mmb-drag", "mouse:tool-view-pan"], [],
        r#"{"op":"camera.move","move":[0,2,0]}"#, "/value/position/1" => 12),
    gives!(CAMERA; ["mouse:tool-camera-move-z"], [],
        r#"{"op":"camera.move","move":[0,0,2],"space":"world"}"#, "/value/position/2" => 2),
    gives!(CAMERA; ["mouse:tool-camera-rotate-x"], [],
        r#"{"op":"camera.move","rotate_deg":[5,0,0]}"#, "/value/rotation_deg/0" => 5),
    gives!(CAMERA; ["mouse:tool-camera-rotate-y"], [],
        r#"{"op":"camera.move","rotate_deg":[0,5,0]}"#, "/value/rotation_deg/1" => 5),
    gives!(CAMERA; ["mouse:tool-camera-rotate-z"], [],
        r#"{"op":"camera.move","rotate_deg":[0,0,5]}"#, "/value/rotation_deg/2" => 5),
    Case {
        rows: &["mouse:wheel"],
        before: &[TIE],
        args: r#"{"op":"camera.move","move":[0,0,4]}"#,
        check: |out| assert_eq!(out["value"]["position"], json!([0, 0, -4])),
        ..CAMERA
    },
    gives!(MODEL; ["ctl:412"], [],
        r#"{"op":"view.set","reference":"model"}"#, "/view/reference" => "model"),
    gives!(MODEL; ["ctl:531"], [],
        r#"{"op":"view.set","reference":"bone"}"#, "/view/reference" => "bone"),
    Case {
        rows: &["ctl:402", "key:Numpad2"],
        before: &[r#"{"op":"view.set","rotation_deg":[10,20,30],"distance":60}"#],
        args: r#"{"op":"view.set","preset":"front"}"#,
        check: |out| {
            let front = json!({ "rotation_deg": [0, 0, 0], "distance": 45, "offset": [0, 10],
                "reference": "none" });
            assert_eq!(out["view"], front);
        },
        ..MODEL
    },
    gives!(MODEL; ["ctl:403", "key:Numpad8"], [],
        r#"{"op":"view.set","preset":"back"}"#, "/view/offset/1" => 10),
    gives!(MODEL; ["ctl:404", "key:Numpad5"], [],
        r#"{"op":"view.set","preset":"top"}"#, "/view/offset/1" => 0),
    gives!(MODEL; ["ctl:405", "key:Numpad4"], [],
        r#"{"op":"view.set","preset":"left"}"#, "/view/distance" => 45),
    gives!(MODEL; ["ctl:406", "key:Numpad6"], [],
        r#"{"op":"view.set","preset":"right"}"#, "/view/distance" => 45),
    gives!(CAMERA; ["ctl:407", "key:Numpad0"], [],
        r#"{"op":"view.set","preset":"bottom"}"#, "/view/distance" => 45),
    gives!(MODEL; ["key:Numpad1"], [],
        r#"{"op":"view.set","preset":"near_ground"}"#, "/view/distance" => 30),
    gives!(MODEL; ["mouse:rmb-drag"], [],
        r#"{"op":"view.set","rotation_deg":[15,25,null]}"#, "/view/rotation_deg/1" => 25),
    gives!(MODEL; ["mouse:shift-rmb-drag", "mouse:mmb-drag", "mouse:tool-view-pan"], [],
        r#"{"op":"view.set","offset":[3,4]}"#, "/view/offset" => [3, 4]),
    gives!(MODEL; ["mouse:ctrl-rmb-drag", "mouse:tool-view-dolly", "mouse:wheel"], [],
        r#"{"op":"view.set","distance":80}"#, "/view/distance" => 80),
    gives!(CAMERA; ["ctl:455", "ctl:461"], [],
        r#"{"op":"light.set","color":[0.5,null,null]}"#, "/value/color/0" => 0.5),
    gives!(CAMERA; ["ctl:456", "ctl:462"], [],
        r#"{"op":"light.set","color":[null,0.5,null]}"#, "/value/color/1" => 0.5),
    gives!(CAMERA; ["ctl:457", "ctl:463"], [],
        r#"{"op":"light.set","color":[null,null,0.5]}"#, "/value/color/2" => 0.5),
    gives!(CAMERA; ["ctl:458", "ctl:464"], [],
        r#"{"op":"light.set","direction":[0.25,null,null]}"#, "/value/direction/0" => 0.25),
    gives!(CAMERA; ["ctl:459", "ctl:465"], [],
        r#"{"op":"light.set","direction":[null,-0.25,null]}"#, "/value/direction/1" => (-0.25)),
    gives!(CAMERA; ["ctl:460", "ctl:466"], [],
        r#"{"op":"light.set","direction":[null,null,0.25]}"#, "/value/direction/2" => 0.25),
    Case {
        rows: &["ctl:467"],
        before: &[r#"{"op":"light.set","color":[0,0,0],"direction":[1,-2,3]}"#],
        args: r#"{"op":"light.set","color":[0.602,0.602,0.602],"direction":[-0.5,-1,0.5]}"#,
        check: |out| assert_eq!(out["value"]["direction"], json!([-0.5, -1, 0.5])),
        ..CAMERA
    },
    gives!(CAMERA; ["ctl:556"], [],
        r#"{"op":"shadow.set","map_size":4096}"#, "/map_size" => 4096),
    gives!(CAMERA; ["key:Shift+G"], [],
        r#"{"op":"shadow.set","show_map":true}"#, "/show_map" => true),
    gives!(CAMERA; ["ctl:560", "ctl:561"], [],
        r#"{"op":"shadow.set","range":5000}"#, "/value/range" => 5000),
    gives!(CAMERA; ["ctl:562"], [],
        r#"{"op":"shadow.set","mode":"off"}"#, "/value/mode" => "off"),
    Case {
        rows: &["ctl:563"],
        before: &[r#"{"op":"shadow.set","mode":"off"}"#],
        args: r#"{"op":"shadow.set","mode":"mode1"}"#,
        check: |out| assert_eq!(out["value"]["mode"], "mode1"),
        ..CAMERA
    },
    gives!(CAMERA; ["ctl:564"], [],
        r#"{"op":"shadow.set","mode":"mode2"}"#, "/value/mode" => "mode2"),
    gives!(BOX; ["dlg:IDD_ACCESSORY_ORDER", "menu:249"], ["IDD_ACCESSORY_ORDER:629"],
        r#"{"op":"accessory.set","accessory":"box","name":"箱"}"#, "/name" => "箱"),
    gives!(BOX; ["ctl:474", "ctl:475"], [],
        r##"{"op":"accessory.set","accessory":"box","parent":{"model":"m1","bone":"#2"}}"##,
        "/value/parent/model" => "m1"),
    gives!(BOX; ["ctl:476"], [],
        r#"{"op":"accessory.set","accessory":"box","visible":false}"#, "/value/visible" => false),
    gives!(BOX; ["ctl:477"], [],
        r#"{"op":"accessory.set","accessory":"box","additive":true}"#, "/additive" => true),
    gives!(BOX; ["ctl:478", "mouse:tool-camera-move-x"], [],
        r#"{"op":"accessory.set","accessory":"box","position":[1,null,null]}"#,
        "/value/position" => [1, 0, 0]),
    gives!(BOX; ["ctl:479", "mouse:tool-camera-move-y"], [],
        r#"{"op":"accessory.set","accessory":"box","position":[null,2,null]}"#,
        "/value/position" => [0, 2, 0]),
    gives!(BOX; ["ctl:480", "mouse:tool-camera-move-z"], [],
        r#"{"op":"accessory.set","accessory":"box","position":[null,null,3]}"#,
        "/value/position" => [0, 0, 3]),
    gives!(BOX; ["ctl:481", "mouse:tool-camera-rotate-x"], [],
        r#"{"op":"accessory.set","accessory":"box","rotation_deg":[10,null,null]}"#,
        "/value/rotation_deg" => [10, 0, 0]),
    gives!(BOX; ["ctl:482", "mouse:tool-camera-rotate-y"], [],
        r#"{"op":"accessory.set","accessory":"box","rotation_deg":[null,20,null]}"#,
        "/value/rotation_deg" => [0, 20, 0]),
    gives!(BOX; ["ctl:483", "mouse:tool-camera-rotate-z"], [],
        r#"{"op":"accessory.set","accessory":"box","rotation_deg":[null,null,30]}"#,
        "/value/rotation_deg" => [0, 0, 30]),
    gives!(BOX; ["ctl:484"], [],
        r#"{"op":"accessory.set","accessory":"box","scale":2.5}"#, "/value/scale" => 2.5),
    gives!(BOX; ["ctl:485"], [],
        r#"{"op":"accessory.set","accessory":"box","opacity":0.29}"#, "/value/opacity" => 0.29),
    gives!(BOX; ["ctl:486"], [],
        r#"{"op":"accessory.set","accessory":"box","shadow":true}"#, "/value/shadow" => true),
    Case {
        rows: &["dlg:IDD_ACCESSORY_ORDER", "menu:249"],
        fields: &["IDD_ACCESSORY_ORDER:628", "IDD_ACCESSORY_ORDER:635"],
        before: &[CUBE, SECOND],
        args: r#"{"op":"accessory.order","order":["lid","box"],"before_models":1}"#,
        check: |out| {
            assert_eq!(out["order"], json!(["a2", "a1"]));
            assert_eq!(out["before_models"], 1);
        },
        ..BOX
    },
];

/// The project in camera mode or in model mode, with an accessory called `box`.
fn scene(name: &str, camera_mode: bool) -> (Scratch, Session) {
    let scratch = Scratch::new(name, FILES);
    let path = scratch.0.join("swing600.pmm");
    let mut editor = Editor::open(&path).unwrap();
    match camera_mode {
        true => camera(&mut editor),
        false => model(&mut editor),
    }
    editor.save_as(&path).unwrap();
    let mut session = open(&scratch, &path);
    let cube = json!({ "op": "accessory.load", "path": scratch.0.join("cube.x"), "as": "box" });
    done(&mut session, json!([cube]));
    (scratch, session)
}

fn one(session: &mut Session, op: Value) -> Value {
    done(session, json!([op]))[0].clone()
}

/// An operation, the fields of its value with a first and a second content, and what it takes
/// besides them.
type Parts = (&'static str, Value, Vec<(&'static str, Value, Value)>);

fn parts() -> Vec<Parts> {
    let vectors = |field: &'static str, first: [f64; 3], second: f64| {
        (0..3).map(move |axis| {
            let mut one = json!([null, null, null]);
            one[axis] = json!(second);
            (field, json!(first), one)
        })
    };
    let mut camera: Vec<_> = vectors("position", [1.0, 12.0, -3.0], 7.5).collect();
    camera.extend(vectors("rotation_deg", [10.0, -20.0, 30.0], 45.0));
    camera.extend([
        ("distance", json!(60), json!(25)),
        ("fov_deg", json!(50), json!(20)),
        ("orthographic", json!(true), json!(false)),
    ]);
    let mut light: Vec<_> = vectors("color", [0.25, 0.5, 0.75], 0.125).collect();
    light.extend(vectors("direction", [0.5, -0.25, 1.5], -2.0));
    let shadow = vec![
        ("mode", json!("mode2"), json!("off")),
        ("range", json!(5000), json!(1000)),
    ];
    let mut accessory: Vec<_> = vectors("position", [1.0, 2.0, 3.0], -4.0).collect();
    accessory.extend(vectors("rotation_deg", [10.0, 20.0, 30.0], -45.0));
    accessory.extend([
        ("scale", json!(2.5), json!(0.5)),
        ("opacity", json!(0.29), json!(0.58)),
        ("visible", json!(false), json!(true)),
        ("shadow", json!(true), json!(false)),
        (
            "parent",
            json!({ "model": "m1", "bone": "#1" }),
            json!(null),
        ),
    ]);
    vec![
        ("camera.set", json!({}), camera),
        ("light.set", json!({}), light),
        ("shadow.set", json!({}), shadow),
        ("accessory.set", json!({ "accessory": "box" }), accessory),
    ]
}

/// One field at a time, on screen, in a new key and in one that is there. The others are as they
/// were, to the last digit.
#[test]
fn a_part_leaves_the_others_alone() {
    let (_files, mut session) = scene("parts", true);
    for frame in [None, Some(0), Some(77)] {
        for (op, target, fields) in parts() {
            let call = |more: &[(&str, Value)]| {
                let mut call = target.clone();
                call["op"] = op.into();
                if let Some(frame) = frame {
                    call["frame"] = json!(frame);
                }
                more.iter().for_each(|(k, v)| call[*k] = v.clone());
                call
            };
            let all: Vec<_> = fields.iter().map(|f| (f.0, f.1.clone())).collect();
            for (field, first, second) in &fields {
                let was = one(&mut session, call(&all))["value"].clone();
                let now = one(&mut session, call(&[(field, second.clone())]))["value"].clone();
                let mut want = was.clone();
                match second.as_array() {
                    None => want[*field] = second.clone(),
                    Some(axes) => {
                        let given = axes.iter().enumerate().filter(|(_, v)| !v.is_null());
                        given.for_each(|(i, v)| want[*field][i] = v.clone());
                    }
                }
                let numbers = |v: &Value| v.to_string().replace(".0", "");
                assert_eq!(numbers(&now), numbers(&want), "{op} {field} {frame:?}");
                assert_ne!(was[*field], now[*field], "{op} {field} {first}");
            }
        }
    }
}

/// The percents of the panel, in keys and on screen, in the file and after another start.
#[test]
fn every_opacity_is_there_after_a_save() {
    let (files, mut session) = scene("opacity", true);
    let percent = |n: u32| f64::from(n) / 100.0;
    let set = |n: u32| json!({ "op": "accessory.set", "accessory": "box", "opacity": percent(n), "frame": n });
    done(&mut session, (0..=100).map(set).collect());
    let get = |n: u32| json!({ "op": "accessory.list", "frame": n });
    let check = |session: &mut Session| {
        for n in 0..=100 {
            let list = read(session, json!([get(n)]));
            let at = &list[0]["accessories"][0]["at"];
            assert_eq!(at["keyed"], true);
            assert_eq!(at["value"]["opacity"].as_f64(), Some(percent(n)), "{n}");
        }
    };
    check(&mut session);
    // What the window shows of a key is one percent less of half of them, and no other value.
    let mut less = 0;
    for n in 0..=100 {
        let mut key = set(n);
        key["frame"] = json!(0);
        one(&mut session, key);
        let shown = read(&mut session, json!([get(0)]))[0]["accessories"][0].clone();
        assert_eq!(shown["at"]["value"]["opacity"].as_f64(), Some(percent(n)));
        assert_eq!(shown["unregistered"], false, "{n}: {shown}");
        let now = shown["current"]["opacity"].as_f64().unwrap();
        assert!(now == percent(n) || now == percent(n - 1), "{n}: {shown}");
        less += u32::from(now != percent(n));
    }
    assert_eq!(less, 50);
    one(&mut session, set(0));
    for n in 0..=100 {
        let op = json!({ "op": "accessory.set", "accessory": "box", "opacity": percent(n) });
        let value = one(&mut session, op)["value"]["opacity"].as_f64();
        assert_eq!(value, Some(percent(n)), "{n} on screen");
    }
    let other = json!({ "op": "accessory.set", "accessory": "box", "opacity": 0.5 });
    assert_eq!(one(&mut session, other)["unregistered"], true);
    let path = files.0.join("faded.pmm");
    let save = json!({ "ops": [{ "op": "project.save", "path": path }] });
    let answer = session.call(Verb::Export, &save);
    assert_eq!(answer["ok"], true, "{answer}");
    check(&mut open(&files, &path));
}

/// A key elsewhere moves nothing on screen. One at the frame that is shown does in camera mode,
/// and in model mode only where the picture follows the keys.
#[test]
fn a_key_shows_where_the_screen_follows_it() {
    let get = json!([{ "op": "camera.get" }]);
    for camera_mode in [true, false] {
        let (_files, mut session) = scene("follow", camera_mode);
        let before = read(&mut session, get.clone())[0].clone();
        for frame in [300, 0] {
            let op = json!({ "op": "camera.set", "distance": 77, "frame": frame });
            let out = one(&mut session, op);
            assert_eq!(out["key"]["frame"], frame);
            assert_eq!(out["key"]["replaced"], frame == 0);
            let now = read(&mut session, get.clone())[0].clone();
            let moves = camera_mode && frame == 0;
            assert_eq!(now["current"] != before["current"], moves, "{now}");
            assert_eq!(now["view"] != before["view"], moves);
            assert_eq!(now["unregistered"], false);
        }
    }
}

/// All that these operations do is taken back, on screen too, also where model mode follows the
/// camera.
#[test]
fn what_was_set_is_taken_back() {
    let see = json!([{ "op": "camera.get" }, { "op": "scene.get", "parts": ["light", "shadow"] },
        { "op": "accessory.list" }]);
    for (camera_mode, follow) in [(true, false), (false, false), (false, true)] {
        let (_files, mut session) = scene("back", camera_mode);
        if follow {
            let follow = json!({ "op": "camera.set", "follow_in_model_mode": true });
            one(&mut session, follow);
        }
        let (bytes, was) = (saved(&session), read(&mut session, see.clone()));
        let revision = read(&mut session, json!([{ "op": "history.list" }]))[0]["revision"].clone();
        for (op, target, fields) in parts() {
            for frame in [None, Some(50)] {
                let mut call = target.clone();
                call["op"] = op.into();
                fields.iter().for_each(|f| call[f.0] = f.1.clone());
                if let Some(frame) = frame {
                    call["frame"] = json!(frame);
                }
                assert_eq!(one(&mut session, call)["changed"], true);
            }
        }
        let view = json!({ "op": "view.set", "preset": "back", "distance": 90 });
        assert_eq!(one(&mut session, view)["changed"], true);
        let view = match camera_mode {
            true => json!({ "op": "view.set", "reference": "model" }),
            false => json!({ "op": "view.set", "reference": "model", "offset": [3, 4] }),
        };
        assert_eq!(one(&mut session, view)["changed"], true);
        let named =
            json!({ "op": "accessory.set", "accessory": "box", "name": "箱", "additive": true });
        one(&mut session, named);
        assert_ne!(read(&mut session, see.clone()), was);
        let restore = json!({ "op": "history.restore", "revision": revision });
        one(&mut session, restore);
        assert_eq!(read(&mut session, see.clone()), was);
        assert!(saved(&session) == bytes);
    }
}

/// One change of the view, with each center, in both modes.
#[test]
fn each_change_of_the_view_is_taken_back() {
    let see = json!([{ "op": "camera.get" }]);
    for (camera_mode, follow) in [(true, false), (false, false), (false, true)] {
        for center in ["none", "model", "bone"] {
            let (_files, mut session) = scene("view-back", camera_mode);
            let key = json!({ "op": "camera.set", "frame": 0, "position": [2, 8, 3],
                "rotation_deg": [10, 20, 0] });
            let center = json!({ "op": "view.set", "reference": center });
            let follow = json!({ "op": "camera.set", "follow_in_model_mode": follow });
            done(&mut session, json!([key, center, follow]));
            let (bytes, was) = (saved(&session), read(&mut session, see.clone()));
            for change in [
                json!({ "reference": "none" }),
                json!({ "reference": "model" }),
                json!({ "reference": "bone" }),
                json!({ "preset": "right" }),
                json!({ "distance": 80 }),
                json!({ "rotation_deg": [0, 30, 0] }),
                json!({ "offset": [5, 6] }),
            ] {
                if camera_mode && change["offset"].is_array() {
                    continue;
                }
                let list = json!([{ "op": "history.list" }]);
                let revision = read(&mut session, list)[0]["revision"].clone();
                let mut op = change;
                op["op"] = "view.set".into();
                if one(&mut session, op.clone())["changed"] == false {
                    assert!(op["reference"].is_string(), "{op}");
                    continue;
                }
                let restore = json!({ "op": "history.restore", "revision": revision });
                assert_eq!(one(&mut session, restore)["restored"], 1);
                assert_eq!(read(&mut session, see.clone()), was, "{op}");
                assert!(saved(&session) == bytes, "{op}");
            }
        }
    }
}

/// The answer to a change on screen and a look at it agree, in both modes.
#[test]
fn an_answer_says_what_a_look_says() {
    for camera_mode in [true, false] {
        let (_files, mut session) = scene("agree", camera_mode);
        for op in [
            json!({ "op": "camera.set", "fov_deg": 50 }),
            json!({ "op": "camera.move", "rotate_deg": [5, 0, 0] }),
        ] {
            let out = one(&mut session, op);
            let get = read(&mut session, json!([{ "op": "camera.get" }]))[0].clone();
            assert_eq!(out["unregistered"], camera_mode);
            assert_eq!(out["unregistered"], get["unregistered"]);
            assert_eq!(out["value"], get["current"]);
        }
    }
}

/// The map of the shadow is in no document: it changes when the whole edit is done, and not before.
#[test]
fn the_shadow_map_waits_for_the_whole_edit() {
    let (_files, mut session) = scene("map", true);
    let map = |session: &mut Session| {
        let out = read(session, json!([{ "op": "scene.get", "parts": ["shadow"] }]));
        (
            out[0]["shadow"]["map_size"].clone(),
            out[0]["shadow"]["show_map"].clone(),
        )
    };
    let fine = json!({ "op": "shadow.set", "map_size": 4096, "show_map": true });
    let answer = edit(
        &mut session,
        json!([fine, { "op": "light.set", "direction": [0, 0, 0] }]),
    );
    assert_eq!(refused(&answer), ("BAD_ARGS", "direction"));
    assert_eq!(map(&mut session), (json!(2048), json!(false)));
    let answer = session.call(Verb::Edit, &json!({ "ops": [fine], "dry_run": true }));
    assert_eq!(answer["results"][0]["map_size"], 4096, "{answer}");
    assert_eq!(answer["results"][0]["changed"], true);
    assert_eq!(map(&mut session), (json!(2048), json!(false)));
    assert_eq!(one(&mut session, fine.clone())["changed"], true);
    assert_eq!(map(&mut session), (json!(4096), json!(true)));
    assert_eq!(one(&mut session, fine)["changed"], false);
}

/// The buttons of the window that mean something else than their name do what the name says.
#[test]
fn a_preset_is_what_its_name_says() {
    let (_files, mut session) = scene("presets", false);
    let view = |session: &mut Session, op: Value| one(session, op)["view"].clone();
    let set = |preset: &str| json!({ "op": "view.set", "preset": preset });
    // The window has right angles that differ in their last digits.
    let from_below = |view: &Value| {
        let pitch = view["rotation_deg"][0].as_f64().unwrap();
        assert!((pitch + 90.0).abs() < 1e-3, "{view}");
    };
    let below = view(&mut session, set("bottom"));
    from_below(&below);
    assert_eq!(below["distance"], 45);
    let near = view(&mut session, set("near_ground"));
    from_below(&near);
    assert_eq!(near["distance"], 30);
    // From the front the point that the camera looks at is as far as the middle of the view.
    let key = json!({ "op": "camera.set", "frame": 0, "position": [2, 8, 0], "distance": 33 });
    one(&mut session, key);
    let reset = view(&mut session, set("reset"));
    assert_eq!(reset["rotation_deg"], json!([0, 0, 0]));
    assert_eq!(reset["offset"], json!([2, 8]));
    assert_eq!(reset["distance"], 33);
}

/// A camera that hangs on the selected model and is followed holds the view.
#[test]
fn a_view_that_follows_the_camera_does_not_move() {
    let (_files, mut session) = scene("held", false);
    let key = json!({ "op": "camera.set", "parent": { "model": "m1" }, "frame": 0 });
    let follow = json!({ "op": "camera.set", "follow_in_model_mode": true });
    let out = done(&mut session, json!([key, follow]));
    assert_eq!(out[1]["also_changed"], json!(["camera"]), "{out}");
    for change in [
        json!({ "preset": "back" }),
        json!({ "distance": 12 }),
        json!({ "offset": [1, 2] }),
        json!({ "reference": "bone" }),
    ] {
        let mut op = change.clone();
        op["op"] = "view.set".into();
        let out = one(&mut session, op);
        assert_eq!(out["changed"], false, "{out}");
        assert_eq!(out["no_effect_because"], "follows_model");
    }
}

#[test]
fn what_does_not_show_is_told() {
    let set = |op: &str, more: Value| {
        let mut call = more;
        call["op"] = op.into();
        call
    };
    let (_files, mut session) = scene("told", true);
    let boxed = |more: Value| {
        let mut call = set("accessory.set", more);
        call["accessory"] = "box".into();
        call
    };
    for (op, want) in [
        (set("camera.set", json!({ "distance": 50 })), vec![]),
        (
            set("light.set", json!({ "color": [0.1, 0.2, 0.3] })),
            vec!["NOT_DRAWN"],
        ),
        (
            set("light.set", json!({ "direction": [0, 1, 0], "frame": 0 })),
            vec!["NO_GROUND_SHADOW"],
        ),
        (
            set("shadow.set", json!({ "range": 5000 })),
            vec!["NOT_DRAWN"],
        ),
        (
            set(
                "shadow.set",
                json!({ "mode": "mode1", "range": 0, "frame": 0 }),
            ),
            vec!["NO_SHADOW"],
        ),
        (set("shadow.set", json!({ "map_size": 4096 })), vec![]),
        (boxed(json!({ "scale": 3 })), vec!["NOT_DRAWN"]),
        (boxed(json!({ "additive": true })), vec![]),
        (boxed(json!({ "scale": 3, "frame": 0 })), vec![]),
        (
            set("accessory.order", json!({ "before_models": 0 })),
            vec!["ORDER_NOT_SHOWN"],
        ),
    ] {
        let out = one(&mut session, op.clone());
        assert_eq!(warned(&out), want, "{op}");
    }
    let (_files, mut session) = scene("told-model", false);
    for (op, want) in [
        (
            set("camera.set", json!({ "distance": 50 })),
            vec!["VIEW_ONLY"],
        ),
        (set("camera.set", json!({ "fov_deg": 50 })), vec![]),
        (
            set("camera.set", json!({ "distance": 50, "frame": 0 })),
            vec![],
        ),
        (
            set("camera.move", json!({ "move": [1, 0, 0] })),
            vec!["VIEW_ONLY"],
        ),
        (
            set("light.set", json!({ "color": [0.1, 0.2, 0.3] })),
            vec![],
        ),
    ] {
        let out = one(&mut session, op.clone());
        assert_eq!(warned(&out), want, "{op}");
    }
}

#[test]
fn wrong_views_and_values_are_refused() {
    let (files, mut session) = scene("wrong", true);
    let second = json!({ "op": "accessory.load", "path": files.0.join("cube.x"), "as": "lid" });
    done(&mut session, json!([second]));
    let bytes = saved(&session);
    let cases = [
        (json!({ "op": "camera.set" }), "BAD_ARGS", ""),
        (
            json!({ "op": "camera.set", "fov_deg": 126 }),
            "BAD_ARGS",
            "fov_deg",
        ),
        (
            json!({ "op": "camera.set", "parent": { "model": "m9" } }),
            "NOT_FOUND",
            "parent.model",
        ),
        (
            json!({ "op": "camera.set", "parent": { "model": "m1", "bone": "#99" } }),
            "NOT_FOUND",
            "parent.bone",
        ),
        (
            json!({ "op": "camera.set", "parent": { "model": "m1" }, "distance": 5 }),
            "BAD_ARGS",
            "distance",
        ),
        (json!({ "op": "camera.move" }), "BAD_ARGS", ""),
        (json!({ "op": "view.set" }), "BAD_ARGS", ""),
        (
            json!({ "op": "view.set", "offset": [1, 2] }),
            "BAD_ARGS",
            "offset",
        ),
        (
            json!({ "op": "view.set", "preset": "reset" }),
            "BAD_ARGS",
            "preset",
        ),
        (json!({ "op": "light.set" }), "BAD_ARGS", ""),
        (
            json!({ "op": "light.set", "color": [2, 0, 0] }),
            "BAD_ARGS",
            "color[0]",
        ),
        (
            json!({ "op": "light.set", "direction": [0, 0, 0] }),
            "BAD_ARGS",
            "direction",
        ),
        (json!({ "op": "shadow.set" }), "BAD_ARGS", ""),
        (
            json!({ "op": "shadow.set", "range": 10000 }),
            "BAD_ARGS",
            "range",
        ),
        (
            json!({ "op": "shadow.set", "map_size": 1024 }),
            "BAD_ARGS",
            "map_size",
        ),
        (
            json!({ "op": "accessory.set", "accessory": "box" }),
            "BAD_ARGS",
            "",
        ),
        (
            json!({ "op": "accessory.set", "accessory": "nothing", "scale": 1 }),
            "NOT_FOUND",
            "accessory",
        ),
        (
            json!({ "op": "accessory.set", "accessory": "box", "opacity": 1.5 }),
            "BAD_ARGS",
            "opacity",
        ),
        (
            json!({ "op": "accessory.set", "accessory": "box", "additive": true, "frame": 5 }),
            "BAD_ARGS",
            "frame",
        ),
        (
            json!({ "op": "accessory.set", "accessory": "box", "name": "" }),
            "BAD_ARGS",
            "name",
        ),
        (
            json!({ "op": "accessory.set", "accessory": "box", "name": "🎀" }),
            "BAD_ARGS",
            "name",
        ),
        (
            json!({ "op": "accessory.set", "accessory": "box", "name": "あ".repeat(50) }),
            "BAD_ARGS",
            "name",
        ),
        (json!({ "op": "accessory.order" }), "BAD_ARGS", ""),
        (
            json!({ "op": "accessory.order", "order": ["box"] }),
            "BAD_ARGS",
            "order",
        ),
        (
            json!({ "op": "accessory.order", "order": ["box", "lid", "a1"] }),
            "BAD_ARGS",
            "order[2]",
        ),
        (
            json!({ "op": "accessory.order", "before_models": 3 }),
            "BAD_ARGS",
            "before_models",
        ),
    ];
    for (op, code, at) in cases {
        let answer = edit(&mut session, json!([op]));
        assert_eq!(answer["ok"], false, "{op}");
        assert_eq!(refused(&answer), (code, at), "{answer}");
        assert!(saved(&session) == bytes, "{op}");
    }
    let tie = json!({ "op": "camera.set", "parent": { "model": "m1" } });
    one(&mut session, tie);
    for (op, at) in [
        (json!({ "op": "camera.set", "distance": 5 }), "distance"),
        (json!({ "op": "view.set", "distance": 5 }), "distance"),
        (
            json!({ "op": "camera.move", "move": [1, 0, 0], "space": "world" }),
            "space",
        ),
    ] {
        let answer = edit(&mut session, json!([op]));
        assert_eq!(refused(&answer), ("BAD_ARGS", at), "{answer}");
    }
}

/// Moves add up, but not to what no file holds.
#[test]
fn a_move_out_of_the_numbers_is_refused() {
    let (_files, mut session) = scene("far", true);
    for frame in [None, Some(100)] {
        for (at, way) in [
            ("move", json!([3e38, 0, 0])),
            ("rotate_deg", json!([0, 3e38, 0])),
        ] {
            let mut op = json!({ "op": "camera.move", "space": "world", at: way });
            if let Some(frame) = frame {
                op["frame"] = json!(frame);
            }
            one(&mut session, op.clone());
            let bytes = saved(&session);
            let answer = edit(&mut session, json!([op]));
            assert_eq!(refused(&answer), ("BAD_ARGS", at), "{answer}");
            assert!(saved(&session) == bytes);
        }
    }
}

/// What runs while the scene plays is what the window can do then.
#[test]
fn the_keys_of_the_camera_wait_for_the_end_of_the_playback() {
    let (_files, mut session) = scene("plays", false);
    one(
        &mut session,
        json!({ "op": "playback.set", "playing": true }),
    );
    for op in [
        json!({ "op": "camera.set", "distance": 5 }),
        json!({ "op": "camera.set", "distance": 5, "frame": 3 }),
        json!({ "op": "camera.set", "distance": 5, "follow_in_model_mode": true }),
        json!({ "op": "camera.move", "move": [1, 0, 0] }),
        json!({ "op": "view.set", "preset": "near_ground" }),
        json!({ "op": "light.set", "color": [0, 0, 0] }),
        json!({ "op": "accessory.set", "accessory": "box", "scale": 2 }),
        json!({ "op": "accessory.order", "before_models": 0 }),
    ] {
        let answer = edit(&mut session, json!([op]));
        assert_eq!(answer["errors"][0]["code"], "PLAYING", "{op} {answer}");
    }
    for op in [
        json!({ "op": "view.set", "preset": "back" }),
        json!({ "op": "shadow.set", "mode": "off", "frame": 3 }),
        json!({ "op": "shadow.set", "map_size": 4096 }),
        json!({ "op": "camera.set", "follow_in_model_mode": true }),
    ] {
        assert_eq!(one(&mut session, op)["changed"], true);
    }
    assert!(session.scene().unwrap().0.playing());
}
