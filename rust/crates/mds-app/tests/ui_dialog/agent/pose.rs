//! The operations on the pose and on the morphs against the boxes, the buttons and the drags of
//! the window.

use super::*;
use mds_app::ui::dialog::{self, OpCombo};
use mds_app::ui::viewport::{self, Lens, Pointer};
use mds_app::ui::{camera_panel, expression, morph_panel};
use mds_formats::pmx::{Offsets, Pmx};

type Window = Box<dyn Fn(&mut Rig)>;

/// The scene without what the person has selected: rows of the window select the bones that they
/// pose, and an operation must not.
pub(super) fn unselected(editor: &Editor) -> Vec<String> {
    let mut doc = editor.doc.clone();
    let p = &mut doc.pmm;
    (p.selected_model_slot, p.settings.options[0]) = (0, 0);
    for m in &mut p.models {
        (m.selection.selected_bone, m.selection.selected_morphs) = (-1, [0; 4]);
        m.bone_pose.iter_mut().for_each(|b| b.flags[2] = 0);
    }
    let text = format!("{:#?}", Pmm::read(&doc.save().unwrap()).unwrap());
    let kept = |line: &&str| !line.trim_start().starts_with("allocated:");
    text.lines().filter(kept).map(str::to_owned).collect()
}

/// The bones that stand as in `before` with the mark that they had there. The window marks as
/// edited also those that got the value that they had, and the agent changes nothing then.
fn unmark(editor: &mut Editor, before: &Document) {
    let models = editor.doc.pmm.models.iter_mut().zip(&before.pmm.models);
    for (now, was) in models.flat_map(|(m, was)| m.bone_pose.iter_mut().zip(&was.bone_pose)) {
        if (now.translation, now.rotation) == (was.translation, was.rotation) {
            (now.translation, now.rotation) = (was.translation, was.rotation);
            now.flags[1] = was.flags[1];
        }
    }
}

/// Runs the rows and the operations beside them on two editors that stand alike after `last`, and
/// compares everything that a save holds.
fn compare(
    path: &Path,
    person: &[&str],
    last: fn(&mut Editor),
    rows: &[(String, Place, Window, Value)],
) {
    let mut faults = Vec::new();
    for (row, place, window, op) in rows {
        let (mut rig, mut session) = twins_after(path, person, |e| {
            seek(e, *place);
            last(e);
        });
        let (before, was) = (unselected(&rig.editor), rig.editor.doc.clone());
        window(&mut rig);
        unmark(&mut rig.editor, &was);
        assert_eq!(rig.status, "", "{row}");
        done(&mut session, Verb::Edit, op.clone());
        let window = unselected(&rig.editor);
        let agent = unselected(session.scene().unwrap().0);
        if window == before {
            faults.push(format!("{row} {op}: the window changed nothing"));
        }
        let mut differ = window.iter().zip(&agent).enumerate();
        if let Some((i, (a, b))) = differ.find(|(_, (a, b))| a != b) {
            let near = window[i.saturating_sub(12)..i].join("\n");
            faults.push(format!("{row} {op}: {near}\nwindow {a}\nagent  {b}"));
        } else if window.len() != agent.len() {
            faults.push(format!("{row} {op}: {} {}", window.len(), agent.len()));
        }
    }
    assert!(faults.is_empty(), "{}\n{}", faults.len(), faults.join("\n"));
}

/// As a person comes to `place`, with the world at rest there.
pub(super) fn seek(editor: &mut Editor, place: Place) {
    stand(editor, place);
    editor.seek(editor.current_frame()).unwrap();
    // The matrices of a model that hangs on a later one take another pass.
    (0..4).for_each(|_| editor.pump(0).unwrap());
}

fn select(rig: &mut Rig, bones: &[u32]) {
    let select = Command::SelectBones(bones.to_vec());
    rig.editor.apply(select).unwrap();
}

/// The axis `axis` of a pose, the others left alone.
fn one_axis(bone: &str, axis: usize, value: f64) -> Value {
    let mut part = json!([null, null, null]);
    part[axis % 3] = json!(value);
    let part = json!({ "bone": bone, ["position", "rotation_deg"][axis / 3]: part });
    json!({ "op": "pose.set", "model": "m1", "bones": [part] })
}

const AT_100: Place = Place::Model(0, 100);

/// Each axis alone, with both signs, on a bone that moves, one that only turns and one with a body:
/// through the box beside the view, its button, the dialog, and the key that follows.
#[test]
fn each_axis_of_a_pose_is_its_box() {
    let (_files, path) = with_keys();
    let mut rows: Vec<(String, Place, Window, Value)> = Vec::new();
    let mut buttons: Vec<(String, Place, Window, Value)> = Vec::new();
    for bone in [1, 3, 5] {
        for axis in 0..6 {
            for value in [2.5, -30.25, 0.1] {
                let op = one_axis(&format!("#{bone}"), axis, value);
                let typed = move |rig: &mut Rig| {
                    select(rig, &[bone]);
                    let text = value.to_string();
                    let commit = |c: &mut Ctx| camera_panel::commit_readout(c, axis, &text);
                    rig.with(commit).unwrap();
                };
                rows.push((format!("ctl:{}", 544 + axis), AT_100, Box::new(typed), op));
                if bone == 5 {
                    continue;
                }
                let mut op = one_axis(&format!("#{bone}"), axis, value);
                op["frame"] = json!(137);
                let dialog = move |rig: &mut Rig| {
                    select(rig, &[bone]);
                    rig.run("dlg:IDD_BONE_NUMERIC_INPUT").unwrap();
                    rig.type_into(axis, &value.to_string());
                    rig.ok().unwrap();
                    rig.run("ctl:500").unwrap();
                };
                let row = "dlg:IDD_BONE_NUMERIC_INPUT".into();
                rows.push((row, Place::Model(0, 137), Box::new(dialog), op));
            }
            if bone == 1 {
                let button = move |rig: &mut Rig| {
                    select(rig, &[bone]);
                    rig.run(&format!("ctl:{}", 537 + axis)).unwrap();
                };
                let op = one_axis("#1", axis, 0.0);
                buttons.push((format!("ctl:{}", 537 + axis), AT_100, Box::new(button), op));
            }
        }
    }
    // The new keys of the operation are straight, and there is none at 137.
    compare(&path, &["ctl:530"], |_| {}, &rows);
    // So that there is something to take back on every axis.
    let turned = |e: &mut Editor| {
        let pose = Command::SetBonePose {
            bone: 1,
            translation: [1.0, -2.0, 3.0],
            rotation: [0.1, 0.2, 0.3, 0.927_361_85],
        };
        e.apply(pose).unwrap();
    };
    compare(&path, &["ctl:530"], turned, &buttons);
}

/// Every bone that can hang on something with every kind of thing to hang on: nothing, the ground,
/// its own model, one posed before it and one after it. The matrices of the window are those of
/// the last pass.
#[test]
fn an_outside_parent_is_that_of_the_window() {
    let (_files, path) = with_keys();
    let models = Editor::open(&path).unwrap().doc.pmm.models.clone();
    let mut order: Vec<usize> = (0..models.len()).collect();
    order.sort_by_key(|&i| models[i].display_order);
    let (mut faults, mut compared) = (Vec::new(), 0);
    for (child, frame) in [(0, 137), (0, 60), (0, 250), (2, 137)] {
        let selectors = models[child].selector_bones.clone();
        for (selector, &bone) in selectors.iter().enumerate() {
            // 0 is none, 1 the ground.
            for target in 0..order.len() + 2 {
                for write in ["link", "pose", "both"] {
                    if bone < 0 && write != "link" {
                        continue;
                    }
                    // Those that hang on another already, too.
                    let (mut rig, mut session) = twins_after(&path, &[], |e| {
                        seek(e, Place::Model(child, frame));
                    });
                    rig.run("ctl:442").unwrap();
                    let picks = [
                        (OpCombo::Selector, selector),
                        (OpCombo::Target, target),
                        (OpCombo::Bone, 1),
                    ];
                    for (combo, n) in &picks[..if target < 2 { 2 } else { 3 }] {
                        rig.with(|c| dialog::op_pick(c, *combo, *n)).unwrap();
                    }
                    let parent = match rig.with(|c| dialog::op_record(c, selector)).unwrap() {
                        OutsideParent::None => Value::Null,
                        OutsideParent::Ground => "ground".into(),
                        OutsideParent::Bone { model, bone } => {
                            let i = models.iter().position(|m| m.slot == model).unwrap();
                            json!({ "model": format!("m{}", i + 1), "bone": format!("#{bone}") })
                        }
                    };
                    if write != "link" {
                        rig.with(dialog::op_apply_pose).unwrap();
                    }
                    if write != "pose" {
                        rig.with(dialog::op_register_records).unwrap();
                    }
                    rig.cancel();
                    let bone = match bone {
                        -1 => "root".to_owned(),
                        bone => format!("#{bone}"),
                    };
                    let op = json!({ "op": "outside_parent.set", "model": format!("m{}", child + 1),
                        "bone": bone, "parent": parent, "frame": frame, "write": write });
                    done(&mut session, Verb::Edit, op.clone());
                    let window = unselected(&rig.editor);
                    let agent = unselected(session.scene().unwrap().0);
                    compared += 1;
                    let mut differ = window.iter().zip(&agent).enumerate();
                    if let Some((i, (a, b))) = differ.find(|(_, (a, b))| a != b) {
                        let near = window[i.saturating_sub(22)..i].join("\n");
                        faults.push(format!("{op}: {near}\nwindow {a}\nagent  {b}"));
                    }
                }
            }
        }
    }
    let shown = faults.len().min(6);
    assert!(
        faults.is_empty(),
        "{} of {compared}\n{}",
        faults.len(),
        faults[..shown].join("\n")
    );
    assert!(compared > 100, "{compared}");
}

/// The values of the window and of the agent, bone by bone.
fn poses(editor: &Editor, model: usize) -> Vec<[f32; 7]> {
    let bones = editor.doc.pmm.models[model].bone_pose.iter();
    bones
        .map(|b| {
            let ([x, y, z], [a, b, c, d]) = (b.translation, b.rotation);
            [x, y, z, a, b, c, d]
        })
        .collect()
}

/// The handles of the view with the camera turned, and those of the bone: the same way, the same
/// axis and the same bones, whose values differ in the last bits because the degrees do. Each of
/// `bones` has what is selected and the pivot, on the scene that `last` leaves. Returns how many
/// drags there were.
fn drag(path: &Path, bones: &[(&[u32], i32)], last: fn(&mut Editor)) -> usize {
    let pointer = |dx: i32, dy: i32| Pointer {
        prev: [300, 200],
        cur: [300 + dx, 200 + dy],
        origin: [300, 300],
        ..Pointer::default()
    };
    // The panel shows the pitch with the other sign.
    let view = |[x, y]: [f32; 2]| ([-x.to_radians(), y.to_radians(), 0.0], json!([x, y, 0]));
    let mut faults = Vec::new();
    let (mut worst, mut count, mut moved) = (0f32, 0, 0);
    for &(selected, pivot) in bones {
        for angles in [[0.0, 0.0], [30.0, -40.0], [-15.0, 100.0]] {
            // The last three move along the axes of the bone, or once more along those of the world.
            for (mode, coordinate) in (1..=12u8).map(|m| (m, 0)).chain((10..=12).map(|m| (m, 1))) {
                for (dx, dy) in [(24, 0), (0, 24), (-10, -30)] {
                    // The row of the horizontal axis takes the pitch for the yaw, and the camera is
                    // nothing to the handles of the bone.
                    if matches!(mode, 2 | 4..=6 | 10..) && angles != [0.0, 0.0] {
                        continue;
                    }
                    let (mut rig, mut session) = twins_after(path, &[], |e| {
                        last(e);
                        let select = Command::SelectBones(selected.to_vec());
                        e.apply(select).unwrap();
                        let i = e.doc.pmm.selected_model_slot;
                        let models = &mut e.doc.pmm.models;
                        let m = models.iter_mut().find(|m| m.slot == i).unwrap();
                        m.selection.selected_bone = pivot;
                    });
                    let from = viewport::rig(&rig.editor).unwrap();
                    let (rotation, view_deg) = view(angles);
                    let p = pointer(dx, dy);
                    let lens = Lens {
                        rotation,
                        distance: -45.0,
                        orthographic: false,
                        size: [800, 600],
                        clip_w: 40.0,
                    };
                    let (after, given) = match mode {
                        1..=6 => (
                            viewport::rotate(&from, mode, &p, rotation),
                            match mode {
                                1 => ("y", "view", -f64::from(p.prev[0] - p.cur[0])),
                                2 => ("x", "view", f64::from(p.prev[1] - p.cur[1])),
                                3 => ("z", "view", 0.0),
                                4 => ("x", "local", f64::from(p.prev[1] - p.cur[1])),
                                5 => ("y", "local", -f64::from(p.prev[1] - p.cur[1])),
                                _ => ("z", "local", -f64::from(p.prev[1] - p.cur[1])),
                            },
                        ),
                        7..=9 => (
                            viewport::move_screen(&from, mode, &p, &lens),
                            ("", "view", 0.0),
                        ),
                        _ => (
                            viewport::move_local(&from, mode, &p, coordinate),
                            ("", ["local", "global"][usize::from(coordinate)], 0.0),
                        ),
                    };
                    let mut op = json!({ "op": "pose.transform", "model": "m1",
                        "bones": selected.iter().map(|b| format!("#{b}")).collect::<Vec<_>>(),
                        "pivot": format!("#{pivot}") });
                    if mode <= 6 {
                        let (axis, space, pixels) = given;
                        // A pixel is 0.01 rad, and the ring sweeps the angle at its centre.
                        let mut angle = (pixels * 0.01).to_degrees();
                        if mode == 3 {
                            let at = |q: [i32; 2]| {
                                f64::from(q[0] - p.origin[0]).atan2(f64::from(q[1] - p.origin[1]))
                            };
                            let swept = at(p.cur) - at(p.prev);
                            let half = std::f64::consts::PI;
                            let swept = (swept + half).rem_euclid(2.0 * half) - half;
                            angle = -swept.to_degrees();
                        }
                        // One with an axis of its own turns to the right about it, whatever the
                        // axis of the handle.
                        if axis != "x" && from.bones[pivot as usize].flags & 0x400 != 0 {
                            angle = -angle;
                        }
                        op["rotate"] = json!({ "axis": axis, "angle_deg": angle, "space": space });
                        if space == "view" {
                            op["rotate"]["view_deg"] = view_deg;
                        }
                    } else {
                        let delta = match mode {
                            7..=9 => {
                                let x = f64::from(dx) * 40.0 / 600.0;
                                let y = -f64::from(dy) * 40.0 / 600.0 * 1.05;
                                json!([
                                    if mode == 8 { 0.0 } else { x },
                                    if mode == 7 { 0.0 } else { y },
                                    0
                                ])
                            }
                            _ => {
                                let mut delta = [0.0; 3];
                                let pixels = [p.prev[1] - p.cur[1], p.cur[1] - p.prev[1]];
                                delta[usize::from(mode - 10)] =
                                    f64::from(pixels[usize::from(mode == 12)]) * 0.05;
                                json!(delta)
                            }
                        };
                        op["move"] = json!({ "delta": delta, "space": given.1 });
                        if given.1 == "view" {
                            op["move"]["view_deg"] = view_deg;
                        }
                    }
                    moved += usize::from(!after.is_empty());
                    for &(bone, translation, rotation) in &after {
                        let drag = Command::DragBonePose {
                            bone,
                            translation,
                            rotation,
                        };
                        rig.editor.apply(drag).unwrap();
                    }
                    done(&mut session, Verb::Edit, op.clone());
                    let window = poses(&rig.editor, 0);
                    let agent = poses(session.scene().unwrap().0, 0);
                    let off = window.iter().zip(&agent).map(|(a, b)| {
                        // The ring gives the opposite quaternion, the same turn, where it passes
                        // the cut of its angle.
                        let same: f32 = a[3..].iter().zip(&b[3..]).map(|(a, b)| a * b).sum();
                        let sign = |i| if i > 2 { same.signum() } else { 1.0 };
                        (0..7)
                            .map(|i| (a[i] - sign(i) * b[i]).abs())
                            .fold(0.0, f32::max)
                    });
                    let off = off.fold(0.0, f32::max);
                    (worst, count) = (worst.max(off), count + 1);
                    // `NaN` is far, too.
                    if off.is_nan() || off > 2e-5 {
                        faults.push(format!("mode {mode} {op}: {off}"));
                    }
                }
            }
        }
    }
    println!("{count} drags, {worst} apart at most");
    assert!(moved > count / 4, "{moved} of {count} did something");
    let shown = faults.len().min(20);
    assert!(
        faults.is_empty(),
        "{} of {count}\n{}",
        faults.len(),
        faults[..shown].join("\n")
    );
    count
}

#[test]
fn a_drag_is_its_angle_or_its_way() {
    let (_files, path) = with_keys();
    let bones: [(&[u32], i32); 5] = [
        (&[1], 1),
        (&[3], 3),
        (&[0, 1], 0),
        (&[1, 3, 4], 3),
        (&[2, 0], 2),
    ];
    let count = drag(&path, &bones, |e| seek(e, AT_100));
    assert!(count > 300, "{count}");
}

/// The bones that hang on the physics are where it left them on the screen, and those with axes of
/// their own in the model turn about these.
#[test]
fn a_drag_goes_by_the_physics_and_the_axes_of_the_model() {
    let (_files, path) = with_keys();
    let model = path.with_file_name("chain8_ik.pmx");
    let mut pmx = Pmx::read(&fs::read(&model).unwrap()).unwrap();
    let bones = &mut pmx.bones;
    bones[1].flags |= 0x800;
    bones[1].local_axes = [[0.6, 0.0, 0.8], [0.0, 1.0, 0.0]];
    bones[3].flags |= 0x400;
    bones[3].fixed_axis = [0.6, -0.48, 0.64];
    fs::write(&model, pmx.write().unwrap()).unwrap();
    let swung = |e: &mut Editor| {
        seek(e, AT_100);
        for bone in [1, 4] {
            let turn = Command::SetBonePose {
                bone,
                translation: [0.0; 3],
                rotation: [0.36, 0.48, 0.0, 0.8],
            };
            e.apply(Command::SelectBones(vec![bone])).unwrap();
            e.apply(turn).unwrap();
        }
        (0..10).for_each(|_| e.pump(16).unwrap());
        // It is not where the document alone would have it.
        let doc = &e.doc;
        let [now, alone] = [true, false].map(|stepped| doc.posed_models(stepped));
        let far = now[0].bones[6].mat_world.0.iter();
        let far = far.zip(&alone[0].bones[6].mat_world.0);
        assert!(far.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max) > 0.05);
    };
    drag(
        &path,
        &[(&[1], 1), (&[3], 3), (&[7], 7), (&[8, 6], 6)],
        swung,
    );
}

/// The buttons, the menus and the dropped files that pose bones or set morphs.
#[test]
fn the_other_rows_of_a_pose_and_of_the_morphs_are_those_of_the_window() {
    type Row = (String, Place, Window, Value);
    fn row(id: &str, place: Place, window: impl Fn(&mut Rig) + 'static, op: Value) -> Row {
        (id.into(), place, Box::new(window), op)
    }
    fn press(rig: &mut Rig, id: &str) {
        rig.run(id).unwrap_or_else(|e| panic!("{id}: {e}"));
    }
    let (_files, path) = with_keys();
    let vpd = fixtures().join("pose.vpd");
    let bones = json!(["#0", "#1", "#2", "#3"]);
    let (second, third) = (Place::Model(1, 100), Place::Model(2, 100));
    let picked = |lane: u8, morph: u32| Command::SelectMorphLane { lane, morph };
    let mut rows = vec![
        row(
            "ctl:495",
            AT_100,
            |rig| {
                select(rig, &[1, 2, 3]);
                press(rig, "ctl:495");
            },
            json!({ "op": "pose.reset", "model": "m1", "bones": ["#1", "#2", "#3"] }),
        ),
        row(
            "menu:302",
            AT_100,
            |rig| {
                // Only the bone that was selected last.
                select(rig, &[3]);
                press(rig, "menu:302");
            },
            json!({ "op": "pose.reset", "model": "m1", "bones": ["#3"], "what": "rotation" }),
        ),
        row(
            "menu:230",
            second,
            |rig| press(rig, "menu:230"),
            json!({ "op": "morph.set", "model": "m2", "values": [], "reset_others": true }),
        ),
        row(
            "menu:202",
            third,
            |rig| {
                file::answer(Some(fixtures().join("pose.vpd")));
                press(rig, "menu:202");
            },
            json!({ "op": "pose.load", "model": "m3", "path": vpd }),
        ),
        row(
            "drop:vpd",
            third,
            |rig| rig.with(|c| file::drop_files(c, &[fixtures().join("pose.vpd")])),
            json!({ "op": "pose.load", "model": "m3", "path": vpd }),
        ),
    ];
    for (id, mirror) in [("ctl:497", false), ("ctl:498", true)] {
        rows.push(row(
            id,
            AT_100,
            move |rig| {
                rig.editor.seek(200).unwrap();
                select(rig, &[0, 1, 2, 3]);
                press(rig, "ctl:496");
                rig.editor.seek(100).unwrap();
                press(rig, id);
            },
            json!({ "op": "pose.copy", "model": "m1", "bones": bones, "from_frame": 200,
                "mirror": mirror }),
        ));
    }
    let lanes = [(0u8, 505), (1, 510), (2, 515), (3, 520)];
    for (lane, slider) in lanes {
        for morph in 0..4u32 {
            let listed = move |rig: &Rig| {
                let lane = morph_panel::lane_morphs(&rig.editor.doc, lane);
                lane.iter().any(|(m, _)| *m == morph)
            };
            let mut probe = Rig::new(Editor::open(&path).unwrap());
            stand(&mut probe.editor, second);
            if !listed(&probe) {
                continue;
            }
            for value in [35, 80] {
                let share = f64::from(value) / 100.0;
                let op = json!({ "op": "morph.set", "model": "m2",
                    "values": [{ "morph": format!("#{morph}"), "value": share }] });
                let select = picked(lane, morph);
                rows.push(row(
                    &format!("ctl:{slider}"),
                    second,
                    move |rig| {
                        rig.editor.apply(select.clone()).unwrap();
                        rig.with(|c| morph_panel::slide(c, lane, value)).unwrap();
                    },
                    op,
                ));
            }
            let op = json!({ "op": "morph.set", "model": "m2",
                "values": [{ "morph": format!("#{morph}"), "value": -1.25 }] });
            let select = picked(lane, morph);
            rows.push(row(
                &format!("ctl:{}", slider + 1),
                second,
                move |rig| {
                    rig.editor.apply(select.clone()).unwrap();
                    rig.with(|c| morph_panel::commit(c, lane, "-1.25")).unwrap();
                },
                op,
            ));
        }
    }
    assert!(rows.len() > 12, "{}", rows.len());
    compare(&path, &["ctl:530"], |_| {}, &rows);
}

/// The keys of the morphs of a model.
fn morph_keys(editor: &Editor, model: usize) -> Vec<Vec<(u32, f32)>> {
    let m = &editor.doc.pmm.models[model];
    let track = |n| m.morph_keys.track(n).map(|k| (k.frame, k.value));
    let tracks = 0..m.morph_names.len() as u32;
    tracks.map(|n| track(n).collect()).collect()
}

fn second_twins(path: &Path) -> (Rig, Session) {
    twins_after(path, &[], |e| seek(e, Place::Model(1, 100)))
}

fn same_morphs(rig: &Rig, session: &Session, before: &[Vec<(u32, f32)>], name: &str) {
    let window = morph_keys(&rig.editor, 1);
    assert_ne!(window, before, "{name}");
    let agent = morph_keys(session.scene().unwrap().0, 1);
    assert_eq!(window, agent, "{name}");
}

/// The menus that write the keys of the morphs go somewhere else afterwards. What they write is
/// the same.
#[test]
fn the_blinks_and_the_shifted_lips_are_those_of_the_window() {
    let (_files, path) = with_keys();
    // The first numbers after the start, and those that follow them.
    for seeds in [[None, None], [Some(1), None]] {
        let (mut rig, mut session) = second_twins(&path);
        for (seed, [from, to]) in seeds.into_iter().zip([["30", "900"], ["1000", "2500"]]) {
            let before = morph_keys(&rig.editor, 1);
            rig.fill("dlg:IDD_REGISTER_BLINKING", &[from, to]);
            rig.ok().unwrap();
            let number = |text: &str| text.parse::<u32>().unwrap();
            let mut op = json!({ "op": "morph.blink", "model": "m2", "from": number(from),
                "to": number(to) });
            if let Some(seed) = seed {
                op["seed"] = json!(seed);
            }
            done(&mut session, Verb::Edit, op);
            same_morphs(&rig, &session, &before, from);
            if seed.is_some() {
                // A seed leaves the numbers of the person as they were.
                break;
            }
        }
    }
    // The menu takes the UV morphs, and there is none.
    let model = path.with_file_name("morph4.pmx");
    let mut pmx = Pmx::read(&fs::read(&model).unwrap()).unwrap();
    for morph in &mut pmx.morphs[1..] {
        (morph.kind, morph.offsets) = (3, Offsets::Uv(Vec::new()));
    }
    fs::write(&model, pmx.write().unwrap()).unwrap();
    for by in ["7", "-150", "-9999"] {
        let (mut rig, mut session) = second_twins(&path);
        let before = morph_keys(&rig.editor, 1);
        rig.fill("dlg:IDD_FRAME_SHIFT", &[by]);
        rig.ok().unwrap();
        let op = json!({ "op": "morph.shift_lips", "model": "m2", "pick": "kind_uv",
            "frames": by.parse::<i32>().unwrap() });
        done(&mut session, Verb::Edit, op);
        same_morphs(&rig, &session, &before, by);
        let doc = &session.scene().unwrap().0.doc;
        doc.pmm.models[1].morph_keys.validate_tracks().unwrap();
    }
}

/// The second file has notes that begin at once and several values at a frame.
#[test]
fn a_lip_sync_is_that_of_the_window() {
    let files = copies(&[
        "script3/inputs/lips.pmd",
        "chain8.pmx",
        "vsq/basic.vsq",
        "vsq/division-smpte.vsq",
    ]);
    let there = |name: &str| files.0.join(name);
    let path = there("lips.pmm");
    let mut editor = Editor::empty();
    editor.apply(Command::NewScene).unwrap();
    editor.load_model(&there("chain8.pmx")).unwrap();
    editor.load_model(&there("lips.pmd")).unwrap();
    editor.save_as(&path).unwrap();
    for (name, early) in [("basic.vsq", false), ("division-smpte.vsq", true)] {
        let (mut rig, mut session) = second_twins(&path);
        let before = morph_keys(&rig.editor, 1);
        let vsq = there(name);
        rig.with(|c| expression::lip_sync(c, &vsq, false)).unwrap();
        let op = json!({ "op": "morph.lip_sync", "model": "m2", "path": vsq });
        let answer = call(&mut session, Verb::Edit, op);
        assert_eq!(answer["ok"], true, "{answer}");
        // The window registers those before frame 0, too, far behind the last frame.
        let mut window = morph_keys(&rig.editor, 1);
        window
            .iter_mut()
            .for_each(|keys| keys.retain(|k| k.0 <= 9_999_999));
        assert_ne!(window, before, "{name}");
        assert_eq!(window, morph_keys(session.scene().unwrap().0, 1), "{name}");
        let names: Vec<_> = rig.editor.doc.pmm.models[1]
            .morph_names
            .iter()
            .cloned()
            .collect();
        let names: Vec<&[u8]> = names.iter().map(|n| n.raw.as_slice()).collect();
        let sync = mds_vsq::lip_sync(&fs::read(&vsq).unwrap(), &names)
            .outcome
            .unwrap();
        let dropped = sync.keys.iter().filter(|k| k.frame < 0).count();
        assert_eq!(answer["results"][0]["dropped"], dropped, "{name}");
        assert_eq!(dropped > 0, early, "{name}");
    }
}

#[test]
fn a_saved_pose_is_that_of_the_window() {
    let (_files, path) = with_keys();
    // Another frame has the hair at rest there, as in a project that opens there.
    for frame in [None, Some(200)] {
        let person = |editor: &mut Editor| {
            seek(editor, AT_100);
            editor.apply(Command::SelectBones(vec![1, 2, 5])).unwrap();
        };
        let (mut rig, mut session) = twins_after(&path, &[], person);
        let [window, agent] = ["window.vpd", "agent.vpd"].map(|name| path.with_file_name(name));
        file::answer(Some(window.clone()));
        let mut op =
            json!({ "op": "pose.save", "model": "m1", "bones": "selected", "path": agent });
        if let Some(frame) = frame {
            let there = path.with_file_name("there.pmm");
            rig.editor.seek(frame).unwrap();
            rig.editor.save_as(&there).unwrap();
            rig.editor = Editor::open(&there).unwrap();
            rig.editor.pump(0).unwrap();
            select(&mut rig, &[1, 2, 5]);
            op["frame"] = json!(frame);
        }
        rig.run("menu:203").unwrap();
        op["overwrite"] = json!(true);
        done(&mut session, Verb::Export, op);
        let [window, agent] = [window, agent].map(|path| fs::read(path).unwrap());
        assert!(window.len() > 100);
        assert_eq!(
            String::from_utf8_lossy(&window),
            String::from_utf8_lossy(&agent),
            "{frame:?}"
        );
    }
}
