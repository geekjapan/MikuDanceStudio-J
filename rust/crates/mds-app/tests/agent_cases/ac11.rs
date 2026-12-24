//! Opening, saving, and the way back.

use super::ac10::{fixed, open, program, read};
use super::{one_model, Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::path::Access;
use mds_formats::pmm::Pmm;
use mds_formats::pmx::Pmx;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const ELSEWHERE: &[Elsewhere] = &[];

const SWING: &[&str] = &["swing600.pmm", "chain8*", "morph4.pmx"];

pub const CASES: &[Case] = &[
    Case {
        rows: &["menu:204"],
        args: r#"{"op":"project.new"}"#,
        check: |out| assert_eq!(out["discarded"], Value::Null),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:205", "drop:pmm"],
        files: SWING,
        project: None,
        args: r#"{"op":"project.open","path":"{dir}/swing600.pmm"}"#,
        check: |out| {
            assert_eq!(
                out["models"][3],
                json!({ "slot": 3, "model": "m4", "name": "chain8", "action": "loaded" })
            );
            assert_eq!(
                (&out["last_frame"], &out["frame"]),
                (&json!(599), &json!(0))
            );
            assert_eq!(
                out["missing_files"],
                json!([{ "kind": "texture", "file": "chain.png" }])
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_PMM_MISSING_MODEL"],
        files: &["swing600.pmm", "chain8*"],
        project: None,
        args: r#"{"op":"project.open","path":"{dir}/swing600.pmm","missing_model":"skip"}"#,
        check: |out| {
            let actions = out["models"].as_array().unwrap().iter();
            let actions: Vec<_> = actions.map(|m| m["action"].as_str().unwrap()).collect();
            assert_eq!(actions, ["loaded", "skipped", "loaded", "loaded"]);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["dlg:IDD_PMM_MODEL_MISMATCH"],
        files: SWING,
        project: None,
        args: r#"{"op":"project.open","path":"{dir}/swing600.pmm",
            "models":[{"slot":1,"file":"{dir}/chain8.pmx","action":"fit"}]}"#,
        check: |out| assert_eq!(out["models"][1]["action"], "fitted"),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:207", "key:Ctrl+S"],
        verb: Verb::Export,
        overwrite: true,
        args: r#"{"op":"project.save","overwrite":true}"#,
        check: |out| assert_eq!(out["backups"].as_array().unwrap().len(), 1),
        ..Case::EDIT
    },
    Case {
        rows: &["menu:208"],
        verb: Verb::Export,
        args: r#"{"op":"project.save","path":"{dir}/new"}"#,
        check: |out| {
            let written = out["written"].as_array().unwrap();
            assert!(out["path"].as_str().unwrap().ends_with("new.pmm"));
            assert_eq!((written.len(), &written[0]), (2, &out["path"]));
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:200"],
        args: r#"{"op":"app.quit"}"#,
        check: |out| assert_eq!(out["closing"], true),
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:400", "key:Ctrl+Z"],
        person: Some(pose_twice),
        args: r#"{"op":"history.undo","model":"m1"}"#,
        check: |out| {
            assert_eq!((&out["changed"], &out["undone"]), (&json!(true), &json!(1)));
            assert_eq!(
                (&out["can_undo"], &out["can_redo"]),
                (&json!(true), &json!(true))
            );
        },
        ..Case::EDIT
    },
    Case {
        rows: &["ctl:401", "key:Ctrl+X"],
        person: Some(pose_twice),
        before: &[r#"{"op":"history.undo","model":"m1","steps":2}"#],
        args: r#"{"op":"history.redo","model":"m1","steps":30}"#,
        check: |out| {
            assert_eq!(
                (&out["redone"], &out["can_redo"]),
                (&json!(2), &json!(false))
            );
        },
        ..Case::EDIT
    },
    Case {
        person: Some(pose_twice),
        before: &[r#"{"op":"history.undo","model":"m1"}"#],
        args: r#"{"op":"history.restore","revision":0}"#,
        check: |out| {
            assert_eq!((&out["restored"], &out["revision"]), (&json!(1), &json!(2)));
        },
        ..Case::EDIT
    },
    Case {
        person: Some(pose_twice),
        before: &[r#"{"op":"history.undo","model":"m1"}"#],
        args: r#"{"op":"history.list"}"#,
        check: |out| {
            assert_eq!(
                out["checkpoints"],
                json!([{ "revision": 1, "ops": ["history.undo"], "by": "agent" },
                    { "revision": 0, "ops": [], "by": "human" }])
            );
            assert_eq!(
                out["models"][0],
                json!({ "model": "m1", "can_undo": true, "can_redo": true })
            );
        },
        ..Case::READ
    },
];

/// Two steps to undo on the first model.
fn pose_twice(editor: &mut Editor) {
    let slot = editor.doc.pmm.models[0].slot;
    editor.apply(Command::SelectModel(slot)).unwrap();
    for x in [1.0, 2.0] {
        for command in [
            Command::SelectBones(vec![1]),
            Command::SetBonePose {
                bone: 1,
                translation: [x; 3],
                rotation: [0.0, 0.0, 0.0, 1.0],
            },
            Command::RegisterBoneKeys,
        ] {
            editor.apply(command).unwrap();
        }
    }
}

fn call(session: &mut Session, verb: Verb, op: Value) -> Value {
    session.call(verb, &json!({ "ops": [op] }))
}

fn edit(session: &mut Session, op: Value) -> Value {
    let answer = call(session, Verb::Edit, op);
    assert_eq!(answer["ok"], true, "{answer}");
    answer["results"][0].clone()
}

fn save(session: &mut Session, op: Value) -> Value {
    let answer = call(session, Verb::Export, op);
    assert_eq!(answer["ok"], true, "{answer}");
    answer["results"][0].clone()
}

fn error(answer: Value) -> Value {
    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(answer["errors"].as_array().unwrap().len(), 1, "{answer}");
    answer["errors"][0].clone()
}

/// What a save writes, where, and whether it is needed.
fn scene(session: &Session) -> (Vec<u8>, Option<PathBuf>, bool) {
    let (editor, _) = session.scene().unwrap();
    let bytes = editor.doc.save().unwrap();
    (bytes, editor.path.clone(), editor.modified)
}

fn actions(out: &Value) -> Vec<(i64, String)> {
    let models = out["models"].as_array().unwrap().iter();
    let action = |m: &Value| m["action"].as_str().unwrap().to_owned();
    models
        .map(|m| (m["slot"].as_i64().unwrap(), action(m)))
        .collect()
}

/// The question about a model that is gone has three answers: another file, one that is only
/// alike, and to go on without it. Without one the scene stays, and all models are asked for.
#[test]
fn a_missing_model_is_replaced_fitted_or_skipped() {
    let scratch = Scratch::new("answers", &["swing600.pmm", "chain8.pmd"]);
    let other = scratch.0.join("other");
    std::fs::create_dir(&other).unwrap();
    let there = Scratch::new("there", &["chain8*", "morph4.pmx"]);
    for file in ["chain8_ik.pmx", "chain8.pmx", "morph4.pmx"] {
        std::fs::copy(there.0.join(file), other.join(file)).unwrap();
    }
    std::fs::write(other.join("text.pmx"), "text").unwrap();
    let session = &mut open(&scratch, None);
    let before = scene(session);
    let path = scratch.0.join("swing600.pmm");
    let with = |more: Value| {
        let mut op = json!({ "op": "project.open", "path": path });
        for (name, value) in more.as_object().unwrap() {
            op[name] = value.clone();
        }
        op
    };
    let asked = |session: &mut Session, more: Value| -> (Value, Vec<Value>) {
        let error = error(call(session, Verb::Edit, with(more)));
        let detail = error["detail"].as_str().unwrap();
        (error["code"].clone(), serde_json::from_str(detail).unwrap())
    };

    let (code, list) = asked(session, json!({}));
    assert_eq!((code, list.len()), (json!("FILE"), 3));
    assert_eq!(list[1]["slot"], 1);
    assert_eq!(list[1]["reason"], "missing");
    assert_eq!(list[1]["stored_path"], "morph4.pmx");
    // Two answers, one of them no model, and one that is only alike.
    let unlike = json!({ "models": [
        { "slot": 0, "file": other.join("chain8_ik.pmx") },
        { "slot": 1, "file": other.join("chain8.pmx") },
        { "slot": 2, "file": other.join("text.pmx") }] });
    let (code, list) = asked(session, unlike);
    assert_eq!(code, "UNSUPPORTED_FILE");
    let reasons: Vec<_> = list.iter().map(|p| (&p["slot"], &p["reason"])).collect();
    let expected = [(1, "mismatch"), (2, "unreadable")].map(|(s, r)| (json!(s), json!(r)));
    assert_eq!(reasons, expected.each_ref().map(|(s, r)| (s, r)));
    assert!(!list[0]["bones"]["only_in_file"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(!list[0]["morphs"]["only_in_pmm"]
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(scene(session), before);

    let answers = json!({ "models": [
        { "slot": 0, "file": other.join("chain8_ik.pmx") },
        { "slot": 1, "file": other.join("chain8.pmx"), "action": "fit" },
        { "slot": 2, "action": "skip" }] });
    let out = edit(session, with(answers));
    let expected = ["replaced", "fitted", "skipped", "loaded"];
    let expected: Vec<_> = (0..).zip(expected.map(String::from)).collect();
    assert_eq!(actions(&out), expected);
    assert_eq!(out["models"][2]["model"], Value::Null);
    let dropped = &out["dropped_tracks"][0];
    assert_eq!(dropped["model"], out["models"][1]["model"]);
    let tracks = dropped["tracks"].as_array().unwrap();
    assert!(tracks
        .iter()
        .any(|t| t.as_str().unwrap().starts_with("morph:")));
    assert!(dropped["keys"].as_i64().unwrap() >= tracks.len() as i64);
    let models = read(session, json!([{ "op": "project.get" }]))[0]["models"].clone();
    assert_eq!(models.as_array().unwrap().len(), 3);

    // The words that hold for every model, with one that goes before them.
    let rest = json!({ "discard_unsaved": true, "missing_model": "skip", "mismatch": "fit",
        "models": [{ "slot": 1, "file": other.join("chain8.pmx") }] });
    let out = edit(session, with(rest));
    let expected = ["skipped", "fitted", "skipped", "loaded"];
    let expected: Vec<_> = (0..).zip(expected.map(String::from)).collect();
    assert_eq!(actions(&out), expected);

    for (models, code, at) in [
        (
            json!([{ "slot": 9, "action": "skip" }]),
            "NOT_FOUND",
            "ops[0].models[0].slot",
        ),
        (
            json!([{ "slot": 1, "action": "skip" }, { "slot": 1, "action": "fit" }]),
            "BAD_ARGS",
            "ops[0].models[1].slot",
        ),
    ] {
        let op = with(json!({ "models": models }));
        let error = error(call(session, Verb::Edit, op));
        assert_eq!((&error["code"], &error["at"]), (&json!(code), &json!(at)));
    }
}

/// A PMM 0001 cannot be read without its models, so they are asked for one by one.
#[test]
fn an_old_project_takes_other_files_for_its_models() {
    let scratch = Scratch::new("old-answers", &["pmm1/v1_multi.pmm"]);
    let other = Scratch::new("old-there", &["pmm1/rig3.pmd", "pmm1/chain8.pmd"]);
    let access = Access::within([&scratch.0, &other.0]).unwrap();
    let session = &mut Session::open(None, access);
    let path = scratch.0.join("v1_multi.pmm");
    let mut models = Vec::new();
    let out = loop {
        let op = json!({ "op": "project.open", "path": path, "models": models });
        let answer = call(session, Verb::Edit, op);
        if answer["ok"] == true {
            break answer["results"][0].clone();
        }
        let error = error(answer);
        let list: Vec<Value> = serde_json::from_str(error["detail"].as_str().unwrap()).unwrap();
        assert_eq!((list.len(), &error["code"]), (1, &json!("FILE")));
        let file = other.0.join(list[0]["stored_path"].as_str().unwrap());
        models.push(json!({ "slot": list[0]["slot"], "file": file }));
        assert!(models.len() < 9);
    };
    assert_eq!(models.len(), 3);
    let actions = actions(&out);
    assert!(actions.iter().all(|(_, action)| action == "replaced"));
}

/// Back to the scene before `project.new` and `project.open`, to the byte, and forth again.
#[test]
fn a_project_that_went_comes_back() {
    let scratch = Scratch::new(
        "back",
        &["swing600.pmm", "chain8*", "morph4.pmx", "camera3.pmm"],
    );
    let first = scratch.0.join("swing600.pmm");
    let session = &mut open(&scratch, Some(&first));
    let mut scenes = vec![scene(session)];
    let names = |session: &mut Session| {
        let models = &read(session, json!([{ "op": "project.get" }]))[0]["models"];
        let models = models.as_array().unwrap().iter();
        models.map(|m| m["model"].clone()).collect::<Vec<_>>()
    };
    let mut models = vec![names(session)];
    let second = scratch.0.join("camera3.pmm");
    for op in [
        json!({ "op": "project.new" }),
        json!({ "op": "project.open", "path": first }),
        json!({ "op": "project.open", "path": second }),
    ] {
        edit(session, op);
        scenes.push(scene(session));
        models.push(names(session));
    }
    assert_eq!(scenes[1].1, None);
    assert_ne!(scenes[0].0, scenes[1].0);
    // Another copy of the same file has models of its own.
    assert_eq!(models[2], ["m5", "m6", "m7", "m8"]);
    for (revision, now) in [(1, 5), (4, 6), (2, 7), (3, 8), (1, 9)] {
        let back = json!({ "op": "history.restore", "revision": revision });
        let out = edit(session, back);
        assert_eq!(out["revision"], now);
        assert!(
            scene(session) == scenes[revision as usize - 1],
            "{revision}"
        );
        assert_eq!(names(session), models[revision as usize - 1]);
    }
    let error = error(call(
        session,
        Verb::Edit,
        json!({ "op": "history.restore", "revision": 40 }),
    ));
    assert_eq!(
        (&error["code"], &error["at"]),
        (&json!("NOT_FOUND"), &json!("ops[0].revision"))
    );
}

/// Another scene was saved over the file of the one that comes back. That one is in no file then,
/// and goes only when the caller says so.
#[test]
fn a_scene_whose_file_was_written_over_comes_back_unsaved() {
    let scratch = Scratch::new("over", SWING);
    std::fs::create_dir(scratch.0.join("deeper")).unwrap();
    let session = &mut open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    let save_in = |session: &mut Session, name: &str| {
        let path = scratch.0.join(name);
        let op = json!({ "op": "project.save", "path": path, "overwrite": true });
        assert!(save(session, op).get("backups").is_none());
    };
    let now = |session: &mut Session| {
        let list = &read(session, json!([{ "op": "history.list" }]))[0];
        list["checkpoints"][0]["revision"].clone()
    };
    let back = |session: &mut Session, revision: &Value| {
        edit(
            session,
            json!({ "op": "history.restore", "revision": revision }),
        );
        let unsaved = read(session, json!([{ "op": "project.get" }]))[0]["unsaved"].clone();
        let quit = json!({ "ops": [{ "op": "app.quit" }], "dry_run": true });
        let quit = session.call(Verb::Edit, &quit);
        assert_eq!(quit["ok"] == false, unsaved == true, "{quit}");
        unsaved
    };
    save_in(session, "a.pmm");
    let first = (scene(session), now(session));
    edit(session, json!({ "op": "project.new" }));
    // Another name of the same file.
    save_in(session, "deeper/../a.pmm");
    let second = (scene(session), now(session));
    assert_eq!(back(session, &first.1), true);
    let (bytes, path, _) = scene(session);
    assert!((&bytes, &path) == (&first.0 .0, &first.0 .1));
    let answer = call(session, Verb::Edit, json!({ "op": "app.quit" }));
    assert_eq!(error(answer)["code"], "NEEDS_CONFIRMATION");
    // The file has the second, until the first is saved in it again.
    assert_eq!(back(session, &second.1), false);
    assert!(scene(session) == second.0);
    assert_eq!(back(session, &first.1), true);
    save_in(session, "a.pmm");
    let first = (first.0, now(session));
    assert_eq!(back(session, &second.1), true);
    assert_eq!(back(session, &first.1), false);
    // Nothing happened to the file of the first here.
    edit(session, json!({ "op": "project.new" }));
    save_in(session, "b.pmm");
    assert_eq!(back(session, &first.1), false);
}

/// `project.save` without a name goes to the file that was opened, whatever it is called.
#[test]
fn a_project_without_an_extension_keeps_its_name() {
    let scratch = Scratch::new("bare", &["chain8*"]);
    let bare = scratch.0.join("bare");
    std::fs::rename(one_model(&scratch), &bare).unwrap();
    let grants = Grants {
        overwrite: true,
        ..Access::within([&scratch.0]).unwrap().into()
    };
    let session = &mut Session::open(Some(&bare), grants);
    let out = save(session, json!({ "op": "project.save", "overwrite": true }));
    assert_eq!(out["path"], bare.to_str().unwrap());
    assert_eq!(out["backups"].as_array().unwrap().len(), 1);
    assert!(!scratch.0.join("bare.pmm").exists());
    assert_eq!(scene(session).1, Some(bare));
}

/// Many models that lose most of their tracks: the scene is another one by then, so the answer has
/// to arrive, and says what it leaves out.
#[test]
fn the_answer_of_an_open_is_not_too_long() {
    let scratch = Scratch::new("long", &["chain8.pmx", "morph4.pmx"]);
    let (path, model) = (scratch.0.join("many.pmm"), scratch.0.join("chain8.pmx"));
    let mut pmx = Pmx::read(&std::fs::read(&model).unwrap()).unwrap();
    for i in 0..100 {
        let mut bone = pmx.bones[0].clone();
        bone.name.text = format!("another{i}");
        pmx.bones.push(bone);
    }
    std::fs::write(&model, pmx.write().unwrap()).unwrap();
    let mut editor = Editor::empty();
    editor.apply(Command::NewScene).unwrap();
    for _ in 0..50 {
        editor.load_model(&model).unwrap();
    }
    editor.save_as(&path).unwrap();
    std::fs::copy(scratch.0.join("morph4.pmx"), model).unwrap();
    let session = &mut open(&scratch, None);
    let op = json!({ "op": "project.open", "path": path, "mismatch": "fit" });
    let answer = call(session, Verb::Edit, op);
    assert_eq!(answer["ok"], true, "{answer}");
    let length = answer.to_string().chars().count();
    assert!(length < 40_000, "{length}");
    let out = &answer["results"][0];
    assert_eq!(out["models"].as_array().unwrap().len(), 50);
    let dropped = out["dropped_tracks"].as_array().unwrap();
    let keys = |d: &Value| d["keys"].as_i64().unwrap() > 100;
    assert!(dropped.len() == 50 && dropped.iter().all(keys));
    let named = dropped.iter().map(|d| d["tracks"].as_array().unwrap());
    assert_eq!(named.map(Vec::len).sum::<usize>(), 100);
    let warnings = out["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(
        (&warnings[0]["code"], &warnings[0]["at"]),
        (&json!("TRUNCATED"), &json!("dropped_tracks"))
    );
}

/// Unsaved work goes only when the caller says so.
#[test]
fn unsaved_work_is_not_thrown_away_unasked() {
    let scratch = Scratch::new("unsaved", SWING);
    let path = scratch.0.join("swing600.pmm");
    let mut editor = Editor::open(&path).unwrap();
    pose_twice(&mut editor);
    let session = &mut Session::over(editor, Access::within([&scratch.0]).unwrap());
    let before = scene(session);
    for op in [
        json!({ "op": "project.new" }),
        json!({ "op": "project.open", "path": path }),
        json!({ "op": "app.quit" }),
    ] {
        let error = error(call(session, Verb::Edit, op));
        assert_eq!(error["code"], "NEEDS_CONFIRMATION");
        assert_eq!(error["at"], "ops[0].discard_unsaved");
        assert_eq!(scene(session), before);
    }
    let out = edit(
        session,
        json!({ "op": "project.new", "discard_unsaved": true }),
    );
    assert_eq!(
        out["discarded"],
        json!({ "unsaved": true, "model_files": [] })
    );
    let back = edit(session, json!({ "op": "history.restore", "revision": 0 }));
    assert_eq!(back["restored"], 1);
    assert_eq!(scene(session), before);
    edit(
        session,
        json!({ "op": "app.quit", "discard_unsaved": true }),
    );
    let answer = session.call(Verb::Read, &json!({}));
    assert_eq!(error(answer)["code"], "SESSION_LOST");
}

#[test]
fn a_save_does_not_go_over_a_file_of_someone_else() {
    let scratch = Scratch::new("save", &["chain8*"]);
    let outside = Scratch::new("save-outside", &[]);
    let project = one_model(&scratch);
    let bytes = std::fs::read(&project).unwrap();
    let session = &mut open(&scratch, Some(&project));
    let at = |name: &str| scratch.0.join(name);
    std::fs::write(at("taken.emm"), "someone's").unwrap();
    for (op, code) in [
        (json!({}), "OVERWRITE_DENIED"),
        (json!({ "overwrite": true }), "OVERWRITE_DENIED"),
        (json!({ "path": outside.0.join("a.pmm") }), "PATH_DENIED"),
        (json!({ "path": at("none/a.pmm") }), "FILE"),
        // The mapping beside it is written, too.
        (json!({ "path": at("taken.pmm") }), "OVERWRITE_DENIED"),
        (json!({ "path": at("twice.emm") }), "BAD_ARGS"),
    ] {
        let mut op = op;
        op["op"] = "project.save".into();
        let answer = call(session, Verb::Export, op);
        assert_eq!(error(answer)["code"], code);
    }
    // One name that is taken stops the others, too.
    let ops = json!([{ "op": "project.save", "path": at("a.pmm") },
        { "op": "project.save", "path": project }]);
    let answer = session.call(Verb::Export, &json!({ "ops": ops }));
    assert_eq!(error(answer)["at"], "ops[1]");
    let ops = json!([{ "op": "project.save", "path": at("a.pmm") }, { "op": "project.save" }]);
    let answer = session.call(Verb::Export, &json!({ "ops": ops }));
    assert_eq!(error(answer)["code"], "BAD_ARGS");
    assert!(!at("a.pmm").exists() && !at("taken.pmm").exists());
    assert_eq!(std::fs::read(&project).unwrap(), bytes);

    // Its own file it may replace, when it says so.
    save(
        session,
        json!({ "op": "project.save", "path": at("a.pmm") }),
    );
    let answer = call(session, Verb::Export, json!({ "op": "project.save" }));
    assert_eq!(error(answer)["code"], "NEEDS_CONFIRMATION");
    let out = save(session, json!({ "op": "project.save", "overwrite": true }));
    assert_eq!(out["path"], at("a.pmm").to_str().unwrap());
    assert!(out.get("backups").is_none());
    assert!(out.get("warnings").is_none());
    std::fs::create_dir(at("deeper")).unwrap();
    let out = save(
        session,
        json!({ "op": "project.save", "path": at("deeper/a.pmm") }),
    );
    // `one_model` stores an absolute path, which holds from anywhere.
    assert!(out.get("warnings").is_none(), "{out}");

    edit(session, json!({ "op": "project.new" }));
    let answer = call(
        session,
        Verb::Export,
        json!({ "op": "project.save", "overwrite": true }),
    );
    let error = error(answer);
    assert_eq!(
        (&error["code"], &error["at"]),
        (&json!("BAD_ARGS"), &json!("ops[0].path"))
    );
}

#[test]
fn a_save_elsewhere_warns_of_the_files_it_leaves() {
    let scratch = Scratch::new("leaves", SWING);
    let deeper = scratch.0.join("deeper");
    std::fs::create_dir(&deeper).unwrap();
    let session = &mut open(&scratch, Some(&scratch.0.join("swing600.pmm")));
    let out = save(
        session,
        json!({ "op": "project.save", "path": deeper.join("a.pmm") }),
    );
    assert_eq!(out["warnings"][0]["code"], "NOT_BESIDE", "{out}");
    assert!(out["warnings"][0]["message"]
        .as_str()
        .unwrap()
        .contains("4 件"));
}

/// What is not there, in one list, and what may not be read in another.
#[test]
fn the_files_that_a_project_does_without_are_named() {
    let scratch = Scratch::new("without", &["chain8*"]);
    let outside = Scratch::new("without-outside", &["golden2/background.png"]);
    let project = one_model(&scratch);
    let mut pmm = Pmm::read(&std::fs::read(&project).unwrap()).unwrap();
    pmm.wave.enabled = 1;
    pmm.wave.path = fixed("none.wav");
    pmm.picture.enabled = 1;
    pmm.picture.path = fixed(outside.0.join("background.png").to_str().unwrap());
    std::fs::write(&project, pmm.write().unwrap()).unwrap();
    std::fs::remove_file(project.with_extension("emm")).unwrap();
    let session = &mut open(&scratch, None);
    let op = json!({ "op": "project.open", "path": project });
    let out = edit(session, op);
    assert_eq!(
        out["missing_files"],
        json!([{ "kind": "wave", "file": "none.wav" }, { "kind": "texture", "file": "chain.png" }])
    );
    let blocked = outside.0.join("background.png");
    assert_eq!(out["blocked"], json!([blocked.to_str().unwrap()]));
}

/// A project of the command line that did not open: only another one is taken.
#[test]
fn a_session_without_its_project_takes_another() {
    let scratch = Scratch::new("instead", &["swing600.pmm", "chain8*"]);
    let path = scratch.0.join("swing600.pmm");
    let session = &mut open(&scratch, Some(&path));
    let elsewhere = json!({ "op": "project.save", "path": scratch.0.join("a.pmm") });
    for (verb, op) in [
        (Verb::Export, elsewhere),
        (Verb::Edit, json!({ "op": "app.quit" })),
        (
            Verb::Edit,
            json!({ "op": "project.open", "path": scratch.0.join("none.pmm") }),
        ),
        (
            Verb::Export,
            json!({ "op": "project.save", "overwrite": true }),
        ),
    ] {
        assert_eq!(error(call(session, verb, op))["code"], "FILE");
    }
    let op = json!({ "op": "project.open", "path": path, "missing_model": "skip" });
    edit(session, op);
    let out = read(session, json!([{ "op": "project.get" }]));
    assert_eq!(out[0]["models"].as_array().unwrap().len(), 3);
}

pub fn args(mode: &[&str], dir: &Path, more: &[&str]) -> Vec<String> {
    let dir = dir.to_str().unwrap();
    let roots = ["--read-root", dir, "--write-root", dir];
    let args = ["--agent"].iter().chain(mode).chain(&roots).chain(more);
    args.map(|arg| arg.to_string()).collect()
}

/// `run` opens, edits and saves under another name. Another process finds the edit there.
#[test]
fn an_edit_is_there_for_the_next_process() {
    let scratch = Scratch::new("next", SWING);
    let path = scratch.0.join("swing600.pmm");
    let out = scratch.0.join("out.pmm");
    let bytes = std::fs::read(&path).unwrap();
    let edit = |op: Value| json!({ "edit": { "ops": [op] } });
    let save = |op: Value| json!({ "export": { "ops": [op] } });
    let without = json!({ "op": "project.open", "path": path,
        "models": [{ "slot": 1, "action": "skip" }] });
    let steps = json!({ "steps": [edit(without),
        save(json!({ "op": "project.save", "path": out })), { "read": {} }] });
    let (lines, code) = program(&args(&["run", "-"], &scratch.0, &[]), &steps.to_string());
    assert_eq!((lines.len(), code), (3, 0), "{lines:?}");
    assert_eq!(lines[2]["results"][0]["unsaved"], false);

    let project = ["--project", out.to_str().unwrap()];
    let (lines, code) = program(&args(&["read"], &scratch.0, &project), "");
    assert_eq!(code, 0, "{lines:?}");
    let models = lines[0]["results"][0]["models"].as_array().unwrap();
    let files: Vec<_> = models.iter().map(|m| m["file"].as_str().unwrap()).collect();
    assert_eq!(files, ["chain8_ik.pmx", "chain8.pmx", "chain8.pmd"]);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    // After a new scene there is no file to save in, and the one before is not it.
    let steps = json!({ "steps": [edit(json!({ "op": "project.new" })),
        save(json!({ "op": "project.save", "overwrite": true })), { "read": {} }] });
    let project = ["--project", path.to_str().unwrap(), "--allow-overwrite"];
    let run = args(&["run", "-"], &scratch.0, &project);
    let (lines, code) = program(&run, &steps.to_string());
    assert_eq!((lines.len(), code), (2, 2), "{lines:?}");
    assert_eq!(lines[1]["errors"][0]["code"], "BAD_ARGS");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    // With the flag, the file that was there stays beside the new one.
    let steps = json!({ "steps": [save(json!({ "op": "project.save", "overwrite": true }))] });
    let (lines, code) = program(&run, &steps.to_string());
    assert_eq!(code, 0, "{lines:?}");
    let backup = lines[0]["results"][0]["backups"][0].as_str().unwrap();
    assert_eq!(std::fs::read(backup).unwrap(), bytes);

    let steps = json!({ "steps": [edit(json!({ "op": "app.quit" })), { "read": {} }] });
    let (lines, code) = program(&args(&["run", "-"], &scratch.0, &[]), &steps.to_string());
    assert_eq!((lines.len(), code), (2, 3), "{lines:?}");
    assert_eq!(lines[1]["errors"][0]["code"], "SESSION_LOST");
}

/// The process with the scene is killed. A project that is not there does not open, and the save
/// that comes after it must not take the empty scene for the one that is lost.
#[cfg(target_os = "linux")]
#[test]
fn nothing_is_saved_after_a_crash_until_a_project_opens() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    let scratch = Scratch::new("crash", SWING);
    let path = scratch.0.join("swing600.pmm");
    let bytes = std::fs::read(&path).unwrap();
    let project = ["--project", path.to_str().unwrap(), "--allow-overwrite"];
    let mut server = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .args(args(&["mcp"], &scratch.0, &project))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = server.id();
    let mut stdin = server.stdin.take().unwrap();
    let mut lines = BufReader::new(server.stdout.take().unwrap()).lines();
    let mut ask = |id: u32, method: &str, params: Value| -> Value {
        let call = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(stdin, "{call}").unwrap();
        loop {
            let line = lines.next().unwrap().unwrap();
            let answer: Value = serde_json::from_str(&line).unwrap();
            if answer["id"] == id {
                return answer["result"].clone();
            }
        }
    };
    let mut tool = |id: u32, name: &str, params: Value| -> Value {
        let out = ask(
            id,
            "tools/call",
            json!({ "name": name, "arguments": params }),
        );
        serde_json::from_str(out["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    assert_eq!(tool(1, "mmd_read", json!({}))["ok"], true);

    let children = format!("/proc/{pid}/task/{pid}/children");
    let child = std::fs::read_to_string(children).unwrap();
    let child = child.trim();
    let command = std::fs::read(format!("/proc/{child}/cmdline")).unwrap();
    assert!(String::from_utf8_lossy(&command).contains("--child-of-mcp"));
    assert!(Command::new("kill")
        .args(["-9", child])
        .status()
        .unwrap()
        .success());

    let one = |op: Value| json!({ "ops": [op] });
    let save = || one(json!({ "op": "project.save", "overwrite": true }));
    let code = |answer: &Value| answer["errors"][0]["code"].clone();
    let none = scratch.0.join("none.pmm");
    let absent = || one(json!({ "op": "project.open", "path": none }));
    // It is told of the loss once, whatever it asks for.
    assert_eq!(code(&tool(2, "mmd_edit", absent())), "SESSION_LOST");
    assert_eq!(code(&tool(3, "mmd_edit", absent())), "FILE");
    assert_eq!(code(&tool(4, "mmd_export", save())), "SESSION_LOST");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let there = one(json!({ "op": "project.open", "path": path }));
    assert_eq!(tool(5, "mmd_edit", there)["ok"], true);
    // The flags of the first process hold for the next one.
    let saved = tool(6, "mmd_export", save());
    assert_eq!(saved["ok"], true, "{saved}");
    drop(stdin);
    assert!(server.wait().unwrap().success());
}

/// What a person allows when the program starts is all there is.
#[test]
fn an_agent_writes_where_it_may() {
    let scratch = Scratch::new("allowed", &["chain8*"]);
    let out = Scratch::new("allowed-out", &[]);
    let project = one_model(&scratch);
    let within = |dir: &Scratch| Access::within([&dir.0]).unwrap();
    let grants = Grants {
        read: within(&scratch),
        write: within(&out),
        overwrite: false,
    };
    let session = &mut Session::open(Some(&project), grants);
    let answer = call(
        session,
        Verb::Export,
        json!({ "op": "project.save", "path": scratch.0.join("a.pmm") }),
    );
    let error = error(answer);
    assert_eq!(error["code"], "PATH_DENIED");
    assert!(error["message"].as_str().unwrap().contains("--write-root"));
    save(
        session,
        json!({ "op": "project.save", "path": out.0.join("a.pmm") }),
    );
    assert!(out.0.join("a.pmm").is_file() && out.0.join("a.emm").is_file());
}
