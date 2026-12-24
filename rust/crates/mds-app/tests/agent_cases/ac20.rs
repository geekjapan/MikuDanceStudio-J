//! Videos and motions. What the pictures of a video show, and how it is stopped, is in
//! `tests/agent_render`.

use super::ac10::program;
use super::{one_model, Case, Elsewhere, Scratch};
use mds_agent::rpc::{self, Verb};
use mds_app::agent::Session;
use mds_formats::pmx::Pmx;
use mds_formats::text::PmxText;
use mds_formats::vmd::Vmd;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Instant;

pub const ELSEWHERE: &[Elsewhere] = &[];

const NO_STEREO: &str = "the output for 3D Vision is gone, and the window does not show the box";

pub const WITHOUT_EFFECT: &[Elsewhere] = &[
    Elsewhere {
        row: "IDD_AVI_OUTPUT:806",
        op: "video.record",
        why: NO_STEREO,
    },
    Elsewhere {
        row: "IDD_AVI_OUTPUT:807",
        op: "video.record",
        why: NO_STEREO,
    },
];

/// Its chunks, in this order, say what an AVI has: the rate, the size and the sound.
fn avi(out: &Value) -> ([u32; 2], [u32; 2], bool) {
    let data = std::fs::read(out["outputs"][0].as_str().unwrap()).unwrap();
    let find = |id: &[u8]| data.windows(4).position(|w| w == id).unwrap();
    let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
    let (stream, format) = (find(b"strh") + 8, find(b"strf") + 8);
    (
        [word(stream + 24), word(stream + 20)],
        [word(format + 4), word(format + 8)],
        data.windows(4).any(|w| w == b"auds"),
    )
}

pub const CASES: &[Case] = &[
    Case {
        rows: &["menu:223", "dlg:IDD_AVI_OUTPUT"],
        fields: &[
            "IDD_AVI_OUTPUT:609",
            "IDD_AVI_OUTPUT:610",
            "IDD_AVI_OUTPUT:611",
            "IDD_AVI_OUTPUT:612",
            "IDD_AVI_OUTPUT:613",
            "IDD_AVI_OUTPUT:614",
        ],
        verb: Verb::Export,
        files: &[
            "swing600.pmm",
            "chain8*",
            "morph4.pmx",
            "media/wav/pcm16_stereo_44100.wav",
        ],
        before: &[r#"{"op":"audio.set","path":"{dir}/pcm16_stereo_44100.wav"}"#],
        args: r#"{"op":"video.record","path":"{dir}/v.avi","from":10,"to":12,"fps":29.97,"size":[64,48],"wave":true,"allow_missing":true}"#,
        check: |out| {
            // The three frames from 10 to 12 take 0.1 s.
            assert_eq!((&out["state"], &out["total"]), (&json!("done"), &json!(3)));
            assert_eq!(avi(out), ([29970, 1000], [64, 48], true));
            assert_eq!(out["missing_files"], json!(["chain.png"]));
        },
        ..Case::EDIT
    },
    Case {
        fields: &["IDD_AVI_OUTPUT:628"],
        verb: Verb::Export,
        args: r#"{"op":"video.record","path":"{dir}/v","format":"png_sequence","to":2,"size":[32,32],"camera":"live","physics":"live","allow_missing":true}"#,
        check: |out| {
            let written = out["outputs"].as_array().unwrap();
            let names = written.iter().map(|p| {
                let path = Path::new(p.as_str().unwrap());
                assert!(path.exists());
                path.file_name().unwrap().to_str().unwrap()
            });
            let names: Vec<_> = names.collect();
            assert_eq!(names, ["v_00000.png", "v_00001.png", "v_00002.png"]);
        },
        ..Case::EDIT
    },
    Case {
        rows: &["menu:210"],
        verb: Verb::Export,
        args: r#"{"op":"motion.save","path":"{dir}/m","content":"model","model":"m1"}"#,
        check: |out| {
            let path = out["written"][0].as_str().unwrap();
            assert!(path.ends_with("m.vmd"));
            let vmd = Vmd::read(&std::fs::read(path).unwrap()).unwrap();
            assert_eq!(out["keys"]["bone"], json!(vmd.bones.len()));
            assert!(!vmd.bones.is_empty());
        },
        ..Case::EDIT
    },
];

fn save(session: &mut Session, more: Value) -> Value {
    let mut op = json!({ "op": "motion.save" });
    op.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    session.call(Verb::Export, &json!({ "ops": [op] }))
}

/// Which keys go into the file, at which frames, and what is told of the rest.
#[test]
fn a_motion_has_the_keys_that_were_asked_for() {
    let scratch = Scratch::new("motion", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let mut session = Session::open(
        Some(&scratch.0.join("swing600.pmm")),
        mds_formats::path::Access::within([&scratch.0]).unwrap(),
    );
    let edit = json!({ "ops": [
        { "op": "keys.set", "model": "m1", "track": "bone:#1", "keys": [
            { "frame": 40, "position": [1, 2, 3] },
            { "frame": 55, "position": [3, 2, 1] }] },
        { "op": "keys.set", "track": "camera", "keys": [{ "frame": 30, "distance": 20 }] },
        { "op": "keys.set", "track": "light", "keys": [{ "frame": 90, "direction": [0, -1, 0] }] }
    ] });
    let answer = session.call(Verb::Edit, &edit);
    assert_eq!(answer["ok"], true, "{answer}");

    let path = |n: usize| scratch.0.join(format!("{n}.vmd"));
    let read = |n: usize| Vmd::read(&std::fs::read(path(n)).unwrap()).unwrap();
    // The frames count from the first key.
    let select = json!({ "tracks": ["bone:#1", "bone:#2"], "from": 35, "to": 60 });
    let answer = save(
        &mut session,
        json!({ "path": path(0), "content": "model", "model": "m1", "select": select }),
    );
    let out = &answer["results"][0];
    assert_eq!(
        (
            &out["keys"]["bone"],
            &out["first_frame"],
            &out["last_frame"]
        ),
        (&json!(2), &json!(40), &json!(55)),
        "{answer}"
    );
    assert_eq!(out["skipped_tracks"].as_array().unwrap().len(), 1);
    let bones = read(0).bones;
    let frames: Vec<_> = bones.iter().map(|k| k.frame).collect();
    assert_eq!(frames, [0, 15]);

    let select = json!({ "tracks": ["camera", "light"], "from": 1, "to": 100 });
    let answer = save(
        &mut session,
        json!({ "path": path(1), "content": "camera", "select": select }),
    );
    let out = &answer["results"][0];
    assert_eq!(
        (
            &out["keys"]["camera"],
            &out["keys"]["light"],
            &out["first_frame"]
        ),
        (&json!(1), &json!(1), &json!(30)),
        "{answer}"
    );
    assert_eq!(read(1).cameras.unwrap().len(), 1);

    let camera = json!({ "tracks": ["camera"] });
    for (more, code, at) in [
        (
            json!({ "content": "camera", "model": "m1" }),
            "BAD_ARGS",
            "ops[0].model",
        ),
        (
            json!({ "content": "model", "model": "m1", "select": camera }),
            "BAD_ARGS",
            "ops[0].select",
        ),
        (
            json!({ "content": "camera", "select": { "tracks": ["gravity"] } }),
            "BAD_ARGS",
            "ops[0].select",
        ),
        (
            json!({ "content": "camera", "select": { "tracks": ["bone:m1/#1"] } }),
            "BAD_ARGS",
            "ops[0].select",
        ),
        (
            json!({ "content": "camera", "select": "selected" }),
            "NOT_FOUND",
            "ops[0].select",
        ),
        (
            json!({ "content": "camera", "select": { "tracks": ["camera"], "from": 9000 } }),
            "NOT_FOUND",
            "ops[0].select",
        ),
        (json!({}), "BAD_ARGS", "ops[0].content"),
    ] {
        let mut args = more.clone();
        args["path"] = json!(path(2));
        let answer = save(&mut session, args);
        let error = &answer["errors"][0];
        assert_eq!(
            (&error["code"], &error["at"]),
            (&json!(code), &json!(at)),
            "{more}: {answer}"
        );
        assert!(!path(2).exists());
    }
}

/// A VMD has 15 bytes for the name of a bone.
#[test]
fn a_name_that_does_not_fit_is_told() {
    let scratch = Scratch::new("names", &["chain8.pmx"]);
    let file = scratch.0.join("chain8.pmx");
    let mut model = Pmx::read(&std::fs::read(&file).unwrap()).unwrap();
    // 12 bytes and 16.
    for (bone, name) in [(1, "左腕捩り補助"), (2, "左腕捩り補助の先")] {
        let raw = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let text = name.into();
        model.bones[bone].name = PmxText { raw, text };
    }
    std::fs::write(&file, model.write().unwrap()).unwrap();
    let project = one_model(&scratch);
    let access = mds_formats::path::Access::within([&scratch.0]).unwrap();
    let mut session = Session::open(Some(&project), access);
    let args = json!({ "path": scratch.0.join("m.vmd"), "content": "model" });
    let answer = save(&mut session, args);
    let out = &answer["results"][0];
    let names = out["truncated_names"].to_string();
    assert!(
        names.contains("補助の先") && !names.contains("補助\""),
        "{answer}"
    );
    assert_eq!(out["warnings"][0]["code"], "NAMES_CUT");
}

/// The command line waits for the video, and so does the end of the input of the API. Where the
/// caller of an MCP server goes, its recording goes with it.
#[test]
fn a_recording_goes_the_way_of_its_caller() {
    let scratch = Scratch::new("videos", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let project = scratch.0.join("swing600.pmm");
    let (path, dir) = (project.to_str().unwrap(), scratch.0.to_str().unwrap());
    let video = |name: &str, to: u32| {
        json!({ "ops": [{ "op": "video.record", "path": scratch.0.join(name), "to": to,
            "size": [64, 48], "allow_missing": true }] })
    };
    let run = |mode: &str, more: &[&str], input: &str| {
        let there = ["--project", path, "--read-root", dir, "--write-root", dir];
        let args = [&["--agent", mode], more, &there].concat();
        let args: Vec<_> = args.into_iter().map(String::from).collect();
        program(&args, input)
    };
    let (lines, code) = run("export", &["--args", &video("cli.avi", 8).to_string()], "");
    let out = &lines[0]["results"][0];
    assert_eq!((code, &out["state"]), (0, &json!("done")), "{lines:?}");
    assert!(scratch.0.join("cli.avi").exists());

    let steps =
        json!({ "steps": [{ "export": video("run.avi", 8) }, { "export": video("run2.avi", 3) }] });
    let (lines, code) = run("run", &["-"], &steps.to_string());
    assert_eq!((lines.len(), code), (2, 0), "{lines:?}");
    assert!(scratch.0.join("run.avi").exists() && scratch.0.join("run2.avi").exists());

    // Someone takes the name while the video is written.
    let mut ops = video("late.avi", 300);
    let save = json!({ "op": "project.save", "path": scratch.0.join("saved.pmm") });
    ops["ops"].as_array_mut().unwrap().push(save);
    let (lines, code) = std::thread::scope(|threads| {
        let cli = threads.spawn(|| run("export", &["--args", &ops.to_string()], ""));
        let begun = || {
            let mut files = std::fs::read_dir(&scratch.0).unwrap();
            files.any(|file| file.unwrap().path().extension() == Some("tmp".as_ref()))
        };
        while !begun() && !cli.is_finished() {}
        std::fs::write(scratch.0.join("late.avi"), "mine").unwrap();
        cli.join().unwrap()
    });
    let answer = &lines[0];
    let error = &answer["errors"][0];
    assert_eq!(
        (code, &error["code"], &error["at"]),
        (4, &json!("OVERWRITE_DENIED"), &json!("ops[0]")),
        "{answer}"
    );
    let [failed, saved] = [0, 1].map(|i| &answer["results"][i]);
    assert_eq!(failed["state"], "failed", "{answer}");
    assert!(failed.get("outputs").is_none(), "{answer}");
    assert_eq!(answer["applied"], true);
    assert!(Path::new(saved["written"][0].as_str().unwrap()).exists());
    std::fs::remove_file(scratch.0.join("late.avi")).unwrap();

    let call = |id: u32, method: &str, params: Value| {
        let call = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        format!("{call}\n")
    };
    let (lines, code) = run("api", &[], &call(1, "export", video("api.avi", 40)));
    assert_eq!(code, 0, "{lines:?}");
    assert_eq!(lines[0]["result"]["results"][0]["job"], "j1", "{lines:?}");
    assert!(scratch.0.join("api.avi").exists());

    // What comes right behind the end of a recording finds it ended.
    let calls = [
        call(1, "export", video("stopped.avi", 9000)),
        call(2, "job", json!({ "cancel": true })),
        call(3, "export", video("next.avi", 3)),
    ];
    let (lines, code) = run("api", &[], &calls.concat());
    assert_eq!(code, 0, "{lines:?}");
    assert_eq!(lines[1]["result"]["state"], "cancelled", "{lines:?}");
    assert_eq!(lines[2]["result"]["ok"], true, "{lines:?}");
    assert!(!scratch.0.join("stopped.avi").exists() && scratch.0.join("next.avi").exists());

    let before = std::fs::read_dir(&scratch.0).unwrap().count();
    let tool = json!({ "name": "mmd_export", "arguments": video("mcp.avi", 9000) });
    let wait = json!({ "name": "mmd_job", "arguments": { "wait_s": 25 } });
    let calls = [(1, tool), (2, wait)].map(|(id, tool)| call(id, "tools/call", tool));
    let start = Instant::now();
    let (lines, code) = run("mcp", &[], &calls.concat());
    assert_eq!(code, 0, "{lines:?}");
    // What it waits for does not keep it until it is ended by force.
    assert!(start.elapsed() < rpc::GRACE, "{lines:?}");
    assert_eq!(std::fs::read_dir(&scratch.0).unwrap().count(), before);
}

/// A sequence of too many pictures is refused before their names are made, which take gigabytes.
#[cfg(target_os = "linux")]
#[test]
fn a_sequence_that_is_too_long_costs_nothing() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    let scratch = Scratch::new("long", &["swing600.pmm", "chain8*", "morph4.pmx"]);
    let mut api = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .args(["--agent", "api", "--project", "swing600.pmm"])
        .current_dir(&scratch.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let op = json!({ "op": "video.record", "path": scratch.0.join("v.png"), "to": 9_999_999,
        "size": [8, 8], "allow_missing": true });
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "export", "params": { "ops": [op] } });
    writeln!(api.stdin.as_mut().unwrap(), "{call}").unwrap();
    let mut answer = String::new();
    let mut lines = BufReader::new(api.stdout.as_mut().unwrap());
    lines.read_line(&mut answer).unwrap();
    let status = std::fs::read_to_string(format!("/proc/{}/status", api.id())).unwrap();
    drop(api.stdin.take());
    api.wait().unwrap();
    assert!(answer.contains(r#""code":"LIMIT""#), "{answer}");
    let peak = status.lines().find_map(|line| line.strip_prefix("VmHWM:"));
    let kilobytes = peak.unwrap().trim().trim_end_matches(" kB");
    assert!(
        kilobytes.parse::<u64>().unwrap() < 700_000,
        "{kilobytes} kB"
    );
}
