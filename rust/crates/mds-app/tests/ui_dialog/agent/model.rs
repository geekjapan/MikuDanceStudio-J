//! The operations on the files and the switches of the models and on the physics against the
//! dialogs, the menus and the buttons of the window.

use super::pose::unselected;
use super::*;
use mds_app::navigation::KeyState;
use mds_app::ui::viewport;
use mds_app::ui::{dialog, help};
use mds_doc::ModelFile;
use mds_formats::pmd::{Pmd, Rigid};
use std::sync::Arc;

type Window = Box<dyn Fn(&mut Rig)>;

/// The models of `swing600.pmm`: a chain of bones with an IK, one with morphs, and the chain as
/// a PMD.
const CHAIN: usize = 0;
const MORPHS: usize = 1;
const PMD: usize = 3;

fn name(model: usize) -> String {
    format!("m{}", model + 1)
}

fn select(editor: &mut Editor, model: usize) {
    let slot = editor.doc.pmm.models[model].slot;
    editor.apply(Command::SelectModel(slot)).unwrap();
}

/// The files of the models. The boxes that a shape does not use still hold the size of the body
/// that was shown before, and the window writes that into the body.
fn files_of(editor: &Editor) -> Vec<String> {
    let clear = |r: &mut Rigid| {
        let axes = [1, 3, 2][usize::from(r.shape).min(2)];
        r.size[axes..].fill(0.0);
    };
    let files = editor.doc.models.iter().map(|file| {
        let mut file = file.clone();
        match &mut file {
            ModelFile::Pmd(p) => {
                let extension = Arc::make_mut(p).extension.as_mut();
                let physics = extension.and_then(|x| x.physics.as_mut());
                physics
                    .into_iter()
                    .flat_map(|x| &mut x.rigids)
                    .for_each(clear);
            }
            ModelFile::Pmx(p) => {
                let rigids = &mut Arc::make_mut(p).rigids;
                rigids.iter_mut().for_each(|r| {
                    let axes = [1, 3, 2][usize::from(r.shape).min(2)];
                    r.size[axes..].fill(0.0);
                });
            }
            ModelFile::Missing => {}
        }
        format!("{file:#?}")
    });
    let lines = files.flat_map(|text| text.lines().map(str::to_owned).collect::<Vec<_>>());
    lines.collect()
}

/// What a save holds, the files of the models, and what the menu of the physics shows.
fn shown(editor: &Editor) -> Vec<String> {
    let mut all = unselected(editor);
    all.extend(files_of(editor));
    let world = &editor.physics;
    all.push(format!("{} {}", world.always_on_off, world.floor()));
    all
}

/// The records of the dialog as OK writes them: a box shows two or three digits, and OK reads all
/// boxes of the record that is selected.
fn write_all(editor: &mut Editor) {
    let mut rig = Rig::new(std::mem::replace(editor, Editor::empty()));
    for model in [CHAIN, PMD] {
        select(&mut rig.editor, model);
        rig.run("dlg:IDD_PHYSICS_MODEL").unwrap();
        let (bodies, joints) = rig.with(|c| dialog::physics_records(c)).unwrap();
        for (page, list, count) in [(800, 704, bodies), (801, 736, joints)] {
            rig.with(|c| dialog::physics_press(c, page)).unwrap();
            for n in 0..count {
                rig.with(|c| dialog::physics_pick(c, list, n)).unwrap();
            }
        }
        rig.ok().unwrap();
    }
    *editor = rig.editor;
}

struct Row {
    name: String,
    /// The one that the person has selected, or the camera.
    model: Option<usize>,
    window: Window,
    op: Value,
}

fn row(
    name: impl Into<String>,
    model: impl Into<Option<usize>>,
    window: impl Fn(&mut Rig) + 'static,
    op: Value,
) -> Row {
    Row {
        name: name.into(),
        model: model.into(),
        window: Box::new(window),
        op,
    }
}

/// Runs the rows and the operations beside them on two editors that stand alike after `last`.
fn compare(path: &Path, last: fn(&mut Editor), rows: &[Row]) {
    let mut faults = Vec::new();
    for Row {
        name,
        model,
        window,
        op,
    } in rows
    {
        let (mut rig, mut session) = twins_after(path, &[], |e| {
            last(e);
            match model {
                Some(model) => select(e, *model),
                None => {
                    e.apply(Command::SelectCameraMode).unwrap();
                    e.seek(0).unwrap();
                }
            }
        });
        let before = shown(&rig.editor);
        window(&mut rig);
        done(&mut session, Verb::Edit, op.clone());
        let (window, agent) = (shown(&rig.editor), shown(session.scene().unwrap().0));
        if window == before {
            faults.push(format!("{name} {op}: the window changed nothing"));
        }
        let mut differ = window.iter().zip(&agent).enumerate();
        if let Some((i, (a, b))) = differ.find(|(_, (a, b))| a != b) {
            let near = window[i.saturating_sub(12)..i].join("\n");
            faults.push(format!("{name} {op}: {near}\nwindow {a}\nagent  {b}"));
        } else if window.len() != agent.len() {
            faults.push(format!("{name} {op}: {} {}", window.len(), agent.len()));
        }
    }
    let first: Vec<_> = faults.iter().take(6).map(String::as_str).collect();
    assert!(faults.is_empty(), "{}\n{}", faults.len(), first.join("\n"));
}

fn swing() -> (Project, PathBuf) {
    let mut names = SWING.to_vec();
    names.push("golden2/cube.bmp");
    let files = copies(&names);
    let path = files.0.join("swing600.pmm");
    (files, path)
}

/// `model.edit_file` with one body.
fn body(model: usize, edit: Value) -> Value {
    json!({ "op": "model.edit_file", "model": name(model), "bodies": [edit] })
}

fn joint(model: usize, edit: Value) -> Value {
    json!({ "op": "model.edit_file", "model": name(model), "joints": [edit] })
}

/// `{ key: value, which: "#n" }`
fn with(which: &str, n: usize, key: &str, value: Value) -> Value {
    json!({ which: format!("#{n}"), key: value })
}

/// The value alone on `axis`.
fn axis_of(axis: usize, value: Value) -> Value {
    let mut part = json!([null, null, null]);
    part[axis] = value;
    part
}

/// Opens the dialog at record `n` of the page `joints`, does `act` and presses OK.
fn on_record(joints: bool, n: usize, act: impl Fn(&mut Rig) + 'static) -> impl Fn(&mut Rig) {
    move |rig: &mut Rig| {
        rig.run("dlg:IDD_PHYSICS_MODEL").unwrap();
        let (page, list) = if joints { (801, 736) } else { (800, 704) };
        rig.with(|c| dialog::physics_press(c, page)).unwrap();
        rig.with(|c| dialog::physics_pick(c, list, n)).unwrap();
        act(rig);
        rig.ok().unwrap();
    }
}

fn typed(id: u32, text: &str) -> impl Fn(&mut Rig) {
    let text = text.to_owned();
    move |rig: &mut Rig| rig.with(|c| dialog::physics_text(c, id, &text)).unwrap()
}

fn pressed(ids: &'static [u32]) -> impl Fn(&mut Rig) {
    move |rig: &mut Rig| {
        for id in ids {
            rig.with(|c| dialog::physics_press(c, *id)).unwrap();
        }
    }
}

fn picked(id: u32, n: usize) -> impl Fn(&mut Rig) {
    move |rig: &mut Rig| rig.with(|c| dialog::physics_pick(c, id, n)).unwrap()
}

/// Every box, list and button of the page of the bodies, on a PMD and on a PMX.
#[test]
fn an_edit_of_a_body_is_that_of_the_dialog() {
    let (_files, path) = swing();
    let mut rows = Vec::new();
    for model in [PMD, CHAIN] {
        let mut add = |id: u32, n: usize, edit: Value, act: Box<dyn Fn(&mut Rig)>| {
            let window = on_record(false, n, act);
            rows.push(row(
                format!("IDD_PHYSICS_MODEL:{id}"),
                model,
                window,
                body(model, edit),
            ));
        };
        let numbers = [
            (718, "mass"),
            (720, "linear_damping"),
            (721, "angular_damping"),
            (722, "restitution"),
            (723, "friction"),
        ];
        for value in [2.5, 0.125] {
            for n in [0, 6] {
                for (id, key) in numbers {
                    let edit = with("body", n, key, json!(value));
                    add(id, n, edit, Box::new(typed(id, &value.to_string())));
                }
                let edit = with("body", n, "size", json!([value]));
                if n == 0 {
                    add(709, n, edit, Box::new(typed(709, &value.to_string())));
                }
            }
            for axis in 0..2 {
                let id = 709 + axis;
                let mut size = json!([null, null]);
                size[axis as usize] = json!(value);
                let edit = with("body", 6, "size", size);
                add(id, 6, edit, Box::new(typed(id, &value.to_string())));
            }
        }
        for value in [33.3, -120.07, 0.01] {
            for (first, key) in [(712, "position"), (715, "rotation_deg")] {
                for axis in 0..3 {
                    let id = first + axis;
                    let edit = with("body", 5, key, axis_of(axis as usize, json!(value)));
                    add(id, 5, edit, Box::new(typed(id, &value.to_string())));
                }
            }
        }
        for text in ["尾", "a b", ""] {
            let edit = with("body", 2, "name", json!(text));
            add(705, 2, edit, Box::new(typed(705, text)));
        }
        for bone in 0..8 {
            let edit = with("body", 4, "bone", json!(format!("#{bone}")));
            if bone != 4 {
                add(707, 4, edit, Box::new(picked(707, bone + 1)));
            }
        }
        let none = with("body", 4, "bone", Value::Null);
        add(707, 4, none, Box::new(picked(707, 0)));
        for group in [1, 9, 16] {
            let edit = with("body", 3, "group", json!(group));
            add(708, 3, edit, Box::new(picked(708, group - 1)));
        }
        for groups in [json!([]), json!([1]), json!([16, 3, 9])] {
            let text: Vec<_> = groups
                .as_array()
                .unwrap()
                .iter()
                .map(Value::to_string)
                .collect();
            let edit = with("body", 3, "no_collide_groups", groups.clone());
            add(719, 3, edit, Box::new(typed(719, &text.join(" "))));
        }
        for (id, n, shape, size) in [
            (726, 5, "sphere", vec![1.5]),
            (727, 5, "box", vec![1.5, 0.2, 3.0]),
            (728, 0, "capsule", vec![1.5, 0.2]),
        ] {
            let edit = json!({ "body": format!("#{n}"), "shape": shape, "size": size });
            let shape = move |rig: &mut Rig| {
                rig.with(|c| dialog::physics_press(c, id)).unwrap();
                for (i, size) in size.iter().enumerate() {
                    typed(709 + i as u32, &size.to_string())(rig);
                }
            };
            add(id, n, edit, Box::new(shape));
        }
        // The body 1 follows its bone, 5 is free and 7 aligned.
        add(
            729,
            1,
            with("body", 1, "mode", json!("physics")),
            Box::new(pressed(&[729])),
        );
        add(
            730,
            5,
            with("body", 5, "mode", json!("bone")),
            Box::new(pressed(&[730])),
        );
        add(
            730,
            7,
            with("body", 7, "mode", json!("bone")),
            Box::new(pressed(&[730])),
        );
        add(
            731,
            7,
            with("body", 7, "mode", json!("physics")),
            Box::new(pressed(&[731])),
        );
        let aligned = with("body", 5, "mode", json!("physics_aligned"));
        add(731, 5, aligned.clone(), Box::new(pressed(&[731])));
        add(685, 0, json!({ "do": "add" }), Box::new(pressed(&[685])));
        for n in 0..8 {
            let delete = with("body", n, "do", json!("delete"));
            add(706, n, delete, Box::new(pressed(&[706])));
        }
        // Copied from 7 and pasted into 0.
        let paste = |rig: &mut Rig| {
            pressed(&[724])(rig);
            picked(704, 0)(rig);
            pressed(&[725])(rig);
        };
        add(
            725,
            7,
            with("body", 0, "copy_from", json!("#7")),
            Box::new(paste),
        );
        let new = |rig: &mut Rig| {
            pressed(&[724, 685, 725])(rig);
            typed(705, "尾")(rig);
        };
        let edit = json!({ "do": "add", "copy_from": "#6", "name": "尾" });
        add(685, 6, edit, Box::new(new));
    }
    compare(&path, write_all, &rows);
}

#[test]
fn an_edit_of_a_joint_is_that_of_the_dialog() {
    let (_files, path) = swing();
    let mut rows = Vec::new();
    for model in [PMD, CHAIN] {
        let mut add = |id: u32, n: usize, edit: Value, act: Box<dyn Fn(&mut Rig)>| {
            let window = on_record(true, n, act);
            rows.push(row(
                format!("IDD_PHYSICS_MODEL:{id}"),
                model,
                window,
                joint(model, edit),
            ));
        };
        for value in [33.3, -77.07] {
            for (ids, key) in [
                ([744, 745, 746], "position"),
                ([754, 755, 756], "rotation_deg"),
                ([757, 759, 761], "move_max"),
                ([747, 758, 760], "move_min"),
                ([763, 765, 767], "rotation_max_deg"),
                ([762, 764, 766], "rotation_min_deg"),
                ([748, 749, 750], "spring_move"),
                ([751, 752, 753], "spring_rotation"),
            ] {
                for (axis, id) in ids.into_iter().enumerate() {
                    let edit = with("joint", 3, key, axis_of(axis, json!(value)));
                    add(id, 3, edit, Box::new(typed(id, &value.to_string())));
                }
            }
        }
        for text in ["結び", ""] {
            let edit = with("joint", 2, "name", json!(text));
            add(740, 2, edit, Box::new(typed(740, text)));
        }
        for n in [0, 3, 7] {
            let to = json!(format!("#{n}"));
            add(
                741,
                4,
                with("joint", 4, "body_a", to.clone()),
                Box::new(picked(741, n)),
            );
            add(
                742,
                5,
                with("joint", 5, "body_b", to.clone()),
                Box::new(picked(742, n)),
            );
            add(
                743,
                6,
                with("joint", 6, "at_bone", to),
                Box::new(picked(743, n)),
            );
        }
        add(735, 0, json!({ "do": "add" }), Box::new(pressed(&[735])));
        for n in 0..7 {
            let delete = with("joint", n, "do", json!("delete"));
            add(737, n, delete, Box::new(pressed(&[737])));
        }
        let paste = |rig: &mut Rig| {
            pressed(&[738])(rig);
            picked(736, 0)(rig);
            pressed(&[739])(rig);
        };
        add(
            739,
            6,
            with("joint", 0, "copy_from", json!("#6")),
            Box::new(paste),
        );
        let new = |rig: &mut Rig| {
            pressed(&[738, 735, 739])(rig);
            typed(740, "結び")(rig);
        };
        let edit = json!({ "do": "add", "copy_from": "#5", "name": "結び" });
        add(735, 5, edit, Box::new(new));
    }
    compare(&path, write_all, &rows);
}

/// Several records in one pass of the dialog, opened from the menu, and in one operation: the
/// deleted ones last, by the numbers from before.
#[test]
fn many_records_at_once_are_those_of_the_dialog() {
    let (_files, path) = swing();
    let window = |rig: &mut Rig| {
        rig.run("menu:262").unwrap();
        pressed(&[685])(rig);
        typed(705, "尾")(rig);
        picked(707, 8)(rig);
        picked(704, 5)(rig);
        typed(718, "3")(rig);
        pressed(&[801, 735])(rig);
        picked(741, 7)(rig);
        picked(742, 8)(rig);
        picked(736, 4)(rig);
        pressed(&[737, 800])(rig);
        picked(704, 2)(rig);
        pressed(&[706])(rig);
        rig.ok().unwrap();
    };
    let op = json!({ "op": "model.edit_file", "model": "m4",
        "bodies": [{ "do": "add", "name": "尾", "bone": "髪3" }, { "body": "#5", "mass": 3 },
            { "body": "#2", "do": "delete" }],
        "joints": [{ "do": "add", "body_a": "#7", "body_b": "尾" }, { "joint": "#4", "do": "delete" }] });
    compare(&path, write_all, &[row("menu:262", PMD, window, op)]);
}

/// A drag of the tools in the view moves the record of the dialog by steps, and its box shows it.
#[test]
fn a_drag_of_a_record_is_the_value_in_its_box() {
    let (_files, path) = swing();
    let drag = |axis: usize, turn: bool, shift: bool, dy: f32| {
        move |rig: &mut Rig| {
            let (x, y) = (690.0 + 40.0 * axis as f32, if turn { 535.0 } else { 575.0 });
            for (y, left) in [
                (y, KeyState::Pressed),
                (y + dy, KeyState::Held),
                (y + dy, KeyState::Released),
            ] {
                let input = viewport::Input {
                    pos: Some([x, y]),
                    size: [800.0, 600.0],
                    left,
                    right: KeyState::Idle,
                    middle: KeyState::Idle,
                    right_double_click: false,
                    pixels: [0, 0],
                    wheel: 0.0,
                    shift,
                    ctrl: false,
                };
                rig.with(|c| viewport::input(c, &input));
            }
            rig.draw(Vec::new());
        }
    };
    // A row down is -0.05, or -0.01 radians.
    let (by, turned) = (json!(-1), json!(-11.46));
    let mut rows = Vec::new();
    for axis in 0..3 {
        for (joints, which, make) in [
            (false, "body", body as fn(usize, Value) -> Value),
            (true, "joint", joint),
        ] {
            for (turn, key, value) in [(false, "position", &by), (true, "rotation_deg", &turned)] {
                let window = on_record(joints, 0, drag(axis, turn, false, 20.0));
                let edit = with(which, 0, key, axis_of(axis, value.clone()));
                rows.push(row(
                    format!("mouse:record-drag {key}"),
                    PMD,
                    window,
                    make(PMD, edit),
                ));
            }
        }
    }
    let window = on_record(false, 0, drag(0, false, true, -20.0));
    let edit = json!({ "body": "#0", "size": [1.25] });
    rows.push(row("mouse:record-drag size", PMD, window, body(PMD, edit)));
    // At 0, so that the steps are what the box shows.
    let zero = |e: &mut Editor| {
        write_all(e);
        let mut rig = Rig::new(std::mem::replace(e, Editor::empty()));
        select(&mut rig.editor, PMD);
        for (joints, ids) in [(false, [712, 713, 714]), (true, [744, 745, 746])] {
            on_record(joints, 0, move |rig| {
                ids.iter().for_each(|id| typed(*id, "0")(rig));
            })(&mut rig);
        }
        *e = rig.editor;
    };
    compare(&path, zero, &rows);
}

#[test]
fn an_english_name_is_that_of_the_dialog() {
    let (_files, path) = swing();
    let mut rows = Vec::new();
    for model in [PMD, CHAIN, MORPHS] {
        let mut add = |id: u32, act: Box<dyn Fn(&mut Rig)>, english: Value| {
            let window = move |rig: &mut Rig| {
                let menu = ["dlg:IDD_ENGLISH_NAMES", "menu:259"][usize::from(model == PMD)];
                rig.run(menu).unwrap();
                act(rig);
                rig.ok().unwrap();
            };
            let op = json!({ "op": "model.edit_file", "model": name(model), "english": english });
            rows.push(row(format!("IDD_ENGLISH_NAMES:{id}"), model, window, op));
        };
        let box_of = |i: usize, text: &'static str| {
            Box::new(move |rig: &mut Rig| rig.type_into(i, text)) as Box<dyn Fn(&mut Rig)>
        };
        add(667, box_of(0, "Miku"), json!({ "name": "Miku" }));
        add(667, box_of(0, ""), json!({ "name": "" }));
        add(668, box_of(1, "one\ntwo"), json!({ "comment": "one\ntwo" }));
        let entry = |combo: usize, n: usize, text: &'static str| {
            Box::new(move |rig: &mut Rig| {
                rig.with(|c| dialog::names_select(c, combo, n)).unwrap();
                rig.type_into(2 + combo, text);
            }) as Box<dyn Fn(&mut Rig)>
        };
        let bones = if model == MORPHS { 2 } else { 8 };
        for n in 0..bones {
            let english = json!({ "bones": [{ "bone": format!("#{n}"), "name": "Bone x" }] });
            add(672, entry(0, n, "Bone x"), english);
        }
        for n in 0..if model == MORPHS { 3 } else { 0 } {
            let english = json!({ "morphs": [{ "morph": format!("#{}", n + 1), "name": "ooh" }] });
            add(676, entry(1, n, "ooh"), english);
        }
        for n in 0..if model == MORPHS { 1 } else { 2 } {
            let english = json!({ "groups": [{ "group": format!("#{n}"), "name": "Part" }] });
            add(680, entry(2, n, "Part"), english);
        }
        let all = |rig: &mut Rig| {
            rig.type_into(0, "Miku");
            rig.type_into(2, "First");
            rig.with(|c| dialog::names_move(c, 0, true)).unwrap();
            rig.type_into(2, "Second");
        };
        let english = json!({ "name": "Miku",
            "bones": [{ "bone": "#0", "name": "First" }, { "bone": "#1", "name": "Second" }] });
        add(669, Box::new(all), english);
    }
    compare(&path, |_| {}, &rows);
}

#[test]
fn a_toon_is_that_of_the_dialog() {
    let (_files, path) = swing();
    let mut rows = Vec::new();
    for slot in 1..=10 {
        for file in ["cube.bmp", "CUBE.BMP"] {
            let window = move |rig: &mut Rig| {
                rig.run("menu:261").unwrap();
                rig.type_into(slot - 1, file);
                rig.ok().unwrap();
            };
            let op = json!({ "op": "model.edit_file", "model": "m4",
                "toons": [{ "slot": slot, "file": file }] });
            rows.push(row(
                format!("IDD_TOON_TEXTURE:{}", 708 + slot),
                PMD,
                window,
                op,
            ));
        }
    }
    compare(&path, |_| {}, &rows);
}

/// The switches of the panel, the thickness and the orders.
#[test]
fn a_switch_of_a_model_is_that_of_the_window() {
    let (_files, path) = swing();
    let mut rows = Vec::new();
    let set = |model: usize, more: Value| {
        let mut op = json!({ "op": "model.set", "model": name(model) });
        let more = more.as_object().unwrap().clone();
        op.as_object_mut().unwrap().extend(more);
        op
    };
    let start = Editor::open(&path).unwrap();
    for model in 0..4 {
        let m = &start.doc.pmm.models[model];
        for (id, key, now) in [
            ("ctl:439", "visible", m.selection.load_complete),
            ("ctl:440", "shadow", m.toon),
            ("ctl:441", "additive", m.post_load),
        ] {
            let window = move |rig: &mut Rig| rig.run(id).unwrap();
            rows.push(row(id, model, window, set(model, json!({ key: now == 0 }))));
        }
        for text in ["0", "0.01", "1.37", "2", "-1.5", "12"] {
            let window = move |rig: &mut Rig| {
                rig.fill("dlg:IDD_EDGE_THICKNESS", &[text]);
                rig.ok().unwrap();
            };
            let value: f64 = text.parse().unwrap();
            let op = set(model, json!({ "edge_thickness": value }));
            rows.push(row("menu:253", model, window, op));
        }
    }
    let ik = |on: bool| {
        set(
            CHAIN,
            json!({ "ik": [{ "bone": "髪ＩＫ", "enabled": on }] }),
        )
    };
    rows.push(row(
        "ctl:445",
        CHAIN,
        |rig| rig.run("ctl:445").unwrap(),
        ik(false),
    ));
    let moved = |id: &'static str| {
        move |rig: &mut Rig| {
            let tool = rig.editor.doc.pmm.timeline.edit_mode;
            rig.run(id).unwrap();
            for (row, up) in [(2, true), (1, true), (3, true)] {
                rig.with(|c| dialog::select_row(c, row)).unwrap();
                rig.with(|c| dialog::move_selected(c, up)).unwrap();
            }
            rig.ok().unwrap();
            // The draw order puts the tool away with the change to the camera.
            rig.editor.doc.pmm.timeline.edit_mode = tool;
        }
    };
    let order = json!(["m3", "m1", "m4", "m2"]);
    for (id, key) in [("menu:288", "draw"), ("menu:289", "calculate")] {
        rows.push(row(
            id,
            CHAIN,
            moved(id),
            json!({ "op": "model.order", key: order }),
        ));
    }
    compare(&path, |_| {}, &rows);
    let off = |e: &mut Editor| {
        select(e, CHAIN);
        run(e, "ctl:445").unwrap();
    };
    let on = row(
        "ctl:444",
        CHAIN,
        |rig| rig.run("ctl:444").unwrap(),
        ik(true),
    );
    compare(&path, off, &[on]);
}

/// The file of menu 263, but for the faces, which the window breaks.
#[test]
fn a_saved_model_is_the_file_of_the_window() {
    let (files, path) = swing();
    let edit = |e: &mut Editor| {
        select(e, PMD);
        let mut rig = Rig::new(std::mem::replace(e, Editor::empty()));
        on_record(false, 5, |rig| {
            typed(718, "4.5")(rig);
            pressed(&[685])(rig);
        })(&mut rig);
        *e = rig.editor;
    };
    let (mut rig, mut session) = twins_after(&path, &[], edit);
    let to = files.0.join("out.pmd");
    // Behind the question of the row for a name.
    rig.with(|c| help::save_enhanced(c, &to)).unwrap();
    let window = fs::read(&to).unwrap();
    fs::remove_file(&to).unwrap();
    done(
        &mut session,
        Verb::Export,
        json!({ "op": "model.save", "model": "m4", "path": to }),
    );
    let agent = fs::read(&to).unwrap();
    let faces = Pmd::read(&fs::read(files.0.join("chain8.pmd")).unwrap());
    let faces = faces.unwrap().indices;
    let mut read = [window, agent].map(|bytes| Pmd::read(&bytes).unwrap());
    let broken = std::mem::replace(&mut read[0].indices, faces.clone());
    assert_ne!(broken, faces);
    assert_eq!(read[1].indices, faces);
    assert_eq!(format!("{:#?}", read[0]), format!("{:#?}", read[1]));
    let shown = [&rig.editor, session.scene().unwrap().0].map(unselected);
    assert_eq!(shown[0], shown[1]);
}

/// Another model from the file that the person writes is not what the file has any more.
#[test]
fn a_model_that_the_window_wrote_over_is_unsaved() {
    let (files, path) = swing();
    let mut rig = Rig::new(Editor::open(&path).unwrap());
    let own = files.0.join("chain8.pmd");
    rig.editor.load_model(&own).unwrap();
    let unsaved = |rig: &Rig| [PMD, PMD + 1].map(|model| rig.editor.doc.has_unsaved_file(model));
    select(&mut rig.editor, PMD);
    on_record(false, 5, |rig| {
        typed(718, "4.5")(rig);
        pressed(&[685])(rig);
    })(&mut rig);
    assert_eq!(unsaved(&rig), [true, false]);
    rig.with(|c| help::save_enhanced(c, &own)).unwrap();
    assert_eq!(unsaved(&rig), [false, true]);
}

#[test]
fn textures_are_read_again_as_in_the_window() {
    let (files, path) = swing();
    let (mut rig, mut session) = twins(&path, &[]);
    fs::copy(files.0.join("cube.bmp"), files.0.join("chain.png")).unwrap();
    rig.run("menu:278").unwrap();
    done(
        &mut session,
        Verb::Edit,
        json!({ "op": "model.reload_textures" }),
    );
    let loaded = |editor: &Editor| {
        let meshes = editor.assets.meshes.iter();
        meshes
            .map(|m| format!("{:?}", m.loaded_textures()))
            .collect::<Vec<_>>()
    };
    let window = loaded(&rig.editor);
    assert!(window.iter().any(|m| m.contains("chain.png")), "{window:?}");
    assert_eq!(loaded(session.scene().unwrap().0), window);
}

#[test]
fn the_physics_menu_is_that_of_the_window() {
    let (_files, path) = swing();
    let mut rows = Vec::new();
    let click = |id: &'static str| move |rig: &mut Rig| rig.run(id).unwrap();
    for (id, mode) in [
        ("menu:265", "always"),
        ("menu:270", "trace"),
        ("menu:272", "off"),
    ] {
        let op = json!({ "op": "physics.set", "mode": mode });
        rows.push(row(id, PMD, click(id), op));
    }
    let play = json!({ "op": "physics.set", "playback_on_off": true });
    rows.push(row("menu:271", PMD, click("menu:271"), play));
    let floor = json!({ "op": "physics.set", "floor": false });
    rows.push(row("menu:285", PMD, click("menu:285"), floor));
    for value in [2.5, -0.75, 1.0] {
        for (id, field) in [(709, 0), (710, 1), (711, 2), (712, 3), (713, 4)] {
            let value = if id == 713 { 7.0 } else { value };
            let gravity = match field {
                0 => json!({ "acceleration": value }),
                4 => json!({ "noise": 7 }),
                n => json!({ "direction": axis_of(n - 1, json!(value)) }),
            };
            let typed = move |rig: &mut Rig| {
                rig.run("menu:266").unwrap();
                rig.type_into(field, &value.to_string());
                rig.draw(Vec::new());
            };
            let set = json!({ "op": "physics.set", "gravity": gravity });
            rows.push(row(format!("IDD_GRAVITY:{id}"), None, typed, set.clone()));
            let registered = move |rig: &mut Rig| {
                typed(rig);
                rig.with(dialog::register_gravity);
                rig.cancel();
                // Nor does an operation mark the keys that it registers.
                let heads = rig.editor.doc.pmm.gravity.heads_mut();
                heads.iter_mut().for_each(|key| key.selected = 0);
            };
            let mut set = set;
            set["frame"] = json!(0);
            rows.push(row("IDD_GRAVITY:1", None, registered, set));
        }
    }
    let noise = |rig: &mut Rig| {
        rig.run("dlg:IDD_GRAVITY").unwrap();
        rig.with(|c| dialog::set_check(c, 0, false));
    };
    let off = json!({ "op": "physics.set", "gravity": { "noise_enabled": false } });
    let noise_off = [row("IDD_GRAVITY:731", PMD, noise, off)];
    compare(&path, |_| {}, &noise_off);
    compare(&path, |_| {}, &rows);
    let off = |e: &mut Editor| run(e, "menu:272").unwrap();
    let on = json!({ "op": "physics.set", "mode": "on_off" });
    compare(&path, off, &[row("menu:269", PMD, click("menu:269"), on)]);
}

fn poses(editor: &Editor) -> String {
    format!("{:?}", editor.physics.body_poses().unwrap())
}

/// The bodies after the change, at rest and while the scene plays.
#[test]
fn the_bodies_move_as_in_the_window() {
    let (_files, path) = swing();
    let ms = |i: u32| (f64::from(i) * 1000.0 / 30.0).ceil() as u64;
    for playing in [false, true] {
        for (id, op) in [
            ("menu:265", json!({ "op": "physics.set", "mode": "always" })),
            ("menu:272", json!({ "op": "physics.set", "mode": "off" })),
            ("menu:285", json!({ "op": "physics.set", "floor": false })),
            ("menu:268", json!({ "op": "physics.reset" })),
        ] {
            let (mut rig, mut session) = twins_after(&path, &[], |e| e.pump(0).unwrap());
            let step = |rig: &mut Rig, session: &mut Session, from: u32, to: u32| {
                for i in from + 1..=to {
                    rig.editor.pump(ms(i)).unwrap();
                }
                let op = json!({ "op": "playback.advance", "frames": to - from });
                done(session, Verb::Edit, op);
            };
            if playing {
                rig.editor.toggle_play(0).unwrap();
                done(
                    &mut session,
                    Verb::Edit,
                    json!({ "op": "playback.set", "playing": true }),
                );
            }
            step(&mut rig, &mut session, 0, 40);
            let agent = |session: &Session| poses(session.scene().unwrap().0);
            assert!(
                poses(&rig.editor) == agent(&session),
                "{id} {playing}: before"
            );
            rig.run(id).unwrap();
            if !playing {
                rig.editor.pump(ms(40)).unwrap();
            }
            done(&mut session, Verb::Edit, op);
            for to in 41..=60 {
                step(&mut rig, &mut session, to - 1, to);
                assert!(
                    poses(&rig.editor) == agent(&session),
                    "{id} {playing}: {to}"
                );
            }
        }
    }
}
