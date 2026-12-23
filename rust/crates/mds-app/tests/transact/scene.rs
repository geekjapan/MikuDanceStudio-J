//! The scene of these tests and the people at work in it.

use super::{apply, files, key, read, run, TURN};
use mds_app::editor::Editor;
use mds_app::transact::Tx;
use mds_doc::retarget::Target;
use mds_doc::{Command as C, Document, GlobalTrack as G, Track};

/// `swing600.pmm`: hair that swings.
pub const HAIR: u8 = 0;
/// `chain8_ik.pmx`, the model that agents edit.
pub const IK: u8 = 4;
/// `chain8.pmx`.
pub const CHAIN: u8 = 5;
/// `morph4.pmx`.
pub const FACE: u8 = 6;
/// `lip4.pmx`.
pub const LIPS: u8 = 7;

fn turn(angle: f32) -> [f32; 4] {
    [(angle / 2.0).sin(), 0.0, 0.0, (angle / 2.0).cos()]
}

fn pose(bone: u32, translation: [f32; 3], rotation: [f32; 4]) -> C {
    C::SetBonePose {
        bone,
        translation,
        rotation,
    }
}

pub fn select(track: Track, from: u32, to: u32) -> C {
    C::SelectKeys { track, from, to }
}

fn gravity(acceleration: f32, x: f32) -> C {
    C::SetGravity {
        acceleration,
        noise: 0,
        direction: [x, -1.0, 0.0],
        noise_enabled: false,
    }
}

/// The accessory in `slot` as `change` leaves its state.
pub fn accessory(
    doc: &Document,
    slot: u8,
    change: impl FnOnce(&mut mds_formats::pmm::AccessoryState),
) -> C {
    let mut accessories = doc.pmm.accessories.iter();
    let mut a = accessories.find(|a| a.slot == slot).unwrap().state.clone();
    change(&mut a);
    C::SetAccessory {
        slot,
        visible: a.opacity_visible & 1 != 0,
        opacity: ((100 - i32::from(a.opacity_visible >> 1)) as f32 + 0.5) / 100.0,
        shadow: a.shadow != 0,
        parent_model: a.parent_model,
        parent_bone: a.parent_bone,
        position: a.position,
        rotation: a.rotation,
        scale: a.scale,
    }
}

fn pumps(e: &mut Editor, from: u64, n: u64) {
    for i in 0..n {
        e.pump(from + i * 33).unwrap();
    }
}

/// Five models and two accessories, every track with keys at 20, 40 and 60. Stands at frame 30.
fn scene() -> Editor {
    let mut e = Editor::open(&files().join("swing600.pmm")).unwrap();
    // Four copies of the hair, which stay out of the edits, fill the slots before `IK`.
    for model in ["chain8_ik.pmx", "chain8.pmx", "morph4.pmx", "lip4.pmx"] {
        e.load_model(&files().join(model)).unwrap();
    }
    for name in ["C:\\a\\cube.x", "C:\\a\\cube2.x"] {
        let (path, data) = (name.into(), read("cube.x"));
        apply(&mut e, [C::LoadAccessory { path, data }]);
    }
    apply(&mut e, [gravity(9.8, 0.0)]);
    for (k, frame) in [(0u8, 20), (1, 40), (2, 60)] {
        let x = f32::from(k);
        for slot in [IK, CHAIN] {
            apply(&mut e, [C::SelectModel(slot)]);
            e.seek(frame).unwrap();
            for bone in [0, 1, 3] {
                let at = [x, bone as f32, f32::from(slot)];
                apply(
                    &mut e,
                    [
                        C::SelectBones(vec![bone]),
                        pose(bone, at, turn(0.2 * (x + 1.0))),
                        C::RegisterBoneKeys,
                    ],
                );
            }
            if slot == IK {
                let on = frame != 60;
                apply(&mut e, [C::SetIkEnabled { chain: 0, on }]);
            }
            apply(&mut e, [C::RegisterDisplayKey]);
        }
        for slot in [FACE, LIPS] {
            apply(&mut e, [C::SelectModel(slot)]);
            e.seek(frame).unwrap();
            for morph in 1..4 {
                let value = 0.2 * (x + 1.0) + 0.01 * morph as f32;
                apply(
                    &mut e,
                    [
                        C::SetMorph { morph, value },
                        C::RegisterMorphKey(morph as i32),
                    ],
                );
            }
        }
        apply(&mut e, [C::SelectCameraMode]);
        e.seek(frame).unwrap();
        e.edit_camera_controls(|c| {
            c.distance = -30.0 - 5.0 * x;
            c.target = [x, 10.0, 0.0];
            c.fov_deg = 30.0 + x;
        })
        .unwrap();
        let boxes = [0, 1].map(|slot| {
            accessory(&e.doc, slot, |a| {
                a.position = [x, 0.0, f32::from(slot)];
                a.scale = 1.0 + x;
            })
        });
        apply(&mut e, boxes);
        apply(
            &mut e,
            [
                C::SetLight {
                    color: [0.2 * x + 0.1; 3],
                    direction: [-0.5, -1.0, 0.1 * x],
                },
                C::SetSelfShadow {
                    mode: 1 + k % 2,
                    distance: 0.01 * (x + 1.0),
                },
                gravity(9.8 + x, 0.1 * x),
                C::RegisterGlobalKeys(vec![
                    G::Camera,
                    G::Light,
                    G::SelfShadow,
                    G::Gravity,
                    G::Accessory(0),
                    G::Accessory(1),
                ]),
            ],
        );
    }
    apply(&mut e, [C::ClearKeySelection]);
    for slot in [IK, CHAIN, FACE, LIPS, HAIR] {
        apply(&mut e, [C::SelectModel(slot), C::ClearKeySelection]);
    }
    e.seek(30).unwrap();
    pumps(&mut e, 0, 4);
    e
}

/// Where a person is when an agent edits, all at frame 30.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Person {
    /// The hair in model mode, nothing unregistered.
    Model,
    /// The same with poses, a morph and a view that no key holds, copies and selected keys.
    Unregistered,
    /// Those and an unregistered camera, light and so on, in camera mode.
    UnregisteredScene,
    /// Model mode on `CHAIN`, which the camera hangs on and follows.
    CameraFollows,
    /// Camera mode with the camera on `CHAIN`.
    CameraHangs,
    /// The unregistered pose in the very model that the agent edits.
    SameModel,
    /// Camera mode, nothing unregistered.
    Scene,
    /// Model mode with the camera on `CHAIN`, unregistered.
    CameraHangsBehind,
}

impl Person {
    pub const ALL: [Person; 8] = [
        Person::Model,
        Person::Unregistered,
        Person::UnregisteredScene,
        Person::CameraFollows,
        Person::CameraHangs,
        Person::SameModel,
        Person::Scene,
        Person::CameraHangsBehind,
    ];

    pub fn editor(self) -> Editor {
        let mut e = scene();
        let hang = [
            C::SelectCameraMode,
            C::SetCameraParentModel(Some(CHAIN)),
            C::SetCameraParentBone(3),
        ];
        match self {
            Person::Model => {}
            Person::Unregistered => {
                unregistered(&mut e);
                e.edit_camera_controls(|c| c.distance = -55.0).unwrap();
                apply(&mut e, [C::SetViewOffset([2.0, 3.0]), C::SetEditMode(3)]);
            }
            Person::UnregisteredScene => {
                unregistered(&mut e);
                apply(&mut e, [C::SelectCameraMode]);
                unregistered_scene(&mut e);
            }
            Person::CameraFollows => {
                apply(&mut e, hang);
                e.edit_camera_controls(|c| {
                    c.target = [1.0, 2.0, -40.0];
                    c.distance = -12.0;
                })
                .unwrap();
                apply(
                    &mut e,
                    [
                        C::RegisterGlobalKeys(vec![G::Camera]),
                        C::SelectModel(CHAIN),
                        C::SetFollowCamera(true),
                    ],
                );
                e.pump(200).unwrap();
                unregistered(&mut e);
                apply(&mut e, [C::SelectModel(CHAIN)]);
            }
            Person::CameraHangs => {
                unregistered(&mut e);
                apply(&mut e, hang);
                unregistered_scene(&mut e);
            }
            Person::SameModel => {
                unregistered(&mut e);
                apply(&mut e, [C::SelectModel(IK), C::SelectBones(vec![2])]);
            }
            Person::Scene => apply(&mut e, [C::SelectCameraMode]),
            Person::CameraHangsBehind => {
                apply(&mut e, hang);
                unregistered(&mut e);
                e.edit_camera_controls(|c| {
                    c.distance = -55.0;
                    c.target = [1.0, 2.0, 3.0];
                })
                .unwrap();
                apply(&mut e, [C::SetViewOffset([2.0, 3.0])]);
            }
        }
        pumps(&mut e, 300, 3);
        e
    }

    /// [`Person::editor`] with a key of `IK` to undo and one to redo.
    pub fn with_history(self) -> Editor {
        let mut e = self.editor();
        let p = &e.doc.pmm;
        let (slot, camera_mode) = (p.selected_model_slot, p.settings.options[0] != 0);
        apply(&mut e, [C::SelectModel(IK)]);
        for bone in [1, 3] {
            apply(&mut e, key(bone, [0.5; 3]));
        }
        apply(&mut e, [C::Undo, C::SelectModel(slot)]);
        if camera_mode {
            apply(&mut e, [C::SelectCameraMode]);
        }
        pumps(&mut e, 1000, 5);
        e
    }
}

fn unregistered(e: &mut Editor) {
    apply(
        e,
        [
            C::SelectModel(FACE),
            C::SetMorph {
                morph: 2,
                value: 0.77,
            },
            C::SelectModel(IK),
            C::SelectBones(vec![2]),
            pose(2, [7.0; 3], turn(1.0)),
            C::SetIkEnabled {
                chain: 0,
                on: false,
            },
            select(Track::Bone(1), 20, 40),
            C::Copy,
            C::CopyBonePose,
            C::CopyInterpolationCurve { channel: 3 },
            C::SelectModel(HAIR),
            C::SelectBones(vec![1, 2]),
            pose(1, [3.0; 3], TURN),
            C::SetTrackListScroll(3),
            C::SetTimelineStart(17),
        ],
    );
}

fn unregistered_scene(e: &mut Editor) {
    e.edit_camera_controls(|c| {
        c.distance = -77.0;
        c.target = [5.0, 6.0, 7.0];
    })
    .unwrap();
    let moved = accessory(&e.doc, 1, |a| a.position = [9.0; 3]);
    apply(
        e,
        [
            C::SetLight {
                color: [0.11, 0.22, 0.33],
                direction: [0.0, -1.0, 0.3],
            },
            C::SetSelfShadow {
                mode: 2,
                distance: 0.055,
            },
            C::SetGravityChannel(0, 3.0),
            moved,
            C::SelectAccessory(1),
            select(Track::Global(G::Light), 20, 20),
            C::Copy,
        ],
    );
}

/// An edit that changes something of everything: keys of four models and of the camera, a copy
/// from one model to another, and a new model. Returns its slot.
pub fn large_edit(tx: &mut Tx) -> Result<u8, String> {
    tx.at(Target::Model(IK), 45)?;
    run(tx, key(1, [1.0, 2.0, 3.0]))?;
    run(tx, key(6, [0.1; 3]))?;
    tx.at(Target::Model(HAIR), 30)?;
    run(tx, key(1, [1.0, 2.0, 3.0]))?;
    tx.at(Target::Model(FACE), 30)?;
    let morph = C::SetMorph {
        morph: 1,
        value: 0.9,
    };
    run(tx, [morph, C::RegisterMorphKey(1)])?;
    tx.at(Target::Scene, 30)?;
    let mut camera = tx.doc().camera_controls();
    camera.fov_deg = 50.0;
    let light = C::SetLight {
        color: [0.9; 3],
        direction: [1.0, 0.0, 0.0],
    };
    let register = C::RegisterGlobalKeys(vec![G::Camera, G::Light]);
    run(tx, [camera.into(), light, register])?;
    tx.at(Target::Model(CHAIN), 45)?;
    run(
        tx,
        [
            select(Track::Bone(1), 20, 40),
            select(Track::Display, 40, 40),
            C::Copy,
            C::DeleteSelectedKeys,
        ],
    )?;
    tx.at(Target::Model(IK), 90)?;
    run(tx, [C::Paste])?;
    let new = tx.load_model("chain8.pmx".as_ref())?;
    tx.at(Target::Model(new), 10)?;
    run(tx, key(2, [3.0; 3]))?;
    Ok(new)
}
