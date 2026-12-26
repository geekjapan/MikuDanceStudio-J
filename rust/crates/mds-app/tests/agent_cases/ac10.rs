//! The readings that a scene without a window can answer.

use super::{one_model, Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::path::Access;
use mds_formats::pmm::Pmm;
use mds_formats::pmx::Pmx;
use mds_formats::text::{FixedSjis, PmxText};
use mds_formats::vmd::{BoneKey, Vmd};
use serde_json::{json, Value};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub const ELSEWHERE: &[Elsewhere] = &[];

pub const CASES: &[Case] = &[
    Case {
        args: r#"{"op":"project.get"}"#,
        check: |out| {
            assert_eq!(out["mode"], "model");
            assert_eq!(out["last_frame"], 599);
            assert_eq!(
                out["models"][3],
                json!({ "model": "m4", "name": "chain8",
                "file": "chain8.pmd", "missing": false })
            );
            assert_eq!(
                (&out["revision"], &out["unsaved"]),
                (&json!(1), &json!(false))
            );
        },
        ..Case::READ
    },
    Case {
        rows: &["menu:201", "menu:267", "menu:mme-40003"],
        args: r#"{"op":"app.info"}"#,
        check: |out| {
            assert_eq!(out["app"]["name"], "MikuDanceStudio");
            assert_eq!(out["physics"]["version"], "2.75");
            assert_eq!(out["effects"]["version"], "0.37");
        },
        ..Case::READ
    },
    Case {
        rows: &["ctl:443"],
        args: r#"{"op":"model.get","model":"m1","include":["ik"]}"#,
        check: |out| {
            assert_eq!(
                out["ik"],
                json!([{ "bone": "髪ＩＫ", "enabled": true, "chain": 0 }])
            );
            assert_eq!((&out["bones"], &out["format"]), (&json!(9), &json!("pmx")));
        },
        ..Case::READ
    },
    Case {
        files: &[
            "script4/expected/outsideparent/attached.pmm",
            "chain8*",
            "script3/inputs/lips.pmd",
        ],
        project: Some("attached.pmm"),
        args: r#"{"op":"model.get","model":"m2","include":["outside_parents","english","groups","toons"]}"#,
        check: |out| {
            let parent = json!([{ "bone": "全ての親", "parent": { "model": "m1", "bone": "首" } }]);
            assert_eq!(out["outside_parents"], parent);
            assert_eq!(
                out["english"]["bones"][0],
                json!({ "bone": "全ての親", "name": "Root" })
            );
            assert_eq!(out["groups"][0]["group"], "#0");
            assert!(out.get("ik").is_none());
        },
        ..Case::READ
    },
    Case {
        args: r##"{"op":"bone.list","model":"m1","names":["髪*","#0"],"detail":true}"##,
        check: |out| {
            assert_eq!(out["total"], 5);
            assert_eq!(out["bones"][0]["track"], "bone:全ての親");
            assert_eq!(out["bones"][1]["physics"], true);
            assert_eq!(out["bones"][4]["ik"], true);
        },
        ..Case::READ
    },
    Case {
        args: r#"{"op":"morph.list","model":"m2","category":"lip"}"#,
        check: |out| {
            let names = out["morphs"].as_array().unwrap();
            let names: Vec<_> = names.iter().map(|m| m["track"].as_str().unwrap()).collect();
            assert_eq!(names, ["morph:あ", "morph:い", "morph:う"]);
        },
        ..Case::READ
    },
    Case {
        args: r#"{"op":"pose.get","source":"keyed","model":"m1","frame":100,"bones":["全ての親","上半身"]}"#,
        check: |out| {
            // Between the keys at 0 and 599 of one, and at 0 and 150 of the other.
            assert_eq!(out["poses"][0]["position"], json!([-0.013355592, 0, 0]));
            assert_eq!(out["poses"][1]["rotation_deg"], json!([0, 0, 9.536895]));
        },
        ..Case::READ
    },
    Case {
        args: r#"{"op":"pose.get","source":"displayed","model":"m1","world":true}"#,
        check: |out| {
            // The hair hangs from the head by the physics, which the keys do not move at 0.
            let bones = out["poses"].as_array().unwrap().iter();
            let bones: Vec<_> = bones.map(|p| p["bone"].as_str().unwrap()).collect();
            assert_eq!(bones, ["髪1", "髪2", "髪3"]);
            assert!(out["poses"][0]["world_position"].is_array());
        },
        ..Case::READ
    },
    Case {
        args: r##"{"op":"physics.get","model":"m1","include":["settings","bodies","joints","live"],"names":["髪*"]}"##,
        check: |out| {
            assert_eq!(out["settings"]["gravity"]["acceleration"], 9.8);
            assert_eq!(out["bodies"][0]["bone"], "髪1");
            assert_eq!(out["joints"][0]["body_b"], "#6");
            assert_eq!(
                out["bodies"].as_array().unwrap().len(),
                out["live"].as_array().unwrap().len()
            );
        },
        ..Case::READ
    },
    Case {
        args: r#"{"op":"keys.get","model":"m2","select":{"tracks":["morph:あ"]}}"#,
        check: |out| {
            assert_eq!(out["matched"], 5);
            let frames = out["tracks"][0]["keys"].as_array().unwrap().iter();
            let frames: Vec<_> = frames.map(|k| k["frame"].as_i64().unwrap()).collect();
            assert_eq!(frames[..2], [0, 50]);
        },
        ..Case::READ
    },
    Case {
        args: r#"{"op":"track.list","model":"m1"}"#,
        check: |out| {
            assert_eq!(
                out["tracks"][2],
                json!({ "track": "bone:センター", "index": 1,
                "model": "m1", "keys": 7, "first": 100, "last": 599, "selected": 7 })
            );
            assert_eq!(out["pools"][0]["capacity"], 600_000);
        },
        ..Case::READ
    },
    Case {
        args: r#"{"op":"selection.get","limit":3}"#,
        check: |out| {
            assert_eq!(
                (&out["target"], &out["tool"]),
                (&json!("m1"), &json!("select"))
            );
            assert_eq!(out["keys_total"], 74);
            assert_eq!(
                out["keys"][1],
                json!({ "track": "bone:センター", "frames": [0] })
            );
        },
        ..Case::READ
    },
    Case {
        files: &["camera3.pmm", "chain8*", "morph4.pmx"],
        project: Some("camera3.pmm"),
        args: r#"{"op":"camera.get","frame":200}"#,
        check: |out| {
            assert_eq!(out["at"]["keyed"], true);
            assert_eq!(out["at"]["value"]["distance"], 30);
            assert_eq!(out["at"]["value"]["fov_deg"], 35);
        },
        ..Case::READ
    },
    Case {
        files: &["golden2/background*", "chain8*", "morph4.pmx"],
        project: Some("background.pmm"),
        args: r#"{"op":"scene.get"}"#,
        check: |out| {
            assert_eq!(out["background"]["picture"]["size"], json!([640, 360]));
            assert_eq!(out["shadow"]["map_size"], 2048);
            assert_eq!(out["mocap"]["running"], false);
        },
        ..Case::READ
    },
    Case {
        files: &[
            "golden2/accessory.pmm",
            "golden2/floor.x",
            "chain8*",
            "morph4.pmx",
        ],
        project: Some("accessory.pmm"),
        args: r#"{"op":"accessory.list"}"#,
        check: |out| {
            let [cube, floor] = [&out["accessories"][0], &out["accessories"][1]];
            assert_eq!(
                (&cube["missing"], &floor["missing"]),
                (&json!(true), &json!(false))
            );
            assert_eq!(
                cube["current"]["parent"],
                json!({ "model": "m1", "bone": "頭" })
            );
            assert_eq!(floor["at"]["value"]["position"], json!([-3, 0.02, 0]));
        },
        ..Case::READ
    },
    Case {
        project: None,
        args: r#"{"op":"file.inspect","path":"{dir}/swing600.pmm"}"#,
        check: |out| {
            assert_eq!(
                (&out["kind"], &out["last_frame"]),
                (&json!("pmm"), &json!(599))
            );
            assert_eq!(out["counts"]["models"], 4);
            assert_eq!(out["models"][1]["exists"], true);
        },
        ..Case::READ
    },
];

// ---- scenes that no fixture has -------------------------------------------------------------------

pub fn pmx_text(name: &str, like: &Pmx) -> PmxText {
    let raw = match like.globals[0] {
        0 => name.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        _ => name.as_bytes().to_vec(),
    };
    PmxText {
        raw,
        text: name.into(),
    }
}

/// Saves `chain8.pmx` in `scratch` with other names, and a project with it.
pub fn renamed(scratch: &Scratch, names: &[&str]) -> PathBuf {
    let path = scratch.0.join("chain8.pmx");
    let mut model = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    for (i, name) in names.iter().enumerate() {
        model.bones[i].name = pmx_text(name, &model);
    }
    std::fs::write(&path, model.write().unwrap()).unwrap();
    one_model(scratch)
}

pub fn open(scratch: &Scratch, project: Option<&Path>) -> Session {
    Session::open(project, Access::within([&scratch.0]).unwrap())
}

pub fn read(session: &mut Session, reads: Value) -> Value {
    let answer = session.call(Verb::Read, &json!({ "reads": reads }));
    assert_eq!(answer["ok"], true, "{answer}");
    answer["results"].clone()
}

fn refused(session: &mut Session, reads: Value) -> Vec<Value> {
    let answer = session.call(Verb::Read, &json!({ "reads": reads }));
    assert_eq!(answer["ok"], false, "{answer}");
    answer["errors"].as_array().unwrap().clone()
}

/// Bones of one name, names that a PMM cuts after 19 bytes, and names that would mean
/// something else in a track: what the list gives finds the same bone everywhere.
#[test]
fn every_bone_can_be_named() {
    let scratch = Scratch::new("names", &["chain8.pmx"]);
    let long = ["とても長い名前のボーンひだり", "とても長い名前のボーンみぎ"];
    let names = ["腕", "腕", long[0], long[1], "@physics", "a*b", "#1", ""];
    let project = renamed(&scratch, &names);
    let session = &mut open(&scratch, Some(&project));
    let bones = read(session, json!([{ "op": "bone.list" }]))[0]["bones"].clone();
    let bones = bones.as_array().unwrap();
    for (i, bone) in bones.iter().enumerate() {
        assert_eq!(bone["name"], names[i]);
        let label = bone["track"]
            .as_str()
            .unwrap()
            .strip_prefix("bone:")
            .unwrap();
        let by_name = [2, 3].contains(&i);
        assert_eq!(
            label,
            if by_name {
                names[i].into()
            } else {
                format!("#{i}")
            }
        );
        // The PMM calls the one without a name `Null_00`.
        let other = by_name || i == 7;
        assert_eq!(bone.get("pmm_name").is_some(), other, "{bone}");
        let found = read(
            session,
            json!([{ "op": "pose.get", "source": "edited", "bones": [label] },
                { "op": "track.list", "tracks": [bone["track"]], "empty": true }]),
        );
        assert_eq!(found[0]["poses"][0]["index"], i);
        assert_eq!(found[0]["poses"][0]["bone"], label);
        assert_eq!(found[1]["tracks"][0]["index"], i);
        assert_eq!(found[1]["tracks"][0]["track"], bone["track"]);
    }
    let errors = refused(
        session,
        json!([{ "op": "pose.get", "source": "edited", "bones": ["腕"] },
            { "op": "keys.get", "select": { "tracks": ["bone:腕"] } },
            { "op": "keys.get", "select": { "tracks": ["bone:脚"] } },
            { "op": "pose.get", "source": "edited", "bones": [bones[2]["pmm_name"]] }]),
    );
    let all = |key: &str| Vec::from_iter(errors.iter().map(|e| e[key].clone()));
    assert_eq!(
        all("code"),
        ["AMBIGUOUS", "AMBIGUOUS", "NOT_FOUND", "AMBIGUOUS"]
    );
    assert_eq!(errors[0]["at"], "reads[0].bones[0]");
    assert_eq!(errors[0]["candidates"], json!(["#0", "#1"]));
    assert_eq!(errors[1]["at"], "reads[1].select.tracks[0]");
    assert_eq!(errors[1]["candidates"], json!(["bone:#0", "bone:#1"]));
    assert_eq!(errors[3]["candidates"], json!(["#2", "#3"]));
}

/// A pose that was changed and not registered, next to the one of the keys.
#[test]
fn the_three_poses_are_told_apart() {
    let scratch = Scratch::new("poses", &["chain8.pmx"]);
    let project = one_model(&scratch);
    let mut editor = Editor::open(&project).unwrap();
    let turned = [0.0, 0.0, (0.25f32).sin(), (0.25f32).cos()];
    let pose = |bone, translation, rotation| Command::SetBonePose {
        bone,
        translation,
        rotation,
    };
    let none = [0.0, 0.0, 0.0, 1.0];
    editor.apply(pose(1, [1.0, 2.0, 3.0], none)).unwrap();
    editor.apply(Command::SelectBones(vec![1])).unwrap();
    editor.apply(Command::RegisterBoneKeys).unwrap();
    editor.apply(pose(1, [1.5, 2.0, 3.0], turned)).unwrap();
    editor.save_as(&project).unwrap();

    let session = &mut open(&scratch, Some(&project));
    let bones = json!(["センター", "上半身"]);
    let out = read(
        session,
        json!([
            { "op": "pose.get", "source": "edited", "bones": bones },
            { "op": "pose.get", "source": "keyed", "frame": 0, "bones": bones },
            { "op": "pose.get", "source": "displayed", "bones": bones, "world": true },
            { "op": "bone.list", "only": "edited" },
            { "op": "track.list", "tracks": ["bone:@unregistered"], "empty": true },
        ]),
    );
    let [edited, keyed, shown] = [0, 1, 2].map(|i| &out[i]["poses"]);
    assert_eq!(edited[0]["position"], json!([1.5, 2, 3]));
    assert_eq!(edited[0]["unregistered"], true);
    assert!(edited[1].get("unregistered").is_none());
    assert_eq!(keyed[0]["position"], json!([1, 2, 3]));
    assert_eq!(keyed[0]["rotation_deg"], json!([0, 0, 0]));
    // Nothing but its own value moves this bone, and the next one only follows it.
    let close = |a: &Value, b: &Value| {
        let pairs = a.as_array().unwrap().iter().zip(b.as_array().unwrap());
        pairs.for_each(|(a, b)| {
            assert!(
                (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-4,
                "{a} {b}"
            )
        });
    };
    close(&shown[0]["position"], &edited[0]["position"]);
    close(&shown[0]["rotation_quat"], &edited[0]["rotation_quat"]);
    close(&shown[0]["rotation_deg"], &json!([0, 0, -28.64789]));
    close(&shown[1]["rotation_quat"], &json!(none));
    // One up from (1.5, 3, 3), turned by half a radian about Z.
    let up = [1.5 - 0.5f64.sin(), 3.0 + 0.5f64.cos(), 3.0];
    close(&shown[1]["world_position"], &json!(up));
    assert_eq!(out[3]["bones"][0]["name"], "センター");
    assert_eq!(
        (&out[3]["total"], &out[4]["tracks"][0]["index"]),
        (&json!(1), &json!(1))
    );
}

/// The pages of `look` together: how many times each item of the lists at `lists` comes.
fn all_pages(session: &mut Session, look: Value, lists: &[&str]) -> Vec<Vec<String>> {
    let mut look = look;
    let mut seen = vec![Vec::new(); lists.len()];
    loop {
        let page = read(session, json!([look]))[0].clone();
        for (list, seen) in lists.iter().zip(&mut seen) {
            let items = page.pointer(list).unwrap().as_array().unwrap().iter();
            seen.extend(items.map(Value::to_string));
        }
        match page.get("next") {
            Some(next) => look["cursor"] = next.clone(),
            None => return seen,
        }
    }
}

/// 600 bones with 100 keys each: no answer is longer than 40,000 characters, and the pages
/// together have every key once.
#[test]
fn a_large_scene_comes_in_pages() {
    let scratch = Scratch::new("large", &["chain8.pmx"]);
    let project = large(&scratch);
    let session = &mut open(&scratch, Some(&project));
    let all = json!({ "tracks": ["bone:*"], "from": 0 });
    let reads = [
        json!([{ "op": "project.get" }]),
        json!([{ "op": "bone.list", "detail": true, "limit": 500 }]),
        json!([{ "op": "pose.get", "source": "displayed", "bones": "all", "world": true, "limit": 500 }]),
        json!([{ "op": "pose.get", "source": "edited", "bones": "all", "limit": 500 }]),
        json!([{ "op": "track.list", "limit": 1000 }]),
        json!([{ "op": "selection.get", "limit": 1000 }]),
        json!([{ "op": "model.get", "limit": 500,
            "include": ["ik", "outside_parents", "groups", "toons", "english"] }]),
        json!([{ "op": "file.inspect", "path": scratch.0.join("chain8.pmx"), "names": true,
            "comment": true, "limit": 500 }]),
        json!([{ "op": "keys.get", "select": all, "curves": "all", "limit": 1000 }]),
        json!([{ "op": "keys.get", "select": all, "limit": 1000 },
            { "op": "bone.list" }, { "op": "track.list" }]),
        json!([{ "op": "keys.get", "select": { "tracks": ["bone:*"], "frames": [0] }, "limit": 1000 }]),
    ];
    for reads in reads {
        let answer = session.call(Verb::Read, &json!({ "reads": reads }));
        let length = answer.to_string().chars().count();
        println!("{length:6} characters: {reads}");
        assert!(length <= 40_000, "{length} characters: {reads}");
        assert_eq!(answer["ok"], true, "{reads}");
    }
    let mut read_all = json!({ "op": "keys.get", "limit": 1000, "curves": "none",
        "select": { "tracks": ["bone:骨00*", "bone:骨001"] } });
    let mut seen = Vec::new();
    loop {
        let page = read(session, json!([read_all]))[0].clone();
        assert_eq!(page["matched"], 1000);
        for track in page["tracks"].as_array().unwrap() {
            for key in track["keys"].as_array().unwrap() {
                seen.push((track["track"].to_string(), key["frame"].as_i64().unwrap()));
            }
        }
        match page.get("next") {
            Some(next) => read_all["cursor"] = next.clone(),
            None => break,
        }
    }
    assert_eq!(seen.len(), 1000);
    assert!(seen.is_sorted());
    seen.dedup();
    assert_eq!(seen.len(), 1000);
    // The place belongs to that question.
    read_all["cursor"] = json!("0123456789abcdef.5");
    assert_eq!(
        refused(session, json!([read_all]))[0]["code"],
        "STALE_CURSOR"
    );
    assert!(seen[0].0.contains("骨000"));
}

fn large(scratch: &Scratch) -> PathBuf {
    let path = scratch.0.join("chain8.pmx");
    let mut model = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    let last = model.bones[7].clone();
    for i in 0..600 {
        let name = pmx_text(&format!("骨{i:03}"), &model);
        let name_en = pmx_text(&format!("Bone_{i:03}_LeftFinger"), &model);
        match model.bones.get_mut(i) {
            Some(bone) => (bone.name, bone.name_en) = (name, name_en),
            None => model.bones.push(mds_formats::pmx::Bone {
                name,
                name_en,
                parent: 0,
                ..last.clone()
            }),
        }
    }
    model.comment = pmx_text(&"Line\r\n".repeat(7000), &model);
    model.comment_en = model.comment.clone();
    // An index of 600 needs two bytes.
    model.globals[5] = 2;
    std::fs::write(&path, model.write().unwrap()).unwrap();
    let project = one_model(scratch);
    let mut editor = Editor::open(&project).unwrap();
    let key = |bone: usize, n: u32| {
        let mut raw = [0; 15];
        let name = encoding_rs::SHIFT_JIS
            .encode(&format!("骨{bone:03}"))
            .0
            .into_owned();
        raw[..name.len()].copy_from_slice(&name);
        let turn = (n as f32 * 0.37 + bone as f32).sin() * 0.3;
        BoneKey {
            name: FixedSjis {
                raw,
                text: format!("骨{bone:03}"),
            },
            frame: n * 3,
            position: [turn, 1.234_567, -turn],
            rotation: [turn.sin(), 0.0, 0.0, turn.cos()],
            interpolation: [33; 64],
        }
    };
    let mut motion = Vmd::read(&std::fs::read(scratch_motion()).unwrap()).unwrap();
    motion.morphs.clear();
    motion.bones = (0..600)
        .flat_map(|b| (0..100).map(move |n| (b, n)))
        .map(|(b, n)| key(b, n))
        .collect();
    editor
        .apply(Command::LoadMotion(motion.write().unwrap()))
        .unwrap();
    editor.save_as(&project).unwrap();
    project
}

/// A path as a PMM stores it. `text` is ASCII.
pub fn fixed(text: &str) -> FixedSjis<256> {
    let mut raw = [0; 256];
    raw[..text.len()].copy_from_slice(text.as_bytes());
    FixedSjis {
        raw,
        text: text.into(),
    }
}

fn scratch_motion() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/swing600.vmd")
}

/// A reading after others gets the place they left, and a page of it goes on elsewhere. Only
/// when nothing is left, or when one item is too long, is there no answer.
#[test]
fn a_later_reading_uses_the_place_that_is_left() {
    let scratch = Scratch::new("room", &["chain8.pmx"]);
    let project = large(&scratch);
    let session = &mut open(&scratch, Some(&project));
    let keys = json!({ "tracks": ["bone:*"] });
    let long = [
        json!({ "op": "bone.list", "limit": 500 }),
        json!({ "op": "bone.list", "limit": 500, "detail": true }),
        json!({ "op": "keys.get", "select": keys, "limit": 1000 }),
        json!({ "op": "keys.get", "select": keys, "limit": 1000, "curves": "all" }),
        json!({ "op": "pose.get", "source": "edited", "bones": "all", "limit": 500 }),
        json!({ "op": "pose.get", "source": "displayed", "bones": "all", "limit": 500 }),
        json!({ "op": "track.list", "limit": 1000 }),
        json!({ "op": "selection.get", "limit": 1000 }),
        json!({ "op": "model.get", "include": ["english"], "limit": 500 }),
    ];
    for (i, second) in long.iter().enumerate() {
        let mut firsts = vec![
            json!({ "op": "project.get" }),
            json!({ "op": "bone.list", "limit": 7 * i + 1 }),
        ];
        // The comment of the model is too long for what these keys leave.
        firsts.extend((second["op"] != "model.get").then(|| long[2].clone()));
        for first in firsts {
            let out = read(session, json!([first, second]));
            assert!(out[1]["next"].is_string(), "{first} {second}");
            let length = out.to_string().chars().count();
            assert!(length <= 40_000, "{length}: {first} {second}");
            // The rest of the list follows from there.
            let mut rest = second.clone();
            rest["cursor"] = out[1]["next"].clone();
            read(session, json!([rest]));
        }
    }
    let mut full = vec![long[2].clone()];
    full.resize(40, json!({ "op": "track.list" }));
    let error = &refused(session, json!(full))[0];
    assert_eq!(error["code"], "LIMIT");
    assert!(error["message"].as_str().unwrap().contains("別の read"));

    let path = scratch.0.join("chain8.pmx");
    let mut model = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    model.bones[3].name = pmx_text(&"長".repeat(45_000), &model);
    std::fs::write(&path, model.write().unwrap()).unwrap();
    let session = &mut open(&scratch, Some(&project));
    let look = json!([{ "op": "bone.list", "names": ["#3"] }]);
    let error = &refused(session, look)[0];
    assert_eq!(
        (&error["code"], &error["at"]),
        (&json!("LIMIT"), &json!("reads[0]"))
    );
    read(session, json!([{ "op": "bone.list", "limit": 3 }]));
}

/// The English names and the frames of a large model come in pages, and the comment, cut like
/// that of a file, once.
#[test]
fn the_english_names_come_in_pages() {
    let scratch = Scratch::new("english", &["chain8.pmx"]);
    let project = large(&scratch);
    let session = &mut open(&scratch, Some(&project));
    let look = json!({ "op": "model.get", "include": ["english", "groups"], "limit": 500 });
    let first = read(session, json!([look]))[0].clone();
    let comment = first["english"]["comment"].as_str().unwrap();
    assert_eq!(comment.chars().count(), 8000);
    assert!(comment.starts_with("Line\nLine\n"), "{:?}", &comment[..20]);
    assert_eq!(first["warnings"][0]["code"], "TRUNCATED");
    assert_eq!(first["warnings"][0]["at"], "english.comment");
    let lists = ["/english/bones", "/english/groups", "/groups"];
    for limit in [500, 7] {
        let mut look = look.clone();
        look["limit"] = json!(limit);
        let [bones, english, groups] = &all_pages(session, look, &lists)[..] else {
            unreachable!()
        };
        let expected = (0..600).map(
            |i| json!({ "bone": format!("骨{i:03}"), "name": format!("Bone_{i:03}_LeftFinger") }),
        );
        assert_eq!(*bones, expected.map(|v| v.to_string()).collect::<Vec<_>>());
        assert_eq!(english.len(), groups.len());
        assert!(!groups.is_empty());
    }
    let mut look = look;
    look["cursor"] = first["next"].clone();
    let second = read(session, json!([look]))[0].clone();
    assert!(second["english"].get("comment").is_none() && second.get("warnings").is_none());
    assert_eq!(second["english"]["name"], first["english"]["name"]);
}

/// `Document::startup` keeps a black light beside a white track, which a model would show.
#[test]
fn a_new_scene_is_lit() {
    let scratch = Scratch::new("new", &[]);
    let look = json!([{ "op": "scene.get", "parts": ["light"] }, { "op": "project.get" }]);
    let out = read(&mut open(&scratch, None), look);
    let light = &out[0]["light"];
    assert_eq!(light["current"]["color"], json!([0.602, 0.602, 0.602]));
    assert_eq!(light["unregistered"], false);
    assert_eq!(
        (&out[1]["path"], &out[1]["unsaved"]),
        (&Value::Null, &json!(false))
    );
}

/// Everything that is wrong comes at once, with where it is and what would be right, and then
/// nothing runs.
#[test]
fn the_faults_of_all_readings_come_together() {
    let scratch = Scratch::new("faults", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let session = &mut open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    let errors = refused(
        session,
        json!([
            { "op": "pose.get", "source": "keyed", "model": "m1" },
            { "op": "pose.get", "source": "edited", "world": true },
            { "op": "pose.see" },
            { "op": "physics.get", "model": "m1" },
            { "op": "keys.get", "select": { "tracks": ["bone:@hair"], "from": 9, "to": 3 } },
            { "op": "bone.list", "limit": 0, "name": ["右*"] },
        ]),
    );
    let at: Vec<_> = errors.iter().map(|e| e["at"].as_str().unwrap()).collect();
    for place in [
        "reads[0].frame",
        "reads[1]",
        "reads[2].op",
        "reads[3]",
        "reads[4].select.tracks[0]",
        "reads[5].limit",
        "reads[5].name",
    ] {
        assert!(at.contains(&place), "{place}: {errors:#?}");
    }
    let unknown = errors.iter().find(|e| e["at"] == "reads[2].op").unwrap();
    assert_eq!(unknown["candidates"], json!(["pose.get"]));

    let errors = refused(
        session,
        json!([{ "op": "keys.get", "select": { "tracks": ["bone:*"] } },
            { "op": "keys.get", "model": "m1", "select": { "tracks": ["light"] } },
            { "op": "keys.get", "model": "m9", "select": { "tracks": ["bone:*"] } },
            { "op": "bone.list", "model": "chain8" },
            { "op": "keys.get", "model": "m1", "select": [{ "tracks": ["bone:脚*"] }] }]),
    );
    let all: Vec<_> = errors
        .iter()
        .map(|e| (e["code"].clone(), e["at"].clone()))
        .collect();
    let expected = [
        ("AMBIGUOUS", "reads[0].model"),
        ("BAD_ARGS", "reads[1].model"),
        ("NOT_FOUND", "reads[2].model"),
        ("AMBIGUOUS", "reads[3].model"),
        ("NOT_FOUND", "reads[4].select[0].tracks[0]"),
    ];
    assert_eq!(all, expected.map(|(code, at)| (json!(code), json!(at))));
    assert_eq!(errors[3]["candidates"], json!(["m1", "m3", "m4"]));
}

/// The parts of a selection together, the filters, and what a person marked.
#[test]
fn keys_are_selected_once() {
    let scratch = Scratch::new("select", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let session = &mut open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    let out = read(
        session,
        json!([
            { "op": "keys.get", "model": "m1", "select": [
                { "tracks": ["bone:センター", "light"], "from": 100, "to": 200 },
                { "tracks": ["bone:セン*"], "frames": [200, 599, 7] }] },
            { "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:*"], "physics": false } },
            { "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:髪2"], "from": 599 }, "quat": true },
            { "op": "keys.get", "select": "selected", "limit": 1 },
            { "op": "keys.get", "model": "m2", "select": "selected", "limit": 1 },
            { "op": "keys.get", "select": { "tracks": ["light", "shadow", "gravity", "camera"] } },
            { "op": "keys.get", "model": "m1", "select": { "tracks": ["display"], "from": 1 } },
        ]),
    );
    let frames = |track: &Value| -> Vec<i64> {
        let keys = track["keys"].as_array().unwrap().iter();
        keys.map(|k| k["frame"].as_i64().unwrap()).collect()
    };
    assert_eq!(frames(&out[0]["tracks"][0]), [100, 200, 599]);
    assert_eq!(out[0]["matched"], 3);
    assert_eq!(out[1]["matched"], 1);
    assert_eq!(out[1]["tracks"][0]["track"], "bone:髪2");
    assert_eq!(out[1]["tracks"][0]["keys"][0]["physics"], false);
    let key = &out[2]["tracks"][0]["keys"][0];
    assert!(key.get("rotation_deg").is_none() && key["rotation_quat"].is_array());
    assert_eq!(
        (&out[3]["matched"], &out[4]["matched"]),
        (&json!(74), &json!(19))
    );
    let kinds = out[5]["tracks"].as_array().unwrap().iter();
    let kinds: Vec<_> = kinds.map(|t| t["track"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["light", "shadow", "gravity", "camera"]);
    let gravity = json!({ "frame": 0, "acceleration": 9.8, "direction": [0, -1, 0], "noise": 10,
        "noise_enabled": true });
    assert_eq!(out[5]["tracks"][2]["keys"][0], gravity);
    assert_eq!(out[6]["matched"], 3);
    assert_eq!(out[6]["tracks"][0]["keys"][0]["ik"][0]["bone"], "髪ＩＫ");
}

/// A candidate can be sent as it is, and a track that only one of several models has is found.
#[test]
fn a_track_is_looked_for_in_every_model() {
    let files = [
        "golden2/accessory.pmm",
        "golden2/floor.x",
        "chain8*",
        "morph4.pmx",
    ];
    let scratch = Scratch::new("tracks", &files);
    let session = &mut open(&scratch, Some(&scratch.0.join("accessory.pmm")));
    let look = |op: &str, track: &Value| match op {
        "keys.get" => json!([{ "op": op, "select": { "tracks": [track] } }]),
        _ => json!([{ "op": op, "tracks": [track], "empty": true }]),
    };
    for op in ["keys.get", "track.list"] {
        let error = refused(session, look(op, &json!("accessory:x")))[0].clone();
        assert_eq!(error["code"], "NOT_FOUND");
        assert_eq!(error["candidates"], json!(["accessory:a1", "accessory:a2"]));
        for candidate in error["candidates"].as_array().unwrap() {
            let out = read(session, look(op, candidate));
            assert_eq!(out[0]["tracks"][0]["track"], *candidate);
        }
    }

    let scratch = Scratch::new("several", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let session = &mut open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    let mut models = |track: &str| -> Vec<Value> {
        let out = read(session, look("track.list", &json!(track)));
        let tracks = out[0]["tracks"].as_array().unwrap().iter();
        tracks.map(|t| t["model"].clone()).collect()
    };
    assert_eq!(models("morph:まばたき"), ["m2"]);
    assert_eq!(models("bone:髪2"), ["m1", "m3", "m4"]);
    assert_eq!(models("bone:センター"), ["m1", "m2", "m3", "m4"]);
    let error = refused(session, look("track.list", &json!("morph:まばた")))[0].clone();
    assert_eq!(error["code"], "NOT_FOUND");
    assert_eq!(error["at"], "reads[0].tracks[0]");
    assert_eq!(error["candidates"], json!(["morph:まばたき"]));
}

/// A scene that cannot be opened: every reading says why, and what a caller needs to go on
/// still works.
#[test]
fn a_project_that_does_not_open_says_what_is_missing() {
    let scratch = Scratch::new("missing", &["swing600.pmm", "chain8.pmd"]);
    let project = scratch.0.join("swing600.pmm");
    let session = &mut open(&scratch, Some(&project));
    for _ in 0..2 {
        let error = &refused(session, json!([{ "op": "project.get" }]))[0];
        assert_eq!(error["code"], "FILE");
        let detail = error["detail"].as_str().unwrap();
        assert!(
            detail.contains("morph4.pmx") && !detail.contains("chain8.pmd"),
            "{detail}"
        );
    }
    assert_eq!(session.call(Verb::Help, &json!({}))["ok"], true);
    let look = json!([{ "op": "file.inspect", "path": project }]);
    let out = read(&mut open(&scratch, None), look);
    let models = out[0]["models"].as_array().unwrap().iter();
    let there: Vec<_> = models.map(|m| m["exists"].as_bool().unwrap()).collect();
    assert_eq!(there, [false, false, false, true]);

    let elsewhere = Scratch::new("elsewhere", &["swing600.pmm"]);
    let outside = elsewhere.0.join("swing600.pmm");
    let error = &refused(
        &mut open(&scratch, Some(&outside)),
        json!([{ "op": "project.get" }]),
    )[0];
    assert_eq!(error["code"], "PATH_DENIED");
    let absent = scratch.0.join("no.pmm");
    let error = &refused(
        &mut open(&scratch, Some(&absent)),
        json!([{ "op": "project.get" }]),
    )[0];
    assert_eq!(error["code"], "FILE");
}

/// A model outside the folders that may be read is another matter than one that is gone: a
/// person can allow it.
#[test]
fn a_model_outside_the_folders_is_denied() {
    let models = Scratch::new("models", &["chain8.pmx"]);
    let scratch = Scratch::new("denied", &[]);
    let project = scratch.0.join("one.pmm");
    std::fs::copy(one_model(&models), &project).unwrap();
    let mut scene = Pmm::read(&std::fs::read(&project).unwrap()).unwrap();
    let model = models.0.join("chain8.pmx");
    scene.models[0].path = fixed(model.to_str().unwrap());
    std::fs::write(&project, scene.write().unwrap()).unwrap();
    let look = json!([{ "op": "project.get" }]);
    let error = &refused(&mut open(&scratch, Some(&project)), look.clone())[0];
    assert_eq!(
        (&error["code"], &error["retry"]),
        (&json!("PATH_DENIED"), &json!("ask_human"))
    );
    assert_eq!(error["detail"], model.to_str().unwrap());
    assert!(error["message"].as_str().unwrap().contains("--read-root"));
    // As the message says.
    let both = Access::within([&scratch.0, &models.0]).unwrap();
    let out = read(&mut Session::open(Some(&project), both), look.clone());
    assert_eq!(out[0]["models"][0]["missing"], false);
    // Whether a file is there is not told, and inside the folder it is only gone.
    std::fs::remove_file(&model).unwrap();
    let error = &refused(&mut open(&scratch, Some(&project)), look.clone())[0];
    assert_eq!(error["code"], "PATH_DENIED");
    scene.models[0].path = fixed("C:\\mmd\\chain8.pmx");
    std::fs::write(&project, scene.write().unwrap()).unwrap();
    if cfg!(not(windows)) {
        let error = &refused(&mut open(&scratch, Some(&project)), look)[0];
        assert_eq!(error["code"], "FILE");
    }
}

/// A PMM 0001 cannot be read without its models. The answer still tells one that a person can
/// allow from one that is gone.
#[test]
fn a_model_of_an_old_project_is_denied_too() {
    let models = Scratch::new("old-models", &["pmm1/rig3.pmd", "pmm1/chain8.pmd"]);
    let scratch = Scratch::new("old", &["pmm1/v1_multi.pmm"]);
    let project = scratch.0.join("v1_multi.pmm");
    let look = json!([{ "op": "project.get" }]);
    let error = &refused(&mut open(&scratch, Some(&project)), look.clone())[0];
    assert_eq!(
        (&error["code"], &error["detail"]),
        (&json!("FILE"), &json!("rig3.pmd"))
    );
    assert!(error["message"].as_str().unwrap().contains("file.inspect"));

    let folder = models.0.file_name().unwrap().to_str().unwrap();
    let mut data = std::fs::read(&project).unwrap();
    for name in ["rig3.pmd", "chain8.pmd"] {
        let stored = format!("..\\{folder}\\{name}");
        let places = data.windows(name.len()).enumerate();
        let places = places.filter(|(_, part)| *part == name.as_bytes());
        for i in places.map(|(i, _)| i).collect::<Vec<_>>() {
            data[i..i + stored.len()].copy_from_slice(stored.as_bytes());
        }
    }
    std::fs::write(&project, data).unwrap();
    let error = &refused(&mut open(&scratch, Some(&project)), look.clone())[0];
    assert_eq!(
        (&error["code"], &error["retry"]),
        (&json!("PATH_DENIED"), &json!("ask_human"))
    );
    assert_eq!(error["detail"], models.0.join("rig3.pmd").to_str().unwrap());
    let both = || Access::within([&scratch.0, &models.0]).unwrap();
    let out = read(&mut Session::open(Some(&project), both()), look.clone());
    assert_eq!(out[0]["models"].as_array().unwrap().len(), 3);
    // One that is there and is no model is neither.
    std::fs::write(models.0.join("rig3.pmd"), "text").unwrap();
    let error = &refused(&mut Session::open(Some(&project), both()), look)[0];
    assert_eq!(error["code"], "UNSUPPORTED_FILE");
}

/// A person is asked for the files beside the project, not for the same names beside the program.
#[test]
fn a_model_above_the_project_is_asked_for_once() {
    let models = Scratch::new("above", &["chain8.pmx"]);
    let scratch = Scratch::new("below", &[]);
    let project = scratch.0.join("one.pmm");
    let mut scene = Pmm::read(&std::fs::read(one_model(&models)).unwrap()).unwrap();
    let folder = models.0.file_name().unwrap().to_str().unwrap();
    scene.models[0].path = fixed(&format!("..\\{folder}\\chain8.pmx"));
    std::fs::write(&project, scene.write().unwrap()).unwrap();
    let look = json!([{ "op": "project.get" }]);
    let error = &refused(&mut open(&scratch, Some(&project)), look.clone())[0];
    assert_eq!(error["code"], "PATH_DENIED");
    let model = models.0.join("chain8.pmx");
    assert_eq!(error["detail"], model.to_str().unwrap());
    let both = Access::within([&scratch.0, &models.0]).unwrap();
    let out = read(&mut Session::open(Some(&project), both), look);
    assert_eq!(out[0]["models"][0]["missing"], false);
}

/// `--read-root` holds for a path that the caller names, however it leads outside.
#[test]
fn a_file_outside_the_folders_is_denied() {
    let secret = Scratch::new("outside", &["golden2/background.png", "chain8.pmx"]);
    let files = ["swing600.pmm", "chain8*", "morph4.pmx"];
    let scratch = Scratch::new("inside", &files);
    let beside = secret.0.file_name().unwrap().to_str().unwrap();
    let paths = [
        secret.0.join("chain8.pmx"),
        secret.0.join("background.png"),
        secret.0.join("none.png"),
        scratch.0.join("..").join(beside).join("chain8.pmx"),
    ];
    let links: &[&str] = match () {
        #[cfg(unix)]
        () => {
            let link = |to: &Path, name: &str| {
                std::os::unix::fs::symlink(to, scratch.0.join(name)).unwrap();
            };
            link(&secret.0.join("chain8.pmx"), "link.pmx");
            link(&secret.0, "folder");
            &["link.pmx", "folder/chain8.pmx"]
        }
        #[cfg(not(unix))]
        () => &[],
    };
    let links = links.iter().map(|name| scratch.0.join(name));
    let session = &mut open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    for path in paths.into_iter().chain(links) {
        let look = json!([{ "op": "file.inspect", "path": path, "names": true }]);
        let errors = refused(session, look);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0]["code"], "PATH_DENIED", "{path:?}");
        assert_eq!(errors[0]["retry"], "ask_human");
        assert_eq!(errors[0]["at"], "reads[0].path");
        // The refusal belongs to that reading.
        let out = read(session, json!([{ "op": "morph.list", "model": "m2" }]));
        assert!(out[0].get("blocked").is_none(), "{}", out[0]);
    }
    let inside = json!([{ "op": "file.inspect", "path": scratch.0.join("chain8.pmx") }]);
    assert_eq!(read(session, inside)[0]["kind"], "pmx");
}

/// A model with its textures in shared folders: the summary stays short and names a file of
/// each folder.
#[test]
fn many_files_outside_are_counted() {
    let scratch = Scratch::new("shared", &["chain8.pmx"]);
    let path = scratch.0.join("chain8.pmx");
    let mut model = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    let material = model.materials[0].clone();
    for i in 0..60 {
        let folder = ["skin", "skin", "cloth", "hair"][i % 4];
        let name = format!("..\\mds-none\\{folder}\\texture_{i:02}.png");
        model.textures.push(pmx_text(&name, &model));
        model.materials.push(mds_formats::pmx::Material {
            texture: model.textures.len() as i32 - 1,
            face_vertex_count: 0,
            ..material.clone()
        });
    }
    std::fs::write(&path, model.write().unwrap()).unwrap();
    let project = one_model(&scratch);
    let session = &mut open(&scratch, Some(&project));
    let out = read(
        session,
        json!([{ "op": "project.get" }, { "op": "camera.get" }]),
    );
    let length = out[0].to_string().chars().count();
    assert!(length <= 2_000, "{length} characters: {}", out[0]);
    let blocked = out[0]["blocked"].as_array().unwrap();
    assert!((3..=10).contains(&blocked.len()), "{blocked:?}");
    let folders = blocked[..3].iter().map(|file| {
        let file = Path::new(file.as_str().unwrap());
        file.parent().unwrap().file_name().unwrap()
    });
    assert_eq!(folders.collect::<Vec<_>>(), ["cloth", "hair", "skin"]);
    let warning = &out[0]["warnings"][0];
    assert_eq!(
        (&warning["code"], &warning["at"]),
        (&json!("TRUNCATED"), &json!("blocked"))
    );
    assert!(
        warning["message"].as_str().unwrap().contains(" 60 件"),
        "{warning}"
    );
    assert!(out[1].get("blocked").is_none());
}

/// Names that are no UTF-8, as archives from Japanese Windows leave them on Unix.
/// APFS takes no such name.
#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn a_folder_with_a_name_of_shift_jis_is_read() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStrExt;
    let files = [
        "golden2/accessory.pmm",
        "golden2/background*",
        "golden2/floor.x",
        "script/inputs/tone.wav",
        "swing600.pmm",
        "chain8*",
        "morph4.pmx",
    ];
    let scratch = Scratch::new("sjis", &files);
    let folder = scratch
        .0
        .join(std::ffi::OsStr::from_bytes(b"\x83\x7e\x83N"));
    std::fs::create_dir(&folder).unwrap();
    for file in std::fs::read_dir(&scratch.0).unwrap() {
        let file = file.unwrap();
        if file.path().is_file() {
            std::fs::rename(file.path(), folder.join(file.file_name())).unwrap();
        }
    }
    for (name, looks) in [
        (
            "swing600.pmm",
            json!([{ "op": "project.get" }, { "op": "model.get", "model": "m2" }]),
        ),
        ("accessory.pmm", json!([{ "op": "accessory.list" }])),
        ("background.pmm", json!([{ "op": "scene.get" }])),
    ] {
        let out = read(&mut open(&scratch, Some(&folder.join(name))), looks);
        assert!(out.to_string().contains("\u{fffd}~\u{fffd}N/"), "{out}");
    }
    let gone = refused(
        &mut open(&scratch, Some(&folder.join("no.pmm"))),
        json!([{ "op": "app.info" }]),
    );
    assert_eq!(gone[0]["code"], "FILE");
    std::fs::remove_file(folder.join("morph4.pmx")).unwrap();
    let project = folder.join("swing600.pmm");
    let missing = refused(
        &mut open(&scratch, Some(&project)),
        json!([{ "op": "app.info" }]),
    );
    assert_eq!(missing[0]["code"], "FILE");

    // From the folder itself, and with its name as an argument.
    let project = folder.join("accessory.pmm");
    let call = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": { "name": "mmd_read", "arguments": {} } });
    let here = ["--project", "accessory.pmm"].map(OsString::from).to_vec();
    let there = vec![
        "--project".into(),
        project.into(),
        "--read-root".into(),
        folder.clone().into(),
    ];
    for place in [here, there] {
        let with = |mode: &str| {
            let args = ["--agent".into(), mode.into()].into_iter();
            args.chain(place.clone()).collect::<Vec<OsString>>()
        };
        let (cli, code) = program_in(&folder, &with("read"), "");
        assert_eq!((cli[0]["ok"] == true, code), (true, 0), "{cli:?}");
        let (mcp, _) = program_in(&folder, &with("mcp"), &format!("{call}\n"));
        let text = mcp[0]["result"]["content"][0]["text"].as_str().unwrap();
        let answer: Value = serde_json::from_str(text).unwrap();
        assert_eq!(
            answer["results"][0]["models"],
            cli[0]["results"][0]["models"]
        );
    }
}

/// A scene that names a bone of a model that is not there does not open, and the session goes on.
/// That a panic is an answer as well is in the tests of `Session`.
#[test]
fn a_scene_with_a_lost_parent_is_an_answer() {
    let files = [
        "script4/expected/outsideparent/attached.pmm",
        "chain8*",
        "script3/inputs/lips.pmd",
    ];
    let scratch = Scratch::new("panic", &files);
    let project = scratch.0.join("attached.pmm");
    let mut scene = Pmm::read(&std::fs::read(&project).unwrap()).unwrap();
    let links = scene.models.iter_mut().flat_map(|m| {
        let keys = m.display_keys.heads_mut().iter_mut();
        keys.flat_map(|k| &mut k.selectors)
    });
    links.for_each(|link| {
        if link[0] >= 0 {
            link[0] = 77;
        }
    });
    let links = scene.models.iter_mut().flat_map(|m| &mut m.selector_pose);
    links.for_each(|link| {
        if link[2] >= 0 {
            link[2] = 77;
        }
    });
    std::fs::write(&project, scene.write().unwrap()).unwrap();
    let session = &mut open(&scratch, Some(&project));
    for _ in 0..2 {
        let error = &refused(session, json!([{ "op": "project.get" }]))[0];
        assert_eq!(
            (&error["code"], &error["retry"]),
            (&json!("UNSUPPORTED_FILE"), &json!("fix_args"))
        );
        // The start of the path: that of a temporary folder of macOS is too long for the whole.
        let got = error["got"].as_str().unwrap().trim_end_matches('…');
        assert!(got.len() > 20, "{error}");
        assert!(json!(project).to_string().starts_with(got), "{error}");
        assert!(
            error["detail"].as_str().unwrap().contains("slot 77"),
            "{error}"
        );
    }
    assert_eq!(session.call(Verb::Help, &json!({}))["ok"], true);
}

/// A word that is everywhere: the first operations in full, and of the others what they do.
#[test]
fn help_is_not_longer_than_an_answer() {
    let session = &mut open(&Scratch::new("help", &[]), None);
    let all: Vec<_> = mds_app::agent::ops().map(|op| op.name).collect();
    let found = session.call(Verb::Help, &json!({ "search": "CURVES" }));
    let names = |v: &Value| -> Vec<String> {
        let ops = v["ops"].as_array().unwrap().iter();
        ops.map(|op| op["op"].as_str().unwrap().into()).collect()
    };
    assert_eq!(names(&found), ["keys.get"]);
    assert!(found["ops"][0]["usage"].is_string() && found.get("warnings").is_none());
    assert!(found["types"]["KeyValue"].is_string());
    let found = session.call(Verb::Help, &json!({ "search": "a" }));
    assert_eq!(names(&found), all);
    for params in [json!({}), json!({ "search": "a" }), json!({ "ops": all })] {
        let answer = session.call(Verb::Help, &params);
        let length = answer.to_string().chars().count();
        println!("{length:6} characters: help {params}");
        assert!(length <= 40_000, "{length} characters: help {params}");
    }
}

/// What the project may not read is named in `blocked`.
#[test]
fn what_the_project_may_not_read_is_named() {
    let scratch = Scratch::new(
        "blocked",
        &["golden2/background.pmm", "chain8*", "morph4.pmx"],
    );
    let secret = Scratch::new("secret", &["golden2/background.png"]);
    let project = scratch.0.join("background.pmm");
    let picture = secret.0.join("background.png");
    let mut scene = Pmm::read(&std::fs::read(&project).unwrap()).unwrap();
    scene.picture.path = fixed(picture.to_str().unwrap());
    std::fs::write(&project, scene.write().unwrap()).unwrap();
    let session = &mut open(&scratch, Some(&project));
    let out = read(
        session,
        json!([{ "op": "project.get" }, { "op": "scene.get", "parts": ["background"] }]),
    );
    assert!(
        out[0]["blocked"].to_string().contains("background.png"),
        "{}",
        out[0]
    );
    assert_eq!(out[1]["background"]["picture"]["missing"], true);
    assert_eq!(out[1]["background"]["picture"]["size"], Value::Null);
}

/// The kinds of files that nothing else in the application reads.
#[test]
fn files_are_known_by_their_contents() {
    let files = [
        "chain8.pmd",
        "swing600.vmd",
        "pose.vpd",
        "pmm1/v1_multi.pmm",
        "pmm1/rig3.pmd",
        "script/inputs/tone.wav",
        "media/wav/pcm24_mono_8000.wav",
        "golden2/background.png",
    ];
    let scratch = Scratch::new("kinds", &files);
    let write = |name: &str, data: &[u8]| std::fs::write(scratch.0.join(name), data).unwrap();
    let vrm = json!({ "asset": { "version": "2.0" }, "accessors": [{ "max": [2.5] }],
        "animations": [{ "name": "walk", "samplers": [{ "input": 0 }] }],
        "extensions": { "VRMC_vrm": { "meta": { "name": "桜" } } } });
    let text = vrm.to_string();
    let mut glb = b"glTF\x02\0\0\0".to_vec();
    glb.extend((20 + text.len() as u32).to_le_bytes());
    glb.extend((text.len() as u32).to_le_bytes());
    glb.extend(b"JSON");
    glb.extend(text.bytes());
    write("walk.vrm", &glb);
    write("plain.gltf", br#"{"asset":{"version":"2.0"}}"#);
    write("walk.bvh", b"HIERARCHY\nROOT Hips");
    write(
        "motion.txt",
        &std::fs::read(scratch.0.join("swing600.vmd")).unwrap(),
    );
    write("nothing.bin", b"nothing");
    let session = &mut open(&scratch, None);
    let mut look = |name: &str| {
        let path = scratch.0.join(name);
        let out = read(
            session,
            json!([{ "op": "file.inspect", "path": path, "names": true }]),
        );
        out[0].clone()
    };
    for (name, kind) in [
        ("chain8.pmd", "pmd"),
        ("swing600.vmd", "vmd"),
        ("pose.vpd", "vpd"),
        ("v1_multi.pmm", "pmm"),
        ("tone.wav", "wav"),
        ("background.png", "picture"),
        ("walk.vrm", "vrm"),
        ("plain.gltf", "gltf"),
        ("walk.bvh", "bvh"),
        ("nothing.bin", "unknown"),
    ] {
        let out = look(name);
        assert_eq!(out["kind"], kind, "{name}");
        assert!(out.get("warnings").is_none(), "{out}");
    }
    assert_eq!(look("motion.txt")["warnings"][0]["code"], "WRONG_EXTENSION");
    assert_eq!(
        look("walk.vrm")["clips"],
        json!([{ "clip": 0, "name": "walk", "frames": 75 }])
    );
    assert_eq!(look("walk.vrm")["name"], "桜");
    assert_eq!(look("swing600.vmd")["content"], "model");
    assert_eq!(look("swing600.vmd")["names"]["morphs"][0], "まばたき");
    assert_eq!(look("tone.wav")["wave"]["usable"], true);
    assert_eq!(look("pcm24_mono_8000.wav")["wave"]["bits"], 24);
    assert_eq!(look("v1_multi.pmm")["models"][1]["exists"], true);
    // An old project ends for a reader where a model is missing.
    std::fs::remove_file(scratch.0.join("rig3.pmd")).unwrap();
    let out = look("v1_multi.pmm");
    assert_eq!(out["warnings"][0]["code"], "MISSING_MODEL");
    let models = out["models"].as_array().unwrap();
    assert_eq!(models.last().unwrap()["exists"], false);
}

/// The command line, MCP and the API read the same, `run` gives a line for each step up to the
/// one that fails, and nobody writes to the project.
#[test]
fn the_three_ways_in_read_the_same() {
    let scratch = Scratch::new("ways", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let project = scratch.0.join("swing600.pmm");
    let bytes = std::fs::read(&project).unwrap();
    let (path, dir) = (project.to_str().unwrap(), scratch.0.to_str().unwrap());
    let there = |mode: &[&'static str]| {
        let args = ["--agent"].into_iter().chain(mode.iter().copied());
        args.chain(["--project", path, "--read-root", dir])
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let params = json!({ "reads": [{ "op": "project.get" }, { "op": "track.list" },
        { "op": "pose.get", "source": "displayed", "model": "m1" },
        { "op": "keys.get", "model": "m1", "select": { "tracks": ["bone:*"] } }] });
    // The scene of each process has a name of its own.
    let same = |mut answer: Value| {
        assert_eq!(answer["ok"], true, "{answer}");
        let base = answer["base"].take();
        assert_eq!(answer["results"][0]["base"].take(), base);
        answer
    };
    let mut args = there(&["read"]);
    args.extend(["--args".into(), params.to_string()]);
    let (cli, code) = program(&args, "");
    assert_eq!((cli.len(), code), (1, 0));
    let cli = same(cli[0].clone());

    let call = json!({ "jsonrpc": "2.0", "id": 7, "method": "read", "params": params });
    let (api, _) = program(&there(&["api"]), &format!("{call}\n"));
    assert_eq!(same(api[0]["result"].clone()), cli);

    let hello = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": { "name": "test", "version": "0" } } });
    let call = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": { "name": "mmd_read", "arguments": params } });
    let (mcp, _) = program(&there(&["mcp"]), &format!("{hello}\n{call}\n"));
    let answer = mcp.iter().find(|a| a["id"] == 7).unwrap();
    let content = answer["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(same(serde_json::from_str(content).unwrap()), cli);

    let look = |op: &str| json!({ "read": { "reads": [{ "op": op }] } });
    let steps = json!({ "steps": [{ "read": {} }, look("track.list")] }).to_string();
    let (lines, code) = program(&there(&["run", "-"]), &steps);
    assert_eq!((lines.len(), code), (2, 0));
    assert_eq!(lines[0]["results"][0]["last_frame"], 599);
    assert_eq!(lines[1]["results"][0], cli["results"][1]);
    let steps = json!({ "steps": [look("bone.list"), look("track.list")] }).to_string();
    let (lines, code) = program(&there(&["run", "-"]), &steps);
    assert_eq!((lines.len(), code), (1, 2));
    assert_eq!(lines[0]["errors"][0]["code"], "AMBIGUOUS");
    // What is no step stops everything before it starts.
    let steps = json!({ "steps": [look("track.list"), { "rad": {} }] }).to_string();
    let (lines, code) = program(&there(&["run", "-"]), &steps);
    assert_eq!((lines.len(), code), (1, 2));
    assert_eq!(lines[0]["errors"][0]["at"], "steps[1]");

    // Without leave for the folder, and with a flag that does not exist.
    let mut args = there(&["read"]);
    args[5] = env!("CARGO_MANIFEST_DIR").into();
    assert_eq!(program(&args, "").1, 4);
    assert_eq!(
        program(&["--agent", "read", "--fast"].map(String::from), "").1,
        2
    );
    assert_eq!(std::fs::read(&project).unwrap(), bytes);
}

/// The lines on the stdout of the program, and its exit status.
pub fn program(args: &[String], input: &str) -> (Vec<Value>, i32) {
    program_in(Path::new("."), args, input)
}

fn program_in(dir: &Path, args: &[impl AsRef<OsStr>], input: &str) -> (Vec<Value>, i32) {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    // A program that stops at its arguments reads nothing.
    let _ = std::io::Write::write_all(&mut stdin, input.as_bytes());
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let lines = text.lines().map(|line| serde_json::from_str(line).unwrap());
    (lines.collect(), out.status.code().unwrap())
}
