//! `window.set` and `app.set`, and what the person sees of the agents.

use super::*;
use mds_app::ui::{help, timeline, view};

fn window(rig: &mut Rig, agent: &mut Agent) -> Value {
    rig.read(agent)["gui"]["window"].clone()
}

#[test]
fn every_part_of_the_window_can_be_set() {
    let mut rig = Rig::new("set");
    rig.editor.apply(mds_doc::Command::SelectModel(0)).unwrap();
    rig.pass(&[]);
    let mut agent = rig.agent();
    let first = window(&mut rig, &mut agent);
    let set = |mut args: Value| {
        args["op"] = "window.set".into();
        args
    };
    for name in ["fullscreen", "separate_window", "on_top"] {
        for on in [true, false] {
            let args = set(json!({ name: on }));
            let mut trial = json!({ "ops": [args.clone()] });
            trial["dry_run"] = true.into();
            let answer = rig.call(&mut agent, "edit", trial);
            assert_eq!(answer["results"][0]["state"][name], on, "{answer}");
            assert_eq!(window(&mut rig, &mut agent)[name], !on);
            let answer = rig.edit(&mut agent, args.clone());
            assert_eq!(answer["results"][0]["changed"], true, "{answer}");
            assert_eq!(window(&mut rig, &mut agent)[name], on);
            let shown = view::options(&rig.egui, &rig.editor);
            let shown = match name {
                "fullscreen" => shown.fullscreen,
                "separate_window" => shown.separate_window,
                _ => shown.on_top,
            };
            assert_eq!(shown, on, "{name}");
            let answer = rig.edit(&mut agent, args);
            assert_eq!(answer["results"][0]["changed"], false, "{answer}");
        }
    }
    let answer = rig.edit(&mut agent, set(json!({ "sidebar_width": 400 })));
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(window(&mut rig, &mut agent)["sidebar_width"], 400);
    for (i, panel) in [
        "camera",
        "light",
        "accessory",
        "bone",
        "morph",
        "self_shadow",
    ]
    .into_iter()
    .enumerate()
    {
        for open in [true, false, true] {
            let answer = rig.edit(&mut agent, set(json!({ "panels": { panel: open } })));
            assert_eq!(code(&answer), "ok", "{answer}");
            assert_eq!(window(&mut rig, &mut agent)["panels"][panel], open);
            assert_eq!(rig.editor.doc.pmm.settings.options[i + 1] != 0, open);
        }
    }

    // The rows of the timeline.
    let shown = |rig: &mut Rig| {
        rig.pass(&[]);
        let folded = rig.with(|_, ctx| timeline::panel(ctx).folded);
        timeline::rows(&rig.editor.doc, &folded).len()
    };
    let all = shown(&mut rig);
    let group = first["groups"][1].clone();
    for (folded, less) in [(true, true), (false, false)] {
        let mut one = group.clone();
        one["folded"] = folded.into();
        let answer = rig.edit(&mut agent, set(json!({ "groups": [one.clone()] })));
        assert_eq!(code(&answer), "ok", "{answer}");
        assert_eq!(window(&mut rig, &mut agent)["groups"][1], one);
        assert_eq!(shown(&mut rig) < all, less);
    }
    for expanded in [false, true] {
        let one = json!({ "model": "m1", "group": group["group"], "expanded": expanded });
        let answer = rig.edit(&mut agent, set(json!({ "groups": [one] })));
        assert_eq!(code(&answer), "ok", "{answer}");
        assert_eq!(
            window(&mut rig, &mut agent)["groups"][1]["expanded"],
            expanded
        );
    }
    let answer = rig.edit(
        &mut agent,
        set(json!({ "groups": [{ "model": "m1", "group": "#0", "expanded": true }] })),
    );
    assert_eq!(code(&answer), "NOT_FOUND", "{answer}");
}

#[test]
fn the_timeline_goes_where_it_is_told() {
    let mut rig = Rig::new("scroll");
    rig.editor.apply(mds_doc::Command::SelectModel(0)).unwrap();
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let at = |rig: &mut Rig| {
        rig.pass(&[]);
        rig.pass(&[]);
        rig.with(|_, ctx| timeline::panel(ctx).scroll)
    };
    assert_eq!(at(&mut rig)[0], 0.0);
    let scroll = |to: Value| json!({ "op": "window.set", "scroll": to });
    let answer = rig.edit(&mut agent, scroll(json!({ "first_frame": 100 })));
    assert_eq!(code(&answer), "ok", "{answer}");
    let there = at(&mut rig)[0];
    assert!(there > 0.0);
    let answer = rig.edit(&mut agent, scroll(json!({ "first_frame": 200 })));
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(at(&mut rig)[0], 2.0 * there);
    let answer = rig.edit(&mut agent, scroll(json!("current_frame")));
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(at(&mut rig)[0], 0.0);
    let answer = rig.edit(&mut agent, scroll(json!({ "track": "camera" })));
    assert_eq!(code(&answer), "BAD_ARGS", "{answer}");
}

#[test]
fn the_space_of_the_gizmo_is_that_of_the_mode() {
    let mut rig = Rig::new("space");
    rig.editor.apply(mds_doc::Command::SelectModel(0)).unwrap();
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    for (space, told) in [("global", "ok"), ("local", "ok"), ("accessory", "BAD_ARGS")] {
        let op = json!({ "op": "window.set", "gizmo_space": space });
        let answer = rig.edit(&mut agent, op);
        assert_eq!(code(&answer), told, "{answer}");
        let now = window(&mut rig, &mut agent)["gizmo_space"].clone();
        assert_eq!(now == space, told == "ok", "{space}: {now}");
    }
    let camera = json!({ "op": "selection.set", "target": "camera", "discard_unregistered": true });
    assert_eq!(code(&rig.edit(&mut agent, camera)), "ok");
    let op = json!({ "op": "window.set", "gizmo_space": "accessory" });
    assert_eq!(code(&rig.edit(&mut agent, op)), "ok");
    assert_eq!(window(&mut rig, &mut agent)["gizmo_space"], "accessory");
}

#[test]
fn the_language_and_the_folders_are_those_of_the_program() {
    let mut rig = Rig::new("app");
    rig.pass(&[]);
    let mut agent = rig.agent();
    let was = rig.read(&mut agent)["gui"]["app"].clone();
    for (language, remember) in [("en", true), ("ja", false)] {
        let op = json!({ "op": "app.set", "language": language, "remember_folders": remember });
        let answer = rig.edit(&mut agent, op);
        assert_eq!(answer["results"][0]["changed"], true, "{answer}");
        let now = rig.read(&mut agent)["gui"]["app"].clone();
        assert_eq!(
            now,
            json!({ "language": language, "remember_folders": remember })
        );
        assert_eq!(help::english(&rig.egui), language == "en");
    }
    assert_eq!(rig.read(&mut agent)["gui"]["app"], was);
}

#[test]
fn without_a_window_there_is_nothing_to_set() {
    let mut session = mds_app::agent::Session::open(None, Access::default());
    for op in ["window.set", "app.set"] {
        let params = json!({ "ops": [{ "op": op }] });
        let answer = session.call(mds_agent::rpc::Verb::Edit, &params);
        assert_eq!(code(&answer), "LIVE_ONLY", "{answer}");
    }
    let mut rig = Rig::new("advance");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let op = json!({ "op": "playback.advance", "frames": 1 });
    let answer = rig.edit(&mut agent, op);
    assert_eq!(code(&answer), "HEADLESS_ONLY", "{answer}");
}

#[test]
fn what_the_device_cannot_draw_is_told() {
    let mut rig = Rig::new("coarse");
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let op = json!({ "op": "display.set", "antialias": true });
    let answer = rig.edit(&mut agent, op);
    let told = &answer["results"][0]["not_effective"];
    assert_eq!(told[0]["field"], "antialias", "{answer}");
}

#[test]
fn a_model_that_the_device_cannot_hold_does_not_come_in() {
    let mut rig = Rig::new("large");
    rig.live = Rig::listen(&mut rig.editor, &rig.egui, &rig.scratch, NOTHING_MORE, 16);
    rig.pass(&[]);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let before = rig.editor.doc.pmm.models.len();
    for (op, file) in [
        ("model.load", "morph4.pmx"),
        ("project.open", "camera3.pmm"),
    ] {
        let op = json!({ "op": op, "path": rig.scratch.0.join(file) });
        let answer = rig.edit(&mut agent, op);
        assert_eq!(code(&answer), "LIMIT", "{answer}");
    }
    assert_eq!(rig.editor.doc.pmm.models.len(), before);
    assert_eq!(rig.read(&mut agent)["unsaved"], false);
}

#[test]
fn the_button_says_which_edit_it_takes_back() {
    let mut rig = Rig::new("button");
    rig.pass(&[]);
    let first = rig.light();
    let mut agent = rig.agent();
    rig.read(&mut agent);
    assert_eq!(code(&rig.edit(&mut agent, red(0.25))), "ok");
    // The window alone remembers this one: there is no way back.
    let op = json!({ "op": "display.set", "wireframe": true });
    assert_eq!(code(&rig.edit(&mut agent, op)), "ok");
    assert!(rig.find("直前の操作: display.set").is_some());
    let back = rig.find("AI の変更を戻す: light.set");
    rig.click(back.expect("no such button"), 1);
    assert_eq!(rig.light(), first);
    assert!(rig.status.contains("light.set"), "{}", rig.status);
    assert!(view::options(&rig.egui, &rig.editor).wireframe);
    // Nothing is left to take back.
    let named = rig.find("AI の変更を戻す: ");
    assert!(named.is_none());
}

#[test]
fn a_double_click_presses_one_button() {
    for edited in [false, true] {
        let mut rig = Rig::new("double");
        rig.pass(&[]);
        let mut agent = rig.agent();
        rig.read(&mut agent);
        if edited {
            assert_eq!(code(&rig.edit(&mut agent, red(0.25))), "ok");
        }
        let light = rig.light();
        let doors = rig.scratch.doors();
        let at = rig.find("切断").unwrap();
        rig.click(at, 2);
        assert!(endpoint::running(&doors).unwrap().is_empty());
        // It is not for long.
        std::thread::sleep(Duration::from_secs(1));
        let at = rig.find("接続を受け付ける").unwrap();
        rig.click(at, 2);
        assert_eq!(endpoint::running(&doors).unwrap().len(), 1);
        assert_eq!(rig.light(), light);
        let mut agent = rig.agent();
        rig.read(&mut agent);
        std::thread::sleep(Duration::from_secs(1));
        let at = rig.find("切断").unwrap();
        rig.click(at, 1);
        assert!(endpoint::running(&doors).unwrap().is_empty());
    }
}
