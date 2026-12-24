//! The pose of the bones, the morphs and the outside parents. `ui_dialog` holds them against the
//! boxes, the buttons and the drags of the window.

use super::ac10::{open, program, read};
use super::ac11::args;
use super::{Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::path::Access;
use mds_formats::pmx::{self, Pmx};
use mds_formats::vpd::Vpd;
use serde_json::{json, Value};

pub const ELSEWHERE: &[Elsewhere] = &[];

/// At frame 100 with some bones moved, two of them selected, and morphs set. No key has the values.
fn posed(editor: &mut Editor) {
    let slots: Vec<_> = editor.doc.pmm.models.iter().map(|m| m.slot).collect();
    editor.apply(Command::SelectModel(slots[1])).unwrap();
    editor.seek(100).unwrap();
    for morph in 0..4 {
        let value = 0.25;
        editor.apply(Command::SetMorph { morph, value }).unwrap();
    }
    editor.apply(Command::SelectModel(slots[0])).unwrap();
    for bone in [1, 2, 3] {
        let pose = Command::SetBonePose {
            bone,
            translation: [1.0, 2.0, 3.0],
            rotation: [0.1, 0.2, 0.3, 0.927_361_85],
        };
        editor.apply(Command::SelectBones(vec![bone])).unwrap();
        editor.apply(pose).unwrap();
    }
    editor.apply(Command::SelectBones(vec![1, 5])).unwrap();
}

const POSED: Case = Case {
    person: Some(posed),
    ..Case::EDIT
};

const SWING: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx"];
const WITH_VPD: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx", "pose.vpd"];
const LIPS: &[&str] = &[
    "swing600.pmm",
    "chain8*",
    "morph4.pmx",
    "script3/inputs/lips.pmd",
    "vsq/basic.vsq",
];

fn one_bone(out: &Value) {
    assert_eq!(out["bones"], 1, "{out}");
}

fn one_turned(out: &Value) {
    assert_eq!(out["poses"].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(out["skipped"], json!([]), "{out}");
    assert_eq!(out["unregistered"], json!(["センター"]), "{out}");
}

/// One axis of one bone from a box of the window.
macro_rules! one_axis {
    ($row:literal $field:literal $args:literal) => {
        Case {
            rows: &[$row],
            fields: &[$field],
            args: concat!(
                r#"{"op":"pose.set","model":"m1","bones":[{"bone":"センター","#,
                $args,
                "}]}"
            ),
            check: one_bone,
            ..POSED
        }
    };
}

/// One handle of the view.
macro_rules! handle {
    ($row:literal $args:literal) => {
        Case {
            rows: &[$row],
            args: concat!(
                r#"{"op":"pose.transform","model":"m1","bones":["センター"],"#,
                $args,
                "}"
            ),
            check: one_turned,
            ..POSED
        }
    };
}

/// One slider or one box of the morphs.
macro_rules! one_morph {
    ($row:literal $args:literal) => {
        Case {
            rows: &[$row],
            args: concat!(r#"{"op":"morph.set","model":"m2","values":["#, $args, "]}"),
            check: |out| assert_eq!(out["morphs"], 1, "{out}"),
            ..POSED
        }
    };
}

pub const CASES: &[Case] = &[
    Case {
        rows: &["dlg:IDD_OUTSIDE_PARENT"],
        fields: &[
            "IDD_OUTSIDE_PARENT:669",
            "IDD_OUTSIDE_PARENT:673",
            "IDD_OUTSIDE_PARENT:677",
            "IDD_OUTSIDE_PARENT:630",
            "IDD_OUTSIDE_PARENT:688",
            "IDD_OUTSIDE_PARENT:689",
            "IDD_OUTSIDE_PARENT:690",
            "IDD_OUTSIDE_PARENT:691",
            "IDD_OUTSIDE_PARENT:692",
            "IDD_OUTSIDE_PARENT:693",
        ],
        args: r##"{"op":"outside_parent.set","model":"m1","bone":"センター","parent":{"model":"m2","bone":"#1"},"frame":120,"write":"pose"}"##,
        check: |out| {
            assert_eq!(out["keys"], json!({ "display": 0, "bone": 1 }));
            assert_eq!(out["relative"]["position"].as_array().unwrap().len(), 3);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:442"],
        fields: &["IDD_OUTSIDE_PARENT:632"],
        args: r#"{"op":"outside_parent.set","model":"m1","bone":"root","parent":"ground","frame":120,"write":"link"}"#,
        check: |out| {
            assert_eq!(
                (&out["bone"], &out["parent"]),
                (&json!("root"), &json!("ground"))
            );
            assert_eq!(out["keys"], json!({ "display": 1, "bone": 0 }));
            assert_eq!(out["relative"], Value::Null);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:203"],
        verb: Verb::Export,
        args: r#"{"op":"pose.save","model":"m1","bones":"selected","path":"{dir}/out"}"#,
        check: |out| {
            assert_eq!((&out["bones"], &out["frame"]), (&json!(2), &json!(100)));
            assert_eq!(out["from_physics"], json!(["髪1"]), "{out}");
            let path = out["written"][0].as_str().unwrap();
            let vpd = Vpd::read(&std::fs::read(path).unwrap()).unwrap();
            assert!(path.ends_with("out.vpd"));
            assert_eq!(vpd.bones[0].translation, [1.0, 2.0, 3.0]);
        },
        ..POSED
    },
    Case {
        rows: &["dlg:IDD_BONE_NUMERIC_INPUT", "menu:300", "mouse:bone-drag"],
        args: r#"{"op":"pose.set","model":"m1","frame":40,"bones":[
            {"bone":"センター","position":[1,null,-3],"rotation_deg":[10,20,30]},
            {"bone":"頭","rotation_quat":[0,0,0.6,0.8]}]}"#,
        check: |out| {
            assert_eq!(
                out["keys"],
                json!({ "frame": 40, "added": 2, "replaced": 0 }),
                "{out}"
            );
            assert_eq!(out["bones"], 2);
        },
        ..Case::EDIT
    },
    one_axis!("ctl:544" "IDD_BONE_NUMERIC_INPUT:637" r#""position":[4,null,null]"#),
    one_axis!("ctl:545" "IDD_BONE_NUMERIC_INPUT:638" r#""position":[null,4,null]"#),
    one_axis!("ctl:546" "IDD_BONE_NUMERIC_INPUT:639" r#""position":[null,null,4]"#),
    one_axis!("ctl:547" "IDD_BONE_NUMERIC_INPUT:640" r#""rotation_deg":[4,null,null]"#),
    one_axis!("ctl:548" "IDD_BONE_NUMERIC_INPUT:641" r#""rotation_deg":[null,4,null]"#),
    one_axis!("ctl:549" "IDD_BONE_NUMERIC_INPUT:642" r#""rotation_deg":[null,null,4]"#),
    one_axis!("ctl:537" "IDD_BONE_NUMERIC_INPUT:637" r#""position":[0,null,null]"#),
    one_axis!("ctl:538" "IDD_BONE_NUMERIC_INPUT:638" r#""position":[null,0,null]"#),
    one_axis!("ctl:539" "IDD_BONE_NUMERIC_INPUT:639" r#""position":[null,null,0]"#),
    one_axis!("ctl:540" "IDD_BONE_NUMERIC_INPUT:640" r#""rotation_deg":[0,null,null]"#),
    one_axis!("ctl:541" "IDD_BONE_NUMERIC_INPUT:641" r#""rotation_deg":[null,0,null]"#),
    one_axis!("ctl:542" "IDD_BONE_NUMERIC_INPUT:642" r#""rotation_deg":[null,null,0]"#),
    handle!("mouse:tool-rotate-gizmo-x" r#""rotate":{"axis":"y","angle_deg":10,"space":"view","view_deg":[10,20,0]}"#),
    handle!("mouse:tool-rotate-gizmo-y" r#""rotate":{"axis":"x","angle_deg":10,"space":"view","view_deg":[10,20,0]}"#),
    handle!("mouse:tool-rotate-gizmo-ring" r#""rotate":{"axis":"z","angle_deg":10,"space":"view","view_deg":[10,20,0]}"#),
    handle!("mouse:tool-move-gizmo-horizontal" r#""move":{"delta":[2,0,0],"space":"view","view_deg":[10,20,0]}"#),
    handle!("mouse:tool-move-gizmo-vertical" r#""move":{"delta":[0,2,0],"space":"view","view_deg":[10,20,0]}"#),
    handle!("mouse:tool-move-gizmo-plane" r#""move":{"delta":[2,2,0],"space":"view","view_deg":[10,20,0]}"#),
    handle!("mouse:tool-model-local-rotate-x" r#""rotate":{"axis":"x","angle_deg":10}"#),
    handle!("mouse:tool-model-local-rotate-y" r#""rotate":{"axis":"y","angle_deg":10}"#),
    handle!("mouse:tool-model-local-rotate-z" r#""rotate":{"axis":"z","angle_deg":10}"#),
    handle!("mouse:tool-model-local-translate-x" r#""move":{"delta":[2,0,0],"space":"local"}"#),
    handle!("mouse:tool-model-local-translate-y" r#""move":{"delta":[0,2,0]}"#),
    handle!("mouse:tool-model-local-translate-z" r#""move":{"delta":[0,0,2],"space":"local"}"#),
    Case {
        args: r#"{"op":"pose.transform","model":"m1","frame":100,"bones":["首","頭","センター"],"pivot":"首",
            "rotate":{"axis":"x","angle_deg":10}}"#,
        check: |out| {
            let skipped = json!([{ "bone": "頭", "reason": "not_move_or_ik" }]);
            assert_eq!(out["skipped"], skipped, "{out}");
            assert_eq!(out["keys"]["frame"], 100, "{out}");
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:495"],
        args: r#"{"op":"pose.reset","model":"m1","bones":"all"}"#,
        check: |out| assert_eq!(out["bones"], 9, "{out}"),
        ..POSED
    },
    Case {
        rows: &["menu:302"],
        args: r#"{"op":"pose.reset","model":"m1","bones":["センター"],"what":"rotation"}"#,
        check: one_bone,
        ..POSED
    },
    Case {
        rows: &["ctl:496", "ctl:497"],
        args: r#"{"op":"pose.copy","model":"m1","bones":["センター","頭"],"to_model":"m3","frame":50}"#,
        check: |out| {
            assert_eq!((&out["copied"], &out["unmatched"]), (&json!(2), &json!([])));
        },
        ..POSED
    },
    Case {
        rows: &["ctl:498"],
        args: r#"{"op":"pose.copy","model":"m1","bones":["センター"],"from_frame":100,"mirror":true,"frame":50}"#,
        check: |out| assert_eq!(out["mirrored_onto_itself"], json!(["センター"]), "{out}"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:202", "drop:vpd"],
        files: WITH_VPD,
        args: r#"{"op":"pose.load","model":"m1","path":"{dir}/pose.vpd","frame":50}"#,
        check: |out| {
            assert_eq!(out["matched"], 3, "{out}");
            assert_eq!(out["file_model_name"], "chain8", "{out}");
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:230"],
        args: r#"{"op":"morph.set","model":"m2","values":[],"reset_others":true}"#,
        check: |out| assert_eq!(out["morphs"], 4, "{out}"),
        ..POSED
    },
    one_morph!("ctl:505" r#"{"morph":"まばたき","value":0.35}"#),
    one_morph!("ctl:506" r#"{"morph":"まばたき","value":1.5}"#),
    one_morph!("ctl:510" r#"{"morph":"あ","value":0.35}"#),
    one_morph!("ctl:511" r#"{"morph":"あ","value":1.5}"#),
    one_morph!("ctl:515" r#"{"morph":"い","value":0.35}"#),
    one_morph!("ctl:516" r#"{"morph":"い","value":1.5}"#),
    one_morph!("ctl:520" r#"{"morph":"う","value":0.35}"#),
    one_morph!("ctl:521" r#"{"morph":"う","value":1.5}"#),
    Case {
        rows: &["menu:227", "dlg:IDD_REGISTER_BLINKING"],
        fields: &["IDD_REGISTER_BLINKING:618", "IDD_REGISTER_BLINKING:619"],
        args: r#"{"op":"morph.blink","model":"m2","from":1000,"to":2000,"seed":5}"#,
        check: |out| {
            let keys = out["added"].as_u64().unwrap() + out["replaced"].as_u64().unwrap();
            assert_eq!(out["blinks"].as_u64().unwrap() * 4, keys, "{out}");
            assert!(out["first_frame"].as_u64().unwrap() > 1000);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:224", "drop:vsq"],
        files: LIPS,
        before: &[r#"{"op":"model.load","path":"{dir}/lips.pmd","as":"lips"}"#],
        args: r#"{"op":"morph.lip_sync","model":"lips","path":"{dir}/basic.vsq"}"#,
        check: |out| {
            assert!(out["added"].as_u64().unwrap() > 4, "{out}");
            assert_eq!(out["by_morph"].as_object().unwrap().len(), 4);
            assert_eq!(out["log_truncated"], false);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:225", "dlg:IDD_FRAME_SHIFT"],
        fields: &["IDD_FRAME_SHIFT:616"],
        args: r#"{"op":"morph.shift_lips","model":"m2","frames":-60}"#,
        check: |out| {
            assert!(out["moved"].as_u64().unwrap() > 0, "{out}");
            assert_eq!(out.get("reason"), None, "{out}");
        },
        ..Case::EDIT
    },
];

fn scene(name: &str) -> (Scratch, Session) {
    let scratch = Scratch::new(name, WITH_VPD);
    let session = open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    (scratch, session)
}

fn edit(session: &mut Session, ops: Value) -> Value {
    session.call(Verb::Edit, &json!({ "ops": ops }))
}

fn done(session: &mut Session, op: Value) -> Value {
    let answer = edit(session, json!([op]));
    assert_eq!(answer["ok"], true, "{answer}");
    answer["results"][0].clone()
}

fn codes(out: &Value) -> Vec<&str> {
    let warnings = out["warnings"].as_array().unwrap().iter();
    warnings.map(|w| w["code"].as_str().unwrap()).collect()
}

/// Changes a bone of the PMX `name` of the folder.
fn rework(scratch: &Scratch, name: &str, bone: usize, change: impl Fn(&mut pmx::Bone)) {
    let path = scratch.0.join(name);
    let mut model = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    change(&mut model.bones[bone]);
    std::fs::write(&path, model.write().unwrap()).unwrap();
}

/// The keys of the bones of a model at a frame, straight from the document.
fn bone_key(
    session: &Session,
    model: usize,
    bone: u32,
    frame: u32,
) -> Option<([f32; 3], [f32; 4])> {
    let m = &session.scene().unwrap().0.doc.pmm.models[model];
    let key = m.bone_keys.track(bone).find(|k| k.frame == frame)?;
    Some((key.position, key.rotation))
}

/// The values of a VPD go into the keys as they are, also for the bones that the physics moves,
/// after any number of passes of the window.
#[test]
fn a_pose_file_goes_into_the_keys_of_bones_with_bodies() {
    let (scratch, mut session) = scene("vpd");
    let s = &mut session;
    let doc = &s.scene().unwrap().0.doc;
    let bodies: Vec<u32> = (0..9)
        .filter(|&b| doc.has_rigid_body(0, b as usize))
        .collect();
    assert_eq!(bodies, [5, 6, 7]);
    let names = &doc.pmm.models[0].bone_names;
    let mut vpd = Vpd::read(&std::fs::read(scratch.0.join("pose.vpd")).unwrap()).unwrap();
    let like = vpd.bones[0].clone();
    vpd.bones.clear();
    for (i, b) in bodies.iter().chain(&[1]).enumerate() {
        let mut bone = like.clone();
        bone.name = names[*b as usize].clone();
        bone.translation = [0.5 + i as f32, -1.25, 0.0];
        bone.rotation = [0.0, 0.6, 0.0, 0.8];
        vpd.bones.push(bone);
    }
    let mut stranger = like;
    stranger.name = mds_formats::text::Sjis::from_raw(b"nobody".to_vec());
    vpd.bones.push(stranger);
    let path = scratch.0.join("bodies.vpd");
    std::fs::write(&path, vpd.write()).unwrap();
    let load =
        |frame: u32| json!({ "op": "pose.load", "model": "m1", "path": path, "frame": frame });
    for frame in [100, 137] {
        let out = done(s, load(frame));
        assert_eq!(
            (&out["matched"], &out["unmatched_bones"]),
            (&json!(4), &json!(["nobody"]))
        );
        assert_eq!(out["keys"]["frame"], frame);
        assert_eq!(codes(&out), ["PHYSICS_WINS"]);
        for (b, given) in bodies.iter().chain(&[1]).zip(&vpd.bones) {
            let key = bone_key(s, 0, *b, frame).unwrap();
            assert_eq!(key, (given.translation, given.rotation), "{b} {frame}");
        }
    }
    // Again changes nothing.
    let out = done(s, load(137));
    assert_eq!(
        (&out["changed"], &out["keys"]["replaced"]),
        (&json!(false), &json!(0))
    );

    let save = |name: &str, more: Value| {
        let mut op = json!({ "op": "pose.save", "model": "m1", "path": scratch.0.join(name) });
        op.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        op
    };
    // What was written comes back, but where the physics has moved a bone.
    let op = save("back", json!({ "frame": 137, "bones": ["センター", "#5"] }));
    let answer = s.call(Verb::Export, &json!({ "ops": [op] }));
    assert_eq!(
        answer["results"][0]["from_physics"],
        json!(["髪1"]),
        "{answer}"
    );
    let back = Vpd::read(&std::fs::read(scratch.0.join("back.vpd")).unwrap()).unwrap();
    assert_eq!(back.bones[0].translation, vpd.bones[3].translation);
    let turn = back.bones[1].rotation;
    let length: f32 = turn.iter().map(|v| v * v).sum();
    assert!((length - 1.0).abs() < 1e-3, "{turn:?}");
    // The frame of the person and their keys stay.
    let (editor, _) = s.scene().unwrap();
    assert_eq!(editor.doc.pmm.timeline.current_frame, 0);
}

/// Degrees go to a quaternion and back, and what a reading gave changes nothing.
#[test]
fn degrees_and_quaternions_go_round() {
    let (_scratch, mut session) = scene("round");
    let s = &mut session;
    let ask = json!([{ "op": "pose.get", "source": "edited", "model": "m1", "bones": ["首"] }]);
    let angles = [-170.0f64, -89.0, -45.5, -0.1, 0.0, 12.3, 60.0, 89.0, 179.0];
    for x in angles.iter().filter(|x| x.abs() < 90.0) {
        for y in angles {
            for z in [-120.0, 0.0, 33.3, 150.0] {
                let set = |part: Value| {
                    let mut bone = json!({ "bone": "首" });
                    bone.as_object_mut()
                        .unwrap()
                        .extend(part.as_object().unwrap().clone());
                    json!({ "op": "pose.set", "model": "m1", "bones": [bone] })
                };
                done(s, set(json!({ "rotation_deg": [x, y, z] })));
                let shown = read(s, ask.clone())[0]["poses"][0].clone();
                for (given, back) in [x, &y, &z]
                    .iter()
                    .zip(shown["rotation_deg"].as_array().unwrap())
                {
                    let back = back.as_f64().unwrap();
                    // Near a right angle about X an f32 holds the others less well.
                    let off = (*given - back).abs();
                    assert!(
                        off < if x.abs() > 80.0 { 0.02 } else { 0.002 },
                        "{x} {y} {z}: {shown}"
                    );
                }
                for name in ["rotation_deg", "rotation_quat"] {
                    let out = done(s, set(json!({ name: shown[name] })));
                    assert_eq!(out["changed"], false, "{name} {shown}");
                }
            }
        }
    }
}

/// In a scene that nobody has touched, too, whichever operation brings the same values.
#[test]
fn a_pose_that_goes_back_as_it_was_read_changes_nothing() {
    let (scratch, mut session) = scene("back");
    let s = &mut session;
    // The others go into the file as the physics left them.
    let save = json!({ "op": "pose.save", "model": "m3", "path": scratch.0.join("now.vpd"),
        "bones": ["センター", "上半身", "首", "頭"] });
    let saved = s.call(Verb::Export, &json!({ "ops": [save] }));
    assert_eq!(saved["ok"], true, "{saved}");
    let ask = json!([{ "op": "pose.get", "source": "edited", "model": "m3", "bones": "all" }]);
    let poses = read(s, ask)[0]["poses"].clone();
    let poses = poses.as_array().unwrap();
    let set = |names: &[&str]| {
        let bone = |pose: &Value| {
            let mut bone = json!({ "bone": pose["bone"] });
            for name in names {
                bone[name] = pose[name].clone();
            }
            bone
        };
        let bones: Vec<_> = poses.iter().map(bone).collect();
        json!({ "op": "pose.set", "model": "m3", "bones": bones })
    };
    let before = read(s, json!([{ "op": "history.list" }]))[0].clone();
    for op in [
        set(&["position"]),
        set(&["rotation_deg"]),
        set(&["position", "rotation_quat"]),
        json!({ "op": "pose.copy", "model": "m3", "bones": "all" }),
        json!({ "op": "pose.reset", "model": "m3", "bones": "all", "what": "rotation" }),
        json!({ "op": "pose.transform", "model": "m3", "bones": ["首"], "rotate": { "axis": "x", "angle_deg": 0 } }),
        json!({ "op": "pose.load", "model": "m3", "path": scratch.0.join("now.vpd") }),
    ] {
        let out = done(s, op.clone());
        assert_eq!(
            (&out["changed"], &out["unregistered"]),
            (&json!(false), &json!([])),
            "{op}"
        );
    }
    let after = read(s, json!([{ "op": "history.list" }]))[0].clone();
    assert_eq!(after, before);
    assert!(!s.scene().unwrap().0.modified);
}

/// `angle_deg` is what the panel shows more on the same axis, `x` in the view goes to the right
/// and `y` up, however the camera stands.
#[test]
fn a_turn_adds_to_the_same_axis() {
    let (_scratch, mut session) = scene("signs");
    let s = &mut session;
    let shown = |s: &mut Session| {
        let ask = json!([{ "op": "pose.get", "source": "edited", "model": "m1", "bones": ["首"] }]);
        read(s, ask)[0]["poses"][0].clone()
    };
    let near = |a: &Value, b: [f64; 3]| {
        let a = a.as_array().unwrap().iter().map(|v| v.as_f64().unwrap());
        a.zip(b).all(|(a, b)| (a - b).abs() < 1e-3)
    };
    done(
        s,
        json!({ "op": "pose.reset", "model": "m1", "bones": "all" }),
    );
    for (i, axis) in ["x", "y", "z"].into_iter().enumerate() {
        for space in [json!({}), json!({ "space": "view", "view_deg": [0, 0, 0] })] {
            for angle in [25.0, -40.0] {
                done(
                    s,
                    json!({ "op": "pose.reset", "model": "m1", "bones": ["首"] }),
                );
                let mut rotate = json!({ "axis": axis, "angle_deg": angle });
                rotate
                    .as_object_mut()
                    .unwrap()
                    .extend(space.as_object().unwrap().clone());
                done(
                    s,
                    json!({ "op": "pose.transform", "model": "m1", "bones": ["首"], "rotate": rotate }),
                );
                let mut want = [0.0; 3];
                want[i] = angle;
                let pose = shown(s);
                assert!(near(&pose["rotation_deg"], want), "{axis} {space}: {pose}");
                // The same as the number in its box.
                let set = json!({ "op": "pose.set", "model": "m1", "bones": [{ "bone": "首", "rotation_deg": want }] });
                done(s, set);
                assert!(near(&shown(s)["rotation_deg"], want));
            }
        }
    }
    // Where the axes of the view go in the world.
    for (view, x, y) in [
        ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([90.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 90.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    ] {
        for (delta, want) in [([1, 0, 0], x), ([0, 1, 0], y)] {
            done(
                s,
                json!({ "op": "pose.reset", "model": "m1", "bones": "all" }),
            );
            let by = json!({ "delta": delta, "space": "view", "view_deg": view });
            let out = done(
                s,
                json!({ "op": "pose.transform", "model": "m1", "bones": ["センター"], "move": by }),
            );
            assert!(
                near(&out["poses"][0]["position"], want),
                "{view:?} {delta:?}: {out}"
            );
        }
    }
}

/// The axes of the view are those of the picture of a camera with these angles, all three of them.
#[test]
fn the_axes_of_the_view_are_those_of_the_picture() {
    let (scratch, _) = scene("tilt");
    for rotation in [[0.0, 0.0, 0.6], [0.4, -0.9, 0.0], [0.4, -0.9, 0.6]] {
        let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
        let look = Command::SetCamera {
            position: [0.0; 3],
            rotation,
            distance: -45.0,
            fov: 30.0,
            perspective: true,
        };
        editor.apply(Command::SelectCameraMode).unwrap();
        editor.apply(look).unwrap();
        let view = editor.camera_view([600, 600]);
        let s = &mut Session::over(editor, Access::within([&scratch.0]).unwrap());
        let look = read(s, json!([{ "op": "camera.get" }]))[0].clone();
        let view_deg = &look["current"]["rotation_deg"];
        // How far a way in the world goes to the right and up, and whether it goes away.
        let seen = |way: &Value| {
            let way = std::array::from_fn(|i| way[i].as_f64().unwrap() as f32);
            let (to, zero) = (view.clip(way), view.clip([0.0; 3]));
            let [x, y, z] = [0, 1, 2].map(|i| to[i] - zero[i]);
            // 45 units are as wide as the picture.
            [
                x * 22.5,
                y * 22.5,
                if z.abs() < 1e-6 { 0.0 } else { z.signum() },
            ]
        };
        for (i, axis) in ["x", "y", "z"].into_iter().enumerate() {
            let reset = json!({ "op": "pose.reset", "model": "m1", "bones": "all" });
            let mut delta = [0.0; 3];
            delta[i] = 1.0;
            let shift = json!({ "op": "pose.transform", "model": "m1", "bones": ["センター"],
                "move": { "delta": delta, "space": "view", "view_deg": view_deg } });
            let turn = json!({ "op": "pose.transform", "model": "m1", "bones": ["首"],
                "rotate": { "axis": axis, "angle_deg": 180, "space": "view", "view_deg": view_deg } });
            done(s, reset);
            // The panel shows the angles about Y and Z with the other sign.
            let turned = &done(s, turn)["poses"][0]["rotation_quat"];
            let mut ways = vec![(turned.clone(), if i == 0 { 1.0 } else { -1.0 })];
            // A way into the picture is refused.
            if i < 2 {
                ways.push((done(s, shift)["poses"][0]["position"].clone(), 1.0));
            }
            for (way, sign) in ways {
                let (seen, want) = (seen(&way), delta.map(|v| v * sign));
                let near = seen.iter().zip(want).all(|(a, b)| (a - b).abs() < 5e-3);
                assert!(near, "{rotation:?} {axis}: {seen:?} {want:?}");
            }
        }
    }
}

/// A bone whose axis has no direction in the model does not turn about it.
#[test]
fn a_bone_without_an_axis_is_not_turned() {
    for (name, flag, at) in [("fixed", 0x400, "bones"), ("local", 0x800, "rotate.space")] {
        let scratch = Scratch::new(name, &["chain8.pmx"]);
        rework(&scratch, "chain8.pmx", 3, |bone| {
            bone.flags |= flag;
            // X and Z alike leave no way for Y.
            (bone.fixed_axis, bone.local_axes) = ([0.0; 3], [[0.0, 1.0, 0.0]; 2]);
        });
        let mut session = open(&scratch, Some(&super::one_model(&scratch)));
        let s = &mut session;
        let turn = |axis: &str, more: Value| {
            let mut rotate = json!({ "axis": axis, "angle_deg": 180 });
            let more = more.as_object().unwrap().clone();
            rotate.as_object_mut().unwrap().extend(more);
            json!({ "op": "pose.transform", "bones": ["首"], "frame": 5, "rotate": rotate })
        };
        let refused = |s: &mut Session, op: Value, at: &str| {
            let answer = edit(s, json!([op]));
            let e = &answer["errors"][0];
            let want = (json!("BAD_ARGS"), json!(format!("ops[0].{at}")));
            assert_eq!((e["code"].clone(), e["at"].clone()), want, "{answer}");
        };
        let view = || json!({ "space": "view", "view_deg": [0, 0, 0] });
        for axis in ["y", "z"] {
            refused(s, turn(axis, json!({})), at);
        }
        assert_eq!(bone_key(s, 0, 3, 5), None);
        if flag == 0x400 {
            refused(s, turn("y", view()), at);
            continue;
        }
        let shift = json!({ "op": "pose.transform", "bones": ["センター"], "frame": 5,
            "move": { "delta": [0, 1, 0], "space": "local" } });
        assert_eq!(done(s, shift)["keys"]["added"], 1);
        // The axes that are there still work.
        for op in [turn("x", json!({})), turn("y", view())] {
            done(s, op);
            let (_, q) = bone_key(s, 0, 3, 5).unwrap();
            let length: f32 = q.iter().map(|v| v * v).sum();
            assert!((length - 1.0).abs() < 1e-3, "{q:?}");
        }
    }
    // Nor does one move along it.
    let scratch = Scratch::new("way", &["chain8.pmx"]);
    rework(&scratch, "chain8.pmx", 1, |bone| {
        (bone.flags, bone.local_axes) = (bone.flags | 0x800, [[0.0, 1.0, 0.0]; 2]);
    });
    let mut session = open(&scratch, Some(&super::one_model(&scratch)));
    let shift = json!({ "op": "pose.transform", "bones": ["センター"], "move": { "delta": [0, 1, 0], "space": "local" } });
    let e = edit(&mut session, json!([shift]))["errors"][0].clone();
    assert_eq!(
        (&e["code"], &e["at"]),
        (&json!("BAD_ARGS"), &json!("ops[0].move.space")),
        "{e}"
    );
}

/// In its own model a pose stays on the bone that it is of, whatever the bone is called. Elsewhere
/// the first bone of the name takes one pose, and the others say that they had no place.
#[test]
fn a_copy_tells_bones_of_the_same_name_apart() {
    let scratch = Scratch::new("twins", &["chain8.pmx"]);
    let model = Pmx::read(&std::fs::read(scratch.0.join("chain8.pmx")).unwrap()).unwrap();
    rework(&scratch, "chain8.pmx", 3, |bone| {
        bone.name = model.bones[2].name.clone()
    });
    let project = super::one_model(&scratch);
    let mut editor = Editor::open(&project).unwrap();
    editor.load_model(&scratch.0.join("chain8.pmx")).unwrap();
    let mut session = Session::over(editor, Access::within([&scratch.0]).unwrap());
    let s = &mut session;
    let set = json!({ "op": "pose.set", "model": "m1", "frame": 0, "bones": [
        { "bone": "#2", "rotation_deg": [10, 0, 0] }, { "bone": "#3", "rotation_deg": [0, 40, 0] }] });
    done(s, set);
    let [second, third] = [2, 3].map(|b| bone_key(s, 0, b, 0));
    let copy = |bones: Value, frame: u32, more: Value| {
        let mut op = json!({ "op": "pose.copy", "model": "m1", "bones": bones, "from_frame": 0, "frame": frame });
        let more = more.as_object().unwrap().clone();
        op.as_object_mut().unwrap().extend(more);
        op
    };
    let out = done(s, copy(json!(["#3"]), 10, json!({})));
    assert_eq!((&out["copied"], &out["unmatched"]), (&json!(1), &json!([])));
    assert_eq!([2, 3].map(|b| bone_key(s, 0, b, 10)), [None, third]);
    let out = done(s, copy(json!("all"), 20, json!({})));
    assert_eq!((&out["copied"], &out["unmatched"]), (&json!(8), &json!([])));
    assert_eq!([2, 3].map(|b| bone_key(s, 0, b, 20)), [second, third]);
    // Neither has another side.
    let out = done(s, copy(json!(["#2", "#3"]), 30, json!({ "mirror": true })));
    assert_eq!(out["mirrored_onto_itself"], json!(["#2", "#3"]), "{out}");
    let turned = bone_key(s, 0, 3, 30).unwrap().1;
    assert!(turned[1] * third.unwrap().1[1] < 0.0, "{turned:?}");

    let out = done(s, copy(json!("all"), 40, json!({ "to_model": "m2" })));
    assert_eq!(
        (&out["copied"], &out["unmatched"]),
        (&json!(7), &json!(["#3"]))
    );
    assert_eq!([2, 3].map(|b| bone_key(s, 1, b, 40)), [second, None]);
}

/// A key that was there keeps its curve, a new one gets straight ones, and nothing else changes.
#[test]
fn a_pose_with_a_frame_leaves_the_screen_and_the_curves_alone() {
    let scratch = Scratch::new("frame", SWING);
    let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
    posed(&mut editor);
    let s = &mut Session::over(editor, Access::within([&scratch.0]).unwrap());
    let curve = json!({ "op": "keys.set", "model": "m1", "track": "bone:センター",
        "keys": [{ "frame": 200, "curve": [1, 2, 3, 4] }] });
    done(s, curve);
    let kept = |s: &Session| {
        let doc = &s.scene().unwrap().0.doc;
        let m = &doc.pmm.models[0];
        let where_ = (doc.pmm.timeline.current_frame, doc.pmm.selected_model_slot);
        let morphs = m.selection.selected_morphs;
        let picked = (m.selection.selected_bone, morphs, m.selection.combo_index);
        format!("{where_:?} {:?} {picked:?}", m.bone_pose)
    };
    let before = kept(s);
    let ops = |frame: u32| {
        [
            json!({ "op": "pose.set", "bones": [{ "bone": "センター", "position": [9, null, null] }] }),
            json!({ "op": "pose.transform", "bones": ["センター"], "move": { "delta": [0, 1, 0] } }),
            json!({ "op": "pose.reset", "bones": ["センター"] }),
            json!({ "op": "pose.copy", "bones": ["センター"], "from_frame": 599 }),
        ]
        .map(|mut op| {
            op["model"] = "m1".into();
            op["frame"] = frame.into();
            op
        })
    };
    let interpolation = |s: &Session, frame: u32| {
        let m = &s.scene().unwrap().0.doc.pmm.models[0];
        let key = m.bone_keys.track(1).find(|k| k.frame == frame);
        key.unwrap().interpolation
    };
    let bent = interpolation(s, 200);
    for (i, op) in ops(200).into_iter().enumerate() {
        let out = done(s, op.clone());
        assert_eq!(
            out["keys"],
            json!({ "frame": 200, "added": 0, "replaced": 1 }),
            "{op}"
        );
        assert_eq!(
            (kept(s), out.get("unregistered")),
            (before.clone(), None),
            "{op}"
        );
        assert_eq!(interpolation(s, 200), bent);
        let new = ops(610 + i as u32)[i].clone();
        assert_eq!(done(s, new)["keys"]["added"], 1);
        let straight = interpolation(s, 610 + i as u32);
        assert_eq!((straight[0], straight[8]), (20, 107));
    }
    assert_eq!(kept(s), before);
}

/// Where the outcome is up to the physics, the answer says so.
#[test]
fn what_the_physics_moves_is_told() {
    let (_scratch, mut session) = scene("physics");
    let s = &mut session;
    let parent = |bone: &str| {
        json!({ "op": "outside_parent.set", "model": "m1", "bone": "センター", "frame": 60,
            "parent": { "model": "m3", "bone": bone } })
    };
    for (bone, warned) in [("#1", false), ("#4", false), ("#5", true), ("#7", true)] {
        let out = done(s, parent(bone));
        let want: &[&str] = if warned { &["DEPENDS_ON_PHYSICS"] } else { &[] };
        assert_eq!(codes(&out), want, "{out}");
    }
    let set = |bone: &str| {
        json!({ "op": "pose.set", "model": "m1", "frame": 60,
            "bones": [{ "bone": bone, "rotation_deg": [5, null, null] }] })
    };
    assert_eq!(codes(&done(s, set("#4"))), [""; 0]);
    assert_eq!(codes(&done(s, set("#6"))), ["PHYSICS_WINS"]);
    // With the physics of the bone off, its value is what shows.
    let off = json!({ "op": "keys.physics", "model": "m1", "select": { "tracks": ["bone:*"] }, "enabled": false });
    done(s, off);
    assert_eq!(codes(&done(s, set("#6"))), [""; 0]);
    // The others say the same as `pose.set`.
    for (bone, warned) in [("#4", false), ("#6", true)] {
        let want = |code| if warned { vec![code] } else { vec![] };
        let turn = json!({ "op": "pose.transform", "model": "m3", "bones": [bone],
            "rotate": { "axis": "x", "angle_deg": 5 } });
        assert_eq!(codes(&done(s, turn)), want("DEPENDS_ON_PHYSICS"), "{bone}");
        for mut op in [
            json!({ "op": "pose.reset", "bones": [bone] }),
            json!({ "op": "pose.copy", "bones": [bone], "from_frame": 60 }),
        ] {
            op["model"] = "m3".into();
            assert_eq!(codes(&done(s, op.clone())), want("PHYSICS_WINS"), "{op}");
        }
    }
    // Values that the window takes, too, although its handles and sliders do not give them.
    let stiff = json!({ "op": "pose.set", "model": "m3", "bones": [{ "bone": "首", "position": [0, 1, 0] }] });
    assert_eq!(codes(&done(s, stiff)), ["NOT_MOVABLE"]);
    for (value, want) in [(1.0, vec![]), (1.5, vec!["OUT_OF_SLIDER"])] {
        let set = json!({ "op": "morph.set", "model": "m2", "values": [{ "morph": "あ", "value": value }] });
        assert_eq!(codes(&done(s, set)), want);
    }
}

/// The physics reaches a bone through the outside parents as well, those of the whole model and
/// those of other models included, also when it lets go of them.
#[test]
fn the_physics_is_told_through_the_outside_parents() {
    let (scratch, _) = scene("through");
    let tie = |model: &str, bone: &str, parent: Value| {
        json!({ "op": "outside_parent.set", "model": model, "bone": bone, "frame": 60,
            "parent": parent, "write": "link" })
    };
    let on = |model: &str, bone: &str| json!({ "model": model, "bone": bone });
    let free = json!({ "op": "outside_parent.set", "model": "m3", "bone": "センター",
        "parent": null, "frame": 60 });
    let turn = json!({ "op": "pose.transform", "model": "m3", "bones": ["首"], "frame": 60,
        "rotate": { "axis": "x", "angle_deg": 5 } });
    let warned: &[&str] = &["DEPENDS_ON_PHYSICS"];
    for (ties, want) in [
        (vec![tie("m3", "センター", on("m1", "#7"))], warned),
        (vec![tie("m3", "センター", on("m1", "#4"))], &[]),
        (vec![tie("m3", "root", on("m1", "#7"))], warned),
        // Its own parent stands for nothing while it hangs on another.
        (
            vec![
                tie("m3", "root", on("m1", "#7")),
                tie("m3", "センター", json!("ground")),
            ],
            &[],
        ),
        (
            vec![
                tie("m3", "センター", on("m4", "#1")),
                tie("m4", "センター", on("m1", "#7")),
            ],
            warned,
        ),
        // In a circle.
        (
            vec![
                tie("m3", "センター", on("m4", "#1")),
                tie("m4", "センター", on("m3", "#1")),
            ],
            &[],
        ),
    ] {
        let mut session = open(&scratch, Some(&scratch.0.join("swing600.pmm")));
        let s = &mut session;
        for op in &ties {
            done(s, op.clone());
        }
        assert_eq!(codes(&done(s, turn.clone())), want, "{ties:?}");
        let mut here = turn.clone();
        here.as_object_mut().unwrap().remove("frame");
        // The person is at frame 0, before any of it.
        assert_eq!(codes(&done(s, here)), [""; 0], "{ties:?}");
        let lets_go = codes(&done(s, free.clone())).len();
        // Then it hangs on its own model again.
        let own = ties[0]["bone"] == "root";
        assert_eq!(lets_go, usize::from(own || !want.is_empty()), "{ties:?}");
    }
}

/// Where the bone is at frame 60, in the project as it would be saved.
fn place(scratch: &Scratch, s: &Session, model: &str, bone: &str) -> Vec<f64> {
    let path = scratch.0.join("now.pmm");
    std::fs::write(&path, s.scene().unwrap().0.doc.save().unwrap()).unwrap();
    let mut editor = Editor::open(&path).unwrap();
    editor.seek(60).unwrap();
    // The matrices of a model that hangs on a later one take another pass.
    (0..4).for_each(|_| editor.pump(0).unwrap());
    let s = &mut Session::over(editor, Access::within([&scratch.0]).unwrap());
    let ask = json!([{ "op": "pose.get", "source": "displayed", "model": model,
        "bones": [bone], "world": true }]);
    let at = read(s, ask)[0]["poses"][0]["world_position"].clone();
    let at = at.as_array().unwrap().iter().map(|v| v.as_f64().unwrap());
    at.collect()
}

/// The largest difference on one axis.
fn far(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
}

/// A bone that comes to hang on another model stays where it was, and goes with it from there.
#[test]
fn an_outside_parent_keeps_the_bone_in_its_place() {
    let (scratch, mut session) = scene("parent");
    let s = &mut session;
    let world = |s: &Session| place(&scratch, s, "m1", "センター");
    let before = world(s);
    let turn = json!({ "op": "pose.set", "model": "m3", "frame": 60,
        "bones": [{ "bone": "#1", "position": [3, 1, -2], "rotation_deg": [20, 50, -30] }] });
    let set = json!({ "op": "outside_parent.set", "model": "m1", "bone": "センター", "frame": 60,
        "parent": { "model": "m3", "bone": "#1" } });
    let answer = edit(s, json!([turn, set]));
    assert_eq!(answer["ok"], true, "{answer}");
    let after = world(s);
    assert!(far(&before, &after) < 1e-3, "{before:?} {after:?}");
    let turn = json!({ "op": "pose.set", "model": "m3", "frame": 60, "bones": [{ "bone": "#1", "position": [8, 1, -2] }] });
    done(s, turn);
    let moved = world(s);
    assert!(
        (moved[0] - after[0] - 5.0).abs() < 1e-3,
        "{after:?} {moved:?}"
    );
    // It stays, too, when it lets go of one that hangs on yet another, both of them posed later.
    let on = |model: &str, parent: Value| json!({ "op": "outside_parent.set", "model": model, "bone": "センター", "frame": 60, "parent": parent });
    let bone = |model: &str| json!({ "model": model, "bone": "#1" });
    let turn = json!({ "op": "pose.set", "model": "m4", "frame": 60,
        "bones": [{ "bone": "#1", "position": [-4, 2, 1], "rotation_deg": [70, -20, 40] }] });
    done(s, turn.clone());
    done(s, on("m3", bone("m4")));
    let mut again = turn;
    again["bones"][0]["rotation_deg"] = json!([-15, 80, 10]);
    done(s, again);
    let before = world(s);
    assert!(far(&before, &moved) > 1.0, "{before:?} {moved:?}");
    done(s, on("m1", Value::Null));
    let after = world(s);
    assert!(far(&before, &after) < 1e-3, "{before:?} {after:?}");
    // The other parents of the key stay.
    done(s, on("m1", bone("m3")));
    let root = json!({ "op": "outside_parent.set", "model": "m1", "bone": "root", "frame": 60, "parent": "ground" });
    done(s, root);
    let get = json!([{ "op": "keys.get", "model": "m1", "select": { "tracks": ["display"], "frames": [60] } }]);
    let key = read(s, get)[0]["tracks"][0]["keys"][0].clone();
    assert_eq!(key["outside_parent"].as_array().unwrap().len(), 2, "{key}");
}

/// A bone without a parent in its file goes with the whole model once it lets go, and the pose that
/// is to keep its place leaves that out, as in the window.
#[test]
fn a_bone_without_a_parent_lets_go_to_what_the_whole_model_hangs_on() {
    let (scratch, _) = scene("whole");
    let on = |bone: &str| json!({ "model": "m1", "bone": bone });
    let tie = |bone: &str, parent: &Value| json!({ "op": "outside_parent.set", "model": "m3", "bone": bone, "frame": 60, "parent": parent });
    let turn = json!({ "op": "pose.set", "model": "m1", "frame": 60,
        "bones": [{ "bone": "頭", "rotation_deg": [60, 0, 80] }] });
    let ground = json!("ground");
    let left_out: &[&str] = &["ROOT_PARENT_LEFT_OUT"];
    for (root, bone, from, to, want) in [
        (
            on("#7"),
            "#0",
            &ground,
            Value::Null,
            &["DEPENDS_ON_PHYSICS", "ROOT_PARENT_LEFT_OUT"][..],
        ),
        (on("#4"), "#0", &ground, Value::Null, left_out),
        (on("#4"), "#0", &on("#4"), Value::Null, left_out),
        // It stays on the ground, and on what the whole model hangs on.
        (on("#4"), "#0", &on("#4"), ground.clone(), &[]),
        (on("#4"), "#0", &ground, on("#4"), &[]),
        // Nothing carries the whole model.
        (ground.clone(), "#0", &on("#4"), Value::Null, &[]),
        (Value::Null, "#0", &on("#4"), Value::Null, &[]),
        // Its parent has been carried along already.
        (on("#4"), "#1", &ground, Value::Null, &[]),
    ] {
        let mut session = open(&scratch, Some(&scratch.0.join("swing600.pmm")));
        let s = &mut session;
        done(s, turn.clone());
        done(s, tie("root", &root));
        done(s, tie(bone, from));
        let before = place(&scratch, s, "m3", bone);
        let out = done(s, tie(bone, &to));
        let after = place(&scratch, s, "m3", bone);
        let case = format!("{root} {bone} {from} {to}: {before:?} {after:?}");
        assert_eq!(codes(&out), want, "{case}");
        assert_eq!(far(&before, &after) < 1e-3, want.is_empty(), "{case}");
    }
}

#[test]
fn a_seed_gives_the_same_blinks() {
    let (_scratch, mut session) = scene("seed");
    let s = &mut session;
    let blink = |seed: Value| {
        let mut op = json!({ "op": "morph.blink", "model": "m2", "from": 0, "to": 3000 });
        if seed != Value::Null {
            op["seed"] = seed;
        }
        op
    };
    let keys = |s: &Session| {
        let m = &s.scene().unwrap().0.doc.pmm.models[1];
        m.morph_keys
            .track(0)
            .map(|k| (k.frame, k.value))
            .collect::<Vec<_>>()
    };
    let run = |s: &mut Session, seed: Value| {
        let clear = json!({ "op": "keys.delete", "model": "m2", "select": { "tracks": ["morph:まばたき"] } });
        done(s, clear);
        let out = done(s, blink(seed));
        (keys(s), out)
    };
    let (first, out) = run(s, json!(7));
    assert_eq!(out["seed"], 7);
    assert_eq!(run(s, json!(7)).0, first);
    assert_ne!(run(s, json!(8)).0, first);
    let (free, out) = run(s, Value::Null);
    assert_eq!(out["seed"], Value::Null);
    let next = run(s, Value::Null).0;
    assert_ne!(next, free);
    // The numbers of the person go on as if there had been none with a seed.
    let (_scratch, mut session) = scene("seed");
    let s = &mut session;
    assert_eq!(run(s, Value::Null).0, free);
    run(s, json!(7));
    assert_eq!(run(s, Value::Null).0, next);
}

/// `unregistered` has only the bones whose value is not that of their key.
#[test]
fn a_pose_back_on_its_key_is_registered() {
    let (_scratch, mut session) = scene("held");
    let s = &mut session;
    let set = |x: f64, y: f64| {
        json!({ "op": "pose.set", "model": "m3", "bones": [
            { "bone": "センター", "position": [x, null, null] }, { "bone": "首", "rotation_deg": [null, y, null] }] })
    };
    let names = json!(["センター", "首"]);
    assert_eq!(done(s, set(1.0, 10.0))["unregistered"], names);
    let ask =
        json!([{ "op": "pose.get", "source": "keyed", "frame": 0, "model": "m3", "bones": names }]);
    let keyed = read(s, ask)[0]["poses"].clone();
    let x = keyed[0]["position"][0].as_f64().unwrap();
    let out = done(s, set(x, 10.0));
    assert_eq!(
        (&out["changed"], &out["unregistered"]),
        (&json!(true), &json!(["首"]))
    );
}

/// The first morph of a PMD is the face that the others start from.
#[test]
fn the_base_of_the_morphs_stays_as_it_is() {
    let (scratch, _) = scene("base");
    std::fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../tests/fixtures/rust/script3/inputs/lips.pmd"
        ),
        scratch.0.join("lips.pmd"),
    )
    .unwrap();
    let mut editor = Editor::empty();
    editor.apply(Command::NewScene).unwrap();
    editor.load_model(&scratch.0.join("lips.pmd")).unwrap();
    for morph in [0, 1] {
        let value = 0.5;
        editor.apply(Command::SetMorph { morph, value }).unwrap();
    }
    let mut session = Session::over(editor, Access::within([&scratch.0]).unwrap());
    let s = &mut session;
    let count = s.scene().unwrap().0.doc.pmm.models[0].morph_pose.len();
    let clear = |frame: Value| {
        let mut op = json!({ "op": "morph.set", "values": [], "reset_others": true });
        if !frame.is_null() {
            op["frame"] = frame;
        }
        op
    };
    assert_eq!(done(s, clear(Value::Null))["morphs"], count - 1);
    assert_eq!(done(s, clear(json!(7)))["keys"]["added"], count - 1);
    let m = &s.scene().unwrap().0.doc.pmm.models[0];
    assert_eq!(m.morph_pose[..2], [0.5, 0.0]);
    let has = |n| m.morph_keys.track(n).any(|k| k.frame == 7);
    assert_eq!([has(0), has(1)], [false, true]);
    let base = json!({ "op": "morph.set", "values": [{ "morph": "#0", "value": 1 }] });
    let answer = edit(s, json!([base]));
    assert_eq!(
        answer["errors"][0]["at"], "ops[0].values[0].morph",
        "{answer}"
    );
}

/// What cannot be done says where, and leaves everything as it was.
#[test]
fn wrong_poses_and_morphs_are_refused() {
    let (scratch, _) = scene("wrong");
    // One that the window does not show, and does not offer as a parent.
    rework(&scratch, "chain8.pmx", 3, |bone| bone.flags &= !8);
    let mut session = open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    let s = &mut session;
    let [bad, endless] = ["bad.vpd", "endless.vpd"].map(|name| scratch.0.join(name));
    let mut vpd = Vpd::read(&std::fs::read(scratch.0.join("pose.vpd")).unwrap()).unwrap();
    vpd.bones[1].rotation[2] = f32::INFINITY;
    std::fs::write(&endless, vpd.write()).unwrap();
    std::fs::write(&bad, "Vocaloid Pose Data file\r\n\r\nx.osm;\r\n1;\r\n").unwrap();
    let set = |bones: Value| json!({ "op": "pose.set", "model": "m1", "bones": bones });
    let before = s.scene().unwrap().0.doc.save().unwrap();
    for (op, code, at) in [
        (set(json!([])), "BAD_ARGS", "bones"),
        (
            set(
                json!([{ "bone": "首", "position": [1, 0, 0] }, { "bone": "#3", "position": [1, 0, 0] }]),
            ),
            "BAD_ARGS",
            "bones[1].bone",
        ),
        (
            set(json!([{ "bone": "尻尾", "position": [1, 0, 0] }])),
            "NOT_FOUND",
            "bones[0].bone",
        ),
        (
            set(json!([{ "bone": "首", "rotation_quat": [0, 0, 0, 0] }])),
            "BAD_ARGS",
            "bones[0].rotation_quat",
        ),
        (
            json!({ "op": "pose.transform", "model": "m1", "bones": ["首"], "pivot": "頭", "rotate": { "axis": "x", "angle_deg": 1 } }),
            "BAD_ARGS",
            "pivot",
        ),
        (
            json!({ "op": "outside_parent.set", "model": "m1", "bone": "root", "parent": null, "frame": 1, "write": "both" }),
            "BAD_ARGS",
            "write",
        ),
        (
            json!({ "op": "outside_parent.set", "model": "m1", "bone": "頭", "parent": null, "frame": 1 }),
            "BAD_ARGS",
            "bone",
        ),
        (
            json!({ "op": "pose.load", "model": "m1", "path": bad }),
            "UNSUPPORTED_FILE",
            "path",
        ),
        (
            json!({ "op": "pose.load", "model": "m1", "path": endless }),
            "UNSUPPORTED_FILE",
            "path",
        ),
        (
            json!({ "op": "outside_parent.set", "model": "m1", "bone": "センター", "parent": { "model": "m3", "bone": "首" }, "frame": 1 }),
            "BAD_ARGS",
            "parent.bone",
        ),
        (
            json!({ "op": "morph.set", "model": "m2", "values": [] }),
            "BAD_ARGS",
            "values",
        ),
        (
            json!({ "op": "morph.set", "model": "m2", "values": [{ "morph": "あ", "value": 1 }, { "morph": "#1", "value": 0 }] }),
            "BAD_ARGS",
            "values[1].morph",
        ),
        (
            json!({ "op": "morph.blink", "model": "m2", "from": 5, "to": 5 }),
            "BAD_ARGS",
            "to",
        ),
        (
            json!({ "op": "morph.blink", "model": "m1", "from": 5, "to": 50 }),
            "NOT_FOUND",
            "model",
        ),
        (
            json!({ "op": "morph.blink", "model": "m2", "from": 0, "to": 9_999_999, "seed": 1 }),
            "LIMIT",
            "to",
        ),
        (
            json!({ "op": "morph.shift_lips", "model": "m2", "frames": 9_999_999 }),
            "LIMIT",
            "frames",
        ),
    ] {
        let answer = edit(s, json!([op]));
        let e = &answer["errors"][0];
        let want = (json!(code), json!(format!("ops[0].{at}")));
        assert_eq!((e["code"].clone(), e["at"].clone()), want, "{op}: {answer}");
    }
    assert!(s.scene().unwrap().0.doc.save().unwrap() == before);
    let out = done(
        s,
        json!({ "op": "morph.shift_lips", "model": "m1", "frames": 5 }),
    );
    assert_eq!(
        (&out["changed"], out["reason"].is_string()),
        (&json!(false), true)
    );
}

/// Five mouths of a talking face are there for the next process.
#[test]
fn the_keys_of_the_lips_are_there_for_the_next_process() {
    let scratch = Scratch::new("talk", LIPS);
    let there = |name: &str| scratch.0.join(name);
    let mouths = [
        ("あ", 1.0),
        ("い", 0.8),
        ("う", 0.9),
        ("お", 1.0),
        ("あ", 0.25),
    ];
    let ops: Vec<_> = mouths
        .iter()
        .enumerate()
        .map(|(i, (morph, value))| {
            json!({ "op": "morph.set", "model": "m1", "frame": 10 * i, "reset_others": true,
                "values": [{ "morph": morph, "value": value }] })
        })
        .collect();
    let load = json!({ "op": "model.load", "path": there("lips.pmd") });
    let save = json!({ "op": "project.save", "path": there("talk.pmm") });
    let steps = json!({ "steps": [{ "edit": { "ops": [load] } }, { "edit": { "ops": ops } },
        { "export": { "ops": [save] } }] });
    let (lines, code) = program(&args(&["run", "-"], &scratch.0, &[]), &steps.to_string());
    assert_eq!((lines.len(), code), (3, 0), "{lines:?}");

    let get = json!({ "reads": [{ "op": "keys.get", "model": "m1", "select": { "tracks": ["morph:*"] } }] });
    let path = there("talk.pmm");
    let (get, project) = (get.to_string(), path.to_str().unwrap());
    let read = ["--project", project, "--args", &get];
    let (lines, _) = program(&args(&["read"], &scratch.0, &read), "");
    let tracks = lines[0]["results"][0]["tracks"].as_array().unwrap();
    assert_eq!(tracks.len(), 4, "{lines:?}");
    for track in tracks {
        let name = track["track"]
            .as_str()
            .unwrap()
            .trim_start_matches("morph:");
        let want = mouths.iter().enumerate().map(|(i, (morph, value))| {
            let value = if *morph == name { *value } else { 0.0 };
            (10 * i as u64, value)
        });
        let keys = track["keys"].as_array().unwrap().iter();
        let keys = keys.map(|k| (k["frame"].as_u64().unwrap(), k["value"].as_f64().unwrap()));
        let far = |((a, x), (b, y)): ((u64, f64), (u64, f64))| a != b || (x - y).abs() > 1e-6;
        assert_eq!(keys.len(), 5, "{name}");
        assert!(!keys.zip(want).any(far), "{track}");
    }
}
