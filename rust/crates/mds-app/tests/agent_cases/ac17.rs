//! The files of the models, their switches and their order, and the physics. `ui_dialog` holds
//! them against the dialogs and the menus of the window.

use super::ac10::read;
use super::ac12::{done, edit, open, refused, saved, warned};
use super::{Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_formats::path::Access;
use mds_formats::pmd::Pmd;
use mds_formats::pmx::Pmx;
use mds_formats::text::PmxText;
use mds_physics::Gravity;
use serde_json::{json, Value};
use std::path::Path;

pub const ELSEWHERE: &[Elsewhere] = &[];

/// `m4` is a PMD with 8 bodies in a row, `m1` a PMX of the same bones with an IK, and `m2` a PMX
/// with morphs.
const SWING: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx"];

/// The models look for this one, and it is not among the fixtures.
fn paint(editor: &mut Editor) {
    let folder = editor.path.as_ref().unwrap().parent().unwrap();
    let picture = folder.join("background.png");
    std::fs::copy(picture, folder.join("chain.png")).unwrap();
}

fn counted(out: &Value, counts: Value) {
    for (name, count) in counts.as_object().unwrap() {
        assert_eq!(&out["counts"][name], count, "{name} {out}");
    }
}

/// One menu row for the mode of the physics.
macro_rules! mode {
    ($row:literal $mode:literal) => {
        Case {
            rows: &[$row],
            before: &[r#"{"op":"physics.set","mode":"off"}"#],
            args: concat!(r#"{"op":"physics.set","mode":""#, $mode, r#""}"#),
            check: |out| assert_eq!(out["updated"], json!(["mode"]), "{out}"),
            ..Case::EDIT
        }
    };
}

pub const CASES: &[Case] = &[
    Case {
        rows: &["menu:263"],
        verb: Verb::Export,
        before: &[r##"{"op":"model.edit_file","model":"m4","bodies":[{"body":"#5","mass":2}]}"##],
        args: r#"{"op":"model.save","model":"m4","path":"{dir}/mine"}"#,
        check: |out| {
            let written = out["written"][0].as_str().unwrap();
            assert!(written.ends_with("mine.pmd"), "{out}");
            assert_eq!(out["model"], "m4");
            assert_eq!(out["unresolved_textures"], json!([]));
            assert_eq!(warned(out), ["FACES_WHOLE"]);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:439"],
        args: r#"{"op":"model.set","model":"m1","visible":false}"#,
        check: |out| {
            assert_eq!(out["updated"], json!(["visible"]));
            assert_eq!(out["unregistered"], json!(["visible"]));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:440"],
        args: r#"{"op":"model.set","model":"m1","shadow":false}"#,
        check: |out| assert_eq!(out["updated"], json!(["shadow"])),
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:441"],
        args: r#"{"op":"model.set","model":"m1","additive":false}"#,
        check: |out| assert_eq!(out["updated"], json!(["additive"])),
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:445"],
        args: r#"{"op":"model.set","model":"m1","ik":[{"bone":"髪ＩＫ","enabled":false}]}"#,
        check: |out| {
            assert_eq!(out["updated"], json!(["ik:髪ＩＫ"]));
            assert_eq!(out["unregistered"], json!(["ik:髪ＩＫ"]));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:444"],
        before: &[
            r#"{"op":"model.set","model":"m1","ik":[{"bone":"髪ＩＫ","enabled":false}],"frame":30}"#,
        ],
        args: r#"{"op":"model.set","model":"m1","ik":[{"bone":"髪ＩＫ","enabled":true}],"frame":30}"#,
        check: |out| {
            let keys = json!({ "frame": 30, "added": 0, "replaced": 1 });
            assert_eq!(out["keys"], keys);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_EDGE_THICKNESS", "menu:253"],
        fields: &["IDD_EDGE_THICKNESS:646", "IDD_EDGE_THICKNESS:647"],
        args: r#"{"op":"model.set","model":"m2","edge_thickness":2.5}"#,
        check: |out| {
            assert_eq!(out["updated"], json!(["edge_thickness"]));
            assert_eq!(warned(out), ["OUT_OF_SLIDER"]);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_MODEL_DRAW_ORDER", "menu:288"],
        fields: &[
            "IDD_MODEL_DRAW_ORDER:628",
            "IDD_MODEL_DRAW_ORDER:630",
            "IDD_MODEL_DRAW_ORDER:631",
        ],
        args: r#"{"op":"model.order","draw":["m3","m1","m4","m2"]}"#,
        check: |out| {
            assert_eq!(out["draw"], json!(["m3", "m1", "m4", "m2"]));
            assert_eq!(out["calculate"], json!(["m1", "m2", "m3", "m4"]));
            assert_eq!(warned(out), ["NOT_EFFECTIVE"]);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_MODEL_CALCULATE_ORDER", "menu:289"],
        fields: &[
            "IDD_MODEL_CALCULATE_ORDER:628",
            "IDD_MODEL_CALCULATE_ORDER:630",
            "IDD_MODEL_CALCULATE_ORDER:631",
        ],
        args: r#"{"op":"model.order","calculate":["m4","m3","m2","m1"]}"#,
        check: |out| {
            assert_eq!(out["calculate"], json!(["m4", "m3", "m2", "m1"]));
            assert_eq!(warned(out), Vec::<&str>::new());
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_ENGLISH_NAMES", "menu:259"],
        fields: &[
            "IDD_ENGLISH_NAMES:667",
            "IDD_ENGLISH_NAMES:668",
            "IDD_ENGLISH_NAMES:669",
            "IDD_ENGLISH_NAMES:672",
            "IDD_ENGLISH_NAMES:673",
            "IDD_ENGLISH_NAMES:676",
            "IDD_ENGLISH_NAMES:677",
            "IDD_ENGLISH_NAMES:680",
        ],
        args: r##"{"op":"model.edit_file","model":"m2","english":{"name":"Mouths","comment":"a\nb",
            "bones":[{"bone":"上半身","name":"Chest"}],"morphs":[{"morph":"い","name":"ee"}],
            "groups":[{"group":"#0","name":"Whole"}]}}"##,
        check: |out| {
            counted(out, json!({ "english": 5, "toons": 0 }));
            assert_eq!(out["saveable"], false);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_TOON_TEXTURE", "menu:261"],
        fields: &[
            "IDD_TOON_TEXTURE:709",
            "IDD_TOON_TEXTURE:710",
            "IDD_TOON_TEXTURE:711",
            "IDD_TOON_TEXTURE:712",
            "IDD_TOON_TEXTURE:713",
            "IDD_TOON_TEXTURE:714",
            "IDD_TOON_TEXTURE:715",
            "IDD_TOON_TEXTURE:716",
            "IDD_TOON_TEXTURE:717",
            "IDD_TOON_TEXTURE:718",
        ],
        files: &["swing600.pmm", "chain8*", "morph4.pmx", "golden2/cube.bmp"],
        args: r#"{"op":"model.edit_file","model":"m4","toons":[
            {"slot":1,"file":"cube.bmp"},{"slot":2,"file":"cube.bmp"},
            {"slot":3,"file":"cube.bmp"},{"slot":4,"file":"cube.bmp"},
            {"slot":5,"file":"cube.bmp"},{"slot":6,"file":"cube.bmp"},
            {"slot":7,"file":"cube.bmp"},{"slot":8,"file":"cube.bmp"},
            {"slot":9,"file":"cube.bmp"},{"slot":10,"file":"cube.bmp"}]}"#,
        check: |out| {
            counted(out, json!({ "english": 0, "toons": 10 }));
            assert_eq!(out["saveable"], true);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_PHYSICS_MODEL", "menu:262", "mouse:record-drag"],
        fields: &[
            "IDD_PHYSICS_MODEL:685",
            "IDD_PHYSICS_MODEL:706",
            "IDD_PHYSICS_MODEL:724",
            "IDD_PHYSICS_MODEL:725",
            "IDD_PHYSICS_MODEL:704",
            "IDD_PHYSICS_MODEL:705",
            "IDD_PHYSICS_MODEL:707",
            "IDD_PHYSICS_MODEL:726",
            "IDD_PHYSICS_MODEL:727",
            "IDD_PHYSICS_MODEL:728",
            "IDD_PHYSICS_MODEL:709",
            "IDD_PHYSICS_MODEL:710",
            "IDD_PHYSICS_MODEL:711",
            "IDD_PHYSICS_MODEL:712",
            "IDD_PHYSICS_MODEL:713",
            "IDD_PHYSICS_MODEL:714",
            "IDD_PHYSICS_MODEL:715",
            "IDD_PHYSICS_MODEL:716",
            "IDD_PHYSICS_MODEL:717",
            "IDD_PHYSICS_MODEL:730",
            "IDD_PHYSICS_MODEL:729",
            "IDD_PHYSICS_MODEL:731",
            "IDD_PHYSICS_MODEL:718",
            "IDD_PHYSICS_MODEL:708",
            "IDD_PHYSICS_MODEL:719",
            "IDD_PHYSICS_MODEL:720",
            "IDD_PHYSICS_MODEL:721",
            "IDD_PHYSICS_MODEL:722",
            "IDD_PHYSICS_MODEL:723",
        ],
        args: r##"{"op":"model.edit_file","model":"m4","bodies":[
            {"do":"add","copy_from":"髪2","name":"ball","shape":"sphere","size":[1.5]},
            {"body":"#5","name":"crate","bone":null,"shape":"box","size":[1,2,3],
                "position":[1,2,3],"rotation_deg":[10,20,30],"mode":"bone","mass":2,"group":7,
                "no_collide_groups":[1,16],"linear_damping":0.1,"angular_damping":0.2,
                "restitution":0.3,"friction":0.4},
            {"body":"#6","shape":"capsule","mode":"physics_aligned"},
            {"body":"#1","mode":"physics"},{"body":"#0","do":"delete"}]}"##,
        check: |out| {
            counted(
                out,
                json!({ "bodies_added": 1, "bodies_updated": 3, "bodies_deleted": 1,
                    "joints_updated": 0, "joints_removed_with_body": 1 }),
            );
            assert_eq!(out["added"], json!({ "bodies": ["#7"], "joints": [] }));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_PHYSICS_MODEL", "menu:262", "mouse:record-drag"],
        fields: &[
            "IDD_PHYSICS_MODEL:735",
            "IDD_PHYSICS_MODEL:736",
            "IDD_PHYSICS_MODEL:737",
            "IDD_PHYSICS_MODEL:738",
            "IDD_PHYSICS_MODEL:739",
            "IDD_PHYSICS_MODEL:740",
            "IDD_PHYSICS_MODEL:741",
            "IDD_PHYSICS_MODEL:742",
            "IDD_PHYSICS_MODEL:743",
            "IDD_PHYSICS_MODEL:744",
            "IDD_PHYSICS_MODEL:745",
            "IDD_PHYSICS_MODEL:746",
            "IDD_PHYSICS_MODEL:754",
            "IDD_PHYSICS_MODEL:755",
            "IDD_PHYSICS_MODEL:756",
            "IDD_PHYSICS_MODEL:757",
            "IDD_PHYSICS_MODEL:759",
            "IDD_PHYSICS_MODEL:761",
            "IDD_PHYSICS_MODEL:747",
            "IDD_PHYSICS_MODEL:758",
            "IDD_PHYSICS_MODEL:760",
            "IDD_PHYSICS_MODEL:763",
            "IDD_PHYSICS_MODEL:765",
            "IDD_PHYSICS_MODEL:767",
            "IDD_PHYSICS_MODEL:762",
            "IDD_PHYSICS_MODEL:764",
            "IDD_PHYSICS_MODEL:766",
            "IDD_PHYSICS_MODEL:748",
            "IDD_PHYSICS_MODEL:749",
            "IDD_PHYSICS_MODEL:750",
            "IDD_PHYSICS_MODEL:751",
            "IDD_PHYSICS_MODEL:752",
            "IDD_PHYSICS_MODEL:753",
        ],
        args: r##"{"op":"model.edit_file","model":"m4","joints":[
            {"do":"add","copy_from":"#3","name":"tie","body_a":"#0","body_b":"髪3","at_bone":"頭"},
            {"joint":"#4","position":[1,2,3],"rotation_deg":[4,5,6],
                "move_min":[-1,-2,-3],"move_max":[1,2,3],"rotation_min_deg":[-10,-20,-30],
                "rotation_max_deg":[10,20,30],"spring_move":[1,2,3],"spring_rotation":[4,5,6]},
            {"joint":"#0","do":"delete"}]}"##,
        check: |out| {
            counted(
                out,
                json!({ "joints_added": 1, "joints_updated": 1, "joints_deleted": 1,
                    "bodies_updated": 0, "joints_removed_with_body": 0 }),
            );
            assert_eq!(out["added"], json!({ "bodies": [], "joints": ["#6"] }));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:278"],
        files: &[
            "swing600.pmm",
            "chain8*",
            "morph4.pmx",
            "golden2/background.png",
        ],
        person: Some(paint),
        args: r#"{"op":"model.reload_textures"}"#,
        check: |out| {
            assert_eq!(out["reloaded"], 2, "one for each PMX of a chain");
            assert_eq!((&out["failed"], &out["missing"]), (&json!([]), &json!([])));
        },
        ..Case::EDIT
    },
    mode!("menu:265" "always"),
    mode!("menu:269" "on_off"),
    mode!("menu:270" "trace"),
    Case {
        rows: &["menu:272"],
        args: r#"{"op":"physics.set","mode":"off"}"#,
        check: |out| assert_eq!(out["updated"], json!(["mode"]), "{out}"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:271"],
        args: r#"{"op":"physics.set","playback_on_off":true}"#,
        check: |out| assert_eq!(out["updated"], json!(["playback_on_off"])),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:285"],
        args: r#"{"op":"physics.set","floor":false}"#,
        check: |out| assert_eq!(out["updated"], json!(["floor"])),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:266"],
        fields: &["IDD_GRAVITY:1"],
        args: r#"{"op":"physics.set","gravity":{"acceleration":3},"frame":40}"#,
        check: |out| {
            assert_eq!(out["updated"], json!([]));
            let keys = json!({ "frame": 40, "added": 1, "replaced": 0 });
            assert_eq!(out["keys"], keys);
            assert_eq!(out["gravity"]["acceleration"], 3);
            assert_eq!(out["gravity"]["direction"], json!([0, -1, 0]));
            assert_eq!(warned(out), ["GRAVITY_KEYS_IDLE"]);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_GRAVITY"],
        fields: &[
            "IDD_GRAVITY:709",
            "IDD_GRAVITY:637",
            "IDD_GRAVITY:638",
            "IDD_GRAVITY:639",
            "IDD_GRAVITY:710",
            "IDD_GRAVITY:711",
            "IDD_GRAVITY:712",
            "IDD_GRAVITY:731",
            "IDD_GRAVITY:713",
        ],
        args: r#"{"op":"physics.set","gravity":{"acceleration":5,"direction":[1,0.5,0.25],
            "noise":3,"noise_enabled":false}}"#,
        check: |out| {
            let gravity = json!({ "acceleration": 5, "direction": [1, 0.5, 0.25], "noise": 3,
                "noise_enabled": false });
            assert_eq!(out["gravity"], gravity);
            assert_eq!(out["updated"], json!(["gravity"]));
            assert_eq!(out["unregistered"], json!(["gravity"]));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:268"],
        before: &[r#"{"op":"playback.advance","frames":60}"#],
        args: r#"{"op":"physics.reset"}"#,
        check: |out| assert_eq!((&out["settled"], &out["pumps"]), (&json!(true), &json!(1))),
        ..Case::EDIT
    },
];

fn swing(name: &str) -> (Scratch, Session) {
    let scratch = Scratch::new(name, SWING);
    let session = open(&scratch, &scratch.0.join("swing600.pmm"));
    (scratch, session)
}

fn file(model: &str, more: Value) -> Value {
    let mut op = json!({ "op": "model.edit_file", "model": model });
    let more = more.as_object().unwrap().clone();
    op.as_object_mut().unwrap().extend(more);
    op
}

fn one(session: &mut Session, op: Value) -> Value {
    done(session, json!([op]))[0].take()
}

fn save(session: &mut Session, op: Value) -> Value {
    let answer = session.call(Verb::Export, &json!({ "ops": [op] }));
    assert_eq!(answer["ok"], true, "{answer}");
    answer["results"][0].clone()
}

/// The bodies, or the joints, of a model.
fn records(session: &mut Session, model: &str, list: &str) -> Vec<Value> {
    let read = read(
        session,
        json!([{ "op": "physics.get", "model": model, "include": [list], "limit": 500 }]),
    );
    read[0][list].as_array().unwrap().clone()
}

fn settings(session: &mut Session) -> Value {
    read(session, json!([{ "op": "physics.get" }]))[0]["settings"].clone()
}

fn everything(session: &Session) -> String {
    let editor = session.scene().unwrap().0;
    let files: Vec<_> = editor.doc.models.iter().map(|m| format!("{m:?}")).collect();
    let digest = |bytes: &[u8]| {
        bytes
            .iter()
            .fold(7u64, |h, b| h * 31 % 0xffff_fffb + u64::from(*b))
    };
    let world = &editor.physics;
    format!(
        "{} {} {:?} {:?} {}",
        digest(&saved(session)),
        digest(files.concat().as_bytes()),
        editor.doc.edit,
        world.body_poses(),
        world.always_on_off,
    )
}

/// The faces of a PMD, which the window writes with every second number 0 and only half of them.
#[test]
fn a_saved_model_keeps_its_faces() {
    let (scratch, mut session) = swing("faces");
    let first = Pmd::read(&std::fs::read(scratch.0.join("chain8.pmd")).unwrap()).unwrap();
    let path = scratch.0.join("whole.pmd");
    save(
        &mut session,
        json!({ "op": "model.save", "model": "m4", "path": path }),
    );
    let whole = Pmd::read(&std::fs::read(&path).unwrap()).unwrap();
    assert!(!first.indices.is_empty() && whole.indices == first.indices);

    let mut window = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
    let slot = window.doc.pmm.models[3].slot;
    window.apply(mds_doc::Command::SelectModel(slot)).unwrap();
    let mut of_window = Pmd::read(&window.doc.save_pmd("whole.pmd").unwrap()).unwrap();
    assert!(of_window.indices != first.indices);
    of_window.indices.clone_from(&whole.indices);
    assert!(
        format!("{of_window:?}") == format!("{whole:?}"),
        "the rest is what the window writes"
    );
}

/// Edited, saved and opened by another program: the same bodies, joints, names and toons.
#[test]
fn an_edited_model_comes_back_from_its_file() {
    let mut files = SWING.to_vec();
    files.push("golden2/cube.bmp");
    let scratch = Scratch::new("model-file", &files);
    let mut session = open(&scratch, &scratch.0.join("swing600.pmm"));
    let s = &mut session;
    let edit = file(
        "m4",
        json!({
            "english": { "name": "Chain", "comment": "one\ntwo",
                "bones": [{ "bone": "頭", "name": "Top" }], "groups": [{ "group": "髪", "name": "H" }] },
            "toons": [{ "slot": 3, "file": "cube.bmp" }],
            "bodies": [
                { "do": "add", "name": "尾", "bone": "髪3", "position": [0.5, -1.25, 0.1],
                  "shape": "box", "size": [0.3, 0.4, 0.7], "rotation_deg": [12.5, -30, 77],
                  "mode": "physics", "no_collide_groups": [1, 2, 16] },
                { "body": "#5", "mass": 0, "position": [null, 0.2, null] },
                { "body": "#2", "do": "delete" }],
            "joints": [
                { "do": "add", "name": "結び", "body_a": "髪3", "body_b": "尾", "at_bone": "髪3",
                  "rotation_min_deg": [-15, -89, -1], "rotation_max_deg": [15, 89, 1] }],
        }),
    );
    let out = one(s, edit);
    assert_eq!(out["added"], json!({ "bodies": ["#7"], "joints": ["#5"] }));
    let look = |s: &mut Session, model: &str| {
        let include = ["english", "toons", "groups"];
        let get = json!([{ "op": "model.get", "model": model, "include": include }]);
        let mut about = read(s, get)[0].take();
        let kept = ["english", "toons", "groups", "bones"].map(|key| about[key].take());
        (
            kept,
            records(s, model, "bodies"),
            records(s, model, "joints"),
        )
    };
    let edited = look(s, "m4");
    let (_, bodies, joints) = &edited;
    assert_eq!((bodies.len(), joints.len()), (8, 6));
    assert_eq!(bodies[7]["bone"], "髪3");
    assert_eq!(bodies[7]["position"], json!([0.5, -1.25, 0.1]));
    assert_eq!(bodies[7]["rotation_deg"], json!([12.5, -30, 77]));
    assert_eq!(bodies[7]["no_collide_groups"], json!([1, 2, 16]));
    assert_eq!(bodies[4]["mass"], 0);
    assert_eq!(
        (&joints[5]["body_a"], &joints[5]["body_b"]),
        (&json!("#6"), &json!("#7"))
    );
    // The bone stands at 7 in the model.
    assert_eq!(joints[5]["position"], json!([0, 7, 0]));
    assert_eq!(joints[5]["rotation_max_deg"], json!([15, 89, 1]));

    let path = scratch.0.join("edited.pmd");
    let out = save(
        s,
        json!({ "op": "model.save", "model": "m4", "path": path }),
    );
    assert_eq!(out["unresolved_textures"], json!([]));
    let project = scratch.0.join("edited.pmm");
    save(s, json!({ "op": "project.save", "path": project }));
    let mut again = open(&scratch, &project);
    assert_eq!(look(&mut again, "m4"), edited);
    let about = read(&mut again, json!([{ "op": "model.get", "model": "m4" }]))[0].take();
    assert_eq!(about["path"], path.to_str().unwrap());
}

/// Written somewhere else the pictures of the model are not beside it.
#[test]
fn a_model_saved_elsewhere_names_the_files_it_misses() {
    let mut files = SWING.to_vec();
    files.push("golden2/cube.bmp");
    let scratch = Scratch::new("model-away", &files);
    let mut session = open(&scratch, &scratch.0.join("swing600.pmm"));
    let used = Pmd::read(&std::fs::read(scratch.0.join("chain8.pmd")).unwrap()).unwrap();
    let slot = used.materials[0].toon + 1;
    let toons = json!({ "toons": [{ "slot": slot, "file": "cube.bmp" }] });
    one(&mut session, file("m4", toons));
    std::fs::create_dir(scratch.0.join("away")).unwrap();
    let path = scratch.0.join("away/a.pmd");
    let out = save(
        &mut session,
        json!({ "op": "model.save", "model": "m4", "path": path }),
    );
    assert_eq!(out["unresolved_textures"], json!(["cube.bmp"]));
    assert_eq!(warned(&out), ["FACES_WHOLE", "MISSING_TEXTURES"]);
}

/// Written where the session may not read, no picture beside it can be looked for. The scene shows
/// those of the old place, and they are not taken for what the file has.
#[test]
fn a_model_saved_out_of_sight_does_not_say_that_nothing_is_missing() {
    let mut files = SWING.to_vec();
    files.push("golden2/cube.bmp");
    let scratch = Scratch::new("model-hidden", &files);
    let there = Scratch::new("model-hidden-to", &[]);
    let grants = Grants {
        read: Access::within([&scratch.0]).unwrap(),
        write: Access::within([&there.0]).unwrap(),
        overwrite: false,
    };
    let mut session = Session::open(Some(&scratch.0.join("swing600.pmm")), grants);
    let s = &mut session;
    let used = Pmd::read(&std::fs::read(scratch.0.join("chain8.pmd")).unwrap()).unwrap();
    let slot = used.materials[0].toon + 1;
    let path = there.0.join("a.pmd");
    let model = |path: &Path| json!({ "op": "model.save", "model": "m4", "path": path });
    let toons = json!({ "toons": [{ "slot": slot, "file": "cube.bmp" }] });
    one(s, file("m4", toons));
    let out = save(s, model(&path));
    assert_eq!(out["unresolved_textures"], json!([]));
    let blocked = |names: [&str; 2]| json!(names.map(|name| there.0.join(name)));
    assert_eq!(out["blocked"], blocked(["a.pmd", "cube.bmp"]), "{out}");
    let warnings = ["FACES_WHOLE", "MODEL_OUT_OF_SIGHT", "TEXTURES_UNCHECKED"];
    assert_eq!(warned(&out), warnings);
    // The same from where it is there now: nothing of it needs to be read.
    let out = save(s, model(&there.0.join("b.pmd")));
    assert_eq!(out["blocked"], blocked(["b.pmd", "cube.bmp"]), "{out}");
    // One that names no file has none to look for.
    let plain = json!({ "toons": [{ "slot": slot, "file": null }] });
    one(s, file("m4", plain));
    let out = save(s, model(&there.0.join("c.pmd")));
    assert_eq!(out["blocked"], json!([there.0.join("c.pmd")]), "{out}");
    assert_eq!(warned(&out), ["FACES_WHOLE", "MODEL_OUT_OF_SIGHT"]);
}

/// Written where the session may not read, under the name that the model has in the folder of the
/// project: the old file does not pass for the new one.
#[test]
fn a_model_saved_out_of_sight_is_not_the_one_of_its_name_in_sight() {
    let mut files = SWING.to_vec();
    files.push("golden2/cube.bmp");
    let scratch = Scratch::new("model-namesake", &files);
    let there = Scratch::new("model-namesake-to", &[]);
    let (old, new) = (scratch.0.join("chain8.pmd"), there.0.join("chain8.pmd"));
    let project = scratch.0.join("o.pmm");
    let session = |project: &Path, read: &[&Path]| {
        let grants = Grants {
            read: Access::within(read).unwrap(),
            write: Access::within([&scratch.0, &there.0]).unwrap(),
            overwrite: false,
        };
        Session::open(Some(project), grants)
    };
    let revision =
        |s: &mut Session| read(s, json!([{ "op": "project.get" }]))[0]["revision"].take();
    let mass = |s: &mut Session| records(s, "m4", "bodies")[0]["mass"].clone();
    let about = |s: &mut Session| read(s, json!([{ "op": "model.get", "model": "m4" }]))[0].take();
    let mut hidden = session(&scratch.0.join("swing600.pmm"), &[&scratch.0]);
    let s = &mut hidden;
    assert_eq!(about(s)["path"], json!(old));
    one(
        s,
        file("m4", json!({ "bodies": [{ "body": "#0", "mass": 9 }] })),
    );
    let edited = revision(s);
    let both = json!({ "ops": [
        { "op": "model.save", "model": "m4", "path": new },
        { "op": "project.save", "path": project },
    ] });
    let answer = s.call(Verb::Export, &both);
    assert_eq!(answer["ok"], true, "{answer}");
    let out = &answer["results"][0];
    assert_eq!(out["blocked"], json!([new]), "{out}");
    assert_eq!(warned(out), ["FACES_WHOLE", "MODEL_OUT_OF_SIGHT"]);
    let saved = revision(s);
    let now = about(s);
    assert_eq!(
        (&now["path"], &now["blocked"], &now["file_dirty"]),
        (&json!(new), &json!([new]), &json!(false))
    );
    // The picture is beside the old file only.
    let toon = json!({ "toons": [{ "slot": 1, "file": "cube.bmp" }] });
    let answer = edit(s, json!([file("m4", toon.clone())]));
    assert_eq!(refused(&answer), ("PATH_DENIED", "toons[0].file"));
    let out = one(s, json!({ "op": "model.reload_textures" }));
    assert!(
        out["blocked"].as_array().unwrap().contains(&json!(new)),
        "{out}"
    );
    // Back before it was saved, and forth.
    one(s, json!({ "op": "history.restore", "revision": edited }));
    let now = about(s);
    assert_eq!((&now["path"], now.get("blocked")), (&json!(old), None));
    one(s, json!({ "op": "history.restore", "revision": saved }));
    assert_eq!(about(s)["path"], json!(new));

    // Opened again without the folder, the scene has the old file, and that is what it says.
    let mut again = session(&project, &[&scratch.0]);
    assert_eq!(
        (mass(&mut again), about(&mut again)["path"].take()),
        (json!(1), json!(old))
    );
    let mut allowed = session(&project, &[&scratch.0, &there.0]);
    let s = &mut allowed;
    assert_eq!((mass(s), about(s)["path"].take()), (json!(9), json!(new)));
    let answer = edit(s, json!([file("m4", toon)]));
    assert_eq!(refused(&answer), ("FILE", "toons[0].file"));
    // The project has that path already.
    std::fs::remove_file(&new).unwrap();
    let s = &mut again;
    save(s, json!({ "op": "model.save", "model": "m4", "path": new }));
    assert_eq!(about(s)["path"], json!(new));
}

/// A joint of a deleted body goes with it, and the others still hold the bodies that they held,
/// in both kinds of files.
#[test]
fn joints_follow_the_bodies_that_are_left() {
    for (model, name) in [("m4", "pmd"), ("m1", "pmx")] {
        let (_scratch, mut session) = swing(name);
        let s = &mut session;
        let held = |s: &mut Session| {
            let bodies = records(s, model, "bodies");
            let of = |body: &Value| {
                let all = bodies.iter();
                let mut named = all.filter(|b| b["body"] == *body);
                named.next().unwrap()["name"].as_str().unwrap().to_owned()
            };
            let joints = records(s, model, "joints");
            let joints = joints.iter();
            joints
                .map(|j| (of(&j["body_a"]), of(&j["body_b"])))
                .collect::<Vec<_>>()
        };
        let before = held(s);
        assert_eq!(before.len(), 7);
        // One that is tied to another body in the same edit stays.
        let edit = json!({
            "bodies": [{ "body": "#1", "do": "delete" }, { "body": "#5", "do": "delete" }],
            "joints": [{ "joint": "#1", "body_a": "#0" }],
        });
        let out = one(s, file(model, edit));
        counted(
            &out,
            json!({ "bodies_deleted": 2, "joints_updated": 1, "joints_removed_with_body": 3 }),
        );
        let gone = ["センター", "髪1"];
        let kept = before.iter().enumerate().map(|(i, (a, b))| match i {
            1 => ("全ての親".to_owned(), b.clone()),
            _ => (a.clone(), b.clone()),
        });
        let kept: Vec<_> = kept
            .filter(|(a, b)| !gone.contains(&&**a) && !gone.contains(&&**b))
            .collect();
        assert_eq!(held(s), kept, "{name}");
        // The world has them, too.
        let live = read(
            s,
            json!([{ "op": "physics.get", "model": model, "include": ["live"] }]),
        );
        assert_eq!(live[0]["live"].as_array().unwrap().len(), 6);
        // And they are all there again.
        one(s, json!({ "op": "history.restore", "revision": 1 }));
        assert_eq!(held(s), before);
    }
}

/// One wrong item, and nothing of the operation or of the whole edit is done.
#[test]
fn a_file_is_edited_as_a_whole_or_not_at_all() {
    let (_scratch, mut session) = swing("whole");
    let s = &mut session;
    let before = everything(s);
    let good = json!({ "body": "#0", "mass": 9 });
    let long = "あいうえおかきくけこ";
    for (model, edit, code, at) in [
        (
            "m4",
            json!({ "bodies": [good, { "body": "ない" }] }),
            "NOT_FOUND",
            "bodies[1].body",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#8" }] }),
            "NOT_FOUND",
            "bodies[1].body",
        ),
        // The number of one that is added in the same edit is not known yet.
        (
            "m4",
            json!({ "bodies": [{ "do": "add" }, { "body": "#8", "mass": 1 }] }),
            "NOT_FOUND",
            "bodies[1].body",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "name": long }] }),
            "BAD_ARGS",
            "bodies[1].name",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "name": "😀" }] }),
            "BAD_ARGS",
            "bodies[1].name",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "bone": "ない" }] }),
            "NOT_FOUND",
            "bodies[1].bone",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "size": [1] }] }),
            "BAD_ARGS",
            "bodies[1].size",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "shape": "box" }] }),
            "BAD_ARGS",
            "bodies[1].size",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "size": [0.01, 1] }] }),
            "BAD_ARGS",
            "bodies[1].size[0]",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "do": "delete" }, { "body": "センター", "do": "delete" }] }),
            "BAD_ARGS",
            "bodies[2].body",
        ),
        (
            "m4",
            json!({ "bodies": [good], "joints": [{ "joint": "#0", "body_a": "#99" }] }),
            "NOT_FOUND",
            "joints[0].body_a",
        ),
        (
            "m4",
            json!({ "bodies": [good], "joints": [{ "joint": "#0", "rotation_max_deg": [0, 90, 0] }] }),
            "BAD_ARGS",
            "joints[0].rotation_max_deg",
        ),
        (
            "m4",
            json!({ "bodies": [{ "body": "#1", "do": "delete" }], "joints": [{ "do": "add", "body_a": "#1", "body_b": "#2" }] }),
            "BAD_ARGS",
            "joints[0].body_a",
        ),
        // What goes is not changed, in either order, nor is a joint that goes with its body.
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "do": "delete" }, { "body": "センター", "mass": 3 }] }),
            "BAD_ARGS",
            "bodies[2].body",
        ),
        (
            "m4",
            json!({ "bodies": [good, { "body": "#1", "mass": 3 }, { "body": "#1", "do": "delete" }] }),
            "BAD_ARGS",
            "bodies[2].body",
        ),
        (
            "m4",
            json!({ "bodies": [good], "joints": [{ "joint": "#1", "do": "delete" }, { "joint": "#1", "spring_move": [9, 9, 9] }] }),
            "BAD_ARGS",
            "joints[1].joint",
        ),
        (
            "m4",
            json!({ "bodies": [good], "joints": [{ "joint": "#1", "spring_move": [9, 9, 9] }, { "joint": "#1", "do": "delete" }] }),
            "BAD_ARGS",
            "joints[1].joint",
        ),
        (
            "m4",
            json!({ "bodies": [{ "body": "#1", "do": "delete" }], "joints": [{ "joint": "#1", "spring_move": [9, 9, 9] }] }),
            "BAD_ARGS",
            "joints[0].body_a",
        ),
        (
            "m4",
            json!({ "english": { "name": "ok", "comment": long.repeat(13) } }),
            "BAD_ARGS",
            "english.comment",
        ),
        (
            "m4",
            json!({ "english": { "name": "two\nlines" } }),
            "BAD_ARGS",
            "english.name",
        ),
        (
            "m4",
            json!({ "english": { "name": "ok", "bones": [{ "bone": "#1", "name": "a" }, { "bone": "センター", "name": "b" }] } }),
            "BAD_ARGS",
            "english.bones[1].bone",
        ),
        ("m4", json!({ "english": {} }), "BAD_ARGS", "english"),
        (
            "m2",
            json!({ "english": { "name": "ok", "morphs": [{ "morph": "#0", "name": "a" }] } }),
            "BAD_ARGS",
            "english.morphs[0].morph",
        ),
        (
            "m2",
            json!({ "english": { "name": "ok", "groups": [{ "group": "#1", "name": "a" }] } }),
            "NOT_FOUND",
            "english.groups[0].group",
        ),
        (
            "m4",
            json!({ "bodies": [good], "toons": [{ "slot": 1, "file": "none.bmp" }] }),
            "FILE",
            "toons[0].file",
        ),
        (
            "m4",
            json!({ "toons": [{ "slot": 1, "file": null }, { "slot": 1, "file": null }] }),
            "BAD_ARGS",
            "toons[1].slot",
        ),
        (
            "m4",
            json!({ "toons": [{ "slot": 1, "file": "../../x.bmp" }] }),
            "PATH_DENIED",
            "toons[0].file",
        ),
        (
            "m1",
            json!({ "bodies": [good], "toons": [{ "slot": 1, "file": null }] }),
            "UNSUPPORTED_FILE",
            "toons",
        ),
    ] {
        let visible = json!({ "op": "model.set", "model": "m1", "visible": false });
        let answer = edit_two(s, visible, file(model, edit.clone()));
        assert_eq!(refused(&answer), (code, at), "{edit} {answer}");
        assert!(everything(s) == before, "{edit}");
    }
    // What is there already is no edit.
    let same = json!({
        "english": { "name": "chain8", "bones": [{ "bone": "頭", "name": "Head" }] },
        "toons": [{ "slot": 1, "file": null }],
        "bodies": [{ "body": "#1", "mass": 1, "shape": "capsule", "size": [0.25, 0.5],
            "rotation_deg": [0, 0, 0], "no_collide_groups": [2] }],
        "joints": [{ "joint": "#1", "body_a": "#1", "spring_rotation": [10, 10, 10] }],
    });
    let out = one(s, file("m4", same));
    assert!(
        out["counts"].as_object().unwrap().values().all(|n| *n == 0),
        "{out}"
    );
    assert_eq!(out["changed"], false);
    assert!(everything(s) == before);
}

fn edit_two(session: &mut Session, first: Value, second: Value) -> Value {
    edit(session, json!([first, second]))
}

/// What a person has open in the physics dialog would be written over the edit with its OK.
#[test]
fn the_open_dialog_of_a_person_is_waited_for() {
    let scratch = Scratch::new("dialog", SWING);
    let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
    editor.doc.edit.physics_scratch = Some(Default::default());
    let mut session = Session::over(editor, Access::within([&scratch.0]).unwrap());
    let answer = edit(
        &mut session,
        json!([file(
            "m4",
            json!({ "bodies": [{ "body": "#0", "mass": 9 }] })
        )]),
    );
    assert_eq!(answer["errors"][0]["code"], "UI_BUSY", "{answer}");
}

/// Each model says for itself whether its file has edits that are nowhere else, and a new project
/// does not throw them away unasked.
#[test]
fn an_edited_file_is_unsaved_until_it_is_written() {
    let (scratch, mut session) = swing("unsaved");
    let s = &mut session;
    let unsaved = |s: &mut Session| {
        let out = read(s, json!([{ "op": "project.get" }]))[0].take();
        let dirty = ["m3", "m4"].map(|m| {
            let get = json!([{ "op": "model.get", "model": m }]);
            read(s, get)[0]["file_dirty"].as_bool().unwrap()
        });
        (out["unsaved_model_files"].clone(), dirty)
    };
    let new = |s: &mut Session| {
        let answer = s.call(
            Verb::Edit,
            &json!({ "ops": [{ "op": "project.new" }], "dry_run": true }),
        );
        answer["ok"].as_bool().unwrap()
    };
    assert_eq!(unsaved(s), (json!([]), [false; 2]));
    let mass = |mass: u32| file("m4", json!({ "bodies": [{ "body": "#0", "mass": mass }] }));
    one(s, mass(2));
    assert_eq!(unsaved(s), (json!(["m4"]), [false, true]));

    let project = scratch.0.join("out.pmm");
    let to = |path: &Path| json!({ "op": "project.save", "path": path, "overwrite": true });
    assert_eq!(save(s, to(&project))["unsaved_model_files"], json!(["m4"]));
    assert!(!new(s));

    // The model first and then the project that names it, in one call.
    let path = scratch.0.join("m4.pmd");
    let model = json!({ "op": "model.save", "model": "m4", "path": path, "overwrite": true });
    let answer = s.call(Verb::Export, &json!({ "ops": [model, to(&project)] }));
    assert_eq!(
        answer["results"][1]["unsaved_model_files"],
        json!([]),
        "{answer}"
    );
    assert_eq!(unsaved(s), (json!([]), [false; 2]));
    assert!(new(s), "nothing is unsaved");
    let get =
        |s: &mut Session| read(s, json!([{ "op": "model.get", "model": "m4" }]))[0]["path"].clone();
    assert_eq!(get(&mut open(&scratch, &project)), path.to_str().unwrap());

    // Again over the file that it wrote itself.
    one(s, mass(3));
    assert_eq!(unsaved(s).0, json!(["m4"]));
    save(s, model.clone());
    assert_eq!(unsaved(s).0, json!([]));
    // A PMX cannot be written, and one that was edited stays marked.
    one(
        s,
        file("m3", json!({ "bodies": [{ "body": "#0", "mass": 2 }] })),
    );
    let answer = s.call(
        Verb::Export,
        &json!({ "ops": [{ "op": "model.save", "model": "m3", "path": scratch.0.join("x.pmd") }] }),
    );
    assert_eq!(answer["errors"][0]["code"], "UNSUPPORTED_FILE", "{answer}");
    assert_eq!(unsaved(s), (json!(["m3"]), [true, false]));
}

/// `op` of `m4` over whatever is in the file.
fn over(path: &Path) -> Value {
    json!({ "op": "model.save", "model": "m4", "path": path, "overwrite": true })
}

/// Which models have edits that are not in their files, asked in every way.
fn unsaved_files(session: &mut Session, project: &Path) -> Value {
    let list = read(session, json!([{ "op": "project.get" }]))[0]["unsaved_model_files"].take();
    let to = json!({ "op": "project.save", "path": project, "overwrite": true });
    assert_eq!(save(session, to)["unsaved_model_files"], list);
    let new = json!({ "ops": [{ "op": "project.new" }], "dry_run": true });
    let answer = session.call(Verb::Edit, &new);
    assert_eq!(answer["ok"], list == json!([]), "{answer}");
    for model in read(session, json!([{ "op": "project.get" }]))[0]["models"]
        .as_array()
        .unwrap()
    {
        let get = json!([{ "op": "model.get", "model": model["model"] }]);
        let dirty = read(session, get)[0]["file_dirty"] == true;
        let named = list.as_array().unwrap().contains(&model["model"]);
        assert_eq!(dirty, named, "{model}");
    }
    list
}

/// The file has what was written last. The way back to a state from before that does not bring the
/// file back, and another model from the same file is not in it either.
#[test]
fn a_model_that_its_file_has_no_more_is_unsaved() {
    let scratch = Scratch::new("written-over", SWING);
    let grants = Grants {
        overwrite: true,
        ..Access::within([&scratch.0]).unwrap().into()
    };
    let mut session = Session::open(Some(&scratch.0.join("swing600.pmm")), grants);
    let s = &mut session;
    let project = scratch.0.join("out.pmm");
    let set = |s: &mut Session, model: &str, mass: u32| {
        let edit = json!({ "bodies": [{ "body": "#0", "mass": mass }] });
        one(s, file(model, edit));
    };
    let mass =
        |s: &mut Session, model: &str| records(s, model, "bodies")[0]["mass"].as_u64().unwrap();
    let now = |s: &mut Session| read(s, json!([{ "op": "project.get" }]))[0]["revision"].clone();
    let back = |s: &mut Session, revision: &Value| {
        one(s, json!({ "op": "history.restore", "revision": revision }));
    };
    let reopened = |model: &str| mass(&mut open(&scratch, &project), model);

    // Over the file that the project came with.
    let own = scratch.0.join("chain8.pmd");
    let first = now(s);
    set(s, "m4", 7);
    save(s, over(&own));
    let seven = now(s);
    assert_eq!(unsaved_files(s, &project), json!([]));
    back(s, &first);
    assert_eq!(mass(s, "m4"), 1);
    assert_eq!(unsaved_files(s, &project), json!(["m4"]));
    assert_eq!(reopened("m4"), 7, "what the mark is for");
    // And forth again to what the file has.
    back(s, &seven);
    assert_eq!((mass(s, "m4"), unsaved_files(s, &project)), (7, json!([])));
    back(s, &first);
    save(s, over(&own));
    assert_eq!(unsaved_files(s, &project), json!([]));
    assert_eq!(reopened("m4"), 1);
    back(s, &seven);
    assert_eq!(unsaved_files(s, &project), json!(["m4"]));

    // Two saves in a file of its own.
    let path = scratch.0.join("n.pmd");
    save(s, over(&path));
    let seven = now(s);
    set(s, "m4", 8);
    save(s, over(&scratch.0.join("./n.pmd")));
    back(s, &seven);
    assert_eq!(
        (mass(s, "m4"), unsaved_files(s, &project)),
        (7, json!(["m4"]))
    );
    assert_eq!(reopened("m4"), 8);
    save(s, over(&path));

    // A second model from the same file, and one from another file with the same content.
    let copy = scratch.0.join("copy.pmd");
    std::fs::copy(&path, &copy).unwrap();
    for (id, path) in [("m5", &path), ("m6", &copy)] {
        let out = one(s, json!({ "op": "model.load", "path": path }));
        assert_eq!(out["model"], id);
    }
    assert_eq!(unsaved_files(s, &project), json!([]));
    set(s, "m4", 9);
    save(s, over(&path));
    assert_eq!(unsaved_files(s, &project), json!(["m5"]));
    // Edited to the same it is in there.
    set(s, "m5", 9);
    assert_eq!(unsaved_files(s, &project), json!(["m5"]));
    save(s, over(&path));
    assert_eq!(unsaved_files(s, &project), json!([]));
    assert_eq!((reopened("m4"), reopened("m5"), reopened("m6")), (9, 9, 7));
}

/// Also in the scene that another project took the place of, whose folder is another one.
#[test]
fn a_model_written_over_from_another_project_comes_back_unsaved() {
    let scratch = Scratch::new("written-from", SWING);
    let away = Scratch::new("written-away", &[]);
    let grants = Grants {
        overwrite: true,
        ..Access::within([&scratch.0, &away.0]).unwrap().into()
    };
    let mut session = Session::open(Some(&scratch.0.join("swing600.pmm")), grants);
    let s = &mut session;
    let project = away.0.join("out.pmm");
    let visible = json!({ "op": "model.set", "model": "m1", "visible": false });
    one(s, visible);
    let first = read(s, json!([{ "op": "project.get" }]))[0]["revision"].clone();
    one(s, json!({ "op": "project.new", "discard_unsaved": true }));
    let own = scratch.0.join("chain8.pmd");
    one(s, json!({ "op": "model.load", "path": own }));
    let edit = json!({ "bodies": [{ "body": "#0", "mass": 7 }] });
    one(s, file("m5", edit));
    let mut over = over(&own);
    over["model"] = "m5".into();
    save(s, over);
    assert_eq!(unsaved_files(s, &project), json!([]));
    for revision in [&first, &json!(1)] {
        one(s, json!({ "op": "history.restore", "revision": revision }));
        let list = read(s, json!([{ "op": "project.get" }]))[0]["unsaved_model_files"].take();
        assert_eq!(list, json!(["m4"]), "{revision}");
    }
}

/// The project is written after the model that was before it in the same call.
#[test]
fn a_project_beside_its_saved_model_misses_nothing() {
    let (scratch, mut session) = swing("beside");
    let s = &mut session;
    for model in ["m1", "m2", "m3"] {
        one(s, json!({ "op": "model.delete", "model": model }));
    }
    std::fs::create_dir(scratch.0.join("out")).unwrap();
    let project = |name: &str| json!({ "op": "project.save", "path": scratch.0.join(name) });
    let out = save(s, project("out/before.pmm"));
    assert_eq!(warned(&out), ["NOT_BESIDE"]);
    let model = over(&scratch.0.join("out/a.pmd"));
    let answer = s.call(
        Verb::Export,
        &json!({ "ops": [model, project("out/a.pmm")] }),
    );
    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(warned(&answer["results"][1]), [""; 0], "{answer}");
    let mut again = open(&scratch, &scratch.0.join("out/a.pmm"));
    let about = read(&mut again, json!([{ "op": "model.get" }]))[0].take();
    assert_eq!(about["missing"], false, "{about}");
}

/// The key of a frame holds what is not given as it was there, and the screen stays.
#[test]
fn a_switch_is_set_on_screen_or_in_a_key() {
    let (_scratch, mut session) = swing("switch");
    let s = &mut session;
    let ik = |on: bool| json!([{ "bone": "髪ＩＫ", "enabled": on }]);
    let set = |more: Value| {
        let mut op = json!({ "op": "model.set", "model": "m1" });
        let more = more.as_object().unwrap().clone();
        op.as_object_mut().unwrap().extend(more);
        op
    };
    let about = |s: &mut Session| {
        let mut out = read(s, json!([{ "op": "model.get", "model": "m1" }]))[0].take();
        (out["visible"].take(), out["ik"][0]["enabled"].take())
    };
    let on = (json!(true), json!(true));
    let out = one(s, set(json!({ "visible": false, "frame": 50 })));
    assert_eq!(
        out["keys"],
        json!({ "frame": 50, "added": 1, "replaced": 0 })
    );
    assert_eq!(about(s), on);
    one(s, set(json!({ "ik": ik(false), "frame": 50 })));
    let mut keys = json!({ "op": "keys.get", "model": "m1", "select": { "tracks": ["display"], "frames": [50] } });
    let key = read(s, json!([keys.take()]))[0]["tracks"][0]["keys"][0].clone();
    assert_eq!(
        (&key["visible"], &key["ik"][0]["enabled"]),
        (&json!(false), &json!(false)),
        "{key}"
    );
    assert_eq!(about(s), on);

    let out = one(s, set(json!({ "visible": true, "ik": ik(false) })));
    assert_eq!(out["updated"], json!(["ik:髪ＩＫ"]));
    assert_eq!(out["unregistered"], json!(["ik:髪ＩＫ"]));
    assert_eq!(about(s), (json!(true), json!(false)));
    let answer = edit(s, json!([set(json!({ "shadow": false, "frame": 3 }))]));
    assert_eq!(refused(&answer), ("BAD_ARGS", "frame"));
    let answer = edit(
        s,
        json!([set(json!({ "ik": [{ "bone": "頭", "enabled": true }] }))]),
    );
    assert_eq!(answer["ok"], false, "{answer}");
}

#[test]
fn an_order_has_every_model_once() {
    let (_scratch, mut session) = swing("order");
    let s = &mut session;
    let before = saved(s);
    for (order, at) in [
        (json!(["m1", "m2", "m3"]), "draw"),
        (json!(["m1", "m2", "m3", "m1"]), "draw[3]"),
    ] {
        let answer = edit(s, json!([{ "op": "model.order", "draw": order }]));
        assert_eq!(refused(&answer), ("BAD_ARGS", at), "{answer}");
    }
    assert!(saved(s) == before);
    let order = json!({ "op": "model.order", "draw": ["m2", "m1", "m4", "m3"],
        "calculate": ["m4", "m1", "m2", "m3"] });
    one(s, order.clone());
    let places = |s: &mut Session| {
        ["m1", "m2", "m3", "m4"].map(|m| {
            let out = read(s, json!([{ "op": "model.get", "model": m }]))[0].take();
            let place = |name: &str| out[name].as_u64().unwrap();
            (place("draw_index"), place("calculate_index"))
        })
    };
    assert_eq!(places(s), [(1, 1), (0, 2), (3, 3), (2, 0)]);
    assert_eq!(one(s, order)["changed"], false);
}

/// The hair hangs where the gravity pulls it.
#[test]
fn gravity_moves_the_hair() {
    let hair = |gravity: Option<Value>| {
        let (_scratch, mut session) = swing("gravity");
        let s = &mut session;
        one(
            s,
            json!({ "op": "physics.set", "mode": "always",
            "gravity": { "noise_enabled": false } }),
        );
        if let Some(gravity) = gravity {
            one(s, json!({ "op": "physics.set", "gravity": gravity }));
            let now = settings(s);
            assert_eq!(now["gravity"], now["gravity_live"]);
        }
        one(s, json!({ "op": "playback.advance", "frames": 120 }));
        let poses = json!([{ "op": "physics.get", "model": "m4", "include": ["live"] }]);
        let live = read(s, poses)[0]["live"][7]["position"].clone();
        [0, 1, 2].map(|i| live[i].as_f64().unwrap())
    };
    let down = hair(None);
    let right = hair(Some(json!({ "direction": [1, 0, 0] })));
    let left = hair(Some(json!({ "direction": [-1, 0, 0] })));
    assert!(
        right[0] > down[0] + 0.5 && left[0] < down[0] - 0.5,
        "{left:?} {down:?} {right:?}"
    );
}

/// A restore takes the gravity and the mode back, in the world as well.
#[test]
fn the_physics_of_the_world_is_that_of_the_scene() {
    let (_scratch, mut session) = swing("world");
    let s = &mut session;
    let before = settings(s);
    let live = |s: &Session| {
        let Gravity {
            magnitude,
            direction,
            noise,
            noise_enabled,
        } = s.scene().unwrap().0.physics.gravity();
        (magnitude, direction, noise, noise_enabled)
    };
    let was = live(s);
    let set = json!({ "op": "physics.set", "mode": "off", "floor": false,
        "gravity": { "acceleration": 2, "direction": [0, null, 1], "noise": 4, "noise_enabled": false } });
    let trial = s.call(Verb::Edit, &json!({ "ops": [set], "dry_run": true }));
    assert_eq!(settings(s), before);
    let out = done(s, json!([set]));
    assert_eq!(trial["results"], out);
    assert_eq!(out[0]["updated"], json!(["mode", "floor", "gravity"]));
    assert_eq!(live(s), (2.0, [0.0, -1.0, 1.0], 4, false));
    let after = settings(s);
    assert_eq!(
        (&after["mode"], &after["floor_effective"]),
        (&json!("off"), &json!(false))
    );
    assert_eq!(one(s, set.clone())["changed"], false);

    one(s, json!({ "op": "history.restore", "revision": 1 }));
    assert_eq!((settings(s), live(s)), (before, was));
    // All of it 0 has no direction.
    let answer = edit(
        s,
        json!([{ "op": "physics.set", "gravity": { "direction": [null, 0, null] } }]),
    );
    assert_eq!(refused(&answer), ("BAD_ARGS", "gravity.direction"));
}

/// The mode goes on while the scene plays, but for the one that the window greys out.
#[test]
fn the_physics_may_change_while_the_scene_plays() {
    let (_scratch, mut session) = swing("physics-plays");
    let s = &mut session;
    one(s, json!({ "op": "playback.set", "playing": true }));
    one(s, json!({ "op": "playback.advance", "frames": 5 }));
    let answer = edit(s, json!([{ "op": "physics.set", "mode": "trace" }]));
    assert_eq!(refused(&answer), ("PLAYING", "mode"));
    let out = one(
        s,
        json!({ "op": "physics.set", "mode": "always", "gravity": { "direction": [1, 0, 0] } }),
    );
    assert_eq!(out["updated"], json!(["mode", "gravity"]));
    let out = one(s, json!({ "op": "physics.reset" }));
    assert_eq!((&out["settled"], &out["pumps"]), (&json!(false), &json!(0)));
    assert!(out["reason"].is_string());
    let out = one(s, json!({ "op": "playback.advance", "frames": 5 }));
    assert_eq!((&out["frame"], &out["playing"]), (&json!(10), &json!(true)));
    let now = settings(s);
    assert_eq!(
        (&now["settle_pending"], &now["mode"]),
        (&json!(false), &json!("always"))
    );
}

/// Without physics there is nothing to put back until it is on.
#[test]
fn a_reset_puts_the_bodies_on_their_bones() {
    let (_scratch, mut session) = swing("reset");
    let s = &mut session;
    // The end of the hair of the PMD.
    let end = |s: &mut Session| {
        let get = json!([{ "op": "physics.get", "model": "m4", "include": ["live"] }]);
        let live = read(s, get)[0]["live"][7]["position"].clone();
        [0, 1, 2].map(|i| live[i].as_f64().unwrap())
    };
    let rest = end(s);
    let away = |s: &mut Session| {
        let at = end(s);
        at.iter().zip(rest).map(|(a, b)| (a - b).abs()).sum::<f64>()
    };
    one(
        s,
        json!({ "op": "physics.set", "mode": "always", "gravity": { "direction": [1, 0, 0] } }),
    );
    one(s, json!({ "op": "playback.advance", "frames": 60 }));
    let swung = away(s);
    assert!(swung > 1.0, "{swung}");
    let trial = s.call(
        Verb::Edit,
        &json!({ "ops": [{ "op": "physics.reset" }], "dry_run": true }),
    );
    assert_eq!((&trial["ok"], away(s)), (&json!(true), swung));
    let out = one(s, json!({ "op": "physics.reset" }));
    assert_eq!(out["settled"], true);
    assert!(away(s) < 0.1, "{}", away(s));
    assert_eq!(settings(s)["settle_pending"], false);

    one(s, json!({ "op": "physics.set", "mode": "off" }));
    let out = one(s, json!({ "op": "physics.reset" }));
    assert_eq!(out["settled"], false);
    assert!(out["reason"].as_str().unwrap().contains("off"));
}

/// Pictures that came, went or broke since the scene was opened.
#[test]
fn textures_are_read_again() {
    let mut files = SWING.to_vec();
    files.push("golden2/background.png");
    let scratch = Scratch::new("textures", &files);
    let mut session = open(&scratch, &scratch.0.join("swing600.pmm"));
    let s = &mut session;
    let reload = json!({ "op": "model.reload_textures" });
    let picture = scratch.0.join("chain.png");
    let count = |out: &Value| {
        let len = |name: &str| out[name].as_array().unwrap().len();
        (
            out["reloaded"].as_u64().unwrap(),
            len("failed"),
            len("missing"),
        )
    };
    assert_eq!(count(&one(s, reload.clone())), (0, 0, 1));
    std::fs::copy(scratch.0.join("background.png"), &picture).unwrap();
    let trial = s.call(Verb::Edit, &json!({ "ops": [reload], "dry_run": true }));
    assert_eq!(count(&trial["results"][0]), (2, 0, 0));
    let loaded = |s: &Session| {
        let meshes = &s.scene().unwrap().0.assets.meshes;
        meshes
            .iter()
            .map(|m| m.loaded_textures().len())
            .sum::<usize>()
    };
    assert_eq!(loaded(s), 0);
    assert_eq!(count(&one(s, reload.clone())), (2, 0, 0));
    assert_eq!(loaded(s), 2);
    std::fs::write(&picture, b"no picture").unwrap();
    let out = one(s, reload.clone());
    assert_eq!(count(&out), (0, 1, 0), "{out}");
    assert_eq!(out["failed"][0]["file"], "chain.png");
}

/// What the readings say is what the edit takes, value for value.
#[test]
fn what_was_read_may_be_written_back() {
    let (_scratch, mut session) = swing("back");
    let s = &mut session;
    let before = everything(s);
    for model in ["m1", "m2", "m3", "m4"] {
        let get =
            json!([{ "op": "model.get", "model": model, "include": ["english", "toons", "ik"] }]);
        let mut about = read(s, get)[0].take();
        let (bodies, joints) = (records(s, model, "bodies"), records(s, model, "joints"));
        let mut edit =
            json!({ "english": about["english"].take(), "bodies": bodies, "joints": joints });
        if model == "m4" {
            edit["toons"] = about["toons"].take();
        }
        assert_eq!(one(s, file(model, edit))["changed"], false, "{model}");
        let mut set = json!({ "op": "model.set", "model": model, "visible": about["visible"], "ik": about["ik"].as_array(),
            "shadow": about["shadow"], "additive": about["additive"], "edge_thickness": about["edge_thickness"] });
        if set["ik"].is_null() {
            set.as_object_mut().unwrap().remove("ik");
        }
        assert_eq!(one(s, set)["changed"], false, "{model}");
    }
    let mut gravity = settings(s)["gravity"].take();
    gravity["direction"] = json!([null, -1, null]);
    let same = json!({ "op": "physics.set", "mode": "on_off", "floor": true, "gravity": gravity });
    assert_eq!(one(s, same)["changed"], false);
    assert!(everything(s) == before);
}

/// Names that a file has and no edit could give are left alone when they come back, and the ones
/// beside them can be edited.
#[test]
fn a_name_that_is_too_long_to_give_may_be_written_back() {
    let scratch = Scratch::new("long", &["chain8.pmx"]);
    let path = scratch.0.join("chain8.pmx");
    let mut pmx = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    let utf16 = |text: &str| PmxText {
        raw: text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        text: text.into(),
    };
    pmx.name_en = utf16(&"a long name of a model ".repeat(3));
    pmx.comment_en = utf16(&"café ".repeat(60));
    pmx.bones[7].name_en = utf16("right shoulder twist 1");
    pmx.bones[6].name_en = utf16("épaule");
    pmx.frames[2].name_en = utf16(&"group ".repeat(9));
    std::fs::write(&path, pmx.write().unwrap()).unwrap();
    let mut session = Session::open(None, Access::within([&scratch.0]).unwrap());
    let s = &mut session;
    one(s, json!({ "op": "model.load", "path": path }));
    let before = everything(s);
    let get = json!([{ "op": "model.get", "model": "m1", "include": ["english"] }]);
    let mut english = read(s, get.clone())[0]["english"].take();
    assert_eq!(english["bones"][7]["name"], "right shoulder twist 1");
    let back = json!({ "english": english });
    let out = one(s, file("m1", back));
    assert_eq!(out["changed"], false, "{out}");
    assert!(everything(s) == before);

    english["bones"][5]["name"] = "Hair".into();
    let out = one(s, file("m1", json!({ "english": english })));
    assert_eq!(out["counts"]["english"], 1);
    assert_eq!(read(s, get)[0]["english"], english);
    // Another long one is still refused.
    english["bones"][7]["name"] = "right shoulder twist 2".into();
    let answer = edit(s, json!([file("m1", json!({ "english": english }))]));
    assert_eq!(refused(&answer), ("BAD_ARGS", "english.bones[7].name"));

    // The project keeps the name of the model that it was saved with, and the file has another.
    let project = scratch.0.join("long.pmm");
    save(s, json!({ "op": "project.save", "path": project }));
    pmx.name_en = utf16("the second long name of the model");
    std::fs::write(&path, pmx.write().unwrap()).unwrap();
    let mut session = open(&scratch, &project);
    let s = &mut session;
    let get = json!([{ "op": "model.get", "model": "m1", "include": ["english"] }]);
    let mut english = read(s, get)[0]["english"].take();
    assert!(english["name"].as_str().unwrap().starts_with("a long name"));
    let out = one(s, file("m1", json!({ "english": english })));
    assert_eq!(out["changed"], false, "{out}");
    english["bones"][5]["name"] = "Hair".into();
    let out = one(s, file("m1", json!({ "english": english })));
    assert_eq!(out["counts"]["english"], 1);
    english["name"] = "the second long name of the model".into();
    let answer = edit(s, json!([file("m1", json!({ "english": english }))]));
    assert_eq!(refused(&answer), ("BAD_ARGS", "english.name"));
}

/// The dialog of the window changes the gravity of the scene and not that of the world. Set to
/// what the scene has already, it gets there.
#[test]
fn a_gravity_of_the_window_gets_to_the_world() {
    let scratch = Scratch::new("window-gravity", SWING);
    let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
    editor
        .apply(mds_doc::Command::SetGravityChannel(0, 3.0))
        .unwrap();
    let mut session = Session::over(editor, Access::within([&scratch.0]).unwrap());
    let s = &mut session;
    let strength = |s: &mut Session| {
        let now = settings(s);
        ["gravity", "gravity_live"].map(|which| now[which]["acceleration"].as_f64().unwrap())
    };
    assert_eq!(strength(s), [3.0, 9.8]);
    let out = one(
        s,
        json!({ "op": "physics.set", "gravity": { "acceleration": 3 } }),
    );
    assert_eq!(out["updated"], json!(["gravity"]));
    assert_eq!(strength(s), [3.0, 3.0]);
}
