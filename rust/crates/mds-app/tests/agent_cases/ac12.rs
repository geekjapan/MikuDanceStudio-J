//! The files that a scene is made of: models, motions, accessories, backgrounds and the sound.

use super::ac10::{pmx_text, program, read};
use super::ac11::args;
use super::{Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_doc::{Command, OutsideParent};
use mds_formats::path::Access;
use mds_formats::pmx::Pmx;
use mds_formats::vmd::{CameraKey, IkKey, LightKey, ShadowKey, Vmd};
use mds_media::avi::{AviWriter, Config};
use serde_json::{json, Value};
use std::path::Path;

pub const ELSEWHERE: &[Elsewhere] = &[];

const CUBE: &[&str] = &[
    "swing600.pmm",
    "chain8*",
    "morph4.pmx",
    "accessory/cube.x",
    "accessory/placed.vac",
];
const FILES: &[&str] = &[
    "swing600.pmm",
    "chain8*",
    "morph4.pmx",
    "golden2/cube.bmp",
    "media/wav/pcm16_mono_11025.wav",
];

const MEDIA: &[&str] = &[
    "swing600.pmm",
    "chain8*",
    "morph4.pmx",
    "../../../rust/crates/mds-media/tests/fixtures/bgmovie/raw24_topdown.avi",
    "../../../rust/crates/mds-media/tests/fixtures/bgmovie/picture.jpg",
];

pub const CASES: &[Case] = &[
    Case {
        rows: &["ctl:435", "drop:pmx"],
        args: r#"{"op":"model.load","path":"{dir}/morph4.pmx","as":"face"}"#,
        check: |out| {
            assert_eq!(
                (&out["model"], &out["format"], &out["morphs"]),
                (&json!("m5"), &json!("pmx"), &json!(4))
            );
            assert_eq!(out["blocked"], json!([]));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["drop:pmd"],
        args: r#"{"op":"model.load","path":"{dir}/chain8.pmd"}"#,
        check: |out| {
            assert_eq!(
                (&out["format"], &out["bones"], &out["name"]),
                (&json!("pmd"), &json!(8), &json!("chain8"))
            );
            assert_ne!((&out["bodies"], &out["joints"]), (&json!(0), &json!(0)));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:437"],
        person: Some(tie),
        args: r#"{"op":"model.delete","model":"m1"}"#,
        check: |out| {
            let detached = json!({ "outside_parents": 1, "camera": true, "accessories": ["a1"] });
            assert_eq!(
                (&out["deleted"], &out["detached"]),
                (&json!("m1"), &detached)
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:209", "drop:vmd"],
        files: &["swing600.pmm", "chain8*", "morph4.pmx", "swing600.vmd"],
        args: r#"{"op":"motion.load","path":"{dir}/swing600.vmd","model":"m1","at_frame":700}"#,
        check: |out| {
            assert_eq!(out["target"], "m1");
            assert_ne!(out["keys"]["bone"], 0);
            assert!(out["first_frame"].as_u64() >= Some(700), "{out}");
        },
        ..Case::EDIT
    },
    Case {
        files: &[
            "camera3.pmm",
            "chain8*",
            "morph4.pmx",
            "script/expected/camera/camera.vmd",
        ],
        project: Some("camera3.pmm"),
        args: r#"{"op":"motion.load","path":"{dir}/camera.vmd"}"#,
        check: |out| {
            assert_eq!(out["target"], "camera");
            assert_ne!(out["keys"]["camera"], 0);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:472", "drop:x"],
        files: CUBE,
        args: r#"{"op":"accessory.load","path":"{dir}/cube.x","as":"box"}"#,
        check: |out| {
            assert_eq!(
                (&out["accessory"], &out["name"], &out["before_models"]),
                (&json!("a1"), &json!("cube.x"), &json!(true))
            );
            assert_eq!(out["value"]["parent"], Value::Null);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["drop:vac"],
        files: CUBE,
        args: r#"{"op":"accessory.load","path":"{dir}/placed.vac"}"#,
        check: |out| {
            assert_eq!(
                (&out["value"]["scale"], &out["value"]["position"]),
                (&json!(2.5), &json!([1, 2, 3]))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:473"],
        files: CUBE,
        before: &[r#"{"op":"accessory.load","path":"{dir}/cube.x","as":"box"}"#],
        args: r#"{"op":"accessory.delete","accessory":"box"}"#,
        check: |out| {
            let deleted = json!({ "accessory": "a1", "name": "cube.x", "keys": 1 });
            assert_eq!(out["deleted"], deleted);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:213", "drop:avi"],
        files: MEDIA,
        args: r#"{"op":"background.set","movie":"{dir}/raw24_topdown.avi"}"#,
        check: |out| {
            let movie = &out["state"]["movie"];
            assert_eq!(
                (&movie["visible"], &movie["size"]),
                (&json!(true), &json!([32, 24]))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:216"],
        files: MEDIA,
        before: &[r#"{"op":"background.set","movie":"{dir}/raw24_topdown.avi"}"#],
        args: r#"{"op":"background.set","movie_visible":false}"#,
        check: |out| assert_eq!(out["state"]["movie"]["visible"], false),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:232", "drop:bmp"],
        files: FILES,
        args: r#"{"op":"background.set","picture":"{dir}/cube.bmp"}"#,
        check: |out| assert_eq!(out["state"]["picture"]["visible"], true),
        ..Case::EDIT
    },
    Case {
        rows: &["drop:jpg"],
        files: MEDIA,
        args: r#"{"op":"background.set","picture":"{dir}/picture.jpg"}"#,
        check: |out| assert_eq!(out["state"]["picture"]["size"], json!([32, 24])),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:233"],
        files: FILES,
        before: &[r#"{"op":"background.set","picture":"{dir}/cube.bmp"}"#],
        args: r#"{"op":"background.set","picture_visible":false}"#,
        check: |out| assert_eq!(out["state"]["picture"]["visible"], false),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:282", "key:B"],
        args: r#"{"op":"background.set","black":true}"#,
        check: |out| assert_eq!(out["state"]["black"], true),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:244"],
        args: r#"{"op":"background.set","screen_capture":"full"}"#,
        check: |out| assert_eq!(out["state"]["screen_capture"], "full"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:245"],
        args: r#"{"op":"background.set","screen_capture":"crop_4_3"}"#,
        check: |out| assert_eq!(out["state"]["screen_capture"], "crop_4_3"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:246"],
        args: r#"{"op":"background.set","screen_capture":"background_movie"}"#,
        check: |out| assert_eq!(out["state"]["screen_capture"], "background_movie"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:243"],
        before: &[r#"{"op":"background.set","screen_capture":"full"}"#],
        args: r#"{"op":"background.set","screen_capture":"off"}"#,
        check: |out| assert_eq!(out["state"]["screen_capture"], "off"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:206", "drop:wav"],
        files: FILES,
        args: r#"{"op":"audio.set","path":"{dir}/pcm16_mono_11025.wav"}"#,
        check: |out| {
            assert_eq!(
                (&out["state"]["sample_rate"], &out["state"]["missing"]),
                (&json!(11025), &json!(false))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:284", "menu:297", "ctl:534"],
        person: Some(|_| {
            mds_app::audio::set_muted(false);
            mds_app::audio::set_on_frame_move(false);
        }),
        args: r#"{"op":"audio.set","muted":true,"play_on_seek":true,"volume":30}"#,
        check: |out| {
            let state = &out["state"];
            assert_eq!(
                (&state["muted"], &state["play_on_seek"], &state["volume"]),
                (&json!(true), &json!(true), &json!(30))
            );
        },
        ..Case::EDIT
    },
];

/// An accessory, the camera and a bone of another model that follow the first model. Only the
/// bone has a key of it.
fn tie(editor: &mut Editor) {
    let models = &editor.doc.pmm.models;
    let first = models[0].slot;
    let other = &models[1];
    let mut parents = vec![OutsideParent::None; other.selector_bones.len()];
    parents[1] = OutsideParent::Bone {
        model: first,
        bone: 0,
    };
    let other = other.slot;
    let cube = "../../../tests/fixtures/rust/accessory/cube.x";
    let cube = Path::new(env!("CARGO_MANIFEST_DIR")).join(cube);
    for command in [
        Command::LoadAccessory {
            path: ".\\cube.x".into(),
            data: std::fs::read(cube).unwrap(),
        },
        Command::SetAccessoryParentModel(Some(first)),
        Command::SetCameraParentModel(Some(first)),
        Command::SelectModel(other),
        Command::RegisterOutsideParents(parents),
    ] {
        editor.apply(command).unwrap();
    }
}

/// A session on `project` that may read the files of `scratch`.
pub fn open(scratch: &Scratch, project: &Path) -> Session {
    let access = Access::within([&scratch.0]).unwrap();
    let grants = Grants {
        read: access.clone(),
        write: access,
        overwrite: false,
    };
    Session::open(Some(project), grants)
}

pub fn edit(session: &mut Session, ops: Value) -> Value {
    session.call(Verb::Edit, &json!({ "ops": ops }))
}

pub fn done(session: &mut Session, ops: Value) -> Value {
    let answer = edit(session, ops);
    assert_eq!(answer["ok"], true, "{answer}");
    answer["results"].clone()
}

/// The code of the only error, and which argument of its operation it is about.
pub fn refused(answer: &Value) -> (&str, &str) {
    let errors = answer["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1, "{answer}");
    let at = errors[0]["at"].as_str().unwrap_or_default();
    let at = at.split_once("].").map_or("", |(_, at)| at);
    (errors[0]["code"].as_str().unwrap(), at)
}

pub fn saved(session: &Session) -> Vec<u8> {
    session.scene().unwrap().0.doc.save().unwrap()
}

pub fn warned(out: &Value) -> Vec<&str> {
    let warnings = out["warnings"].as_array().into_iter().flatten();
    warnings.map(|w| w["code"].as_str().unwrap()).collect()
}

/// The first example of the document as far as the operations exist: a model and its motion in one
/// edit, by the name the edit gives it, and what another program finds in the file.
#[test]
fn a_model_and_its_motion_load_in_one_edit() {
    let scratch = Scratch::new("loads", &["chain8.pmx", "swing600.vmd"]);
    let project = scratch.0.join("made.pmm");
    let dir = &scratch.0;
    let steps = json!({ "steps": [
        { "edit": { "ops": [
            { "op": "project.new" },
        ] } },
        { "edit": { "ops": [
            { "op": "model.load", "path": dir.join("chain8.pmx"), "as": "miku" },
            { "op": "motion.load", "path": dir.join("swing600.vmd"), "model": "miku" },
        ] } },
        { "export": { "ops": [{ "op": "project.save", "path": project }] } },
    ] });
    let (lines, code) = program(&args(&["run", "-"], dir, &[]), &steps.to_string());
    assert_eq!((lines.len(), code), (3, 0), "{lines:?}");
    let loaded = &lines[1]["results"];

    let reads = r#"{"reads":[{"op":"project.get"},{"op":"track.list","model":"m1"}]}"#;
    let more = ["--project", project.to_str().unwrap(), "--args", reads];
    let (found, code) = program(&args(&["read"], dir, &more), "");
    assert_eq!(code, 0, "{found:?}");
    let models = found[0]["results"][0]["models"].as_array().unwrap();
    assert_eq!((models.len(), &models[0]["name"]), (1, &loaded[0]["name"]));
    let tracks = found[0]["results"][1]["tracks"].as_array().unwrap();
    let keys: u64 = tracks.iter().map(|t| t["keys"].as_u64().unwrap()).sum();
    assert_eq!((json!(keys), keys), (loaded[1]["keys"]["bone"].clone(), 67));
}

/// An alias lasts for the session, goes with the thing, and never means another one.
#[test]
fn an_alias_means_one_thing() {
    let scratch = Scratch::new("alias", CUBE);
    let dir = &scratch.0;
    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let load =
        |name: &str| json!([{ "op": "model.load", "path": dir.join("morph4.pmx"), "as": name }]);
    let delete = |name: &str| json!([{ "op": "model.delete", "model": name }]);
    assert_eq!(done(&mut session, load("face"))[0]["model"], "m5");
    let before = saved(&session);
    // Taken, the name of a model that is there, and forms with a meaning of their own.
    for name in ["face", "chain8", "m12", "camera", ""] {
        let answer = edit(&mut session, load(name));
        assert_eq!(refused(&answer), ("BAD_ARGS", "as"), "{name}");
    }
    assert!(saved(&session) == before);
    assert_eq!(done(&mut session, delete("face"))[0]["deleted"], "m5");
    assert_eq!(refused(&edit(&mut session, delete("face"))).0, "NOT_FOUND");
    // The number of the one before is not used again, its name can be.
    assert_eq!(done(&mut session, load("face"))[0]["model"], "m6");
    assert_eq!(done(&mut session, delete("face"))[0]["deleted"], "m6");

    // Two accessories of one file, one after the other in one slot, are two.
    let load = json!({ "op": "accessory.load", "path": dir.join("cube.x"), "as": "box" });
    let delete = json!({ "op": "accessory.delete", "accessory": "box" });
    let out = done(&mut session, json!([load, delete, load]));
    assert_eq!(
        (&out[0]["accessory"], &out[2]["accessory"]),
        (&json!("a1"), &json!("a2"))
    );
    assert_eq!(
        done(&mut session, json!([delete]))[0]["deleted"]["accessory"],
        "a2"
    );
}

/// One that comes back with a restore has the number and the alias of before, also when another one
/// of the same file came into its slot, and that one's names mean nothing any more.
#[test]
fn what_comes_back_is_called_as_before() {
    let scratch = Scratch::new("back", CUBE);
    let dir = &scratch.0;
    for (kind, file, ids) in [
        ("model", "morph4.pmx", ["m5", "m6"]),
        ("accessory", "cube.x", ["a1", "a2"]),
    ] {
        for again in ["other", "box"] {
            let mut session = open(&scratch, &dir.join("swing600.pmm"));
            let load = |name: &str| json!({ "op": format!("{kind}.load"), "path": dir.join(file), "as": name });
            let delete = |name: &str| json!({ "op": format!("{kind}.delete"), kind: name });
            let first = edit(&mut session, json!([load("box")]));
            assert_eq!(first["results"][0][kind], ids[0], "{first}");
            let before = saved(&session);
            let out = done(&mut session, json!([delete("box"), load(again)]));
            assert_eq!(out[1][kind], ids[1]);
            let back = json!([{ "op": "history.restore", "revision": 2 }]);
            done(&mut session, back);
            assert!(saved(&session) == before, "{kind}");
            let mut try_delete = |name: &str| {
                let params = json!({ "ops": [delete(name)], "dry_run": true });
                session.call(Verb::Edit, &params)
            };
            for name in [ids[0], "box"] {
                let answer = try_delete(name);
                assert_eq!(answer["ok"], true, "{name}: {answer}");
                let deleted = &answer["results"][0]["deleted"];
                let id = deleted.get("accessory").unwrap_or(deleted);
                assert_eq!(id, ids[0], "{name}");
            }
            for name in [ids[1], "other"] {
                assert_eq!(refused(&try_delete(name)).0, "NOT_FOUND", "{name}");
            }
        }
    }
}

/// An alias that is also the name of something loaded after it could be either.
#[test]
fn an_alias_with_the_name_of_another_one_needs_a_number() {
    let scratch = Scratch::new("either", CUBE);
    let dir = &scratch.0;
    let mut session = Session::open(None, Access::within([dir]).unwrap());
    let model = |file: &str| json!({ "op": "model.load", "path": dir.join(file) });
    let mut other = model("morph4.pmx");
    other["as"] = json!("chain8");
    done(&mut session, json!([other, model("chain8.pmx")]));
    std::fs::copy(dir.join("cube.x"), dir.join("box.x")).unwrap();
    let accessory = |file: &str| json!({ "op": "accessory.load", "path": dir.join(file) });
    let mut other = accessory("cube.x");
    other["as"] = json!("box.x");
    done(&mut session, json!([other, accessory("box.x")]));
    for (kind, name, ids) in [
        ("model", "chain8", ["m1", "m2"]),
        ("accessory", "box.x", ["a1", "a2"]),
    ] {
        let delete = |name: &str| json!([{ "op": format!("{kind}.delete"), kind: name }]);
        let answer = edit(&mut session, delete(name));
        assert_eq!(refused(&answer), ("AMBIGUOUS", kind));
        assert_eq!(answer["errors"][0]["candidates"], json!(ids));
        done(&mut session, delete(ids[1]));
        // Now it is one again.
        done(&mut session, delete(name));
        assert_eq!(refused(&edit(&mut session, delete(ids[0]))).0, "NOT_FOUND");
    }
}

/// A sound that is none leaves the one before. So does an edit that fails later or is a dry run,
/// also in what the document does not hold.
#[test]
fn a_failed_edit_leaves_the_sound() {
    let scratch = Scratch::new(
        "sound",
        &[
            "swing600.pmm",
            "chain8*",
            "morph4.pmx",
            "media/wav/pcm16_mono_11025.wav",
            "media/wav/pcm16_stereo_22050.wav",
            "media/wav/not_riff.wav",
            "media/wav/pcm24_mono_8000.wav",
        ],
    );
    let dir = &scratch.0;
    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let sound = |file: &str| json!({ "op": "audio.set", "path": dir.join(file) });
    let quiet = json!({ "op": "audio.set", "muted": false, "play_on_seek": false, "volume": 50 });
    done(&mut session, json!([sound("pcm16_mono_11025.wav"), quiet]));
    let state = |session: &mut Session| {
        let out = read(session, json!([{ "op": "scene.get", "parts": ["audio"] }]));
        (
            saved(session),
            session
                .scene()
                .unwrap()
                .0
                .wave
                .as_ref()
                .map(|w| w.format.samples_per_sec),
            out[0]["audio"].clone(),
        )
    };
    let before = state(&mut session);
    assert_eq!(before.2["sample_rate"], 11025);

    let answer = edit(&mut session, json!([sound("not_riff.wav")]));
    assert_eq!(refused(&answer), ("UNSUPPORTED_FILE", "path"));
    assert!(state(&mut session) == before);

    let loud = json!({ "op": "audio.set", "muted": true, "play_on_seek": true, "volume": 90 });
    let ops = json!([sound("pcm16_stereo_22050.wav"), loud, sound("not_riff.wav")]);
    let answer = edit(&mut session, ops);
    assert_eq!(refused(&answer).0, "UNSUPPORTED_FILE");
    assert!(state(&mut session) == before);

    let ops = json!([sound("pcm16_stereo_22050.wav"), loud]);
    let answer = session.call(Verb::Edit, &json!({ "ops": ops, "dry_run": true }));
    assert_eq!(answer["ok"], true, "{answer}");
    let shown = &answer["results"][1]["state"];
    assert_eq!(
        (&shown["sample_rate"], &shown["volume"]),
        (&json!(22050), &json!(90))
    );
    assert!(state(&mut session) == before);

    assert_eq!(done(&mut session, json!([quiet]))[0]["changed"], false);
    let out = done(&mut session, json!([sound("pcm24_mono_8000.wav"), loud]));
    assert_eq!(warned(&out[0]), ["NOT_RECORDED"]);
    assert_eq!(
        (&out[1]["changed"], out[1]["state"] == state(&mut session).2),
        (&json!(true), true)
    );
    // Back to where the test found it: the thread runs others.
    done(&mut session, json!([quiet]));
}

/// A motion made for another model is loaded only when the caller says so, and only the bones
/// with the same names move.
#[test]
fn a_motion_of_another_model_needs_a_word() {
    let scratch = Scratch::new(
        "motion",
        &[
            "swing600.pmm",
            "chain8*",
            "morph4.pmx",
            "swing600.vmd",
            "script/expected/camera/camera.vmd",
        ],
    );
    let dir = &scratch.0;
    let mut motion = Vmd::read(&std::fs::read(dir.join("swing600.vmd")).unwrap()).unwrap();
    // Without the sections that a load into a model does not skip.
    for section in [
        motion.cameras.as_mut().map(Vec::clear),
        motion.lights.as_mut().map(Vec::clear),
        motion.shadows.as_mut().map(Vec::clear),
    ] {
        section.unwrap();
    }
    std::fs::write(dir.join("own.vmd"), motion.write().unwrap()).unwrap();
    let count = motion.ik.as_ref().unwrap().len();
    motion.model_name.raw[..6].copy_from_slice(b"other8");
    std::fs::write(dir.join("other.vmd"), motion.write().unwrap()).unwrap();
    motion.bones.clear();
    motion.morphs.clear();
    motion.ik = Some(Vec::new());
    std::fs::write(dir.join("empty.vmd"), motion.write().unwrap()).unwrap();
    std::fs::write(dir.join("broken.vmd"), b"Vocaloid Motion Data 0002").unwrap();

    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let before = saved(&session);
    let load = |file: &str, more: Value| {
        let mut op = json!({ "op": "motion.load", "path": dir.join(file) });
        op.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!([op])
    };
    for (file, more, code, at) in [
        (
            "other.vmd",
            json!({ "model": "m1" }),
            "NEEDS_CONFIRMATION",
            "allow_name_mismatch",
        ),
        ("own.vmd", json!({}), "AMBIGUOUS", "model"),
        (
            "own.vmd",
            json!({ "model": "m1", "at_frame": 9_999_500 }),
            "LIMIT",
            "at_frame",
        ),
        ("own.vmd", json!({ "model": "camera" }), "NOT_FOUND", "path"),
        (
            "empty.vmd",
            json!({ "model": "m1", "allow_name_mismatch": true }),
            "NOT_FOUND",
            "path",
        ),
        ("camera.vmd", json!({ "model": "m1" }), "BAD_ARGS", "model"),
        (
            "camera.vmd",
            json!({ "at_frame": 5 }),
            "BAD_ARGS",
            "at_frame",
        ),
        (
            "broken.vmd",
            json!({ "model": "m1" }),
            "UNSUPPORTED_FILE",
            "path",
        ),
        ("gone.vmd", json!({ "model": "m1" }), "FILE", "path"),
    ] {
        let answer = edit(&mut session, load(file, more));
        assert_eq!(refused(&answer), (code, at), "{file}: {answer}");
        assert!(saved(&session) == before, "{file}");
    }
    let yes = json!({ "model": "m1", "allow_name_mismatch": true, "at_frame": 1000 });
    let out = done(&mut session, load("other.vmd", yes));
    assert_eq!(out[0]["keys"]["display"], count);
    assert_eq!(out[0]["warnings"], json!([]));
    assert_eq!(
        (&out[0]["first_frame"], &out[0]["last_frame"]),
        (&json!(1000), &json!(1599))
    );
    // The scene of before comes back.
    done(
        &mut session,
        json!([{ "op": "history.restore", "revision": 1 }]),
    );
    assert!(saved(&session) == before);
}

/// `swing600.vmd` with the keys of no bone but the first, no morph, and one of a camera, whose
/// distance, eye and rotation have `bits`.
fn with_camera(dir: &Path, bits: [u32; 7]) -> Vmd {
    let mut motion = Vmd::read(&std::fs::read(dir.join("swing600.vmd")).unwrap()).unwrap();
    motion.bones.truncate(1);
    motion.morphs.clear();
    let [distance, x, y, z, pitch, yaw, roll] = bits.map(f32::from_bits);
    motion.cameras = Some(vec![CameraKey {
        frame: 0,
        distance,
        eye: [x, y, z],
        target: [pitch, yaw, roll],
        interpolation: [0; 24],
        fov: 30,
        perspective: 0,
    }]);
    motion.lights = Some(Vec::new());
    motion.shadows = Some(Vec::new());
    let key = |frame| IkKey {
        frame,
        visible: 1,
        entries: Vec::new(),
    };
    motion.ik = Some([10, 20, 30].map(key).into());
    motion
}

/// MMD does not skip the cameras of a file on its way to the IK keys of a model. What it makes of
/// them is told, and is counted as the keys that come into the scene.
#[test]
fn a_model_takes_the_cameras_of_a_motion_for_ik_keys() {
    let scratch = Scratch::new(
        "cameras",
        &["swing600.pmm", "chain8*", "morph4.pmx", "swing600.vmd"],
    );
    let dir = &scratch.0;
    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let load = |at: i64| {
        let path = dir.join("camera.vmd");
        json!([{ "op": "motion.load", "path": path, "model": "m1", "at_frame": at }])
    };
    let display = |session: &mut Session| {
        let lists = json!([{ "op": "track.list", "model": "m1" }]);
        let out = read(session, lists);
        let tracks = out[0]["tracks"].as_array().unwrap();
        let display = tracks.iter().find(|t| t["track"] == "display").unwrap();
        display["keys"].as_u64().unwrap()
    };
    // Read from the x of the camera on: two keys, at frames 7 and 9.
    let motion = with_camera(dir, [0, 2, 7, 1, 9 << 8, 0, 0]);
    std::fs::write(dir.join("camera.vmd"), motion.write().unwrap()).unwrap();
    let before = display(&mut session);
    let out = done(&mut session, load(1000));
    assert_eq!(out[0]["keys"]["display"], 2, "{out}");
    assert_eq!(display(&mut session), before + 2);
    assert_eq!(warned(&out[0]), ["BROKEN_DISPLAY_KEYS"]);

    // A camera 10 above the ground: a key at a frame that there is not. The file is to blame, and
    // not where it goes.
    let one = 1f32.to_bits();
    let motion = with_camera(dir, [0, one, 10f32.to_bits(), 0, 0, 0, 0]);
    std::fs::write(dir.join("camera.vmd"), motion.write().unwrap()).unwrap();
    let before = saved(&session);
    let answer = edit(&mut session, load(0));
    assert_eq!(refused(&answer), ("UNSUPPORTED_FILE", "path"), "{answer}");
    assert!(saved(&session) == before);
}

/// A key that is no number would take the whole model or the picture with it.
#[test]
fn a_motion_with_what_is_no_number_is_refused() {
    let scratch = Scratch::new(
        "numbers",
        &["swing600.pmm", "chain8*", "morph4.pmx", "swing600.vmd"],
    );
    let dir = &scratch.0;
    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let before = saved(&session);
    let mut good = with_camera(dir, [0; 7]);
    good.lights = Some(vec![LightKey {
        frame: 0,
        color: [0.5; 3],
        direction: [0.5; 3],
    }]);
    good.shadows = Some(vec![ShadowKey {
        frame: 0,
        mode: 1,
        distance: 0.1,
    }]);
    let mut load = |motion: &Vmd, model: &str| {
        std::fs::write(dir.join("bad.vmd"), motion.write().unwrap()).unwrap();
        let op = json!({ "op": "motion.load", "path": dir.join("bad.vmd"), "model": model });
        let answer = session.call(Verb::Edit, &json!({ "ops": [op], "dry_run": true }));
        assert!(saved(&session) == before);
        answer
    };
    type Spoil = fn(&mut Vmd);
    let spoils: [(&str, Spoil); 7] = [
        ("m1", |m| m.bones[0].position[1] = f32::NAN),
        ("m1", |m| m.bones[0].rotation[3] = f32::INFINITY),
        ("camera", |m| {
            m.cameras.as_mut().unwrap()[0].distance = f32::NAN;
        }),
        ("camera", |m| {
            m.cameras.as_mut().unwrap()[0].eye[2] = f32::NEG_INFINITY;
        }),
        ("camera", |m| {
            m.cameras.as_mut().unwrap()[0].target[0] = f32::NAN;
        }),
        ("camera", |m| {
            m.lights.as_mut().unwrap()[0].direction[0] = f32::NAN;
        }),
        ("camera", |m| {
            m.shadows.as_mut().unwrap()[0].distance = f32::NAN;
        }),
    ];
    for (n, (model, spoil)) in spoils.into_iter().enumerate() {
        let mut motion = good.clone();
        assert_eq!(load(&motion, model)["ok"], true, "{n}");
        spoil(&mut motion);
        let answer = load(&motion, model);
        assert_eq!(
            refused(&answer),
            ("UNSUPPORTED_FILE", "path"),
            "{n}: {answer}"
        );
        // What does not come into the scene does no harm.
        let other = if model == "m1" { "camera" } else { "m1" };
        assert_eq!(load(&motion, other)["ok"], true, "{n}");
    }
}

/// A picture or a movie that no GPU draws is refused, and the background is the one before.
#[test]
fn a_background_has_to_fit_the_gpu() {
    let scratch = Scratch::new("wide", &[FILES, MEDIA].concat());
    let dir = &scratch.0;
    // 40,000 white points in one line.
    let mut wide = b"BM".to_vec();
    for v in [
        120_054u32,
        0,
        54,
        40,
        40_000,
        1,
        0x0018_0001,
        0,
        120_000,
        0,
        0,
        0,
        0,
    ] {
        wide.extend(v.to_le_bytes());
    }
    wide.resize(120_054, 255);
    std::fs::write(dir.join("wide.bmp"), wide).unwrap();
    let config = Config {
        width: 40_000,
        height: 1,
        fps_num: 30,
        fps_den: 1,
        audio: None,
    };
    let file = std::fs::File::create(dir.join("wide.avi")).unwrap();
    let mut movie = AviWriter::new(file, config).unwrap();
    movie.write_frame(&[255; 120_000]).unwrap();
    movie.finish().unwrap();
    std::fs::write(dir.join("bad.bmp"), b"BM").unwrap();
    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let set = |more: Value| {
        let mut op = json!({ "op": "background.set" });
        op.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!([op])
    };
    done(
        &mut session,
        set(json!({ "picture": dir.join("cube.bmp") })),
    );
    let before = saved(&session);
    for (more, code, at) in [
        (
            json!({ "picture": dir.join("bad.bmp") }),
            "UNSUPPORTED_FILE",
            "picture",
        ),
        (
            json!({ "movie": dir.join("cube.bmp") }),
            "UNSUPPORTED_FILE",
            "movie",
        ),
        (
            json!({ "movie_visible": true }),
            "NOT_FOUND",
            "movie_visible",
        ),
    ] {
        let answer = edit(&mut session, set(more));
        assert_eq!(refused(&answer), (code, at), "{answer}");
        assert!(saved(&session) == before);
    }
    done(
        &mut session,
        set(json!({ "movie": dir.join("raw24_topdown.avi") })),
    );
    let before = saved(&session);
    let can = read(&mut session, json!([{ "op": "app.info" }]));
    let limit = can[0]["max_texture_size"][0].as_u64();
    for (at, file) in [("picture", "wide.bmp"), ("movie", "wide.avi")] {
        let answer = edit(&mut session, set(json!({ at: dir.join(file) })));
        match limit {
            Some(limit) if limit < 40_000 => {
                assert_eq!(refused(&answer), ("LIMIT", at), "{answer}");
                assert!(saved(&session) == before);
            }
            // The file is one that only the limit refuses.
            _ => assert_eq!(answer["ok"], true, "{answer}"),
        }
    }
}

/// What a model or an accessory does without is named: a file that is not there as missing, one
/// outside the folders as blocked.
#[test]
fn a_load_names_the_files_it_does_without() {
    let scratch = Scratch::new("does-without", CUBE);
    let dir = &scratch.0;
    std::fs::create_dir(dir.join("in")).unwrap();
    for file in ["chain8.pmx", "cube.x"] {
        std::fs::rename(dir.join(file), dir.join("in").join(file)).unwrap();
    }
    let mut model = Pmx::read(&std::fs::read(dir.join("in/chain8.pmx")).unwrap()).unwrap();
    let outside = pmx_text("..\\skin.bmp", &model);
    model.textures[0] = outside;
    std::fs::write(dir.join("in/chain8.pmx"), model.write().unwrap()).unwrap();
    std::fs::write(dir.join("skin.bmp"), b"BM").unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    let grants = Grants {
        read: access.clone(),
        write: access,
        overwrite: false,
    };
    let mut session = Session::open(None, grants);
    let out = done(
        &mut session,
        json!([
            { "op": "model.load", "path": dir.join("in/chain8.pmx") },
            { "op": "accessory.load", "path": dir.join("in/cube.x") },
        ]),
    );
    assert_eq!(out[0]["blocked"], json!([dir.join("skin.bmp")]), "{out}");
    assert_eq!(out[0]["missing_textures"], json!([]));
    assert_eq!(warned(&out[1]), ["MISSING_TEXTURES"]);
    assert_eq!(out[1].get("blocked"), None);

    let answer = edit(
        &mut session,
        json!([{ "op": "model.load", "path": dir.join("morph4.pmx") }]),
    );
    assert_eq!(refused(&answer), ("PATH_DENIED", "path"));
    let answer = edit(
        &mut session,
        json!([{ "op": "model.load", "path": dir.join("in/cube.x") }]),
    );
    assert_eq!(refused(&answer), ("UNSUPPORTED_FILE", "path"));
}

/// A project holds 255 bytes of Shift_JIS of a path. The window cuts the rest without a word.
#[test]
fn a_path_that_a_project_does_not_hold_is_told() {
    let scratch = Scratch::new("paths", FILES);
    let dir = &scratch.0;
    let deep = dir.join("d".repeat(200)).join("e".repeat(60));
    std::fs::create_dir_all(&deep).unwrap();
    for file in ["chain8.pmx", "cube.bmp"] {
        std::fs::copy(dir.join(file), deep.join(file)).unwrap();
        std::fs::copy(dir.join(file), dir.join(format!("caf\u{e9}-{file}"))).unwrap();
    }
    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let before = saved(&session);
    for (op, at, file) in [
        ("model.load", "path", "chain8.pmx"),
        ("background.set", "picture", "cube.bmp"),
    ] {
        let load = |path: &Path| json!([{ "op": op, at: path }]);
        let answer = edit(&mut session, load(&deep.join(file)));
        assert_eq!(refused(&answer), ("BAD_ARGS", at), "{answer}");
        assert!(saved(&session) == before);
        let path = dir.join(format!("caf\u{e9}-{file}"));
        let params = json!({ "ops": load(&path), "dry_run": true });
        let answer = session.call(Verb::Edit, &params);
        assert_eq!(warned(&answer["results"][0]), ["PATH_LOST"], "{answer}");
    }
}

/// A list of names takes what the answer has room for, over all steps of the edit.
#[test]
fn the_names_without_a_match_are_not_too_long() {
    let scratch = Scratch::new(
        "names",
        &["swing600.pmm", "chain8*", "morph4.pmx", "swing600.vmd"],
    );
    let dir = &scratch.0;
    let mut motion = Vmd::read(&std::fs::read(dir.join("swing600.vmd")).unwrap()).unwrap();
    let bone = motion.bones[0].clone();
    motion.bones.extend((0..3000).map(|n| {
        let mut bone = bone.clone();
        let name = format!("unknown{n:04}");
        bone.name.raw = [0; 15];
        bone.name.raw[..name.len()].copy_from_slice(name.as_bytes());
        bone
    }));
    std::fs::write(dir.join("long.vmd"), motion.write().unwrap()).unwrap();
    let mut session = open(&scratch, &dir.join("swing600.pmm"));
    let load = json!({ "op": "motion.load", "path": dir.join("long.vmd"), "model": "m1" });
    let answer = edit(&mut session, json!([load, load]));
    assert_eq!(answer["ok"], true, "{}", answer["errors"]);
    assert!(answer.to_string().chars().count() < 40_000);
    for out in answer["results"].as_array().unwrap() {
        assert!(warned(out).contains(&"TRUNCATED"));
        assert!(out["unmatched_bones"].as_array().unwrap().len() < 3000);
    }
}

/// The effect with the name of the accessory comes with it, and one that was drawn after the
/// models no longer is.
#[test]
fn an_accessory_tells_what_came_with_it() {
    let scratch = Scratch::new("with-it", CUBE);
    let dir = &scratch.0;
    let project = dir.join("after.pmm");
    let mut editor = Editor::open(&dir.join("swing600.pmm")).unwrap();
    let data = std::fs::read(dir.join("cube.x")).unwrap();
    let path = ".\\cube.x".into();
    editor.apply(Command::LoadAccessory { path, data }).unwrap();
    editor.doc.pmm.physics.accessory_render_order = 0;
    editor.save_as(&project).unwrap();
    std::fs::write(dir.join("cube.fx"), "").unwrap();
    let mut session = open(&scratch, &project);
    let load = json!([{ "op": "accessory.load", "path": dir.join("cube.x") }]);
    let out = done(&mut session, load);
    assert!(warned(&out[0]).contains(&"ORDER_CHANGED"), "{out}");
    assert_eq!(out[0]["effect"], json!(dir.join("cube.fx")), "{out}");
}
