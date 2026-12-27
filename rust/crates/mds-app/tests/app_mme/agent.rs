//! What an agent does with `effect.*` against the mapping dialog and the menu: two editors on one
//! scene, the window moves one and the operation the other, with the same assignments, the same
//! switches and the same files after it.

use super::access::{draw, ready};
use super::menu::{ctx, run, scratch};
use super::{fixtures, stage, vkd3d_lib};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_app::ui::mme::{answer, dialog, select, select_tab, Row};
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The `offscreen` scene with a second model and more effects beside it: `turn.fx` draws with
/// `draw.fx` into its target.
fn scene(name: &str) -> PathBuf {
    let dir = scratch(name);
    stage("offscreen", &dir, Path::new(""));
    let more = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-mmert/tests/data");
    for file in ["turn.fx", "draw.fx"] {
        fs::copy(more.join(file), dir.join(file)).unwrap();
    }
    fs::copy(
        fixtures().join("mme/effects/offscreen.fx"),
        dir.join("offscreen.fx"),
    )
    .unwrap();
    let pmm = dir.join("offscreen.pmm");
    let mut editor = Editor::open(&pmm).unwrap();
    editor.load_model(&dir.join("morph4.pmx")).unwrap();
    editor.save_as(&pmm).unwrap();
    dir
}

fn open(dir: &Path) -> Editor {
    let mut editor = Editor::open(&dir.join("offscreen.pmm")).unwrap();
    editor.mme.vkd3d = Some(vkd3d_lib());
    editor
}

fn over(editor: Editor) -> Session {
    let grants = Grants {
        overwrite: true,
        ..Access::default().into()
    };
    Session::over(editor, grants)
}

fn call(session: &mut Session, verb: Verb, op: &Value) -> Value {
    let list = if verb == Verb::Read { "reads" } else { "ops" };
    let answer = session.call(verb, &json!({ list: [op] }));
    assert_eq!(answer["ok"], true, "{op}: {answer}");
    answer["results"][0].clone()
}

fn state(editor: &Editor) -> String {
    let mme = &editor.mme;
    let offscreen = mme.offscreen.iter().filter(|(_, all)| !all.is_empty());
    format!(
        "{:#?}\n{:?}\n{:?}\n{:#?}\n{:?}",
        mme.assignments,
        mme.default,
        mme.switches,
        offscreen.collect::<Vec<_>>(),
        mme.log.borrow(),
    )
}

/// What the person does before, on both.
type Before<'a> = &'a [(&'a str, &'a [Row], Option<PathBuf>)];

const MIRROR: Option<&str> = Some("MirrorRT");
const O: Row = Row::Object(0);
const P: Row = Row::Object(1);

struct Same<'a> {
    row: &'a str,
    tab: Option<&'a str>,
    select: &'a [Row],
    file: Option<PathBuf>,
    op: Value,
}

fn press(editor: &mut Editor, row: &str, tab: Option<&str>, rows: &[Row], file: Option<PathBuf>) {
    let targets = editor.mme.offscreen_targets();
    let tab = tab.map(|name| {
        let t = targets.iter().find(|t| t.name == name).unwrap();
        (t.file.clone(), t.name.clone())
    });
    select_tab(tab);
    select(rows);
    if row == "drop:mme-dialog" {
        let mut status = String::new();
        dialog::drop_files(&mut ctx(editor, &mut status), &[file.unwrap()]).unwrap();
    } else {
        if file.is_some() {
            answer(file);
        }
        run(editor, row);
    }
    select_tab(None);
}

#[test]
fn an_operation_leaves_what_the_dialog_leaves() {
    if !ready() {
        return;
    }
    let dir = scene("agent-same");
    let at = |name: &str| dir.join(name);
    let (fx, turn) = (at("mmegold/control.fx"), at("turn.fx"));
    let emd = at("one.emd");
    let text = "[Info]\r\nVersion = 3\r\n\r\n[Effect]\r\nObj = draw.fx\r\nObj[0] = none\r\nObj[0].show = false\r\n";
    fs::write(&emd, text).unwrap();
    let whole = |o: usize| json!([{ "model": format!("m{}", o + 1) }]);
    let assign = |targets: &Value, more: Value| {
        let mut op = json!({ "op": "effect.assign", "targets": targets });
        op.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        op
    };
    let both = json!([{ "model": "m1" }, { "model": "m2" }]);
    let part = json!([{ "model": "m1", "material": 0 }]);
    let set = "menu:mme-dialog-40007";
    let none = || None;
    let same = |row, tab, select, file, op| Same {
        row,
        tab,
        select,
        file,
        op,
    };
    let shown: Before = &[(set, &[Row::Subset(0, 0)], Some(fx.clone()))];
    let removed: Before = &[("ctl:mme-dialog-1008", &[O], None)];
    let everywhere: Before = &[
        (set, &[O], Some(fx.clone())),
        (set, &[Row::Subset(0, 0)], Some(fx.clone())),
    ];
    let hidden: Before = &[("ctl:mme-dialog-1011", &[O, P], None)];
    let file = json!({ "file": fx });
    let there = json!({ "file": fx, "offscreen": "MirrorRT" });
    let rows: Vec<(Before, Same)> = vec![
        (
            &[],
            same(
                "menu:mme-40006",
                None,
                &[],
                none(),
                json!({ "op": "effect.set", "enabled": false }),
            ),
        ),
        (
            &[],
            same(
                "key:Ctrl+Shift+E",
                None,
                &[],
                none(),
                json!({ "op": "effect.set", "enabled": false }),
            ),
        ),
        (
            &[],
            same(
                "menu:mme-40001",
                None,
                &[],
                none(),
                json!({ "op": "effect.set", "auto_reload": false }),
            ),
        ),
        (
            &[],
            same(
                "menu:mme-40022",
                None,
                &[],
                none(),
                json!({ "op": "effect.set", "auto_save_mapping": false }),
            ),
        ),
        (
            &[],
            same(
                set,
                None,
                &[P],
                Some(fx.clone()),
                assign(&whole(1), file.clone()),
            ),
        ),
        (
            hidden,
            same(
                "ctl:mme-dialog-1007",
                None,
                &[O, P],
                Some(turn.clone()),
                assign(&both, json!({ "file": turn })),
            ),
        ),
        (
            hidden,
            same(
                "drop:mme-dialog",
                None,
                &[P],
                Some(fx.clone()),
                assign(&whole(1), file.clone()),
            ),
        ),
        (
            &[],
            same(
                set,
                None,
                &[Row::Subset(0, 0)],
                Some(fx.clone()),
                assign(&part, file.clone()),
            ),
        ),
        (
            &[],
            same(
                set,
                None,
                &[Row::Default],
                Some(fx.clone()),
                assign(&json!(["default"]), file.clone()),
            ),
        ),
        (
            &[],
            same(
                "menu:mme-dialog-40012",
                None,
                &[O],
                none(),
                assign(&whole(0), json!({ "file": null })),
            ),
        ),
        // That of the object takes the place of those of its materials, also where it has it.
        (
            shown,
            same(
                "menu:mme-dialog-40012",
                None,
                &[O],
                none(),
                assign(&whole(0), json!({ "file": null })),
            ),
        ),
        (
            everywhere,
            same(
                set,
                None,
                &[O],
                Some(fx.clone()),
                assign(&whole(0), file.clone()),
            ),
        ),
        (
            shown,
            same(
                "ctl:mme-dialog-1008",
                None,
                &[Row::Subset(0, 0)],
                none(),
                assign(&part, json!({ "file": null })),
            ),
        ),
        (
            &[],
            same(
                "menu:mme-dialog-40013",
                None,
                &[O, P],
                none(),
                assign(&both, json!({ "visible": false })),
            ),
        ),
        (
            hidden,
            same(
                "ctl:mme-dialog-1011",
                None,
                &[P],
                none(),
                assign(&whole(1), json!({ "visible": true })),
            ),
        ),
        (
            &[],
            same(
                "ctl:mme-dialog-1011",
                None,
                &[Row::Subset(0, 0)],
                none(),
                assign(&part, json!({ "visible": false })),
            ),
        ),
        (
            shown,
            same(
                "menu:mme-dialog-40008",
                None,
                &[O],
                none(),
                assign(&whole(0), json!({ "reset": true })),
            ),
        ),
        (
            &[],
            same(
                set,
                MIRROR,
                &[P],
                Some(fx.clone()),
                assign(&whole(1), there.clone()),
            ),
        ),
        (
            &[],
            same(
                "ctl:mme-dialog-1008",
                MIRROR,
                &[P],
                none(),
                assign(&whole(1), json!({ "file": null, "offscreen": "MirrorRT" })),
            ),
        ),
        (
            &[],
            same(
                "ctl:mme-dialog-1011",
                MIRROR,
                &[O],
                none(),
                assign(
                    &whole(0),
                    json!({ "visible": true, "offscreen": "MirrorRT" }),
                ),
            ),
        ),
        (
            removed,
            same(
                "drop:mme-dialog",
                None,
                &[],
                Some(at("offscreen.emm")),
                json!({ "op": "effect.load_mapping", "path": at("offscreen.emm") }),
            ),
        ),
        (
            removed,
            same(
                "menu:mme-dialog-40009",
                None,
                &[],
                Some(at("offscreen.emm")),
                json!({ "op": "effect.load_mapping", "path": at("offscreen.emm") }),
            ),
        ),
        (
            shown,
            same(
                "menu:mme-dialog-40016",
                None,
                &[O, P],
                Some(emd.clone()),
                json!({ "op": "effect.load_mapping", "path": emd, "targets": both }),
            ),
        ),
        (
            shown,
            same(
                "menu:mme-40004",
                None,
                &[],
                none(),
                json!({ "op": "effect.reload" }),
            ),
        ),
    ];
    for (before, same) in rows {
        let [mut window, mut agent] = [(); 2].map(|()| {
            let mut editor = open(&dir);
            draw(&editor).unwrap();
            for (row, rows, file) in before {
                press(&mut editor, row, None, rows, file.clone());
            }
            editor
        });
        // Both have edited an offscreen target before.
        for editor in [&mut window, &mut agent] {
            if same.row == "menu:mme-40004" || same.row == "ctl:mme-dialog-1008" {
                draw(editor).unwrap();
                press(editor, set, MIRROR, &[O], Some(fx.clone()));
            }
        }
        let first = state(&window);
        assert_eq!(first, state(&agent), "{}", same.row);
        press(&mut window, same.row, same.tab, same.select, same.file);
        let mut session = over(agent);
        call(&mut session, Verb::Edit, &same.op);
        let after = state(&window);
        assert_eq!(after, state(session.scene().unwrap().0), "{}", same.op);
        assert!(after != first, "{}: nothing changed", same.row);
        // The next frame loads the same effects again, or none.
        let agent = session.scene().unwrap().0;
        draw(&window).unwrap();
        draw(agent).unwrap();
        assert_eq!(
            *window.mme.log.borrow(),
            *agent.mme.log.borrow(),
            "{}",
            same.op
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

/// `.emm` and `.emd` byte by byte, for the paths in and beside the folder.
#[test]
fn the_mapping_files_are_those_of_the_dialog() {
    let dir = scene("agent-files");
    let mut editor = open(&dir);
    let far = std::env::temp_dir().join("elsewhere.fx");
    for (row, file) in [
        (O, dir.join("turn.fx")),
        (Row::Subset(0, 0), far.clone()),
        (Row::Subset(1, 0), dir.join("mmegold/control.fx")),
        (Row::Default, far),
    ] {
        press(
            &mut editor,
            "menu:mme-dialog-40007",
            None,
            &[row],
            Some(file),
        );
    }
    press(
        &mut editor,
        "ctl:mme-dialog-1011",
        None,
        &[Row::Subset(0, 0)],
        None,
    );
    let window: Vec<_> = [
        ("menu:mme-dialog-40010", None, "window.emm"),
        ("menu:mme-dialog-40017", Some(O), "window.emd"),
        ("menu:mme-dialog-40017", Some(P), "second.emd"),
    ]
    .into_iter()
    .map(|(row, object, name)| {
        let path = dir.join(name);
        press(
            &mut editor,
            row,
            None,
            object.as_slice(),
            Some(path.clone()),
        );
        let bytes = fs::read(&path).unwrap();
        // The folder of an EMD is in the file, its name not.
        fs::remove_file(&path).unwrap();
        (path, object, bytes)
    })
    .collect();
    let mut session = over(editor);
    for (path, object, bytes) in window {
        let mut op = json!({ "op": "effect.save_mapping", "path": path });
        if let Some(object) = object {
            op["target"] = json!({ "model": if object == O { "m1" } else { "m2" } });
        }
        let answer = call(&mut session, Verb::Export, &op);
        assert_eq!(answer["bytes"], bytes.len());
        assert!(fs::read(&path).unwrap() == bytes, "{op}");
    }
    fs::remove_dir_all(dir).unwrap();
}

/// The rows of the list, the log and the assembly say what the windows of MME show, on Main and
/// on the tab of every target; and the targets are known before a frame has loaded an effect.
#[test]
fn a_reading_says_what_the_windows_show() {
    if !ready() {
        return;
    }
    let dir = scene("agent-readings");
    let mut editor = open(&dir);
    press(
        &mut editor,
        "menu:mme-dialog-40007",
        None,
        &[P],
        Some(dir.join("turn.fx")),
    );
    let mut before = over(open(&dir));
    call(
        &mut before,
        Verb::Edit,
        &json!({ "op": "effect.assign", "targets": [{ "model": "m2" }], "file": dir.join("turn.fx") }),
    );
    draw(&editor).unwrap();
    let targets = editor.mme.offscreen_targets();
    assert!(targets.len() > 1, "{targets:?}");
    // The (default) row of the tab has the files as they are found.
    let turn = targets
        .iter()
        .find(|t| t.file.ends_with("turn.fx"))
        .unwrap();
    select_tab(Some((turn.file.clone(), turn.name.clone())));
    let mut status = String::new();
    let (name, text) = dialog::row_text(&ctx(&mut editor, &mut status), Row::Default);
    let draws = dir.join("draw.fx");
    let rows = format!(
        "self=hide; CHAIN*.pmx={}; Miku.pmx=main_default; *=none; ",
        draws.display()
    );
    assert_eq!((name.as_str(), text), ("(default)", rows));
    select_tab(None);
    let list = call(&mut before, Verb::Read, &json!({ "op": "effect.list" }));
    let told: Vec<_> = list["offscreen"].as_array().unwrap().iter().collect();
    let window = targets.iter().map(|t| {
        let rows = t.rows.iter();
        let rows = rows.map(|(pattern, value)| json!({ "pattern": pattern, "value": value }));
        json!({
            "name": t.name,
            "effect": t.file,
            "description": t.description,
            "owners": [{ "model": format!("m{}", t.owner + 1) }],
            "default_rows": rows.collect::<Vec<_>>(),
        })
    });
    assert_eq!(told, window.collect::<Vec<_>>().iter().collect::<Vec<_>>());

    let mut session = over(editor);
    let mut tabs = vec![None];
    tabs.extend(targets.into_iter().map(|t| Some((t.file, t.name))));
    let mut disassembled = 0;
    for tab in tabs {
        select_tab(tab.clone());
        let mut list = json!({ "op": "effect.list" });
        let offscreen = tab.map(|(file, name)| json!({ "effect": file, "name": name }));
        if let Some(offscreen) = &offscreen {
            list["offscreen"] = offscreen.clone();
        }
        let list = call(&mut session, Verb::Read, &list);
        for (o, row) in [O, P].into_iter().enumerate() {
            let mut window = open(&dir);
            press_same(&mut window, session.scene().unwrap().0);
            let mut status = String::new();
            let (name, text) = dialog::row_text(&ctx(&mut window, &mut status), row);
            let told = &list["objects"][o];
            let hides = if told["visible"] == true {
                ""
            } else {
                " (hide)"
            };
            assert_eq!(name, format!("{}{hides}", told["name"].as_str().unwrap()));
            match told["draws_with"].as_str() {
                Some(with) => assert_eq!(with, text),
                None => assert!(["(none)", "(hide)"].contains(&text.as_str()), "{text}"),
            }

            select(&[row]);
            run(&mut window, "menu:mme-dialog-40014");
            let text = dialog::disassembly().unwrap().replace("\r\n", "\n");
            let mut source = json!({ "op": "effect.source", "target": told["object"] });
            if let Some(offscreen) = &offscreen {
                source["offscreen"] = offscreen.clone();
            }
            let mut whole = String::new();
            loop {
                let part = call(&mut session, Verb::Read, &source);
                whole += part["text"].as_str().unwrap();
                match part["next"].as_str() {
                    Some(next) => source["cursor"] = next.into(),
                    None => break,
                }
            }
            assert_eq!(whole, text, "{source}");
            disassembled += usize::from(!text.is_empty());
        }
    }
    select_tab(None);
    assert!(disassembled > 2, "{disassembled}");
    let log = call(&mut session, Verb::Read, &json!({ "op": "effect.log" }));
    let told = log["entries"].as_array().unwrap().iter();
    let told: Vec<_> = told
        .map(|entry| entry["text"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(told, *session.scene().unwrap().0.mme.log.borrow());
    fs::remove_dir_all(dir).unwrap();
}

/// The effects of `to` as those of `from`, loaded by a frame.
fn press_same(to: &mut Editor, from: &Editor) {
    to.mme.assignments = from.mme.assignments.clone();
    to.mme.offscreen = from.mme.offscreen.clone();
    draw(to).unwrap();
}

/// What the window draws again and again leaves room for the rest of the log.
#[test]
fn a_fault_of_every_frame_is_logged_once() {
    if !ready() {
        return;
    }
    let dir = scene("agent-log");
    let file = dir.join("broken.fx");
    let text = "float4 VS() : POSITION { return none(); }\n\
        technique T { pass P { VertexShader = compile vs_3_0 VS(); } }\n";
    fs::write(&file, text).unwrap();
    let mut editor = open(&dir);
    press(&mut editor, "menu:mme-dialog-40007", None, &[O], Some(file));
    draw(&editor).unwrap();
    let lines = editor.mme.log.borrow().len();
    for _ in 0..3 {
        draw(&editor).unwrap();
    }
    let log = editor.mme.log.borrow();
    assert!(
        log.iter().any(|line| line.contains("skipped draws")),
        "{log:?}"
    );
    assert_eq!(log.len(), lines, "{log:?}");
}
