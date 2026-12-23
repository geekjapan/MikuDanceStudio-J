//! What an agent does with `project.*` and `history.*` against the rows of the window that they
//! stand in for: two editors that a person left alike, the window moves one and the operation the
//! other, with the same answers to the same questions.

use super::project::{choose, menu_in, Project, ANOTHER, FIT, LOCATE, MISMATCH, MISSING, SKIP};
use super::{fixtures, Rig};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_app::file::Prompt;
use mds_app::ui::{file, Ctx};
use mds_doc::Command;
use mds_formats::path::Access;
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
