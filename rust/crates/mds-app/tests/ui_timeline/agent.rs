//! The operations of the agent on the scenes of the scripts, against what the C++ saved after the
//! same step. `tests/script.rs` of `mds-doc` compares the window's side with the same files.

use crate::rig::{expected_in, Rig};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_formats::path::Access;
use mds_formats::pmm::Pmm;
use serde_json::{json, Value};

/// The keys with the numbers of their records, and the ends of the tracks. An edit leaves the
/// marks to the person, and the window its own.
fn keys(pmm: &Pmm) -> Vec<String> {
    let mut p = pmm.clone();
    let mut text = format!("{:#?}", (&p.camera, &p.light, &p.self_shadow, &p.gravity));
    for a in &mut p.accessories {
        text += &format!("\naccessory\n{:#?}", a.keys);
    }
    for m in &mut p.models {
        let pools = (&m.bone_keys, &m.morph_keys, &m.display_keys);
        text += &format!("\nmodel {}\n{pools:#?}", m.selection.max_frame);
    }
    let mark = |line: &&str| {
        let line = line.trim_start();
        !line.starts_with("allocated:") && !line.starts_with("selected:")
    };
    let mut lines: Vec<String> = text.lines().filter(mark).map(str::to_owned).collect();
    lines.push(p.timeline.last_registered_frame.to_string());
    lines
}

/// The script, the lines before the operations, the operations and the file.
type Case<'a> = (&'a str, &'a str, usize, Value, &'a str);

fn after((set, script, lines, ops, _): &Case) -> Pmm {
    let editor = Rig::replay_in(set, script, *lines).editor;
    let mut session = Session::over(editor, Access::default());
    let answer = session.call(Verb::Edit, &json!({ "ops": ops }));
    assert_eq!(answer["ok"], true, "{script} {ops}: {answer}");
    let (editor, _) = session.scene().unwrap();
    Pmm::read(&editor.doc.save().unwrap()).unwrap()
}

#[test]
fn an_edit_of_keys_leaves_the_keys_that_the_cpp_left() {
    let copy =
        |select: Value, to: u32| json!({ "op": "keys.copy", "select": select, "to_frame": to });
    let line = |track: &str, action: &str, at: u32| json!({ "op": "keys.shift_frames", "tracks": [track], "action": action, "at": at });
    let marked = json!([{ "tracks": ["bone:*"] }, { "tracks": ["display"], "frames": [15] }]);
    let reflected = json!({ "op": "keys.copy", "select": { "tracks": ["bone:*"], "to": 20 }, "to_frame": 60, "mirror": true });
    let onto = json!({ "op": "keys.copy", "select": { "tracks": ["bone:*"], "to": 20 }, "to_frame": 80, "onto": "bone:首" });
    let delete = || json!([{ "op": "keys.delete", "select": "selected" }]);
    let by =
        |by: i32| json!([{ "op": "keys.move", "select": "selected", "by": by, "fit": "clamp" }]);
    let scale = |args: Value| {
        let mut op = json!({ "op": "keys.scale", "select": "selected" });
        op.as_object_mut()
            .unwrap()
            .extend(args.as_object().unwrap().clone());
        json!([op])
    };
    let physics = |on: bool| json!([{ "op": "keys.physics", "select": "selected", "enabled": on }]);
    let retime = |from: u32, to: u32, scale: f64, tracks: Value| json!([{ "op": "keys.retime", "from": from, "to": to, "scale": scale, "tracks": tracks }]);
    let every = json!(["bone:*", "display"]);
    let register = |tracks: Value| json!([{ "op": "keys.register", "tracks": tracks }]);
    let cases: Vec<Case> = vec![
        (
            "script",
            "bones",
            21,
            json!([copy(marked, 40), reflected]),
            "pasted.pmm",
        ),
        ("script", "bones", 28, json!([onto]), "pasted-different.pmm"),
        (
            "script",
            "bones",
            33,
            json!([line("bone:*", "insert", 30)]),
            "line-inserted.pmm",
        ),
        (
            "script",
            "bones",
            37,
            json!([line("bone:*", "delete", 5)]),
            "line-deleted.pmm",
        ),
        (
            "script",
            "morphs",
            24,
            json!([copy(json!({ "tracks": ["morph:*"] }), 50)]),
            "pasted.pmm",
        ),
        (
            "script",
            "morphs",
            30,
            json!([line("morph:*", "insert", 6)]),
            "line-inserted.pmm",
        ),
        (
            "script",
            "morphs",
            33,
            json!([line("morph:*", "delete", 1)]),
            "line-deleted.pmm",
        ),
        ("script", "morphs", 39, delete(), "morphs.pmm"),
        (
            "script",
            "camera",
            32,
            json!([copy(json!("selected"), 100)]),
            "pasted.pmm",
        ),
        (
            "script",
            "camera",
            38,
            json!([line("camera", "insert", 10), line("light", "insert", 10)]),
            "line-inserted.pmm",
        ),
        (
            "script",
            "camera",
            42,
            json!([line("camera", "delete", 5), line("light", "delete", 5)]),
            "line-deleted.pmm",
        ),
        ("script", "camera", 49, delete(), "deleted.pmm"),
        (
            "script",
            "accessory",
            16,
            register(json!(["accessory:*"])),
            "registered.pmm",
        ),
        (
            "script",
            "accessory",
            19,
            json!([copy(json!({ "tracks": ["accessory:*"] }), 40)]),
            "pasted.pmm",
        ),
        ("script", "accessory", 27, delete(), "accessory.pmm"),
        (
            "script2",
            "bias",
            5,
            json!([{ "op": "keys.offset_center", "select": "selected", "offset": [1.5, -2, 0.25] }]),
            "bias.pmm",
        ),
        (
            "script2",
            "multiply-bone",
            6,
            scale(
                json!({ "position": { "scale": [2, 1, 1], "add": [0.5, 0, -1] },
                "rotation_deg": { "scale": [0.5, 1, 1], "add": [10, 0, -15] } }),
            ),
            "multiplied.pmm",
        ),
        (
            "script2",
            "multiply-camera",
            6,
            scale(
                json!({ "position": { "scale": [2, 1, 0.5], "add": [1, 0, -2] },
                "rotation_deg": { "add": [10, 0, -5] }, "distance": { "scale": 0.5 }, "fov_deg": { "add": 5 } }),
            ),
            "multiplied.pmm",
        ),
        (
            "script2",
            "multiply-morph",
            5,
            scale(json!({ "value": { "scale": 0.5, "add": 0.25 } })),
            "multiplied.pmm",
        ),
        (
            "script2",
            "physicsframes",
            5,
            physics(false),
            "physics-off.pmm",
        ),
        (
            "script2",
            "physicsframes",
            8,
            physics(true),
            "physics-on.pmm",
        ),
        (
            "script2",
            "range-undo",
            6,
            retime(1, 300, 0.01, every.clone()),
            "short.pmm",
        ),
        (
            "script2",
            "scalerange",
            5,
            retime(0, 300, 1.5, every),
            "scaled-chain8.pmm",
        ),
        (
            "script2",
            "unused",
            16,
            json!([{ "op": "keys.prune" }]),
            "unused-chain8.pmm",
        ),
        (
            "script2",
            "registerall",
            7,
            register(json!(["morph:*"])),
            "registered-all.pmm",
        ),
        (
            "script3",
            "drag",
            18,
            register(json!(["bone:センター"])),
            "registered.pmm",
        ),
        ("script3", "drag", 23, by(-15), "back.pmm"),
        ("script3", "drag", 29, by(40), "forward.pmm"),
        ("script3", "dragcamera", 23, by(7), "forward.pmm"),
        ("script3", "dragcamera", 28, by(-30), "back.pmm"),
        (
            "script3",
            "pastecamera",
            14,
            json!([{ "op": "keys.copy", "select": "selected", "to_frame": 40, "onto": "accessory:tri2.x" }]),
            "pasted.pmm",
        ),
    ];
    let mut faults = Vec::new();
    for case in &cases {
        let (set, script, _, ops, file) = case;
        let mut cpp = Pmm::read(&expected_in(set, script, file)).unwrap();
        let agent = after(case);
        // A paste and an insert of the window leave the last frame of the scene behind the keys of a
        // model.
        let last = cpp.models.iter().map(|m| m.selection.max_frame as i32);
        let last = last.max().unwrap_or(0);
        let op = &ops[0];
        let inserted = op["action"] == "insert" && matches!(*script, "bones" | "morphs");
        if ops.to_string().contains("keys.copy") || inserted {
            let registered = &mut cpp.timeline.last_registered_frame;
            *registered = (*registered).max(last);
        }
        let (cpp, agent) = (keys(&cpp), keys(&agent));
        let differ = cpp
            .iter()
            .zip(&agent)
            .enumerate()
            .filter(|(_, (a, b))| a != b);
        let differ: Vec<_> = differ.take(6).collect();
        if !differ.is_empty() || cpp.len() != agent.len() {
            faults.push(format!("{script} {file} {ops}: {differ:?}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The menus delete by the kind of a morph. They leave the last record without a track, which the
/// agent takes away.
#[test]
fn the_morphs_of_a_menu_lose_the_keys_that_the_cpp_deleted() {
    let ops = |sets: &[&str]| {
        let tracks: Vec<_> = sets.iter().map(|set| format!("morph:{set}")).collect();
        json!([{ "op": "keys.delete", "select": { "tracks": tracks } }])
    };
    for (sets, file) in [
        (&["@uv"][..], "lip-deleted.pmm"),
        (&["@uv", "@bone"], "eye-deleted.pmm"),
        (&["@uv", "@bone", "@vertex"], "eyebrow-deleted.pmm"),
    ] {
        let agent = after(&("script2", "facial", 38, ops(sets), file));
        let cpp = Pmm::read(&expected_in("script2", "facial", file)).unwrap();
        let tracks = |pmm: &Pmm| {
            let pool = &pmm.models[0].morph_keys;
            let track = |head| {
                pool.track(head)
                    .map(|k| (k.frame, k.value))
                    .collect::<Vec<_>>()
            };
            (0..pool.heads().len() as u32)
                .map(track)
                .collect::<Vec<_>>()
        };
        assert_eq!(tracks(&agent), tracks(&cpp), "{file}");
    }
}
