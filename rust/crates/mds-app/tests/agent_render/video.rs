//! `video.record` and the jobs: that a video has the pictures of `render` and of the window, and
//! that one which is stopped leaves what was asked for.

use super::models::{project, DANCER};
use super::pixels::scenes;
use super::{decode, differing, fixtures, ok, refused, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_app::record::{AviFormat, AviSettings};
use mds_doc::Command;
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::path::Path;

const SIZE: [u32; 2] = [256, 144];

/// Begins a recording. What it says at once.
fn begin(session: &mut Session, args: Value) -> Value {
    let mut op = json!({ "op": "video.record", "size": SIZE });
    op.as_object_mut()
        .unwrap()
        .extend(args.as_object().unwrap().clone());
    let answer = ok(session, Verb::Export, json!({ "ops": [op] }));
    answer["results"][0].clone()
}

/// Waits for the end of the last job.
fn ended(session: &mut Session) -> Value {
    loop {
        let answer = ok(session, Verb::Job, json!({ "wait_s": 25 }));
        if answer["state"] != "running" {
            return answer;
        }
    }
}

fn record(session: &mut Session, args: Value) -> Value {
    let began = begin(session, args);
    let answer = ended(session);
    assert_eq!(
        (&answer["state"], &answer["done"]),
        (&json!("done"), &began["total"]),
        "{answer}"
    );
    answer["result"].clone()
}

/// The names in `dir`.
fn names(dir: &Path) -> Vec<String> {
    let files = std::fs::read_dir(dir).unwrap();
    let mut names: Vec<_> = files
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn dancer() -> Scratch {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    std::fs::create_dir(dir.at("out")).unwrap();
    dir
}

/// Every frame, from the first one and from one in the middle, with the pictures before it in it
/// and with what swings.
#[test]
fn a_video_has_the_pictures_of_a_render() {
    for (name, dir) in scenes() {
        let session = &mut dir.session("dancer.pmm");
        for from in [0, 25] {
            let to = from + 6;
            let out = dir.at(&format!("out{from}"));
            std::fs::create_dir(&out).unwrap();
            let args = json!({ "path": out.join("v.png"), "from": from, "to": to });
            let result = record(session, args);
            assert_eq!(result["outputs"].as_array().unwrap().len(), 7, "{result}");
            for frame in from..=to {
                let still = out.join(format!("s{frame}.png"));
                let save = json!({ "op": "image.save", "path": still, "frame": frame,
                    "from": from, "size": SIZE });
                ok(session, Verb::Export, json!({ "ops": [save] }));
                let video = out.join(format!("v_{:05}.png", frame - from));
                let [still, video] =
                    [still, video].map(|file| decode(&std::fs::read(file).unwrap()));
                assert_eq!([video.width, video.height], SIZE);
                let off = differing(&video.rgba, &still.rgba);
                assert_eq!(off, 0, "{name}: frame {frame} from {from}");
            }
        }
    }
}

/// The scene of the window recorded by a person, for `passes` frames and then Esc, or to its end.
fn by_hand(e: &mut Editor, path: &Path, settings: &AviSettings, passes: Option<u64>) -> Vec<u8> {
    e.start_recording(settings, path).unwrap();
    let mut now = 0;
    while e.recording.is_some() && passes.is_none_or(|passes| now <= passes) {
        e.pump(now * 33).unwrap();
        now += 1;
    }
    e.stop_recording().unwrap();
    std::fs::read(path).unwrap()
}

/// The dancer without physics and with a sound: the whole file, and as much of it as there is
/// after Esc.
#[test]
fn a_video_without_physics_is_that_of_the_window() {
    let dir = dancer();
    let sound = fixtures().join("media/wav/pcm16_stereo_44100.wav");
    std::fs::copy(sound, dir.at("sound.wav")).unwrap();
    let window = || {
        let mut e = Editor::open(&dir.at("dancer.pmm")).unwrap();
        e.apply(Command::SetPhysicsMode(0)).unwrap();
        e.apply(Command::SelectCameraMode).unwrap();
        let path = dir.at("sound.wav").to_string_lossy().into_owned();
        let data = std::fs::read(&path).unwrap();
        e.apply(Command::LoadWave { path, data }).unwrap();
        assert!(e.wave.is_some());
        e
    };
    let settings = |to: i32, fps: f32| AviSettings {
        start_frame: 2,
        end_frame: to,
        fps,
        width: SIZE[0] as i32,
        height: SIZE[1] as i32,
        include_wave: true,
        format: AviFormat::UncompressedAvi,
    };
    let session = &mut dir.over(window());
    for (fps, camera, physics) in [
        (30.0, "track", "from_start"),
        (29.97, "live", "live"),
        (60.0, "live", "from_start"),
    ] {
        let want = by_hand(&mut window(), &dir.at("w.avi"), &settings(9, fps), None);
        let path = dir.at(&format!("a{fps}.avi"));
        let args = json!({ "path": path, "from": 2, "to": 9, "fps": fps, "camera": camera,
            "physics": physics });
        let result = record(session, args);
        let file = std::fs::read(&path).unwrap();
        assert!(file == want, "{fps} {camera} {physics}");
        let told = result["estimated_bytes"].as_u64().unwrap();
        let real = file.len() as u64;
        assert!((real..real + 100_000).contains(&told), "{told} for {real}");
    }

    let path = dir.at("part.avi");
    begin(session, json!({ "path": path, "from": 2, "to": 9000 }));
    while ok(session, Verb::Job, json!({}))["done"].as_u64() < Some(3) {}
    let stop = json!({ "cancel": true, "keep_partial": true });
    let answer = ok(session, Verb::Job, stop);
    let done = answer["done"].as_u64().unwrap();
    let whole = settings(9000, 30.0);
    let want = by_hand(&mut window(), &dir.at("w.avi"), &whole, Some(done));
    assert!(std::fs::read(&path).unwrap() == want, "{done} frames");
}

/// While a job runs: readings answer, nothing else begins, and the scene is as it was. Then it is
/// stopped, with and without what is done of it.
#[test]
fn a_job_can_be_watched_and_stopped() {
    let dir = dancer();
    let session = &mut dir.session("dancer.pmm");
    assert_eq!(
        ok(session, Verb::Job, json!({})),
        json!({ "ok": true, "job": null })
    );
    let base = ok(session, Verb::Read, json!({}))["base"].clone();
    let before = names(&dir.0);
    for (i, (file, keep)) in [
        ("a.avi", false),
        ("a.avi", true),
        ("b.png", true),
        ("c.png", false),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("j{}", i + 1);
        let out = dir.at("out").join(file);
        let began = begin(session, json!({ "path": out, "to": 5000 }));
        assert_eq!(
            (&began["job"], &began["state"], &began["total"]),
            (&json!(id), &json!("running"), &json!(5001)),
            "{began}"
        );
        // Neither the file nor a part of it under its name.
        let mut done = 0;
        while done < 10 {
            let answer = ok(session, Verb::Job, json!({ "job": id }));
            assert_eq!(answer["state"], "running", "{answer}");
            done = answer["done"].as_u64().unwrap();
        }
        assert!(names(&dir.at("out"))
            .iter()
            .all(|name| name.ends_with(".tmp") || name.starts_with("kept")));
        let read = ok(session, Verb::Read, json!({}));
        assert_eq!(read["base"], base);
        let seen = &read["results"][0];
        assert_eq!(
            (&seen["job"]["job"], &seen["frame"]),
            (&json!(id), &json!(0))
        );
        for (verb, args) in [
            (
                Verb::Edit,
                json!({ "ops": [{ "op": "render.size", "width": 640 }] }),
            ),
            (Verb::Edit, json!({ "ops": [{ "op": "app.quit" }] })),
            (Verb::Render, json!({})),
            (
                Verb::Export,
                json!({ "ops": [{ "op": "project.save", "path": dir.at("x.pmm") }] }),
            ),
        ] {
            assert_eq!(refused(session, verb, args).0, "RECORDING");
        }
        let answer = ok(
            session,
            Verb::Job,
            json!({ "cancel": true, "keep_partial": keep }),
        );
        assert_eq!(answer["state"], "cancelled", "{answer}");
        let done = answer["done"].as_u64().unwrap();
        assert!((10..5001).contains(&done));
        let left = names(&dir.at("out"));
        let left: Vec<_> = left
            .iter()
            .filter(|name| !name.starts_with("kept"))
            .collect();
        match (keep, file) {
            (false, _) => {
                assert!(left.is_empty(), "{left:?}");
                assert!(answer.get("result").is_none());
            }
            (true, "a.avi") => {
                assert_eq!(left, ["a.avi"]);
                assert_eq!(answer["result"]["outputs"], json!([out]));
                let size = std::fs::metadata(&out).unwrap().len();
                let frames = u64::from(SIZE[0] * SIZE[1] * 3) * done;
                assert!((frames..frames + 200_000).contains(&size));
                std::fs::rename(&out, dir.at("out/kept.avi")).unwrap();
            }
            _ => {
                assert_eq!(left.len() as u64, done);
                assert_eq!(
                    answer["result"]["outputs"].as_array().unwrap().len(),
                    20.min(done as usize)
                );
                for name in left {
                    std::fs::remove_file(dir.at("out").join(name)).unwrap();
                }
            }
        }
        // It has ended, however often it is stopped.
        let again = ok(session, Verb::Job, json!({ "cancel": true }));
        assert_eq!(again, answer);
    }
    assert_eq!(
        refused(session, Verb::Job, json!({ "job": "j1" })).0,
        "NOT_FOUND"
    );
    assert_eq!(names(&dir.0), before);
    // Nor does a session that ends leave a trace.
    begin(
        session,
        json!({ "path": dir.at("out/end.avi"), "to": 5000 }),
    );
    *session = dir.session("dancer.pmm");
    assert_eq!(names(&dir.at("out")), ["kept.avi"]);
}

/// All that is wrong is told before the recording begins, and nothing is written.
#[test]
fn a_video_that_cannot_be_is_refused_at_once() {
    let dir = dancer();
    let out = dir.at("out");
    std::fs::write(out.join("there.avi"), "mine").unwrap();
    std::fs::write(out.join("there_00004.png"), "mine").unwrap();
    let before = names(&out);
    let within = || Access::within([&out]).unwrap();
    let grants = Grants {
        read: Access::within([&dir.0]).unwrap(),
        write: within(),
        overwrite: false,
    };
    let session = &mut Session::open(Some(&dir.at("dancer.pmm")), grants);
    let video = |more: Value| {
        let mut op = json!({ "op": "video.record", "path": out.join("v.avi"), "to": 5 });
        op.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        op
    };
    for (more, code, at) in [
        (json!({ "path": out.join("v.mp4") }), "BAD_ARGS", "path"),
        (json!({ "path": out.join("no/v.avi") }), "FILE", ""),
        (json!({ "path": dir.at("v.avi") }), "PATH_DENIED", ""),
        (
            json!({ "path": out.join("there.avi") }),
            "OVERWRITE_DENIED",
            "",
        ),
        // The fifth picture of a sequence.
        (
            json!({ "path": out.join("there.png") }),
            "OVERWRITE_DENIED",
            "",
        ),
        (json!({ "from": 6 }), "BAD_ARGS", "to"),
        (json!({ "size": [8193, 8] }), "BAD_ARGS", "size"),
        (json!({ "fps": 0 }), "BAD_ARGS", "fps"),
        (json!({ "wave": true }), "BAD_ARGS", "wave"),
        (json!({ "size": [8192, 8192], "to": 9000 }), "LIMIT", ""),
        (
            json!({ "path": out.join("v.png"), "size": [8, 8], "to": 200_000 }),
            "LIMIT",
            "to",
        ),
    ] {
        let (got, place) = refused(
            session,
            Verb::Export,
            json!({ "ops": [video(more.clone())] }),
        );
        let at = format!("ops[0].{at}");
        let at = at.trim_end_matches('.');
        assert!(
            got == code && place.starts_with(at),
            "{more}: {got} {place}"
        );
    }
    let two = json!({ "ops": [video(json!({})), video(json!({ "path": out.join("w.avi") }))] });
    assert_eq!(
        refused(session, Verb::Export, two),
        ("BAD_ARGS".into(), "ops[1]".into())
    );
    assert_eq!(names(&out), before);
    assert_eq!(ok(session, Verb::Job, json!({}))["job"], Value::Null);
}

/// A file that appears under the name meanwhile stays, and the job says so.
#[test]
fn a_name_that_is_taken_meanwhile_is_not_written_over() {
    let dir = dancer();
    let session = &mut dir.session("dancer.pmm");
    let out = dir.at("out/v.avi");
    begin(session, json!({ "path": out, "to": 60 }));
    std::fs::write(&out, "mine").unwrap();
    let answer = ended(session);
    assert_eq!(
        (&answer["state"], &answer["error"]["code"]),
        (&json!("failed"), &json!("OVERWRITE_DENIED")),
        "{answer}"
    );
    assert_eq!(std::fs::read(&out).unwrap(), b"mine");
    assert_eq!(names(&dir.at("out")), ["v.avi"]);
    // It can go on after that.
    std::fs::remove_file(&out).unwrap();
    record(session, json!({ "path": out, "to": 3 }));
    // Its own file it may replace.
    record(session, json!({ "path": out, "to": 5, "overwrite": true }));
    assert_eq!(names(&dir.at("out")), ["v.avi"]);
}

/// A folder that is gone is for the caller to put right, unlike a fault of the program.
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_written_is_told_as_one() {
    let dir = dancer();
    let session = &mut dir.session("dancer.pmm");
    begin(session, json!({ "path": dir.at("out/v.png"), "to": 5000 }));
    while ok(session, Verb::Job, json!({}))["done"].as_u64() < Some(3) {}
    std::fs::rename(dir.at("out"), dir.at("gone")).unwrap();
    let answer = ended(session);
    let error = &answer["error"];
    assert_eq!(
        (&answer["state"], &error["code"], &error["retry"]),
        (&json!("failed"), &json!("FILE"), &json!("fix_args")),
        "{answer}"
    );
}

/// The project still names a sound that is gone: a video has none, and says so.
#[test]
fn a_video_without_the_lost_sound_says_so() {
    let dir = dancer();
    let sound = fixtures().join("media/wav/pcm16_stereo_44100.wav");
    std::fs::copy(sound, dir.at("sound.wav")).unwrap();
    let mut session = dir.session("dancer.pmm");
    let set = json!({ "op": "audio.set", "path": dir.at("sound.wav") });
    ok(&mut session, Verb::Edit, json!({ "ops": [set] }));
    let save = json!({ "op": "project.save", "path": dir.at("loud.pmm") });
    ok(&mut session, Verb::Export, json!({ "ops": [save] }));
    std::fs::remove_file(dir.at("sound.wav")).unwrap();

    let mut session = dir.session("loud.pmm");
    let ask = |more: Value| {
        let mut op = json!({ "op": "video.record", "path": dir.at("v.avi"), "to": 1,
            "size": SIZE });
        let more = more.as_object().unwrap().clone();
        op.as_object_mut().unwrap().extend(more);
        json!({ "ops": [op] })
    };
    let (code, at) = refused(&mut session, Verb::Export, ask(json!({})));
    assert_eq!((&*code, &*at), ("FILE", "ops[0].allow_missing"));
    let loud = json!({ "allow_missing": true, "wave": true });
    let (code, at) = refused(&mut session, Verb::Export, ask(loud));
    assert_eq!((&*code, &*at), ("BAD_ARGS", "ops[0].wave"));
    let answer = ok(
        &mut session,
        Verb::Export,
        ask(json!({ "allow_missing": true })),
    );
    let result = &session.finish(answer)["results"][0];
    assert_eq!(result["missing_files"].as_array().unwrap().len(), 1);
    let warnings = result["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|w| w["code"] == "NOT_RECORDED"),
        "{result}"
    );
}
