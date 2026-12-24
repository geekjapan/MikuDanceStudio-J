//! An agent edits values on screen, someone else does something, and the agent takes its edit
//! back: what is left is what the person did, compared with a twin to which no agent came.

use super::scene::{accessory, Person, CHAIN, FACE, HAIR, IK};
use super::shown::{
    bone, differ, key_at, keys, keys_bone, person_at, person_poses, pose, poses, state, view, Steps,
};
use super::{apply, files, key, run, spread};
use mds_app::editor::Editor;
use mds_app::transact::{Refused, Tx};
use mds_doc::retarget::Target;
use mds_doc::scope::Scope;
use mds_doc::value::Value as V;
use mds_doc::{CameraControls, Command as C, EnglishName, GlobalTrack as G, ModelFlag, ViewOption};

const FACE_VALUE: f32 = 0.9;

fn morph(tx: &mut Tx) -> Result<(), String> {
    tx.here(Some(Target::Model(FACE)))?;
    let value = FACE_VALUE;
    run(tx, [C::SetMorph { morph: 1, value }])
}

fn camera(tx: &mut Tx, distance: f32) -> Result<(), String> {
    tx.here(Some(Target::Scene))?;
    let mut camera = tx.doc().camera_controls();
    camera.distance = distance;
    run(tx, [camera.into()])
}

fn distance(e: &Editor) -> f32 {
    e.doc.camera_controls().distance
}

fn load(e: &mut Editor, file: &str) {
    e.load_model(&files().join(file)).unwrap();
}

fn switch_follow(e: &mut Editor) {
    let on = e.doc.pmm.appearance.follow_camera == 0;
    apply(e, [C::SetFollowCamera(on)]);
}

type Act = fn(&mut Editor);

/// What the way back does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// Leaves the scene as in the twin.
    Open,
    /// Leaves what the person registered of the values.
    Kept,
    /// Changes nothing.
    Closed,
    /// Either of `Open` and `Closed`: the edit registered what the person has not, or took its
    /// place, by the person.
    Either,
}

const ACTS: [(&str, Act); 8] = [
    ("nothing", |_| {}),
    ("another frame", |e| e.seek(50).unwrap()),
    ("another frame and back", |e| {
        e.seek(50).unwrap();
        e.seek(30).unwrap();
    }),
    ("the same values", |e| {
        person_poses(e, IK, 1, 5.0);
        let (morph, value) = (1, 0.12);
        apply(e, [C::SelectModel(FACE), C::SetMorph { morph, value }]);
    }),
    ("other values", |e| {
        person_poses(e, IK, 3, 5.0);
        let (morph, value) = (2, 0.12);
        apply(e, [C::SelectModel(FACE), C::SetMorph { morph, value }]);
    }),
    ("registers them", |e| {
        let bone = [C::SelectBones(vec![1]), C::RegisterBoneKeys];
        apply(e, [C::SelectModel(IK)].into_iter().chain(bone));
        apply(e, [C::SelectModel(FACE), C::RegisterMorphKey(1)]);
    }),
    ("Ctrl+Z", |e| apply(e, [C::SelectModel(IK), C::Undo])),
    ("a camera key", |e| {
        apply(e, [C::SelectCameraMode]);
        e.edit_camera_controls(|c| c.distance = -61.0).unwrap();
        apply(e, [C::RegisterGlobalKeys(vec![G::Camera])]);
    }),
];

const EDITS: [(&str, Steps, [Way; 8]); 3] = {
    use Way::*;
    [
        (
            "values",
            |tx| {
                poses(tx, IK, 1, 9.0)?;
                morph(tx)
            },
            [Open, Open, Open, Closed, Open, Kept, Open, Open],
        ),
        (
            "values and keys",
            |tx| {
                poses(tx, IK, 1, 9.0)?;
                keys_bone(tx, IK, 1, 45, 2.0)?;
                keys_bone(tx, CHAIN, 1, 30, 2.0)?;
                morph(tx)
            },
            [Open, Open, Open, Closed, Open, Closed, Closed, Open],
        ),
        (
            "a pose and its key",
            |tx| {
                poses(tx, IK, 1, 9.0)?;
                tx.here(Some(Target::Model(IK)))?;
                let bones = [C::SelectUnregisteredBones, C::RegisterBoneKeys];
                run(tx, bones.into_iter().chain([C::RegisterDisplayKey]))
            },
            [Open, Either, Either, Closed, Either, Either, Closed, Open],
        ),
    ]
};

/// 3 edits, 8 things that the person does after them, and 2 people.
#[test]
fn what_the_person_did_since_stays() {
    for person in [Person::Model, Person::SameModel] {
        let [mut e, mut twin] = [(); 2].map(|()| person_at(person));
        let start = [e.snapshot(), twin.snapshot()];
        for (edit, steps, ways) in EDITS {
            for ((act, does), way) in ACTS.into_iter().zip(ways) {
                let name = format!("{person:?}, {edit}, {act}");
                for (e, start) in [&mut e, &mut twin].into_iter().zip(&start) {
                    e.restore(start.clone()).unwrap();
                }
                let mut agent = e.connect();
                let revision = e.revision();
                e.transact(&mut agent, steps).unwrap();
                does(&mut e);
                // Without the agent there is nothing that these would do.
                let of_agent = ["registers them", "Ctrl+Z"].contains(&act);
                if !of_agent {
                    does(&mut twin);
                }
                e.revision();
                let before = state(&e);
                let r = e.revert(&mut agent, revision);
                let refused = matches!(r, Err(Refused::Conflict(_)));
                assert!(refused || r == Ok(1), "{name}: {r:?}");
                if refused {
                    assert!([Way::Closed, Way::Either].contains(&way), "{name}: {r:?}");
                    assert!(state(&e) == before, "{name}: changed something");
                    continue;
                }
                assert_ne!(way, Way::Closed, "{name}");
                if way == Way::Kept {
                    assert_eq!(key_at(&e, IK, 1, 30), Some(9.0), "{name}");
                    assert_eq!(bone(&e, IK, 1), (9.0, false), "{name}");
                    let face = &e.doc.pmm.models[usize::from(FACE)];
                    assert_eq!(face.morph_pose[1], FACE_VALUE, "{name}");
                    continue;
                }
                if of_agent {
                    // They went to the model for it, and the morph that they registered is theirs.
                    if act == "registers them" {
                        apply(&mut twin, [C::SelectModel(FACE), C::RegisterMorphKey(1)]);
                    }
                    assert_eq!(bone(&e, IK, 1), bone(&twin, IK, 1), "{name}");
                    assert!(keys(&e.doc) == keys(&twin.doc), "{name}: keys");
                    continue;
                }
                assert!(keys(&e.doc) == keys(&twin.doc), "{name}: keys");
                if edit == "a pose and its key" && act.starts_with("another frame") {
                    // With the key the bones that the person had posed went at the seek, and they
                    // are back as the agent found them.
                    continue;
                }
                assert_eq!(differ(&e.doc, &twin.doc), [""; 0], "{name}");
                for e in [&mut e, &mut twin] {
                    apply(e, [C::SelectModel(IK)]);
                }
                for step in 0..12 {
                    let command = if step < 6 { C::Undo } else { C::Redo };
                    let r = [&mut e, &mut twin].map(|e| e.apply(command.clone()));
                    assert_eq!(r[0], r[1], "{name}: step {step}");
                    assert!(keys(&e.doc) == keys(&twin.doc), "{name}: step {step}");
                }
            }
        }
    }
}

/// Three edits of one agent, back to between them and forth again.
#[test]
fn edits_in_a_row_go_back_one_by_one_and_come_again() {
    let mut e = person_at(Person::Model);
    let start = (keys(&e.doc), view(&e.doc));
    let mut agent = e.connect();
    let steps: [Steps; 3] = [
        |tx| poses(tx, IK, 1, 9.0),
        |tx| poses(tx, IK, 1, 8.0),
        |tx| keys_bone(tx, IK, 2, 30, 1.0),
    ];
    let mut revisions = Vec::new();
    for steps in steps {
        revisions.push(e.revision());
        e.transact(&mut agent, steps).unwrap();
    }
    let last = e.revision();
    assert_eq!(e.revert(&mut agent, revisions[1]), Ok(2));
    assert_eq!(bone(&e, IK, 1), (9.0, true));
    assert_eq!(key_at(&e, IK, 2, 30), None);
    // The way back is an edit too.
    assert_eq!(e.revert(&mut agent, last), Ok(1));
    assert_eq!(bone(&e, IK, 1), (8.0, true));
    assert_eq!(key_at(&e, IK, 2, 30), Some(1.0));
    // Its steps are there again to undo, each on its own.
    apply(&mut e, [C::SelectModel(IK), C::Undo]);
    assert_eq!((bone(&e, IK, 1).0, key_at(&e, IK, 2, 30)), (8.0, None));
    apply(&mut e, [C::Undo]);
    assert_eq!(bone(&e, IK, 1).0, 9.0);
    apply(&mut e, [C::Redo, C::Redo, C::SelectModel(HAIR)]);
    apply(&mut e, [C::SelectBones(vec![0])]);
    assert_eq!(e.revert(&mut agent, revisions[0]), Ok(5));
    assert!(keys(&e.doc) == start.0);
    // Not of bone 3: to do a key again reads the whole pose from the keys, whoever does it.
    let after = view(&e.doc);
    for bone in ["4 bone 1", "4 edited 1", "4 bone 2", "4 edited 2"] {
        assert_eq!(after[bone], start.1[bone]);
    }
}

#[test]
fn what_someone_did_between_two_edits_decides_on_the_way_back() {
    let conflict = Err(Refused::Conflict(vec![Scope::Shown(V::Bone(IK, 1))]));
    let mut e = person_at(Person::Model);
    let start = e.snapshot();

    // The person posed the same bone.
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
    person_poses(&mut e, IK, 1, 5.0);
    e.saw(&mut agent, &[Scope::Shown(V::Bone(IK, 1))]);
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 8.0)).unwrap();
    assert_eq!(e.revert(&mut agent, revision), conflict);
    assert_eq!(bone(&e, IK, 1).0, 8.0);

    // The frame moved: the first pose is gone, and the second goes to the keys of that frame.
    e.restore(start.clone()).unwrap();
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
    e.look(&mut agent, |e| e.seek(50)).unwrap();
    let keyed = bone(&e, IK, 1).0;
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 8.0)).unwrap();
    assert_eq!(e.revert(&mut agent, revision), Ok(2));
    assert_eq!(bone(&e, IK, 1).0, keyed);

    // The agent moved its own view, inside an edit or as the person does.
    for inside in [true, false] {
        e.restore(start.clone()).unwrap();
        let mut agent = e.connect();
        let (revision, at_first) = (e.revision(), distance(&e));
        e.transact(&mut agent, |tx| {
            camera(tx, -12.0)?;
            keys_bone(tx, CHAIN, 1, 45, 2.0)
        })
        .unwrap();
        if !inside {
            let turn = |e: &mut Editor| e.edit_camera_controls(|c| c.distance = -20.0);
            e.look(&mut agent, turn).unwrap();
            let conflict = Err(Refused::Conflict(vec![Scope::Shown(V::Camera)]));
            assert_eq!(e.revert(&mut agent, revision), conflict);
            continue;
        }
        e.transact(&mut agent, |tx| camera(tx, -20.0)).unwrap();
        assert_eq!(e.revert(&mut agent, revision), Ok(2));
        assert_eq!(distance(&e), at_first);
    }
}

/// The person's Ctrl+Z has whole poses: what was taken back must not come from there.
#[test]
fn a_pose_that_was_taken_back_does_not_come_with_ctrl_z() {
    let after: [(&str, Act); 2] = [
        ("poses", |e| person_poses(e, IK, 3, 5.0)),
        ("registers", |e| {
            apply(e, [C::SelectModel(IK), C::SelectBones(vec![3])]);
            apply(e, [C::RegisterBoneKeys]);
        }),
    ];
    for (name, act) in after {
        let [mut e, mut twin] = [(); 2].map(|()| person_at(Person::Model));
        let mut agent = e.connect();
        let revision = e.revision();
        e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
        act(&mut e);
        act(&mut twin);
        assert_eq!(e.revert(&mut agent, revision), Ok(1), "{name}");
        assert_eq!(differ(&e.doc, &twin.doc), [""; 0], "{name}");
        for n in 0..4 {
            let undone = [&mut e, &mut twin].map(|e| e.apply(C::Undo));
            assert_eq!(undone[0], undone[1], "{name}: {n}");
            assert_eq!(differ(&e.doc, &twin.doc), [""; 0], "{name}: {n}");
        }
    }
}

/// Two agents at one model.
#[test]
fn an_agent_takes_back_its_own_pose_beside_another_agent() {
    let mut e = person_at(Person::Model);
    let start = e.snapshot();
    let at_first = [bone(&e, IK, 1), bone(&e, IK, 3)];
    // The first poses a bone, or registers it at the frame of the person.
    let firsts: [Steps; 2] = [
        |tx| poses(tx, IK, 1, 9.0),
        |tx| keys_bone(tx, IK, 1, 30, 9.0),
    ];
    for first in firsts {
        e.restore(start.clone()).unwrap();
        let [mut agent, mut other] = [(); 2].map(|()| e.connect());
        let revision = e.revision();
        e.transact(&mut agent, first).unwrap();
        e.transact(&mut other, |tx| poses(tx, IK, 3, 8.0)).unwrap();
        assert_eq!(e.revert(&mut agent, revision), Ok(1));
        assert_eq!(
            [bone(&e, IK, 1), bone(&e, IK, 3)],
            [at_first[0], (8.0, true)]
        );
        apply(&mut e, [C::SelectModel(IK), C::Undo]);
        assert_eq!([bone(&e, IK, 1), bone(&e, IK, 3)], at_first);
        assert_ne!(key_at(&e, IK, 1, 30), Some(9.0));
    }

    // Both posed the same bone: the later one goes first.
    e.restore(start).unwrap();
    let [mut agent, mut other] = [(); 2].map(|()| e.connect());
    let first = e.revision();
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
    let second = e.revision();
    e.saw(&mut other, &[Scope::Shown(V::Bone(IK, 1))]);
    e.transact(&mut other, |tx| poses(tx, IK, 1, 8.0)).unwrap();
    let conflict = Refused::Conflict(vec![Scope::Shown(V::Bone(IK, 1))]);
    assert_eq!(e.revert(&mut agent, first), Err(conflict));
    assert_eq!(e.revert(&mut other, second), Ok(1));
    assert_eq!(bone(&e, IK, 1), (9.0, true));
    assert_eq!(e.revert(&mut agent, first), Ok(1));
    assert_eq!(bone(&e, IK, 1), at_first[0]);
}

/// What is undone or done again is another state of the same value.
#[test]
fn an_undo_and_redo_of_the_person_leave_the_way_back_open() {
    for steps in [vec![C::Undo], vec![C::Undo, C::Redo]] {
        let mut e = person_at(Person::Model);
        let mut agent = e.connect();
        let (revision, at_first) = (e.revision(), (bone(&e, IK, 1), keys(&e.doc)));
        e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
        apply(&mut e, [C::SelectModel(IK)]);
        for step in &steps {
            apply(&mut e, [step.clone()]);
            e.revision();
        }
        let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 7.0));
        assert!(matches!(r, Err(Refused::Conflict(_))), "{steps:?}: {r:?}");
        assert_eq!(e.revert(&mut agent, revision), Ok(1), "{steps:?}");
        assert!((bone(&e, IK, 1), keys(&e.doc)) == at_first, "{steps:?}");
    }
}

/// Another model takes the slot. An agent that did not see it does not pose it, what it left on
/// the one before does not come onto it, and the person's Ctrl+Z on it has nothing of the other.
#[test]
fn a_model_that_took_the_slot_is_left_alone_on_screen() {
    for file in ["chain8.pmx", "chain8_ik.pmx", "morph4.pmx"] {
        for looked in [false, true] {
            let name = format!("{file}, looked {looked}");
            let mut e = person_at(Person::Model);
            let mut agent = e.connect();
            let revision = e.revision();
            e.transact(&mut agent, |tx| poses(tx, IK, 6, 9.0)).unwrap();
            apply(&mut e, [C::DeleteModel(IK)]);
            if looked {
                e.revision();
            }
            load(&mut e, file);
            assert_eq!(e.doc.pmm.selected_model_slot, IK, "{name}");
            let mut before = view(&e.doc);
            let there = e.transact(&mut agent, |tx| {
                tx.here(Some(Target::Model(IK)))?;
                run(
                    tx,
                    [
                        C::SetMorph {
                            morph: 0,
                            value: 0.5,
                        },
                        pose(0, 9.0),
                    ],
                )
            });
            let conflict = matches!(&there, Err(Refused::Conflict(scopes))
                if scopes.contains(&Scope::Model(IK)));
            assert!(conflict, "{name}: {there:?}");
            assert_eq!(e.revert(&mut agent, revision), Ok(1), "{name}");
            let mut after = view(&e.doc);
            assert_eq!(before, after, "{name}");
            let undone = e.apply(C::Undo);
            assert!(undone.is_err(), "{name}: {undone:?}");
            e.pump(9000).unwrap();
            // Who read a value of it knows which model it is.
            let value = Scope::Shown(V::Bone(IK, 0));
            e.saw(&mut agent, &[value]);
            before = view(&e.doc);
            e.transact(&mut agent, |tx| poses(tx, IK, 0, 9.0)).unwrap();
            assert_eq!(bone(&e, IK, 0), (9.0, true), "{name}");
            let back = e.revision() - 1;
            assert_eq!(e.revert(&mut agent, back), Ok(1), "{name}");
            after = view(&e.doc);
            assert_eq!(before, after, "{name}");
        }
    }
}

/// The new model stands by chance where the agent left the one before.
#[test]
fn a_new_model_that_shows_the_value_of_an_edit_keeps_it() {
    let rest = |rotation| C::SetBonePose {
        bone: 6,
        translation: [0.0; 3],
        rotation,
    };
    let mut e = person_at(Person::Model);
    person_poses(&mut e, IK, 6, 3.0);
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| {
        tx.here(Some(Target::Model(IK)))?;
        run(tx, [rest([0.0, 0.0, 0.0, 1.0])])
    })
    .unwrap();
    apply(&mut e, [C::DeleteModel(IK)]);
    load(&mut e, "chain8.pmx");
    assert_eq!(bone(&e, IK, 6), (0.0, false));
    assert_eq!(e.revert(&mut agent, revision), Ok(1));
    assert_eq!(bone(&e, IK, 6), (0.0, false));
}

/// The agent poses a model and deletes it, or loads one and poses it.
#[test]
fn a_model_that_an_agent_posed_comes_and_goes_with_its_pose() {
    let mut e = person_at(Person::Model);
    let (at_first, before) = (bone(&e, IK, 1), e.doc.clone());
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
    let delete = |tx: &mut Tx| run(tx, [C::DeleteModel(IK)]);
    e.transact(&mut agent, delete).unwrap();
    assert_eq!(e.revert(&mut agent, revision), Ok(2));
    assert_eq!(bone(&e, IK, 1), at_first);
    e.pump(9000).unwrap();
    // The ring is that of the person: their undone step is there to redo.
    apply(&mut e, [C::SelectModel(IK), C::Redo, C::Undo, C::Undo]);
    assert_eq!(e.apply(C::Undo).is_ok(), {
        let mut twin = person_at(Person::Model);
        apply(&mut twin, [C::SelectModel(IK), C::Undo]);
        twin.apply(C::Undo).is_ok()
    });

    let mut e = person_at(Person::Model);
    let mut agent = e.connect();
    let revision = e.revision();
    let new = e.transact(&mut agent, |tx| {
        let slot = tx.load_model(&files().join("chain8.pmx"))?;
        poses(tx, slot, 1, 4.0)?;
        Ok(slot)
    });
    assert_eq!(bone(&e, new.unwrap(), 1), (4.0, true));
    assert_eq!(e.revert(&mut agent, revision), Ok(1));
    assert_eq!(e.doc.pmm.models.len(), before.pmm.models.len());
    assert!(keys(&e.doc) == keys(&before));
}

#[test]
fn another_project_takes_the_values_on_screen_with_it() {
    let mut e = person_at(Person::Model);
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
    let other = Editor::open(&files().join("swing600.pmm")).unwrap();
    e.adopt(other).unwrap();
    let r = e.revert(&mut agent, revision);
    assert!(matches!(r, Err(Refused::Failed(_))), "{r:?}");
    let r = e.transact(&mut agent, |tx| poses(tx, HAIR, 6, 9.0));
    assert!(matches!(r, Err(Refused::Conflict(_))), "{r:?}");
    assert_eq!(bone(&e, HAIR, 6), (0.0, false));
}

/// The playback takes the values on screen away, in whichever mode the person is, and leaves
/// them at the frame where it stops.
#[test]
fn a_playback_between_leaves_nothing_of_a_pose() {
    let modes: [(&str, Act); 3] = [
        ("model mode", |_| {}),
        ("camera mode", |e| apply(e, [C::SelectCameraMode])),
        ("camera follow", |e| apply(e, [C::SetFollowCamera(true)])),
    ];
    let play = |e: &mut Editor, to_playhead: bool| {
        (e.options.from_current, e.options.stop_at_playhead) = (true, to_playhead);
        e.toggle_play(10_000).unwrap();
        for i in 0..12 {
            e.pump(10_000 + i * 33).unwrap();
        }
    };
    for person in [Person::Model, Person::SameModel] {
        for (mode, goes) in modes {
            for to_playhead in [false, true] {
                let name = format!("{person:?}, {mode}, to the playhead {to_playhead}");
                let [mut e, mut twin] = [(); 2].map(|()| person_at(person));
                goes(&mut e);
                goes(&mut twin);
                let mut agent = e.connect();
                let revision = e.revision();
                e.transact(&mut agent, |tx| {
                    poses(tx, IK, 1, 9.0)?;
                    camera(tx, -12.0)?;
                    keys_bone(tx, CHAIN, 1, 45, 2.0)
                })
                .unwrap();
                play(&mut e, to_playhead);
                play(&mut twin, to_playhead);
                let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 1.0));
                assert_eq!(r, Err(Refused::Busy), "{name}");
                assert_eq!(e.revert(&mut agent, revision), Err(Refused::Busy), "{name}");
                for e in [&mut e, &mut twin] {
                    e.toggle_play(10_500).unwrap();
                }
                assert_eq!(e.current_frame(), twin.current_frame(), "{name}");
                let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0));
                assert!(matches!(r, Err(Refused::Conflict(_))), "{name}: {r:?}");
                assert_eq!(e.revert(&mut agent, revision), Ok(1), "{name}");
                assert_eq!(bone(&e, IK, 1), bone(&twin, IK, 1), "{name}");
                assert_eq!(distance(&e), distance(&twin), "{name}");
                assert!(keys(&e.doc) == keys(&twin.doc), "{name}");
            }
        }
    }
}

/// The person switches what the camera and the light follow after an agent wrote them.
#[test]
fn the_camera_goes_back_in_whichever_mode_the_person_is() {
    let acts: [(&str, Act); 6] = [
        ("nothing", |_| {}),
        ("follow", switch_follow),
        ("follow twice", |e| {
            switch_follow(e);
            switch_follow(e);
        }),
        ("camera mode and back", |e| {
            apply(e, [C::SelectCameraMode, C::SelectModel(IK)])
        }),
        ("camera mode", |e| apply(e, [C::SelectCameraMode])),
        ("another model", |e| apply(e, [C::SelectModel(CHAIN)])),
    ];
    for person in [
        Person::Model,
        Person::Unregistered,
        Person::UnregisteredScene,
        Person::CameraFollows,
        Person::Scene,
    ] {
        for (act, does) in acts {
            let name = format!("{person:?}, {act}");
            let [mut e, mut twin] = [(); 2].map(|()| person_at(person));
            let mut agent = e.connect();
            let revision = e.revision();
            e.transact(&mut agent, |tx| {
                camera(tx, -12.0)?;
                let (color, direction) = ([0.3; 3], [1.0, 0.0, 0.0]);
                run(tx, [C::SetLight { color, direction }])
            })
            .unwrap();
            does(&mut e);
            does(&mut twin);
            assert_eq!(e.revert(&mut agent, revision), Ok(1), "{name}");
            assert_eq!(differ(&e.doc, &twin.doc), [""; 0], "{name}");
        }
    }
}

/// The view that an agent gave goes back in every mode, with each center, wherever the person went
/// since. What they moved themselves stays, and what the agent wrote of it is a conflict.
#[test]
fn the_view_goes_back_in_whichever_mode_the_person_is() {
    fn turn(tx: &mut Tx, change: fn(&mut CameraControls)) -> Result<(), String> {
        let mut camera = tx.doc().camera_controls();
        change(&mut camera);
        run(tx, [camera.into()])
    }
    fn view(tx: &mut Tx, command: C) -> Result<(), String> {
        tx.view(command).map_err(|e| e.to_string())
    }
    fn selected(e: &Editor) -> &mds_formats::pmm::Model {
        let slot = e.doc.pmm.selected_model_slot;
        let mut models = e.doc.pmm.models.iter();
        models.find(|m| m.slot == slot).unwrap()
    }
    const PAN: [f32; 2] = [7.0, 8.0];
    let acts: [(&str, Act); 11] = [
        ("nothing", |_| {}),
        ("another frame", |e| e.seek(50).unwrap()),
        ("the edit again elsewhere", |e| e.seek(50).unwrap()),
        ("another frame and back", |e| {
            e.seek(50).unwrap();
            e.seek(30).unwrap();
        }),
        ("camera mode", |e| apply(e, [C::SelectCameraMode])),
        ("camera mode and back", |e| {
            apply(e, [C::SelectCameraMode, C::SelectModel(IK)])
        }),
        ("follow twice", |e| {
            switch_follow(e);
            switch_follow(e);
        }),
        ("pan", |e| apply(e, [C::SetViewOffset(PAN)])),
        // The center is elsewhere then, and the view stays until the frame changes.
        ("another bone", |e| {
            let bone = u32::from(selected(e).selection.selected_bone != 3) * 3;
            apply(e, [C::SelectBones(vec![bone])]);
        }),
        ("the bone moves", |e| {
            let bone = selected(e).selection.selected_bone.max(0) as u32;
            apply(e, [pose(0, 4.0), pose(bone, 9.0)]);
        }),
        ("another model", |e| {
            let slot = if selected(e).slot == IK { HAIR } else { IK };
            apply(e, [C::SelectModel(slot)]);
        }),
    ];
    let edits: [(&str, Steps); 9] = [
        ("key", |tx| {
            tx.at(Target::Scene, 30)?;
            turn(tx, |c| c.rotation[1] = 0.5)?;
            run(tx, [C::RegisterGlobalKeys(vec![G::Camera])])?;
            tx.here(None)?;
            turn(tx, |c| c.rotation[1] = 0.5)
        }),
        ("view angle", |tx| turn(tx, |c| c.fov_deg = 50.0)),
        ("rotation", |tx| turn(tx, |c| c.rotation[1] = 0.5)),
        ("distance", |tx| turn(tx, |c| c.distance = -80.0)),
        ("offset", |tx| view(tx, C::SetViewOffset([5.0, 6.0]))),
        ("preset", |tx| view(tx, C::NumpadViewPreset(6))),
        ("no center", |tx| view(tx, C::SetCameraReference(0))),
        ("the model", |tx| view(tx, C::SetCameraReference(1))),
        ("the bone", |tx| view(tx, C::SetCameraReference(2))),
    ];
    let persons: [(Person, Act); 8] = [
        (Person::Model, |_| {}),
        (Person::Unregistered, |_| {}),
        (Person::CameraHangsBehind, |_| {}),
        (Person::Model, switch_follow),
        // The camera hangs on the model that is selected, and then on another one.
        (Person::CameraFollows, |_| {}),
        (Person::CameraFollows, |e| apply(e, [C::SelectModel(IK)])),
        (Person::Scene, |_| {}),
        (Person::CameraFollows, |e| apply(e, [C::SelectCameraMode])),
    ];
    let of = |p| [0, 1, 2].map(|c| (p, c));
    let mut wrong = Vec::new();
    for ((person, other), center) in persons.into_iter().flat_map(of) {
        let [mut e, mut twin] = [(); 2].map(|()| person_at(person));
        other(&mut e);
        apply(&mut e, [C::SetCameraReference(center)]);
        if e.doc.pmm.appearance.follow_camera != 0 {
            // The view stands where the keys have it with that center.
            e.seek(50).unwrap();
            e.seek(30).unwrap();
        }
        let start = e.snapshot();
        let p = &e.doc.pmm;
        let camera_mode = p.settings.options[0] != 0;
        let follows = p.appearance.follow_camera != 0;
        let (from, name) = (p.selected_model_slot, format!("{person:?} {follows}"));
        let place = |e: &Editor| {
            let (p, a) = (&e.doc.pmm, &e.doc.pmm.appearance);
            let at = p.camera_state[3..5].to_vec();
            (at, a.camera_attachment_basis, a.suppress_camera_transform)
        };
        let at_first = place(&e);
        for (edit, steps) in edits {
            for (act, does) in acts {
                let in_model_mode = ["pan", "another bone", "the bone moves", "another model"];
                if camera_mode && (edit == "offset" || in_model_mode.contains(&act)) {
                    continue;
                }
                let name = format!("{name} on {from}, center {center}, {edit}, {act}");
                e.restore(start.clone()).unwrap();
                twin.restore(start.clone()).unwrap();
                e.pump(0).unwrap();
                twin.pump(0).unwrap();
                let mut agent = e.connect();
                let revision = e.revision();
                let done = e.transact(&mut agent, |tx| {
                    tx.here(None)?;
                    steps(tx)
                });
                done.unwrap();
                // Without a parent that is selected the offset is the person's.
                let own = !follows || !e.doc.camera_follows_selected_model(false);
                let moved = own && place(&e) != at_first;
                does(&mut e);
                // Where the keys take the view depends on the pose of the frame before: there it is
                // as if the person had gone the same way.
                let center_of = |e: &Editor| e.doc.pmm.timeline.camera_reference_mode;
                // The camera of camera mode becomes the view, and then it is no longer the same.
                let writes =
                    ["key", "view angle", "rotation", "distance", "preset"].contains(&edit);
                let through_keys = ["camera mode and back", "follow twice"].contains(&act);
                let kept = camera_mode && writes || edit == "key" && !follows;
                if kept && through_keys {
                    continue;
                }
                // The view comes from the keys again when the model that the camera hangs on goes
                // out of the selection.
                let on_keys = act == "another model" && from == CHAIN;
                let stays = in_model_mode.contains(&act) && !on_keys;
                let theirs = !camera_mode && !stays && center_of(&e) != center;
                if theirs && act != "nothing" && follows {
                    apply(&mut twin, [C::SetCameraReference(center_of(&e))]);
                    does(&mut twin);
                    twin.pump(0).unwrap();
                    apply(&mut twin, [C::SetCameraReference(center)]);
                } else {
                    does(&mut twin);
                }
                e.pump(0).unwrap();
                if act == "the edit again elsewhere" {
                    e.saw(&mut agent, &[V::Camera, V::View].map(Scope::Shown));
                    let done = e.transact(&mut agent, |tx| {
                        tx.here(None)?;
                        steps(tx)
                    });
                    done.unwrap();
                }
                let r = e.revert(&mut agent, revision);
                if act == "pan" && moved {
                    let conflict = Err(Refused::Conflict(vec![Scope::Shown(V::View)]));
                    if r != conflict {
                        wrong.push(format!("{name}: {r:?}"));
                    }
                    continue;
                }
                // The way over another center rounds.
                let mut doc = e.doc.clone();
                let (state, want) = (&mut doc.pmm.camera_state, &twin.doc.pmm.camera_state);
                if spread(state, want) <= 1e-4 {
                    *state = *want;
                }
                let differ = differ(&doc, &twin.doc);
                let same = doc.save().unwrap() == twin.doc.save().unwrap();
                if r.is_err() || !differ.is_empty() || !same {
                    wrong.push(format!("{name}: {r:?} {differ:?} {same}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The person sees a camera key of the agent when it turns their view, and both edits go back at
/// once: the camera is as if that key had never been there.
#[test]
fn a_view_turned_on_a_key_that_goes_does_not_keep_it() {
    type Turn = fn(&mut CameraControls);
    let turns: [(&str, Option<Turn>); 3] = [
        ("preset", None),
        ("rotation", Some(|c| c.rotation[0] = 0.25)),
        ("view angle", Some(|c| c.fov_deg = 50.0)),
    ];
    for person in [Person::Model, Person::CameraFollows] {
        for frame in [45, 50] {
            for (turn, change) in turns {
                let name = format!("{person:?}, {frame}, {turn}");
                let [mut e, mut twin] = [(); 2].map(|()| {
                    let mut e = person_at(person);
                    apply(&mut e, [C::SetFollowCamera(true), C::SetCameraReference(0)]);
                    e.seek(30).unwrap();
                    e
                });
                let mut agent = e.connect();
                let revision = e.revision();
                e.transact(&mut agent, |tx| {
                    tx.at(Target::Scene, 50)?;
                    let mut camera = tx.doc().camera_controls();
                    (camera.rotation[1], camera.distance) = (0.5, -77.0);
                    run(tx, [camera.into(), C::RegisterGlobalKeys(vec![G::Camera])])
                })
                .unwrap();
                e.seek(frame).unwrap();
                twin.seek(frame).unwrap();
                assert_ne!(
                    e.doc.camera_controls(),
                    twin.doc.camera_controls(),
                    "{name}"
                );
                e.saw(&mut agent, &[V::Camera, V::View].map(Scope::Shown));
                e.transact(&mut agent, |tx| {
                    tx.here(None)?;
                    let mut camera = tx.doc().camera_controls();
                    match change {
                        Some(change) => {
                            change(&mut camera);
                            run(tx, [camera.into()])
                        }
                        None => tx.view(C::NumpadViewPreset(6)).map_err(|e| e.to_string()),
                    }
                })
                .unwrap();
                assert_eq!(e.revert(&mut agent, revision), Ok(2), "{name}");
                let shown = [&e, &twin].map(|e| e.doc.camera_controls());
                assert_eq!(shown[0], shown[1], "{name}");
            }
        }
    }
}

/// An edit of a setting that a save keeps is counted, and goes back to the same bytes.
#[test]
fn every_setting_of_an_edit_is_counted_and_goes_back() {
    let reversed: Vec<u8> = (0..8).rev().collect();
    let mut settings: Vec<(Option<u8>, C)> = Vec::new();
    for on in [false, true] {
        for option in [
            ViewOption::Information,
            ViewOption::CoordinateAxis,
            ViewOption::GroundShadow,
            ViewOption::GroundShadowTransparency,
            ViewOption::SelfShadow,
            ViewOption::BlackBackground,
        ] {
            settings.push((None, C::SetViewOption { option, on }));
        }
        for flag in [ModelFlag::Shadow, ModelFlag::AddBlend] {
            settings.push((Some(IK), C::SetModelFlag { flag, on }));
        }
        settings.extend([
            (None, C::SetFloorVisible(on)),
            (None, C::SetPhysicsCheckbox(on)),
            (None, C::SetAccessoryAdditive(on)),
        ]);
    }
    let (slot, name) = (0, "zz".to_string());
    let (text, of) = ("x".to_string(), EnglishName::Model);
    settings.extend([
        (None, C::SetOutlineColor([1, 2, 3])),
        (None, C::SetCaptureMode(1)),
        (None, C::RenameAccessory { slot, name }),
        (None, C::SetAccessoryOrder(vec![1, 0])),
        (None, C::SetAccessoryRenderSplit(1)),
        (None, C::SetModelDrawOrder(reversed.clone())),
        (None, C::SetModelCalcOrder(reversed)),
        (Some(IK), C::SetEnglishName { name: of, text }),
        (None, C::DeleteAccessory(0)),
        (None, C::ShowBackgroundMovie(false)),
        (None, C::ShowBackgroundPicture(false)),
    ]);
    for person in [Person::Model, Person::Unregistered, Person::SameModel] {
        let mut e = person_at(person);
        let (before, bytes) = (e.doc.clone(), e.doc.save().unwrap());
        for (model, command) in &settings {
            let name = format!("{person:?}, {command:?}");
            let mut agent = e.connect();
            let revision = e.revision();
            e.transact(&mut agent, |tx| {
                if let Some(slot) = model {
                    tx.at(Target::Model(*slot), 30)?;
                }
                run(tx, [command.clone()])
            })
            .unwrap();
            let counted = e.revision() != revision;
            assert!(counted || e.doc.save().unwrap() == bytes, "{name}");
            let back = e.revert(&mut agent, revision);
            assert_eq!(back, Ok(usize::from(counted)), "{name}");
            assert!(e.doc.save().unwrap() == bytes, "{name}: goes back");
            assert_eq!(differ(&e.doc, &before), [""; 0], "{name}");
        }
    }
}

/// An accessory in the place of the one that the agent moved, also when it is the same file.
#[test]
fn an_accessory_that_took_the_slot_is_left_alone_on_screen() {
    for path in ["C:\\b\\cube.x", "C:\\a\\cube.x"] {
        let mut e = person_at(Person::Model);
        assert_eq!(e.doc.pmm.accessories[0].path.text, "C:\\a\\cube.x");
        let mut agent = e.connect();
        let revision = e.revision();
        e.transact(&mut agent, |tx| {
            tx.here(Some(Target::Accessory(0)))?;
            let moved = accessory(tx.doc(), 0, |a| a.position = [7.0; 3]);
            run(tx, [moved])
        })
        .unwrap();
        let (path, data) = (path.into(), super::read("cube.x"));
        apply(
            &mut e,
            [C::DeleteAccessory(0), C::LoadAccessory { path, data }],
        );
        let moved = accessory(&e.doc, 0, |a| a.position = [7.0; 3]);
        apply(&mut e, [moved]);
        let before = view(&e.doc);
        assert_eq!(e.revert(&mut agent, revision), Ok(1));
        assert_eq!(view(&e.doc), before);
    }
}

/// Another accessory comes into the slot, seen between or not. Who has not read it does not move
/// it, and who loads one has.
#[test]
fn an_accessory_that_an_agent_did_not_see_is_not_moved() {
    let load = |tx: &mut Tx| {
        let (path, data) = ("C:\\b\\other.x".into(), super::read("cube.x"));
        run(tx, [C::LoadAccessory { path, data }])
    };
    let moves = |tx: &mut Tx| {
        tx.here(Some(Target::Accessory(0)))?;
        let moved = accessory(tx.doc(), 0, |a| a.position = [7.0; 3]);
        run(tx, [moved])
    };
    let at = |e: &Editor| {
        e.doc
            .pmm
            .accessories
            .iter()
            .find(|a| a.slot == 0)
            .unwrap()
            .state
            .position
    };
    for looked in [false, true] {
        let mut e = person_at(Person::Model);
        let [mut agent, mut other] = [(); 2].map(|()| e.connect());
        apply(&mut e, [C::DeleteAccessory(0)]);
        if looked {
            e.revision();
        }
        e.saw(&mut other, &[Scope::Objects, Scope::Accessory(0)]);
        e.transact(&mut other, load).unwrap();
        let conflict = Refused::Conflict(vec![Scope::Shown(V::Accessory(0))]);
        let r = e.transact(&mut agent, moves);
        assert_eq!((r, at(&e)), (Err(conflict), [0.0; 3]), "{looked}");
        let revision = e.revision();
        e.transact(&mut other, moves).unwrap();
        assert_eq!(at(&e), [7.0; 3], "{looked}");
        assert_eq!(e.revert(&mut other, revision), Ok(1), "{looked}");
        e.saw(&mut agent, &[Scope::Shown(V::Accessory(0))]);
        e.transact(&mut agent, moves).unwrap();
        assert_eq!(at(&e), [7.0; 3], "{looked}");
    }
}

/// Nor does it learn of the other accessory when it moves the frame itself, until it asks.
#[test]
fn to_look_around_is_no_look_at_an_accessory_that_came() {
    let moves = |tx: &mut Tx| {
        tx.here(Some(Target::Accessory(0)))?;
        let moved = accessory(tx.doc(), 0, |a| a.position = [7.0; 3]);
        run(tx, [moved])
    };
    let at = |e: &Editor| {
        let mut accessories = e.doc.pmm.accessories.iter();
        let a = accessories.find(|a| a.slot == 0).unwrap();
        a.state.position
    };
    let shown = Scope::Shown(V::Accessory(0));
    let another = |e: &mut Editor| {
        let (path, data) = ("C:\\b\\other.x".into(), super::read("cube.x"));
        apply(e, [C::DeleteAccessory(0), C::LoadAccessory { path, data }]);
    };
    let project = |e: &mut Editor| e.adopt(person_at(Person::Scene)).unwrap();
    // The model mode moves the accessories only when the camera follows the bone.
    for who in [Person::Scene, Person::CameraFollows] {
        for (comes, does) in [("another", another as Act), ("a project", project)] {
            for reads in [shown, Scope::Accessory(0), Scope::Objects] {
                let name = format!("{who:?}, {comes}, reads {reads:?}");
                let mut e = person_at(who);
                let mut agent = e.connect();
                e.saw(&mut agent, &[Scope::Objects, Scope::Accessory(0), shown]);
                does(&mut e);
                apply(&mut e, [C::SelectCameraMode]);
                e.seek(50).unwrap();
                let moved = accessory(&e.doc, 0, |a| a.position = [2.0; 3]);
                let register = C::RegisterGlobalKeys(vec![G::Accessory(0)]);
                apply(&mut e, [moved, register]);
                e.seek(30).unwrap();
                for frame in [50, 30, 50] {
                    e.look(&mut agent, |e| e.seek(frame)).unwrap();
                    let was = at(&e);
                    let conflict = Err(Refused::Conflict(vec![shown]));
                    assert_eq!(e.transact(&mut agent, moves), conflict, "{name}");
                    assert_eq!(at(&e), was, "{name}");
                }
                // Once it knows which one is there, its own steps are in its way no more.
                e.saw(&mut agent, &[reads]);
                e.look(&mut agent, |e| e.seek(30)).unwrap();
                assert_eq!(e.transact(&mut agent, moves), Ok(()), "{name}");
                assert_eq!(at(&e), [7.0; 3], "{name}");
            }
        }
    }
}

/// Without a key of its own a person's pose is all there is of it.
#[test]
fn the_persons_pose_that_an_agent_registered_is_unregistered_again() {
    let mut e = person_at(Person::SameModel);
    let posed = bone(&e, IK, 2);
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| {
        tx.here(Some(Target::Model(IK)))?;
        run(tx, [C::SelectUnregisteredBones, C::RegisterBoneKeys])
    })
    .unwrap();
    assert_eq!((posed, bone(&e, IK, 2)), ((7.0, true), (7.0, false)));
    assert_eq!(key_at(&e, IK, 2, 30), Some(7.0));
    assert_eq!(e.revert(&mut agent, revision), Ok(1));
    assert_eq!((bone(&e, IK, 2), key_at(&e, IK, 2, 30)), (posed, None));
    // A key of the person at another place is theirs.
    apply(&mut e, [C::SelectModel(IK)]);
    apply(&mut e, key(2, [1.0; 3]));
    assert_eq!(key_at(&e, IK, 2, 30), Some(1.0));
}

/// What an agent deleted comes back with the values that the person had not registered.
#[test]
fn what_an_edit_deleted_comes_back_as_it_was_on_screen() {
    for person in [Person::Model, Person::SameModel, Person::UnregisteredScene] {
        for posed in [false, true] {
            let name = format!("{person:?}, posed before {posed}");
            let mut e = person_at(person);
            person_poses(&mut e, IK, 3, 7.0);
            let moved = accessory(&e.doc, 0, |a| a.position = [7.0; 3]);
            apply(&mut e, [moved, C::SelectModel(CHAIN)]);
            let before = e.doc.clone();
            let mut agent = e.connect();
            let revision = e.revision();
            if posed {
                e.transact(&mut agent, |tx| {
                    poses(tx, IK, 1, 9.0)?;
                    poses(tx, IK, 3, 9.0)?;
                    tx.here(Some(Target::Accessory(0)))?;
                    let moved = accessory(tx.doc(), 0, |a| a.position = [9.0; 3]);
                    run(tx, [moved])
                })
                .unwrap();
            }
            e.transact(&mut agent, |tx| {
                run(tx, [C::DeleteModel(IK), C::DeleteAccessory(0)])
            })
            .unwrap();
            let back = e.revert(&mut agent, revision);
            assert_eq!(back, Ok(1 + usize::from(posed)), "{name}");
            assert_eq!(bone(&e, IK, 3), (7.0, true), "{name}");
            let mut other = differ(&e.doc, &before);
            // As after a load, its first bone is the one that is selected.
            other.retain(|n| !n.contains(" select"));
            assert_eq!(other, [""; 0], "{name}");
            assert!(keys(&e.doc) == keys(&before), "{name}");
        }
    }
    // At another frame they would have gone.
    let mut e = person_at(Person::Model);
    person_poses(&mut e, IK, 3, 7.0);
    let mut agent = e.connect();
    let revision = e.revision();
    let delete = |tx: &mut Tx| run(tx, [C::DeleteModel(IK)]);
    e.transact(&mut agent, delete).unwrap();
    e.seek(50).unwrap();
    assert_eq!(e.revert(&mut agent, revision), Ok(1));
    assert_ne!(bone(&e, IK, 3).0, 7.0);
}

/// The same steps to undo and redo as in the twin, with the same poses and keys.
fn walk(e: &mut Editor, twin: &mut Editor, steps: impl IntoIterator<Item = C>, name: &str) {
    for (n, step) in steps.into_iter().enumerate() {
        let r = [&mut *e, &mut *twin].map(|e| e.apply(step.clone()));
        assert_eq!(r[0], r[1], "{name}: {n}, {step:?}");
        let mut names = differ(&e.doc, &twin.doc);
        // It goes by the last selected bone, which a model that came back has not.
        names.retain(|n| n != "camera offset");
        assert_eq!(names, [""; 0], "{name}: {n}, {step:?}");
        assert!(keys(&e.doc) == keys(&twin.doc), "{name}: {n}, {step:?}");
    }
}

/// `names` without the selection: a model that comes back has its first bone selected, and the
/// person is no longer at it.
fn but_for_the_selection(mut names: Vec<String>) -> Vec<String> {
    names.retain(|n| !n.contains(" select") && !["mode", "frame"].contains(&n.as_str()));
    names
}

/// The agent itself puts another model into the slot, with fewer bones or as many, and goes back
/// once and again.
#[test]
fn a_model_that_an_agent_replaced_comes_back_as_it_was() {
    for person in [Person::Model, Person::SameModel] {
        for file in ["morph4.pmx", "chain8.pmx", "chain8_ik.pmx"] {
            for (posed, between) in [(false, false), (true, false), (true, true)] {
                let name = format!("{person:?}, {file}, posed {posed}, between {between}");
                let mut e = person_at(person);
                let before = e.doc.clone();
                let as_before = |e: &Editor, when: &str| {
                    let other = but_for_the_selection(differ(&e.doc, &before));
                    assert_eq!(other, [""; 0], "{name}, {when}");
                    assert!(keys(&e.doc) == keys(&before), "{name}, {when}");
                };
                let mut agent = e.connect();
                let first = e.revision();
                e.transact(&mut agent, |tx| {
                    run(tx, [C::DeleteModel(IK)])?;
                    assert_eq!(tx.load_model(&files().join(file))?, IK);
                    match posed {
                        true => poses(tx, IK, 1, 192.0),
                        false => Ok(()),
                    }
                })
                .unwrap();
                let second = e.revision();
                assert_eq!(e.revert(&mut agent, first), Ok(1), "{name}");
                as_before(&e, "once");
                if between {
                    e.transact(&mut agent, |tx| poses(tx, CHAIN, 1, 5.0))
                        .unwrap();
                    assert_eq!(e.revert(&mut agent, second), Ok(2), "{name}");
                    assert_eq!(bone(&e, IK, 1), (192.0, true), "{name}");
                }
                let count = if between { 4 } else { 2 };
                assert_eq!(e.revert(&mut agent, first), Ok(count), "{name}");
                as_before(&e, "again");
                e.pump(9000).unwrap();
                let mut twin = person_at(person);
                for e in [&mut e, &mut twin] {
                    apply(e, [C::SelectModel(IK), C::SelectBones(Vec::new())]);
                }
                walk(&mut e, &mut twin, vec![C::Undo; 3], &name);
            }
        }
    }
}

/// The agent poses the new model more than once, and takes that back before the model.
#[test]
fn the_poses_of_a_model_that_goes_again_do_not_come_onto_the_one_before() {
    for (slot, file, bone) in [(IK, "chain8.pmx", 1), (FACE, "chain8.pmx", 5)] {
        let mut e = person_at(Person::Model);
        let before = e.doc.clone();
        let mut agent = e.connect();
        let first = e.revision();
        e.transact(&mut agent, |tx| {
            run(tx, [C::DeleteModel(slot)])?;
            tx.load_model(&files().join(file))?;
            poses(tx, slot, bone, 117.0)
        })
        .unwrap();
        let second = e.revision();
        e.transact(&mut agent, |tx| {
            poses(tx, slot, bone, 147.0)?;
            keys_bone(tx, slot, 0, 45, 2.0)
        })
        .unwrap();
        assert_eq!(e.revert(&mut agent, second), Ok(1), "{file}");
        assert_eq!(e.revert(&mut agent, first), Ok(3), "{file}");
        let other = but_for_the_selection(differ(&e.doc, &before));
        assert_eq!(other, [""; 0], "{file}");
        assert!(keys(&e.doc) == keys(&before), "{file}");
    }
}

/// The same bone of both models that were in the slot, back one edit at a time.
#[test]
fn a_pose_goes_back_after_one_on_the_model_that_took_the_slot() {
    for others_swap in [false, true] {
        let mut e = person_at(Person::Model);
        let before = e.doc.clone();
        let [mut agent, mut other] = [(); 2].map(|()| e.connect());
        let swap = |tx: &mut Tx| {
            run(tx, [C::DeleteModel(CHAIN)])?;
            tx.load_model(&files().join("chain8.pmx")).map(|_| ())
        };
        let first = e.revision();
        e.transact(&mut agent, |tx| poses(tx, CHAIN, 3, 102.0))
            .unwrap();
        let second = e.revision();
        if others_swap {
            e.saw(&mut other, &[Scope::Shown(V::Bone(CHAIN, 3))]);
            e.transact(&mut other, swap).unwrap();
            e.saw(&mut agent, &[Scope::Objects]);
        } else {
            e.transact(&mut agent, swap).unwrap();
        }
        let third = e.revision();
        e.transact(&mut agent, |tx| poses(tx, CHAIN, 3, 199.0))
            .unwrap();
        assert_eq!(e.revert(&mut agent, third), Ok(1));
        if others_swap {
            assert_eq!(e.revert(&mut other, second), Ok(1));
        } else {
            assert_eq!(e.revert(&mut agent, second), Ok(3));
        }
        assert_eq!(bone(&e, CHAIN, 3), (102.0, true));
        let count = if others_swap { 3 } else { 5 };
        assert_eq!(e.revert(&mut agent, first), Ok(count));
        let other = but_for_the_selection(differ(&e.doc, &before));
        assert_eq!(other, [""; 0], "by another {others_swap}");
        assert!(keys(&e.doc) == keys(&before));
    }
}

/// Deleted, brought back and deleted again: it comes back as the last deletion found it.
#[test]
fn a_model_that_an_agent_deleted_twice_comes_back_as_it_was_last() {
    let mut e = person_at(Person::Model);
    person_poses(&mut e, IK, 3, 7.0);
    let mut agent = e.connect();
    let first = e.revision();
    let delete = |tx: &mut Tx| run(tx, [C::DeleteModel(IK)]);
    e.transact(&mut agent, delete).unwrap();
    assert_eq!(e.revert(&mut agent, first), Ok(1));
    assert_eq!(bone(&e, IK, 3), (7.0, true));
    e.seek(50).unwrap();
    e.seek(30).unwrap();
    let keyed = bone(&e, IK, 3).0;
    assert_ne!(keyed, 7.0);
    e.saw(&mut agent, &[Scope::Model(IK)]);
    e.transact(&mut agent, delete).unwrap();
    assert_eq!(e.revert(&mut agent, first), Ok(3));
    assert_eq!(bone(&e, IK, 3).0, keyed);
}

/// What the person has undone of their own beyond the edit is there to redo, and what they can no
/// longer redo does not come back.
#[test]
fn the_persons_own_redo_outlives_the_way_back() {
    let key_of_3 = |e: &mut Editor| {
        apply(e, [C::SelectModel(IK)]);
        apply(e, key(3, [4.0; 3]));
    };
    let pose_of_3 = |e: &mut Editor| person_poses(e, IK, 3, 4.0);
    let own: [(&str, Act); 2] = [("a key", key_of_3), ("a pose", pose_of_3)];
    for (own, does) in own {
        for (edits, then) in [(1, false), (3, false), (31, false), (1, true), (31, true)] {
            let name = format!("{own}, {edits} edits, and another pose {then}");
            let [mut e, mut twin] = [(); 2].map(|()| person_at(Person::Model));
            does(&mut e);
            does(&mut twin);
            let mut agent = e.connect();
            let revision = e.revision();
            for n in 0..edits {
                let x = 9.0 + n as f32;
                e.transact(&mut agent, |tx| poses(tx, IK, 1, x)).unwrap();
            }
            // The ring holds 30 steps: behind 31 the person cannot come to their own.
            apply(&mut e, [C::SelectModel(IK)]);
            if edits < 30 {
                apply(&mut e, vec![C::Undo; edits + 1]);
                apply(&mut twin, [C::Undo]);
            }
            if then {
                person_poses(&mut e, IK, 5, 6.0);
                person_poses(&mut twin, IK, 5, 6.0);
            }
            let r = e.revert(&mut agent, revision);
            assert_eq!(r, Ok(edits), "{name}");
            assert_eq!(differ(&e.doc, &twin.doc), [""; 0], "{name}");
            let steps = [vec![C::Redo; 2], vec![C::Undo; 5], vec![C::Redo; 5]];
            walk(&mut e, &mut twin, steps.concat(), &name);
        }
    }
}

/// The agent leaves a bone at rest, where the person has it at other times by themselves. Only
/// what they saw of the agent is mended in the steps that they can undo.
#[test]
fn a_pose_that_is_the_persons_own_by_chance_stays_theirs() {
    let select = |e: &mut Editor, bones: &[u32]| {
        apply(e, [C::SelectModel(IK), C::SelectBones(bones.to_vec())]);
    };
    let acts: [(&str, Act); 4] = [
        ("another frame", |e| e.seek(50).unwrap()),
        ("another frame and back", |e| {
            e.seek(50).unwrap();
            e.seek(30).unwrap();
        }),
        ("nothing selected, another frame and back", |e| {
            apply(e, [C::SelectModel(IK), C::SelectBones(Vec::new())]);
            e.seek(50).unwrap();
            e.seek(30).unwrap();
        }),
        ("the same frame", |_| {}),
    ];
    for (act, does) in acts {
        let [mut e, mut twin] = [(); 2].map(|()| {
            let mut e = person_at(Person::Model);
            person_poses(&mut e, IK, 5, 5.0);
            e
        });
        let mut agent = e.connect();
        let revision = e.revision();
        e.transact(&mut agent, |tx| {
            tx.here(Some(Target::Model(IK)))?;
            run(tx, [C::SelectBones(vec![5]), C::ResetBonePose])
        })
        .unwrap();
        assert_eq!(bone(&e, IK, 5).0, 0.0);
        for e in [&mut e, &mut twin] {
            does(e);
            // The step holds bone 5 too.
            select(e, &[3, 5]);
            apply(e, [pose(3, 3.0)]);
            e.seek(40).unwrap();
        }
        assert_eq!(e.revert(&mut agent, revision), Ok(1), "{act}");
        walk(&mut e, &mut twin, vec![C::Undo; 5], act);
    }
}

/// Ctrl+Z brings the pose of the agent back on screen, at a frame that it was not made at.
#[test]
fn a_pose_that_an_undo_brought_again_is_mended_in_the_steps_after() {
    let [mut e, mut twin] = [(); 2].map(|()| person_at(Person::Model));
    let mut agent = e.connect();
    let revision = e.revision();
    for e in [&mut e, &mut twin] {
        person_poses(e, IK, 3, 5.0);
    }
    e.saw(&mut agent, &[]);
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
    for e in [&mut e, &mut twin] {
        e.seek(50).unwrap();
        apply(e, [C::SelectModel(IK), C::Undo]);
    }
    assert_eq!(bone(&e, IK, 1), (9.0, true));
    for e in [&mut e, &mut twin] {
        apply(e, [C::SelectBones(vec![1, 3]), pose(3, 6.0)]);
        apply(e, [C::SelectBones(Vec::new())]);
        e.seek(45).unwrap();
        apply(e, [C::SelectModel(IK)]);
    }
    assert_eq!(e.revert(&mut agent, revision), Ok(1));
    walk(&mut e, &mut twin, vec![C::Undo; 4], "undone");
}
