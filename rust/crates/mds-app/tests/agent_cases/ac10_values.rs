//! The values of the readings against the window and against the files: signs, units, the order of
//! axes, filters, and what changes with `frame`.

use super::ac10::{open, read};
use super::{one_model, Scratch};
use mds_app::editor::Editor;
use mds_app::ui::camera_panel::readout_text;
use mds_app::ui::Ctx;
use mds_doc::{Command, GlobalTrack, Track};
use mds_formats::pmx::{Offsets, Pmx};
use serde_json::{json, Value};
use std::path::PathBuf;

fn apply(editor: &mut Editor, commands: impl IntoIterator<Item = Command>) {
    for command in commands {
        editor.apply(command).unwrap();
    }
}

fn with_ctx<R>(editor: &mut Editor, f: impl FnOnce(&mut Ctx) -> R) -> R {
    f(&mut Ctx {
        editor,
        now_ms: 0,
        egui: None,
        viewport: None,
        status: &mut String::new(),
    })
}

/// The first `count` boxes beside the viewport: position, rotation, distance.
fn boxes(editor: &mut Editor, count: usize) -> Vec<String> {
    with_ctx(editor, |ctx| {
        (0..count).map(|i| readout_text(ctx, i)).collect()
    })
}

/// What those boxes would show for a value of the agent.
fn in_boxes(value: &Value) -> Vec<String> {
    let axes = |key: &str, digits: usize| {
        let all = value[key].as_array().unwrap().iter();
        // The panel has the places in `f32` and the angles in `f64`.
        let all = all.map(move |v| match digits {
            1 => format!("{:.1}", v.as_f64().unwrap()),
            _ => format!("{:.digits$}", v.as_f64().unwrap() as f32),
        });
        all.collect::<Vec<_>>()
    };
    let mut boxes = axes("position", 2);
    boxes.extend(axes("rotation_deg", 1));
    if value.get("fov_deg").is_some() {
        // The place from a bone has its distance in Z.
        let distance = value.get("distance").map_or(0.0, |d| d.as_f64().unwrap());
        boxes.push(format!("{distance:.2}"));
    }
    boxes
}

fn camera(position: [f32; 3], rotation: [f32; 3], distance: f32, perspective: bool) -> Command {
    Command::SetCamera {
        position,
        rotation,
        distance,
        fov: 40.0 + distance / 10.0,
        perspective,
    }
}

/// Keys of the camera with no value at zero, the last ones from a bone.
fn filmed(scratch: &Scratch) -> (PathBuf, Editor) {
    let project = one_model(scratch);
    let mut editor = Editor::open(&project).unwrap();
    apply(&mut editor, [Command::SelectCameraMode]);
    let register = || Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]);
    let keys = [
        (0, camera([1.5, -2.25, 3.75], [-0.3, 0.5, 0.1], -45.0, true)),
        (
            10,
            camera([-4.5, 6.5, -8.5], [0.7, -0.9, -0.2], -20.0, false),
        ),
        (16, camera([2.5, 1.25, -12.5], [0.4, 0.6, 0.3], -30.0, true)),
        (
            20,
            camera([-0.5, 3.25, -7.5], [-0.4, -0.6, 0.2], -30.0, true),
        ),
    ];
    for (frame, camera) in keys {
        editor.seek(frame).unwrap();
        if frame == 16 {
            let of_head = [
                Command::SetCameraParentModel(Some(0)),
                Command::SetCameraParentBone(4),
            ];
            apply(&mut editor, of_head);
        }
        apply(&mut editor, [camera, register()]);
    }
    editor.save_as(&project).unwrap();
    (project, editor)
}

/// Every frame of the camera, between the keys too, is what the window shows there.
#[test]
fn the_camera_reads_as_the_window_shows_it() {
    let scratch = Scratch::new("camera", &["chain8.pmx"]);
    let (project, mut editor) = filmed(&scratch);
    let session = &mut open(&scratch, Some(&project));
    let keys = json!([{ "op": "keys.get", "select": { "tracks": ["camera"] } }]);
    let keys = read(session, keys)[0]["tracks"][0]["keys"].clone();
    let keys = keys.as_array().unwrap();
    assert_eq!(keys.len(), 4);
    for frame in 0..=22 {
        editor.seek(frame).unwrap();
        let window = boxes(&mut editor, 7);
        let look = json!([{ "op": "camera.get", "frame": frame }]);
        let at = read(session, look)[0]["at"].clone();
        assert_eq!(in_boxes(&at["value"]), window, "frame {frame}");
        let parented = !at["value"]["parent"].is_null();
        assert_eq!(parented, window[6] == "0.00", "frame {frame}");
        let shown = editor.doc.camera_controls();
        assert_eq!(at["value"]["orthographic"], shown.orthographic);
        assert_eq!(
            at["value"]["fov_deg"].as_f64().unwrap() as f32,
            shown.fov_deg
        );
        let key = keys.iter().find(|key| key["frame"] == frame);
        assert_eq!(at["keyed"], key.is_some(), "frame {frame}");
        if let Some(key) = key {
            // From a bone, a key has its distance twice, and the window shows it once.
            let mut key = key.clone();
            if parented {
                assert_eq!(key["distance"], key["position"][2]);
                key["distance"] = json!(0);
            }
            assert_eq!(in_boxes(&key), window, "key {frame}");
            assert_eq!(key["parent"], at["value"]["parent"]);
            assert_eq!(key["orthographic"], at["value"]["orthographic"]);
        }
    }
    let head = json!({ "model": "m1", "bone": "頭" });
    assert_eq!(keys[2]["parent"], head);

    // Saved at the last key, and then with a camera that nobody registered.
    let look = json!([{ "op": "camera.get" }]);
    let saved = read(session, look.clone())[0].clone();
    editor.seek(20).unwrap();
    let window = boxes(&mut editor, 7);
    assert_eq!(in_boxes(&saved["current"]), window);
    assert_eq!(
        (&saved["mode"], &saved["unregistered"]),
        (&json!("camera"), &json!(false))
    );
    apply(
        &mut editor,
        [camera([5.5, 4.5, -3.5], [0.2, 0.8, -0.1], -30.0, true)],
    );
    editor.save_as(&project).unwrap();
    let moved = read(&mut open(&scratch, Some(&project)), look)[0].clone();
    assert_eq!(in_boxes(&moved["current"]), boxes(&mut editor, 7));
    assert_eq!(in_boxes(&moved["at"]["value"]), window);
    assert_eq!(moved["unregistered"], true);
    let free = [
        Command::SetCameraParentModel(None),
        camera([5.5, 4.5, -3.5], [0.2, 0.8, -0.1], -35.0, true),
    ];
    apply(&mut editor, free);
    editor.save_as(&project).unwrap();
    let look = json!([{ "op": "camera.get" }]);
    let free = read(&mut open(&scratch, Some(&project)), look)[0].clone();
    assert_eq!(boxes(&mut editor, 7)[6], "35.00");
    assert_eq!(free["view"]["distance"], 35);
    let turned = &free["current"]["rotation_deg"];
    assert_eq!(free["view"]["rotation_deg"], *turned);
}

/// The two poses of a bone and its key are what the window shows for it.
#[test]
fn a_bone_reads_as_the_window_shows_it() {
    let scratch = Scratch::new("bone", &["chain8.pmx"]);
    let project = one_model(&scratch);
    let mut editor = Editor::open(&project).unwrap();
    let edit = |axis, value| Command::BoneReadoutEdit { axis, value };
    apply(&mut editor, [Command::SelectBones(vec![1])]);
    for (frame, values) in [
        (0, [1.5, -2.25, 3.75, 10.0, -20.0, 30.0]),
        (10, [-4.5, 6.5, -8.5, -35.0, 25.0, -15.0]),
    ] {
        editor.seek(frame).unwrap();
        apply(&mut editor, [Command::SelectBones(vec![1])]);
        let values = values.into_iter().enumerate();
        apply(&mut editor, values.map(|(i, v)| edit(i as u8, v)));
        apply(&mut editor, [Command::RegisterBoneKeys]);
    }
    editor.save_as(&project).unwrap();
    let session = &mut open(&scratch, Some(&project));
    let keys = json!([{ "op": "keys.get", "select": { "tracks": ["bone:センター"] } }]);
    let keys = read(session, keys)[0]["tracks"][0]["keys"].clone();
    for frame in 0..=12 {
        editor.seek(frame).unwrap();
        apply(&mut editor, [Command::SelectBones(vec![1])]);
        let window = boxes(&mut editor, 6);
        let keyed =
            json!([{ "op": "pose.get", "source": "keyed", "frame": frame, "bones": ["センター"] }]);
        let keyed = read(session, keyed)[0]["poses"][0].clone();
        assert_eq!(in_boxes(&keyed), window, "frame {frame}");
        if frame % 10 == 0 {
            assert_eq!(in_boxes(&keys[frame as usize / 10]), window);
        }
    }
    // The project was saved at frame 10.
    editor.seek(10).unwrap();
    apply(&mut editor, [Command::SelectBones(vec![1])]);
    let edited = json!([{ "op": "pose.get", "source": "edited", "bones": ["センター"] }]);
    let edited = read(session, edited)[0]["poses"][0].clone();
    assert_eq!(in_boxes(&edited), boxes(&mut editor, 6));
    assert_eq!(in_boxes(&edited)[..3], ["-4.50", "6.50", "-8.50"]);
}

/// Each channel of the curve editor comes back under its name.
#[test]
fn a_curve_belongs_to_its_axis() {
    let scratch = Scratch::new("curves", &["chain8.pmx"]);
    let (project, mut editor) = filmed(&scratch);
    let bone = |channel: u8| [1, 2, 3, 4].map(|n| i32::from(channel) * 10 + n);
    let drag = |track, channels: u8| {
        let points = (0..channels).flat_map(move |channel| {
            let [x1, y1, x2, y2] = bone(channel);
            [(false, [x1, y1]), (true, [x2, y2])].map(|(end, point)| Command::SetKeyInterpolation {
                channel,
                end,
                point,
            })
        });
        let (from, to) = (10, 10);
        let mark = [
            Command::ClearKeySelection,
            Command::SelectKeys { track, from, to },
        ];
        mark.into_iter().chain(points).collect::<Vec<_>>()
    };
    apply(&mut editor, drag(Track::Global(GlobalTrack::Camera), 6));
    apply(&mut editor, [Command::SelectModel(0)]);
    editor.seek(10).unwrap();
    let key = [Command::SelectBones(vec![1]), Command::RegisterBoneKeys];
    apply(&mut editor, key);
    // The rotation stays as it is, and is left out.
    apply(&mut editor, drag(Track::Bone(1), 3));
    editor.save_as(&project).unwrap();
    let look = |tracks: &str, curves: &str| {
        json!({ "op": "keys.get", "curves": curves,
            "select": { "tracks": [tracks], "frames": [10] } })
    };
    let out = read(
        &mut open(&scratch, Some(&project)),
        json!([
            look("camera", "nonlinear"),
            look("bone:センター", "nonlinear"),
            look("bone:センター", "all"),
            look("bone:センター", "none")
        ]),
    );
    let curve = |i: usize| &out[i]["tracks"][0]["keys"][0]["curve"];
    let named = |names: &[&str]| {
        let names = names.iter().enumerate();
        let named = names.map(|(i, name)| (name.to_string(), json!(bone(i as u8))));
        Value::from_iter(named)
    };
    let all = ["x", "y", "z", "rotation", "distance", "fov"];
    assert_eq!(*curve(0), named(&all));
    assert_eq!(*curve(1), named(&all[..3]));
    let mut whole = named(&all[..3]);
    whole["rotation"] = json!("linear");
    assert_eq!(*curve(2), whole);
    assert_eq!(*curve(3), Value::Null);
}

/// The light, the shadow and an accessory have a value for each frame, and one that nobody
/// registered is told apart.
#[test]
fn the_scene_reads_at_its_frame() {
    let scratch = Scratch::new("look", &["chain8.pmx", "golden2/floor.x"]);
    let project = one_model(&scratch);
    let mut editor = Editor::open(&project).unwrap();
    let floor = scratch.0.join("floor.x");
    let load = Command::LoadAccessory {
        path: ".\\floor.x".into(),
        data: std::fs::read(&floor).unwrap(),
    };
    let light = |red, x| Command::SetLight {
        color: [red, 0.25, 0.5],
        direction: [x, -1.0, 0.5],
    };
    let shadow = |mode, range: f32| Command::SetSelfShadow {
        mode,
        distance: (10000.0 - range) / 100000.0,
    };
    let place = |x, opacity, visible| Command::SetAccessory {
        slot: 0,
        visible,
        opacity,
        shadow: visible,
        parent_model: 0,
        parent_bone: 4,
        position: [x, -2.0, 3.0],
        rotation: [0.5, -0.25, 1.0],
        scale: 2.5,
    };
    let register = || {
        Command::RegisterGlobalKeys(vec![
            GlobalTrack::Light,
            GlobalTrack::SelfShadow,
            GlobalTrack::Accessory(0),
        ])
    };
    apply(&mut editor, [Command::SelectCameraMode, load]);
    let first = [
        light(0.75, 0.5),
        shadow(1, 8000.0),
        place(1.0, 0.25, true),
        register(),
    ];
    apply(&mut editor, first);
    editor.seek(20).unwrap();
    let last = [
        light(0.25, -0.5),
        shadow(2, 6000.0),
        place(-3.0, 0.75, false),
        register(),
    ];
    apply(&mut editor, last);
    editor.save_as(&project).unwrap();

    let look = |frame: u32| {
        json!([{ "op": "scene.get", "parts": ["light", "shadow"], "frame": frame },
            { "op": "accessory.list", "frame": frame },
            { "op": "keys.get", "select": { "tracks": ["accessory:*"], "frames": [frame] } }])
    };
    let session = &mut open(&scratch, Some(&project));
    for (frame, red, x, range, place, opacity, visible) in [
        (0, 0.75, 0.5, 8000, 1.0, 0.25, true),
        (20, 0.25, -0.5, 6000, -3.0, 0.75, false),
        (99, 0.25, -0.5, 6000, -3.0, 0.75, false),
    ] {
        let out = read(session, look(frame));
        let (light, shadow) = (&out[0]["light"], &out[0]["shadow"]);
        let value = json!({ "color": [red, 0.25, 0.5], "direction": [x, -1, 0.5] });
        assert_eq!(light["at"]["value"], value, "frame {frame}");
        assert_eq!(light["at"]["keyed"], frame < 99);
        assert_eq!(shadow["at"]["value"]["range"], range);
        let mode = if frame == 0 { "mode1" } else { "mode2" };
        assert_eq!(shadow["at"]["value"]["mode"], mode);
        let floor = &out[1]["accessories"][0];
        let value = &floor["at"]["value"];
        assert_eq!(value["opacity"], opacity, "frame {frame}");
        assert_eq!(value["position"][0].as_f64(), Some(place));
        assert_eq!(value["visible"], visible);
        assert_eq!(value["shadow"], visible);
        assert_eq!(value["scale"], 2.5);
        assert_eq!(value["parent"], json!({ "model": "m1", "bone": "頭" }));
        let turn = value["rotation_deg"].as_array().unwrap().iter();
        let turn: Vec<_> = turn.map(|v| v.as_f64().unwrap().round()).collect();
        assert_eq!(turn, [29.0, -14.0, 57.0]);
        for group in [light, shadow, floor] {
            assert_eq!(group["unregistered"], false, "{group}");
        }
        // The place now is that of the frame the project was saved at.
        assert_eq!(floor["current"]["position"][0], -3);
        assert_eq!(light["current"]["color"][0], 0.25);
        if let Some(track) = out[2]["tracks"].get(0) {
            let mut key = track["keys"][0].clone();
            assert_eq!(key["frame"].take(), json!(frame));
            key.as_object_mut().unwrap().remove("frame");
            assert_eq!(&key, value);
        }
    }
    // Between the keys an accessory stays where it was and only fades.
    let middle = read(session, look(10));
    let red = &middle[0]["light"]["at"]["value"]["color"][0];
    let value = &middle[1]["accessories"][0]["at"]["value"];
    assert_eq!((red, &value["opacity"]), (&json!(0.5), &json!(0.5)));
    assert_eq!(value["position"][0], 1);

    let changed = [light(0.5, 0.5), shadow(1, 5000.0), place_at(7.0)];
    apply(&mut editor, changed);
    editor.save_as(&project).unwrap();
    let out = read(&mut open(&scratch, Some(&project)), look(20));
    let floor = &out[1]["accessories"][0];
    for group in [&out[0]["light"], &out[0]["shadow"], floor] {
        assert_eq!(group["unregistered"], true, "{group}");
    }
    assert_eq!(out[0]["light"]["current"]["color"][0], 0.5);
    assert_eq!(out[0]["shadow"]["current"]["range"], 5000);
    assert_eq!(floor["current"]["position"][0], 7);
    assert_eq!(floor["at"]["value"]["position"][0], -3);
}

fn place_at(x: f32) -> Command {
    Command::SetAccessory {
        slot: 0,
        visible: true,
        opacity: 1.0,
        shadow: true,
        parent_model: -1,
        parent_bone: 0,
        position: [x, 0.0, 0.0],
        rotation: [0.0; 3],
        scale: 1.0,
    }
}

/// Each filter leaves what the model file says, and nothing else.
#[test]
fn a_filter_keeps_what_it_names() {
    let files = ["swing600.pmm", "chain8*", "morph4.pmx"];
    let scratch = Scratch::new("filters", &files);
    let project = scratch.0.join("swing600.pmm");
    let mut editor = Editor::open(&project).unwrap();
    let value = |morph, value| Command::SetMorph { morph, value };
    apply(&mut editor, [Command::SelectModel(1), value(2, 0.5)]);
    apply(&mut editor, [Command::SelectModel(0)]);
    editor.save_as(&project).unwrap();
    let session = &mut open(&scratch, Some(&project));
    let model = Pmx::read(&std::fs::read(scratch.0.join("chain8_ik.pmx")).unwrap()).unwrap();
    let named = |fits: &dyn Fn(usize) -> bool| -> Vec<String> {
        let bones = model.bones.iter().enumerate();
        let bones = bones.filter(|(i, _)| fits(*i));
        bones.map(|(_, b)| b.name.text.clone()).collect()
    };
    let flag = |i: usize, flag: u16| model.bones[i].flags & flag != 0;
    let swings = |i: usize| {
        let mut bodies = model.rigids.iter();
        bodies.any(|r| r.bone == i as i32 && r.mode != 0)
    };
    let all = named(&|_| true);
    for (only, expected) in [
        ("movable", named(&|i| flag(i, 0x4))),
        ("ik", named(&|i| flag(i, 0x20))),
        ("physics", named(&swings)),
        ("outside_parent", named(&|i| flag(i, 0x4) || flag(i, 0x20))),
        ("keyed", all.clone()),
        ("edited", Vec::new()),
    ] {
        let look = json!([{ "op": "bone.list", "model": "m1", "only": only }]);
        let out = read(session, look)[0].clone();
        let bones = out["bones"].as_array().unwrap().iter();
        let bones: Vec<_> = bones.map(|b| b["name"].as_str().unwrap()).collect();
        assert_eq!(bones, expected, "{only}");
        assert_eq!(out["total"], expected.len());
        assert!(only == "keyed" || expected.len() < all.len());
    }

    let out = read(
        session,
        json!([
            { "op": "morph.list", "model": "m2", "nonzero": true },
            { "op": "morph.list", "model": "m2" },
            { "op": "morph.list", "model": "m2", "category": "eye" },
            { "op": "track.list", "model": "m1", "tracks": ["bone:髪*"] },
            { "op": "track.list", "model": "m1", "tracks": ["bone:@physics"] },
            { "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:髪2"], "physics": true } },
            { "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:髪2"] } },
        ]),
    );
    let list = |i: usize, list: &str, key: &str| -> Vec<Value> {
        let all = out[i][list].as_array().unwrap().iter();
        all.map(|v| v[key].clone()).collect()
    };
    assert_eq!(list(0, "morphs", "name"), ["い"]);
    assert_eq!(list(0, "morphs", "value"), [json!(0.5)]);
    assert_eq!(
        list(1, "morphs", "value"),
        [0.0, 0.0, 0.5, 0.0].map(|v| {
            if v == 0.0 {
                json!(0)
            } else {
                json!(v)
            }
        })
    );
    assert_eq!(list(2, "morphs", "name"), ["まばたき"]);
    // One of the keys of the second lock turns the physics off.
    let on = [json!(9), json!(10), json!(21), Value::Null];
    assert_eq!(list(3, "tracks", "physics_on"), on);
    assert_eq!(list(3, "tracks", "keys"), [9, 11, 21, 3]);
    assert_eq!(list(4, "tracks", "physics_on"), on[..3]);
    assert_eq!(out[5]["matched"], 10);
    let keys = out[6]["tracks"][0]["keys"].as_array().unwrap().iter();
    let off: Vec<_> = keys.filter(|k| k["physics"] == false).collect();
    assert_eq!(off.len(), 1);
}

/// Each set of bones and morphs is the one that its name says.
#[test]
fn a_set_holds_what_its_name_says() {
    let files = ["swing600.pmm", "chain8*", "morph4.pmx"];
    let scratch = Scratch::new("sets", &files);
    let change = |file: &str, change: &dyn Fn(&mut Pmx)| {
        let path = scratch.0.join(file);
        let mut model = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
        change(&mut model);
        std::fs::write(&path, model.write().unwrap()).unwrap();
    };
    change("chain8_ik.pmx", &|model| {
        model.bones[2].parent = -1;
        // Hidden, which nobody can select, and with a fixed axis, which one can.
        model.bones[3].flags &= !0x8;
        model.bones[4].flags |= 0x400;
        model.bones[4].fixed_axis = [0.0, 1.0, 0.0];
    });
    change("morph4.pmx", &|model| {
        let kinds = [
            None,
            Some((2, Offsets::Bone(Vec::new()))),
            Some((3, Offsets::Uv(Vec::new()))),
            None,
        ];
        for (i, (morph, kind)) in model.morphs.iter_mut().zip(kinds).enumerate() {
            morph.panel = i as u8 + 1;
            if let Some(kind) = kind {
                (morph.kind, morph.offsets) = kind;
            }
        }
    });
    let project = scratch.0.join("swing600.pmm");
    let mut editor = Editor::open(&project).unwrap();
    apply(&mut editor, [Command::SelectModel(0)]);
    // "Select all" of the window.
    with_ctx(&mut editor, |ctx| mds_app::actions::run(ctx, "ctl:494")).unwrap();
    editor.save_as(&project).unwrap();
    let session = &mut open(&scratch, Some(&project));
    let mut tracks = |model: &str, set: &str| -> Vec<String> {
        let look = json!([{ "op": "track.list", "model": model, "tracks": [set] }]);
        let out = read(session, look);
        let all = out[0]["tracks"].as_array().unwrap().iter();
        let all = all.map(|t| t["track"].as_str().unwrap());
        all.map(|t| t.split_once(':').unwrap().1.into()).collect()
    };
    let operable = tracks("m1", "bone:@operable");
    assert_eq!(tracks("m1", "bone:@root"), ["全ての親", "上半身"]);
    for (set, morphs) in [
        ("@eyebrow", &["まばたき"][..]),
        ("@eye", &["あ"]),
        ("@lip", &["い"]),
        ("@other", &["う"]),
        ("@vertex", &["まばたき", "う"]),
        ("@bone", &["あ"]),
        ("@uv", &["い"]),
    ] {
        assert_eq!(tracks("m2", &format!("morph:{set}")), morphs, "{set}");
    }
    let expected = [
        "全ての親",
        "センター",
        "上半身",
        "頭",
        "髪1",
        "髪2",
        "髪3",
        "髪ＩＫ",
    ];
    assert_eq!(operable, expected);
    let out = read(
        session,
        json!([{ "op": "selection.get" },
            { "op": "bone.list", "model": "m1", "detail": true }]),
    );
    assert_eq!(out[0]["bones"], json!(expected));
    let bones = out[1]["bones"].as_array().unwrap().iter();
    let parents = bones.filter(|b| b["can_be_parent"] == true);
    let parents: Vec<_> = parents.map(|b| b["name"].as_str().unwrap()).collect();
    assert_eq!(parents, expected);
}

/// Of two accessories, the window draws the first one before the models.
#[test]
fn an_accessory_is_drawn_before_or_after_the_models() {
    let scratch = Scratch::new("order", &["chain8.pmx", "golden2/floor.x"]);
    let project = one_model(&scratch);
    let mut editor = Editor::open(&project).unwrap();
    let data = std::fs::read(scratch.0.join("floor.x")).unwrap();
    let load = || Command::LoadAccessory {
        path: ".\\floor.x".into(),
        data: data.clone(),
    };
    let split = Command::SetAccessoryRenderSplit(1);
    apply(
        &mut editor,
        [Command::SelectCameraMode, load(), load(), split],
    );
    editor.save_as(&project).unwrap();
    let look = json!([{ "op": "accessory.list" }]);
    let out = read(&mut open(&scratch, Some(&project)), look);
    let all = out[0]["accessories"].as_array().unwrap().iter();
    let all: Vec<_> = all.map(|a| (&a["order"], &a["before_models"])).collect();
    let (first, second) = ((json!(0), json!(true)), (json!(1), json!(false)));
    assert_eq!(all, [(&first.0, &first.1), (&second.0, &second.1)]);
}

/// What the model file says of a bone, a body and the English names. The file has a value of its
/// own in each field.
#[test]
fn a_model_reads_as_its_file_says() {
    let files = ["swing600.pmm", "chain8*", "morph4.pmx"];
    let scratch = Scratch::new("model", &files);
    let path = scratch.0.join("chain8_ik.pmx");
    let mut model = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    let bone = &mut model.bones[6];
    // It turns half as far as its parent, the other way, on an axis of its own.
    bone.flags |= 0x100 | 0x400 | 0x800;
    (bone.inherit_parent, bone.inherit_ratio) = (5, -0.5);
    bone.fixed_axis = [0.0, 0.6, -0.8];
    bone.local_axes = [[0.0, 1.0, 0.0], [0.0, 0.0, -1.0]];
    let body = &mut model.rigids[5];
    (body.group, body.mask) = (3, !(1 << 2 | 1 << 9));
    body.size = [0.5, 1.5, 2.5];
    (body.shape, body.mass) = (1, 4.0);
    (body.linear_damping, body.angular_damping) = (0.125, 0.25);
    (body.restitution, body.friction) = (0.375, 0.625);
    body.rotation = [0.5, -0.25, 1.0];
    std::fs::write(&path, model.write().unwrap()).unwrap();
    let project = scratch.0.join("swing600.pmm");
    let session = &mut open(&scratch, Some(&project));
    let out = read(
        session,
        json!([
            { "op": "bone.list", "model": "m1", "names": ["髪2"], "detail": true },
            { "op": "physics.get", "model": "m1", "include": ["bodies"], "names": ["#5"] },
            { "op": "physics.get", "model": "m1", "include": ["joints"], "names": ["#1"] },
            { "op": "model.get", "model": "m2", "include": ["english"] },
            { "op": "morph.list", "model": "m2" },
            { "op": "bone.list", "model": "m2" },
        ]),
    );
    let bone = &out[0]["bones"][0];
    let append = json!({ "bone": "髪1", "ratio": -0.5, "rotation": true, "translation": false });
    assert_eq!(bone["append"], append);
    // The axis went through a normalization.
    let axis = bone["fixed_axis"].as_array().unwrap().iter();
    for (shown, stored) in axis.zip([0.0, 0.6, -0.8]) {
        assert!((shown.as_f64().unwrap() - stored).abs() < 1e-6);
    }
    assert_eq!(bone["local_axes"], json!([[0, 1, 0], [0, 0, -1]]));
    assert_eq!((&bone["parent"], &bone["index"]), (&json!(5), &json!(6)));

    let mut body = out[1]["bodies"][0].clone();
    let degrees = body["rotation_deg"].take();
    for (shown, stored) in degrees.as_array().unwrap().iter().zip([0.5, -0.25, 1.0f64]) {
        assert!((shown.as_f64().unwrap() - stored.to_degrees()).abs() < 1e-4);
    }
    let expected = json!({
        "body": "#5", "name": "髪1", "bone": "髪1", "shape": "box", "size": [0.5, 1.5, 2.5],
        "position": body["position"], "rotation_deg": null, "mode": "physics", "mass": 4,
        "group": 4, "no_collide_groups": [3, 10], "linear_damping": 0.125,
        "angular_damping": 0.25, "restitution": 0.375, "friction": 0.625 });
    assert_eq!(body, expected);
    let joint = &out[2]["joints"][0];
    assert_eq!(
        (&joint["body_a"], &joint["body_b"]),
        (&json!("#1"), &json!("#2"))
    );
    let [low, high] = ["rotation_min_deg", "rotation_max_deg"].map(|k| joint[k][0].as_f64());
    assert_eq!(low.map(|v| -v), high);
    assert!((high.unwrap() - 0.5f64.to_degrees()).abs() < 1e-4);

    let model = Pmx::read(&std::fs::read(scratch.0.join("morph4.pmx")).unwrap()).unwrap();
    let english = &out[3]["english"];
    let morphs = model.morphs.iter().skip(1);
    let morphs = morphs.map(|m| json!({ "morph": m.name.text, "name": m.name_en.text }));
    assert_eq!(english["morphs"], morphs.collect::<Value>());
    let bones = model.bones.iter();
    let bones = bones.map(|b| json!({ "bone": b.name.text, "name": b.name_en.text }));
    assert_eq!(english["bones"], bones.collect::<Value>());
    // The lists of names say the same.
    for morph in out[4]["morphs"].as_array().unwrap().iter().skip(1) {
        let pair = json!({ "morph": morph["name"], "name": morph["name_en"] });
        assert!(english["morphs"].as_array().unwrap().contains(&pair));
    }
    assert_eq!(out[5]["bones"][1]["name_en"], "Upper");
}

/// The tool, the marked keys and the target, as the buttons of the window set them.
#[test]
fn the_selection_is_the_one_of_the_window() {
    let scratch = Scratch::new("tools", &["chain8.pmx"]);
    let project = one_model(&scratch);
    let mut editor = Editor::open(&project).unwrap();
    apply(&mut editor, [Command::SelectBones(vec![2, 4])]);
    let look = json!([{ "op": "selection.get" }]);
    for (button, tool) in [
        ("ctl:490", "select"),
        ("ctl:491", "box"),
        ("ctl:492", "move"),
        ("ctl:493", "rotate"),
    ] {
        with_ctx(&mut editor, |ctx| mds_app::actions::run(ctx, button)).unwrap();
        editor.save_as(&project).unwrap();
        let out = read(&mut open(&scratch, Some(&project)), look.clone())[0].clone();
        assert_eq!(out["tool"], tool, "{button}");
        assert_eq!(out["target"], "m1");
        assert_eq!(out["bones"], json!(["上半身", "頭"]));
    }
    apply(&mut editor, [Command::SelectCameraMode]);
    editor.save_as(&project).unwrap();
    let out = read(&mut open(&scratch, Some(&project)), look)[0].clone();
    assert_eq!(out["target"], "camera");
}

/// With the physics off, the bodies wait for a settle that nobody asked for yet.
#[test]
fn a_pose_that_waits_for_the_physics_is_stale() {
    let scratch = Scratch::new("stale", &["chain8.pmx"]);
    let project = one_model(&scratch);
    let look = json!([{ "op": "pose.get", "source": "displayed" },
        { "op": "physics.get" }, { "op": "pose.get", "source": "edited" }]);
    let out = read(&mut open(&scratch, Some(&project)), look.clone());
    assert_eq!(out[0].get("stale"), None);
    assert_eq!(out[1]["settings"]["settle_pending"], false);
    let mut editor = Editor::open(&project).unwrap();
    apply(&mut editor, [Command::SetPhysicsMode(0)]);
    editor.save_as(&project).unwrap();
    let out = read(&mut open(&scratch, Some(&project)), look);
    assert_eq!(out[0]["stale"], true);
    assert_eq!(out[1]["settings"]["mode"], "off");
    assert_eq!(out[1]["settings"]["settle_pending"], true);
    assert_eq!(out[2].get("stale"), None);
}
