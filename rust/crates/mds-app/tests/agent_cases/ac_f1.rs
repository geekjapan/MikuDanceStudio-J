//! What a review of the operations on keys found: values that changed on the way, and changes that
//! nobody told of. That `locate` finds what hangs on a later model is in `tests/agent_render`.

use super::ac10::{open as open_free, read};
use super::ac12::{done, open, saved, warned};
use super::{one_model, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::pmx::Pmx;
use serde_json::{json, Value};

const SWING: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx"];

fn swing(name: &str) -> (Scratch, Session) {
    let scratch = Scratch::new(name, SWING);
    let session = open(&scratch, &scratch.0.join("swing600.pmm"));
    (scratch, session)
}

/// A project with `chain8.pmx`, whose bone 2 turns on an axis alone.
fn twisted(name: &str) -> (Scratch, Session) {
    let scratch = Scratch::new(name, &["chain8.pmx", "morph4.pmx"]);
    let file = scratch.0.join("chain8.pmx");
    let mut model = Pmx::read(&std::fs::read(&file).unwrap()).unwrap();
    model.bones[2].flags |= 0x0400;
    model.bones[2].fixed_axis = [0.6, 0.8, 0.0];
    std::fs::write(&file, model.write().unwrap()).unwrap();
    let project = one_model(&scratch);
    let session = open(&scratch, &project);
    (scratch, session)
}

fn one(session: &mut Session, op: Value) -> Value {
    done(session, json!([op]))[0].clone()
}

fn revision(session: &mut Session) -> Value {
    read(session, json!([{ "op": "history.list" }]))[0]["revision"].clone()
}

/// The frame, the position and the rotation of the keys of a bone of the first model.
fn keys(session: &Session, bone: u32) -> Vec<(u32, [f32; 3], [f32; 4])> {
    let m = &session.scene().unwrap().0.doc.pmm.models[0];
    let keys = m.bone_keys.track(bone);
    keys.map(|k| (k.frame, k.position, k.rotation)).collect()
}

/// The keys at 0, 10 and 20 of bone 2, which turns on its axis, and of bone 3, which turns alone.
/// Both have a position, as other programs write it.
fn turned(session: &mut Session) -> Vec<(u32, [f32; 3], [f32; 4])> {
    let key = |frame: u32, degrees: f64| {
        let (sin, cos) = (degrees.to_radians() / 2.0).sin_cos();
        json!({ "frame": frame, "position": [1, 2, 3],
            "rotation_quat": [0.6 * sin, 0.8 * sin, 0, cos] })
    };
    for bone in ["bone:#2", "bone:#3"] {
        let keys = json!([key(0, 40.0), key(10, 90.0), key(20, -60.0)]);
        one(
            session,
            json!({ "op": "keys.set", "model": "m1", "track": bone, "keys": keys }),
        );
    }
    let made = keys(session, 2);
    assert_eq!(keys(session, 3), made);
    made
}

/// The window makes the angle of a bone with a fixed axis smaller each time it pastes one, and
/// leaves the position of a bone that only turns.
#[test]
fn a_copied_or_stretched_key_keeps_its_values() {
    let (scratch, mut session) = twisted("twist");
    let s = &mut session;
    let made = turned(s);
    let both = json!({ "tracks": ["bone:#2", "bone:#3"] });
    one(
        s,
        json!({ "op": "keys.copy", "model": "m1", "select": both, "to_frame": 100 }),
    );
    let at = |frame: &dyn Fn(u32) -> u32| -> Vec<_> {
        made.iter().map(|&(f, p, r)| (frame(f), p, r)).collect()
    };
    for bone in [2, 3] {
        assert_eq!(keys(s, bone), [made.clone(), at(&|f| f + 100)].concat());
    }
    one(
        s,
        json!({ "op": "keys.delete", "model": "m1", "select": { "tracks": ["bone:*"], "from": 100 } }),
    );
    for (to, scale, factor) in [(20, 2.0, 2), (40, 0.5, 1)] {
        let op = json!({ "op": "keys.retime", "model": "m1", "from": 0, "to": to, "scale": scale });
        one(s, op);
        for bone in [2, 3] {
            assert_eq!(keys(s, bone), at(&|f| f * factor), "{bone}, {scale}");
        }
    }

    let pose = json!({ "op": "pose.save", "model": "m1", "bones": ["#2"], "frame": 10,
        "path": scratch.0.join("t.vpd") });
    let answer = s.call(Verb::Export, &json!({ "ops": [pose] }));
    assert_eq!(answer["ok"], true, "{answer}");
    let load =
        json!({ "op": "pose.load", "model": "m1", "path": scratch.0.join("t.vpd"), "frame": 50 });
    one(s, load);
    let (_, _, loaded) = keys(s, 2)[3];
    let off = loaded.iter().zip(made[1].2).map(|(a, b)| (a - b).abs());
    assert!(off.fold(0.0, f32::max) < 1e-5, "{loaded:?}");
}

/// A mirrored zero is a zero, and the second copy of the same pose changes nothing.
#[test]
fn a_mirrored_zero_has_no_sign() {
    let (_files, mut session) = twisted("zero");
    let s = &mut session;
    let bones = json!({ "tracks": ["bone:*"], "frames": [0] });
    let op =
        json!({ "op": "keys.copy", "model": "m1", "select": bones, "to_frame": 0, "mirror": true });
    let out = one(s, op);
    assert_eq!(out["changed"], false, "{out}");
    for bone in 0..8 {
        let (_, position, rotation) = keys(s, bone)[0];
        let signs = position.iter().chain(&rotation).map(|v| v.to_bits() >> 31);
        assert_eq!(signs.max(), Some(0), "{bone}: {position:?} {rotation:?}");
    }
}

/// The picture takes the distance of a camera on a bone from its Z, and writes it over the one of
/// the key.
#[test]
fn a_camera_on_a_bone_is_registered() {
    let scratch = Scratch::new("tied", SWING);
    let project = scratch.0.join("tied.pmm");
    let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
    editor.apply(Command::SelectCameraMode).unwrap();
    editor.save_as(&project).unwrap();
    let mut session = open(&scratch, &project);
    let s = &mut session;
    for bone in ["#1", "#4"] {
        let key = json!([{ "frame": 0, "position": [1, 2, 3],
            "parent": { "model": "m1", "bone": bone } }]);
        one(
            s,
            json!({ "op": "keys.set", "track": "camera", "keys": key }),
        );
        std::fs::write(&project, saved(s)).unwrap();
        let s = &mut open(&scratch, &project);
        let camera = read(s, json!([{ "op": "camera.get" }]))[0].clone();
        assert_eq!(camera["current"], camera["at"]["value"]);
        assert_eq!(camera["unregistered"], false, "{camera}");
        let register = json!({ "op": "keys.register", "model": "m1", "tracks": "unregistered" });
        let out = one(s, register);
        assert_eq!(out["tracks"], json!([]), "{out}");
        for (z, other) in [(4, true), (3, false)] {
            let moved = json!({ "op": "camera.set", "position": [1, 2, z] });
            assert_eq!(one(s, moved)["unregistered"], other);
        }
    }
}

/// Frames that come in before the last key of a model make the scene longer.
#[test]
fn the_scene_ends_with_the_keys_that_moved() {
    let last = |s: &mut Session| read(s, json!([{ "op": "project.get" }]))[0]["last_frame"].clone();
    for (track, key, tracks) in [
        (
            "bone:#1",
            json!({ "frame": 50, "position": [1, 0, 0] }),
            "bone:*",
        ),
        ("morph:#0", json!({ "frame": 50, "value": 1 }), "morph:*"),
    ] {
        let scratch = Scratch::new("last", &["chain8.pmx", "morph4.pmx"]);
        let s = &mut open_free(&scratch, None);
        let file = match tracks {
            "bone:*" => "chain8.pmx",
            _ => "morph4.pmx",
        };
        one(
            s,
            json!({ "op": "model.load", "path": scratch.0.join(file) }),
        );
        one(
            s,
            json!({ "op": "keys.set", "model": "m1", "track": track, "keys": [key] }),
        );
        assert_eq!(last(s), 50);
        let shift = |at: u32| {
            json!({ "op": "keys.shift_frames", "model": "m1", "tracks": [tracks],
            "action": "insert", "at": at, "count": 100 })
        };
        assert_eq!(one(s, shift(51))["changed"], false);
        assert_eq!(last(s), 50, "{track}");
        assert_eq!(one(s, shift(10))["last_frame"], 150);
        assert_eq!(last(s), 150, "{track}");
    }
}

fn poses(session: &mut Session, frame: u32) -> Value {
    let op = json!({ "op": "pose.get", "source": "keyed", "model": "m1", "bones": "all",
        "frame": frame });
    read(session, json!([op]))[0]["poses"].clone()
}

/// The key at frame 0 stays when the others go on, and what the warning says brings the motion
/// back as it was.
#[test]
fn a_head_that_stays_behind_is_told() {
    let (_files, mut session) = swing("head");
    let s = &mut session;
    let before: Vec<_> = [0, 40, 75].map(|frame| poses(s, frame)).into();
    let all = json!({ "tracks": ["bone:*"] });
    let later = json!({ "tracks": ["bone:*"], "from": 1 });
    let moved = |select: &Value, by: i32| json!({ "op": "keys.move", "model": "m1", "select": select, "by": by });
    let shifted = |action: &str, at: u32| {
        json!({ "op": "keys.shift_frames", "model": "m1",
        "tracks": ["bone:*"], "action": action, "at": at, "count": 100 })
    };
    for op in [moved(&all, 100), shifted("insert", 0)] {
        let first = revision(s);
        let out = one(s, op.clone());
        assert_eq!(warned(&out), ["HEAD_STAYS"], "{op}");
        let message = out["warnings"][0]["message"].as_str().unwrap();
        assert!(message.contains("to_frame=100"), "{message}");
        assert_ne!(poses(s, 100), before[0]);
        let copy = json!({ "op": "keys.copy", "model": "m1",
            "select": { "tracks": ["bone:*"], "frames": [0] }, "to_frame": 100 });
        one(s, copy);
        for (frame, pose) in [0, 40, 75].iter().zip(&before) {
            assert_eq!(poses(s, frame + 100), *pose, "{op} {frame}");
        }
        one(s, json!({ "op": "history.restore", "revision": first }));
    }
    // Nothing stays behind, or nothing moves, or nothing changes on the way.
    for op in [
        moved(&later, 100),
        moved(&all, 0),
        moved(&json!({ "tracks": ["bone:*"], "frames": [0] }), 100),
        moved(&json!({ "tracks": ["display"] }), 100),
        shifted("insert", 1),
        shifted("delete", 0),
    ] {
        let first = revision(s);
        let out = one(s, op.clone());
        assert_eq!(warned(&out), [""; 0], "{op}: {out}");
        one(s, json!({ "op": "history.restore", "revision": first }));
    }
}

/// Where the next keys did not all go as far, one frame for all of them would come behind some.
#[test]
fn a_head_goes_as_far_as_its_next_key() {
    let (_files, mut session) = twisted("far");
    let s = &mut session;
    for (bone, frames) in [("bone:#3", [0, 10, 40]), ("bone:#4", [0, 10, 15])] {
        let keys = [0, 1, 2].map(|i| json!({ "frame": frames[i], "rotation_deg": [30 * i, 0, 0] }));
        let op = json!({ "op": "keys.set", "model": "m1", "track": bone, "keys": keys });
        one(s, op);
    }
    let pose = |s: &mut Session, bone: usize, frame: u32| poses(s, frame)[bone].clone();
    let step = |bones: &Value, frames: &[u32], by: u32| {
        json!({ "op": "keys.move", "model": "m1",
        "select": { "tracks": bones, "frames": frames }, "by": by, "fit": "clamp" })
    };
    let both = json!(["bone:#3", "bone:#4"]);
    let told = |s: &mut Session, op: Value| {
        let out = one(s, op);
        assert_eq!(warned(&out), ["HEAD_STAYS"], "{out}");
        out["warnings"][0]["message"].as_str().unwrap().to_owned()
    };
    let first = revision(s);
    let before: Vec<_> = [3, 4]
        .map(|bone| [0, 5, 10].map(|f| pose(s, bone, f)))
        .into();

    let message = told(s, step(&both, &[0, 10], 100));
    assert!(!message.contains("to_frame="), "{message}");
    assert!(
        message.contains("系列ごとに、その量を to_frame"),
        "{message}"
    );
    for (bone, by) in [(3, 29), (4, 4)] {
        let head = json!({ "tracks": [format!("bone:#{bone}")], "frames": [0] });
        let copy = json!({ "op": "keys.copy", "model": "m1", "select": head, "to_frame": by });
        one(s, copy);
        for (frame, pose_before) in [0, 5, 10].iter().zip(&before[bone - 3]) {
            assert_eq!(pose(s, bone, frame + by), *pose_before, "{bone} {frame}");
        }
    }
    one(s, json!({ "op": "history.restore", "revision": first }));

    // The next key of one of the two is not among those that move, though all that do go as far.
    let message = told(s, step(&both, &[0, 10], 4));
    assert!(message.contains("to_frame=4 "), "{message}");
    one(s, json!({ "op": "history.restore", "revision": first }));
    let apart = json!({ "op": "keys.set", "model": "m1", "track": "bone:#4",
        "keys": [{ "frame": 7 }] });
    one(s, apart);
    let message = told(s, step(&both, &[0, 10], 4));
    assert!(!message.contains("to_frame="), "{message}");
    // One that nothing moved has its way still.
    let stuck = json!({ "op": "keys.set", "model": "m1", "track": "bone:#4",
        "keys": [{ "frame": 8 }] });
    one(s, stuck);
    let out = one(s, step(&json!(["bone:#4"]), &[0, 7, 10], 4));
    assert_eq!(out["moved_by"], json!({ "min": 0, "max": 0 }), "{out}");
    assert_eq!(warned(&out), [""; 0], "{out}");
}

/// `curve: "keep"` writes the pose beside the curve that it keeps, and says so.
#[test]
fn a_pose_beside_a_kept_curve_is_a_change() {
    let (_files, mut session) = swing("keep");
    let s = &mut session;
    let key = json!([{ "frame": 0, "position": [1, 0, 0], "curve": [1, 2, 3, 4] }]);
    one(
        s,
        json!({ "op": "keys.set", "model": "m1", "track": "bone:#1", "keys": key }),
    );
    let pose = json!([{ "bone": "#1", "position": [5, 5, 5] }]);
    one(s, json!({ "op": "pose.set", "model": "m1", "bones": pose }));
    let register =
        json!({ "op": "keys.register", "model": "m1", "tracks": ["bone:#1"], "curve": "keep" });
    let out = one(s, register.clone());
    assert_eq!(
        (&out["changed"], &out["replaced"]),
        (&json!(true), &json!(1))
    );
    assert_eq!(keys(s, 1)[0].1, [5.0; 3]);
    let out = one(s, register);
    assert_eq!(
        (&out["changed"], &out["replaced"]),
        (&json!(false), &json!(0))
    );
}

/// The window straightens the curves of the first key of the first bone when it deletes the only
/// key of another one.
#[test]
fn a_deleted_only_key_leaves_the_first_bone_alone() {
    let (_files, mut session) = twisted("only");
    let s = &mut session;
    let set = |bone: &str, keys: Value| json!({ "op": "keys.set", "model": "m1", "track": bone, "keys": keys });
    one(
        s,
        set(
            "bone:#0",
            json!([{ "frame": 0, "curve": [1, 2, 3, 4] }, { "frame": 20, "position": [1, 1, 1] }]),
        ),
    );
    one(
        s,
        set(
            "bone:#3",
            json!([{ "frame": 0, "rotation_deg": [9, 0, 0] }]),
        ),
    );
    let curve = |s: &Session| {
        let m = &s.scene().unwrap().0.doc.pmm.models[0];
        m.bone_keys.get(0).unwrap().interpolation
    };
    let given = curve(s);
    let delete = |tracks: Value| json!({ "op": "keys.delete", "model": "m1", "select": { "tracks": tracks } });
    let out = one(s, delete(json!(["bone:#3"])));
    assert_eq!(out["reset"], 1);
    assert_eq!(curve(s), given);
    assert_eq!(keys(s, 3)[0].2, [0.0, 0.0, 0.0, 1.0]);
    // Of its own track the first key is the one beside those that go.
    one(s, delete(json!(["bone:#0"])));
    assert_ne!(curve(s), given);
}

/// After an edit was taken back the file is the one from before it, the marks of the keys and the
/// frames beside an outside parent included.
#[test]
fn a_restore_brings_the_marks_back() {
    let (_files, mut session) = swing("marks");
    let s = &mut session;
    let before = saved(s);
    let marks = |s: &Session| {
        let m = &s.scene().unwrap().0.doc.pmm.models[0];
        let records = m.bone_keys.records().iter();
        records.filter(|(_, k)| k.allocated != 0).count()
    };
    assert!(marks(s) > 0, "nothing is marked in the fixture");
    let all = json!({ "tracks": ["bone:*"] });
    for op in [
        json!({ "op": "keys.move", "model": "m1", "select": all, "by": 7 }),
        json!({ "op": "keys.delete", "model": "m1", "select": all }),
        json!({ "op": "keys.retime", "model": "m1", "from": 0, "to": 50, "scale": 2 }),
        json!({ "op": "keys.shift_frames", "model": "m1", "tracks": ["bone:*"], "action": "insert", "at": 0, "count": 5 }),
        json!({ "op": "keys.prune", "model": "m1" }),
        json!({ "op": "keys.register", "model": "m1", "tracks": ["bone:*"] }),
    ] {
        let first = revision(s);
        one(s, op.clone());
        assert!(saved(s) != before, "{op} changed nothing");
        one(s, json!({ "op": "history.restore", "revision": first }));
        assert!(saved(s) == before, "{op}");
    }
}

/// The redo of keys shows what the keys say, as that of the window does. A pose that no key held
/// goes with it, and the answer tells how to get it back.
#[test]
fn a_redo_tells_what_it_drops() {
    let (_files, mut session) = swing("redo");
    let s = &mut session;
    let head = |s: &mut Session| {
        let op = json!({ "op": "pose.get", "source": "edited", "model": "m1", "bones": ["#4"] });
        read(s, json!([op]))[0]["poses"][0]["rotation_deg"].clone()
    };
    let pose = |more: Value| {
        let mut op = json!({ "op": "pose.set", "model": "m1" });
        op.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        op
    };
    let still = head(s);
    one(
        s,
        pose(json!({ "bones": [{ "bone": "#4", "rotation_deg": [10, 20, 0] }] })),
    );
    let posed = head(s);
    one(
        s,
        pose(json!({ "bones": [{ "bone": "#3", "rotation_deg": [10, 20, 0] }], "frame": 10 })),
    );
    let turn = |s: &mut Session, op: &str, steps: u32| {
        one(s, json!({ "op": op, "model": "m1", "steps": steps }))
    };
    // One at a time, then both at once.
    turn(s, "history.undo", 2);
    let out = turn(s, "history.redo", 1);
    assert_eq!((warned(&out), head(s)), (vec![], posed.clone()));
    let shown = revision(s);
    let out = turn(s, "history.redo", 1);
    assert_eq!((warned(&out), head(s)), (vec!["UNREGISTERED_LOST"], still));
    one(s, json!({ "op": "history.restore", "revision": shown }));
    assert_eq!(head(s), posed);

    turn(s, "history.undo", 1);
    let out = turn(s, "history.redo", 2);
    assert_eq!(out["redone"], 2, "{out}");
    assert_eq!(warned(&out), ["UNREGISTERED_LOST"]);
}
