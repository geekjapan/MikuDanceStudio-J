//! What an agent does with `project.*` and `history.*` against the rows of the window that they
//! stand in for: two editors that a person left alike, the window moves one and the operation the
//! other, with the same answers to the same questions.

use super::project::{choose, menu_in, Project, ANOTHER, FIT, LOCATE, MISMATCH, MISSING, SKIP};
use super::{fixtures, Rig};
use egui::accesskit::{Action, ActionData, ActionRequest, NodeId, TreeId};
use egui::Role;
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::audio;
use mds_app::editor::Editor;
use mds_app::file::Prompt;
use mds_app::ui::{accessory_panel, background, file, model_panel, physics, play, view, Ctx};
use mds_doc::{Command, GlobalTrack, OutsideParent};
use mds_formats::path::Access;
use mds_formats::pmm::Pmm;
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
    rig.editor.pump(0).unwrap();
    let (window, agent) = (scene(&rig.editor), scene(session.scene().unwrap().0));
    let differ = window.iter().zip(&agent).enumerate();
    let differ: Vec<_> = differ.filter(|(_, (a, b))| a != b).take(20).collect();
    assert!(
        differ.is_empty() && window.len() == agent.len(),
        "{name}: {differ:#?}"
    );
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
