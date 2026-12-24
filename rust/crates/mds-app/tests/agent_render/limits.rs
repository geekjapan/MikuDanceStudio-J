//! What an answer costs, in time and in length, and what it says of a picture that is not all that
//! was asked for.

use super::models::{project, DANCER};
use super::pixels::effect;
use super::{decode, ok, picture, saved, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_doc::Command;
use serde_json::{json, Value};

fn dancer() -> Scratch {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    dir
}

fn codes(warnings: &Value) -> Vec<&str> {
    let warnings = warnings.as_array().unwrap().iter();
    warnings.map(|w| w["code"].as_str().unwrap()).collect()
}

/// Each frame needs the effects anew and 30 passes of the physics, but only one picture.
#[test]
fn frames_that_stand_alone_are_soon_there_with_an_effect() {
    let dir = dancer();
    effect(&dir, 0.2);
    let session = &mut dir.session("dancer.pmm");
    let frames = [0, 60, 121, 187, 240, 305, 400, 480, 600];
    for physics in ["settled", "none"] {
        let args = json!({ "frames": frames, "physics": physics });
        let answer = ok(session, Verb::Render, args);
        assert_eq!(
            (&answer["physics"], &answer["effects"], &answer["warnings"]),
            (&json!(physics), &json!(true), &json!([]))
        );
    }
}

/// A client may cut an answer of more than 40,000 characters.
#[test]
fn the_places_of_many_bones_are_cut() {
    let dir = dancer();
    let session = &mut dir.session("dancer.pmm");
    let bones: Vec<_> = (0..68)
        .map(|i| json!({ "bone": format!("#{}", i % 34) }))
        .collect();
    let args = |count: usize| json!({ "frames": [0, 1, 2, 3, 4, 5, 6, 7, 8], "size": 64, "locate": bones[..count] });
    let size = json!({ "op": "render.size", "width": 640 });
    let mut edit = |count| {
        let edit = json!({ "ops": [size], "preview": args(count) });
        ok(session, Verb::Edit, edit)
    };
    let answers = [edit(10), edit(68), {
        let session = &mut dir.session("dancer.pmm");
        ok(session, Verb::Render, args(68))
    }];
    for (mut answer, cut) in answers.into_iter().zip([false, true, true]) {
        answer["images"] = Value::Null;
        let length = answer.to_string().chars().count();
        assert!(length < 40_000, "{length}");
        let shown = match &answer["preview"] {
            Value::Null => &answer,
            preview => preview,
        };
        let located = shown["located"].as_array().unwrap();
        if !cut {
            assert_eq!((located.len(), &shown["warnings"]), (90, &json!([])));
            continue;
        }
        assert!(length > 30_000, "{length}");
        let warning = &shown["warnings"][0];
        assert_eq!(
            (&warning["code"], &warning["at"]),
            (&json!("TRUNCATED"), &json!("located"))
        );
        let message = warning["message"].as_str().unwrap();
        assert!(message.contains("612"), "{message}");
        assert!(message.contains(&located.len().to_string()), "{message}");
    }
}

/// Noise does not go into the bytes of an answer: the picture comes smaller, and the places are
/// those in it.
#[test]
fn a_picture_with_too_much_detail_comes_smaller() {
    let dir = dancer();
    let session = &mut dir.session("dancer.pmm");
    let bone = json!({ "bone": "頭" });
    let args = json!({ "frames": [0], "size": 1536, "locate": [bone] });
    let plain = ok(session, Verb::Render, args.clone());
    assert_eq!(plain["size"], json!([1536, 864]));

    let mut seed = 1_u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    let rgba: Vec<_> = (0..1536 * 864)
        .flat_map(|_| [noise(), noise(), noise(), 255])
        .collect();
    let file = dir.at("noise.png");
    std::fs::write(&file, mds_render::encode_png(1536, 864, &rgba)).unwrap();
    let set = json!({ "op": "background.set", "picture": file });
    ok(session, Verb::Edit, json!({ "ops": [set] }));
    let small = ok(session, Verb::Render, args);
    let bytes = picture(&small);
    assert!(bytes.len() <= 250_000, "{}", bytes.len());
    assert_eq!(codes(&small["warnings"]), ["SHRUNK"]);
    let image = decode(&bytes);
    assert_eq!(small["size"], json!([image.width, image.height]));
    assert_eq!(small["tile"], small["size"]);
    // Not smaller than it has to be.
    assert!((600..1536).contains(&image.width), "{}", image.width);
    let place = |answer: &Value| {
        [0, 1].map(|k| {
            let at = answer["located"][0]["at"][k].as_f64().unwrap();
            at / answer["size"][k].as_f64().unwrap()
        })
    };
    let (small, plain) = (place(&small), place(&plain));
    let off = [0, 1].map(|k| (small[k] - plain[k]).abs());
    assert!(off.iter().all(|off| *off < 0.001), "{small:?} {plain:?}");
}

/// The light, the accessories and the shadow are drawn from their keys, as the window draws them,
/// so an edit of them without a key does not show.
#[test]
fn a_value_that_does_not_show_is_told() {
    let dir = dancer();
    let cube = std::fs::read(super::fixtures().join("accessory/cube.x")).unwrap();
    std::fs::write(dir.at("cube.x"), &cube).unwrap();
    std::fs::copy(
        super::fixtures().join("golden2/cube.bmp"),
        dir.at("cube.bmp"),
    )
    .unwrap();
    let scene = |command: Option<Command>, camera_mode: bool| -> Session {
        let mut e = Editor::open(&dir.at("dancer.pmm")).unwrap();
        let path = format!("{}\\cube.x", dir.0.display());
        let data = cube.clone();
        e.apply(Command::LoadAccessory { path, data }).unwrap();
        let mode = match camera_mode {
            true => Command::SelectCameraMode,
            false => Command::SelectModel(0),
        };
        e.apply(mode).unwrap();
        if let Some(command) = command {
            e.apply(command).unwrap();
        }
        dir.over(e)
    };
    let light = || Command::SetLight {
        color: [1.0, 0.0, 0.0],
        direction: [0.0, -1.0, 0.0],
    };
    let cube_at = || Command::SetAccessory {
        slot: 0,
        visible: true,
        opacity: 1.0,
        shadow: false,
        parent_model: -1,
        parent_bone: 0,
        position: [9.0, 0.0, 0.0],
        rotation: [0.0; 3],
        scale: 10.0,
    };
    let shadow = || Command::SetSelfShadow {
        mode: 2,
        distance: 0.05,
    };
    for (command, name) in [
        (None, None),
        (Some(light()), Some("照明")),
        (Some(cube_at()), Some("アクセサリ a1")),
        (Some(shadow()), Some("セルフ影")),
    ] {
        let session = &mut scene(command, true);
        let render = ok(session, Verb::Render, json!({}));
        let still = |session: &mut Session, args| saved(session, &dir, args).1;
        let stills = [
            still(session, json!({})),
            still(session, json!({ "frame": 0 })),
        ];
        for told in [&render, &stills[0], &stills[1]] {
            let warnings = &told["warnings"];
            let Some(name) = name else {
                assert_eq!(warnings, &json!([]));
                continue;
            };
            assert_eq!(codes(warnings), ["UNREGISTERED"], "{warnings}");
            let message = warnings[0]["message"].as_str().unwrap();
            assert!(message.starts_with(name), "{message}");
        }
    }
    // The view of the window in model mode has the light of the window.
    let session = &mut scene(Some(light()), false);
    let live = ok(session, Verb::Render, json!({ "camera": "live" }));
    assert_eq!(live["warnings"], json!([]));
    let track = ok(session, Verb::Render, json!({}));
    assert_eq!(codes(&track["warnings"]), ["UNREGISTERED"]);
}

/// The clock of a recording falls short of some frames after 8 minutes.
#[test]
fn a_frame_that_shows_the_one_before_is_told() {
    let dir = dancer();
    let session = &mut dir.session("dancer.pmm");
    for (frame, physics, behind) in [
        (15_363, "from_start", true),
        (15_363, "none", false),
        (15_364, "from_start", false),
    ] {
        let mut args = json!({ "frame": frame, "from": 15_358, "physics": physics });
        let (_, told) = saved(session, &dir, args.clone());
        args["frames"] = json!([frame]);
        args.as_object_mut().unwrap().remove("frame");
        let render = ok(session, Verb::Render, args);
        for told in [told, render] {
            let expected: &[&str] = if behind { &["FRAME_BEFORE"] } else { &[] };
            assert_eq!(codes(&told["warnings"]), expected, "{frame} {physics}");
        }
    }
}
