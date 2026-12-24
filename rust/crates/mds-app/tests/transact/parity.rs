//! The key operations of the window against the same operations in [`Editor::transact`]: 63
//! operations, eight people at frame 30, and the frames where an edit falls between keys, before
//! them, after them, on one, and on the frame of the person.
//!
//! The window's side goes through the buttons, the menus and the panels. It selects the model and
//! seeks, which the edit must not.

use super::scene::{accessory, select, Person, CHAIN, FACE, HAIR, IK, LIPS};
use super::{read, run, Agent as _, TURN};
use mds_app::editor::Editor;
use mds_app::transact::Tx;
use mds_app::ui::{self, Ctx};
use mds_doc::retarget::Target;
use mds_doc::{Command as C, Document, GlobalTrack as G, ModelFlag, OutsideParent as O};
use mds_doc::{SelectAll, Track};
use mds_formats::pmm;
use std::collections::{BTreeMap, BTreeSet};

type R = Result<(), String>;
type Window = Box<dyn Fn(&mut Ctx) -> R>;
type Agent = Box<dyn Fn(&mut Tx) -> R>;

pub struct Case {
    pub name: &'static str,
    window: Window,
    /// Each at the frame of the run.
    agent: Vec<(Target, Agent)>,
}

/// A button or a menu.
fn click(c: &mut Ctx, id: &str) -> R {
    mds_app::actions::run(c, id)
}

fn window(c: &mut Ctx, commands: impl IntoIterator<Item = C>) -> R {
    commands.into_iter().try_for_each(|x| c.editor.apply(x))
}

fn case(
    name: &'static str,
    target: Target,
    window: impl Fn(&mut Ctx) -> R + 'static,
    agent: impl Fn(&mut Tx) -> R + 'static,
) -> Case {
    let agent: Agent = Box::new(agent);
    Case {
        name,
        window: Box::new(window),
        agent: vec![(target, agent)],
    }
}

/// The same commands on both sides.
fn commands(name: &'static str, target: Target, list: Vec<C>) -> Case {
    let same = list.clone();
    case(
        name,
        target,
        move |c| window(c, list.clone()),
        move |tx| run(tx, same.clone()),
    )
}

/// A copy from `IK` to `CHAIN`.
fn copy_over(
    name: &'static str,
    paste: impl Fn(&mut Ctx) -> R + 'static,
    agent_paste: impl Fn(&mut Tx) -> R + 'static,
) -> Case {
    let keys = || {
        [
            C::ClearKeySelection,
            select(Track::Bone(1), 20, 40),
            select(Track::Display, 20, 40),
        ]
    };
    let copy: Agent = Box::new(move |tx| {
        run(tx, keys())?;
        run(tx, [C::Copy])
    });
    let paste_there: Agent = Box::new(agent_paste);
    Case {
        name,
        window: Box::new(move |c| {
            let frame = c.editor.current_frame();
            window(c, keys())?;
            click(c, "ctl:420")?;
            window(c, [C::SelectModel(CHAIN)])?;
            c.editor.seek(frame)?;
            paste(c)
        }),
        agent: vec![
            (Target::Model(IK), copy),
            (Target::Model(CHAIN), paste_there),
        ],
    }
}

fn drag(bone: u32, translation: [f32; 3]) -> C {
    C::DragBonePose {
        bone,
        translation,
        rotation: TURN,
    }
}

fn pose(bone: u32, translation: [f32; 3]) -> C {
    C::SetBonePose {
        bone,
        translation,
        rotation: TURN,
    }
}

fn bone_place(doc: &Document, slot: u8, bone: usize) -> [f32; 3] {
    let mut models = doc.pmm.models.iter();
    let m = models.find(|m| m.slot == slot).unwrap();
    m.bone_pose[bone].translation
}

/// The bones of `IK` that a pose file moved and no body drives.
fn posed_bones(doc: &Document) -> C {
    let mut models = doc.pmm.models.iter();
    let m = models.find(|m| m.slot == IK).unwrap();
    let bones = m.bone_pose.iter().take(5).enumerate();
    let posed = bones.filter(|(_, b)| b.flags[1] != 0);
    C::SelectBones(posed.map(|(i, _)| i as u32).collect())
}

const HANDLE: C = C::SetKeyInterpolation {
    channel: 3,
    end: false,
    point: [33, 44],
};

fn registers() -> Vec<Case> {
    let ik = Target::Model(IK);
    let face = Target::Model(FACE);
    let place = [1.0, 2.0, 3.0];
    let register = |bone| {
        move |c: &mut Ctx| {
            window(c, [C::SelectBones(vec![bone]), pose(bone, place)])?;
            click(c, "ctl:500")
        }
    };
    let agent_register = |bone| {
        move |tx: &mut Tx| {
            run(
                tx,
                [
                    C::SelectBones(vec![bone]),
                    drag(bone, place),
                    C::RegisterBoneKeys,
                ],
            )
        }
    };
    let morph = C::SetMorph {
        morph: 1,
        value: 0.25,
    };
    let (morph2, morph3, morph4) = (morph.clone(), morph.clone(), morph);
    let parents = C::RegisterOutsideParents(vec![
        O::None,
        O::Ground,
        O::Bone { model: 0, bone: 2 },
        O::None,
    ]);
    let parents2 = parents.clone();
    let on_bone = |bone| C::ApplyOutsideParent {
        selector: 2,
        parent: O::Bone { model: 0, bone },
    };
    vec![
        case("register a bone", ik, register(1), agent_register(1)),
        case(
            "register a turn",
            ik,
            |c| {
                let at = bone_place(&c.editor.doc, IK, 1);
                window(c, [C::SelectBones(vec![1]), pose(1, at)])?;
                click(c, "ctl:500")
            },
            |tx| {
                let at = bone_place(tx.doc(), IK, 1);
                run(
                    tx,
                    [C::SelectBones(vec![1]), drag(1, at), C::RegisterBoneKeys],
                )
            },
        ),
        case(
            "register the bone the person posed",
            ik,
            register(2),
            agent_register(2),
        ),
        case(
            "register a morph",
            face,
            |c| {
                ui::morph_panel::pick(c, 0, 1)?;
                ui::morph_panel::commit(c, 0, "0.25")?;
                click(c, "ctl:525")
            },
            move |tx| run(tx, [morph2.clone(), C::RegisterMorphKey(1)]),
        ),
        case(
            "register every morph frame",
            face,
            move |c| {
                window(c, [morph3.clone()])?;
                click(c, "menu:229")
            },
            move |tx| run(tx, [morph4.clone(), C::RegisterAllMorphFrames]),
        ),
        case(
            "register the visibility",
            ik,
            |c| {
                click(c, "ctl:439")?;
                click(c, "ctl:438")
            },
            |tx| {
                let mut models = tx.doc().pmm.models.iter();
                let m = models.find(|m| m.slot == IK).unwrap();
                let on = m.selection.load_complete == 0;
                let flag = ModelFlag::Visible;
                run(tx, [C::SetModelFlag { flag, on }, C::RegisterDisplayKey])
            },
        ),
        case(
            "register an IK switch",
            ik,
            |c| {
                click(c, "ctl:445")?;
                click(c, "ctl:438")
            },
            |tx| {
                let off = C::SetIkEnabled {
                    chain: 0,
                    on: false,
                };
                run(tx, [off, C::RegisterDisplayKey])
            },
        ),
        case(
            "register outside parents",
            ik,
            move |c| window(c, [parents.clone(), C::CloseOutsideParentDialog]),
            move |tx| run(tx, [parents2.clone()]),
        ),
        commands("apply an outside parent", ik, vec![on_bone(2)]),
        commands("apply an outside parent on hair", ik, vec![on_bone(6)]),
        case(
            "model switches and edge",
            ik,
            |c| {
                click(c, "ctl:440")?;
                click(c, "ctl:441")?;
                window(c, [C::SetEdgeScale(0.3)])
            },
            |tx| {
                let mut models = tx.doc().pmm.models.iter();
                let m = models.find(|m| m.slot == IK).unwrap();
                let flag = |flag, on| C::SetModelFlag { flag, on };
                let shadow = flag(ModelFlag::Shadow, m.toon == 0);
                let add = flag(ModelFlag::AddBlend, m.post_load == 0);
                run(tx, [shadow, add, C::SetEdgeScale(0.3)])
            },
        ),
        case(
            "reset a pose and register",
            ik,
            |c| {
                window(c, [C::SelectBones(vec![3])])?;
                click(c, "ctl:495")?;
                click(c, "ctl:500")
            },
            |tx| {
                run(
                    tx,
                    [
                        C::SelectBones(vec![3]),
                        C::ResetBonePose,
                        C::RegisterBoneKeys,
                    ],
                )
            },
        ),
    ]
}

fn scene_registers() -> Vec<Case> {
    let accessory_field = |name, slot, field, value: f64| {
        let edit = C::AccessoryEdit { field, value };
        case(
            name,
            Target::Accessory(slot),
            move |c| {
                ui::accessory_panel::select(c, slot)?;
                ui::accessory_panel::set_field(c, field, value)?;
                click(c, "ctl:487")
            },
            move |tx| {
                let register = C::RegisterGlobalKeys(vec![G::Accessory(slot)]);
                run(tx, [edit.clone(), register])
            },
        )
    };
    let register = |track| C::RegisterGlobalKeys(vec![track]);
    vec![
        case(
            "register the field of view",
            Target::Scene,
            |c| {
                ui::camera_panel::set_fov(c, 50)?;
                click(c, "ctl:452")
            },
            move |tx| {
                let mut camera = tx.doc().camera_controls();
                camera.fov_deg = 50.0;
                run(tx, [camera.into(), register(G::Camera)])
            },
        ),
        case(
            "register a light color",
            Target::Scene,
            |c| {
                ui::light_panel::color_edit(c, 0, "200")?;
                click(c, "ctl:468")
            },
            move |tx| {
                let [_, g, b, x, y, z] = tx.doc().pmm.light_state;
                let light = C::SetLight {
                    color: [(200.0 * 0.00390625) as f32, g, b],
                    direction: [x, y, z],
                };
                run(tx, [light, register(G::Light)])
            },
        ),
        case(
            "register a shadow range",
            Target::Scene,
            |c| {
                ui::shadow_panel::commit_range(c, "4000")?;
                click(c, "ctl:565")
            },
            move |tx| {
                let mode = tx.doc().edit.self_shadow_mode;
                let distance = 0.06;
                let shadow = C::SetSelfShadow { mode, distance };
                run(tx, [shadow, register(G::SelfShadow)])
            },
        ),
        case(
            "register a gravity direction",
            Target::Scene,
            |c| {
                window(c, [C::SetGravityChannel(1, 0.7)])?;
                ui::dialog::register_gravity(c);
                Ok(())
            },
            move |tx| run(tx, [C::SetGravityChannel(1, 0.7), register(G::Gravity)]),
        ),
        case(
            "register an accessory's visibility",
            Target::Accessory(0),
            |c| {
                ui::accessory_panel::select(c, 0)?;
                click(c, "ctl:476")?;
                click(c, "ctl:487")
            },
            move |tx| {
                let hidden = accessory(tx.doc(), 0, |a| a.opacity_visible ^= 1);
                run(tx, [hidden, register(G::Accessory(0))])
            },
        ),
        accessory_field("register an accessory's place", 0, 0, 4.5),
        accessory_field("register the accessory the person moved", 1, 0, 4.5),
        accessory_field("register an accessory's opacity", 0, 7, 0.5),
        case(
            "register an accessory's parent",
            Target::Accessory(0),
            |c| {
                ui::accessory_panel::select(c, 0)?;
                ui::accessory_panel::set_parent_model(c, Some(IK))?;
                ui::accessory_panel::set_parent_bone(c, 3)?;
                click(c, "ctl:487")
            },
            move |tx| {
                run(
                    tx,
                    [
                        C::SetAccessoryParentModel(Some(IK)),
                        C::SetAccessoryParentBone(3),
                        register(G::Accessory(0)),
                    ],
                )
            },
        ),
    ]
}

fn copies() -> Vec<Case> {
    let globals = || {
        [
            C::ClearKeySelection,
            select(Track::Global(G::Camera), 20, 40),
            select(Track::Global(G::Accessory(0)), 20, 40),
            select(Track::Global(G::Gravity), 40, 40),
        ]
    };
    vec![
        copy_over(
            "paste into another model",
            |c| click(c, "ctl:421"),
            |tx| run(tx, [C::Paste]),
        ),
        copy_over(
            "paste mirrored into another model",
            |c| click(c, "ctl:422"),
            |tx| run(tx, [C::PasteMirrored]),
        ),
        copy_over(
            "paste onto a bone of another model",
            |c| window(c, [C::SelectBones(vec![2]), C::PasteToSelectedBone]),
            |tx| run(tx, [C::SelectBones(vec![2]), C::PasteToSelectedBone]),
        ),
        case(
            "copy and paste scene keys",
            Target::Scene,
            move |c| {
                window(c, globals())?;
                click(c, "ctl:420")?;
                click(c, "ctl:421")
            },
            move |tx| {
                run(tx, globals())?;
                run(tx, [C::Copy, C::Paste])
            },
        ),
        case(
            "paste onto another accessory",
            Target::Accessory(1),
            move |c| {
                window(c, globals())?;
                click(c, "ctl:420")?;
                ui::accessory_panel::select(c, 1)?;
                window(c, [C::PasteToSelectedBone])
            },
            move |tx| {
                run(tx, globals())?;
                run(tx, [C::Copy, C::PasteToSelectedBone])
            },
        ),
    ]
}

/// The keys of `IK` at 40.
fn at_40() -> [C; 3] {
    [
        C::ClearKeySelection,
        select(Track::Bone(1), 40, 40),
        select(Track::Display, 40, 40),
    ]
}

fn scale() -> C {
    C::ScaleFrames(mds_ops::RangeScale {
        start: 10,
        end: 50,
        scale: 1.5,
        bones: true,
        morphs: true,
        display: true,
    })
}

fn key_edits() -> Vec<Case> {
    let ik = Target::Model(IK);
    let selected = |name, by: fn(&mut Ctx) -> R, commands: Vec<C>| {
        case(
            name,
            ik,
            move |c| {
                window(c, at_40())?;
                by(c)
            },
            move |tx| {
                run(tx, at_40())?;
                run(tx, commands.clone())
            },
        )
    };
    let handle: fn(&mut Ctx) -> R = |c| ui::timeline::drag_curve_point(c, false, [33, 44]);
    let other_handle = C::SetKeyInterpolation {
        channel: 6,
        end: true,
        point: [55, 66],
    };
    let every_key_of_bone_0 = [C::ClearKeySelection, select(Track::Bone(0), 0, 60)];
    let bone_scale = C::MultiplyBone(mds_ops::BoneScale {
        scale: [2.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        add: [0.0, 1.0, 0.0, 0.0, 10.0, 0.0],
    });
    let bias = C::CenterPositionBias([1.0, 2.0, 3.0]);
    let every_bone = C::SelectAll(SelectAll::Bone);
    let line = |name, target, id: &'static str, morph, insert| {
        case(
            name,
            target,
            move |c| click(c, id),
            move |tx| run(tx, [C::FrameLine { morph, insert }]),
        )
    };
    let (face, lips) = (Target::Model(FACE), Target::Model(LIPS));
    let morph_scale = C::MultiplyMorph {
        scale: 0.5,
        add: 0.1,
    };
    let blinks = C::RegisterBlinks {
        start: 100,
        end: 900,
    };
    let vmd = read("swing600.vmd");
    vec![
        selected(
            "delete keys",
            |c| click(c, "ctl:423"),
            vec![C::DeleteSelectedKeys],
        ),
        selected(
            "move keys",
            |c| ui::timeline::move_keys(c, 7),
            vec![C::MoveSelectedKeys(7)],
        ),
        commands("scale a range", ik, vec![scale()]),
        selected("move a curve handle", handle, vec![HANDLE]),
        selected(
            "reset a curve",
            |c| {
                ui::timeline::drag_curve_point(c, false, [33, 44])?;
                let point = [55, 66];
                window(
                    c,
                    [C::SetKeyInterpolation {
                        channel: 6,
                        end: true,
                        point,
                    }],
                )?;
                click(c, "ctl:432")
            },
            vec![
                HANDLE,
                other_handle,
                C::ResetInterpolationCurves { channel: 3 },
            ],
        ),
        selected(
            "copy and paste a curve",
            |c| {
                ui::timeline::drag_curve_point(c, false, [33, 44])?;
                click(c, "ctl:430")?;
                window(c, [C::ClearKeySelection, select(Track::Bone(0), 0, 60)])?;
                click(c, "ctl:431")
            },
            [
                vec![HANDLE, C::CopyInterpolationCurve { channel: 3 }],
                every_key_of_bone_0.to_vec(),
                vec![C::PasteInterpolationCurve { channel: 3 }],
            ]
            .concat(),
        ),
        commands(
            "scale and offset bones",
            ik,
            [at_40().to_vec(), vec![bone_scale]].concat(),
        ),
        commands(
            "scale and offset morphs",
            face,
            vec![C::SelectAll(SelectAll::Morph), morph_scale],
        ),
        commands("bias the center", ik, vec![every_bone.clone(), bias]),
        commands(
            "physics off on keys",
            Target::Model(HAIR),
            vec![every_bone, C::SetKeyPhysics { disabled: true }],
        ),
        line("insert a bone frame", ik, "menu:255", false, true),
        line("delete a bone frame", ik, "menu:256", false, false),
        line("insert a morph frame", face, "menu:257", true, true),
        line("delete a morph frame", face, "menu:258", true, false),
        case(
            "remove unused keys",
            ik,
            |c| click(c, "menu:222"),
            |tx| run(tx, [C::RemoveUnusedKeys]),
        ),
        commands("shift the lips", lips, vec![C::ShiftLipFrames(3)]),
        commands("delete the lips", lips, vec![C::DeleteLipFrames]),
        commands("register blinks", face, vec![blinks]),
        commands("load a motion", ik, vec![C::LoadMotion(vmd)]),
    ]
}

fn poses() -> Vec<Case> {
    let ik = Target::Model(IK);
    let load = || C::LoadPose(read("pose.vpd"));
    vec![
        case(
            "load a pose and register it",
            ik,
            move |c| {
                window(c, [load()])?;
                click(c, "ctl:501")?;
                click(c, "ctl:500")
            },
            move |tx| {
                run(
                    tx,
                    [load(), C::SelectUnregisteredBones, C::RegisterBoneKeys],
                )
            },
        ),
        case(
            "load a pose and register it, no hair",
            ik,
            move |c| {
                window(c, [load()])?;
                let bones = posed_bones(&c.editor.doc);
                window(c, [bones])?;
                click(c, "ctl:500")
            },
            move |tx| {
                run(tx, [load()])?;
                let bones = posed_bones(tx.doc());
                run(tx, [bones, C::RegisterBoneKeys])
            },
        ),
    ]
}

fn scene_key_edits() -> Vec<Case> {
    let selected = |name, track, by: fn(&mut Ctx) -> R, command: C| {
        let keys = move || [C::ClearKeySelection, select(Track::Global(track), 40, 40)];
        case(
            name,
            Target::Scene,
            move |c| {
                window(c, keys())?;
                by(c)
            },
            move |tx| {
                run(tx, keys())?;
                run(tx, [command.clone()])
            },
        )
    };
    let delete =
        |name, track| selected(name, track, |c| click(c, "ctl:423"), C::DeleteSelectedKeys);
    let shift = |name, track| {
        selected(
            name,
            track,
            |c| ui::timeline::move_keys(c, 7),
            C::MoveSelectedKeys(7),
        )
    };
    fn camera_scale() -> C {
        let mut s = mds_ops::CameraScale::default();
        s.scale[6] = 2.0;
        s.add[3] = 5.0;
        C::MultiplyCamera(s)
    }
    let line = |name, id: &'static str, morph| {
        case(
            name,
            Target::Scene,
            move |c| click(c, id),
            move |tx| {
                run(
                    tx,
                    [C::FrameLine {
                        morph,
                        insert: true,
                    }],
                )
            },
        )
    };
    vec![
        delete("delete camera keys", G::Camera),
        delete("delete light keys", G::Light),
        delete("delete shadow keys", G::SelfShadow),
        delete("delete gravity keys", G::Gravity),
        delete("delete accessory keys", G::Accessory(0)),
        shift("move camera keys", G::Camera),
        shift("move light keys", G::Light),
        shift("move accessory keys", G::Accessory(0)),
        selected(
            "move a camera curve handle",
            G::Camera,
            |c| ui::timeline::drag_curve_point(c, true, [90, 80]),
            C::SetKeyInterpolation {
                channel: 3,
                end: true,
                point: [90, 80],
            },
        ),
        selected(
            "scale and offset camera keys",
            G::Camera,
            |c| window(c, [camera_scale()]),
            camera_scale(),
        ),
        line("insert a camera frame", "menu:255", false),
        line("insert a light frame", "menu:257", true),
    ]
}

/// Undo and redo inside one edit reach its own steps.
fn undone() -> Vec<Case> {
    let ik = Target::Model(IK);
    let register = || {
        [
            C::SelectBones(vec![1]),
            drag(1, [1.0, 2.0, 3.0]),
            C::RegisterBoneKeys,
        ]
        .to_vec()
    };
    let delete = [at_40().to_vec(), vec![C::DeleteSelectedKeys]].concat();
    let then = |mut list: Vec<C>, more: &[C]| {
        list.extend_from_slice(more);
        list
    };
    vec![
        commands("register, undo", ik, then(register(), &[C::Undo])),
        commands(
            "register, undo, redo",
            ik,
            then(register(), &[C::Undo, C::Redo]),
        ),
        commands("scale a range, undo", ik, vec![scale(), C::Undo]),
        commands("delete, undo, redo", ik, then(delete, &[C::Undo, C::Redo])),
    ]
}

pub fn cases() -> Vec<Case> {
    [
        registers(),
        scene_registers(),
        copies(),
        key_edits(),
        poses(),
        scene_key_edits(),
        undone(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The saved bytes without what a person selected or looks at, which the window's way changes.
pub fn content(doc: &Document) -> Vec<u8> {
    let mut doc = doc.clone();
    let p = &mut doc.pmm;
    p.settings.options = [0; 7];
    p.settings.camera_fov = 0.0;
    (p.selected_model_slot, p.selected_accessory_slot) = (0, 0);
    p.display_list_scroll = 0;
    (p.camera_state, p.camera_perspective) = ([0.0; 9], 0);
    (p.light_state, p.physics_interval) = ([0.0; 6], 0.0);
    p.timeline = pmm::Timeline {
        last_registered_frame: p.timeline.last_registered_frame,
        ..Default::default()
    };
    p.physics.gravity_magnitude = 0.0;
    p.physics.gravity_direction = [0.0; 3];
    p.physics.gravity_noise = 0;
    p.physics.gravity_noise_enabled = 0;
    let a = &mut p.appearance;
    (a.camera_parent_model, a.camera_parent_bone) = (-1, 0);
    a.camera_attachment_basis = [0.0; 16];
    a.suppress_camera_transform = 0;
    fn unmark<K: mds_formats::key_pool::Key>(
        pool: &mut mds_formats::key_pool::KeyPool<K>,
        mark: fn(&mut K) -> &mut u8,
    ) {
        pool.values_mut().for_each(|k| *mark(k) = 0);
    }
    for m in &mut p.models {
        let s = &mut m.selection;
        (s.load_complete, s.selected_bone, s.bone_list_pos) = (0, 0, 0);
        s.selected_morphs = [0; 4];
        m.bone_pose.fill(Default::default());
        m.morph_pose.fill(0.0);
        m.ik_pose.fill(0);
        m.selector_pose.fill([0; 4]);
        unmark(&mut m.bone_keys, |k| &mut k.allocated);
        unmark(&mut m.morph_keys, |k| &mut k.allocated);
        unmark(&mut m.display_keys, |k| &mut k.allocated);
    }
    unmark(&mut p.camera, |k| &mut k.selected);
    unmark(&mut p.light, |k| &mut k.selected);
    unmark(&mut p.self_shadow, |k| &mut k.selected);
    unmark(&mut p.gravity, |k| &mut k.selected);
    for a in &mut p.accessories {
        let additive = a.state.additive;
        a.state = pmm::AccessoryState {
            additive,
            ..Default::default()
        };
        unmark(&mut a.keys, |k| &mut k.selected);
    }
    doc.save().unwrap()
}

/// Where the person stands and what is selected and copied.
fn stand(doc: &Document) -> BTreeMap<String, String> {
    let (p, e) = (&doc.pmm, &doc.edit);
    let mut timeline = p.timeline.clone();
    timeline.last_registered_frame = 0;
    let mut out = BTreeMap::new();
    let mut add = |name: &str, value: String| out.insert(name.to_string(), value);
    add("options", format!("{:?}", p.settings.options));
    let selected = (p.selected_model_slot, p.selected_accessory_slot);
    add(
        "selected",
        format!("{selected:?} {}", p.display_list_scroll),
    );
    add("timeline", format!("{timeline:?}"));
    add("model clipboard", format!("{:?}", e.model_clipboard));
    add("scene clipboard", format!("{:?}", e.global_clipboard));
    add("pose clipboard", format!("{:?}", e.bone_pose_clipboard));
    add("curve clipboard", format!("{:?}", e.curve_clipboard));
    for m in &p.models {
        let mut s = m.selection.clone();
        (s.max_frame, s.load_complete) = (0, 0);
        let bones = m.bone_pose.iter().map(|b| [b.flags[1], b.flags[2]]);
        let bones: Vec<_> = bones.collect();
        add(&format!("model {}", m.slot), format!("{s:?} {bones:?}"));
    }
    out
}

/// The frame and the mark of every key: a marked one is selected on the timeline.
pub fn marks(doc: &Document) -> BTreeMap<(String, u32), (u32, u8)> {
    fn list<K: mds_formats::key_pool::Key>(
        out: &mut BTreeMap<(String, u32), (u32, u8)>,
        name: String,
        pool: &mds_formats::key_pool::KeyPool<K>,
        mark: fn(&K) -> u8,
    ) {
        let heads = (0..).zip(pool.heads());
        let keys = heads.chain(pool.records().iter().map(|(i, k)| (*i, k)));
        out.extend(keys.map(|(i, k)| ((name.clone(), i), (k.frame(), mark(k)))));
    }
    let (p, mut out) = (&doc.pmm, BTreeMap::new());
    for m in &p.models {
        let name = |pool| format!("{pool} keys of model {}", m.slot);
        list(&mut out, name("bone"), &m.bone_keys, |k| k.allocated);
        list(&mut out, name("morph"), &m.morph_keys, |k| k.allocated);
        list(&mut out, name("display"), &m.display_keys, |k| k.allocated);
    }
    list(&mut out, "camera keys".into(), &p.camera, |k| k.selected);
    list(&mut out, "light keys".into(), &p.light, |k| k.selected);
    list(&mut out, "shadow keys".into(), &p.self_shadow, |k| {
        k.selected
    });
    list(&mut out, "gravity keys".into(), &p.gravity, |k| k.selected);
    for a in &p.accessories {
        let name = format!("keys of accessory {}", a.slot);
        list(&mut out, name, &a.keys, |k| k.selected);
    }
    out
}

/// The values on screen that a key may hold.
fn values(doc: &Document) -> BTreeMap<String, String> {
    let (p, a) = (&doc.pmm, &doc.pmm.appearance);
    let mut out = BTreeMap::new();
    for m in &p.models {
        let mut add = |name: &str, i: usize, value: String| {
            out.insert(format!("model {} {name} {i}", m.slot), value);
        };
        for (i, b) in m.bone_pose.iter().enumerate() {
            add("bone", i, format!("{:?} {:?}", b.translation, b.rotation));
        }
        for (i, v) in m.morph_pose.iter().enumerate() {
            add("morph", i, format!("{v:?}"));
        }
        for (i, v) in m.ik_pose.iter().enumerate() {
            add("ik", i, format!("{v:?}"));
        }
        for (i, v) in m.selector_pose.iter().enumerate() {
            add("parent", i, format!("{v:?}"));
        }
        add("visible", 0, format!("{}", m.selection.load_complete));
    }
    let camera = (p.camera_state, p.camera_perspective, p.settings.camera_fov);
    let parent = (a.camera_parent_model, a.camera_parent_bone);
    let shadow = (doc.edit.self_shadow_mode, p.physics_interval);
    let g = &p.physics;
    let gravity = (g.gravity_magnitude, g.gravity_direction, g.gravity_noise);
    out.insert("camera".into(), format!("{camera:?} {parent:?}"));
    out.insert("light".into(), format!("{:?}", p.light_state));
    out.insert("shadow".into(), format!("{shadow:?}"));
    out.insert("gravity".into(), format!("{gravity:?}"));
    for a in &p.accessories {
        out.insert(format!("accessory {}", a.slot), format!("{:?}", a.state));
    }
    out
}

/// What the person sees otherwise than before the edit without a reason. The values that were
/// those of the keys at the frame go with the keys.
fn disturbed(before: &Document, after: &Document) -> Vec<String> {
    let at_the_keys = |doc: &Document| {
        let mut doc = doc.clone();
        let frame = doc.pmm.timeline.current_frame as u32;
        doc.apply(C::SetFrame(frame)).unwrap();
        values(&doc)
    };
    let (was, now) = (values(before), values(after));
    let (keyed_was, keyed_now) = (at_the_keys(before), at_the_keys(after));
    let camera_mode = before.pmm.settings.options[0] != 0;
    let follows = camera_mode || before.pmm.appearance.follow_camera != 0;
    let names: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    let mut out = Vec::new();
    for name in names {
        let keyed = was[name] == keyed_was[name] && (name.starts_with("model ") || follows);
        let expected = if keyed { &keyed_now } else { &was };
        if now[name] != expected[name] {
            out.push(name.clone());
        }
    }
    let now = stand(after);
    let stands = stand(before).into_iter();
    out.extend(stands.filter(|(k, v)| now[k] != *v).map(|(k, _)| k));
    // A key of the edit is not selected, and one that stays is as the person left it.
    let was = marks(before);
    for (key, (frame, mark)) in marks(after) {
        let kept = was.get(&key).filter(|was| was.0 == frame);
        if mark != kept.map_or(0, |was| was.1) {
            out.push(format!("{key:?} at {frame}"));
        }
    }
    out
}

pub fn in_the_window(e: &mut Editor, case: &Case, frame: u32) -> R {
    let to = match case.agent[0].0 {
        Target::Model(slot) => C::SelectModel(slot),
        Target::Scene | Target::Accessory(_) => C::SelectCameraMode,
    };
    let mut status = String::new();
    let mut c = Ctx {
        editor: e,
        now_ms: 0,
        egui: None,
        viewport: None,
        status: &mut status,
    };
    window(&mut c, [to])?;
    c.editor.seek(frame)?;
    c.editor.pump(1000)?;
    (case.window)(&mut c)
}

fn by_the_agent(e: &mut Editor, case: &Case, frame: u32) -> R {
    let done = e.edit(|tx| {
        case.agent.iter().try_for_each(|(target, steps)| {
            tx.at(*target, frame)?;
            steps(tx)
        })
    });
    done.map_err(|e| format!("{e:?}"))
}

#[derive(Default)]
struct Tally {
    runs: usize,
    same: usize,
    different: BTreeMap<&'static str, usize>,
    disturbed: Vec<String>,
}

fn compare(person: Person) -> Tally {
    let frames: &[u32] = match person {
        Person::Model => &[45, 10, 300, 40, 30],
        _ => &[45, 30],
    };
    let mut tally = Tally::default();
    // Building the scene again for every run would take most of the time.
    let start = person.editor();
    let editor = || Editor::new(start.doc.clone(), start.path.clone()).unwrap();
    for case in cases() {
        for &frame in frames {
            let run = format!("{person:?}, {} at {frame}", case.name);
            let (mut window, mut agent) = (editor(), editor());
            let before = agent.doc.clone();
            let results = (
                in_the_window(&mut window, &case, frame),
                by_the_agent(&mut agent, &case, frame),
            );
            assert_eq!(results.0.is_ok(), results.1.is_ok(), "{run}: {results:?}");
            tally.runs += 1;
            if content(&window.doc) == content(&agent.doc) {
                tally.same += 1;
            } else {
                *tally.different.entry(case.name).or_default() += 1;
            }
            let disturbed = disturbed(&before, &agent.doc);
            if !disturbed.is_empty() {
                tally.disturbed.push(format!("{run}: {disturbed:?}"));
            }
        }
    }
    tally
}

/// Three operations differ: the window reads there what the physics left on the hair, which
/// depends on how long it waited. An outside parent on a bone may differ in the last bits.
#[test]
fn an_edit_leaves_what_the_window_leaves_and_the_person_alone() {
    let tallies = std::thread::scope(|scope| {
        let people = Person::ALL.map(|p| scope.spawn(move || compare(p)));
        people.map(|p| p.join().unwrap())
    });
    let mut all = Tally::default();
    for t in tallies {
        all.runs += t.runs;
        all.same += t.same;
        all.disturbed.extend(t.disturbed);
        for (name, n) in t.different {
            *all.different.entry(name).or_default() += n;
        }
    }
    println!("{} of {} the same; {:?}", all.same, all.runs, all.different);
    assert_eq!(all.disturbed, Vec::<String>::new());
    assert_eq!(all.runs, 1197);
    let known = [
        "apply an outside parent",
        "apply an outside parent on hair",
        "load a pose and register it",
    ];
    let mut different = all.different.keys();
    assert!(
        different.all(|name| known.contains(name)),
        "{:?}",
        all.different
    );
    assert!(all.same >= 1158, "{:?}", all.different);
}
