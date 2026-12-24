//! `locate`: where in the picture a bone is.

use super::models::{project, tip, DANCER, TIPS};
use super::{decode, ok, picture, saved, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::pmx::Pmx;
use serde_json::{json, Value};

fn wanted() -> Vec<Value> {
    let tips = (0..TIPS.len()).map(|lock| json!({ "bone": tip(&DANCER, lock) }));
    tips.collect()
}

/// The middle of the pixels that shine in `color`, if there are enough of them for a whole ball.
fn center(rgba: &[u8], width: usize, color: [f32; 3]) -> Option<([f32; 2], usize)> {
    let shines = |p: &[u8]| {
        let mut channels = p.iter().zip(color);
        channels.all(|(&p, c)| if c > 0.5 { p > 180 } else { p < 60 })
    };
    let found = rgba.chunks_exact(4).enumerate();
    let found: Vec<_> = found
        .filter(|(_, p)| shines(&p[..3]))
        .map(|(i, _)| [(i % width) as f32 + 0.5, (i / width) as f32 + 0.5])
        .collect();
    let n = found.len();
    let middle = |axis: usize| found.iter().map(|p| p[axis]).sum::<f32>() / n as f32;
    (n > 0).then(|| ([middle(0), middle(1)], n))
}

#[test]
fn a_bone_is_where_its_ball_shines() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    let near = |orthographic: bool| {
        json!({ "position": [0, 12, 0], "rotation_deg": [10, 25, 0], "distance": 18,
            "fov_deg": 40, "orthographic": orthographic })
    };
    let mut seen = 0;
    for camera in [json!("track"), near(false), near(true)] {
        for frame in [0, 47, 130] {
            let args = json!({ "frames": [frame], "size": 1536, "camera": camera,
                "locate": wanted() });
            let answer = ok(session, Verb::Render, args);
            let args = json!({ "frame": frame, "camera": camera, "size": answer["size"] });
            let (rgba, _) = saved(session, &dir, args);
            let width = answer["size"][0].as_u64().unwrap() as usize;
            let balls: Vec<_> = TIPS.map(|color| center(&rgba, width, color)).into();
            let most = balls.iter().flatten().map(|(_, n)| *n).max().unwrap();
            for (i, ball) in balls.iter().enumerate() {
                let at = &answer["located"][i];
                assert_eq!(
                    (&at["frame"], &at["place"]),
                    (&json!(frame), &json!("inside"))
                );
                // One behind another shows in part, and its middle is elsewhere.
                let Some((middle, _)) = ball.filter(|(_, n)| *n * 10 > most * 8) else {
                    continue;
                };
                let off = [0, 1].map(|k| at["at"][k].as_f64().unwrap() as f32 - middle[k]);
                let off = off[0].hypot(off[1]);
                assert!(
                    off <= 1.0,
                    "{camera} {frame} lock {i}: {off} px, {middle:?}, {at}"
                );
                seen += 1;
            }
        }
    }
    assert!(seen >= 20, "only {seen} balls were whole");
}

#[test]
fn a_bone_behind_the_camera_has_no_place() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    for orthographic in [false, true] {
        // The camera stands 20 in front of its target and looks from her to it, over her shoulder,
        // then at her, then past her.
        for (target, turn, place) in [
            ([0, 16, 30], 0, "behind"),
            ([0, 16, 0], 180, "inside"),
            ([500, 16, 0], 180, "outside"),
        ] {
            let camera = json!({ "position": target, "rotation_deg": [0, turn, 0],
                "distance": 20, "fov_deg": 60, "orthographic": orthographic });
            let args = json!({ "frames": [0], "camera": camera, "locate": [{ "bone": "頭" }] });
            let answer = ok(session, Verb::Render, args);
            let at = &answer["located"][0];
            assert_eq!(at["place"], place, "{camera}: {at}");
            assert_eq!(at["at"].is_null(), place != "inside");
        }
    }
}

/// The places are those in the whole picture, also when it shows several frames.
#[test]
fn a_place_counts_from_the_corner_of_the_sheet() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    let args = json!({ "frames": [0, 5, 9], "locate": [{ "bone": tip(&DANCER, 0) }],
        "physics": "none" });
    let answer = ok(session, Verb::Render, args);
    let sheet = decode(&picture(&answer));
    let [width, height] = [0, 1].map(|i| answer["tile"][i].as_u64().unwrap() as f64);
    assert_eq!(
        [sheet.width, sheet.height],
        [width as u32 * 2, height as u32 * 2]
    );
    assert_eq!(answer["columns"], 2);
    for (i, corner) in [[0.0, 0.0], [width, 0.0], [0.0, height]].iter().enumerate() {
        let at = [0, 1].map(|k| answer["located"][i]["at"][k].as_f64().unwrap());
        assert!(
            (corner[0]..corner[0] + width).contains(&at[0]),
            "{i}: {at:?}"
        );
        assert!(
            (corner[1]..corner[1] + height).contains(&at[1]),
            "{i}: {at:?}"
        );
    }
}

/// A model that hangs on one that is posed after it stands there in the first picture, too, and in
/// what an edit and a look say of it.
#[test]
fn what_hangs_on_a_later_model_is_where_it_is_drawn() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    let load = json!({ "op": "model.load", "path": dir.at("chain8.pmx") });
    ok(session, Verb::Edit, json!({ "ops": [load] }));
    hang(&dir, session, "m1", "m2");
}

/// The bones that are posed after the physics come after those of every model that are not.
#[test]
fn what_hangs_on_a_bone_after_the_physics_is_where_it_is_drawn() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let file = dir.at("chain8.pmx");
    let mut model = Pmx::read(&std::fs::read(&file).unwrap()).unwrap();
    model.bones.iter_mut().for_each(|bone| bone.flags |= 0x1000);
    std::fs::write(&file, model.write().unwrap()).unwrap();
    let mut editor = Editor::empty();
    editor.apply(Command::NewScene).unwrap();
    editor.load_model(&file).unwrap();
    editor.load_model(&dir.at("dancer.pmx")).unwrap();
    editor.save_as(&dir.at("after.pmm")).unwrap();
    hang(&dir, &mut dir.session("after.pmm"), "m2", "m1");
}

/// Hangs the dancer `child` on `parent`, a `chain8.pmx`, and looks where the two are: after the
/// edit, and as the first thing after the project opened.
fn hang(dir: &Scratch, session: &mut Session, child: &str, parent: &str) {
    let ops = json!([
        { "op": "keys.set", "model": parent, "track": "bone:センター",
            "keys": [{ "frame": 0, "position": [6, 3, 0] }] },
        { "op": "outside_parent.set", "model": child, "bone": "センター", "frame": 0,
            "parent": { "model": parent, "bone": "センター" }, "write": "link" },
    ]);
    let save = json!({ "op": "project.save", "path": dir.at("hangs.pmm") });
    ok(session, Verb::Edit, json!({ "ops": ops }));
    ok(session, Verb::Export, json!({ "ops": [save] }));
    let opened = &mut dir.session("hangs.pmm");
    for session in [session, opened] {
        let place = |session: &mut Session, model: &str| {
            let get = json!({ "op": "pose.get", "model": model, "source": "displayed",
                "bones": ["センター"], "world": true });
            let answer = ok(session, Verb::Read, json!({ "reads": [get] }));
            answer["results"][0]["poses"][0]["world_position"].clone()
        };
        assert_eq!(place(session, child), place(session, parent));
        assert_eq!(place(session, parent), json!([6, 4, 0]));

        let camera = json!({ "position": [6, 8, 0], "rotation_deg": [0, 0, 0], "distance": 30,
            "fov_deg": 40, "orthographic": false });
        let mut wanted = wanted();
        wanted
            .iter_mut()
            .for_each(|bone| bone["model"] = child.into());
        for physics in ["none", "preroll", "from_start", "settled"] {
            let args = json!({ "frames": [0], "size": 1536, "camera": camera, "physics": physics,
                "locate": wanted });
            let answer = ok(session, Verb::Render, args);
            let args = json!({ "frame": 0, "camera": camera, "size": answer["size"],
                "physics": physics, "allow_missing": true });
            let (rgba, _) = saved(session, dir, args);
            let width = answer["size"][0].as_u64().unwrap() as usize;
            let mut seen = 0;
            for (i, color) in TIPS.into_iter().enumerate() {
                let at = &answer["located"][i];
                assert_eq!(at["place"], "inside", "{physics}: {at}");
                let Some((middle, _)) = center(&rgba, width, color).filter(|(_, n)| *n > 60) else {
                    continue;
                };
                let off = [0, 1].map(|k| at["at"][k].as_f64().unwrap() as f32 - middle[k]);
                assert!(off[0].hypot(off[1]) <= 4.0, "{physics} {i}: {off:?}");
                seen += 1;
            }
            assert!(seen >= 3, "{physics}: only {seen} balls are in the picture");
        }
    }
}
