//! Files that are not as they should be, and calls that lead nowhere: what an agent is told, and
//! that nothing is lost by it.

use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_formats::path::Access;
use mds_formats::pmm::Pmm;
use mds_formats::pmx::Pmx;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const SWING: [&str; 5] = [
    "swing600.pmm",
    "chain8.pmx",
    "chain8.pmd",
    "chain8_ik.pmx",
    "morph4.pmx",
];

/// `in` with the scene, its models and a sound, and `music` with another one.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("mds-faults-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for folder in ["in", "music"] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
        }
        let dir = dir.canonicalize().unwrap();
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        for file in SWING {
            std::fs::copy(from.join(file), dir.join("in").join(file)).unwrap();
        }
        let sound = from.join("media/wav/pcm16_stereo_44100.wav");
        std::fs::copy(&sound, dir.join("music/song.wav")).unwrap();
        std::fs::copy(&sound, dir.join("in/other.wav")).unwrap();
        Scratch(dir)
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// A session that may read and write in `root`.
    fn session(&self, project: Option<&str>, root: &str) -> Session {
        let within = || Access::within([self.at(root)]).unwrap();
        let grants = Grants {
            read: within(),
            write: within(),
            overwrite: true,
        };
        Session::open(project.map(|name| self.at(name)).as_deref(), grants)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ok(session: &mut Session, verb: Verb, args: Value) -> Value {
    let answer = session.call(verb, &args);
    assert_eq!(answer["ok"], true, "{verb:?} {args}: {answer}");
    answer
}

/// The result of the one operation of an edit or an export.
fn done(session: &mut Session, verb: Verb, op: Value) -> Value {
    ok(session, verb, json!({ "ops": [op] }))["results"][0].clone()
}

fn error(answer: &Value) -> &Value {
    assert_eq!(answer["ok"], false, "{answer}");
    &answer["errors"][0]
}

fn sound_of(pmm: &Path) -> (i32, String) {
    let pmm = Pmm::read(&std::fs::read(pmm).unwrap()).unwrap();
    (i32::from(pmm.wave.enabled), pmm.wave.path.text)
}

/// A sound that may not be read or is gone stays in the file, as the other media do.
#[test]
fn a_sound_that_does_not_load_stays_in_the_project() {
    let dir = Scratch::new("sound");
    let work = dir.at("in/work.pmm");
    let mut session = dir.session(Some("in/swing600.pmm"), ".");
    let set = json!({ "op": "audio.set", "path": dir.at("music/song.wav") });
    done(&mut session, Verb::Edit, set);
    let save = json!({ "op": "project.save", "path": work });
    done(&mut session, Verb::Export, save);
    let named = sound_of(&work);
    assert!(named.0 != 0 && named.1.ends_with("song.wav"), "{named:?}");
    let keep = std::fs::read(&work).unwrap();

    for gone in [false, true] {
        if gone {
            std::fs::remove_file(dir.at("music/song.wav")).unwrap();
        }
        for by_call in [false, true] {
            std::fs::write(&work, &keep).unwrap();
            // One that is gone is missing wherever one may read.
            let root = if gone { "." } else { "in" };
            let mut session = dir.session((!by_call).then_some("in/work.pmm"), root);
            if by_call {
                let open = json!({ "op": "project.open", "path": work });
                let opened = done(&mut session, Verb::Edit, open);
                let list = if gone { "missing_files" } else { "blocked" };
                assert!(opened[list].to_string().contains("song.wav"), "{opened}");
            }
            let reads = json!({ "reads": [{ "op": "scene.get", "parts": ["audio"] }] });
            let audio = &ok(&mut session, Verb::Read, reads)["results"][0]["audio"];
            assert_eq!(audio["missing"], true, "{audio}");

            // Another edit and its way back do not need the file.
            let size = json!({ "ops": [{ "op": "render.size", "width": 640 }] });
            let sized = &ok(&mut session, Verb::Edit, size)["revision"];
            let back = |to: &Value| json!({ "op": "history.restore", "revision": to });
            done(
                &mut session,
                Verb::Edit,
                back(&json!(sized.as_i64().unwrap() - 1)),
            );
            let save = json!({ "op": "project.save", "overwrite": true });
            done(&mut session, Verb::Export, save);
            assert_eq!(sound_of(&work), named, "gone {gone}, by call {by_call}");

            // Neither does the way back to it.
            let other = json!({ "op": "audio.set", "path": dir.at("in/other.wav") });
            let set = &ok(&mut session, Verb::Edit, json!({ "ops": [other] }))["revision"];
            done(
                &mut session,
                Verb::Edit,
                back(&json!(set.as_i64().unwrap() - 1)),
            );
            let save = json!({ "op": "project.save", "overwrite": true });
            done(&mut session, Verb::Export, save);
            assert_eq!(sound_of(&work), named, "gone {gone}, by call {by_call}");
        }
    }
    // The window forgets it, as it always did.
    std::fs::write(&work, &keep).unwrap();
    let window = Editor::open(&work).unwrap();
    assert_eq!(window.doc.pmm.wave.enabled, 0);
}

/// A sound that is on and has no name is no lost file: there is nothing to put back.
#[test]
fn a_sound_without_a_name_is_none() {
    let dir = Scratch::new("nameless");
    let work = dir.at("in/swing600.pmm");
    let mut pmm = Pmm::read(&std::fs::read(&work).unwrap()).unwrap();
    pmm.wave.enabled = 1;
    assert_eq!(pmm.wave.path.text, "");
    std::fs::write(&work, pmm.write().unwrap()).unwrap();
    for by_call in [false, true] {
        let mut session = dir.session((!by_call).then_some("in/swing600.pmm"), "in");
        if by_call {
            let open = json!({ "op": "project.open", "path": work });
            let opened = done(&mut session, Verb::Edit, open);
            let missing = opened["missing_files"].to_string();
            assert!(!missing.contains("wave"), "{opened}");
        }
        let reads = json!({ "reads": [{ "op": "scene.get", "parts": ["audio"] }] });
        let audio = &ok(&mut session, Verb::Read, reads)["results"][0]["audio"];
        assert_eq!(audio["file"], Value::Null, "{audio}");
        assert_ne!(audio["missing"], true, "{audio}");
        let saved = dir.at("in/saved.pmm");
        let save = json!({ "op": "project.save", "path": saved, "overwrite": true });
        done(&mut session, Verb::Export, save);
        assert_eq!(sound_of(&saved), (0, String::new()));
    }
}

/// Bones in a layer of a huge number, which took a pass for each number up to it.
#[test]
fn a_model_with_a_huge_layer_loads() {
    let dir = Scratch::new("layer");
    let path = dir.at("in/chain8.pmx");
    let mut pmx = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    pmx.bones[3].layer = i32::MAX;
    pmx.bones[4].layer = 1 << 30;
    std::fs::write(&path, pmx.write().unwrap()).unwrap();
    let mut session = dir.session(None, "in");
    let load = json!({ "op": "model.load", "path": path });
    done(&mut session, Verb::Edit, load);
}

/// They panicked, which says nothing about the file.
#[test]
fn a_broken_file_is_called_one() {
    let dir = Scratch::new("broken");
    let model = dir.at("in/broken.pmx");
    let mut pmx = Pmx::read(&std::fs::read(dir.at("in/chain8_ik.pmx")).unwrap()).unwrap();
    let ik = pmx.bones.iter().position(|b| !b.ik.links.is_empty());
    let root = pmx.bones.iter().position(|b| b.parent < 0).unwrap();
    pmx.bones[ik.unwrap()].ik.target = root as i32;
    std::fs::write(&model, pmx.write().unwrap()).unwrap();

    let project = std::fs::read(dir.at("in/swing600.pmm")).unwrap();
    let refused = |name: &str, pmm: Pmm| {
        let path = dir.at(&format!("in/{name}.pmm"));
        std::fs::write(&path, pmm.write().unwrap()).unwrap();

        let mut session = dir.session(Some("in/swing600.pmm"), "in");
        let open = json!({ "ops": [{ "op": "project.open", "path": path }] });
        let answer = session.call(Verb::Edit, &open);
        assert_eq!(
            error(&answer)["code"],
            "UNSUPPORTED_FILE",
            "{name}: {answer}"
        );
        // The scene before is still there.
        let reads = json!({ "reads": [{ "op": "project.get" }] });
        let project = &ok(&mut session, Verb::Read, reads)["results"][0];
        assert_eq!(project["models"].as_array().unwrap().len(), 4);
        let mut alone = dir.session(Some(&format!("in/{name}.pmm")), "in");
        let answer = alone.call(Verb::Read, &json!({}));
        assert_eq!(
            error(&answer)["code"],
            "UNSUPPORTED_FILE",
            "{name}: {answer}"
        );
    };
    // An outside parent that is not there: on screen, and in a key later on.
    for (name, slot, bone, on_screen) in [
        ("slot", 77, 0, true),
        ("bone", 0, 9999, true),
        ("key-slot", 77, 0, false),
        ("key-bone", 0, 9999, false),
    ] {
        let mut pmm = Pmm::read(&project).unwrap();
        let model = &mut pmm.models[1];
        match on_screen {
            true => {
                let s = &mut model.selector_pose[0];
                (s[2], s[3]) = (slot, bone);
            }
            false => {
                let head = &mut model.display_keys.heads_mut()[0];
                head.selectors[0] = [slot, bone];
            }
        }
        refused(name, pmm);
    }

    // Keys whose links lead round in a ring, or whose first one is not at frame 0. The way to a
    // frame never came back from them.
    let mut pmm = Pmm::read(&project).unwrap();
    pmm.models[1].display_keys.heads_mut()[0].frame = u32::MAX;
    refused("late", pmm);
    let mut pmm = Pmm::read(&project).unwrap();
    let keys = &mut pmm.models[0].bone_keys;
    let second = keys.heads().iter().map(|k| k.next).find(|&i| i != 0);
    let second = second.unwrap();
    keys.get_mut(second).unwrap().next = second;
    refused("ring", pmm);

    let mut session = dir.session(None, "in");
    let load = json!({ "ops": [{ "op": "model.load", "path": model }] });
    let answer = session.call(Verb::Edit, &load);
    assert_eq!(error(&answer)["code"], "UNSUPPORTED_FILE", "{answer}");
}

/// With its IK at rest the file opens in a window, and the picture was what failed.
#[test]
fn an_ik_that_moves_a_bone_without_a_parent_is_refused() {
    let dir = Scratch::new("link");
    let path = dir.at("in/chain8_ik.pmx");
    let whole = Pmx::read(&std::fs::read(&path).unwrap()).unwrap();
    let ik = whole.bones.iter().position(|b| !b.ik.links.is_empty());
    let ik = ik.unwrap();
    for (at_rest, with_physics) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut pmx = whole.clone();
        let (link, target) = (pmx.bones[ik].ik.links[0].bone, pmx.bones[ik].ik.target);
        pmx.bones[link as usize].parent = -1;
        if at_rest {
            pmx.bones[ik].position = pmx.bones[target as usize].position;
        }
        if !with_physics {
            pmx.rigids.clear();
            pmx.joints = None;
        }
        std::fs::write(&path, pmx.write().unwrap()).unwrap();
        let load = json!({ "ops": [{ "op": "model.load", "path": path }] });
        let answer = dir.session(None, "in").call(Verb::Edit, &load);
        assert_eq!(error(&answer)["code"], "UNSUPPORTED_FILE", "{answer}");

        let mut window = Editor::empty();
        window.load_model(&path).unwrap();
        let project = dir.at("in/link.pmm");
        mds_app::file::write(&window.doc, &project).unwrap();
        let mut session = dir.session(Some("in/link.pmm"), "in");
        let answer = session.call(Verb::Read, &json!({}));
        assert_eq!(error(&answer)["code"], "UNSUPPORTED_FILE", "{answer}");
    }
}

#[test]
fn a_project_saved_away_from_its_models_says_what_to_do() {
    let dir = Scratch::new("beside");
    let mut session = dir.session(Some("in/swing600.pmm"), ".");
    let save = |path: &str| json!({ "op": "project.save", "path": dir.at(path) });
    let away = done(&mut session, Verb::Export, save("music/away.pmm"));
    let warning = &away["warnings"][0];
    assert_eq!(warning["code"], "NOT_BESIDE", "{away}");
    let message = warning["message"].as_str().unwrap();
    assert!(message.contains("同じフォルダーに保存"), "{message}");
    // That helps.
    let beside = done(&mut session, Verb::Export, save("in/beside.pmm"));
    assert_eq!(beside.get("warnings").filter(|w| **w != json!([])), None);
    let open = json!({ "op": "project.open", "path": dir.at("in/beside.pmm") });
    done(&mut session, Verb::Edit, open);
}

#[test]
fn a_search_without_a_hit_shows_what_there_is() {
    let mut session = Session::open(None, Access::default());
    let every = ok(&mut session, Verb::Help, json!({}));
    let none = ok(
        &mut session,
        Verb::Help,
        json!({ "search": "該当なしの語" }),
    );
    assert_eq!(none["ops"], every["ops"]);
    assert_eq!(none["warnings"][0]["code"], "NO_MATCH", "{none}");
    let some = ok(&mut session, Verb::Help, json!({ "search": "camera.set" }));
    assert!(some.get("warnings").is_none());
}

/// What cost agents a wrong call or a wrong key when they tried the operations.
#[test]
fn help_tells_what_agents_stumbled_over() {
    let mut session = Session::open(None, Access::default());
    let mut told = |op: &str, note: &str| {
        let help = ok(&mut session, Verb::Help, json!({ "ops": [op] }));
        assert!(help.to_string().contains(note), "{op}: {note}: {help}");
    };
    told("camera.set", "正で手前から見る");
    told("keys.set", "正で手前から見る");
    told("keys.set", "回転では linear と同じ");
    told("morph.blink", "越えることがある");
    told("track.list", "フレーム 0 のキーを除く");
    told("project.new", "これだけの edit にする");
    told("project.open", "これだけの edit にする");
    told("model.load", "このセッションの間だけ");
    told("accessory.load", "このセッションの間だけ");
    told("image.save", "標準描画の PNG は背景が透明");
    told("image.save", "MME の PNG は描画先のアルファを保持する");
    told("video.record", "エフェクトのある場面では不透明");
}

fn program(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // It may be over before it reads anything.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

#[test]
fn what_was_sent_with_the_end_of_the_session_is_answered() {
    let call = |id: u32, method: &str, params: Value| {
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string() + "\n"
    };
    let input = [
        call(1, "edit", json!({ "ops": [{ "op": "app.quit" }] })),
        call(2, "read", json!({})),
        call(3, "help", json!({ "ops": ["app.quit"] })),
        call(4, "edit", json!({ "ops": [{ "op": "project.new" }] })),
    ];
    let out = program(&["--agent", "api"], &input.concat());
    assert!(out.status.success(), "{out:?}");
    let out = String::from_utf8(out.stdout).unwrap();
    let answers = out.lines().map(|line| serde_json::from_str(line).unwrap());
    let answers: Vec<Value> = answers.collect();
    let ids: Vec<_> = answers.iter().map(|a| a["id"].clone()).collect();
    assert_eq!(ids, [1, 2, 3, 4]);
    for (i, code) in [(1, "SESSION_LOST"), (3, "SESSION_LOST")] {
        assert_eq!(error(&answers[i]["result"])["code"], code);
    }
    assert_eq!(answers[2]["result"]["ok"], true);
}

/// A client that waits for the end of the process and keeps its side open does not wait forever.
#[test]
fn the_end_of_a_session_does_not_wait_for_the_client() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .args(["--agent", "api"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let quit = json!({ "jsonrpc": "2.0", "id": 1, "method": "edit",
        "params": { "ops": [{ "op": "app.quit" }] } });
    writeln!(stdin, "{quit}").unwrap();
    assert!(child.wait().unwrap().success());
    drop(stdin);
}

/// Nor for one that goes on asking.
#[test]
fn the_end_of_a_session_does_not_wait_for_more_questions() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .args(["--agent", "api"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let quit = json!({ "jsonrpc": "2.0", "id": 1, "method": "edit",
        "params": { "ops": [{ "op": "app.quit" }] } });
    writeln!(stdin, "{quit}").unwrap();
    let job = json!({ "jsonrpc": "2.0", "id": 2, "method": "job", "params": {} });
    let start = Instant::now();
    let ended = loop {
        // The pipe closes with the process.
        let _ = writeln!(stdin, "{job}");
        std::thread::sleep(Duration::from_millis(20));
        match child.try_wait().unwrap() {
            None if start.elapsed() < Duration::from_secs(30) => {}
            ended => break ended,
        }
    };
    let _ = child.kill();
    assert!(ended.expect("still there after 30 s").success());
}

#[test]
fn the_usage_names_every_way_in() {
    let usage = program(&["--help"], "");
    let usage = String::from_utf8(usage.stderr).unwrap();
    for mode in ["read", "help", "render", "export", "run", "mcp", "api"] {
        let agent = usage.split("--agent").nth(1).unwrap();
        assert!(agent.contains(mode), "{mode}: {usage}");
    }
    for flag in ["--help", "-h"] {
        let help = program(&["--agent", flag], "");
        assert!(help.status.success(), "{help:?}");
        let text = String::from_utf8(help.stdout).unwrap();
        assert!(
            text.contains("--agent run") && text.contains("project.save"),
            "{text}"
        );
    }
}
