//! `selection.set` and `timeline.seek` against the timeline, the panels and the keys of the
//! window, and `selection.get` against what they show.

use super::*;
use egui::accesskit::{Node, Toggled};
use mds_app::navigation::KeyState;
use mds_app::ui::timeline::Panel;
use mds_app::ui::{bone_panel, morph_panel, viewport};
use mds_doc::value::Value as Shown;
use mds_doc::{CameraControls, ModelFile, ModelFlag};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

type Window = Box<dyn Fn(&mut Rig)>;

struct Step {
    name: String,
    window: Window,
    ops: Vec<Value>,
}

fn step(name: &str, window: impl Fn(&mut Rig) + 'static, ops: Vec<Value>) -> Step {
    Step {
        name: name.into(),
        window: Box::new(window),
        ops,
    }
}

fn set(mut args: Value) -> Value {
    args["op"] = "selection.set".into();
    args
}

fn go(to: Value) -> Value {
    json!({ "op": "timeline.seek", "to": to, "discard_unregistered": true })
}

/// A row of the action table.
fn press(id: &'static str, args: Value) -> Step {
    let press = move |rig: &mut Rig| rig.run(id).unwrap_or_else(|e| panic!("{id}: {e}"));
    step(id, press, vec![set(args)])
}

fn kept(egui: &egui::Context) -> Panel {
    egui.data(|d| d.get_temp(timeline::panel_id())).unwrap()
}

fn keep(egui: &egui::Context, panel: Panel) {
    egui.data_mut(|d| d.insert_temp(timeline::panel_id(), panel));
}

/// The rows of the timeline that are selected beside the document. Until a person picks morphs
/// there, they are those of the panel of morphs.
fn rows(panel: &Panel, doc: &Document) -> impl PartialEq + std::fmt::Debug {
    let slot = doc.pmm.selected_model_slot;
    let picked = panel.morph_rows.clone().filter(|(of, _)| *of == slot);
    let morphs = picked.map(|(_, morphs)| morphs).unwrap_or_else(|| {
        let lanes = doc.selected_model().map(|m| m.selection.selected_morphs);
        lanes.into_iter().flatten().map(|n| n as u32).collect()
    });
    (
        panel.global_rows,
        BTreeSet::from_iter(panel.accessory_rows.clone()),
        panel.display_row,
        BTreeSet::from_iter(morphs),
    )
}

/// What `selection.get` says, without its keys.
fn got(session: &mut Session) -> Value {
    let get = json!({ "reads": [{ "op": "selection.get" }] });
    let mut out = session.call(Verb::Read, &get)["results"][0].take();
    out.as_object_mut().unwrap().remove("keys");
    out
}

/// Runs the rows and the operations beside them on two editors that stand alike, and compares the
/// saves, the editing state and the rows of the timeline. The operation says what it will do, does
/// that, and what it says is what `selection.get` reads.
fn compare(path: &Path, person: &[&str], last: impl Fn(&mut Editor), panel: Panel, steps: &[Step]) {
    for Step { name, window, ops } in steps {
        let (mut rig, mut session) = twins_after(path, person, &last);
        let egui = session.scene().unwrap().1.clone();
        keep(&egui, panel.clone());
        keep(&rig.egui, panel.clone());
        let before = (all(&rig.editor), kept(&rig.egui));
        window(&mut rig);
        assert_eq!(rig.status, "", "{name}");
        let after = (all(&rig.editor), kept(&rig.egui));
        assert!(after != before, "{name}: the window changed nothing");
        for op in ops {
            let name = format!("{name} {op}");
            let before = (all(session.scene().unwrap().0), kept(&egui));
            let trial = json!({ "ops": [op], "dry_run": true });
            let trial = session.call(Verb::Edit, &trial);
            let same = (all(session.scene().unwrap().0), kept(&egui)) == before;
            assert!(same, "{name}: a trial that changes something");
            let done = call(&mut session, Verb::Edit, op.clone());
            assert_eq!(done["ok"], true, "{name}: {done}");
            let mut out = done["results"][0].clone();
            assert_eq!(out, trial["results"][0], "{name}");
            if op["op"] == "selection.set" {
                for more in ["changed", "dropped", "warnings"] {
                    out.as_object_mut().unwrap().remove(more);
                }
                let mut read = got(&mut session);
                read.as_object_mut().unwrap().remove("warnings");
                assert_eq!(out, read, "{name}");
            } else {
                assert_eq!(out["frame"], session.scene().unwrap().0.current_frame());
            }
        }
        same(&mut rig, &session, name);
        let doc = &session.scene().unwrap().0.doc;
        let window = rows(&kept(&rig.egui), &rig.editor.doc);
        assert_eq!(window, rows(&kept(&egui), doc), "{name}");
    }
}

fn on_slot(e: &mut Editor, slot: u8) {
    e.apply(Command::SelectModel(slot)).unwrap();
    e.apply(Command::SelectBones(vec![1, 0])).unwrap();
    e.apply(Command::ClearKeySelection).unwrap();
    for (track, to) in [
        (Track::Bone(1), 400),
        (Track::Display, 0),
        (Track::Global(GlobalTrack::Camera), 0),
    ] {
        let from = 0;
        e.apply(Command::SelectKeys { track, from, to }).unwrap();
    }
}

/// On the model with bodies, IK and many keys, with bones 1 and 2 and some keys selected.
fn on_first(e: &mut Editor) {
    on_slot(e, e.doc.pmm.models[0].slot);
    e.apply(Command::SelectBones(vec![2, 1])).unwrap();
}

fn in_camera_mode(e: &mut Editor) {
    on_first(e);
    e.apply(Command::SelectCameraMode).unwrap();
}

/// Presses 415 with this scope and range.
fn range(scope: usize, [from, to]: [u32; 2]) -> impl Fn(&mut Rig) {
    move |rig| {
        rig.with(|c| {
            timeline::update(c, |p| (p.scope, p.range) = (scope, [from, to]));
            mds_app::actions::run(c, "ctl:415").unwrap();
        });
    }
}

#[test]
fn marks_are_those_of_the_timeline() {
    let (_files, path) = with_keys();
    let bone = Track::Bone(1);
    let cell = |track, frame, shift| {
        move |rig: &mut Rig| {
            rig.with(|c| timeline::click_cell(c, track, frame, shift))
                .unwrap();
        }
    };
    let boxed = |shift| {
        move |rig: &mut Rig| {
            let tracks = [bone, Track::Bone(2)];
            rig.with(|c| timeline::box_select(c, &tracks, 0, 200, shift))
                .unwrap();
        }
    };
    let part = |tracks: Value| json!({ "tracks": tracks, "from": 10, "to": 200 });
    let swept = |tracks| {
        vec![set(
            json!({ "keys": part(tracks), "mode": "replace_tracks" }),
        )]
    };
    let one = json!({ "tracks": ["bone:#1"], "frames": [100] });
    // A click in the grid also clears the marks of the scene, which has no row then.
    let nothing = set(json!({ "keys": null }));
    let steps = [
        step(
            "ctl:415",
            range(0, [10, 200]),
            swept(json!(["bone:*", "display"])),
        ),
        step("ctl:415", range(2, [10, 200]), swept(json!(["bone:*"]))),
        step(
            "ctl:415",
            range(3, [10, 200]),
            swept(json!(["bone:#1", "bone:#2"])),
        ),
        press("ctl:416", json!({ "same_frames": true })),
        step(
            "cell",
            cell(Track::Bone(2), 150, false),
            vec![
                nothing.clone(),
                set(json!({ "keys": { "tracks": ["bone:#2"], "frames": [150] } })),
            ],
        ),
        step(
            "Shift cell",
            cell(bone, 100, true),
            vec![set(json!({ "keys": one, "mode": "remove" }))],
        ),
        step(
            "Shift cell",
            cell(Track::Bone(2), 0, true),
            vec![set(
                json!({ "keys": { "tracks": ["bone:#2"], "frames": [0] }, "mode": "add" }),
            )],
        ),
        step("an empty cell", cell(bone, 7, false), vec![nothing.clone()]),
        step(
            "box",
            boxed(false),
            vec![
                nothing,
                set(json!({ "keys": { "tracks": ["bone:#1", "bone:#2"], "to": 200 } })),
            ],
        ),
        step(
            "Shift box",
            boxed(true),
            vec![set(
                json!({ "keys": { "tracks": ["bone:#1", "bone:#2"], "to": 200 }, "mode": "add" }),
            )],
        ),
        press(
            "menu:217",
            json!({ "keys": { "tracks": ["bone:*"] }, "mode": "add" }),
        ),
        press(
            "menu:218",
            json!({ "keys": { "tracks": ["display"] }, "mode": "add" }),
        ),
        press(
            "menu:274",
            json!({ "keys": { "tracks": ["bone:@physics"], "physics": true } }),
        ),
    ];
    for person in PERSONS {
        compare(&path, person, on_first, Panel::default(), &steps);
    }
    // Those of the morphs, on the model that has some.
    let morphs = |e: &mut Editor| {
        let slot = e.doc.pmm.models[1].slot;
        for command in [
            Command::SelectModel(slot),
            Command::SetFrame(40),
            Command::SetMorph {
                morph: 2,
                value: 0.5,
            },
            Command::RegisterMorphKey(2),
            Command::ClearKeySelection,
            Command::SelectMorphLane { lane: 1, morph: 2 },
        ] {
            e.apply(command).unwrap();
        }
    };
    let steps = [
        step("ctl:415", range(1, [10, 200]), swept(json!(["morph:*"]))),
        step(
            "ctl:415",
            range(4, [0, 200]),
            vec![set(json!({
            "keys": { "tracks": ["morph:#0", "morph:#2"], "to": 200 }, "mode": "replace_tracks" }))],
        ),
        press(
            "menu:220",
            json!({ "keys": { "tracks": ["morph:*"] }, "mode": "add" }),
        ),
    ];
    compare(&path, &[], morphs, Panel::default(), &steps);
    let steps = [
        step("ctl:415", range(0, [10, 200]), swept(json!(["camera"]))),
        step("ctl:415", range(1, [10, 200]), swept(json!(["light"]))),
        step(
            "ctl:415",
            range(4, [10, 200]),
            swept(json!(["accessory:a1"])),
        ),
        press("ctl:416", json!({ "same_frames": true })),
        press(
            "menu:237",
            json!({ "keys": { "tracks": ["camera"] }, "mode": "add" }),
        ),
        press(
            "menu:238",
            json!({ "keys": { "tracks": ["light"] }, "mode": "add" }),
        ),
        press(
            "menu:239",
            json!({ "keys": { "tracks": ["shadow"] }, "mode": "add" }),
        ),
        press(
            "menu:240",
            json!({ "keys": { "tracks": ["gravity"] }, "mode": "add" }),
        ),
        press(
            "menu:241",
            json!({ "keys": { "tracks": ["accessory:*"] }, "mode": "add" }),
        ),
    ];
    for person in PERSONS {
        compare(&path, person, in_camera_mode, Panel::default(), &steps);
    }
}

/// A click on the name of a row, with Shift or without.
fn click(kind: RowKind, shift: bool) -> impl Fn(&mut Rig) {
    move |rig| {
        let label = String::new();
        let row = Row {
            kind: kind.clone(),
            label,
        };
        rig.with(|c| timeline::click_name(c, &row, shift)).unwrap();
    }
}

#[test]
fn rows_are_those_of_the_timeline() {
    let (_files, path) = with_keys();
    let light = RowKind::Global(GlobalTrack::Light);
    let cube = RowKind::Global(GlobalTrack::Accessory(1));
    let camera = RowKind::Global(GlobalTrack::Camera);
    let steps = [
        step(
            "light",
            click(light.clone(), false),
            vec![set(json!({ "rows": ["light"] }))],
        ),
        step(
            "Shift light",
            click(light, true),
            vec![set(json!({ "rows": ["light"], "mode": "add" }))],
        ),
        step(
            "accessory",
            click(cube, false),
            vec![set(json!({ "rows": ["accessory:a2"], "accessory": "a2" }))],
        ),
        step(
            "Shift camera",
            click(camera, true),
            vec![set(json!({ "rows": ["camera"], "mode": "remove" }))],
        ),
        press("key:Down", json!({ "rows": ["light"] })),
    ];
    compare(&path, &[], in_camera_mode, Panel::default(), &steps);
    let on_light = Panel {
        global_rows: [false, true, false, false],
        ..Panel::default()
    };
    let steps = [press("key:Up", json!({ "rows": ["camera"] }))];
    compare(&path, &[], in_camera_mode, on_light, &steps);

    let panel = Panel {
        display_row: true,
        ..Panel::default()
    };
    let steps = [
        step(
            "bone",
            click(RowKind::Bone(3), false),
            vec![set(json!({ "rows": ["bone:#3"] }))],
        ),
        step(
            "Shift bone",
            click(RowKind::Bone(3), true),
            vec![set(
                json!({ "rows": ["bone:#3"], "primary_bone": "#3", "mode": "add" }),
            )],
        ),
        step(
            "Shift bone",
            click(RowKind::Bone(1), true),
            vec![set(json!({ "rows": ["bone:#1"], "mode": "remove" }))],
        ),
        step(
            "display",
            click(RowKind::Display, false),
            vec![set(json!({ "rows": ["display"] }))],
        ),
        step(
            "Shift bone, the primary one",
            click(RowKind::Bone(2), true),
            vec![set(
                json!({ "rows": ["bone:#2"], "primary_bone": "#1", "mode": "remove" }),
            )],
        ),
        step(
            "a group",
            click(RowKind::Header(1), false),
            vec![set(
                json!({ "rows": ["bone:#1", "bone:#2", "bone:#3", "bone:#4"], "primary_bone": "#4" }),
            )],
        ),
        step(
            "Shift group",
            click(RowKind::Header(1), true),
            vec![
                set(json!({ "rows": ["bone:#1", "bone:#2"], "mode": "remove" })),
                set(json!({ "rows": ["bone:#3", "bone:#4"], "primary_bone": "#4", "mode": "add" })),
            ],
        ),
        press("key:Down", json!({ "bones": ["#3"] })),
        press("key:Up", json!({ "bones": ["#1"] })),
    ];
    compare(&path, &[], on_first, panel, &steps);
    let on_last = |e: &mut Editor| {
        on_first(e);
        e.apply(Command::SelectBones(vec![4, 1, 2, 3])).unwrap();
    };
    let steps = [step(
        "Shift bone, the primary one after others",
        click(RowKind::Bone(4), true),
        vec![set(
            json!({ "rows": ["bone:#4"], "primary_bone": "#2", "mode": "remove" }),
        )],
    )];
    compare(&path, &[], on_last, Panel::default(), &steps);
}

#[test]
fn rows_of_morphs_are_those_of_the_timeline() {
    // Morphs 0 and 1 are in the first lane. Until a row is clicked, the rows are those of the panel.
    let (_files, path) = one_with_morphs();
    let in_lanes = |e: &mut Editor| {
        lanes(e, [1, 1, 2, 3]);
        e.doc.pmm.models[0].selection.selected_morphs = [0, 2, 3, -1];
    };
    let morph = RowKind::Morph;
    let steps = [
        step(
            "morph",
            click(morph(1), false),
            vec![set(
                json!({ "rows": ["morph:#1"], "morphs": { "eyebrow": "#1" } }),
            )],
        ),
        step(
            "Shift morph",
            click(morph(1), true),
            vec![set(
                json!({ "rows": ["morph:#1"], "morphs": { "eyebrow": "#1" }, "mode": "add" }),
            )],
        ),
        step(
            "Shift morph, a selected one",
            click(morph(2), true),
            vec![set(json!({ "rows": ["morph:#2"], "mode": "remove" }))],
        ),
        step(
            "the morphs",
            click(RowKind::Header(timeline::MORPHS), false),
            vec![set(
                json!({ "rows": ["morph:#0", "morph:#1", "morph:#2", "morph:#3"] }),
            )],
        ),
        step(
            "the morphs with Shift",
            click(RowKind::Header(timeline::MORPHS), true),
            vec![
                set(json!({ "rows": ["morph:#1"], "mode": "add" })),
                set(json!({ "rows": ["morph:#0", "morph:#2", "morph:#3"], "mode": "remove" })),
            ],
        ),
        step(
            "Shift display",
            click(RowKind::Display, true),
            vec![set(json!({ "rows": ["display"], "mode": "add" }))],
        ),
    ];
    compare(&path, &[], in_lanes, Panel::default(), &steps);
}

/// A scene with `morph4.pmx` alone.
fn one_with_morphs() -> (Project, PathBuf) {
    let files = copies(&["morph4.pmx"]);
    let path = files.0.join("morph.pmm");
    let mut e = Editor::empty();
    e.apply(Command::NewScene).unwrap();
    e.load_model(&files.0.join("morph4.pmx")).unwrap();
    e.save_as(&path).unwrap();
    (files, path)
}

/// Puts the morphs of the first model in these lanes, counted from 1.
fn lanes(e: &mut Editor, lanes: [u8; 4]) {
    if let ModelFile::Pmx(file) = &mut e.doc.models[0] {
        let morphs = &mut Arc::make_mut(file).morphs;
        lanes.into_iter().zip(morphs).for_each(|(n, m)| m.panel = n);
    }
}

/// The right button twice on the picture.
fn twice(rig: &mut Rig) {
    let twice = viewport::Input {
        pos: Some([300.0, 200.0]),
        size: [600.0, 400.0],
        left: KeyState::Idle,
        right: KeyState::Idle,
        middle: KeyState::Idle,
        right_double_click: true,
        pixels: [0, 0],
        wheel: 0.0,
        shift: false,
        ctrl: false,
    };
    rig.with(|c| viewport::input(c, &twice));
}

#[test]
fn the_panels_select_the_same() {
    let (_files, path) = with_keys();
    let bones = |rig: &mut Rig, additive: bool, boxed: bool| {
        let bones = viewport::rig(&rig.editor).unwrap();
        // Every bone at its own place, 20 pixels apart.
        let places = (0..bones.bones.len() as i32).map(|i| Some(([20 * i, 50], 1.0)));
        let places: Vec<_> = places.collect();
        let (marks, first) = match boxed {
            true => {
                let marks = viewport::box_select(&bones, &places, [50, 0], [90, 99], additive);
                (marks.unwrap(), bones.selected_bone)
            }
            false => viewport::pick(&bones, &places, 60, 50, additive).unwrap(),
        };
        let list = viewport::selection_list(&marks, first);
        rig.editor.apply(Command::SelectBones(list)).unwrap();
    };
    let steps = [
        press("ctl:491", json!({ "tool": "box" })),
        press("ctl:492", json!({ "tool": "move" })),
        press("ctl:493", json!({ "tool": "rotate" })),
        press("key:Z", json!({ "tool": "move" })),
        press("key:X", json!({ "tool": "rotate" })),
        press("key:C", json!({ "tool": "none" })),
        press(
            "ctl:494",
            json!({ "bones": ["@operable"], "mode": "add", "tool": "select" }),
        ),
        press(
            "key:A",
            json!({ "bones": ["@operable"], "mode": "add", "tool": "select" }),
        ),
        press(
            "ctl:501",
            json!({ "bones": ["@unregistered"], "primary_bone": null, "tool": "select" }),
        ),
        press(
            "key:S",
            json!({ "bones": ["@unregistered"], "primary_bone": null, "tool": "select" }),
        ),
        press(
            "menu:273",
            json!({ "bones": ["@physics"], "primary_bone": "#7" }),
        ),
        step(
            "pick",
            move |rig| bones(rig, false, false),
            vec![set(json!({ "bones": ["#3"] }))],
        ),
        step(
            "Shift pick",
            move |rig| bones(rig, true, false),
            vec![set(
                json!({ "bones": ["#3"], "primary_bone": "#3", "mode": "add" }),
            )],
        ),
        step(
            "box",
            move |rig| bones(rig, false, true),
            vec![set(json!({ "bones": ["#3", "#4"] }))],
        ),
        step(
            "Shift box",
            move |rig| bones(rig, true, true),
            vec![set(json!({ "bones": ["#3", "#4"], "mode": "add" }))],
        ),
        step(
            "ctl:471",
            |rig| rig.with(|c| accessory_panel::select(c, 1)).unwrap(),
            vec![set(json!({ "accessory": "a2" }))],
        ),
    ];
    let posed = |e: &mut Editor| {
        on_first(e);
        let pose = Command::SetBonePose {
            bone: 3,
            translation: [1.0, 2.0, 3.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        };
        e.apply(pose).unwrap();
        e.apply(Command::SelectAccessory(0)).unwrap();
    };
    let steps_back = [
        press("ctl:490", json!({ "tool": "select" })),
        step(
            "mouse:rmb-dblclick",
            twice,
            vec![set(json!({ "tool": "select" }))],
        ),
    ];
    let moving = |e: &mut Editor| {
        posed(e);
        e.apply(Command::SetEditMode(4)).unwrap();
    };
    for person in PERSONS {
        compare(&path, person, posed, Panel::default(), &steps);
        compare(&path, person, moving, Panel::default(), &steps_back);
    }
}

#[test]
fn a_morph_is_the_one_of_its_lane() {
    const LANES: [&str; 4] = ["eyebrow", "eye", "lip", "other"];
    let (_files, path) = one_with_morphs();
    // One morph for each lane, and none selected.
    let in_lanes = |e: &mut Editor| {
        lanes(e, [1, 2, 3, 4]);
        e.doc.pmm.models[0].selection.selected_morphs = [-1; 4];
    };
    for (n, name) in LANES.into_iter().enumerate() {
        let lane = n as u8;
        let pick = move |rig: &mut Rig| {
            rig.with(|c| morph_panel::pick(c, lane, n as u32)).unwrap();
        };
        let op = set(json!({ "morphs": { name: format!("#{n}") } }));
        let steps = [step(name, pick, vec![op])];
        compare(&path, &[], in_lanes, Panel::default(), &steps);
    }
}

#[test]
fn the_target_is_that_of_the_list_of_models() {
    let (_files, path) = with_keys();
    let slots: Vec<_> = Editor::open(&path).unwrap().doc.pmm.models;
    let slots: Vec<_> = slots.iter().map(|m| m.slot).collect();
    let combo = |entry| {
        move |rig: &mut Rig| {
            rig.with(|c| model_panel::select_combo(c, entry)).unwrap();
        }
    };
    let to = |target: &str| {
        vec![set(
            json!({ "target": target, "discard_unregistered": true }),
        )]
    };
    let key = |id: &'static str, target: &str| {
        let press = move |rig: &mut Rig| rig.run(id).unwrap();
        step(id, press, to(target))
    };
    let from_model = [
        step("camera", combo(0), to("camera")),
        step("second", combo(2), to("m2")),
        key("ctl:536", "camera"),
        key("key:Tab", "m2"),
        key("key:Shift+Tab", "camera"),
        key("key:VK226", "m2"),
    ];
    let first = slots[0];
    let from_camera = [
        step("second", combo(2), to("m2")),
        key("ctl:536", "m1"),
        key("key:Tab", "m1"),
        key("key:Shift+Tab", "m4"),
        step("mouse:rmb-dblclick", twice, to("m1")),
    ];
    // With camera follow the models put the camera back.
    for person in [&[][..], &["menu:247"], PERSONS[1]] {
        for frame in [0, 250] {
            for loose in [false, true] {
                let at = |e: &mut Editor, mode: Command| {
                    // The fixture has no list of its own.
                    for (n, m) in (1..).zip(&mut e.doc.pmm.models) {
                        m.selection.combo_index = n;
                    }
                    on_slot(e, first);
                    e.seek(frame).unwrap();
                    e.apply(mode).unwrap();
                    if loose {
                        loosen(e);
                    }
                    (0..4).for_each(|_| e.pump(0).unwrap());
                };
                let model = |e: &mut Editor| at(e, Command::SelectModel(first));
                compare(&path, person, model, Panel::default(), &from_model);
                let camera = |e: &mut Editor| at(e, Command::SelectCameraMode);
                compare(&path, person, camera, Panel::default(), &from_camera);
            }
        }
    }
}

/// The kinds of values that a person can change on screen without a key.
const KINDS: usize = 10;

/// Changes a value of the kind on screen, on every model that has one, and registers none.
fn loosen_one(e: &mut Editor, kind: usize) {
    let camera_mode = e.doc.pmm.settings.options[0] != 0;
    let was = e.doc.pmm.selected_model_slot;
    let command = match kind {
        0..=3 => {
            for i in 0..e.doc.pmm.models.len() {
                let m = &e.doc.pmm.models[i];
                let command = match kind {
                    0 => Command::SetBonePose {
                        bone: 1,
                        translation: [1.0, 2.0, 3.0],
                        rotation: [0.0, 0.6, 0.0, 0.8],
                    },
                    1 if m.morph_pose.len() > 1 => Command::SetMorph {
                        morph: 1,
                        value: 0.7,
                    },
                    2 if !m.ik_pose.is_empty() => Command::SetIkEnabled {
                        chain: 0,
                        on: m.ik_pose[0] == 0,
                    },
                    3 => Command::SetModelFlag {
                        flag: ModelFlag::Visible,
                        on: m.selection.load_complete == 0,
                    },
                    _ => continue,
                };
                e.apply(Command::SelectModel(m.slot)).unwrap();
                e.apply(command).unwrap();
            }
            e.apply(Command::SelectModel(was)).unwrap();
            if camera_mode {
                e.apply(Command::SelectCameraMode).unwrap();
            }
            return;
        }
        4 => {
            // No row of the window changes this alone.
            let slot = i32::from(e.doc.pmm.models[2].slot);
            e.doc.pmm.models[0].selector_pose[2] = [0, 0, slot, 1];
            return;
        }
        5 => {
            let aside = |c: &mut CameraControls| c.target = [1.0, 12.0, -3.0];
            return e.edit_camera_controls(aside).unwrap();
        }
        6 => Command::SetLight {
            color: [0.1, 0.2, 0.3],
            direction: [0.5, -0.5, 0.25],
        },
        7 => Command::SetGravityChannel(0, 3.5),
        8 => {
            e.apply(Command::SelectAccessory(0)).unwrap();
            Command::AccessoryEdit {
                field: 0,
                value: 4.0,
            }
        }
        _ => {
            e.doc.edit.self_shadow_mode = 2 - e.doc.edit.self_shadow_mode.min(1);
            return;
        }
    };
    e.apply(command).unwrap();
}

fn loosen(e: &mut Editor) {
    (0..KINDS).for_each(|kind| loosen_one(e, kind));
}

/// The tracks whose values on screen are not those of `before`, each with its model.
fn moved(before: &Document, after: &Document) -> BTreeSet<String> {
    let track = |value| {
        let model = |slot: u8| {
            let i = before.pmm.models.iter().position(|m| m.slot == slot);
            i.unwrap()
        };
        let name = |slot: u8, kind: &str, n: u32| {
            let i = model(slot);
            let m = &before.pmm.models[i];
            let names = match kind {
                "bone" => &m.bone_names,
                _ => &m.morph_names,
            };
            format!("m{} {kind}:{}", i + 1, names[n as usize].text)
        };
        Some(match value {
            Shown::Bone(slot, n) => name(slot, "bone", n),
            Shown::Morph(slot, n) => name(slot, "morph", n),
            Shown::Ik(slot, _) | Shown::Parent(slot, _) | Shown::Visible(slot) => {
                format!("m{} display", model(slot) + 1)
            }
            Shown::Camera => "camera".into(),
            // No key holds these.
            Shown::View | Shown::Reference => return None,
            Shown::Light => "light".into(),
            Shown::SelfShadow => "shadow".into(),
            Shown::Gravity => "gravity".into(),
            Shown::Accessory(slot) => format!("accessory:a{}", slot + 1),
        })
    };
    let values = after.changed_values(before).into_iter();
    values.filter_map(track).collect()
}

/// Everything that goes is named, both in the refusal and in the answer, and nothing else is. The
/// refusal and a trial change nothing.
#[test]
fn every_value_that_is_lost_is_named() {
    let (_files, path) = with_keys();
    let texts = |v: &Value| {
        let all = v.as_array().into_iter().flatten();
        all.map(|v| v.as_str().unwrap().to_owned())
            .collect::<BTreeSet<_>>()
    };
    let mut named = BTreeMap::new();
    let kinds = (0..KINDS).map(Some).chain([None]);
    for kind in kinds {
        for (mode, follow) in [("m1", false), ("m1", true), ("camera", false)] {
            // The camera hangs on a bone from 200 on.
            for frame in [0, 137] {
                for op in [
                    json!({ "op": "timeline.seek", "to": frame }),
                    json!({ "op": "timeline.seek", "to": { "step": 1 } }),
                    set(json!({ "target": "camera" })),
                    set(json!({ "target": "m1" })),
                    set(json!({ "target": "m3" })),
                ] {
                    let mut rig = Rig::new(Editor::open(&path).unwrap());
                    if follow {
                        rig.run("menu:247").unwrap();
                    }
                    let e = &mut rig.editor;
                    on_first(e);
                    if mode == "camera" {
                        e.apply(Command::SelectCameraMode).unwrap();
                    }
                    e.seek(frame).unwrap();
                    match kind {
                        Some(kind) => loosen_one(e, kind),
                        None => loosen(e),
                    }
                    let what = format!("{kind:?} {mode} {follow} {frame} {op}");
                    let mut session = Session::over(rig.editor, Access::default());
                    let before = session.scene().unwrap().0.doc.clone();
                    let was = all(session.scene().unwrap().0);
                    let refusal = call(&mut session, Verb::Edit, op.clone());
                    let mut sure = op.clone();
                    sure["discard_unregistered"] = true.into();
                    let trial = json!({ "ops": [sure], "dry_run": true });
                    if refusal["ok"] == false {
                        assert_eq!(session.call(Verb::Edit, &trial)["ok"], true, "{what}");
                        assert!(all(session.scene().unwrap().0) == was, "{what}");
                        done(&mut session, Verb::Edit, sure.clone());
                    }
                    let after = &session.scene().unwrap().0.doc;
                    let mut lost = moved(&before, after);
                    let to_model = op["target"].as_str().is_some_and(|to| to != "camera");
                    if mode == "camera" && to_model {
                        // The camera stays, with a distance that keeps the picture. Model mode has
                        // a light of its own: without an edit, the keys have the one that goes.
                        lost.remove("camera");
                        if ![Some(6), None].contains(&kind) {
                            lost.remove("light");
                        }
                    }
                    if op["to"]["step"] == 1 {
                        // The keys of the next frame are not those of this one.
                        let same = json!({ "op": "timeline.seek", "to": frame });
                        lost = named
                            .get(&format!("{kind:?} {mode} {follow} {same}"))
                            .cloned()
                            .unwrap();
                    }
                    let errors = &refusal["errors"][0];
                    match lost.is_empty() {
                        true => assert_eq!(refusal["ok"], true, "{what}: {refusal}"),
                        false => {
                            assert_eq!(errors["code"], "UNREGISTERED_EDITS", "{what} {lost:?}");
                            assert_eq!(texts(&errors["candidates"]), lost, "{what}");
                        }
                    }
                    named.insert(format!("{kind:?} {mode} {follow} {op}"), lost);
                }
            }
        }
    }
}

/// A copy of `camera3.pmm` with its models.
fn followable() -> (Project, PathBuf) {
    let files = copies(&[
        "camera3.pmm",
        "chain8.pmd",
        "chain8.pmx",
        "chain8_ik.pmx",
        "morph4.pmx",
    ]);
    let path = files.0.join("camera3.pmm");
    (files, path)
}

fn over(path: &Path) -> Session {
    Session::over(Editor::open(path).unwrap(), Access::default())
}

/// The scene at `path` at a frame of model mode with camera follow.
fn followed(path: &Path, frame: u32) -> Session {
    let mut session = over(path);
    for op in [
        set(json!({ "target": "m1" })),
        json!({ "op": "camera.set", "follow_in_model_mode": true }),
        json!({ "op": "timeline.seek", "to": frame }),
    ] {
        done(&mut session, Verb::Edit, op);
    }
    session
}

fn camera_of(session: &mut Session) -> Value {
    let get = json!({ "reads": [{ "op": "camera.get" }] });
    session.call(Verb::Read, &get)["results"][0].take()
}

fn save_as(session: &mut Session, path: &Path) {
    let save = json!({ "op": "project.save", "path": path.to_str().unwrap() });
    done(session, Verb::Export, save);
}

fn refused_for_the_camera(session: &mut Session, op: &Value) {
    let answer = call(session, Verb::Edit, op.clone());
    let error = &answer["errors"][0];
    assert_eq!(error["code"], "UNREGISTERED_EDITS", "{op}: {answer}");
    assert_eq!(error["candidates"], json!(["camera"]), "{op}");
}

/// Where model mode follows the camera, it moves the distance to its own center after every change
/// of frame.
#[test]
fn a_camera_that_nobody_changed_is_not_lost() {
    let (files, path) = followable();
    let to = |to: Value| json!({ "op": "timeline.seek", "to": to });
    let mut session = followed(&path, 100);
    let camera = camera_of(&mut session);
    let [key, shown] = [&camera["at"]["value"], &camera["current"]];
    assert_ne!(key["distance"], shown["distance"]);
    assert_eq!(camera["unregistered"], false);
    let kept = files.0.join("kept.pmm");
    save_as(&mut session, &kept);

    let before = [
        json!([]),
        json!([
            set(json!({ "bones": ["#3"] })),
            { "op": "view.set", "reference": "bone" },
            { "op": "view.set", "reference": "model" },
        ]),
        json!([{ "op": "camera.set", "frame": 100, "distance": 70.0 }]),
        json!([to(json!({ "step": -1 }))]),
        // Set to another and back.
        json!([
            { "op": "camera.set", "rotation_deg": [10.0, 20.0, 0.0] },
            { "op": "camera.set", "rotation_deg": shown["rotation_deg"] },
        ]),
    ];
    let ops = [
        to(json!(101)),
        to(json!({ "step": 1 })),
        set(json!({ "target": "camera" })),
    ];
    for op in &ops {
        for before in &before {
            let mut session = followed(&path, 100);
            for op in before.as_array().unwrap() {
                done(&mut session, Verb::Edit, op.clone());
            }
            let answer = call(&mut session, Verb::Edit, op.clone());
            assert_eq!(answer["ok"], true, "{before} {op}: {answer}");
            let result = &answer["results"][0];
            let none = [&Value::Null, &json!([])].contains(&&result["unregistered_lost"]);
            assert!(
                none && result["dropped"].is_null(),
                "{before} {op}: {answer}"
            );
        }
        let answer = call(&mut over(&kept), Verb::Edit, op.clone());
        assert_eq!(answer["ok"], true, "opened {op}: {answer}");

        // What somebody set goes with the change of frame.
        for (name, value) in [
            ("distance", json!(50.0)),
            ("rotation_deg", json!([10.0, 20.0, 0.0])),
            ("position", json!([1.0, 2.0, 3.0])),
            ("fov_deg", json!(44.0)),
        ] {
            for mut session in [followed(&path, 100), over(&kept)] {
                let set = json!({ "op": "camera.set", name: value });
                let answer = call(&mut session, Verb::Edit, set);
                assert_eq!(answer["results"][0]["unregistered"], true, "{answer}");
                assert_eq!(camera_of(&mut session)["unregistered"], true, "{name}");
                refused_for_the_camera(&mut session, op);
            }
        }
    }

    // Nobody set what a key was made of, and the key goes again.
    let mut session = followed(&path, 100);
    let list = json!({ "reads": [{ "op": "history.list" }] });
    let revision = session.call(Verb::Read, &list)["results"][0]["revision"].take();
    for op in [
        json!({ "op": "keys.register", "tracks": ["camera"] }),
        json!({ "op": "history.restore", "revision": revision }),
    ] {
        done(&mut session, Verb::Edit, op.clone());
        assert_eq!(camera_of(&mut session)["unregistered"], false, "{op}");
    }
    done(&mut session, Verb::Edit, to(json!(101)));
}

/// The value that the keys gave before is no longer theirs once the key is another.
#[test]
fn a_camera_that_was_set_back_after_its_key_is_lost() {
    let (_files, path) = followable();
    let turned = json!([10, 20, 0]);
    let turn = |to: &Value| json!({ "op": "camera.set", "rotation_deg": to });
    let register = json!({ "op": "keys.register", "tracks": ["camera"] });
    let all = json!({ "op": "keys.register", "model": "m1", "tracks": "unregistered" });
    let seek = json!({ "op": "timeline.seek", "to": 201 });
    let write = json!({ "op": "camera.set", "frame": 200, "rotation_deg": turned });
    for key in [register, write] {
        let mut session = followed(&path, 200);
        let was = camera_of(&mut session)["current"]["rotation_deg"].clone();
        for op in [turn(&turned), key.clone()] {
            done(&mut session, Verb::Edit, op);
        }
        let camera = camera_of(&mut session);
        assert_eq!(camera["at"]["value"]["rotation_deg"], turned, "{key}");
        done(&mut session, Verb::Edit, turn(&was));
        assert_eq!(camera_of(&mut session)["unregistered"], true, "{key}");
        refused_for_the_camera(&mut session, &seek);
        // The same test finds what to register.
        done(&mut session, Verb::Edit, all.clone());
        let camera = camera_of(&mut session);
        assert_eq!(camera["at"]["value"]["rotation_deg"], was, "{key}");
        done(&mut session, Verb::Edit, seek.clone());
    }
}

/// A file does not say that the camera in it was never registered. Its keys and its center do.
#[test]
fn a_camera_that_was_saved_without_a_key_is_lost() {
    let (files, path) = followable();
    let seek = json!({ "op": "timeline.seek", "to": 201 });
    for frame in [100, 200] {
        let mut session = followed(&path, frame);
        let [as_it_came, further] = ["came", "further"].map(|name| {
            let name = format!("{name}{frame}.pmm");
            files.0.join(name)
        });
        save_as(&mut session, &as_it_came);
        let set = json!({ "op": "camera.set", "distance": 50.0 });
        done(&mut session, Verb::Edit, set);
        save_as(&mut session, &further);
        assert_eq!(camera_of(&mut over(&as_it_came))["unregistered"], false);
        done(&mut over(&as_it_came), Verb::Edit, seek.clone());
        let mut opened = over(&further);
        assert_eq!(camera_of(&mut opened)["unregistered"], true);
        refused_for_the_camera(&mut opened, &seek);
    }
}

/// With camera follow, a change to or from the model that the camera hangs on takes it from its
/// keys again.
#[test]
fn a_camera_on_a_model_goes_with_the_choice_of_it() {
    let (_files, path) = with_keys();
    let mut rig = Rig::new(Editor::open(&path).unwrap());
    rig.run("menu:247").unwrap();
    on_first(&mut rig.editor);
    rig.editor.seek(250).unwrap();
    loosen_one(&mut rig.editor, 5);
    let mut session = Session::over(rig.editor, Access::default());
    let before = session.scene().unwrap().0.doc.clone();
    let mut op = set(json!({ "target": "m2" }));
    let answer = call(&mut session, Verb::Edit, op.clone());
    assert_eq!(answer["errors"][0]["candidates"], json!(["camera"]));
    op["discard_unregistered"] = true.into();
    let answer = call(&mut session, Verb::Edit, op);
    assert_eq!(answer["results"][0]["dropped"], json!(["camera"]));
    let after = &session.scene().unwrap().0.doc;
    assert!(moved(&before, after).contains("camera"));
}

/// The physics goes over the frames of a step as it does over as many presses.
#[test]
fn the_bodies_see_every_frame_of_a_step() {
    let (_files, path) = with_keys();
    let places = |e: &Editor| {
        let models = e.physics.scene.models.iter();
        let bones = models.flat_map(|m| m.bones.iter().map(|b| b.mat_init.0));
        let bodies = e.physics.body_poses().unwrap();
        (bones.collect::<Vec<_>>(), format!("{bodies:?}"))
    };
    // Each of these ends elsewhere when the physics sees the last frame alone.
    for (mode, steps) in [(2, 30), (3, -7)] {
        let there = |e: &mut Editor| {
            on_first(e);
            e.seek(100).unwrap();
            e.apply(Command::SetPhysicsMode(mode)).unwrap();
            (1..=8).for_each(|n| e.pump(n * 33).unwrap());
        };
        let (mut rig, mut session) = twins_after(&path, &[], there);
        for _ in 0..i32::abs(steps) {
            let key = if steps > 0 { "key:Right" } else { "key:Left" };
            rig.run(key).unwrap();
            rig.editor.pump(8 * 33).unwrap();
        }
        done(&mut session, Verb::Edit, go(json!({ "step": steps })));
        let agent = session.scene().unwrap().0;
        assert!(places(&rig.editor) == places(agent), "{mode} {steps}");
    }
}

/// A change of frame that fails halfway leaves the person where they were.
#[test]
fn a_seek_that_fails_changes_nothing() {
    let (_files, path) = with_keys();
    for to in [json!(260), json!({ "step": 3 }), json!({ "step": -3 })] {
        let mut rig = Rig::new(Editor::open(&path).unwrap());
        on_first(&mut rig.editor);
        rig.run("menu:247").unwrap();
        rig.editor.seek(250).unwrap();
        // The live model that the camera hangs on no longer takes the pose of the document.
        rig.editor.physics.scene.models[0].iks.pop().unwrap();
        let mut session = Session::over(rig.editor, Access::default());
        let was = all(session.scene().unwrap().0);
        let answer = call(&mut session, Verb::Edit, go(to.clone()));
        assert_eq!(answer["ok"], false, "{to}: {answer}");
        assert!(all(session.scene().unwrap().0) == was, "{to}");
    }
}

#[test]
fn a_frame_is_that_of_the_buttons_and_the_strip() {
    let (_files, path) = with_keys();
    let press = |id: &'static str, op: Value| step(id, move |rig| rig.run(id).unwrap(), vec![op]);
    let typed = |frame: u32| {
        move |rig: &mut Rig| {
            rig.with(|c| timeline::update(c, |p| p.goto = frame));
            rig.run("ctl:553").unwrap();
        }
    };
    let strip =
        |frame: u32| move |rig: &mut Rig| rig.with(|c| timeline::click_strip(c, frame)).unwrap();
    let kept = |frame: u32| {
        let mut op = go(json!(frame));
        op["keep_bone_selection"] = true.into();
        vec![op]
    };
    // As often as the key repeats, with a pass of the window between.
    let presses = |id: &'static str, times: usize| {
        move |rig: &mut Rig| {
            for i in 0..times {
                if i > 0 {
                    rig.editor.pump(0).unwrap();
                }
                rig.run(id).unwrap();
            }
        }
    };
    let by = |step: i32| vec![go(json!({ "step": step }))];
    let key = |to: &str| go(json!({ "key": to, "tracks": "selected_rows" }));
    let steps = [
        step("ctl:553", typed(137), vec![go(json!(137))]),
        step("ctl:553", typed(12_345_678), vec![go(json!(12_345_678))]),
        press("ctl:418", go(json!({ "step": -1 }))),
        press("ctl:419", go(json!({ "step": 1 }))),
        step("key:Right", presses("key:Right", 5), by(5)),
        step("key:Left", presses("key:Left", 3), by(-3)),
        step(
            "ctl:417",
            |rig| rig.editor.seek(42).unwrap(),
            vec![go(json!(42))],
        ),
        press("ctl:558", go(json!("first"))),
        press("ctl:559", go(json!("last"))),
        press("ctl:532", key("next")),
        press("key:Ctrl+Right", key("next")),
        press("key:G", go(json!(0))),
        press("ctl:533", key("previous")),
        press("key:Ctrl+Left", key("previous")),
        step("strip", strip(33), kept(33)),
        step("the same frame", strip(150), kept(150)),
    ];
    for person in [&[][..], &["menu:247"], PERSONS[2]] {
        for loose in [false, true] {
            let there = |e: &mut Editor| {
                on_first(e);
                e.apply(Command::SetFrame(150)).unwrap();
                e.apply(Command::SelectBones(vec![1])).unwrap();
                if loose {
                    loosen(e);
                }
            };
            compare(&path, person, there, Panel::default(), &steps);
            let camera = |e: &mut Editor| {
                there(e);
                e.apply(Command::SelectCameraMode).unwrap();
            };
            compare(&path, person, camera, Panel::default(), &steps);
        }
    }
}

/// The painted timeline, with the tracks as an agent writes them.
struct Painted {
    all: BTreeSet<String>,
    /// Those in the colour of a selected row.
    picked: BTreeSet<String>,
    marks: BTreeSet<(String, u64)>,
}

fn painted(rig: &mut Rig) -> Painted {
    const PICKED: egui::Color32 = egui::Color32::from_rgb(60, 80, 120);
    const MARKED: egui::Color32 = egui::Color32::from_rgb(255, 150, 60);
    let size = egui::vec2(9000.0, 900.0);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        ..Default::default()
    };
    let egui = rig.egui.clone();
    let mut out = egui.run_ui(input, |ui| rig.with(|c| timeline::sidebar(ui, c)));
    out.textures_delta.clear();
    let shapes = || out.shapes.iter().map(|s| &s.shape);
    let view = shapes().find_map(|s| match s {
        egui::Shape::Rect(r) if r.rect.width() == timeline::NAME => Some(r.rect.min),
        _ => None,
    });
    let view = view.unwrap();
    let doc = &rig.editor.doc;
    let there = timeline::rows(doc, &[]);
    let track = |row: &Row| match row.track()? {
        Track::Display => Some("display".into()),
        Track::Bone(_) => Some(format!("bone:{}", row.label)),
        Track::Morph(_) => Some(format!("morph:{}", row.label)),
        Track::Global(g) => Some(match g {
            GlobalTrack::Camera => "camera".into(),
            GlobalTrack::Light => "light".into(),
            GlobalTrack::SelfShadow => "shadow".into(),
            GlobalTrack::Gravity => "gravity".into(),
            GlobalTrack::Accessory(slot) => format!("accessory:a{}", slot + 1),
        }),
    };
    let at = |y: f32| {
        let row = &there[((y - view.y - timeline::HEAD) / timeline::ROW) as usize];
        let shown = |s: &egui::Shape| match s {
            egui::Shape::Text(t) => {
                t.galley.text() == row.label && (y - t.pos.y).abs() < timeline::ROW
            }
            _ => false,
        };
        assert!(shapes().any(shown), "{} is not where it was", row.label);
        track(row).unwrap()
    };
    let (mut picked, mut marks) = (BTreeSet::new(), BTreeSet::new());
    for shape in shapes() {
        match shape {
            egui::Shape::Rect(r) if r.fill == PICKED && r.rect.width() == timeline::NAME => {
                picked.insert(at(r.rect.center().y));
            }
            egui::Shape::Circle(c) if c.fill == MARKED => {
                let frame = (c.center.x - view.x - timeline::NAME) / timeline::CELL;
                marks.insert((at(c.center.y), frame as u64));
            }
            _ => {}
        }
    }
    let all = there.iter().filter_map(track).collect();
    Painted { all, picked, marks }
}

/// The texts in the lists that `show` draws, and the names of its radio buttons that are on.
fn fields(rig: &mut Rig, show: Show) -> (Vec<String>, Vec<String>) {
    let egui = rig.egui.clone();
    egui.enable_accesskit();
    let mut out = egui.run_ui(Default::default(), |ui| rig.with(|c| show(ui, c)));
    out.textures_delta.clear();
    let (mut lists, mut on) = (Vec::new(), Vec::new());
    let mut nodes = out.platform_output.accesskit_update.unwrap().nodes;
    // From the top down.
    nodes.sort_by(|a, b| {
        let y = |n: &Node| n.bounds().map_or(0.0, |r| r.y0);
        y(&a.1).total_cmp(&y(&b.1))
    });
    for (_, node) in nodes {
        let text = node.value().or(node.label()).unwrap_or_default().to_owned();
        match node.role() {
            Role::ComboBox => lists.push(text),
            Role::RadioButton if node.toggled() == Some(Toggled::True) => on.push(text),
            _ => {}
        }
    }
    (lists, on)
}

/// What an agent reads after a person has selected something is what the panels show.
#[test]
fn an_agent_reads_what_the_panels_show() {
    let (_files, path) = with_keys();
    let name = |rig: &mut Rig, kind, shift| {
        let label = String::new();
        let row = Row { kind, label };
        rig.with(|c| timeline::click_name(c, &row, shift)).unwrap();
    };
    let cell = |rig: &mut Rig, track, frame, shift| {
        rig.with(|c| timeline::click_cell(c, track, frame, shift))
            .unwrap();
    };
    let global = RowKind::Global;
    for person in 0..5 {
        let mut rig = Rig::new(Editor::open(&path).unwrap());
        // The fixture has no list of its own.
        for (n, m) in (1..).zip(&mut rig.editor.doc.pmm.models) {
            m.selection.combo_index = n;
        }
        // So that the timeline takes the whole width.
        rig.run("menu:280").unwrap();
        let wanted = match person {
            0 => {
                name(&mut rig, RowKind::Bone(3), false);
                name(&mut rig, RowKind::Bone(1), true);
                name(&mut rig, RowKind::Display, true);
                cell(&mut rig, Track::Bone(1), 100, false);
                cell(&mut rig, Track::Bone(2), 150, true);
                rig.run("ctl:416").unwrap();
                rig.run("ctl:492").unwrap();
                json!(["m1", ["bone:センター", "bone:首", "display"], "move"])
            }
            1 => {
                rig.run("menu:217").unwrap();
                rig.run("ctl:494").unwrap();
                rig.run("ctl:491").unwrap();
                let bones = [
                    "センター",
                    "上半身",
                    "全ての親",
                    "頭",
                    "首",
                    "髪1",
                    "髪2",
                    "髪3",
                ];
                json!(["m1", bones.map(|b| format!("bone:{b}")), "box"])
            }
            2 => {
                rig.with(|c| model_panel::select_combo(c, 2)).unwrap();
                rig.with(|c| morph_panel::pick(c, 1, 0)).unwrap();
                rig.with(|c| morph_panel::pick(c, 2, 3)).unwrap();
                rig.run("menu:220").unwrap();
                rig.run("key:C").unwrap();
                json!(["m2", ["morph:う", "morph:まばたき"], "none"])
            }
            3 => {
                rig.run("ctl:536").unwrap();
                name(&mut rig, global(GlobalTrack::Light), false);
                name(&mut rig, global(GlobalTrack::Accessory(1)), true);
                cell(&mut rig, Track::Global(GlobalTrack::Light), 0, false);
                cell(
                    &mut rig,
                    Track::Global(GlobalTrack::Accessory(0)),
                    150,
                    true,
                );
                json!(["camera", ["accessory:a2", "light"], "none"])
            }
            _ => {
                rig.run("ctl:536").unwrap();
                rig.run("menu:237").unwrap();
                rig.run("key:Down").unwrap();
                rig.run("key:Down").unwrap();
                json!(["camera", ["shadow"], "none"])
            }
        };
        let Painted { all, picked, marks } = painted(&mut rig);
        let target = fields(&mut rig, model_panel::show).0;
        let morphs = fields(&mut rig, morph_panel::show).0;
        let tool = fields(&mut rig, bone_panel::show).1;
        let accessory = fields(&mut rig, accessory_panel::show).0;

        let mut session = Session::over(rig.editor, Access::default());
        keep(session.scene().unwrap().1, kept(&rig.egui));
        let get = json!({ "reads": [{ "op": "selection.get", "limit": 1000 }] });
        let read = session.call(Verb::Read, &get)["results"][0].clone();
        assert_eq!(json!([read["target"], picked, read["tool"]]), wanted);
        assert_eq!(read["rows"].as_array().unwrap().len(), picked.len());
        for row in read["rows"].as_array().unwrap() {
            assert!(picked.contains(row.as_str().unwrap()), "{row} {picked:?}");
        }
        let camera = read["target"] == "camera";
        let mut keys = BTreeSet::new();
        for line in read["keys"].as_array().unwrap() {
            let track = line["track"].as_str().unwrap();
            // The timeline has the rows of its mode, and of them those in a display frame.
            if all.contains(track) {
                let frames = line["frames"].as_array().unwrap().iter();
                keys.extend(frames.map(|f| (track.to_owned(), f.as_u64().unwrap())));
            }
        }
        assert!(!marks.is_empty());
        assert_eq!(keys, marks);

        let doc = &session.scene().unwrap().0.doc;
        let shown = match read["target"].as_str().unwrap() {
            "camera" => "camera / light / accessory",
            id => {
                let n: usize = id[1..].parse().unwrap();
                &doc.pmm.models[n - 1].name.text
            }
        };
        assert_eq!(target[0], shown);
        let accessories = json!({ "reads": [{ "op": "accessory.list" }] });
        let list = session.call(Verb::Read, &accessories)["results"][0]["accessories"].clone();
        let list = list.as_array().unwrap();
        let of = list.iter().find(|a| a["accessory"] == read["accessory"]);
        assert_eq!(accessory[0], of.unwrap()["name"].as_str().unwrap());
        if camera {
            continue;
        }
        for (lane, shown) in ["eyebrow", "eye", "lip", "other"].iter().zip(&morphs) {
            assert_eq!(read["morphs"][lane].as_str().unwrap_or_default(), shown);
        }
        // The button of the tool that is on.
        let button = match read["tool"].as_str().unwrap() {
            "none" => vec![],
            "box" => vec!["BOX-sel"],
            tool => vec![tool],
        };
        assert_eq!(tool, button);
    }
}
