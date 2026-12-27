//! Two at the same scene: nothing of the person is lost, and no agent gets more than allowed.

use super::*;
use mds_app::ui::{dialog, mocap};
use mds_doc::Command;

const LIGHT: usize = 0;

fn person_lights(rig: &mut Rig, value: f32) {
    let command = Command::SetLight {
        color: [value; 3],
        direction: [0.0, -1.0, 0.0],
    };
    rig.editor.apply(command).unwrap();
}

/// The pose of a bone on the screen.
fn pose(rig: &Rig, model: usize, bone: usize) -> [f32; 3] {
    rig.editor.doc.pmm.models[model].bone_pose[bone].translation
}

fn move_bone(rig: &mut Rig, bone: u32, x: f32) {
    let command = Command::SetBonePose {
        bone,
        translation: [x, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
    };
    rig.editor.apply(Command::SelectBones(vec![bone])).unwrap();
    rig.editor.apply(command).unwrap();
}

#[test]
fn an_order_from_before_the_change_of_a_person_is_refused() {
    let mut rig = Rig::new("stale");
    rig.pass(&[]);
    let mut agent = rig.agent();
    let old = rig.read(&mut agent)["base"].clone();
    person_lights(&mut rig, 0.75);
    rig.pass(&[]);
    for params in [
        json!({ "ops": [red(0.25)] }),
        json!({ "ops": [red(0.25)], "base": old }),
    ] {
        let answer = rig.call(&mut agent, "edit", params);
        assert_eq!(code(&answer), "CONFLICT", "{answer}");
        assert_eq!(rig.light()[LIGHT], 0.75);
    }
    // What nobody has touched goes on.
    let shadow = json!({ "op": "shadow.set", "map_size": 4096 });
    assert_eq!(code(&rig.edit(&mut agent, shadow)), "ok");
    // It looks again, and then it may.
    let look = json!({ "reads": [{ "op": "scene.get", "parts": ["light"] }] });
    let base = rig.call(&mut agent, "read", look)["base"].clone();
    let params = json!({ "ops": [red(0.25)], "base": base });
    assert_eq!(code(&rig.call(&mut agent, "edit", params)), "ok");
    assert_eq!(rig.light(), [0.25, 0.0, 0.0]);
}

#[test]
fn a_single_call_goes_by_its_base() {
    let mut rig = Rig::new("once");
    rig.pass(&[]);
    let once = || json!({ "once": true });
    let mut read = rig.guest(once());
    let base = rig.read(&mut read)["base"].clone();
    drop(read);
    // Another project than the one that the caller thinks of may be open.
    let mut blind = rig.guest(once());
    let answer = rig.edit(&mut blind, red(0.25));
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    let with = |value| json!({ "ops": [red(value)], "base": base.clone() });
    let mut first = rig.guest(once());
    assert_eq!(code(&rig.call(&mut first, "edit", with(0.25))), "ok");
    // Its own edit is no news to the next one of its kind.
    let mut second = rig.guest(once());
    assert_eq!(code(&rig.call(&mut second, "edit", with(0.5))), "ok");
    // An edit beside what the person does is no look at it: the base of its answer says no more.
    person_lights(&mut rig, 0.75);
    let shadow = json!({ "op": "shadow.set", "map_size": 4096 });
    let mut third = rig.guest(once());
    let params = json!({ "ops": [shadow], "base": base });
    let answer = rig.call(&mut third, "edit", params);
    assert_eq!(code(&answer), "ok", "{answer}");
    for base in [&base, &answer["base"]] {
        let mut next = rig.guest(once());
        let params = json!({ "ops": [red(0.25)], "base": base });
        let answer = rig.call(&mut next, "edit", params);
        assert_eq!(code(&answer), "CONFLICT", "{answer}");
    }
    assert_eq!(rig.light()[LIGHT], 0.75);
}

#[test]
fn nothing_is_written_into_another_project() {
    let mut rig = Rig::new("another");
    rig.pass(&[]);
    let mut agent = rig.agent();
    let base = rig.read(&mut agent)["base"].clone();
    assert_eq!(code(&rig.edit(&mut agent, red(0.25))), "ok");
    // The person opens another one.
    let another = Editor::open(&rig.scratch.0.join("camera3.pmm")).unwrap();
    rig.editor.adopt(another).unwrap();
    rig.pass(&[]);
    let before = rig.light();
    let mut again = rig.agent();
    let save = json!({ "op": "project.save", "path": rig.scratch.0.join("new.pmm") });
    for agent in [&mut agent, &mut again] {
        for params in [
            json!({ "ops": [red(0.5)] }),
            json!({ "ops": [red(0.5)], "base": base }),
        ] {
            let answer = rig.call(agent, "edit", params);
            assert_eq!(code(&answer), "CONFLICT", "{answer}");
        }
        let answer = rig.call(agent, "export", json!({ "ops": [save.clone()] }));
        assert_eq!(code(&answer), "CONFLICT", "{answer}");
    }
    assert_eq!(rig.light(), before);
    assert!(!rig.scratch.0.join("new.pmm").exists());
    rig.read(&mut again);
    assert_eq!(code(&rig.edit(&mut again, red(0.5))), "ok");
}

#[test]
fn the_drag_of_a_person_is_whole() {
    let mut rig = Rig::new("drag");
    rig.pass(&[]);
    let mut agent = rig.agent();
    let mut other = rig.agent();
    for agent in [&mut agent, &mut other] {
        rig.read(agent);
    }
    rig.pass(&[button(true)]);
    person_lights(&mut rig, 0.1);
    agent.send("edit", json!({ "ops": [red(0.25)] }));
    other.send(
        "edit",
        json!({ "ops": [{ "op": "shadow.set", "map_size": 4096 }] }),
    );
    for step in 2..9 {
        rig.pass(&[]);
        person_lights(&mut rig, step as f32 / 10.0);
        rig.waits(&agent);
    }
    assert!(other.answers.try_recv().is_err());
    rig.pass(&[button(false)]);
    // The one would undo what the person did with the button, the other does not touch it.
    let answer = rig.answer(&agent);
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    assert_eq!(code(&rig.answer(&other)), "ok");
    assert_eq!(rig.light()[LIGHT], 0.8);
}

#[test]
fn a_key_of_the_person_comes_before_the_edit_of_the_same_moment() {
    let ctrl = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    let undo = key(egui::Key::Z, ctrl);
    let mut rig = Rig::new("undo");
    rig.editor.apply(Command::SelectModel(0)).unwrap();
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let to = |x: f64| {
        json!({ "op": "pose.set", "model": "m1",
            "bones": [{ "bone": "#1", "position": [x, 0.0, 0.0] }] })
    };

    // The person moves a bone, then an agent moves it, too. One Ctrl+Z takes back one of them.
    let rest = {
        let mut alone = Rig::new("undo-alone");
        alone.editor.apply(Command::SelectModel(0)).unwrap();
        move_bone(&mut alone, 1, 0.5);
        move_bone(&mut alone, 1, 1.0);
        alone.pass(&undo);
        pose(&alone, 0, 1)
    };
    move_bone(&mut rig, 1, 0.5);
    move_bone(&mut rig, 1, 1.0);
    rig.read(&mut agent);
    let look = json!({ "reads": [{ "op": "pose.get", "source": "edited", "model": "m1" }] });
    let look = rig.call(&mut agent, "read", look);
    assert_eq!(code(&look), "ok", "{look}");
    let answer = rig.edit(&mut agent, to(2.0));
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(pose(&rig, 0, 1)[0], 2.0);
    rig.pass(&undo);
    assert_eq!(pose(&rig, 0, 1)[0], 1.0);
    // It does not know that yet.
    let answer = rig.edit(&mut agent, to(3.0));
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    let answer = rig.edit(&mut agent, json!({ "op": "history.undo", "model": "m1" }));
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    assert_eq!(pose(&rig, 0, 1)[0], 1.0);
    rig.pass(&undo);
    assert_eq!(pose(&rig, 0, 1), rest);

    // An edit that comes in the pass of the key waits for the next one, and is late then.
    let look = json!({ "reads": [{ "op": "pose.get", "source": "edited", "model": "m1" }] });
    move_bone(&mut rig, 1, 1.0);
    let look = rig.call(&mut agent, "read", look);
    assert_eq!(code(&look), "ok", "{look}");
    agent.send("edit", json!({ "ops": [to(4.0)] }));
    std::thread::sleep(Duration::from_millis(100));
    rig.pass(&undo);
    let answer = rig.answer(&agent);
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    assert_eq!(pose(&rig, 0, 1), rest);
}

#[test]
fn an_edit_leaves_the_person_where_they_are() {
    let mut rig = Rig::new("place");
    rig.pass(&[]);
    rig.editor.apply(Command::SelectModel(0)).unwrap();
    rig.editor.seek(12).unwrap();
    move_bone(&mut rig, 2, 1.5);
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let place = |rig: &Rig| {
        let doc = &rig.editor.doc;
        (
            doc.pmm.timeline.current_frame,
            doc.selected_model().map(|m| m.slot),
            doc.pmm.models[0].selection.clone(),
            pose(rig, 0, 2),
            doc.pmm.view.clone(),
        )
    };
    let before = place(&rig);
    let load = json!({ "op": "model.load", "path": rig.scratch.0.join("morph4.pmx"), "as": "new" });
    for op in [
        load,
        json!({ "op": "camera.set", "position": [1.0, 2.0, 3.0], "frame": 30 }),
        json!({ "op": "model.set", "model": "new", "visible": false }),
    ] {
        let answer = rig.edit(&mut agent, op);
        assert_eq!(code(&answer), "ok", "{answer}");
        rig.pass(&[]);
        assert_eq!(format!("{:?}", place(&rig)), format!("{before:?}"));
    }
}

#[test]
fn an_open_window_keeps_what_it_holds() {
    let select = json!({ "op": "selection.set", "target": "camera",
        "discard_unregistered": true });
    let gravity = json!({ "op": "physics.set", "gravity": { "acceleration": 5.0 } });
    let camera = json!({ "op": "camera.set", "distance": 30.0, "frame": 3 });
    let edge = json!({ "op": "model.set", "model": "m1", "edge_thickness": 1.5 });
    let other = json!({ "op": "model.set", "model": "m2", "edge_thickness": 1.5 });
    let color = json!({ "op": "display.set", "outline_color": [1.0, 0.0, 0.0] });
    let shadow = json!({ "op": "display.set", "ground_shadow_brightness": 0.25 });
    let load = |rig: &Rig| json!({ "op": "model.load", "path": rig.scratch.0.join("chain8.pmd") });
    for (window, name, holds, free) in [
        ("menu:266", "重力設定", Some(&gravity), &camera),
        ("menu:253", "エッジ太さ設定", Some(&edge), &other),
        ("menu:253", "エッジ太さ設定", Some(&select), &gravity),
        ("menu:286", "エッジ色", Some(&color), &edge),
        (
            "dlg:IDD_GROUND_SHADOW_COLOR",
            "地面影色設定",
            Some(&shadow),
            &color,
        ),
        (
            "dlg:IDD_OUTSIDE_PARENT",
            "外部親設定",
            Some(&select),
            &gravity,
        ),
        ("dlg:IDD_OUTSIDE_PARENT", "外部親設定", None, &gravity),
        (
            "dlg:IDD_ENGLISH_NAMES",
            "英語名編集",
            Some(&select),
            &gravity,
        ),
        (
            "dlg:IDD_PHYSICS_MODEL",
            "物理演算モデル",
            Some(&select),
            &gravity,
        ),
        (
            "dlg:IDD_MME_MAPPING",
            "エフェクトファイル割り当て",
            None,
            &gravity,
        ),
    ] {
        let mut rig = Rig::new("windows");
        rig.editor
            .load_model(&rig.scratch.0.join("morph4.pmx"))
            .unwrap();
        rig.editor.apply(Command::SelectModel(0)).unwrap();
        rig.pass(&[]);
        let mut agent = rig.agent();
        rig.read(&mut agent);
        rig.person(window);
        rig.pass(&[]);
        let holds = holds.cloned().unwrap_or_else(|| load(&rig));
        let answer = rig.edit(&mut agent, holds.clone());
        assert_eq!(code(&answer), "UI_BUSY", "{window}: {answer}");
        assert!(message(&answer).contains(name), "{window}: {answer}");
        let answer = rig.edit(&mut agent, free.clone());
        assert_eq!(code(&answer), "ok", "{window}: {answer}");
        if dialog::current(&rig.egui).is_some() {
            rig.with(|_, ctx| dialog::cancel(ctx));
            rig.read(&mut agent);
            let answer = rig.edit(&mut agent, holds);
            assert_eq!(code(&answer), "ok", "{window}: {answer}");
        }
    }
}

#[test]
fn an_open_window_keeps_what_it_holds_from_a_way_back() {
    let gravity = json!({ "op": "physics.set", "gravity": { "acceleration": 5.0 } });
    let edge = json!({ "op": "model.set", "model": "m1", "edge_thickness": 1.5 });
    let new = json!({ "op": "project.new", "discard_unsaved": true });
    for (window, name, holds) in [
        ("menu:266", "重力設定", &gravity),
        ("menu:253", "エッジ太さ設定", &edge),
        ("menu:266", "重力設定", &new),
    ] {
        let mut rig = Rig::new("back");
        rig.editor.apply(Command::SelectModel(0)).unwrap();
        rig.pass(&[]);
        let mut agent = rig.agent();
        rig.read(&mut agent);
        // The later one is not of the window.
        let steps = [holds, &red(0.25)].map(|op| {
            let answer = rig.edit(&mut agent, op.clone());
            assert_eq!(code(&answer), "ok", "{window}: {answer}");
            let before = answer["revision"].as_u64().unwrap() - 1;
            json!({ "op": "history.restore", "revision": before })
        });
        let [both, light] = steps;
        rig.person(window);
        rig.pass(&[]);
        let answer = rig.edit(&mut agent, both.clone());
        assert_eq!(code(&answer), "UI_BUSY", "{window}: {answer}");
        assert!(message(&answer).contains(name), "{window}: {answer}");
        assert_eq!(rig.light()[LIGHT], 0.25);
        let answer = rig.edit(&mut agent, light);
        assert_eq!(code(&answer), "ok", "{window}: {answer}");
        if dialog::current(&rig.egui).is_some() {
            rig.with(|_, ctx| dialog::cancel(ctx));
            let answer = rig.edit(&mut agent, both);
            assert_eq!(code(&answer), "ok", "{window}: {answer}");
        }
    }
}

#[test]
fn a_guest_gets_no_more_than_the_window_allows() {
    let mut rig = Rig::new("roots");
    let dir = rig.scratch.0.clone();
    let inner = dir.join("inner");
    std::fs::create_dir(&inner).unwrap();
    std::fs::copy(dir.join("morph4.pmx"), inner.join("in.pmx")).unwrap();
    rig.pass(&[]);
    let load = |path: PathBuf| json!({ "op": "model.load", "path": path });
    let save = |path: PathBuf| json!({ "ops": [{ "op": "project.save", "path": path }] });
    for (roots, outer_read, inner_read) in [
        (json!(null), "ok", "ok"),
        // More than the window gives.
        (json!([dir.parent().unwrap()]), "ok", "ok"),
        (json!([inner]), "PATH_DENIED", "ok"),
        // Somewhere else.
        (
            json!([env!("CARGO_MANIFEST_DIR")]),
            "PATH_DENIED",
            "PATH_DENIED",
        ),
        (json!([]), "PATH_DENIED", "PATH_DENIED"),
    ] {
        let mut agent = rig.guest(json!({ "read_roots": roots, "write_roots": roots }));
        rig.read(&mut agent);
        let outside = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = outside.join("../../../tests/fixtures/rust/morph4.pmx");
        for (path, wanted) in [
            (fixture.canonicalize().unwrap(), "PATH_DENIED"),
            (dir.join("morph4.pmx"), outer_read),
            (inner.join("in.pmx"), inner_read),
        ] {
            let answer = rig.edit(&mut agent, load(path));
            assert_eq!(code(&answer), wanted, "{roots}: {answer}");
        }
        for (path, wanted) in [
            (std::env::temp_dir().join("mds-live-out.pmm"), "PATH_DENIED"),
            (dir.join("out.pmm"), outer_read),
            (inner.join("out.pmm"), inner_read),
        ] {
            let answer = rig.call(&mut agent, "export", save(path.clone()));
            assert_eq!(code(&answer), wanted, "{roots}: {answer}");
            assert_eq!(path.exists(), wanted == "ok");
            // The next one would not write over it, nor over the effects beside it.
            for name in [path.with_extension("emm"), path] {
                let _ = std::fs::remove_file(name);
            }
        }
    }
}

#[test]
fn a_file_that_no_agent_wrote_stays() {
    let mut rig = Rig::new("overwrite");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let save = |name: &str, rig: &Rig| {
        json!({ "ops": [{ "op": "project.save", "path": rig.scratch.0.join(name),
            "overwrite": true }] })
    };
    let before = std::fs::read(rig.scratch.0.join("camera3.pmm")).unwrap();
    let params = save("camera3.pmm", &rig);
    let answer = rig.call(&mut agent, "export", params);
    assert_eq!(code(&answer), "OVERWRITE_DENIED", "{answer}");
    let after = std::fs::read(rig.scratch.0.join("camera3.pmm")).unwrap();
    assert!(before == after);
    // What one call wrote, the next may write over.
    for _ in 0..2 {
        let mut agent = rig.guest(json!({ "once": true }));
        let base = rig.read(&mut agent)["base"].clone();
        let mut params = save("mine.pmm", &rig);
        params["base"] = base;
        let answer = rig.call(&mut agent, "export", params);
        assert_eq!(code(&answer), "ok", "{answer}");
    }
}

#[test]
fn unsaved_work_of_a_person_is_not_thrown_away() {
    for (discard, told) in [(false, "DISCARD_DENIED"), (true, "ok")] {
        for op in ["project.new", "project.open", "app.quit"] {
            let mut rig = Rig::allowing(
                "discard",
                Allows {
                    discard,
                    ..NOTHING_MORE
                },
            );
            rig.pass(&[]);
            person_lights(&mut rig, 0.75);
            rig.editor.modified = true;
            let mut agent = rig.agent();
            rig.read(&mut agent);
            let mut call = json!({ "op": op });
            if op == "project.open" {
                call["path"] = json!(rig.scratch.0.join("camera3.pmm"));
            }
            let answer = rig.edit(&mut agent, call.clone());
            assert_eq!(code(&answer), "NEEDS_CONFIRMATION", "{op}: {answer}");
            call["discard_unsaved"] = true.into();
            let answer = rig.edit(&mut agent, call);
            assert_eq!(code(&answer), told, "{op}: {answer}");
            for _ in 0..3 {
                rig.pass(&[]);
            }
            let closes = discard && op == "app.quit";
            assert_eq!((rig.closed, rig.asked), (closes, 0), "{op}");
            assert_eq!(
                rig.light()[LIGHT] == 0.75,
                !discard || op == "app.quit",
                "{op}"
            );
        }
    }
}

#[test]
fn a_window_that_did_not_close_still_can() {
    let allows = Allows {
        discard: true,
        ..NOTHING_MORE
    };
    let mut rig = Rig::allowing("quit", allows);
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let quit = json!({ "op": "app.quit", "discard_unsaved": true });
    // Something changes before the window is gone: then it asks, and the person cancels.
    for round in 1..3 {
        person_lights(&mut rig, 0.5 + round as f32 / 8.0);
        rig.editor.modified = true;
        rig.read(&mut agent);
        // The reply can arrive after the next pass has already handled Close.
        agent.send("edit", json!({ "ops": [quit] }));
        let end = Instant::now() + SOON;
        while !rig.closes {
            rig.pass(&[]);
            assert!(Instant::now() < end, "no close command");
        }
        person_lights(&mut rig, 0.1);
        assert_eq!(code(&rig.answer(&agent)), "ok");
        for _ in 0..3 {
            rig.pass(&[]);
        }
        assert_eq!((rig.closed, rig.asked), (false, round));
    }
    // That says nothing of what the person does later.
    rig.closes = true;
    for _ in 0..3 {
        rig.pass(&[]);
    }
    assert_eq!((rig.closed, rig.asked), (false, 3));
    assert_eq!(code(&rig.edit(&mut agent, quit)), "ok");
    for _ in 0..3 {
        rig.pass(&[]);
    }
    assert_eq!((rig.closed, rig.asked), (true, 3));
}

fn film(rig: &Rig, last: u32) -> Value {
    json!({ "ops": [{ "op": "video.record", "path": rig.scratch.0.join("film.avi"),
        "to": last, "size": [32, 18], "allow_missing": true }] })
}

#[test]
fn a_recording_ends_while_the_window_is_hidden() {
    if mds_render::Gpu::new().unwrap().is_none() {
        eprintln!("SKIP: no wgpu adapter");
        return;
    }
    let mut rig = Rig::new("hidden-film");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    rig.hidden = true;
    let params = film(&rig, 90);
    let answer = rig.call(&mut agent, "export", params);
    assert_eq!(code(&answer), "ok", "{answer}");
    let done = rig.call(&mut agent, "job", json!({ "wait_s": 25 }));
    assert_eq!(
        (&done["state"], &done["done"]),
        (&json!("done"), &json!(91)),
        "{done}"
    );
    // The one of the person goes on, too: nobody else makes its passes.
    rig.hidden = false;
    rig.pass(&[]);
    let settings = mds_app::record::AviSettings {
        start_frame: 0,
        end_frame: 90,
        fps: 30.0,
        width: 32,
        height: 18,
        include_wave: false,
        format: mds_app::record::AviFormat::PngSequence,
    };
    let path = rig.scratch.0.join("own.png");
    rig.editor.start_recording(&settings, &path).unwrap();
    rig.hidden = true;
    let end = Instant::now() + SOON;
    while rig.editor.recording.is_some() {
        rig.pass(&[]);
        assert!(Instant::now() < end, "it stands still");
    }
    assert!(mds_app::record::png_path(&path, 90).exists());
}

#[test]
fn a_stop_overtakes_what_waits_before_it() {
    if mds_render::Gpu::new().unwrap().is_none() {
        eprintln!("SKIP: no wgpu adapter");
        return;
    }
    let mut rig = Rig::new("stop");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let params = film(&rig, 100_000);
    let answer = rig.call(&mut agent, "export", params);
    let job = answer["results"][0]["job"].clone();
    assert!(job.is_string(), "{answer}");
    rig.pass(&[button(true)]);
    agent.send("edit", json!({ "ops": [red(0.25)] }));
    rig.waits(&agent);
    agent.send("read", json!({}));
    rig.waits(&agent);
    let began = Instant::now();
    agent.send("job", json!({ "job": job, "cancel": true }));
    let answer = rig.answer(&agent);
    assert_eq!(answer["state"], "cancelled", "{answer}");
    assert!(began.elapsed() < Duration::from_secs(5));
    rig.waits(&agent);
    rig.pass(&[button(false)]);
    // In the order they came.
    let answers = [(); 2].map(|()| rig.answer(&agent));
    let edited = answers.each_ref().map(|answer| answer["applied"] == true);
    assert_eq!(edited, [true, false], "{answers:?}");
    assert!(!rig.scratch.0.join("film.avi").exists());
}

#[test]
fn the_person_has_the_last_word() {
    let mut rig = Rig::new("word");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let first = rig.light();
    assert_eq!(code(&rig.edit(&mut agent, red(0.25))), "ok");
    assert_eq!(code(&rig.edit(&mut agent, red(0.5))), "ok");
    // One edit at a time.
    rig.with(|live, ctx| live.take_back(ctx));
    assert_eq!(rig.light()[LIGHT], 0.25, "{}", rig.status);
    rig.with(|live, ctx| live.take_back(ctx));
    assert_eq!(rig.light(), first, "{}", rig.status);
    let status = rig.status.clone();
    rig.with(|live, ctx| live.take_back(ctx));
    assert_eq!((rig.light(), &rig.status), (first, &status));
    // What the person did after it stays.
    let look = json!({ "reads": [{ "op": "scene.get", "parts": ["light"] }] });
    assert_eq!(code(&rig.call(&mut agent, "read", look)), "ok");
    assert_eq!(code(&rig.edit(&mut agent, red(0.5))), "ok");
    person_lights(&mut rig, 0.75);
    rig.with(|live, ctx| live.take_back(ctx));
    assert_eq!(rig.light()[LIGHT], 0.75);
    assert_ne!(rig.status, status);

    let doors = rig.scratch.doors();
    let port = endpoint::running(&doors).unwrap()[0].port;
    let reaches = || std::net::TcpStream::connect(("127.0.0.1", port)).is_ok();
    assert!(reaches());
    agent.send("edit", json!({ "ops": [red(0.25)] }));
    rig.with(|live, ctx| live.disconnect(ctx));
    assert!(!reaches(), "the port is still open");
    rig.pass(&[]);
    assert!(agent.answers.recv_timeout(SOON).is_err());
    assert_eq!(rig.light()[LIGHT], 0.75);
    assert!(endpoint::running(&doors).unwrap().is_empty());
}

/// The button is the person's: what it takes back is news to the agent, whose edit it was.
#[test]
fn an_order_from_before_the_way_back_of_the_person_is_refused() {
    let center = json!({ "tracks": ["bone:センター"] });
    let pose = json!({ "op": "pose.set", "model": "m1", "frame": 10,
        "bones": [{ "bone": "センター", "position": [1.0, 0.0, 0.0] }] });
    let scale = json!({ "op": "keys.scale", "model": "m1", "select": center,
        "position": { "add": [1, 0, 0] } });
    let camera = |x: f64| json!({ "op": "camera.set", "position": [x, null, null] });
    let load = json!({ "op": "model.load" });
    let new = json!({ "op": "project.new", "discard_unsaved": true });
    let light = json!([{ "op": "scene.get", "parts": ["light"] }]);
    let keys = json!([{ "op": "keys.get", "model": "m1", "select": center }]);
    // With what one who stays has to read for the next edit. No reading but its base tells of a
    // place in the list that is empty again.
    for (first, next, reads) in [
        (red(0.25), red(0.5), Some(&light)),
        (pose, scale, Some(&keys)),
        (
            camera(1.5),
            camera(2.5),
            Some(&json!([{ "op": "camera.get" }])),
        ),
        (load.clone(), load, None),
        (new, red(0.5), Some(&light)),
    ] {
        // One who stays, with and without the base of the last answer, and those of one call each.
        for (stays, based) in [(true, false), (true, true), (false, true)] {
            println!("{first}, stays {stays}, based {based}");
            let allows = Allows {
                discard: true,
                ..NOTHING_MORE
            };
            let mut rig = Rig::allowing("took", allows);
            rig.pass(&[]);
            let [first, next] = [&first, &next].map(|op| {
                let mut op = op.clone();
                if op["op"] == "model.load" {
                    op["path"] = json!(rig.scratch.0.join("morph4.pmx"));
                }
                op
            });
            let mut asker = Asker::new(&mut rig, stays);
            let answer = asker.call(&mut rig, "edit", json!({ "ops": [first] }));
            assert_eq!(code(&answer), "ok", "{answer}");
            asker.base = answer["base"].clone();
            let again = json!({ "op": "history.restore", "revision": answer["revision"] });
            rig.with(|live, ctx| live.take_back(ctx));
            rig.pass(&[]);
            let was = rig.editor.revision();
            for op in [&next, &again] {
                let mut params = json!({ "ops": [op] });
                if based {
                    params["base"] = asker.base.clone();
                }
                let answer = asker.call(&mut rig, "edit", params);
                assert_eq!(code(&answer), "CONFLICT", "{op}: {answer}");
            }
            assert_eq!(rig.editor.revision(), was);
            // It looks again, and then it may.
            let params = json!({ "reads": reads.unwrap_or(&light) });
            let answer = asker.call(&mut rig, "read", params);
            assert_eq!(code(&answer), "ok", "{answer}");
            let base = answer["base"].clone();
            let mut params = json!({ "ops": [next] });
            if based || reads.is_none() {
                params["base"] = base.clone();
            }
            asker.base = base;
            let answer = asker.call(&mut rig, "edit", params);
            assert_eq!(code(&answer), "ok", "{answer}");
        }
    }
}

/// An agent that knows of it can bring its edit back.
#[test]
fn what_the_person_took_back_can_come_again() {
    for stays in [true, false] {
        let mut rig = Rig::new("again");
        rig.pass(&[]);
        let mut asker = Asker::new(&mut rig, stays);
        let load = json!({ "op": "model.load", "path": rig.scratch.0.join("morph4.pmx") });
        let params = json!({ "ops": [red(0.25), load], "base": asker.base });
        let answer = asker.call(&mut rig, "edit", params);
        assert_eq!(code(&answer), "ok", "{answer}");
        let models = rig.editor.doc.pmm.models.len();
        rig.with(|live, ctx| live.take_back(ctx));
        assert_eq!(rig.editor.doc.pmm.models.len(), models - 1);
        asker.look(&mut rig);
        let again = json!({ "op": "history.restore", "revision": answer["revision"] });
        let params = json!({ "ops": [again], "base": asker.base });
        let answer = asker.call(&mut rig, "edit", params);
        assert_eq!(answer["results"][0]["restored"], 1, "{answer}");
        assert_eq!(rig.light()[LIGHT], 0.25);
        assert_eq!(rig.editor.doc.pmm.models.len(), models);
        // It is an edit of the agent again.
        rig.with(|live, ctx| live.take_back(ctx));
        assert_ne!(rig.light()[LIGHT], 0.25, "{}", rig.status);
        assert_eq!(rig.editor.doc.pmm.models.len(), models - 1);
    }
}

#[test]
fn one_sensor_is_not_for_two() {
    let mut rig = Rig::new("mocap");
    rig.editor.apply(Command::SelectModel(0)).unwrap();
    mocap::update(&rig.egui, |s| s.virtual_kinect = true);
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let start = json!({ "op": "mocap.start", "source": "virtual", "model": "m1" });
    let stop = json!({ "op": "mocap.stop" });
    rig.person("menu:291");
    rig.pass(&[]);
    assert!(mocap::state(&rig.egui).tracking);
    let answer = rig.edit(&mut agent, start.clone());
    assert_eq!(code(&answer), "RECORDING", "{answer}");
    // The recording of the person is not the agent's to end.
    rig.person("menu:292");
    let answer = rig.edit(&mut agent, stop.clone());
    assert_eq!(code(&answer), "RECORDING", "{answer}");
    rig.person("menu:292");
    let answer = rig.edit(&mut agent, stop.clone());
    assert_eq!(answer["results"][0]["stopped"], true, "{answer}");
    assert!(!mocap::state(&rig.egui).kinect);

    rig.read(&mut agent);
    let mut start = start;
    start["discard_unregistered"] = true.into();
    let answer = rig.edit(&mut agent, start);
    assert_eq!(code(&answer), "ok", "{answer}");
    let record = json!({ "op": "mocap.record", "start_frame": 700, "countdown_ms": 0 });
    let answer = rig.edit(&mut agent, record);
    assert_eq!(code(&answer), "ok", "{answer}");
    let end = Instant::now() + SOON;
    while !mocap::state(&rig.egui).tracking {
        rig.pass(&[]);
        assert!(Instant::now() < end);
    }
    for row in ["menu:291", "menu:292"] {
        let e = rig.with(|_, ctx| mds_app::actions::run(ctx, row));
        assert!(e.is_err_and(|e| e.contains("AI")), "{row}");
    }
    let answer = rig.edit(&mut agent, stop);
    assert!(
        answer["results"][0]["registered"]["keys"].as_u64() > Some(0),
        "{answer}"
    );
}

/// One who stays, or one of those who come for one call each and go by `base`.
struct Asker {
    stays: Option<Agent>,
    base: Value,
}

impl Asker {
    fn new(rig: &mut Rig, stays: bool) -> Asker {
        let mut asker = Asker {
            stays: stays.then(|| rig.agent()),
            base: Value::Null,
        };
        asker.look(rig);
        asker
    }

    fn call(&mut self, rig: &mut Rig, verb: &str, mut params: Value) -> Value {
        if let Some(agent) = &mut self.stays {
            return rig.call(agent, verb, params);
        }
        if verb == "edit" {
            params["base"] = self.base.clone();
        }
        let mut agent = rig.guest(json!({ "once": true }));
        rig.call(&mut agent, verb, params)
    }

    fn look(&mut self, rig: &mut Rig) {
        let answer = self.call(rig, "read", json!({}));
        assert_eq!(code(&answer), "ok", "{answer}");
        self.base = answer["base"].clone();
    }

    /// An edit after which it goes by the base of the answer.
    fn edit(&mut self, rig: &mut Rig, op: Value) {
        let answer = self.call(rig, "edit", json!({ "ops": [op] }));
        assert_eq!(code(&answer), "ok", "{answer}");
        self.base = answer["base"].clone();
    }

    /// The X of the key of the center of the first model at `frame`.
    fn key(&mut self, rig: &mut Rig, frame: u32) -> Option<f64> {
        let select = json!({ "tracks": ["bone:センター"], "frames": [frame] });
        let read = json!({ "op": "keys.get", "model": "m1", "select": select });
        let answer = self.call(rig, "read", json!({ "reads": [read] }));
        assert_eq!(code(&answer), "ok", "{answer}");
        answer["results"][0]["tracks"][0]["keys"][0]["position"][0].as_f64()
    }
}

/// The person registers the center of the first model at `frame`.
fn person_registers(rig: &mut Rig, frame: u32, x: f32) {
    rig.editor.apply(Command::SelectModel(0)).unwrap();
    rig.editor.seek(frame).unwrap();
    let bones = &rig.editor.doc.pmm.models[0].bone_names;
    let center = bones.iter().position(|b| b.text == "センター").unwrap();
    move_bone(rig, center as u32, x);
    rig.editor.apply(Command::RegisterBoneKeys).unwrap();
}

#[test]
fn a_recorded_motion_does_not_replace_the_keys_of_the_person() {
    for stays in [true, false] {
        for person in [true, false] {
            println!("stays {stays}, person {person}");
            let mut rig = Rig::new("motion");
            rig.pass(&[]);
            let mut asker = Asker::new(&mut rig, stays);
            let start = json!({ "op": "mocap.start", "source": "virtual", "model": "m1" });
            asker.edit(&mut rig, start);
            let record = json!({ "op": "mocap.record", "start_frame": 0, "countdown_ms": 0 });
            asker.edit(&mut rig, record);
            if person {
                person_registers(&mut rig, 10, 7.5);
            }
            // To look at it meanwhile stops nothing.
            assert_eq!(asker.key(&mut rig, 10).is_some(), person);
            let end = Instant::now() + SOON;
            loop {
                let answer = asker.call(&mut rig, "job", json!({}));
                if answer["done"].as_u64() > Some(20) {
                    break;
                }
                assert!(Instant::now() < end, "{answer}");
            }
            let stop = json!({ "cancel": true, "keep_partial": true });
            let answer = asker.call(&mut rig, "job", stop);
            if person {
                assert_eq!(answer["state"], "failed", "{answer}");
                assert_eq!(answer["error"]["code"], "CONFLICT", "{answer}");
                assert_eq!(asker.key(&mut rig, 10), Some(7.5));
                assert_eq!(asker.key(&mut rig, 11), None);
                continue;
            }
            assert_eq!(answer["state"], "done", "{answer}");
            // The keys are its own: it need not look at them before it goes on.
            for frame in [0, 10, 100] {
                let pose = json!({ "op": "pose.set", "model": "m1", "frame": frame,
                    "bones": [{ "bone": "センター", "position": [1.0, 0.0, 0.0] }] });
                asker.edit(&mut rig, pose);
                assert_eq!(asker.key(&mut rig, frame), Some(1.0));
            }
        }
    }
}

#[test]
fn what_another_call_did_is_no_look_at_the_person() {
    let mut rig = Rig::new("others");
    rig.pass(&[]);
    let pose = |frame: u32| {
        json!({ "ops": [{ "op": "pose.set", "model": "m1", "frame": frame,
            "bones": [{ "bone": "センター", "position": [1.0, 0.0, 0.0] }] }] })
    };
    let mut first = Asker::new(&mut rig, false);
    person_registers(&mut rig, 10, 7.5);
    let answer = first.call(&mut rig, "edit", pose(10));
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    let mut second = Asker::new(&mut rig, false);
    for frame in [20, 21] {
        let answer = second.call(&mut rig, "edit", pose(frame));
        assert_eq!(code(&answer), "ok", "{answer}");
        let answer = first.call(&mut rig, "edit", pose(10));
        assert_eq!(code(&answer), "CONFLICT", "{answer}");
        assert_eq!(first.key(&mut rig, 10), Some(7.5));
    }
}

#[test]
fn a_model_that_came_with_the_last_call_can_be_used() {
    let mut rig = Rig::new("came");
    rig.pass(&[]);
    let mut asker = Asker::new(&mut rig, false);
    let load = json!({ "op": "model.load", "path": rig.scratch.0.join("morph4.pmx") });
    let answer = asker.call(&mut rig, "edit", json!({ "ops": [load] }));
    assert_eq!(code(&answer), "ok", "{answer}");
    let model = answer["results"][0]["model"].clone();
    // Still by the base from before.
    let hide = json!({ "op": "model.set", "model": model, "visible": false });
    let answer = asker.call(&mut rig, "edit", json!({ "ops": [hide] }));
    assert_eq!(code(&answer), "ok", "{answer}");
}

#[test]
fn who_waits_for_a_job_hears_of_that_one() {
    if mds_render::Gpu::new().unwrap().is_none() {
        eprintln!("SKIP: no wgpu adapter");
        return;
    }
    let mut rig = Rig::new("jobs");
    rig.pass(&[]);
    // The window comes to it before the one who waits.
    let mut other = rig.agent();
    rig.read(&mut other);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let params = film(&rig, 30);
    let answer = rig.call(&mut agent, "export", params);
    let job = answer["results"][0]["job"].clone();
    agent.send("job", json!({ "job": job, "wait_s": 25 }));
    for _ in 0..3 {
        rig.pass(&[]);
        std::thread::sleep(Duration::from_millis(20));
    }
    // No pass sees the end of the film before the next one is asked for.
    let film = rig.scratch.0.join("film.avi");
    let end = Instant::now() + SOON;
    while !film.exists() {
        assert!(Instant::now() < end, "no film");
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(WHILE);
    let next = json!({ "ops": [{ "op": "video.record", "path": rig.scratch.0.join("next.avi"),
        "to": 3000, "size": [32, 18], "allow_missing": true }] });
    other.send("export", next);
    std::thread::sleep(WHILE);
    let answer = rig.answer(&agent);
    assert_eq!((&answer["job"], &answer["state"]), (&job, &json!("done")));
    let answer = rig.answer(&other);
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_ne!(answer["results"][0]["job"], job);
}

#[test]
fn a_sensor_needs_the_leave_of_the_person() {
    for (device, told) in [(false, "DEVICE_DENIED"), (true, "LIVE_ONLY")] {
        let allows = Allows {
            device,
            ..NOTHING_MORE
        };
        let mut rig = Rig::allowing("device", allows);
        rig.pass(&[]);
        let mut agent = rig.agent();
        rig.read(&mut agent);
        let file = |name: &str| {
            let path = rig.scratch.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "").unwrap();
            json!({ "oni": path })
        };
        let long = format!("{}/{}.oni", "あ".repeat(80), "あ".repeat(80));
        let sources = [json!("device"), file("a.oni"), file(&long), file("é.oni")];
        for (i, source) in sources.into_iter().enumerate() {
            let mut op = json!({ "op": "mocap.start", "source": source, "model": "m1" });
            let answer = rig.edit(&mut agent, op.clone());
            // This build has none.
            let wanted = [told, told, "BAD_ARGS", "BAD_ARGS"][i];
            assert_eq!(code(&answer), wanted, "{answer}");
            op["sample_fps"] = 30.into();
            let answer = rig.edit(&mut agent, op);
            assert_eq!(answer["errors"][0]["at"], "ops[0].sample_fps", "{answer}");
        }
    }
}
