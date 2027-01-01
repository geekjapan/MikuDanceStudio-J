//! What the pictures show, and that drawing them changes nothing.

use super::models::{project, DANCER};
use super::{decode, differing, fixtures, ok, picture, refused, saved, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_app::editor::Editor;
use mds_app::ui::dialog::{AviFormat, AviSettings};
use mds_doc::{CameraViewPreset, Command};
use mds_render::still;
use serde_json::{json, Value};
use std::path::Path;

const SIZE: [u32; 2] = [768, 432];

const SWING: &[&str] = &[
    "swing600.pmm",
    "chain8.pmx",
    "chain8.pmd",
    "chain8_ik.pmx",
    "morph4.pmx",
];

/// The dancer with a second model, which carries the post effect and so does not show. With `mix`
/// below 1 a picture has the ones before in it.
pub fn effect(dir: &Scratch, mix: f32) {
    let project = dir.at("dancer.pmm");
    let mut e = Editor::open(&project).unwrap();
    let carrier = dir.at("morph4.pmx");
    std::fs::copy(fixtures().join("morph4.pmx"), &carrier).unwrap();
    e.load_model(&carrier).unwrap();
    e.save_as(&project).unwrap();

    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/agent_render/post.fx");
    std::fs::copy(source, dir.at("post.fx")).unwrap();
    tint(dir, mix, 1.0);
    stamp(dir, [0, 0, 200]);
    let effect = dir.at("post.fx");
    let emm = format!(
        "[Info]\nVersion = 3\n\n[Object]\nPmd0 = dancer.pmx\nPmd1 = morph4.pmx\n\n\
         [Effect]\nDefault = none\nPmd1 = {}\n",
        effect.display()
    );
    std::fs::write(project.with_extension("emm"), emm).unwrap();
}

/// The file that the effect includes.
fn tint(dir: &Scratch, mix: f32, red: f32) {
    let text = format!(
        "static const float Mix = {mix};\nstatic const float3 Tint = {{ {red}, 1.0, 1.0 }};\n"
    );
    std::fs::write(dir.at("tint.fxsub"), text).unwrap();
}

/// The picture that the effect loads.
fn stamp(dir: &Scratch, [r, g, b]: [u8; 3]) {
    let mut rgba = [0, 0, 0, 255].repeat(64);
    rgba[..32 * 4].copy_from_slice(&[r, g, b, 255].repeat(32));
    std::fs::write(dir.at("stamp.png"), mds_render::encode_png(8, 8, &rgba)).unwrap();
}

/// The file `cube.x` in the scene of `dir`, with `change` applied to it.
fn cube(dir: &Scratch, change: impl Fn(&str) -> String, capture: i32) {
    let source = std::fs::read_to_string(fixtures().join("accessory/cube.x")).unwrap();
    let data = change(&source);
    std::fs::write(dir.at("cube.x"), &data).unwrap();
    let project = dir.at("dancer.pmm");
    let mut e = Editor::open(&project).unwrap();
    let path = format!("{}\\cube.x", dir.0.display());
    let data = data.into_bytes();
    e.apply(Command::LoadAccessory { path, data }).unwrap();
    e.apply(Command::SetCaptureMode(capture)).unwrap();
    e.save_as(&project).unwrap();
}

/// The scenes: without effects, with one, with one that keeps the pictures before, and with a
/// cube that has the last picture on it.
pub fn scenes() -> Vec<(&'static str, Scratch)> {
    let make = |mix: Option<f32>| {
        let dir = Scratch::new(&["chain8.pmx"]);
        project(&dir.0, &DANCER);
        if let Some(mix) = mix {
            effect(&dir, mix);
        }
        dir
    };
    let mirror = make(None);
    cube(&mirror, |x| bigger(x).replace("cube.bmp", "screen.bmp"), 1);
    vec![
        ("plain", make(None)),
        ("effect", make(Some(1.0))),
        ("trail", make(Some(0.2))),
        ("mirror", mirror),
    ]
}

/// A recording of the project as a PNG sequence, from `from` to `to`: what the window writes.
fn recorded(dir: &Scratch, project: &str, from: u32, to: u32) -> Vec<Vec<u8>> {
    let mut e = Editor::open(&dir.at(project)).unwrap();
    e.apply(Command::SelectCameraMode).unwrap();
    e.seek(from).unwrap();
    let [width, height] = SIZE.map(|v| v as i32);
    let settings = AviSettings {
        start_frame: from as i32,
        end_frame: to as i32,
        fps: 30.0,
        width,
        height,
        include_wave: false,
        format: AviFormat::PngSequence,
    };
    let out = dir.at(&format!("rec{from}"));
    std::fs::create_dir_all(&out).unwrap();
    e.start_recording(&settings, &out.join("f.png")).unwrap();
    for pass in 0..to - from + 2 {
        // Passes of 1/60 s, as an agent has them.
        e.pump(u64::from(pass) * 50 / 3).unwrap();
    }
    assert!(e.recording.is_none());
    let mut files: Vec<_> = std::fs::read_dir(&out)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    assert_eq!(files.len() as u32, to - from + 1);
    let read = |file: &std::path::PathBuf| decode(&std::fs::read(file).unwrap()).rgba;
    files.iter().map(read).collect()
}

fn as_jpeg(rgba: &[u8]) -> Vec<u8> {
    still::jpeg(SIZE[0], SIZE[1], rgba, 85).unwrap()
}

fn opaque(rgba: &[u8]) -> Vec<u8> {
    let mut rgba = rgba.to_vec();
    rgba.chunks_exact_mut(4).for_each(|p| p[3] = 255);
    rgba
}

/// `render`, `image.save` and the recording, from the first frame and from one in the middle.
#[test]
fn a_picture_is_the_same_whoever_draws_it() {
    let mut whole = Vec::new();
    for (name, dir) in scenes() {
        let session = &mut dir.session("dancer.pmm");
        for (from, frame) in [(0, 40), (25, 40), (40, 40)] {
            let args = json!({ "frame": frame, "from": from, "size": SIZE });
            let (rgba, told) = saved(session, &dir, args);
            assert_eq!(told["physics"], "from_start");
            assert_eq!(
                told["effects"],
                matches!(name, "effect" | "trail"),
                "{told}"
            );
            assert_eq!(told["warnings"], json!([]));
            let answer = ok(
                session,
                Verb::Render,
                json!({ "frames": [frame], "from": from }),
            );
            assert_eq!(answer["size"], json!(SIZE));
            assert!(
                picture(&answer) == as_jpeg(&rgba),
                "{name} from {from}: render"
            );
            let record = recorded(&dir, "dancer.pmm", from, frame);
            let record = record.last().unwrap();
            let png = dir.at(&format!("{from}.png"));
            let op = json!({ "op": "image.save", "path": png, "frame": frame, "from": from, "size": SIZE });
            ok(session, Verb::Export, json!({ "ops": [op] }));
            let ours = decode(&std::fs::read(png).unwrap()).rgba;
            assert_eq!(differing(&ours, record), 0, "{name} from {from}: recording");
            whole.push(rgba);
        }
    }
    // The start matters: the hair swings on, and the trail is longer.
    for scene in whole.chunks(3) {
        assert_ne!(differing(&scene[0], &scene[2]), 0);
    }
    // The effect does something, and the trail more.
    assert_ne!(differing(&whole[0], &whole[3]), 0);
    assert_ne!(differing(&whole[3], &whole[6]), 0);
}

/// Several frames in one call are those of several calls.
#[test]
fn a_frame_does_not_depend_on_the_others() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    for physics in ["from_start", "preroll", "settled", "none"] {
        let args = json!({ "frames": [330, 12, 330, 340], "physics": physics });
        let answer = ok(session, Verb::Render, args);
        assert_eq!(answer["frames"], json!([12, 330, 340]));
        assert_eq!(answer["physics"], physics);
        let tile = &answer["tile"];
        let sheet = [0, 1].map(|i| tile[i].as_u64().unwrap() as u32 * 2);
        let [width, height] = [0, 1].map(|i| tile[i].as_u64().unwrap() as usize);
        assert_eq!(answer["size"], json!(sheet));
        // The sheet from the single pictures: the pixels go through the same JPEG.
        let mut rgba = [40, 40, 40, 255].repeat((sheet[0] * sheet[1]) as usize);
        for (i, frame) in [12, 330, 340].into_iter().enumerate() {
            let args = json!({ "frame": frame, "physics": physics, "size": tile });
            let (one, _) = saved(session, &dir, args);
            let (left, top) = (i % 2 * width, i / 2 * height);
            for y in 0..height {
                let to = ((top + y) * sheet[0] as usize + left) * 4;
                rgba[to..to + width * 4].copy_from_slice(&one[y * width * 4..][..width * 4]);
            }
        }
        let expected = decode(&still::jpeg(sheet[0], sheet[1], &rgba, 85).unwrap());
        let got = decode(&picture(&answer));
        // The number of the frame is in the corner.
        let far = |i: usize| {
            let (x, y) = (
                i % sheet[0] as usize % width,
                i / sheet[0] as usize % height,
            );
            x > 96 || y > 48
        };
        let pairs = got.rgba.chunks(4).zip(expected.rgba.chunks(4)).enumerate();
        assert_eq!(
            pairs.filter(|(i, (a, b))| far(*i) && a != b).count(),
            0,
            "{physics}"
        );
    }
}

fn state(session: &Session) -> Vec<String> {
    let (e, _) = session.scene().unwrap();
    let mut world = String::new();
    e.physics.write_frame(&mut world, 0).unwrap();
    let poses = e.physics.scene.models.iter().map(|m| {
        let bones = m.bones.iter().map(|b| (b.trans, b.rot_quat, b.mat_init.0));
        format!("{:?}", bones.collect::<Vec<_>>())
    });
    vec![
        format!("{:?}", e.doc.save().unwrap()),
        format!("{:?}", e.doc.edit),
        world,
        poses.collect(),
        format!("{:?}", (e.current_frame(), e.modified, &e.path)),
        format!(
            "{:?}",
            (
                e.physics.scene.cursor,
                e.physics.scene.physics_mode,
                e.physics.settling()
            )
        ),
        format!(
            "{:?}",
            (e.camera_frame(), e.camera_offset(), e.output_size())
        ),
        format!(
            "{:?}",
            (
                &e.mme.assignments,
                e.mme.switches.enabled,
                e.mme.log.borrow().len()
            )
        ),
    ]
}

/// A scene with everything that is in no file: an unregistered pose, swinging hair, another view.
fn touched(dir: &Scratch) -> Editor {
    let mut e = Editor::open(&dir.at("dancer.pmm")).unwrap();
    e.apply(Command::SelectModel(0)).unwrap();
    e.seek(30).unwrap();
    for i in 0..40 {
        e.pump(i * 16).unwrap();
    }
    let bow = Command::SetBonePose {
        bone: 2,
        translation: [0.0; 3],
        rotation: [0.5, 0.0, 0.0, 0.866_025_4],
    };
    e.apply(bow).unwrap();
    for i in 40..45 {
        e.pump(i * 16).unwrap();
    }
    e
}

#[test]
fn the_scene_does_not_move() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    effect(&dir, 0.2);
    let mut session = dir.over(touched(&dir));
    let base = ok(&mut session, Verb::Read, json!({}))["base"].clone();
    let before = state(&session);
    for args in [
        json!({}),
        json!({ "frames": [10, 30, 60], "camera": "front", "size": 256 }),
        json!({ "frames": [60], "physics": "settled", "camera": "live" }),
        json!({ "frames": [3], "physics": "none", "effects": false,
            "display": { "rigid_bodies": true, "wireframe": true } }),
        json!({ "frames": [400], "physics": "preroll" }),
    ] {
        let answer = ok(&mut session, Verb::Render, args);
        // On a busy machine it can be a job.
        let answer = session.finish(answer);
        assert_eq!(answer["base"], base, "{answer}");
    }
    saved(&mut session, &dir, json!({}));
    saved(
        &mut session,
        &dir,
        json!({ "frame": 60, "from": 50, "camera": "bottom" }),
    );
    assert_eq!(ok(&mut session, Verb::Read, json!({}))["base"], base);
    for (now, before) in state(&session).iter().zip(&before) {
        assert!(
            now == before,
            "changed: {}",
            &before[..before.len().min(200)]
        );
    }
}

/// `image.save` without `frame` writes what the window shows: the pixels of menu 276.
/// What menu 276 writes.
fn window(dir: &Scratch, editor: &mut Editor) -> Vec<u8> {
    let mut status = String::new();
    let mut ctx = mds_app::ui::Ctx {
        editor,
        status: &mut status,
        egui: None,
        viewport: None,
        now_ms: 0,
    };
    let window = dir.at("window.bmp");
    mds_app::ui::file::render_picture_path(&mut ctx, &window).unwrap();
    decode(&std::fs::read(window).unwrap()).rgba
}

/// The light of the panel, where the window shows it: in model mode.
#[test]
fn the_light_of_the_window_shows() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let lit = |direction, mode, follow| {
        let mut e = Editor::open(&dir.at("dancer.pmm")).unwrap();
        // The balls shine by themselves: only their shade goes by the light.
        let color = [0.6; 3];
        // Both turn the light back to that of the keys.
        e.apply(mode).unwrap();
        e.apply(Command::SetFollowCamera(follow)).unwrap();
        e.apply(Command::SetLight { color, direction }).unwrap();
        e.pump(0).unwrap();
        e
    };
    let modes = [
        || Command::SelectModel(0),
        || Command::SelectCameraMode as Command,
    ];
    let [model, camera] = modes.map(|mode| {
        [[0.9, -0.1, 0.1], [-0.9, -0.1, 0.1]].map(|direction| {
            let window = window(&dir, &mut lit(direction, mode(), false));
            let session = &mut dir.over(lit(direction, mode(), false));
            let (still, _) = saved(session, &dir, json!({ "camera": "live" }));
            assert_eq!(differing(&still, &window), 0, "{direction:?}");
            still
        })
    });
    assert_ne!(differing(&model[0], &model[1]), 0);
    assert_eq!(differing(&camera[0], &camera[1]), 0);

    // Also in the frames that the scene plays up to, where a recording takes the light of the keys.
    let [left, right] = [[0.9, -0.1, 0.1], [-0.9, -0.1, 0.1]].map(|direction| {
        let e = lit(direction, Command::SelectModel(0), true);
        let args = json!({ "camera": "live", "frame": 20 });
        saved(&mut dir.over(e), &dir, args).0
    });
    assert_ne!(differing(&left, &right), 0);
}

#[test]
fn a_still_of_the_present_is_what_the_window_shows() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let window = window(&dir, &mut touched(&dir));
    let session = &mut dir.over(touched(&dir));
    let (rgba, told) = saved(session, &dir, json!({ "camera": "live" }));
    assert_eq!(
        (&told["physics"], &told["frame"]),
        (&json!("live"), &json!(30))
    );
    assert_eq!(differing(&rgba, &window), 0);
    // The registered pose is another.
    let (moved, told) = saved(session, &dir, json!({ "frame": 30, "camera": "live" }));
    assert_ne!(differing(&moved, &window), 0);
    assert_eq!(told["warnings"][0]["code"], "UNREGISTERED", "{told}");
}

/// The frame that shows an unregistered pose is drawn where it is; others are moved to.
#[test]
fn an_unregistered_pose_shows() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.over(touched(&dir));
    let bowed = ok(session, Verb::Render, json!({}));
    assert_eq!(bowed["warnings"][0]["code"], "UNREGISTERED", "{bowed}");
    assert_eq!(
        (&bowed["physics"], &bowed["frames"]),
        (&json!("settled"), &json!([30]))
    );
    let upright = &mut dir.session("dancer.pmm");
    let args = json!({ "frames": [30], "physics": "settled" });
    let upright = ok(upright, Verb::Render, args);
    assert_eq!(upright["warnings"], json!([]));
    let [a, b] = [&bowed, &upright].map(|v| decode(&picture(v)).rgba);
    let bow = differing(&a, &b);
    assert!(bow > 5_000, "only {bow} pixels differ");

    let mixed = ok(session, Verb::Render, json!({ "frames": [10, 30] }));
    assert_eq!(
        (&mixed["physics"], &mixed["from"]),
        (&json!("from_start"), &json!(0))
    );
    assert_eq!(mixed["warnings"][0]["code"], "UNREGISTERED");
    let other = ok(session, Verb::Render, json!({ "frames": [10] }));
    assert_eq!(other["warnings"][0]["code"], "UNREGISTERED", "{other}");
}

/// So does a camera that is not where its keys have it, with every model at rest.
#[test]
fn an_unregistered_camera_shows() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let mut e = Editor::open(&dir.at("dancer.pmm")).unwrap();
    e.apply(Command::SelectCameraMode).unwrap();
    let near = Command::SetCamera {
        position: [1.0, 14.0, 0.0],
        rotation: [-0.2, 0.6, 0.1],
        distance: -20.0,
        fov: 40.0,
        perspective: false,
    };
    e.apply(near).unwrap();
    let session = &mut dir.over(e);
    let shown = ok(session, Verb::Render, json!({}));
    let warnings = shown["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{shown}");
    assert_eq!(warnings[0]["code"], "UNREGISTERED");
    let view = &ok(
        session,
        Verb::Read,
        json!({ "reads": [{ "op": "camera.get" }] }),
    )["results"][0]["current"];
    let same = ok(session, Verb::Render, json!({ "camera": view_of(view) }));
    assert!(picture(&shown) == picture(&same));
    let args = json!({ "physics": "settled" });
    let keyed = ok(&mut dir.session("dancer.pmm"), Verb::Render, args);
    assert!(picture(&shown) != picture(&keyed));
}

/// What `camera.get` returns, as a camera to draw with.
fn view_of(value: &Value) -> Value {
    let mut view = value.clone();
    assert!(view["parent"].is_null());
    view.as_object_mut().unwrap().remove("parent");
    view
}

/// The numbers of `camera.get` draw what the camera does, in every axis.
#[test]
fn a_view_is_written_as_it_is_read() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let mut e = Editor::open(&dir.at("dancer.pmm")).unwrap();
    for (frame, rotation, perspective) in [
        (0, [-0.3, 0.7, 0.2], false),
        (10, [0.4, -2.5, -0.3], true),
        (20, [-1.1, 0.1, 0.0], false),
    ] {
        e.seek(frame).unwrap();
        for command in [
            Command::SelectCameraMode,
            Command::SetCamera {
                position: [1.0, 12.0, -2.0],
                rotation,
                distance: -30.0,
                fov: 35.0,
                perspective,
            },
            Command::RegisterGlobalKeys(vec![mds_doc::GlobalTrack::Camera]),
        ] {
            e.apply(command).unwrap();
        }
    }
    let session = &mut dir.over(e);
    let mut pictures = Vec::new();
    for frame in [0, 5, 10, 20] {
        let read = json!({ "reads": [{ "op": "camera.get", "frame": frame }] });
        let read = ok(session, Verb::Read, read);
        let view = view_of(&read["results"][0]["at"]["value"]);
        let mut still = |camera: Value| {
            let args = json!({ "frame": frame, "physics": "none", "size": SIZE, "camera": camera });
            saved(session, &dir, args).0
        };
        let (track, view) = (still(json!("track")), still(view));
        assert_eq!(differing(&track, &view), 0, "{frame}");
        assert!(!pictures.contains(&track));
        pictures.push(track);
    }
}

/// The views with a name are those of the buttons of the window.
#[test]
fn a_named_view_is_that_of_the_window() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let mut pictures = Vec::new();
    for preset in [
        CameraViewPreset::Front,
        CameraViewPreset::Back,
        CameraViewPreset::Left,
        CameraViewPreset::Right,
        CameraViewPreset::Top,
    ] {
        let mut e = Editor::open(&dir.at("dancer.pmm")).unwrap();
        for command in [
            Command::SelectModel(0),
            // As in a new scene. With the bone, that of the fixture, the button looks at the ground.
            Command::SetCameraReference(0),
            Command::ResetViewPreset {
                preset,
                playing: false,
            },
        ] {
            e.apply(command).unwrap();
        }
        e.pump(0).unwrap();
        let session = &mut dir.over(e);
        let mut still = |camera: &str| saved(session, &dir, json!({ "camera": camera })).0;
        let (window, named) = (still("live"), still(preset.label()));
        assert_eq!(differing(&window, &named), 0, "{}", preset.label());
        assert!(!pictures.contains(&named), "{}", preset.label());
        pictures.push(named);
    }
}

#[test]
fn effects_false_draws_as_if_there_were_none() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    effect(&dir, 1.0);
    let session = &mut dir.session("dancer.pmm");
    let mut draw = |effects: bool| {
        let args = json!({ "frame": 20, "effects": effects, "size": SIZE });
        let (still, told) = saved(session, &dir, args);
        assert_eq!(told["effects"], effects);
        let args = json!({ "frames": [20], "effects": effects });
        let render = ok(session, Verb::Render, args);
        assert_eq!(render["effects"], effects);
        assert!(picture(&render) == as_jpeg(&still));
        still
    };
    let (with, without) = (draw(true), draw(false));
    assert_ne!(differing(&with, &without), 0);
    std::fs::remove_file(dir.at("dancer.emm")).unwrap();
    let session = &mut dir.session("dancer.pmm");
    let (none, told) = saved(session, &dir, json!({ "frame": 20, "size": SIZE }));
    assert_eq!(told["effects"], false);
    assert_eq!(differing(&without, &none), 0);
}

/// The device stays between the pictures, the files that it drew do not.
#[test]
fn a_changed_file_shows_in_the_next_picture() {
    let dir = Scratch::new(&["chain8.pmx"]);
    let dancer = project(
        &dir.0,
        &super::models::Shape {
            textures: 1,
            ..DANCER
        },
    );
    cube(&dir, str::to_owned, 0);
    effect(&dir, 1.0);

    let session = &mut dir.session("dancer.pmm");
    let args = json!({ "frames": [20] });
    let mut last = ok(session, Verb::Render, args.clone());
    let changes: [(&str, &dyn Fn()); 4] = [
        ("include", &|| tint(&dir, 1.0, 0.3)),
        ("image of the effect", &|| stamp(&dir, [0, 220, 0])),
        ("texture", &|| {
            let red = [220, 30, 30, 255].repeat(64);
            std::fs::write(dir.at("tex0.png"), mds_render::encode_png(8, 8, &red)).unwrap();
        }),
        ("accessory", &|| {
            let cube = std::fs::read_to_string(dir.at("cube.x")).unwrap();
            std::fs::write(dir.at("cube.x"), bigger(&cube)).unwrap()
        }),
    ];
    for (what, change) in changes {
        change();
        if matches!(what, "texture" | "accessory") {
            let op = json!({ "op": "project.open", "path": dancer });
            ok(session, Verb::Edit, json!({ "ops": [op] }));
        }
        let kept = ok(session, Verb::Render, args.clone());
        let new = ok(&mut dir.session("dancer.pmm"), Verb::Render, args.clone());
        assert!(
            picture(&kept) == picture(&new),
            "{what}: not as on a new device"
        );
        assert!(
            picture(&kept) != picture(&last),
            "{what}: the change does not show"
        );
        last = kept;
    }
}

/// The `.x` with its cube twice as wide.
fn bigger(cube: &str) -> String {
    cube.replace("1.000000", "2.000000")
}

#[test]
fn what_cannot_be_drawn_is_refused() {
    let dir = Scratch::new(SWING);
    let session = &mut dir.session("swing600.pmm");
    for (args, code, at) in [
        (json!({ "frames": [5], "from": 6 }), "BAD_ARGS", "from"),
        (json!({ "frames": [] }), "BAD_ARGS", "frames"),
        (json!({ "size": 63 }), "BAD_ARGS", "size"),
        (
            json!({ "locate": [{ "model": "m1", "bone": "尾" }] }),
            "NOT_FOUND",
            "locate[0].bone",
        ),
        (
            json!({ "locate": [{ "model": "m9", "bone": "#0" }] }),
            "NOT_FOUND",
            "locate[0].model",
        ),
    ] {
        assert_eq!(
            refused(session, Verb::Render, args.clone()),
            (code.into(), at.into()),
            "{args}"
        );
    }
    let save = |more: Value| {
        let mut op = json!({ "op": "image.save", "path": dir.at("a.png") });
        op.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!({ "ops": [op] })
    };
    for (more, code, at) in [
        (
            json!({ "path": dir.at("a.jpeg") }),
            "BAD_ARGS",
            "ops[0].path",
        ),
        (
            json!({ "path": dir.at("a.png").join("b") }),
            "BAD_ARGS",
            "ops[0].path",
        ),
        (json!({ "physics": "none" }), "BAD_ARGS", "ops[0]"),
        (json!({ "from": 0 }), "BAD_ARGS", "ops[0]"),
        (json!({ "frame": 5, "from": 6 }), "BAD_ARGS", "ops[0].from"),
        (json!({ "size": [8193, 10] }), "BAD_ARGS", "ops[0].size[0]"),
        (json!({ "path": "/none/a.png" }), "PATH_DENIED", "ops[0]"),
        (json!({}), "FILE", "ops[0].allow_missing"),
    ] {
        let (c, a) = refused(session, Verb::Export, save(more.clone()));
        assert_eq!((c.as_str(), a.as_str()), (code, at), "{more}");
    }
    assert!(!dir.at("a.png").exists());
}

/// A folder may be called like another format; the last extension decides.
#[test]
fn the_extension_decides_the_format() {
    let dir = Scratch::new(SWING);
    let session = &mut dir.session("swing600.pmm");
    std::fs::create_dir(dir.at("x.bmp")).unwrap();
    for format in still::EXTENSIONS {
        let path = dir.at("x.bmp").join(format!("a.png.{format}"));
        let op =
            json!({ "op": "image.save", "path": path, "size": [32, 18], "allow_missing": true });
        let answer = ok(session, Verb::Export, json!({ "ops": [op] }));
        let told = &answer["results"][0];
        assert_eq!(
            (&told["format"], &told["size"]),
            (&json!(format), &json!([32, 18]))
        );
        assert_eq!(told["written"], json!([path]));
        assert_eq!(told["missing_files"], json!(["chain.png"]));
        let bytes = std::fs::read(&path).unwrap();
        let start: &[u8] = match *format {
            "jpg" => b"\xff\xd8",
            "png" => b"\x89PNG",
            "dds" => b"DDS ",
            "pfm" => b"PF",
            "hdr" => b"#?",
            _ => b"BM",
        };
        assert!(bytes.starts_with(start), "{format}");
        if *format == "png" {
            let corner = decode(&bytes).rgba[3];
            assert_eq!(corner, 0, "the background is there");
        } else if *format == "bmp" {
            assert_eq!(opaque(&decode(&bytes).rgba).len(), 32 * 18 * 4);
        }
    }
}

/// The preview of an edit does not draw what lies between, and says so.
#[test]
fn a_preview_says_what_it_left_out() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    effect(&dir, 0.2);
    let session = &mut dir.session("dancer.pmm");
    let edit = json!({ "ops": [{ "op": "render.size", "width": 640, "height": 360 }],
        "preview": { "frames": [40] } });
    let answer = ok(session, Verb::Edit, edit);
    let preview = &answer["preview"];
    assert_eq!(preview["warnings"][0]["code"], "FRAMES_SKIPPED", "{answer}");
    let whole = ok(session, Verb::Render, json!({ "frames": [40] }));
    assert_eq!(whole["warnings"], json!([]));
    assert!(picture(&answer) != picture(&whole));
    // A preview that is wrong takes nothing back.
    let edit = json!({ "ops": [{ "op": "render.size", "width": 320 }],
        "preview": { "frames": [1], "from": 2 } });
    let answer = ok(session, Verb::Edit, edit);
    assert_eq!(
        (&answer["applied"], &answer["preview"]),
        (&json!(true), &Value::Null)
    );
    let error = &answer["preview_error"];
    assert_eq!(
        (&error["code"], &error["at"]),
        (&json!("BAD_ARGS"), &json!("preview.from"))
    );
    assert!(answer.get("images").is_none());
}

/// Hours of physics: a picture goes on as a job, a preview takes the end of it and says so.
#[test]
fn what_takes_too_long_is_not_waited_for() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    let far = json!({ "frames": [2_000_000] });
    let answer = ok(session, Verb::Render, far.clone());
    assert_eq!(answer["state"], "running", "{answer}");
    assert!(answer.get("images").is_none());
    let answer = ok(session, Verb::Job, json!({ "cancel": true }));
    assert_eq!(answer["state"], "cancelled", "{answer}");
    let size = json!({ "op": "render.size", "width": 640 });
    let answer = ok(
        session,
        Verb::Edit,
        json!({ "ops": [size], "preview": far }),
    );
    let preview = &answer["preview"];
    assert_eq!(preview["physics"], "preroll", "{answer}");
    assert_eq!(preview["warnings"][0]["code"], "PREROLL");
}

/// Each of `display` changes the picture, for that picture only.
#[test]
fn a_picture_can_show_less_and_more() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    let mut seen = vec![picture(&ok(session, Verb::Render, json!({})))];
    for display in [
        "hide_models",
        "transparent_models",
        "wireframe",
        "rigid_bodies",
    ] {
        let shown = ok(
            session,
            Verb::Render,
            json!({ "display": { display: true } }),
        );
        let shown = picture(&shown);
        assert!(!seen.contains(&shown), "{display}");
        seen.push(shown);
    }
    let again = picture(&ok(session, Verb::Render, json!({})));
    assert!(again == seen[0]);
}

/// What the effect includes from a folder that the session may not read.
#[test]
fn a_file_out_of_bounds_is_not_drawn_with() {
    let (dir, other) = (Scratch::new(&["chain8.pmx"]), Scratch::new(&[]));
    project(&dir.0, &DANCER);
    effect(&dir, 1.0);
    let far = other.at("tint.fxsub");
    std::fs::rename(dir.at("tint.fxsub"), &far).unwrap();
    let text = std::fs::read_to_string(dir.at("post.fx")).unwrap();
    let there = other.0.file_name().unwrap().to_str().unwrap();
    let text = text.replace("tint.fxsub", &format!("../{there}/tint.fxsub"));
    std::fs::write(dir.at("post.fx"), text).unwrap();

    let session = &mut dir.session("dancer.pmm");
    let answer = ok(session, Verb::Render, json!({}));
    assert_eq!(answer["blocked"], json!([far]), "{}", answer["warnings"]);
    assert_eq!(answer["warnings"][0]["code"], "EFFECT");
    let op = json!({ "op": "image.save", "path": dir.at("a.png"), "size": [64, 36] });
    let answer = ok(session, Verb::Export, json!({ "ops": [op] }));
    let result = &answer["results"][0];
    assert_eq!(result["blocked"], json!([far]), "{answer}");
    assert_eq!(result["warnings"][0]["code"], "EFFECT");
}

/// A model whose effect samples an animated texture alone shows in the first picture that is drawn
/// of it, too, and in the first of a video.
#[test]
fn an_animated_texture_is_there_from_the_first_picture() {
    let dir = Scratch::new(&["chain8.pmx", "mmegold/anime.pmm", "mmegold/anime.fx"]);
    let gif = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-mmert/tests/data/blink.gif");
    std::fs::copy(gif, dir.at("blink.gif")).unwrap();
    let effect = dir.at("anime.fx");
    let emm = format!(
        "[Info]\nVersion = 3\n\n[Object]\nPmd0 = chain8.pmx\n\n\
         [Effect]\nDefault = none\nPmd0 = {}\n",
        effect.display()
    );
    std::fs::write(dir.at("anime.emm"), emm).unwrap();
    let session = &mut dir.session("anime.pmm");
    let mut save = |frame: u32, from: u32, effects: bool| {
        let args = json!({ "frame": frame, "from": from, "size": SIZE, "effects": effects,
            "physics": "from_start", "allow_missing": true });
        saved(session, &dir, args).0
    };
    // The texture shows the same frame at both, and the second has a picture before it.
    let (first, second) = (save(2, 2, true), save(2, 0, true));
    let shown = |rgba: &[u8]| rgba.chunks_exact(4).filter(|p| p[..3] != [255; 3]).count();
    let (first, second) = (shown(&first), shown(&second));
    assert!(
        first > 1000 && first.abs_diff(second) < 100,
        "{first} {second}"
    );

    let path = dir.at("v.png");
    let op = json!({ "op": "video.record", "path": path, "to": 2, "size": SIZE,
        "allow_missing": true });
    let answer = ok(session, Verb::Export, json!({ "ops": [op] }));
    let result = &session.finish(answer)["results"][0];
    let files = ["v_00000.png", "v_00001.png", "v_00002.png"].map(|name| dir.at(name));
    let bytes = files.map(|file| std::fs::read(file).unwrap());
    let video = bytes.each_ref().map(|bytes| shown(&decode(bytes).rgba));
    assert!(
        video.iter().all(|n| n.abs_diff(second) < 100),
        "{video:?} {second}"
    );

    // The recording of a person is as it always was.
    let window = recorded(&dir, "anime.pmm", 0, 1);
    let window = [&window[0], &window[1]].map(|rgba| shown(rgba));
    assert!(window[0] + 1000 < window[1], "{window:?}");

    // Nothing in the files is compressed, so that their size is known before.
    let told = result["estimated_bytes"].as_u64().unwrap();
    let real: usize = bytes.iter().map(Vec::len).sum();
    let real = real as u64;
    assert!((real..real + 10_000).contains(&told), "{told} for {real}");
}

/// The background is left out of a PNG, but not when effects draw it.
#[test]
fn a_png_is_clear_where_no_effect_draws() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    effect(&dir, 1.0);
    let session = &mut dir.session("dancer.pmm");
    for effects in [true, false] {
        let path = dir.at(&format!("{effects}.png"));
        let op = json!({ "op": "image.save", "path": path, "size": SIZE, "effects": effects,
            "allow_missing": true });
        ok(session, Verb::Export, json!({ "ops": [op] }));
        let rgba = decode(&std::fs::read(&path).unwrap()).rgba;
        let opaque = rgba.chunks_exact(4).all(|p| p[3] == 255);
        assert_eq!(opaque, effects);
    }
}

#[test]
fn image_save_preserves_effect_target_alpha_in_still_png() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    effect(&dir, 1.0);
    let shader = dir.at("post.fx");
    let source = std::fs::read_to_string(&shader).unwrap();
    let original = "tex2D(KeptSamp, i.Tex).rgb * Tint + tex2D(StampSamp, i.Tex).rgb * 0.25, 1.0";
    assert!(source.contains(original));
    std::fs::write(shader, source.replace(original, "0.25, 0.5, 0.75, 0.5")).unwrap();

    let session = &mut dir.session("dancer.pmm");
    for (name, mut op, active, disabled) in [
        ("default", json!({}), true, false),
        ("frame", json!({ "frame": 0, "effects": true }), true, false),
        (
            "without",
            json!({ "frame": 0, "effects": false }),
            false,
            false,
        ),
        ("disabled", json!({}), false, true),
    ] {
        if disabled {
            ok(
                session,
                Verb::Edit,
                json!({
                    "ops": [{ "op": "effect.set", "enabled": false }]
                }),
            );
        }
        let path = dir.at(&format!("{name}.png"));
        op["op"] = json!("image.save");
        op["path"] = json!(path);
        op["size"] = json!([64, 36]);
        op["allow_missing"] = json!(true);
        let answer = ok(session, Verb::Export, json!({ "ops": [op] }));
        let answer = session.finish(answer);
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["results"][0]["effects"], active, "{answer}");
        let pixels = decode(&std::fs::read(&path).unwrap()).rgba;
        assert_eq!(pixels.len(), 64 * 36 * 4);
        if active {
            assert!(
                pixels.chunks_exact(4).all(|px| px == [64, 128, 191, 128]),
                "{name}: {:?}",
                &pixels[..4]
            );
        } else {
            assert!(pixels.chunks_exact(4).any(|px| px[3] == 0), "{name}");
        }
    }
}

/// A picture is drawn without the files that are not there, and says so.
#[test]
fn a_missing_texture_is_told() {
    let dir = Scratch::new(&["chain8.pmx"]);
    project(&dir.0, &DANCER);
    let session = &mut dir.session("dancer.pmm");
    let told = |answer: &Value| {
        let list = answer["warnings"].as_array().unwrap();
        let mut missing = list.iter().filter(|w| w["code"] == "MISSING_FILES");
        missing.next().map(|w| w["message"].to_string())
    };
    let plain = ok(session, Verb::Render, json!({ "size": 128 }));
    let load = json!({ "op": "model.load", "path": dir.at("chain8.pmx") });
    ok(session, Verb::Edit, json!({ "ops": [load] }));
    let answer = ok(session, Verb::Render, json!({ "size": 128 }));
    let message = told(&answer).unwrap_or_else(|| panic!("{answer}"));
    assert!(message.contains("chain.png"), "{message}");
    assert_eq!(told(&plain), None, "{plain}");
}
