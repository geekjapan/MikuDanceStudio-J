//! The operations on the camera, the view, the light, the self shadow and the accessories against
//! the panels, the dialogs, the keys and the drags of the window.

use super::pose::{seek, unselected};
use super::*;
use mds_app::navigation::KeyState;
use mds_app::ui::{bone_panel, camera_panel, dialog, light_panel, shadow_panel, viewport};
use mds_doc::keys::{AnyKey, Line};

type Window = Box<dyn Fn(&mut Rig)>;

struct Row {
    name: String,
    window: Window,
    op: Value,
    /// How far the numbers may be apart: a drag goes by radians, the operation by degrees.
    apart: f32,
}

fn row(name: &str, window: impl Fn(&mut Rig) + 'static, op: Value) -> Row {
    Row {
        name: name.into(),
        window: Box::new(window),
        op,
        apart: 0.0,
    }
}

/// A row of the action table.
fn press(id: &'static str, op: Value) -> Row {
    let press = move |rig: &mut Rig| rig.run(id).unwrap_or_else(|e| panic!("{id}: {e}"));
    row(id, press, op)
}

/// A key of the number pad, which goes by the focus of a window: here there is none.
fn numpad(id: &'static str, op: Value) -> Row {
    row(id, move |rig| run(&mut rig.editor, id).unwrap(), op)
}

fn near(row: Row) -> Row {
    Row { apart: 2e-5, ..row }
}

/// Everything that a save holds but for the selection, and what is on screen beside it. A row of
/// the window also takes the marks from the keys and gives one to the key that it writes.
fn state(editor: &Editor) -> Vec<String> {
    let mut lines = unselected(editor);
    lines.retain(|line| !line.trim_start().starts_with("selected:"));
    lines.push(format!("shadow mode: {}", editor.doc.edit.self_shadow_mode));
    lines.push(format!("shadow map: {:?}", editor.shadow_map));
    lines.push(format!("map shown: {}", editor.shadow_map_display));
    lines
}

fn alike(a: &str, b: &str, apart: f32) -> bool {
    let number = |s: &str| {
        let s = s.trim().trim_end_matches(',');
        s.rsplit(' ').next().unwrap_or(s).parse::<f32>().ok()
    };
    a == b
        || matches!((number(a), number(b)), (Some(a), Some(b))
            if (a - b).abs() <= apart * a.abs().max(1.0))
}

/// Runs the rows and the operations beside them on two editors that stand alike after `last`, and
/// compares everything. The window must change something.
fn compare(path: &Path, person: &[&str], place: Place, last: impl Fn(&mut Editor), rows: &[Row]) {
    let mut faults = Vec::new();
    for r in rows {
        let (mut rig, mut session) = twins_after(path, person, |e| {
            seek(e, place);
            last(e);
        });
        let before = state(&rig.editor);
        (r.window)(&mut rig);
        assert_eq!(rig.status, "", "{}", r.name);
        done(&mut session, Verb::Edit, r.op.clone());
        let (window, agent) = (state(&rig.editor), state(session.scene().unwrap().0));
        if window == before {
            faults.push(format!("{} {}: the window changed nothing", r.name, r.op));
        }
        let mut differ = window.iter().zip(&agent).enumerate();
        if let Some((i, (a, b))) = differ.find(|(_, (a, b))| !alike(a, b, r.apart)) {
            let near = window[i.saturating_sub(12)..i].join("\n");
            let (name, op) = (&r.name, &r.op);
            faults.push(format!("{name} {op}: {near}\nwindow {a}\nagent  {b}"));
        } else if window.len() != agent.len() {
            faults.push(format!("{} {}: another length", r.name, r.op));
        }
    }
    assert!(faults.is_empty(), "{}\n{}", faults.len(), faults.join("\n"));
}

/// The axis `axis` of `field`, the others left alone.
fn part(op: &str, field: &str, axis: usize, value: f64) -> Value {
    let mut all = json!([null, null, null]);
    all[axis] = json!(value);
    json!({ "op": op, field: all })
}

fn at(mut op: Value, frame: u32) -> Value {
    op["frame"] = frame.into();
    op
}

/// What the camera is before the rows, so that every button has something to take back.
fn aside(e: &mut Editor) {
    e.edit_camera_controls(|c| {
        c.target = [1.0, 12.0, -3.0];
        c.rotation = [0.3, -0.7, 0.2];
        c.distance = -30.0;
    })
    .unwrap();
}

/// The camera has no parent at 137, hangs on a bone from 200 on, and has a key with a bent curve
/// there.
const FREE: Place = Place::Scene(137);
const TIED: Place = Place::Scene(250);
const KEYED: Place = Place::Scene(200);

/// Each axis, the distance, the angle and the projection alone, with both signs, free and on a
/// bone: through the box, its button and the dialog, and the key that follows.
#[test]
fn each_value_of_the_camera_is_its_box() {
    let (_files, path) = with_keys();
    for (place, frame, tied) in [(FREE, 137, false), (TIED, 250, true), (KEYED, 200, true)] {
        let mut rows = Vec::new();
        for field in 0..7 {
            // The box for the distance does nothing visible on a bone, and the operation says so.
            if field == 6 && tied {
                continue;
            }
            for value in [2.5, -30.25, 0.1] {
                let op = match field {
                    0..=2 => part("camera.set", "position", field, value),
                    3..=5 => part("camera.set", "rotation_deg", field - 3, value),
                    _ => json!({ "op": "camera.set", "distance": value }),
                };
                let text = value.to_string();
                let typed = text.clone();
                let commit = move |rig: &mut Rig| {
                    rig.with(|c| camera_panel::commit_readout(c, field, &typed))
                        .unwrap();
                };
                let name = format!("ctl:{}", 544 + field);
                rows.push(row(&name, commit.clone(), op.clone()));
                let register = move |rig: &mut Rig| {
                    commit(rig);
                    rig.run("ctl:452").unwrap();
                };
                let name = format!("{name} ctl:452");
                rows.push(row(&name, register, at(op.clone(), frame)));
                let dialog = move |rig: &mut Rig| {
                    rig.run("dlg:IDD_CAMERA_NUMERIC_INPUT").unwrap();
                    rig.type_into(field, &text);
                    rig.ok().unwrap();
                };
                rows.push(row("dlg:IDD_CAMERA_NUMERIC_INPUT", dialog, op));
            }
        }
        let fov = |fov: i64| json!({ "op": "camera.set", "fov_deg": fov });
        for degrees in [1, 45, 125] {
            let slide = move |rig: &mut Rig| rig.with(|c| camera_panel::set_fov(c, degrees));
            let commit = move |rig: &mut Rig| {
                rig.with(|c| camera_panel::commit_fov(c, &degrees.to_string()))
            };
            rows.push(row("ctl:447", move |rig| slide(rig).unwrap(), fov(degrees)));
            rows.push(row(
                "ctl:448",
                move |rig| commit(rig).unwrap(),
                fov(degrees),
            ));
        }
        let editor = Editor::open(&path).unwrap();
        let flat = editor.doc.pmm.camera_perspective == 0;
        let op = json!({ "op": "camera.set", "orthographic": flat });
        rows.push(press("ctl:446", op));
        compare(&path, &["ctl:530"], place, |_| {}, &rows);

        let mut rows = Vec::new();
        for axis in 0..3 {
            for (id, field) in [
                (["ctl:537", "ctl:538", "ctl:539"][axis], "position"),
                (["ctl:540", "ctl:541", "ctl:542"][axis], "rotation_deg"),
            ] {
                rows.push(press(id, part("camera.set", field, axis, 0.0)));
            }
        }
        rows.push(press(
            "menu:302",
            json!({ "op": "camera.set", "rotation_deg": [0, 0, 0] }),
        ));
        let mut reset = json!({ "op": "camera.set", "position": [0, 10, 0],
            "rotation_deg": [0, 0, 0], "distance": 45 });
        if tied {
            reset = json!({ "op": "camera.set", "position": [0, 0, 0], "rotation_deg": [0, 0, 0] });
        } else {
            let op = json!({ "op": "camera.set", "distance": 0 });
            rows.push(press("ctl:543", op));
            rows.push(press("ctl:451", reset.clone()));
        }
        compare(&path, &[], place, aside, &rows);
        if tied {
            // The button also sets the distance, which nothing shows on a bone.
            let far = |rig: &mut Rig| {
                let distance = rig.editor.doc.camera_controls().distance;
                rig.run("ctl:451").unwrap();
                rig.editor
                    .edit_camera_controls(|c| c.distance = distance)
                    .unwrap();
            };
            compare(&path, &[], place, aside, &[row("ctl:451", far, reset)]);
        }
    }
}

/// From nothing to a bone, from one to another, and off it, on screen and with the key.
#[test]
fn the_camera_hangs_on_a_bone_as_in_the_window() {
    let (_files, path) = with_keys();
    // The fixture has the entries of the lists of models from 0 on, where entry 0 is no model.
    let listed = |e: &mut Editor| {
        for (i, m) in e.doc.pmm.models.iter_mut().enumerate() {
            m.selection.combo_index = i as u8 + 1;
        }
    };
    let models = Editor::open(&path).unwrap().doc.pmm.models.len();
    for (place, frame) in [(FREE, 137), (TIED, 250), (KEYED, 200)] {
        let mut rows = Vec::new();
        for i in 0..models {
            let entry = i as u8 + 1;
            for bone in [None, Some(1)] {
                let mut op = json!({ "op": "camera.set",
                    "parent": { "model": format!("m{}", i + 1) } });
                if let Some(bone) = bone {
                    op["parent"]["bone"] = format!("#{bone}").into();
                }
                let tie = move |rig: &mut Rig| {
                    rig.with(|c| bone_panel::set_camera_parent_model(c, entry))
                        .unwrap();
                    if let Some(bone) = bone {
                        rig.with(|c| bone_panel::set_camera_parent_bone(c, bone))
                            .unwrap();
                    }
                };
                let register = move |rig: &mut Rig| {
                    tie(rig);
                    rig.run("ctl:452").unwrap();
                };
                // At 200 it hangs on the first bone of the first model already.
                if i > 0 || bone.is_some() || frame == 137 {
                    rows.push(row("ctl:449 ctl:450", tie, op.clone()));
                    rows.push(row("ctl:449 ctl:450 ctl:452", register, at(op, frame)));
                }
            }
        }
        if frame >= 200 {
            let free = |rig: &mut Rig| {
                rig.with(|c| bone_panel::set_camera_parent_model(c, 0))
                    .unwrap();
                // The window leaves the picture shifted by the old position until the frame changes.
                // The operation puts the bone into the middle.
                rig.editor.doc.pmm.camera_state[3..5].fill(0.0);
            };
            let register = move |rig: &mut Rig| {
                free(rig);
                rig.run("ctl:452").unwrap();
            };
            let op = json!({ "op": "camera.set", "parent": null });
            rows.push(row("ctl:449", free, op.clone()));
            rows.push(row("ctl:449 ctl:452", register, at(op, frame)));
        }
        compare(&path, &["ctl:530"], place, listed, &rows);
    }
}

/// Off its bone at a frame that is not on screen, the camera stands where a person who goes there
/// leaves it.
#[test]
fn the_camera_leaves_its_bone_where_that_is_at_the_frame() {
    let (_files, path) = with_keys();
    let line = Line {
        model: None,
        track: CAMERA,
    };
    let key = |editor: &Editor, frame: u32| {
        let keys = editor.doc.keys_of(line);
        let mut at = keys.iter().filter_map(|(_, key)| match key {
            AnyKey::Camera(key) if key.frame == frame => {
                Some((key.eye, key.target, key.distance, key.parent_model))
            }
            _ => None,
        });
        at.next().expect("just registered")
    };
    let mut left = Vec::new();
    for frame in [250, 330] {
        let (mut rig, _) = twins_after(&path, &[], |e| seek(e, Place::Scene(frame)));
        rig.with(|c| bone_panel::set_camera_parent_model(c, 0))
            .unwrap();
        rig.run("ctl:452").unwrap();
        left.push(key(&rig.editor, frame));
        for place in [Place::Scene(0), Place::Model(2, 0), Place::Model(0, 0)] {
            let (_, mut session) = twins_after(&path, &[], |e| seek(e, place));
            let op = json!({ "op": "camera.set", "parent": null });
            done(&mut session, Verb::Edit, at(op, frame));
            let agent = key(session.scene().unwrap().0, frame);
            assert_eq!(Some(&agent), left.last(), "{frame}");
        }
    }
    assert_ne!(left[0].0, left[1].0, "the bone moves");
}

#[test]
fn the_camera_is_followed_as_in_the_window() {
    let (_files, path) = with_keys();
    let op = |on: bool| json!({ "op": "camera.set", "follow_in_model_mode": on });
    let on = Editor::open(&path)
        .unwrap()
        .doc
        .pmm
        .appearance
        .follow_camera
        != 0;
    for place in [Place::Model(0, 250), Place::Model(1, 250), FREE, TIED] {
        for id in ["menu:247", "ctl:535"] {
            compare(&path, &[], place, |_| {}, &[press(id, op(!on))]);
            compare(&path, &["ctl:535"], place, |_| {}, &[press(id, op(on))]);
        }
    }
}

const SIZE: [f32; 2] = [800.0, 600.0];

fn mouse(pos: [f32; 2], left: KeyState) -> viewport::Input {
    viewport::Input {
        pos: Some(pos),
        size: SIZE,
        left,
        right: KeyState::Idle,
        middle: KeyState::Idle,
        right_double_click: false,
        pixels: [0, 0],
        wheel: 0.0,
        shift: false,
        ctrl: false,
    }
}

/// A drag of a tool in a corner of the picture by `way`, after `turns` of the key for its axes.
fn tool(at: [f32; 2], way: [f32; 2], turns: usize) -> impl Fn(&mut Rig) {
    let to = [at[0] + way[0], at[1] + way[1]];
    move |rig: &mut Rig| {
        for _ in 0..turns {
            rig.run("key:L").unwrap();
        }
        for (at, left) in [
            (at, KeyState::Pressed),
            (to, KeyState::Held),
            (to, KeyState::Released),
        ] {
            rig.with(|c| viewport::input(c, &mouse(at, left)));
        }
        // As the operations know no tools.
        rig.editor.doc.pmm.timeline.edit_mode = 2;
    }
}

/// Another button of the mouse or the wheel, in the middle of the picture.
fn other(set: fn(&mut viewport::Input)) -> impl Fn(&mut Rig) {
    move |rig: &mut Rig| {
        let mut input = mouse([300.0, 300.0], KeyState::Idle);
        set(&mut input);
        rig.with(|c| viewport::input(c, &input));
    }
}

fn scene_tools(e: &mut Editor) {
    aside(e);
    e.doc.pmm.timeline.edit_mode = 2;
}

/// The tools of the corner and the middle button, along the axes of the camera and of the world,
/// free and on a bone. Every drag is 10 pixels: 0.5 of the way and 0.2 radians.
#[test]
fn the_camera_moves_as_the_tools_move_it() {
    let (_files, path) = with_keys();
    let turn = 0.2f64.to_degrees();
    for (place, tied) in [(FREE, false), (TIED, true)] {
        let mut rows = Vec::new();
        for axis in 0..3 {
            let x = 690.0 + 40.0 * axis as f32;
            let mut way = json!([0, 0, 0]);
            way[axis] = json!(0.5);
            for (turns, space) in [(0, "camera"), (1, "world")] {
                if tied && turns == 1 {
                    continue;
                }
                let op = json!({ "op": "camera.move", "move": way, "space": space });
                let name = format!("mouse:tool-camera-move-{axis} {space}");
                rows.push(near(row(&name, tool([x, 575.0], [0.0, 10.0], turns), op)));
            }
            // The panel shows the pitch with the other sign.
            let mut angles = json!([0, 0, 0]);
            angles[axis] = json!(if axis == 0 { -turn } else { turn });
            let op = json!({ "op": "camera.move", "rotate_deg": angles });
            let name = format!("mouse:tool-camera-rotate-{axis}");
            rows.push(near(row(&name, tool([x, 535.0], [0.0, 10.0], 0), op)));
        }
        if tied {
            let wheel = other(|i| i.wheel = 120.0);
            let op = json!({ "op": "camera.move", "move": [0, 0, 6] });
            rows.push(near(row("mouse:wheel", wheel, op)));
        } else {
            let op = json!({ "op": "camera.move", "move": [-0.5, -0.2, 0] });
            let drag = other(|i| {
                i.middle = KeyState::Held;
                i.pixels = [10, -4];
            });
            rows.push(near(row("mouse:mmb-drag", drag, op.clone())));
            let pan = tool([780.0, 12.0], [10.0, -4.0], 0);
            rows.push(near(row("mouse:tool-view-pan", pan, op)));
        }
        compare(&path, &[], place, scene_tools, &rows);
    }
}

fn bone_reference(e: &mut Editor) {
    e.apply(Command::SelectBones(vec![3])).unwrap();
    e.apply(Command::SetCameraReference(2)).unwrap();
    aside(e);
}

fn model_reference(e: &mut Editor) {
    e.apply(Command::SetCameraReference(1)).unwrap();
    aside(e);
}

fn no_reference(e: &mut Editor) {
    e.apply(Command::SelectBones(vec![3])).unwrap();
    e.apply(Command::SetCameraReference(0)).unwrap();
    aside(e);
}

fn presets(camera_mode: bool) -> Vec<Row> {
    let op = |preset: &str| json!({ "op": "view.set", "preset": preset });
    let mut rows = Vec::new();
    for (button, key, preset) in [
        ("ctl:402", "key:Numpad2", "front"),
        ("ctl:403", "key:Numpad8", "back"),
        ("ctl:404", "key:Numpad5", "top"),
        ("ctl:405", "key:Numpad4", "left"),
        ("ctl:406", "key:Numpad6", "right"),
    ] {
        rows.push(press(button, op(preset)));
        // The keys have another right angle in their last bits.
        rows.push(near(numpad(key, op(preset))));
    }
    let below = if camera_mode { "bottom" } else { "reset" };
    rows.push(press("ctl:407", op(below)));
    rows.push(near(numpad("key:Numpad0", op(below))));
    rows.push(numpad("key:Numpad1", op("near_ground")));
    rows
}

/// The directions, the centers and the drags in both modes, with each center.
#[test]
fn the_view_is_that_of_the_window() {
    let (_files, path) = with_keys();
    let reference = |now: usize| {
        let names = ["none", "model", "bone"];
        [("ctl:412", 1), ("ctl:531", 2)].map(|(id, mode)| {
            let to = names[if now == mode { 0 } else { mode }];
            press(id, json!({ "op": "view.set", "reference": to }))
        })
    };
    let lasts: [fn(&mut Editor); 3] = [no_reference, model_reference, bone_reference];
    for (now, last) in lasts.into_iter().enumerate() {
        let mut rows = presets(false);
        rows.extend(reference(now));
        compare(&path, &[], Place::Model(2, 137), last, &rows);
    }
    let on = Editor::open(&path)
        .unwrap()
        .doc
        .pmm
        .appearance
        .follow_camera
        != 0;
    let follow: &[&str] = if on { &[] } else { &["ctl:535"] };
    for (now, last) in lasts.into_iter().enumerate() {
        // The camera hangs on the first model, and another one is selected.
        let mut rows = presets(false);
        rows.extend(reference(now));
        compare(&path, follow, Place::Model(2, 250), last, &rows);
    }
    for place in [FREE, TIED] {
        compare(&path, &[], place, aside, &presets(true));
    }
}

/// What the drags leave, given as values.
#[test]
fn the_view_goes_where_the_drags_take_it() {
    let (_files, path) = with_keys();
    // Those that `aside` leaves, and 0.01 radians for a pixel.
    let turned = |dx: f64, dy: f64| {
        json!([
            (-(0.3 - 0.01 * dy)).to_degrees(),
            (-0.7 - 0.01 * dx).to_degrees(),
            null
        ])
    };
    let orbit = json!({ "op": "view.set", "rotation_deg": turned(20.0, -10.0) });
    let right = |i: &mut viewport::Input| {
        i.right = KeyState::Held;
        i.pixels = [20, -10];
    };
    let mut rows = vec![near(row("mouse:rmb-drag", other(right), orbit.clone()))];
    let shift = other(|i| {
        (i.right, i.shift) = (KeyState::Held, true);
        i.pixels = [20, -10];
    });
    let ctrl = other(|i| {
        (i.right, i.ctrl) = (KeyState::Held, true);
        i.pixels = [20, -10];
    });
    let wheel = other(|i| i.wheel = 120.0);
    let dolly = tool([750.0, 12.0], [0.0, 10.0], 0);
    let far = |distance: f64| json!({ "op": "view.set", "distance": distance });
    rows.push(near(row("mouse:ctrl-rmb-drag", ctrl, far(29.0))));
    rows.push(near(row("mouse:tool-view-dolly", dolly, far(31.0))));
    let mut rig = Rig::new(Editor::open(&path).unwrap());
    seek(&mut rig.editor, FREE);
    aside(&mut rig.editor);
    wheel(&mut rig);
    let left = rig.editor.doc.camera_controls().distance;
    rows.push(near(row("mouse:wheel", wheel, far((-left).into()))));
    compare(&path, &[], FREE, scene_tools, &rows);

    let tools = |e: &mut Editor| {
        no_reference(e);
        e.apply(Command::SetViewOffset([1.0, 2.0])).unwrap();
        e.doc.pmm.timeline.edit_mode = 2;
    };
    let offset = |x: f64, y: f64| json!({ "op": "view.set", "offset": [x, y] });
    let middle = other(|i| {
        i.middle = KeyState::Held;
        i.pixels = [20, -10];
    });
    let pan = tool([780.0, 12.0], [20.0, -10.0], 0);
    rows.push(near(row("mouse:shift-rmb-drag", shift, offset(-1.0, 1.0))));
    rows.push(near(row("mouse:mmb-drag", middle, offset(0.0, 1.5))));
    rows.push(near(row("mouse:tool-view-pan", pan, offset(0.0, 1.5))));
    compare(&path, &[], Place::Model(2, 137), tools, &rows);
}

fn shown(editor: &Editor) -> (Vec<f32>, u8, bool) {
    let p = &editor.doc.pmm;
    let mut numbers = p.camera_state.to_vec();
    numbers.push(p.settings.camera_fov);
    let reference = p.timeline.camera_reference_mode;
    (numbers, reference, editor.playing())
}

/// The view moves while the scene plays, and the scene plays on as in the window. Where the
/// playback shows the camera of the keys, the next frame does so again.
#[test]
fn the_view_changes_while_the_scene_plays() {
    let (_files, path) = with_keys();
    for (place, follow) in [
        (Place::Model(2, 137), false),
        (Place::Model(2, 137), true),
        (FREE, false),
    ] {
        let mut rows = presets(matches!(place, Place::Scene(_)));
        // The keys of the number pad do nothing while the scene plays.
        rows.retain(|r| r.name.starts_with("ctl:"));
        rows.push(press(
            "ctl:412",
            json!({ "op": "view.set", "reference": "model" }),
        ));
        for r in rows {
            let (mut rig, mut session) = twins_after(&path, &[], |e| {
                seek(e, place);
                e.apply(Command::SetFollowCamera(follow)).unwrap();
                aside(e);
            });
            rig.editor.toggle_play(0).unwrap();
            let play = json!({ "op": "playback.set", "playing": true });
            done(&mut session, Verb::Edit, play);
            let step = |rig: &mut Rig, session: &mut Session, from: u32| {
                for frame in 1..=10 {
                    let now = u64::from((from + frame) * 1000).div_ceil(30);
                    rig.editor.pump(now).unwrap();
                }
                let op = json!({ "op": "playback.advance", "frames": 10, "fps": 30 });
                done(session, Verb::Edit, op);
            };
            step(&mut rig, &mut session, 0);
            let name = format!("{} {follow}", r.name);
            let agent = |session: &Session| shown(session.scene().unwrap().0);
            assert_eq!(shown(&rig.editor), agent(&session), "{name}: before");
            (r.window)(&mut rig);
            assert_eq!(rig.status, "", "{name}");
            done(&mut session, Verb::Edit, r.op);
            for when in ["at once", "later"] {
                let (window, agent) = (shown(&rig.editor), agent(&session));
                let far = window.0.iter().zip(&agent.0);
                let far = far.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                assert!(far <= 1e-4, "{name} {when}: {window:?} {agent:?}");
                assert_eq!((window.1, window.2), (agent.1, agent.2), "{name} {when}");
                assert!(window.2);
                step(&mut rig, &mut session, 10);
            }
        }
    }
}

/// Each part of the light through its slider, its box and the buttons, and the key that follows.
#[test]
fn each_part_of_the_light_is_its_slider() {
    let (_files, path) = with_keys();
    let mut rows = Vec::new();
    for i in 0..3 {
        for step in [0, 77, 255] {
            let op = part("light.set", "color", i, f64::from(step) / 256.0);
            let slide = move |rig: &mut Rig| {
                rig.with(|c| light_panel::color_slider(c, i, step)).unwrap();
            };
            let commit = move |rig: &mut Rig| {
                rig.with(|c| light_panel::color_edit(c, i, &step.to_string()))
                    .unwrap();
            };
            let register = move |rig: &mut Rig| {
                slide(rig);
                rig.run("ctl:468").unwrap();
            };
            rows.push(row(&format!("ctl:{}", 455 + i), slide, op.clone()));
            rows.push(row(&format!("ctl:{}", 461 + i), commit, op.clone()));
            rows.push(row("ctl:468", register, at(op, 137)));
        }
        for step in [-93, 100] {
            let value = f64::from(step) / 100.0;
            let op = part("light.set", "direction", i, value);
            let slide = move |rig: &mut Rig| {
                rig.with(|c| light_panel::direction_slider(c, i, step))
                    .unwrap();
            };
            let commit = move |rig: &mut Rig| {
                rig.with(|c| light_panel::direction_edit(c, i, &value.to_string()))
                    .unwrap();
            };
            rows.push(row(&format!("ctl:{}", 458 + i), slide, op.clone()));
            rows.push(row(&format!("ctl:{}", 464 + i), commit, op));
        }
    }
    let dark = |e: &mut Editor| {
        e.apply(Command::SetLight {
            color: [0.1, 0.2, 0.3],
            direction: [0.4, -0.5, 0.6],
        })
        .unwrap();
    };
    // A key takes what the track has, and the window what is on screen: here the same.
    compare(&path, &[], FREE, |_| {}, &rows);
    let reset = json!({ "op": "light.set", "color": [0.602, 0.602, 0.602],
        "direction": [-0.5, -1, 0.5] });
    compare(&path, &[], FREE, dark, &[press("ctl:467", reset)]);
}

#[test]
fn the_self_shadow_is_that_of_its_panel() {
    let (_files, path) = with_keys();
    let set = |field: &str, value: Value| json!({ "op": "shadow.set", field: value });
    let (mut rows, mut keys) = (Vec::new(), Vec::new());
    for (id, mode) in [
        ("ctl:563", "mode1"),
        ("ctl:564", "mode2"),
        ("ctl:562", "off"),
    ] {
        let register = move |rig: &mut Rig| {
            rig.run(id).unwrap();
            rig.run("ctl:565").unwrap();
        };
        rows.push(press(id, set("mode", mode.into())));
        keys.push(row("ctl:565", register, at(set("mode", mode.into()), 137)));
    }
    for range in [0, 5000, 9999] {
        let slide = move |rig: &mut Rig| {
            rig.with(|c| shadow_panel::set_slider(c, range)).unwrap();
        };
        let commit = move |rig: &mut Rig| {
            rig.with(|c| shadow_panel::commit_range(c, &range.to_string()))
                .unwrap();
        };
        rows.push(row("ctl:560", slide, set("range", range.into())));
        rows.push(row("ctl:561", commit, set("range", range.into())));
    }
    rows.push(press("ctl:556", set("map_size", 4096.into())));
    rows.push(press("key:Shift+G", set("show_map", true.into())));
    let [first, second] = [0, 2].map(|mode| {
        move |e: &mut Editor| {
            let distance = 0.02;
            e.apply(Command::SetSelfShadow { mode, distance }).unwrap();
        }
    });
    // Each mode is another one on one of the two scenes.
    let (off, on) = rows
        .into_iter()
        .partition::<Vec<_>, _>(|r| r.op["mode"] == "off");
    compare(&path, &[], FREE, first, &on);
    compare(&path, &[], FREE, second, &off);
    // The window writes what is on screen, and the operation what the track has: here the same.
    compare(&path, &[], FREE, |_| {}, &keys);
}

/// Each value of an accessory through its box, its list or its switch, and the key that follows.
#[test]
fn each_value_of_an_accessory_is_its_box() {
    let (_files, path) = with_keys();
    let slots: Vec<u8> = {
        let models = Editor::open(&path).unwrap().doc.pmm.models.clone();
        models.iter().map(|m| m.slot).collect()
    };
    let pick = |e: &mut Editor| {
        e.apply(Command::SelectAccessory(0)).unwrap();
        e.doc.pmm.timeline.edit_mode = 2;
    };
    let named = |mut op: Value| {
        op["op"] = "accessory.set".into();
        op["accessory"] = "a1".into();
        op
    };
    let one = |field: &str, axis, value| named(part("accessory.set", field, axis, value));
    let mut values: Vec<(String, Window, Value)> = Vec::new();
    for field in 0..7u8 {
        for value in [2.5, -30.25, 0.1] {
            let op = match field {
                0..=2 => one("position", field.into(), value),
                3..=5 => one("rotation_deg", usize::from(field) - 3, value),
                _ => named(json!({ "scale": value })),
            };
            let set = move |rig: &mut Rig| {
                rig.with(|c| accessory_panel::set_field(c, field, value))
                    .unwrap();
            };
            values.push((format!("ctl:{}", 478 + u16::from(field)), Box::new(set), op));
        }
    }
    // Hundredths that are a little more in binary: the box cuts off the others.
    for value in [0.5, 0.25, 0.0] {
        let set = move |rig: &mut Rig| {
            rig.with(|c| accessory_panel::set_field(c, 7, value))
                .unwrap();
        };
        let op = named(json!({ "opacity": value }));
        values.push(("ctl:485".into(), Box::new(set), op));
    }
    for (i, slot) in slots.iter().copied().enumerate() {
        for bone in [None, Some(1)] {
            let mut to = json!({ "model": format!("m{}", i + 1) });
            if let Some(bone) = bone {
                to["bone"] = format!("#{bone}").into();
            }
            let set = move |rig: &mut Rig| {
                rig.with(|c| accessory_panel::set_parent_model(c, Some(slot)))
                    .unwrap();
                if let Some(bone) = bone {
                    rig.with(|c| accessory_panel::set_parent_bone(c, bone))
                        .unwrap();
                }
            };
            let op = named(json!({ "parent": to }));
            values.push(("ctl:474 ctl:475".into(), Box::new(set), op));
        }
    }
    for (id, field) in [("ctl:476", "visible"), ("ctl:486", "shadow")] {
        let on = id == "ctl:486";
        let set = move |rig: &mut Rig| rig.run(id).unwrap();
        values.push((id.into(), Box::new(set), named(json!({ field: on }))));
    }
    let frames = |window: Window, op: Value| {
        let register = move |rig: &mut Rig| {
            window(rig);
            rig.run("ctl:487").unwrap();
        };
        row("ctl:487", register, at(op, 137))
    };
    let (mut rows, mut keys) = (Vec::new(), Vec::new());
    for (n, (name, window, op)) in values.into_iter().enumerate() {
        // Half of them with the key, and the values of each box with both.
        if n % 2 == 0 {
            keys.push(frames(window, op));
        } else {
            rows.push(row(&name, window, op));
        }
    }
    rows.push(press("ctl:477", named(json!({ "additive": true }))));
    for axis in 0..3 {
        let x = 690.0 + 40.0 * axis as f32;
        let name = format!("mouse:tool-camera-move-{axis}");
        let drag = tool([x, 575.0], [0.0, 10.0], 2);
        rows.push(near(row(&name, drag, one("position", axis, -0.5))));
        let name = format!("mouse:tool-camera-rotate-{axis}");
        let drag = tool([x, 535.0], [0.0, 10.0], 2);
        let op = one("rotation_deg", axis, 0.2f64.to_degrees());
        rows.push(near(row(&name, drag, op)));
    }
    compare(&path, &[], FREE, pick, &rows);
    compare(&path, &[], FREE, pick, &keys);
    let ground = |rig: &mut Rig| {
        rig.with(|c| accessory_panel::set_parent_model(c, None))
            .unwrap();
    };
    let pick = |e: &mut Editor| e.apply(Command::SelectAccessory(1)).unwrap();
    let op = json!({ "op": "accessory.set", "accessory": "a2", "parent": null });
    compare(&path, &[], TIED, pick, &[row("ctl:474", ground, op)]);
}

/// The dialog renames, sorts and splits at once; two operations in one edit do the same.
#[test]
fn the_accessories_are_ordered_as_in_the_dialog() {
    let (_files, path) = with_keys();
    let (mut rig, mut session) = twins(&path, &[]);
    let selected = rig.editor.doc.pmm.selected_accessory_slot;
    rig.run("dlg:IDD_ACCESSORY_ORDER").unwrap();
    rig.with(|c| dialog::select_row(c, 1)).unwrap();
    rig.type_into(0, "ふた");
    rig.with(dialog::rename_selected).unwrap();
    rig.with(|c| dialog::move_selected(c, true)).unwrap();
    rig.type_into(1, "1");
    rig.ok().unwrap();
    let ops = json!({ "ops": [
        { "op": "accessory.set", "accessory": "a2", "name": "ふた" },
        { "op": "accessory.order", "order": ["ふた", "a1"], "before_models": 1 },
    ] });
    let answer = session.call(Verb::Edit, &ops);
    assert_eq!(answer["ok"], true, "{answer}");
    let agent = session.scene().unwrap().0;
    assert_eq!(agent.doc.pmm.selected_accessory_slot, selected);
    // The window selects the first of the list.
    rig.editor.doc.pmm.selected_accessory_slot = selected;
    same(&mut rig, &session, "dlg:IDD_ACCESSORY_ORDER");
    let list = &session.scene().unwrap().0.doc.pmm.accessories;
    assert_eq!((list[0].slot, list[0].name.text.as_str()), (1, "ふた"));
}

/// What the boxes beside the view show after an operation is what it was given.
#[test]
fn the_boxes_show_what_was_given() {
    let (_files, path) = with_keys();
    for (place, at, op, want) in [
        (
            FREE,
            137,
            json!({ "position": [1.25, -2.5, 3], "rotation_deg": [10.5, -20, 400], "distance": 33.3 }),
            ["1.25", "-2.50", "3.00", "10.5", "-20.0", "400.0", "33.30"],
        ),
        (
            TIED,
            250,
            json!({ "position": [1.25, -2.5, 30], "rotation_deg": [10.5, -20, 400] }),
            ["1.25", "-2.50", "30.00", "10.5", "-20.0", "400.0", "0.00"],
        ),
    ] {
        for frame in [None, Some(at)] {
            let (mut rig, mut session) = twins_after(&path, &[], |e| seek(e, place));
            let mut op = op.clone();
            op["op"] = "camera.set".into();
            if let Some(frame) = frame {
                op["frame"] = json!(frame);
            }
            done(&mut session, Verb::Edit, op);
            rig.editor.doc = session.scene().unwrap().0.doc.clone();
            let boxes: [String; 7] =
                std::array::from_fn(|i| rig.with(|c| camera_panel::readout_text(c, i)));
            assert_eq!(boxes, want);
        }
    }
}

/// A key of the operation keeps the curve of the one that was there, and a new one is straight.
#[test]
fn a_camera_key_keeps_its_curve() {
    let (_files, path) = with_keys();
    let line = Line {
        model: None,
        track: CAMERA,
    };
    let curve = |doc: &Document, frame: u32| {
        let keys = doc.keys_of(line);
        let mut at = keys.iter().filter_map(|(_, key)| match key {
            AnyKey::Camera(key) if key.frame == frame => Some(key.interpolation),
            _ => None,
        });
        at.next()
    };
    let (_, mut session) = twins_after(&path, &[], |e| {
        for command in [
            Command::SelectCameraMode,
            Command::SelectKeys {
                track: CAMERA,
                from: 200,
                to: 200,
            },
            Command::SetKeyInterpolation {
                channel: 1,
                end: true,
                point: [30, 90],
            },
        ] {
            e.apply(command).unwrap();
        }
    });
    let before = curve(&session.scene().unwrap().0.doc, 200).unwrap();
    assert_ne!(before, [[20; 6], [20; 6], [107; 6], [107; 6]]);
    for frame in [200, 210] {
        done(
            &mut session,
            Verb::Edit,
            json!({ "op": "camera.set", "fov_deg": 50, "frame": frame }),
        );
    }
    let doc = &session.scene().unwrap().0.doc;
    assert_eq!(curve(doc, 200), Some(before));
    assert_eq!(
        curve(doc, 210),
        Some([[20; 6], [20; 6], [107; 6], [107; 6]])
    );
}
