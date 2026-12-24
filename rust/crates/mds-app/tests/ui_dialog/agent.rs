//! What an agent does with `project.*` and `history.*` against the rows of the window that they
//! stand in for: two editors that a person left alike, the window moves one and the operation the
//! other, with the same answers to the same questions.

mod model;
mod pose;
mod scene;
mod selection;

use super::project::{choose, menu_in, Project, ANOTHER, FIT, LOCATE, MISMATCH, MISSING, SKIP};
use super::{fixtures, Rig};
use egui::accesskit::{Action, ActionData, ActionRequest, NodeId, TreeId};
use egui::Role;
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::audio;
use mds_app::editor::Editor;
use mds_app::file::Prompt;
use mds_app::ui::timeline::{self, Row, RowKind};
use mds_app::ui::{
    accessory_panel, background, dialog, edit, file, mocap, model_panel, physics, play, view, Ctx,
};
use mds_doc::{Command, Document, GlobalTrack, OutsideParent, Track};
use mds_formats::path::Access;
use mds_formats::pmm::Pmm;
use mds_formats::pmx::Pmx;
use mds_formats::text::PmxText;
use mds_kinect::{Sensor, VirtualSensor};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The rows that a person pressed before, so that a menu which goes back to its default shows.
const PERSONS: [&[&str]; 3] = [
    &[],
    &["ctl:530", "ctl:499", "menu:285", "key:Shift+G"],
    &["menu:269", "menu:271", "menu:285"],
];

fn run(editor: &mut Editor, id: &str) -> Result<(), String> {
    let mut status = String::new();
    // No context: the question before menu 204 is answered with OK.
    let mut ctx = Ctx {
        editor,
        now_ms: 0,
        egui: None,
        viewport: None,
        status: &mut status,
    };
    mds_app::actions::run(&mut ctx, id)
}

/// `path` as `person` left it, for the window and for the agent.
fn twins(path: &Path, person: &[&str]) -> (Rig, Session) {
    twins_after(path, person, |_| {})
}

/// The same with `last` done by the person on both.
fn twins_after(path: &Path, person: &[&str], last: impl Fn(&mut Editor)) -> (Rig, Session) {
    let [window, agent] = [(); 2].map(|()| {
        let mut editor = Editor::open(path).unwrap();
        let slot = editor.doc.pmm.models.first().map(|m| m.slot);
        for id in person {
            run(&mut editor, id).unwrap();
        }
        if let Some(slot) = slot {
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
        last(&mut editor);
        editor
    });
    let grants = Grants {
        overwrite: true,
        ..Access::default().into()
    };
    (Rig::new(window), Session::over(agent, grants))
}

fn call(session: &mut Session, verb: Verb, op: Value) -> Value {
    session.call(verb, &json!({ "ops": [op] }))
}

fn done(session: &mut Session, verb: Verb, op: Value) {
    let answer = call(session, verb, op);
    assert_eq!(answer["ok"], true, "{answer}");
}

/// The bytes of a save and of the effect mapping, and what neither holds: the editing state, and
/// the menus of the window beside the document.
fn all(editor: &Editor) -> (Vec<u8>, Vec<u8>, String, String) {
    let mut doc = editor.doc.clone();
    for model in &mut doc.edit.models {
        // The bodies are where their last step left them, and the two did not step alike.
        model.physics_pose = None;
    }
    (
        doc.save().unwrap(),
        editor.mme.save_emm(&doc),
        format!("{:?}", doc.edit),
        format!(
            "{:?}",
            (
                editor.options,
                editor.shadow_map,
                editor.shadow_map_display,
                editor.physics.always_on_off,
                editor.mme.switches,
                editor.wave.is_some(),
                editor.modified,
                &editor.path,
            )
        ),
    )
}

fn same(rig: &mut Rig, session: &Session, name: &str) {
    // The next pass of the window.
    rig.editor.pump(0).unwrap();
    let (window, agent) = (all(&rig.editor), all(session.scene().unwrap().0));
    assert!(window.0 == agent.0, "{name}: the bytes of the PMM");
    assert!(window.1 == agent.1, "{name}: the bytes of the mapping");
    assert_eq!(window.2, agent.2, "{name}");
    assert_eq!(window.3, agent.3, "{name}");
}

/// Copies of the fixtures `names`, in one folder.
fn copies(names: &[&str]) -> Project {
    let project = Project::new();
    for name in names {
        let from = fixtures().join(name);
        let to = project.0.join(from.file_name().unwrap());
        fs::copy(from, to).unwrap();
    }
    project
}

const SWING: [&str; 5] = [
    "swing600.pmm",
    "chain8.pmd",
    "chain8.pmx",
    "chain8_ik.pmx",
    "morph4.pmx",
];

#[test]
fn a_new_scene_is_that_of_the_window() {
    let files = copies(&SWING);
    let path = files.0.join("swing600.pmm");
    for person in PERSONS {
        let (mut rig, mut session) = twins(&path, person);
        run(&mut rig.editor, "menu:204").unwrap();
        // The window goes on saving in the file of the scene that is gone, which an agent must not.
        assert_eq!(rig.editor.path.take(), Some(path.clone()));
        let new = json!({ "op": "project.new", "discard_unsaved": true });
        done(&mut session, Verb::Edit, new);
        same(&mut rig, &session, &format!("{person:?}"));
    }
}

#[test]
fn a_project_opens_as_in_the_window() {
    let mut names = SWING.to_vec();
    names.extend(["camera3.pmm", "swing600-nophys.pmm"]);
    names.extend(["pmm1/v1_multi.pmm", "pmm1/v1_rig.pmm", "pmm1/rig3.pmd"]);
    let files = copies(&names);
    for person in PERSONS {
        for name in names.iter().filter(|name| name.ends_with(".pmm")) {
            for row in ["menu:205", "drop:pmm"] {
                let (mut rig, mut session) = twins(&files.0.join("swing600.pmm"), person);
                // Its question would open a window.
                rig.editor.modified = false;
                let path = files.0.join(Path::new(name).file_name().unwrap());
                if row == "menu:205" {
                    file::answer(Some(path.clone()));
                    rig.run(row).unwrap();
                } else {
                    rig.with(|c| file::drop_files(c, std::slice::from_ref(&path)));
                }
                assert_eq!(rig.shown(), None);
                let open = json!({ "op": "project.open", "path": path, "discard_unsaved": true });
                done(&mut session, Verb::Edit, open);
                same(&mut rig, &session, &format!("{row} {name} {person:?}"));
            }
        }
    }
}

#[test]
fn a_save_writes_the_files_of_the_window() {
    let files = copies(&SWING);
    let path = files.0.join("swing600.pmm");
    let other = files.0.join("other.pmm");
    let read =
        |path: &PathBuf| [path.clone(), path.with_extension("emm")].map(|f| fs::read(f).ok());
    let first = read(&path);
    for person in PERSONS {
        for (row, to) in [
            ("menu:207", &path),
            ("key:Ctrl+S", &path),
            ("menu:208", &other),
        ] {
            let (mut rig, mut session) = twins(&path, person);
            let mut save = json!({ "op": "project.save", "overwrite": true });
            if row == "menu:208" {
                // Both add the extension.
                file::answer(Some(to.with_extension("")));
                save["path"] = to.with_extension("").to_str().unwrap().into();
            }
            rig.run(row).unwrap();
            let window = read(to);
            assert!(window.iter().all(Option::is_some) && window != first);
            for (file, data) in [(&path, &first[0]), (&path.with_extension("emm"), &first[1])] {
                match data {
                    Some(data) => fs::write(file, data).unwrap(),
                    None => drop(fs::remove_file(file)),
                }
            }
            done(&mut session, Verb::Export, save);
            assert!(read(to) == window, "{row} {person:?}");
            same(&mut rig, &session, &format!("{row} {person:?}"));
            fs::write(&path, first[0].as_ref().unwrap()).unwrap();
        }
    }
}

/// The buttons of the two dialogs, each with the word for it.
#[test]
fn the_questions_about_a_model_have_the_same_answers() {
    let files = copies(&SWING[1..]);
    let there = |name: &str| files.0.join(name);
    let base = files.0.join("base.pmm");
    let mut editor = Editor::empty();
    editor.apply(Command::NewScene).unwrap();
    editor.load_model(&there("chain8.pmd")).unwrap();
    editor.save_as(&base).unwrap();
    type Press<'a> = (&'a str, Option<&'a str>);
    let rows: [(bool, &str, &[Press], Value); 6] = [
        // Whether the file is there, the dialog, the buttons with the file that is picked.
        (
            false,
            MISSING,
            &[(LOCATE, Some("chain8.pmx"))],
            json!({ "models": [{ "slot": 0, "file": there("chain8.pmx") }] }),
        ),
        (
            false,
            MISSING,
            &[(LOCATE, Some("morph4.pmx")), (FIT, None)],
            json!({ "models": [{ "slot": 0, "file": there("morph4.pmx"), "action": "fit" }] }),
        ),
        (
            false,
            MISSING,
            &[(SKIP, None)],
            json!({ "missing_model": "skip" }),
        ),
        (true, MISMATCH, &[(FIT, None)], json!({ "mismatch": "fit" })),
        (
            true,
            MISMATCH,
            &[(SKIP, None)],
            json!({ "mismatch": "skip" }),
        ),
        (
            true,
            MISMATCH,
            &[(ANOTHER, Some("chain8.pmx"))],
            json!({ "models": [{ "slot": 0, "file": there("chain8.pmx") }] }),
        ),
    ];
    for person in PERSONS {
        for (present, dialog, buttons, answers) in &rows {
            let scene = Project::named("scene");
            let path = scene.write(&[("chain8.pmx", *present), ("morph4.pmx", true)], |p| {
                let m = &mut p.models[0];
                m.bone_pose[1].translation = [1.0, 2.0, 3.0];
                m.selection.selected_bone = 1;
            });
            if *present {
                fs::copy(there("chain8_ik.pmx"), scene.0.join("chain8.pmx")).unwrap();
            }
            let (mut rig, mut session) = twins(&base, person);
            rig.editor.modified = false;
            menu_in(&mut rig, &path);
            assert_eq!(rig.shown(), Some(*dialog));
            for (button, file) in *buttons {
                if let Some(file) = file {
                    file::answer(Some(there(file)));
                }
                choose(&mut rig, button);
            }
            assert_eq!((rig.shown(), &rig.editor.path), (None, &Some(path.clone())));
            let mut open = json!({ "op": "project.open", "path": path, "discard_unsaved": true });
            for (name, value) in answers.as_object().unwrap() {
                open[name] = value.clone();
            }
            done(&mut session, Verb::Edit, open);
            same(&mut rig, &session, &format!("{buttons:?} {person:?}"));
        }
    }
}

#[test]
fn undo_and_redo_are_those_of_the_window() {
    let files = copies(&SWING);
    for person in PERSONS {
        for [undo, redo] in [["key:Ctrl+Z", "key:Ctrl+X"], ["ctl:400", "ctl:401"]] {
            let (mut rig, mut session) = twins(&files.0.join("swing600.pmm"), person);
            for (row, op) in [
                (undo, "history.undo"),
                (undo, "history.undo"),
                (redo, "history.redo"),
                (undo, "history.undo"),
            ] {
                rig.run(row).unwrap();
                done(&mut session, Verb::Edit, json!({ "op": op, "model": "m1" }));
                same(&mut rig, &session, &format!("{row} {person:?}"));
            }
        }
    }
}

/// Where the window asks whether the changes may go, the operation asks for the word for it.
#[test]
fn unsaved_work_is_asked_for_as_in_the_window() {
    let files = copies(&SWING);
    let path = files.0.join("swing600.pmm");
    for saved in [false, true] {
        for (prompt, op) in [
            (Prompt::Open, json!({ "op": "project.open", "path": path })),
            (Prompt::Quit, json!({ "op": "app.quit" })),
        ] {
            let (mut rig, mut session) = twins(&path, &[]);
            if saved {
                rig.editor.save().unwrap();
                let save = json!({ "op": "project.save", "overwrite": true });
                done(&mut session, Verb::Export, save);
            }
            let asks = rig.with(|c| file::confirmation(c, prompt).is_some());
            assert_eq!(asks, !saved);
            let answer = call(&mut session, Verb::Edit, op);
            assert_eq!(answer["ok"], saved, "{answer}");
        }
    }
}

/// Files for the rows below, beside `swing600.pmm`.
const LOADS: [&str; 13] = [
    "swing600.pmm",
    "chain8.pmd",
    "chain8.pmx",
    "chain8_ik.pmx",
    "morph4.pmx",
    "swing600.vmd",
    "script/expected/camera/camera.vmd",
    "accessory/cube.x",
    "accessory/placed.vac",
    "golden2/cube.bmp",
    "media/wav/pcm16_mono_11025.wav",
    "../../../rust/crates/mds-media/tests/fixtures/bgmovie/raw24_topdown.avi",
    "../../../rust/crates/mds-media/tests/fixtures/bgmovie/picture.jpg",
];

/// What a row leaves in the scene, line by line, without where the person stands: a load of the
/// window goes to its mode, selects what it loaded and marks its keys, and an edit must not.
fn scene(editor: &Editor) -> Vec<String> {
    let mut doc = editor.doc.clone();
    let p = &mut doc.pmm;
    (p.selected_model_slot, p.selected_accessory_slot) = (0, 0);
    (p.settings.options[0], p.timeline.edit_mode) = (0, 0);
    let text = format!("{:#?}", Pmm::read(&doc.save().unwrap()).unwrap());
    // The marks of the keys of a model, and of those of the scene.
    let mark = |line: &str| {
        ["allocated:", "selected:"]
            .iter()
            .any(|m| line.starts_with(m))
    };
    let lines = text.lines().filter(|line| !mark(line.trim_start()));
    let mut lines: Vec<_> = lines.map(str::to_owned).collect();
    lines.push(format!("{:?} {}", editor.wave.is_some(), editor.modified));
    lines.push(String::from_utf8_lossy(&editor.mme.save_emm(&doc)).into_owned());
    lines
}

fn same_scene(rig: &mut Rig, session: &Session, name: &str) {
    let differs = difference(rig, session);
    assert!(differs.is_none(), "{name}: {differs:#?}");
}

fn difference(rig: &mut Rig, session: &Session) -> Option<Vec<(usize, (String, String))>> {
    rig.editor.pump(0).unwrap();
    let (window, agent) = (scene(&rig.editor), scene(session.scene().unwrap().0));
    let mut lines = window.iter().cloned().zip(agent.iter().cloned());
    let same = window.len() == agent.len() && lines.all(|(a, b)| a == b);
    let differ = window.into_iter().zip(agent).enumerate();
    (!same).then(|| differ.filter(|(_, (a, b))| a != b).take(20).collect())
}

#[test]
fn a_load_is_that_of_the_window() {
    let files = copies(&LOADS);
    let there = |name: &str| files.0.join(name);
    type Row<'a> = (&'a str, &'a str, Value);
    let load = |op: &str, name: &str| json!({ "op": op, "path": there(name) });
    let back = |kind: &str, name: &str| json!({ "op": "background.set", kind: there(name) });
    let motion = |name: &str, model: &str| json!({ "op": "motion.load", "path": there(name), "model": model });
    let rows: [Row; 15] = [
        ("drop:pmd", "chain8.pmd", load("model.load", "chain8.pmd")),
        ("drop:pmx", "morph4.pmx", load("model.load", "morph4.pmx")),
        ("ctl:435", "morph4.pmx", load("model.load", "morph4.pmx")),
        ("menu:209", "swing600.vmd", motion("swing600.vmd", "m1")),
        ("drop:vmd", "swing600.vmd", motion("swing600.vmd", "m1")),
        ("menu:209", "camera.vmd", motion("camera.vmd", "camera")),
        ("drop:vmd", "camera.vmd", motion("camera.vmd", "camera")),
        ("drop:x", "cube.x", load("accessory.load", "cube.x")),
        ("ctl:472", "cube.x", load("accessory.load", "cube.x")),
        (
            "drop:vac",
            "placed.vac",
            load("accessory.load", "placed.vac"),
        ),
        ("drop:bmp", "cube.bmp", back("picture", "cube.bmp")),
        ("menu:232", "cube.bmp", back("picture", "cube.bmp")),
        ("drop:jpg", "picture.jpg", back("picture", "picture.jpg")),
        (
            "drop:avi",
            "raw24_topdown.avi",
            back("movie", "raw24_topdown.avi"),
        ),
        (
            "menu:213",
            "raw24_topdown.avi",
            back("movie", "raw24_topdown.avi"),
        ),
    ];
    for person in PERSONS {
        for (row, name, op) in &rows {
            let (mut rig, mut session) = twins(&there("swing600.pmm"), person);
            let size = &rig.editor.doc.pmm.settings;
            let size = [0, 0, size.render_width, size.render_height];
            rig.editor.doc.edit.viewport = Some(mds_app::viewport::media_viewport(size));
            let slot = rig.editor.doc.pmm.models[0].slot;
            let to = match *name {
                "camera.vmd" => Command::SelectCameraMode,
                _ => Command::SelectModel(slot),
            };
            rig.editor.apply(to).unwrap();
            let path = there(name);
            match *row {
                "ctl:435" => {
                    let data = fs::read(&path).unwrap();
                    rig.with(|c| model_panel::load(c, &path.to_string_lossy(), data))
                }
                "ctl:472" => {
                    let stored = path.to_string_lossy().replace('/', "\\");
                    rig.with(|c| accessory_panel::load_file(c, &stored, &path))
                }
                "menu:213" => rig.with(|c| background::load_movie_path(c, &path)),
                "menu:232" => rig.with(|c| background::load_picture_path(c, &path)),
                "menu:209" => {
                    file::answer(Some(path));
                    rig.run(row)
                }
                _ => {
                    rig.with(|c| file::drop_files(c, &[path]));
                    assert_eq!(rig.status, "", "{row}");
                    Ok(())
                }
            }
            .unwrap();
            done(&mut session, Verb::Edit, op.clone());
            same_scene(&mut rig, &session, &format!("{row} {name} {person:?}"));
        }
    }
}

/// The rows without a file, one after the other in one scene with something on everything.
#[test]
fn a_switch_and_a_delete_are_those_of_the_window() {
    let files = copies(&LOADS);
    let there = |name: &str| files.0.join(name);
    let path = there("ready.pmm");
    let mut editor = Editor::open(&there("swing600.pmm")).unwrap();
    editor.doc.edit.viewport = Some(mds_app::viewport::media_viewport([0, 0, 640, 360]));
    let mut ready = Rig::new(editor);
    ready.with(|c| {
        let loads = ["cube.x", "cube.x", "cube.bmp", "raw24_topdown.avi"];
        file::drop_files(c, &loads.map(there));
    });
    assert_eq!(ready.status, "");
    let slots: Vec<_> = ready.editor.doc.pmm.models.iter().map(|m| m.slot).collect();
    for command in [
        Command::SetAccessoryParentModel(Some(slots[0])),
        Command::SetCameraParentModel(Some(slots[0])),
        Command::RegisterGlobalKeys(vec![GlobalTrack::Camera, GlobalTrack::Accessory(1)]),
        Command::SelectModel(slots[1]),
        Command::RegisterOutsideParents(vec![
            OutsideParent::None,
            OutsideParent::Bone {
                model: slots[0],
                bone: 1,
            },
        ]),
    ] {
        ready.editor.apply(command).unwrap();
    }
    ready.editor.save_as(&path).unwrap();

    let back = |name: &str, value: Value| json!({ "op": "background.set", name: value });
    let rows = [
        ("menu:216", back("movie_visible", json!(false))),
        ("menu:233", back("picture_visible", json!(false))),
        ("menu:216", back("movie_visible", json!(true))),
        ("menu:233", back("picture_visible", json!(true))),
        ("menu:282", back("black", json!(true))),
        ("key:B", back("black", json!(false))),
        ("menu:244", back("screen_capture", json!("full"))),
        ("menu:245", back("screen_capture", json!("crop_4_3"))),
        (
            "menu:246",
            back("screen_capture", json!("background_movie")),
        ),
        ("menu:243", back("screen_capture", json!("off"))),
        (
            "ctl:473",
            json!({ "op": "accessory.delete", "accessory": "a2" }),
        ),
        ("ctl:437", json!({ "op": "model.delete", "model": "m1" })),
    ];
    for person in PERSONS {
        let (mut rig, mut session) = twins(&path, person);
        for (row, op) in &rows {
            if let ("ctl:473", pmm) = (*row, &rig.editor.doc.pmm) {
                let slot = pmm.accessories[1].slot;
                rig.editor.apply(Command::SelectAccessory(slot)).unwrap();
            }
            // Without a context, its question is answered with OK.
            run(&mut rig.editor, row).unwrap();
            done(&mut session, Verb::Edit, op.clone());
            same_scene(&mut rig, &session, &format!("{row} {op} {person:?}"));
        }
    }
}

/// The sound of the window and that of the agent are one in a test, so they take turns.
#[test]
fn the_sound_is_that_of_the_window() {
    let files = copies(&LOADS);
    let wave = files.0.join("pcm16_mono_11025.wav");
    let start = || {
        audio::set_muted(false);
        audio::set_on_frame_move(false);
        twins(&files.0.join("swing600.pmm"), &[])
    };
    let now = || (audio::muted(), audio::on_frame_move());
    for (row, op) in [
        ("menu:206", json!({ "path": wave })),
        ("drop:wav", json!({ "path": wave })),
        ("menu:284", json!({ "play_on_seek": true })),
        ("menu:297", json!({ "muted": true })),
        ("ctl:534", json!({ "volume": 30 })),
    ] {
        let (mut rig, _) = start();
        match row {
            "drop:wav" => rig.with(|c| file::drop_files(c, std::slice::from_ref(&wave))),
            // The slider stands at 100 less the volume.
            "ctl:534" => rig.with(|c| view::set_frame_volume(c, 70)).unwrap(),
            _ => {
                file::answer(Some(wave.clone()));
                rig.run(row).unwrap();
            }
        }
        let window = now();
        let (_, mut session) = start();
        let mut set = json!({ "op": "audio.set" });
        for (name, value) in op.as_object().unwrap() {
            set[name] = value.clone();
        }
        done(&mut session, Verb::Edit, set);
        assert_eq!(now(), window, "{row}");
        assert_eq!(
            window != (false, false),
            row.starts_with("menu:2") && row != "menu:206"
        );
        same_scene(&mut rig, &session, row);
        let samples = |e: &Editor| e.wave.as_ref().map(|w| w.format.samples_per_sec);
        let agent = samples(session.scene().unwrap().0);
        assert_eq!(samples(&rig.editor), agent, "{row}");
        let volume = |egui: &_, e: &Editor| view::options(egui, e).frame_normalization;
        let (editor, egui) = session.scene().unwrap();
        let agent = volume(egui, editor);
        assert_eq!(volume(&rig.egui, &rig.editor), agent, "{row}");
        assert_eq!(agent, if row == "ctl:534" { 30 } else { 100 });
        let reads = json!({ "reads": [{ "op": "scene.get", "parts": ["audio"] }] });
        let told = session.call(Verb::Read, &reads);
        assert_eq!(told["results"][0]["audio"]["volume"], agent, "{told}");
    }
    let _ = start();
}

type Show = fn(&mut egui::Ui, &mut Ctx);

/// The controls of `role` that `show` draws, after `events`.
fn controls(rig: &mut Rig, show: Show, role: Role, events: Vec<egui::Event>) -> Vec<NodeId> {
    let egui = rig.egui.clone();
    egui.enable_accesskit();
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut out = egui.run_ui(input, |ui| rig.with(|c| show(ui, c)));
    out.textures_delta.clear();
    let nodes = out.platform_output.accesskit_update.unwrap().nodes;
    let nodes = nodes.into_iter().filter(|(_, n)| n.role() == role);
    let nodes: Vec<_> = nodes.collect();
    assert!(nodes.iter().all(|(_, n)| !n.is_disabled()));
    nodes.into_iter().map(|(id, _)| id).collect()
}

fn work(target_node: NodeId, action: Action, value: Option<f64>) -> egui::Event {
    egui::Event::AccessKitActionRequest(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node,
        data: value.map(ActionData::NumericValue),
    })
}

/// As [`same`], with the switches of the window that no document holds, too.
fn same_display(rig: &mut Rig, session: &Session, name: &str) {
    // What an agent sets in the document asks for a save, and what the window sets does not.
    rig.editor.modified |= session.scene().unwrap().0.modified;
    same(rig, session, name);
    let (editor, egui) = session.scene().unwrap();
    let mut options = view::options(&rig.egui, &rig.editor);
    // An agent opens no dialog.
    (options.shadow_color_dialog, options.outline_dialog) = (false, None);
    assert_eq!(options, view::options(egui, editor), "{name}");
    let bodies = physics::bodies_shown(egui, editor);
    assert_eq!(physics::bodies_shown(&rig.egui, &rig.editor), bodies);
}

/// Every row, at rest and while playing. Those that flip are pressed twice.
#[test]
fn the_display_is_that_of_the_window() {
    let files = copies(&SWING);
    type Row = (&'static [&'static str], &'static str, [Value; 2]);
    let flips = |ids, name, first: bool| -> Row { (ids, name, [json!(first), json!(!first)]) };
    let limit = |ids, value: Value| -> Row { (ids, "fps_limit", [value.clone(), value]) };
    let rows = [
        flips(&["menu:211", "ctl:551"], "information", true),
        flips(&["menu:215", "ctl:557"], "coordinate_axis", false),
        flips(&["menu:221"], "ground_shadow", false),
        flips(&["menu:254"], "ground_shadow_transparent", false),
        flips(&["menu:279"], "self_shadow", false),
        flips(&["menu:214", "key:V"], "transparent_models", true),
        flips(&["menu:283", "key:Shift+V"], "hide_models", true),
        flips(&["menu:277"], "antialias", false),
        flips(&["menu:298"], "mipmap", false),
        flips(&["menu:287"], "wireframe", true),
        flips(&["menu:299", "ctl:552"], "low_power", true),
        flips(&["menu:264"], "rigid_bodies", true),
        limit(&["menu:234"], json!("unlimited")),
        limit(&["menu:235"], json!(30)),
        limit(&["menu:236"], json!(60)),
    ];
    for person in PERSONS {
        for playing in [false, true] {
            let (mut rig, mut session) = twins(&files.0.join("swing600.pmm"), person);
            if playing {
                rig.run("ctl:408").unwrap();
                let play = json!({ "op": "playback.set", "playing": true });
                done(&mut session, Verb::Edit, play);
            }
            let mut set = |rig: &mut Rig, row: &str, name: &str, value: &Value| {
                let op = json!({ "op": "display.set", name: value });
                done(&mut session, Verb::Edit, op);
                let place = format!("{row} {value} {playing} {person:?}");
                same_display(rig, &session, &place);
            };
            for (ids, name, values) in &rows {
                for id in *ids {
                    for value in values {
                        rig.run(id).unwrap();
                        set(&mut rig, id, name, value);
                    }
                }
            }
            // The picker of menu 286 does not open while playing.
            if !playing {
                rig.run("menu:286").unwrap();
            }
            rig.with(|c| view::set_outline_color(c, [255, 128, 0]))
                .unwrap();
            set(&mut rig, "menu:286", "outline_color", &json!([1, 0.5, 0]));

            rig.run("menu:248").unwrap();
            controls(&mut rig, view::pass, Role::Slider, vec![]);
            let slider = controls(&mut rig, view::pass, Role::Slider, vec![])[0];
            let moved = work(slider, Action::SetValue, Some(125.0));
            controls(&mut rig, view::pass, Role::Slider, vec![moved]);
            set(&mut rig, "625", "ground_shadow_brightness", &json!(1.25));
        }
    }
}

#[test]
fn the_playing_is_that_of_the_window() {
    let files = copies(&SWING);
    for person in PERSONS {
        for row in ["ctl:408", "key:P"] {
            let (mut rig, mut session) = twins(&files.0.join("swing600.pmm"), person);
            let mut set = |rig: &mut Rig, name: &str, value: Value| {
                let op = json!({ "op": "playback.set", name: value });
                done(&mut session, Verb::Edit, op);
                // The panel has a copy of its own, which a look of an agent brings into the
                // document. Without one the window saves the range that it opened.
                rig.editor.revision();
                same_display(rig, &session, &format!("{row} {name} {person:?}"));
            };
            for (role, at, name, value) in [
                (Role::SpinButton, 0, "start_frame", json!(12)),
                (Role::SpinButton, 1, "stop_frame", json!(34)),
                (Role::CheckBox, 0, "from_current", json!(true)),
                (Role::CheckBox, 1, "stop_at_playhead", json!(true)),
                (Role::CheckBox, 2, "loop", json!(true)),
                (Role::CheckBox, 0, "from_current", json!(false)),
            ] {
                let control = controls(&mut rig, play::show, role, vec![])[at];
                let event = match value.as_f64() {
                    Some(number) => work(control, Action::SetValue, Some(number)),
                    None => work(control, Action::Click, None),
                };
                controls(&mut rig, play::show, role, vec![event]);
                set(&mut rig, name, value);
            }
            rig.run(row).unwrap();
            set(&mut rig, "playing", json!(true));
            rig.editor.pump(500).unwrap();
            let advance = json!({ "op": "playback.advance", "frames": 1, "fps": 2 });
            done(&mut session, Verb::Edit, advance);
            let (editor, _) = session.scene().unwrap();
            assert_eq!((editor.shown_frame(), rig.editor.shown_frame()), (27, 27));
            assert_eq!(editor.playback, rig.editor.playback);
            rig.run(row).unwrap();
            rig.editor.pump(500).unwrap();
            let stop = json!({ "op": "playback.set", "playing": false });
            done(&mut session, Verb::Edit, stop);
            let (window, agent) = (all(&rig.editor), all(session.scene().unwrap().0));
            assert!(window.0 == agent.0 && window.2 == agent.2 && window.3 == agent.3);
            // `StopPlayback` cuts the cursor, a hair before 27, off.
            assert_eq!(rig.editor.current_frame(), 26);
        }
    }
}

/// `camera3.pmm` with an accessory, which hangs on a bone, its keys, bends in the curves, an
/// outside parent on a key and a second bone that moves.
fn with_keys() -> (Project, PathBuf) {
    let files = copies(&[
        "camera3.pmm",
        "chain8.pmd",
        "chain8.pmx",
        "chain8_ik.pmx",
        "morph4.pmx",
        "accessory/cube.x",
    ]);
    let path = files.0.join("ready.pmm");
    let mut rig = Rig::new(Editor::open(&files.0.join("camera3.pmm")).unwrap());
    let cube = files.0.join("cube.x");
    rig.with(|c| file::drop_files(c, &[cube.clone(), cube]));
    assert_eq!(rig.status, "");
    let e = &mut rig.editor;
    let slots: Vec<_> = e.doc.pmm.models.iter().map(|m| m.slot).collect();
    // Copies and stretches of the window lose the parent of the whole model, those of the agent
    // do not.
    let mut on = vec![OutsideParent::None; e.doc.pmm.models[0].selector_pose.len()];
    on[1] = OutsideParent::Bone {
        model: slots[1],
        bone: 1,
    };
    for command in [
        Command::SetFrame(150),
        Command::RegisterGlobalKeys(vec![GlobalTrack::Accessory(0), GlobalTrack::Gravity]),
        Command::SetFrame(200),
        Command::SetAccessoryParentModel(Some(slots[0])),
        Command::RegisterGlobalKeys(vec![GlobalTrack::Accessory(0), GlobalTrack::Accessory(1)]),
        Command::SetCameraParentModel(Some(slots[0])),
        Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]),
        Command::SelectKeys {
            track: Track::Global(GlobalTrack::Camera),
            from: 200,
            to: 400,
        },
        Command::SetKeyInterpolation {
            channel: 1,
            end: true,
            point: [30, 90],
        },
        Command::SelectModel(slots[0]),
        Command::RegisterOutsideParents(on),
        Command::SelectKeys {
            track: Track::Bone(1),
            from: 100,
            to: 300,
        },
        Command::SetKeyInterpolation {
            channel: 3,
            end: false,
            point: [100, 5],
        },
        Command::SetFrame(100),
        Command::SetIkEnabled {
            chain: 0,
            on: false,
        },
        Command::RegisterDisplayKey,
        Command::SetFrame(0),
    ] {
        e.apply(command).unwrap();
    }
    e.save_as(&path).unwrap();
    (files, path)
}

type Keys = Vec<(Track, u32)>;

/// The marks for the keys of `tracks` with a frame in `from..=to`.
fn mark(rig: &mut Rig, tracks: &[Track], from: u32, to: u32) {
    let doc = &rig.editor.doc;
    let frames = |t: &Track| timeline::keys_of(doc, *t).into_iter().map(|k| k.0);
    let of = |t: &Track| {
        let kept = frames(t).filter(|f| (from..=to).contains(f));
        kept.map(|f| (*t, f)).collect::<Keys>()
    };
    let want: Keys = tracks.iter().flat_map(of).collect();
    assert!(!want.is_empty());
    rig.with(|c| timeline::set_marks(c, want)).unwrap();
}

/// Everything on the timeline of the mode of the window.
fn every(doc: &Document) -> Vec<Track> {
    let rows = timeline::rows(doc, &[]);
    let mut tracks: Vec<_> = rows.iter().filter_map(Row::track).collect();
    if doc.pmm.settings.options[0] == 0 {
        let m = doc.selected_model().unwrap();
        tracks = vec![Track::Display];
        tracks.extend((0..m.bone_keys.heads().len() as u32).map(Track::Bone));
        tracks.extend((0..m.morph_keys.heads().len() as u32).map(Track::Morph));
    }
    tracks
}

fn mark_all(rig: &mut Rig, from: u32, to: u32) {
    let tracks = every(&rig.editor.doc);
    mark(rig, &tracks, from, to);
}

fn plus(rig: &mut Rig, kind: RowKind) {
    let rows = timeline::rows(&rig.editor.doc, &[]);
    let row: Row = rows.into_iter().find(|row| row.kind == kind).unwrap();
    rig.with(|c| timeline::click_plus(c, &row)).unwrap();
}

/// What the person has where the row begins: the mode, the model and the frame.
#[derive(Clone, Copy)]
enum Place {
    Model(usize, u32),
    Scene(u32),
}

fn stand(editor: &mut Editor, place: Place) {
    let (mode, frame) = match place {
        Place::Model(i, frame) => {
            let slot = editor.doc.pmm.models[i].slot;
            (Command::SelectModel(slot), frame)
        }
        Place::Scene(frame) => (Command::SelectCameraMode, frame),
    };
    for command in [mode, Command::SetFrame(frame)] {
        editor.apply(command).unwrap();
    }
}

const CAMERA: Track = Track::Global(GlobalTrack::Camera);

/// The factor and the amount of each value: the position, the angles, the distance, the field of view.
const CAMERA_PAIRS: [&str; 16] = [
    "2", "1", "3", "2", "4", "3", "1.5", "10", "0.5", "20", "2", "30", "2", "-10", "0.5", "7",
];

/// The rows that work on the keys that are there: the person marks them, the agent names them.
#[test]
fn an_edit_of_keys_is_that_of_the_window() {
    let (_files, path) = with_keys();
    let globals = json!(["camera", "light", "shadow", "gravity", "accessory:*"]);
    let m1 = json!(["bone:*", "display"]);
    let (first, second) = (Place::Model(0, 0), Place::Model(1, 0));
    let lights = Place::Scene(0);
    // The curve a deleted key leaves follows the check box of the window, which is `curve` here.
    type Row<'a> = (&'a str, Place, Box<dyn Fn(&mut Rig)>, Value);
    fn press(id: &'static str) -> impl Fn(&mut Rig) {
        move |rig: &mut Rig| rig.run(id).unwrap_or_else(|e| panic!("{id}: {e}"))
    }
    fn filled(id: &'static str, values: &'static [&'static str]) -> impl Fn(&mut Rig) {
        move |rig: &mut Rig| {
            rig.run(id).unwrap_or_else(|e| panic!("{id}: {e}"));
            let own = rig.shown().is_some();
            for (i, value) in values.iter().enumerate() {
                match own {
                    true => rig.type_into(i, value),
                    false => edit::set_text(&rig.egui, i, value),
                }
            }
            let end = if own {
                rig.ok()
            } else {
                rig.with(edit::submit)
            };
            end.unwrap_or_else(|e| panic!("{id}: {e}"));
        }
    }
    fn marked(from: u32, to: u32, then: impl Fn(&mut Rig)) -> impl Fn(&mut Rig) {
        move |rig: &mut Rig| {
            mark_all(rig, from, to);
            then(rig);
        }
    }
    fn dragged(by: i32) -> impl Fn(&mut Rig) {
        move |rig: &mut Rig| rig.with(|c| timeline::move_keys(c, by)).unwrap()
    }
    fn channel(rig: &mut Rig, n: usize) {
        rig.with(|c| timeline::update(c, |p| p.curve = n));
    }
    let rows: Vec<Row> = vec![
        (
            "ctl:423",
            first,
            Box::new(marked(100, 300, press("ctl:423"))),
            json!({ "op": "keys.delete", "select": { "tracks": m1, "from": 100, "to": 300 } }),
        ),
        (
            "key:Delete",
            first,
            Box::new(marked(0, 599, press("key:Delete"))),
            json!({ "op": "keys.delete", "select": { "tracks": m1 } }),
        ),
        (
            // Not at frame 0, where the window loses the rest of the light.
            "ctl:423",
            lights,
            Box::new(marked(1, 300, press("ctl:423"))),
            json!({ "op": "keys.delete", "select": { "tracks": globals, "from": 1, "to": 300 } }),
        ),
        (
            "ctl:423",
            lights,
            Box::new(|rig| {
                mark(
                    rig,
                    &[CAMERA, Track::Global(GlobalTrack::Accessory(0))],
                    0,
                    0,
                );
                rig.run("ctl:423").unwrap();
            }),
            json!({ "op": "keys.delete", "select": { "tracks": ["camera", "accessory:a1"], "frames": [0] } }),
        ),
        (
            "mouse:timeline-key-drag",
            first,
            Box::new(marked(200, 599, dragged(17))),
            json!({ "op": "keys.move", "select": { "tracks": m1, "from": 200 }, "by": 17 }),
        ),
        (
            "mouse:timeline-key-drag",
            first,
            Box::new(marked(200, 300, dragged(-500))),
            json!({ "op": "keys.move", "select": { "tracks": m1, "from": 200, "to": 300 }, "by": -500, "fit": "clamp" }),
        ),
        (
            "mouse:timeline-key-drag",
            lights,
            Box::new(marked(200, 300, dragged(900))),
            json!({ "op": "keys.move", "select": { "tracks": globals, "from": 200, "to": 300 }, "by": 900, "fit": "clamp" }),
        ),
        (
            "ctl:432",
            first,
            Box::new(marked(0, 599, |rig| {
                channel(rig, 4);
                rig.run("ctl:432").unwrap();
            })),
            json!({ "op": "keys.curve", "select": { "tracks": m1 }, "curve": "linear" }),
        ),
        (
            "ctl:433",
            first,
            Box::new(|rig| {
                mark(rig, &[Track::Bone(1)], 100, 100);
                channel(rig, 3);
                rig.run("ctl:430").unwrap();
                mark(rig, &[Track::Bone(1), Track::Bone(2)], 200, 599);
                channel(rig, 0);
                rig.run("ctl:431").unwrap();
            }),
            json!({ "op": "keys.curve", "select": { "tracks": ["bone:#1", "bone:#2"], "from": 200 }, "channels": ["x"],
                "from": { "track": "bone:#1", "frame": 100, "channel": "rotation" } }),
        ),
        (
            "ctl:430",
            lights,
            Box::new(|rig| {
                mark(rig, &[CAMERA], 200, 200);
                channel(rig, 6);
                rig.run("ctl:430").unwrap();
                mark(rig, &[CAMERA], 0, 0);
                rig.run("ctl:431").unwrap();
            }),
            json!({ "op": "keys.curve", "select": { "tracks": ["camera"], "frames": [0] }, "from": { "track": "camera", "frame": 200 } }),
        ),
        (
            "mouse:curve-point-drag",
            first,
            Box::new(marked(0, 599, |rig| {
                channel(rig, 2);
                rig.with(|c| timeline::drag_curve_point(c, true, [40, 200]))
                    .unwrap();
                // A drag alone sets no mark that the file is to be saved.
                rig.editor.modified = true;
            })),
            json!({ "op": "keys.curve", "select": { "tracks": ["bone:*"] }, "channels": ["z"], "curve": [null, null, 40, 127] }),
        ),
        (
            "menu:242",
            lights,
            Box::new(marked(201, 400, filled("menu:242", &CAMERA_PAIRS))),
            json!({ "op": "keys.scale", "select": { "tracks": ["camera"], "from": 201 }, "position": { "scale": [2, 3, 4], "add": [1, 2, 3] },
                "rotation_deg": { "scale": [1.5, 0.5, 2], "add": [10, 20, 30] },
                "distance": { "scale": 2, "add": 10 }, "fov_deg": { "scale": 0.5, "add": 7 } }),
        ),
        (
            // The panel shows the Z of a camera on a bone with the other sign than the file has.
            "menu:242",
            lights,
            Box::new(marked(200, 200, filled("menu:242", &CAMERA_PAIRS))),
            json!({ "op": "keys.scale", "select": { "tracks": ["camera"], "frames": [200] }, "position": { "scale": [2, 3, 4], "add": [1, 2, -3] },
                "rotation_deg": { "scale": [1.5, 0.5, 2], "add": [10, 20, 30] },
                "distance": { "scale": 2, "add": 10 }, "fov_deg": { "scale": 0.5, "add": 7 } }),
        ),
        (
            "menu:251",
            first,
            Box::new(marked(
                0,
                599,
                filled("menu:251", CAMERA_PAIRS.split_at(12).0),
            )),
            json!({ "op": "keys.scale", "select": { "tracks": ["bone:*"] }, "position": { "scale": [2, 3, 4], "add": [1, 2, 3] },
                "rotation_deg": { "scale": [1.5, 0.5, 2], "add": [10, 20, 30] } }),
        ),
        (
            "menu:252",
            second,
            Box::new(marked(0, 599, filled("menu:252", &["0.5", "0.25"]))),
            json!({ "op": "keys.scale", "model": "m2", "select": { "tracks": ["morph:*"] }, "value": { "scale": 0.5, "add": 0.25 } }),
        ),
        (
            "menu:219",
            first,
            Box::new(marked(1, 599, filled("menu:219", &["1", "2", "-3"]))),
            json!({ "op": "keys.offset_center", "select": { "tracks": ["bone:@root"], "from": 1 }, "offset": [1, 2, -3] }),
        ),
        (
            "menu:275",
            first,
            Box::new(marked(0, 300, |rig| {
                rig.run("menu:275").unwrap();
                rig.with(|c| mds_app::ui::dialog::set_pick(c, 1));
                rig.ok().unwrap();
                // Nor does this one.
                rig.editor.modified = true;
            })),
            json!({ "op": "keys.physics", "select": { "tracks": ["bone:*"], "to": 300 }, "enabled": false }),
        ),
        (
            "ctl:424",
            first,
            Box::new(filled("ctl:424", &["50", "350", "1.5"])),
            json!({ "op": "keys.retime", "from": 50, "to": 350, "scale": 1.5 }),
        ),
        (
            "ctl:424",
            first,
            Box::new(filled("ctl:424", &["100", "350", "0.01"])),
            json!({ "op": "keys.retime", "from": 100, "to": 350, "scale": 0.01, "tracks": ["bone:*", "morph:*", "display"] }),
        ),
        (
            "menu:255",
            Place::Model(0, 100),
            Box::new(press("menu:255")),
            json!({ "op": "keys.shift_frames", "tracks": ["bone:*"], "action": "insert", "at": 100 }),
        ),
        (
            "key:K",
            Place::Model(0, 100),
            Box::new(press("key:K")),
            json!({ "op": "keys.shift_frames", "tracks": ["bone:*"], "action": "delete", "at": 100 }),
        ),
        (
            "key:U",
            Place::Model(1, 1),
            Box::new(press("key:U")),
            json!({ "op": "keys.shift_frames", "model": "m2", "tracks": ["morph:*"], "action": "insert", "at": 1 }),
        ),
        (
            "menu:258",
            Place::Model(1, 100),
            Box::new(press("menu:258")),
            json!({ "op": "keys.shift_frames", "model": "m2", "tracks": ["morph:*"], "action": "delete", "at": 100 }),
        ),
        (
            "key:I",
            Place::Scene(200),
            Box::new(press("key:I")),
            json!({ "op": "keys.shift_frames", "tracks": ["camera"], "action": "insert", "at": 200 }),
        ),
        (
            "menu:256",
            Place::Scene(200),
            Box::new(press("menu:256")),
            json!({ "op": "keys.shift_frames", "tracks": ["camera"], "action": "delete", "at": 200 }),
        ),
        (
            "menu:257",
            Place::Scene(300),
            Box::new(press("menu:257")),
            json!({ "op": "keys.shift_frames", "tracks": ["light"], "action": "insert", "at": 300 }),
        ),
        (
            "key:J",
            Place::Scene(300),
            Box::new(press("key:J")),
            json!({ "op": "keys.shift_frames", "tracks": ["light"], "action": "delete", "at": 300 }),
        ),
        (
            "menu:222",
            first,
            Box::new(press("menu:222")),
            json!({ "op": "keys.prune" }),
        ),
    ];
    let mut faults = Vec::new();
    for person in PERSONS {
        for (row, place, window, op) in &rows {
            let (mut rig, mut session) = twins_after(&path, person, |e| stand(e, *place));
            window(&mut rig);
            if op["action"] == "insert" && matches!(place, Place::Model(..)) {
                reach_the_keys(&mut rig);
            }
            let mut op = op.clone();
            if op.get("model").is_none() && matches!(place, Place::Model(..)) {
                op["model"] = "m1".into();
            }
            let rebuilds = ["delete", "retime", "shift_frames", "prune"];
            if person.contains(&"ctl:530")
                && rebuilds.iter().any(|o| op["op"] == format!("keys.{o}"))
            {
                op["curve"] = "keep".into();
            }
            done(&mut session, Verb::Edit, op.clone());
            if let Some(differs) = difference(&mut rig, &session) {
                if *row == "ctl:424" {
                    let l = scene(session.scene().unwrap().0);
                    for (i, _) in &differs {
                        println!("{}", l[i - 14..i + 4].join("\n"));
                    }
                }
                faults.push(format!("{row} {op} {person:?}: {differs:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A paste and an insert of the window leave the last frame of the scene behind the keys of a model.
fn reach_the_keys(rig: &mut Rig) {
    let p = &mut rig.editor.doc.pmm;
    let last = p.models.iter().map(|m| m.selection.max_frame as i32).max();
    let registered = &mut p.timeline.last_registered_frame;
    *registered = (*registered).max(last.unwrap());
}

/// Where the copies go, from the keys that the person marks to the frame where they stand.
#[test]
fn a_copy_is_the_paste_of_the_window() {
    let (_files, path) = with_keys();
    type Row<'a> = (&'a str, Place, Box<dyn Fn(&mut Rig)>, Value);
    fn paste(row: &'static str, from: u32, to: u32) -> impl Fn(&mut Rig) {
        move |rig: &mut Rig| {
            mark_all(rig, from, to);
            rig.run("ctl:420").unwrap();
            rig.run(row).unwrap();
        }
    }
    let m1 = json!(["bone:*", "display"]);
    let all = json!(["camera", "light", "shadow", "gravity", "accessory:*"]);
    let rows: Vec<Row> = vec![
        (
            "ctl:421",
            Place::Model(0, 200),
            Box::new(paste("ctl:421", 100, 400)),
            json!({ "tracks": m1, "from": 100, "to": 400 }),
        ),
        (
            "key:Ctrl+V",
            Place::Scene(130),
            Box::new(|rig| {
                mark_all(rig, 150, 400);
                rig.run("key:Ctrl+C").unwrap();
                rig.run("key:Ctrl+V").unwrap();
            }),
            json!({ "tracks": all, "from": 150, "to": 400 }),
        ),
        (
            "ctl:421 on another model",
            Place::Model(0, 30),
            Box::new(|rig| {
                mark_all(rig, 0, 599);
                rig.run("ctl:420").unwrap();
                let slot = rig.editor.doc.pmm.models[2].slot;
                rig.editor.apply(Command::SelectModel(slot)).unwrap();
                rig.run("ctl:421").unwrap();
            }),
            json!({ "tracks": m1, "to_model": "m3" }),
        ),
        (
            "ctl:422",
            Place::Model(0, 700),
            Box::new(|rig| {
                let bones: Vec<_> = every(&rig.editor.doc)
                    .into_iter()
                    .filter(|t| matches!(t, Track::Bone(_)))
                    .collect();
                mark(rig, &bones, 0, 599);
                rig.run("ctl:420").unwrap();
                rig.run("ctl:422").unwrap();
            }),
            json!({ "tracks": ["bone:*"], "mirror": true }),
        ),
        (
            "menu:250",
            Place::Model(0, 50),
            Box::new(|rig| {
                mark(rig, &[Track::Bone(5), Track::Bone(6)], 0, 599);
                rig.run("ctl:420").unwrap();
                rig.editor.apply(Command::SelectBones(vec![4])).unwrap();
                rig.run("menu:250").unwrap();
                rig.with(edit::submit).unwrap();
                rig.editor.apply(Command::SelectBones(vec![])).unwrap();
                rig.editor.doc.pmm.models[0].selection.selected_bone = 1;
            }),
            json!({ "tracks": ["bone:#5", "bone:#6"], "onto": "bone:#4" }),
        ),
        (
            "key:F",
            Place::Scene(300),
            Box::new(|rig| {
                let accessory = |slot| Track::Global(GlobalTrack::Accessory(slot));
                mark(rig, &[accessory(0)], 0, 200);
                rig.run("ctl:420").unwrap();
                rig.editor.apply(Command::SelectAccessory(1)).unwrap();
                rig.run("key:F").unwrap();
                rig.with(edit::submit).unwrap();
            }),
            json!({ "tracks": ["accessory:a1"], "onto": "accessory:a2" }),
        ),
    ];
    let mut faults = Vec::new();
    for person in PERSONS {
        for (row, place, window, args) in &rows {
            let (mut rig, mut session) = twins_after(&path, person, |e| stand(e, *place));
            window(&mut rig);
            reach_the_keys(&mut rig);
            let (Place::Model(_, frame) | Place::Scene(frame)) = *place;
            let mut op = json!({ "op": "keys.copy", "to_frame": frame, "select": {} });
            for (name, value) in args.as_object().unwrap() {
                let at = ["tracks", "from", "to"].contains(&name.as_str());
                let object = if at { &mut op["select"] } else { &mut op };
                object[name] = value.clone();
            }
            if matches!(place, Place::Model(..)) {
                op["model"] = "m1".into();
            }
            done(&mut session, Verb::Edit, op.clone());
            if let Some(differs) = difference(&mut rig, &session) {
                faults.push(format!("{row} {op} {person:?}: {differs:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The register buttons, with values on the screen that no key has.
#[test]
fn a_registration_is_that_of_the_window() {
    let (_files, path) = with_keys();
    fn first(e: &mut Editor) {
        stand(e, Place::Model(0, 100));
        for command in [
            Command::SelectBones(vec![1]),
            Command::SetBonePose {
                bone: 1,
                translation: [7.0, 8.0, 9.0],
                rotation: [0.0, 0.0, 0.0, 1.0],
            },
            Command::SetIkEnabled { chain: 0, on: true },
            // One with a body, which is where the last pass left it.
            Command::SelectBones(vec![1, 5]),
        ] {
            e.apply(command).unwrap();
        }
        e.pump(0).unwrap();
    }
    fn second(e: &mut Editor) {
        stand(e, Place::Model(1, 100));
        for (lane, morph, value) in [(1, 0, 0.5), (2, 2, 0.75)] {
            let select = Command::SelectMorphLane { lane, morph };
            e.apply(select).unwrap();
            e.apply(Command::SetMorph { morph, value }).unwrap();
        }
    }
    fn lights(e: &mut Editor) {
        stand(e, Place::Scene(300));
        let camera = e.doc.camera_controls();
        for command in [
            Command::SelectAccessory(1),
            Command::SetCamera {
                position: [1.0, 2.0, 3.0],
                rotation: camera.rotation,
                distance: -12.0,
                fov: 40.0,
                perspective: false,
            },
            Command::SetLight {
                color: [0.25; 3],
                direction: [0.0, -1.0, 0.0],
            },
            Command::SetSelfShadow {
                mode: 2,
                distance: 0.05,
            },
            Command::SetGravity {
                acceleration: 5.0,
                noise: 3,
                direction: [1.0, 0.0, 0.0],
                noise_enabled: true,
            },
        ] {
            e.apply(command).unwrap();
        }
    }
    type Window = fn(&mut Rig, &str);
    let press: Window = |rig, row| rig.run(row).unwrap();
    type Row<'a> = (&'a str, fn(&mut Editor), Window, Value);
    let rows: Vec<Row> = vec![
        ("ctl:500", first, press, json!(["bone:#1", "bone:#5"])),
        (
            "key:Enter@model-mode",
            first,
            press,
            json!(["bone:#1", "bone:#5"]),
        ),
        ("ctl:438", first, press, json!(["display"])),
        ("menu:229", second, press, json!(["morph:*"])),
        ("key:H", second, press, json!(["morph:*"])),
        ("ctl:524", second, press, json!(["morph:@eye"])),
        ("ctl:527", second, press, json!(["morph:#2"])),
        ("ctl:452", lights, press, json!(["camera"])),
        ("ctl:468", lights, press, json!(["light"])),
        ("ctl:565", lights, press, json!(["shadow"])),
        ("ctl:487", lights, press, json!(["accessory:a2"])),
        (
            "menu:266",
            lights,
            |rig, row| {
                rig.run(row).unwrap();
                rig.with(mds_app::ui::dialog::register_gravity);
                rig.cancel();
            },
            json!(["gravity"]),
        ),
        (
            "key:Enter@camera-mode",
            lights,
            |rig, row| {
                rig.with(|c| {
                    timeline::update(c, |p| {
                        p.global_rows = [true, true, false, true];
                        p.accessory_rows = vec![0];
                    });
                });
                rig.run(row).unwrap();
            },
            json!(["camera", "light", "gravity", "accessory:a1"]),
        ),
        (
            "mouse:timeline-name-rect-click",
            first,
            |rig, _| plus(rig, RowKind::Display),
            json!(["display"]),
        ),
        (
            "mouse:timeline-name-rect-click",
            second,
            |rig, _| plus(rig, RowKind::Morph(1)),
            json!(["morph:#1"]),
        ),
        (
            "mouse:timeline-name-rect-click",
            lights,
            |rig, _| plus(rig, RowKind::Global(GlobalTrack::SelfShadow)),
            json!(["shadow"]),
        ),
    ];
    let mut faults = Vec::new();
    for person in PERSONS {
        for (row, there, window, tracks) in &rows {
            let (mut rig, mut session) = twins_after(&path, person, there);
            window(&mut rig, row);
            let mut op = json!({ "op": "keys.register", "tracks": tracks });
            let slot = rig.editor.doc.pmm.selected_model_slot;
            let models = &rig.editor.doc.pmm.models;
            if rig.editor.doc.pmm.settings.options[0] == 0 {
                let i = models.iter().position(|m| m.slot == slot).unwrap();
                op["model"] = format!("m{}", i + 1).into();
            }
            if person.contains(&"ctl:530") {
                // Without the check box, a camera key keeps the curve that is there.
                let camera = rig.editor.doc.pmm.settings.options[0] != 0;
                op["curve"] = if camera { "keep" } else { "linear" }.into();
                op["physics"] = false.into();
            }
            done(&mut session, Verb::Edit, op.clone());
            if let Some(differs) = difference(&mut rig, &session) {
                faults.push(format!("{row} {op} {person:?}: {differs:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn the_check_boxes_for_keys_are_those_of_the_window() {
    let (_files, path) = with_keys();
    for person in PERSONS {
        for (row, name) in [
            ("ctl:499", "physics"),
            ("ctl:530", "auto_interpolation"),
            ("key:]", "auto_interpolation"),
        ] {
            let (mut rig, mut session) = twins(&path, person);
            // The window toggles.
            let on = !person.contains(&if row == "key:]" { "ctl:530" } else { row });
            rig.run(row).unwrap();
            let mut op = json!({ "op": "keys.options" });
            op[name] = (!on).into();
            done(&mut session, Verb::Edit, op);
            same(&mut rig, &session, &format!("{row} {person:?}"));
        }
    }
}

/// Many keys in one edit against the same ones by the register buttons, a frame at a time.
#[test]
fn keys_in_one_edit_are_those_registered_one_after_the_other() {
    let (_files, path) = with_keys();
    let turned = |degrees: f64| {
        let half = degrees.to_radians() / 2.0;
        [0.0, half.sin() as f32, 0.0, half.cos() as f32]
    };
    // Some of the frames have a key, and the last ones are after all of them.
    let frames: Vec<u32> = (0..60).map(|i| i * 25 + i % 3).collect();
    for person in PERSONS {
        let auto = !person.contains(&"ctl:530");
        let physics = !person.contains(&"ctl:499");
        let (mut rig, mut session) = twins(&path, person);
        let slots: Vec<_> = rig.editor.doc.pmm.models.iter().map(|m| m.slot).collect();
        let curve = if auto { "auto" } else { "linear" };
        let mut window = |command| rig.editor.apply(command).unwrap();
        let mut ops: Vec<Value> = Vec::new();
        let mut keys: Vec<(Value, Vec<Value>)> = Vec::new();
        let mut key = |track: Value, value: Value| match keys.iter_mut().find(|k| k.0 == track) {
            Some((_, of)) => of.push(value),
            None => keys.push((track, vec![value])),
        };
        window(Command::SelectModel(slots[0]));
        for bone in [1, 4] {
            for &frame in &frames {
                window(Command::SetFrame(frame));
                let x = frame as f32 / 8.0;
                let rotation = turned(f64::from(frame) / 10.0);
                let translation = if bone == 1 { [x, 0.5, -x] } else { [0.0; 3] };
                window(Command::SelectBones(vec![bone]));
                window(Command::SetBonePose {
                    bone,
                    translation,
                    rotation,
                });
                window(Command::RegisterBoneKeys);
                let mut value = json!({ "frame": frame, "rotation_quat": rotation, "position": translation, "curve": curve });
                if bone == 6 {
                    value["physics"] = physics.into();
                }
                key(
                    json!({ "model": "m1", "track": format!("bone:#{bone}") }),
                    value,
                );
            }
        }
        for &frame in &frames {
            window(Command::SetFrame(frame));
            let on = frame % 2 == 0;
            window(Command::SetIkEnabled { chain: 0, on });
            window(Command::RegisterDisplayKey);
            let ik = json!([{ "bone": "髪ＩＫ", "enabled": on }]);
            let value = json!({ "frame": frame, "ik": ik });
            key(json!({ "model": "m1", "track": "display" }), value);
        }
        window(Command::SelectModel(slots[1]));
        for &frame in &frames {
            window(Command::SetFrame(frame));
            let value = (frame % 5) as f32 / 4.0;
            window(Command::SetMorph { morph: 2, value });
            window(Command::RegisterMorphKey(2));
            let value = json!({ "frame": frame, "value": value });
            key(json!({ "model": "m2", "track": "morph:#2" }), value);
        }
        window(Command::SelectCameraMode);
        for &frame in &frames {
            window(Command::SetFrame(frame));
            let x = frame as f32 / 8.0;
            window(Command::SetCameraParentModel(None));
            window(Command::SetCamera {
                position: [x, 2.0, -x],
                rotation: [0.0; 3],
                distance: -(20.0 + x),
                fov: 40.0,
                // Named after the field of the file, where 1 is without it.
                perspective: false,
            });
            window(Command::SetLight {
                color: [0.25; 3],
                direction: [x, -1.0, 0.0],
            });
            window(Command::SetGravity {
                acceleration: x,
                noise: 3,
                direction: [1.0, 0.0, 0.0],
                noise_enabled: true,
            });
            let tracks = [
                GlobalTrack::Camera,
                GlobalTrack::Light,
                GlobalTrack::Gravity,
            ];
            window(Command::RegisterGlobalKeys(tracks.to_vec()));
            let camera = json!({ "frame": frame, "position": [x, 2, -x], "rotation_deg": [0, 0, 0],
                "distance": 20.0 + x, "fov_deg": 40, "orthographic": false, "parent": null, "curve": "linear" });
            key(json!({ "track": "camera" }), camera);
            let light =
                json!({ "frame": frame, "color": [0.25, 0.25, 0.25], "direction": [x, -1, 0] });
            key(json!({ "track": "light" }), light);
            let gravity = json!({ "frame": frame, "acceleration": x, "direction": [1, 0, 0], "noise": 3, "noise_enabled": true });
            key(json!({ "track": "gravity" }), gravity);
        }
        for (track, of) in keys {
            let mut op = json!({ "op": "keys.set", "keys": of });
            for (name, value) in track.as_object().unwrap() {
                op[name] = value.clone();
            }
            ops.push(op);
        }
        let answer = session.call(Verb::Edit, &json!({ "ops": ops }));
        assert_eq!(answer["ok"], true, "{answer}");
        let tracks = |editor: &Editor| {
            let p = Pmm::read(&editor.doc.save().unwrap()).unwrap();
            let mut text = format!("{:#?}", (&p.light, &p.gravity, &p.camera));
            for m in &p.models {
                let pools = (&m.bone_keys, &m.morph_keys, &m.display_keys);
                text += &format!("{pools:#?}{}", m.selection.max_frame);
            }
            text.push_str(&p.timeline.last_registered_frame.to_string());
            let mark = |line: &&str| !line.contains("allocated:") && !line.contains("selected:");
            text.lines()
                .filter(mark)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let (window, agent) = (tracks(&rig.editor), tracks(session.scene().unwrap().0));
        let differ = window.iter().zip(&agent).enumerate();
        let differ: Vec<_> = differ.filter(|(_, (a, b))| a != b).take(20).collect();
        assert!(
            differ.is_empty() && window.len() == agent.len(),
            "{person:?}: {differ:#?}"
        );
    }
}

/// Menus 212 and 276: the size that the window records at, and a picture of what it shows.
#[test]
fn a_picture_is_that_of_the_window() {
    for person in PERSONS {
        let project = copies(&SWING);
        let (mut rig, mut session) = twins(&project.0.join("swing600.pmm"), person);
        // The form of menu 212 needs the main window, and applies the same command.
        rig.fill("dlg:IDD_SCREEN_SIZE", &["320", "240"]);
        rig.ok().unwrap();
        let size = json!({ "op": "render.size", "width": 320, "height": 240 });
        done(&mut session, Verb::Edit, size);
        same(&mut rig, &session, "render.size");

        for format in ["png", "bmp", "jpg"] {
            let [window, agent] =
                ["window", "agent"].map(|who| project.0.join(format!("{who}.{format}")));
            file::answer(Some(window.clone()));
            rig.run("menu:276").unwrap();
            let save = json!({ "op": "image.save", "path": agent, "camera": "live",
                "effects": false, "allow_missing": true });
            done(&mut session, Verb::Export, save);
            let [window, agent] = [window, agent].map(|path| fs::read(path).unwrap());
            assert!(window == agent, "{person:?}: {format}");
        }
        same(&mut rig, &session, "image.save");
    }
}

/// Menu 210: the marked keys of the model, and those of the camera, the light and the shadow.
#[test]
fn a_motion_is_that_of_the_window() {
    let (files, path) = with_keys();
    let window = files.0.join("window.vmd");
    let agent = files.0.join("agent.vmd");
    for (i, person) in PERSONS.iter().enumerate() {
        for (place, from, to, keys) in [
            (Place::Model(0, 0), 0, 599, json!(null)),
            (
                Place::Model(0, 0),
                150,
                300,
                json!({ "tracks": ["bone:*", "display"], "from": 150, "to": 300 }),
            ),
            (
                Place::Model(1, 0),
                0,
                0,
                json!({ "tracks": ["bone:*", "morph:*", "display"], "frames": [0] }),
            ),
            (Place::Scene(0), 0, 599, json!(null)),
            (
                Place::Scene(0),
                100,
                200,
                json!({ "tracks": ["camera", "light", "shadow"], "from": 100, "to": 200 }),
            ),
        ] {
            let (mut rig, mut session) = twins_after(&path, person, |e| stand(e, place));
            // The rows of the scene have gravity and the accessories, too, which no motion holds.
            mark_all(&mut rig, from, to);
            file::answer(Some(window.with_extension("")));
            rig.run("menu:210").unwrap();
            let bytes = fs::read(&window).unwrap();
            let content = match place {
                Place::Model(..) => "model",
                Place::Scene(_) => "camera",
            };
            let mut save = json!({ "op": "motion.save", "path": agent.with_extension(""),
                "content": content });
            if let Place::Model(m, _) = place {
                save["model"] = format!("m{}", m + 1).into();
            }
            if !keys.is_null() {
                save["select"] = keys;
            }
            let name = format!("{i} {content} {from}..{to}");
            save["overwrite"] = true.into();
            done(&mut session, Verb::Export, save.clone());
            assert!(fs::read(&agent).unwrap() == bytes, "{name}");

            // The marks of the person are "selected".
            let mut session = Session::over(
                rig.editor,
                Grants {
                    overwrite: true,
                    ..Access::default().into()
                },
            );
            save["select"] = "selected".into();
            done(&mut session, Verb::Export, save);
            assert!(fs::read(&agent).unwrap() == bytes, "{name}, selected");
        }
    }
}

/// Menu 223 and its form: what swings starts anew at the first frame of the video, where the
/// person is elsewhere.
#[test]
fn a_video_is_that_of_the_window() {
    for person in PERSONS {
        let project = copies(&SWING);
        let sound = fixtures().join("media/wav/pcm16_stereo_44100.wav");
        let load = |e: &mut Editor| {
            let path = sound.to_string_lossy().into_owned();
            let data = fs::read(&sound).unwrap();
            for command in [
                Command::LoadWave { path, data },
                Command::SetRenderSize {
                    width: 160,
                    height: 90,
                },
            ] {
                e.apply(command).unwrap();
            }
        };
        let path = project.0.join("swing600.pmm");
        for (row, format, wave) in [("avi", 0, true), ("avi", 0, false), ("png", 1, false)] {
            let (mut rig, mut session) = twins_after(&path, person, load);
            let [window, agent] =
                ["window", "agent"].map(|who| project.0.join(format!("{who}.{row}")));
            file::answer(Some(window.clone()));
            rig.run("menu:223").unwrap();
            for (i, text) in ["20", "26", "59.94"].into_iter().enumerate() {
                rig.type_into(i, text);
            }
            rig.with(|c| dialog::set_pick(c, format));
            rig.with(|c| dialog::set_check(c, 0, wave));
            rig.ok().unwrap();
            let settings = dialog::take_avi_request(&rig.egui).unwrap();
            rig.with(|c| file::record_path(c, &window, &settings))
                .unwrap();
            let mut now = 0;
            while rig.editor.recording.is_some() {
                rig.editor.pump(now * 16).unwrap();
                now += 1;
            }
            let before = all(session.scene().unwrap().0);
            let record = json!({ "op": "video.record", "path": agent, "from": 20, "to": 26,
                "fps": 59.94, "wave": wave, "camera": "live", "physics": "live",
                "allow_missing": true });
            let record = match row {
                // A sequence has no sound to ask for.
                "png" => {
                    let mut record = record;
                    record.as_object_mut().unwrap().remove("wave");
                    record
                }
                _ => record,
            };
            done(&mut session, Verb::Export, record);
            let ended = session.call(Verb::Job, &json!({ "wait_s": 25 }));
            assert_eq!(ended["state"], "done", "{ended}");
            let files = |who: &str| -> Vec<Vec<u8>> {
                let mut paths: Vec<_> = fs::read_dir(&project.0)
                    .unwrap()
                    .map(|f| f.unwrap().path())
                    .filter(|p| {
                        let name = p.file_name().unwrap().to_str().unwrap();
                        name.starts_with(who) && name.ends_with(row)
                    })
                    .collect();
                paths.sort();
                paths.iter().map(|p| fs::read(p).unwrap()).collect()
            };
            let (window, agent) = (files("window"), files("agent"));
            assert!(
                !window.is_empty() && window == agent,
                "{person:?} {row} {wave}"
            );
            assert!(
                all(session.scene().unwrap().0) == before,
                "{person:?} {row}"
            );
            for entry in fs::read_dir(&project.0).unwrap() {
                let file = entry.unwrap().path();
                if file.extension().is_some_and(|e| e == row) {
                    fs::remove_file(file).unwrap();
                }
            }
        }
    }
}

/// One pass of the window, `ms` after the first one, which took the pictures of `sample_fps`.
fn mocap_pass(rig: &mut Rig, ms: u64, sample_fps: i32) {
    mocap::update(&rig.egui, |s| {
        (s.fps, s.fps_since_ms, s.fps_frames) = (sample_fps, ms, 0);
    });
    let egui = rig.egui.clone();
    let mut out = egui.run_ui(egui::RawInput::default(), |ui| {
        rig.with(|c| {
            c.now_ms = ms;
            mocap::pass(ui, c);
        });
    });
    out.textures_delta.clear();
}

/// `chain8_ik.pmx` in a project, with names for its bones that a capture moves in every way: by a
/// rotation, by a position, and by both.
fn performer() -> (Project, PathBuf) {
    let files = copies(&["chain8_ik.pmx"]);
    let (model, project) = (files.0.join("chain8_ik.pmx"), files.0.join("one.pmm"));
    let mut pmx = Pmx::read(&fs::read(&model).unwrap()).unwrap();
    let foot = pmx.bones.iter().position(|b| b.flags & 0x20 != 0).unwrap();
    assert!(foot > 5);
    let encoding = pmx.globals[0];
    for (bone, name) in [(3, "首"), (4, "左足"), (5, "右腕"), (foot, "左足ＩＫ")] {
        pmx.bones[bone].name = PmxText {
            raw: match encoding {
                0 => name.encode_utf16().flat_map(u16::to_le_bytes).collect(),
                _ => name.as_bytes().to_vec(),
            },
            text: name.into(),
        };
    }
    fs::write(&model, pmx.write().unwrap()).unwrap();
    let mut editor = Editor::empty();
    editor.apply(Command::NewScene).unwrap();
    editor.load_model(&model).unwrap();
    // What a lost ankle leaves is the pose at the first frame of the recording.
    for command in [
        Command::SetFrame(10),
        Command::SelectBones(vec![foot as u32]),
        Command::SetBonePose {
            bone: foot as u32,
            translation: [1.0, 2.0, 3.0],
            rotation: [0.0, 0.0, 0.6, 0.8],
        },
        Command::RegisterBoneKeys,
        Command::SetFrame(0),
    ] {
        editor.apply(command).unwrap();
    }
    editor.save_as(&project).unwrap();
    (files, project)
}

/// Menus 291 to 295: a recording that is registered, and one that is given up. The first three
/// passes of the window are the countdown.
#[test]
fn a_recording_is_that_of_the_window() {
    const COUNT: u64 = 40;
    let (files, path) = performer();
    let mut demo = VirtualSensor::demo();
    let samples = (0..COUNT + 3).map(|i| {
        assert!(demo.is_tracking());
        let mut joints = [[0.0; 3]; 23];
        for (id, at) in joints.iter_mut().enumerate() {
            demo.joint(id as i32, at);
        }
        // Both ankles and an elbow go now and then, and are not there at first.
        if i % 16 < 8 {
            for joint in [5, 11, 14] {
                joints[joint][1] = -999.0;
            }
        }
        Some(joints)
    });
    let samples: Vec<_> = samples.collect();
    let file = files.0.join("samples.json");
    fs::write(&file, json!(samples).to_string()).unwrap();
    // The window records from where the person stands, the agent from the frame it gives.
    let stand = |e: &mut Editor, frame| e.apply(Command::SetFrame(frame)).unwrap();

    for (rows, set) in [
        (&[][..], json!({})),
        (&["menu:293"][..], json!({ "mirror": false })),
        (
            &["menu:294", "menu:295"][..],
            json!({ "reset_lost_bones": true, "show_performer": false }),
        ),
    ] {
        for sample_fps in [5, 30, 60] {
            for stop in ["menu:292", "menu:291"] {
                let name = format!("{rows:?} {sample_fps} {stop}");
                let (mut rig, mut session) = twins_after(&path, &[], |e| stand(e, 3));
                stand(&mut rig.editor, 10);
                for row in rows {
                    rig.run(row).unwrap();
                }
                // The window makes the keys when it sees somebody after the last sample.
                let more = samples.last().cloned();
                let sensor = VirtualSensor::replay(samples.clone().into_iter().chain(more));
                rig.with(|c| mocap::start_session(c, Box::new(sensor), false))
                    .unwrap();
                mocap_pass(&mut rig, 0, sample_fps);
                rig.run("menu:292").unwrap();
                for ms in [1500, 3000, 4500] {
                    mocap_pass(&mut rig, ms, sample_fps);
                }
                for i in 1..COUNT {
                    mocap_pass(&mut rig, 4500 + i, sample_fps);
                }
                rig.run(stop).unwrap();
                mocap_pass(&mut rig, 6000, sample_fps);
                assert!(!mocap::state(&rig.egui).kinect, "{name}");

                let mut options = json!({ "op": "mocap.set" });
                let more = set.as_object().unwrap().clone();
                options.as_object_mut().unwrap().extend(more);
                let source = match stop {
                    "menu:292" => json!({ "frames": file }),
                    _ => json!("virtual"),
                };
                for op in [
                    options,
                    json!({ "op": "mocap.start", "source": source, "model": "m1",
                        "sample_fps": sample_fps }),
                    // Three samples.
                    json!({ "op": "mocap.record", "start_frame": 10,
                        "countdown_ms": 3000 / sample_fps }),
                ] {
                    done(&mut session, Verb::Edit, op);
                }
                if stop == "menu:292" {
                    let job = session.call(Verb::Job, &json!({ "wait_s": 25 }));
                    assert_eq!(job["result"]["samples"], COUNT, "{name}: {job}");
                } else {
                    let stop = json!({ "op": "mocap.stop", "discard": true });
                    done(&mut session, Verb::Edit, stop);
                }
                stand(&mut rig.editor, 3);
                same_scene(&mut rig, &session, &name);
            }
        }
    }
}
