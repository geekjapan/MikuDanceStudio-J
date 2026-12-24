//! Who changed what since an agent last looked, and the way back to before an edit. Where the
//! way back is open, the scene is compared with a twin to which no agent ever came.

use super::parity::{content, marks};
use super::scene::{large_edit, Person, CHAIN, FACE, HAIR, IK, LIPS};
use super::window::bone_keys;
use super::{apply, bones, files, key, read, run, spread, Agent as _};
use mds_app::editor::Editor;
use mds_app::revision::Conn;
use mds_app::transact::{Refused, Tx};
use mds_doc::retarget::Target;
use mds_doc::scope::Scope;
use mds_doc::{Command as C, Document, GlobalTrack as G, OutsideParent, Track};

/// What the person does.
type Act = fn(&mut Editor);
/// The person hangs something on the model in this slot.
type Hang = fn(&mut Editor, u8);
type Steps = fn(&mut Tx) -> Result<(), String>;

/// The person registers the camera at `frame`.
fn persons_camera(e: &mut Editor, frame: u32, distance: f32) {
    apply(e, [C::SelectCameraMode]);
    e.seek(frame).unwrap();
    e.edit_camera_controls(|c| c.distance = distance).unwrap();
    apply(e, [C::RegisterGlobalKeys(vec![G::Camera])]);
}

/// The person registers a bone of the model in `slot` at `frame`.
fn persons_bone(e: &mut Editor, slot: u8, frame: u32) {
    apply(e, [C::SelectModel(slot)]);
    e.seek(frame).unwrap();
    apply(e, key(3, [4.0; 3]));
}

fn camera(tx: &mut Tx, frame: u32, distance: f32) -> Result<(), String> {
    tx.at(Target::Scene, frame)?;
    let mut camera = tx.doc().camera_controls();
    camera.distance = distance;
    run(tx, [camera.into(), C::RegisterGlobalKeys(vec![G::Camera])])
}

fn bone(tx: &mut Tx, slot: u8, frame: u32) -> Result<(), String> {
    tx.at(Target::Model(slot), frame)?;
    run(tx, key(1, [1.0, 2.0, 3.0]))
}

/// The distance of the camera key at `frame`.
fn distance(e: &Editor, frame: u32) -> Option<f32> {
    let mut keys = e.doc.pmm.camera.records().iter().map(|r| &r.1);
    keys.find(|k| k.frame == frame).map(|k| k.distance)
}

fn has_bone_key(e: &Editor, slot: u8, frame: u32) -> bool {
    let mut models = e.doc.pmm.models.iter();
    let m = models.find(|m| m.slot == slot).unwrap();
    m.bone_keys.records().iter().any(|(_, k)| k.frame == frame)
}

/// Everything of the document, the undo rings included.
fn all(e: &Editor) -> String {
    format!("{:?} {}", e.doc, e.modified)
}

fn conflict(scopes: &[Scope]) -> Refused {
    Refused::Conflict(scopes.to_vec())
}

/// `revert` is refused for `scopes`, and nothing changes.
fn no_way_back(e: &mut Editor, agent: &mut Conn, revision: u64, scopes: &[Scope]) {
    let before = all(e);
    assert_eq!(e.revert(agent, revision), Err(conflict(scopes)));
    assert_eq!(all(e), before);
}

#[test]
fn to_read_something_else_is_not_to_read_what_the_person_changed() {
    let mut e = Person::Unregistered.editor();
    let mut agent = e.connect();
    e.saw(&mut agent, &[Scope::Camera]);
    persons_camera(&mut e, 40, -60.0);
    e.saw(&mut agent, &[Scope::Objects, Scope::Model(IK)]);
    let before = all(&e);
    let r = e.transact(&mut agent, |tx| camera(tx, 40, -50.0));
    assert_eq!(r, Err(conflict(&[Scope::Camera])));
    assert_eq!(all(&e), before);
    assert_eq!(distance(&e, 40), Some(-60.0));

    e.saw(&mut agent, &[Scope::Camera]);
    e.transact(&mut agent, |tx| camera(tx, 40, -50.0)).unwrap();
    assert_eq!(distance(&e, 40), Some(-50.0));
}

#[test]
fn only_a_change_of_what_the_edit_changes_is_in_its_way() {
    let ways: [(Act, &[Scope]); 6] = [
        // Never read, and changed since the agent came.
        (|e| persons_camera(e, 50, -61.0), &[Scope::Camera]),
        // One of two, and the other is not changed either.
        (|e| persons_bone(e, IK, 50), &[Scope::Model(IK)]),
        (|e| persons_bone(e, CHAIN, 50), &[]),
        // The person only looks around.
        (
            |e| {
                e.seek(50).unwrap();
                apply(e, [C::SelectModel(IK), C::SelectBones(vec![1]), C::Copy]);
                apply(e, [C::SelectCameraMode]);
                e.edit_camera_controls(|c| c.distance = -9.0).unwrap();
                e.toggle_play(5000).unwrap();
                e.pump(5100).unwrap();
                e.toggle_play(5200).unwrap();
            },
            &[],
        ),
        // Undone: as it was. It is after the last key of the bone, as the curve of a key behind
        // stays split.
        (
            |e| {
                persons_bone(e, IK, 50);
                apply(e, [C::Undo]);
            },
            &[],
        ),
        (
            |e| {
                persons_bone(e, IK, 50);
                persons_camera(e, 50, -61.0);
            },
            &[Scope::Model(IK), Scope::Camera],
        ),
    ];
    for (i, (person, scopes)) in ways.into_iter().enumerate() {
        let mut e = Person::Unregistered.editor();
        let mut agent = e.connect();
        person(&mut e);
        let before = all(&e);
        let r = e.transact(&mut agent, |tx| {
            bone(tx, IK, 45)?;
            camera(tx, 45, -50.0)
        });
        if scopes.is_empty() {
            assert_eq!(r, Ok(()), "{i}");
            assert_eq!(distance(&e, 45), Some(-50.0), "{i}");
        } else {
            assert_eq!(r, Err(conflict(scopes)), "{i}");
            assert_eq!(all(&e), before, "{i}");
        }
    }
}

/// Such as the edit that follows a file written: it is no look at what it goes over.
#[test]
fn what_an_edit_may_go_over_unread_stays_unread() {
    let mut e = Person::Unregistered.editor();
    let mut agent = e.connect();
    persons_bone(&mut e, IK, 50);
    agent.unread_too = true;
    e.transact(&mut agent, |tx| {
        bone(tx, IK, 45)?;
        camera(tx, 45, -50.0)
    })
    .unwrap();
    agent.unread_too = false;
    let r = e.transact(&mut agent, |tx| bone(tx, IK, 55));
    assert_eq!(r, Err(conflict(&[Scope::Model(IK)])));
    // What nobody else had changed is its own.
    e.transact(&mut agent, |tx| camera(tx, 55, -51.0)).unwrap();
    e.saw(&mut agent, &[Scope::Model(IK)]);
    e.transact(&mut agent, |tx| bone(tx, IK, 55)).unwrap();
}

#[test]
fn of_two_agents_the_one_that_has_not_read_the_edit_of_the_other_is_refused() {
    let mut e = Person::Model.editor();
    let (mut one, mut two) = (e.connect(), e.connect());
    e.transact(&mut one, |tx| camera(tx, 50, -51.0)).unwrap();
    let r = e.transact(&mut two, |tx| camera(tx, 55, -52.0));
    assert_eq!(r, Err(conflict(&[Scope::Camera])));
    // An agent has read what it wrote.
    e.transact(&mut one, |tx| camera(tx, 55, -53.0)).unwrap();
    let after_one = e.revision();
    e.saw(&mut two, &[Scope::Camera]);
    e.transact(&mut two, |tx| camera(tx, 60, -54.0)).unwrap();

    // Each takes back its own edits, and not while the other's stand on them.
    no_way_back(&mut e, &mut one, 0, &[Scope::Camera]);
    assert_eq!(e.revert(&mut two, after_one), Ok(1));
    assert_eq!(distance(&e, 55), Some(-53.0));
    assert_eq!(e.revert(&mut one, 0), Ok(2));
    assert_eq!([50, 55].map(|f| distance(&e, f)), [None; 2]);
}

/// The keys that an edit moved are marked again after the way back, but not if the person marked
/// others since.
#[test]
fn the_way_back_marks_the_keys_that_were() {
    let select = |track, to| C::SelectKeys { track, from: 0, to };
    let start = || {
        let mut e = Person::Model.editor();
        apply(&mut e, [C::SelectModel(IK), select(Track::Bone(1), 9999)]);
        let were = marks(&e.doc);
        assert!(were.values().any(|(frame, mark)| *frame > 0 && *mark != 0));
        let mut agent = e.connect();
        for _ in 0..2 {
            e.transact(&mut agent, |tx| {
                tx.at(Target::Model(IK), 0)?;
                let (morph, insert) = (false, true);
                run(tx, [C::FrameLine { morph, insert }])
            })
            .unwrap();
        }
        assert_ne!(marks(&e.doc), were);
        (e, agent, were)
    };
    let (mut e, mut agent, were) = start();
    assert_eq!(e.revert(&mut agent, 0), Ok(2));
    assert_eq!(marks(&e.doc), were);

    let (mut e, mut agent, were) = start();
    apply(&mut e, [select(Track::Bone(2), 0)]);
    let marked = |doc: &Document| {
        let marks = marks(doc).into_iter();
        marks
            .filter(|(_, (_, mark))| *mark != 0)
            .collect::<Vec<_>>()
    };
    let now = marked(&e.doc);
    assert_eq!(e.revert(&mut agent, 0), Ok(2));
    assert_eq!(marked(&e.doc), now);
    assert_ne!(marks(&e.doc), were);
}

/// The person puts another model into the slot that the agent read.
fn swap(e: &mut Editor, slot: u8) {
    apply(e, [C::DeleteModel(slot)]);
    e.load_model(&files().join("chain8.pmx")).unwrap();
    assert_eq!(e.doc.pmm.selected_model_slot, slot);
}

#[test]
fn an_agent_does_not_take_another_model_for_the_one_it_read() {
    let hang = |tx: &mut Tx| {
        tx.at(Target::Scene, 50)?;
        let on = [
            C::SetCameraParentModel(Some(IK)),
            C::SetCameraParentBone(3),
            C::RegisterGlobalKeys(vec![G::Camera]),
        ];
        run(tx, on)
    };
    let copy = |tx: &mut Tx| {
        tx.at(Target::Model(IK), 0)?;
        run(tx, [C::SelectAll(mds_doc::SelectAll::Bone), C::Copy])?;
        tx.at(Target::Model(CHAIN), 70)?;
        run(tx, [C::Paste])
    };
    let steps: [(&str, Steps); 4] = [
        ("a key", |tx| bone(tx, IK, 45)),
        ("the camera on it", hang),
        ("a copy of its keys", copy),
        ("a delete", |tx| run(tx, [C::DeleteModel(IK)])),
    ];
    for (name, steps) in steps {
        let mut e = Person::Model.editor();
        let mut agent = e.connect();
        e.saw(
            &mut agent,
            &[Scope::Objects, Scope::Model(IK), Scope::Camera],
        );
        // The model that the person edits stays the same one.
        if name != "a key" && name != "a delete" {
            let mut e = Person::Model.editor();
            let mut agent = e.connect();
            persons_bone(&mut e, IK, 50);
            assert_eq!(e.transact(&mut agent, steps), Ok(()), "{name}");
        }
        swap(&mut e, IK);
        let before = all(&e);
        let r = e.transact(&mut agent, steps);
        let Err(Refused::Conflict(scopes)) = r else {
            panic!("{name}: {r:?}");
        };
        assert!(scopes.contains(&Scope::Model(IK)), "{name}: {scopes:?}");
        assert_eq!(all(&e), before, "{name}");
        // The list of the models tells which one is there. To change it takes a look at it.
        e.saw(&mut agent, &[Scope::Objects, Scope::Camera, Scope::Effects]);
        let again = e.transact(&mut agent, steps);
        let changes_it = name == "a key" || name == "a delete";
        assert_eq!(again.is_err(), changes_it, "{name}: {again:?}");
        e.saw(&mut agent, &[Scope::Model(IK)]);
        assert_eq!(e.transact(&mut agent, steps), Ok(()), "{name}");
    }
}

/// Nor another accessory, although the person loaded the same file and it looks the same.
#[test]
fn an_agent_does_not_take_another_accessory_for_the_one_it_read() {
    let load = || {
        let (path, data) = ("C:\\a\\cube3.x".into(), read("cube.x"));
        C::LoadAccessory { path, data }
    };
    let key = |tx: &mut Tx| {
        tx.at(Target::Accessory(2), 40)?;
        run(tx, [C::RegisterGlobalKeys(vec![G::Accessory(2)])])
    };
    let steps: [(Scope, Steps); 3] = [
        (Scope::Accessory(2), key),
        (Scope::Accessory(2), |tx| run(tx, [C::DeleteAccessory(2)])),
        (Scope::Objects, |tx| {
            run(tx, [C::SetAccessoryOrder(vec![1, 0, 2])])
        }),
    ];
    for (n, (scope, steps)) in steps.into_iter().enumerate() {
        let mut e = Person::Model.editor();
        apply(&mut e, [load()]);
        let mut agent = e.connect();
        let seen = [Scope::Objects, Scope::Accessory(2), Scope::Effects];
        e.saw(&mut agent, &seen);
        let before = e.doc.save().unwrap();
        apply(&mut e, [C::DeleteAccessory(2), load()]);
        assert!(e.doc.save().unwrap() == before);
        let r = e.transact(&mut agent, steps);
        let Err(Refused::Conflict(scopes)) = r else {
            panic!("{n}: {r:?}");
        };
        assert!(scopes.contains(&scope), "{n}: {scopes:?}");
        assert!(e.doc.save().unwrap() == before, "{n}");
        e.saw(&mut agent, &seen);
        assert_eq!(e.transact(&mut agent, steps), Ok(()), "{n}");
    }
}

#[test]
fn a_way_back_that_would_take_a_key_of_someone_else_is_none() {
    // The agent touches the scope in the later edit only.
    let mut e = Person::Unregistered.editor();
    let mut agent = e.connect();
    let start = e.revision();
    e.transact(&mut agent, |tx| bone(tx, IK, 40)).unwrap();
    persons_camera(&mut e, 33, -61.0);
    e.saw(&mut agent, &[Scope::Camera]);
    e.transact(&mut agent, |tx| camera(tx, 90, -50.0)).unwrap();
    no_way_back(&mut e, &mut agent, start, &[Scope::Camera]);
    assert_eq!(distance(&e, 33), Some(-61.0));

    // The same with a bone.
    let mut e = Person::Unregistered.editor();
    let mut agent = e.connect();
    e.transact(&mut agent, |tx| camera(tx, 90, -50.0)).unwrap();
    persons_bone(&mut e, IK, 70);
    e.saw(&mut agent, &[Scope::Model(IK)]);
    e.transact(&mut agent, |tx| bone(tx, IK, 40)).unwrap();
    no_way_back(&mut e, &mut agent, 0, &[Scope::Model(IK)]);
    assert!(has_bone_key(&e, IK, 70));

    // In the scope of both edits, and after the last one.
    for between in [true, false] {
        let mut e = Person::Unregistered.editor();
        let mut agent = e.connect();
        e.transact(&mut agent, |tx| bone(tx, IK, 40)).unwrap();
        if between {
            persons_bone(&mut e, IK, 70);
            e.saw(&mut agent, &[Scope::Model(IK)]);
        }
        let last = e.revision();
        e.transact(&mut agent, |tx| bone(tx, IK, 50)).unwrap();
        if between {
            // The last edit alone goes back.
            no_way_back(&mut e, &mut agent, 0, &[Scope::Model(IK)]);
            assert_eq!(e.revert(&mut agent, last), Ok(1));
            assert!(!has_bone_key(&e, IK, 50));
        } else {
            persons_bone(&mut e, IK, 70);
            no_way_back(&mut e, &mut agent, 0, &[Scope::Model(IK)]);
        }
        assert!(has_bone_key(&e, IK, 70) && has_bone_key(&e, IK, 40));
    }

    // The key of another agent.
    let mut e = Person::Unregistered.editor();
    let (mut agent, mut other) = (e.connect(), e.connect());
    e.transact(&mut agent, |tx| bone(tx, IK, 40)).unwrap();
    e.transact(&mut other, |tx| camera(tx, 34, -62.0)).unwrap();
    e.saw(&mut agent, &[Scope::Camera]);
    e.transact(&mut agent, |tx| camera(tx, 90, -50.0)).unwrap();
    no_way_back(&mut e, &mut agent, 0, &[Scope::Camera]);
    assert_eq!(distance(&e, 34), Some(-62.0));
}

#[test]
fn a_key_on_a_model_that_would_go_keeps_it() {
    let hangs: [(Scope, Hang); 3] = [
        (Scope::Camera, |e, new| {
            apply(e, [C::SelectCameraMode]);
            e.seek(33).unwrap();
            let track = C::RegisterGlobalKeys(vec![G::Camera]);
            apply(e, [C::SetCameraParentModel(Some(new)), track]);
        }),
        (Scope::Accessory(0), |e, new| {
            apply(e, [C::SelectCameraMode, C::SelectAccessory(0)]);
            e.seek(33).unwrap();
            let track = C::RegisterGlobalKeys(vec![G::Accessory(0)]);
            apply(e, [C::SetAccessoryParentModel(Some(new)), track]);
        }),
        (Scope::Model(CHAIN), |e, new| {
            apply(e, [C::SelectModel(CHAIN)]);
            e.seek(33).unwrap();
            let mut models = e.doc.pmm.models.iter();
            let chain = models.find(|m| m.slot == CHAIN).unwrap();
            let mut parents = vec![OutsideParent::None; chain.selector_pose.len()];
            parents[0] = OutsideParent::Bone {
                model: new,
                bone: 1,
            };
            apply(e, [C::RegisterOutsideParents(parents)]);
            apply(e, [C::CloseOutsideParentDialog]);
        }),
    ];
    for (scope, hang) in hangs {
        let mut e = Person::Model.editor();
        let mut agent = e.connect();
        let load = |tx: &mut Tx| tx.load_model("chain8.pmx".as_ref());
        let new = e.transact(&mut agent, load).unwrap();
        hang(&mut e, new);
        no_way_back(&mut e, &mut agent, 0, &[scope]);
        assert!(e.doc.pmm.models.iter().any(|m| m.slot == new));
        for i in 0..5 {
            e.pump(9000 + i * 33).unwrap();
        }
    }
}

/// The agent takes the camera off a model, the person deletes the model or puts another there.
#[test]
fn a_key_does_not_come_back_onto_a_model_that_went() {
    for another in [false, true] {
        let mut e = Person::CameraHangs.editor();
        apply(&mut e, [C::RegisterGlobalKeys(vec![G::Camera])]);
        let mut agent = e.connect();
        e.transact(&mut agent, |tx| {
            for frame in [0, 20, 30, 40, 60] {
                tx.at(Target::Scene, frame)?;
                let track = C::RegisterGlobalKeys(vec![G::Camera]);
                run(tx, [C::SetCameraParentModel(None), track])?;
            }
            Ok(())
        })
        .unwrap();
        apply(&mut e, [C::DeleteModel(CHAIN)]);
        if another {
            e.load_model(&files().join("chain8.pmx")).unwrap();
        }
        no_way_back(&mut e, &mut agent, 0, &[Scope::Camera]);
    }
}

fn keys(e: &Editor) -> String {
    let models = e.doc.pmm.models.iter();
    models.map(|m| bone_keys(&e.doc, m.slot)).collect()
}

/// The person goes to a frame, where the poses are those of the keys.
fn look_again(e: &mut Editor, twin: &mut Editor) {
    for e in [e, twin] {
        e.seek(77).unwrap();
    }
}

/// The two scenes stand alike, and go on so through the undo and redo of the person.
fn alike(mut e: Editor, mut twin: Editor, name: &str) {
    assert!(content(&e.doc) == content(&twin.doc), "{name}: content");
    let settled = |e: &mut Editor| {
        for i in 0..300 {
            e.pump(20_000 + i * 33).unwrap();
        }
        bones(e)
    };
    let off = spread(&settled(&mut e), &settled(&mut twin));
    assert!(off < 0.1, "{name}: {off}");
    apply(&mut e, [C::SelectModel(IK)]);
    apply(&mut twin, [C::SelectModel(IK)]);
    for (i, c) in [
        C::Redo,
        C::Undo,
        C::Undo,
        C::Undo,
        C::Redo,
        C::Redo,
        C::Redo,
    ]
    .into_iter()
    .enumerate()
    {
        let ran = (e.apply(c.clone()), twin.apply(c));
        assert_eq!(ran.0, ran.1, "{name}: step {i}");
        assert_eq!(keys(&e), keys(&twin), "{name}: step {i}");
    }
}

/// The person as [`Person::with_history`], without the physics, which goes its own way after an
/// edit.
fn person(person: Person) -> Editor {
    let mut e = person.with_history();
    apply(&mut e, [C::SetPhysicsMode(0)]);
    e
}

#[test]
fn an_agent_takes_back_its_own_and_leaves_what_the_person_did() {
    let ways: [(&str, Act); 7] = [
        ("nothing", |_| {}),
        ("a key of another model", |e| persons_bone(e, CHAIN, 50)),
        ("a camera key", |e| persons_camera(e, 50, -61.0)),
        ("undo and redo", |e| {
            // Of the edit, in the scene where there is one.
            let edited = has_bone_key(e, IK, 42);
            apply(e, [C::SelectModel(IK)]);
            if edited {
                apply(e, [C::Undo]);
                assert!(!has_bone_key(e, IK, 42));
                apply(e, [C::Redo]);
                assert!(has_bone_key(e, IK, 42));
            }
        }),
        ("poses, one of them undone", |e| {
            apply(e, [C::SelectModel(IK)]);
            for bone in [2, 3] {
                let [select, pose, _] = key(bone, [6.0; 3]);
                apply(e, [select, pose]);
            }
            apply(e, [C::Undo]);
        }),
        ("a key, undone", |e| {
            persons_bone(e, IK, 50);
            apply(e, [C::Undo]);
        }),
        ("another frame", |e| e.seek(77).unwrap()),
    ];
    for (name, way) in ways {
        for who in [Person::Unregistered, Person::SameModel, Person::Scene] {
            let name = format!("{name}, {who:?}");
            let (mut e, mut twin) = (person(who), person(who));
            let mut agent = e.connect();
            for frame in [41, 42] {
                e.transact(&mut agent, |tx| bone(tx, IK, frame)).unwrap();
            }
            way(&mut e);
            way(&mut twin);
            if name.starts_with("a key, undone") {
                // The keys that the person undid the redo of are gone in the twin alone.
                let count = e.revert(&mut agent, 0);
                assert_eq!(count, Ok(2), "{name}");
                assert!(content(&e.doc) == content(&twin.doc), "{name}");
                assert_eq!(e.apply(C::Undo), twin.apply(C::Undo), "{name}");
                assert_eq!(keys(&e), keys(&twin), "{name}");
                continue;
            }
            assert_eq!(e.revert(&mut agent, 0), Ok(2), "{name}");
            if name.starts_with("undo and redo") {
                // They took the person to the frame of the key.
                look_again(&mut e, &mut twin);
            }
            alike(e, twin, &name);
        }
    }
}

/// Of everything at once, for every person: the same bytes, and the same scene on.
#[test]
fn a_large_edit_goes_back_without_a_trace() {
    for who in Person::ALL {
        let (mut e, twin) = (person(who), person(who));
        let before = content(&e.doc);
        let mut agent = e.connect();
        e.transact(&mut agent, |tx| {
            large_edit(tx)?;
            let (path, data) = (".\\cube.x".into(), read("cube.x"));
            run(
                tx,
                [
                    C::LoadAccessory { path, data },
                    C::DeleteAccessory(0),
                    C::SetFloorVisible(false),
                    C::SetPhysicsMode(2),
                    C::SetRenderSize {
                        width: 333,
                        height: 222,
                    },
                    C::SetModelDrawOrder(vec![8, 4, 0, 1, 2, 3, 5, 7, 6]),
                ],
            )
        })
        .unwrap();
        assert!(content(&e.doc) != before, "{who:?}");
        assert_eq!(e.revert(&mut agent, 0), Ok(1), "{who:?}");
        assert!(content(&e.doc) == before, "{who:?}");
        assert_eq!(e.physics.scene.models.len(), 8);
        assert_eq!(e.physics_opens, twin.physics_opens);
        alike(e, twin, &format!("{who:?}"));
    }
}

#[test]
fn a_deleted_model_comes_back_with_its_keys_its_undo_ring_and_its_effect() {
    let effect = |e: &Editor, slot: u8| {
        let i = e.doc.pmm.models.iter().position(|m| m.slot == slot);
        e.mme.assignments[i.unwrap()].effect.clone()
    };
    let (mut e, mut twin) = (person(Person::Model), person(Person::Model));
    for e in [&mut e, &mut twin] {
        for slot in [IK, FACE] {
            e.mme.assignments[usize::from(slot)].effect = format!("{slot}.fx");
        }
    }
    // A pose that no key holds would go with the model.
    look_again(&mut e, &mut twin);
    let mut agent = e.connect();
    let before = content(&e.doc);
    for models in [vec![IK], vec![IK, FACE]] {
        let deletes = models.clone().into_iter().map(C::DeleteModel);
        e.transact(&mut agent, |tx| run(tx, deletes)).unwrap();
        assert_eq!(e.doc.pmm.models.len(), 8 - models.len());
        assert_eq!(e.revert(&mut agent, 0).unwrap() % 2, 1);
        assert!(content(&e.doc) == before);
        for slot in [IK, FACE] {
            assert_eq!(effect(&e, slot), format!("{slot}.fx"));
        }
    }
    alike(e, twin, "deleted");

    // The person takes the effect of another model away in between.
    let mut e = person(Person::Model);
    e.mme.assignments[usize::from(IK)].effect = "a.fx".into();
    let mut agent = e.connect();
    let delete = |tx: &mut Tx| run(tx, [C::DeleteModel(IK)]);
    e.mme.assignments[usize::from(IK)].effect = "b.fx".into();
    let r = e.transact(&mut agent, delete);
    assert_eq!(r, Err(conflict(&[Scope::Effects])));
    e.saw(&mut agent, &[Scope::Effects]);
    e.transact(&mut agent, delete).unwrap();
    e.mme.assignments[usize::from(HAIR)].effect = "c.fx".into();
    no_way_back(&mut e, &mut agent, 0, &[Scope::Effects]);
    assert_eq!(effect(&e, HAIR), "c.fx");
}

#[test]
fn a_model_that_took_the_slot_since_is_left_alone() {
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    e.transact(&mut agent, |tx| bone(tx, IK, 45)).unwrap();
    swap(&mut e, IK);
    no_way_back(&mut e, &mut agent, 0, &[Scope::Model(IK)]);

    // Also when the edit had loaded the one before, and when it had deleted it.
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    let load = |tx: &mut Tx| tx.load_model("chain8.pmx".as_ref());
    let new = e.transact(&mut agent, load).unwrap();
    swap(&mut e, new);
    no_way_back(&mut e, &mut agent, 0, &[Scope::Objects, Scope::Model(new)]);

    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    let delete = |tx: &mut Tx| run(tx, [C::DeleteModel(IK)]);
    e.transact(&mut agent, delete).unwrap();
    e.load_model(&files().join("chain8.pmx")).unwrap();
    assert_eq!(e.doc.pmm.selected_model_slot, IK);
    no_way_back(&mut e, &mut agent, 0, &[Scope::Objects, Scope::Model(IK)]);
}

#[test]
fn what_was_taken_back_can_be_brought_again() {
    let mut e = person(Person::Unregistered);
    let mut agent = e.connect();
    let start = e.revision();
    let before = content(&e.doc);
    e.transact(&mut agent, large_edit).unwrap();
    let edited = e.revision();
    let after = content(&e.doc);
    for _ in 0..2 {
        e.revert(&mut agent, start).unwrap();
        assert!(content(&e.doc) == before);
        let back = e.revision();
        assert_eq!(e.revert(&mut agent, back), Ok(0));
        e.revert(&mut agent, edited).unwrap();
        assert!(content(&e.doc) == after);
    }
    // One step of the person's undo is again the whole edit.
    let had = bone_keys(&person(Person::Unregistered).doc, IK);
    apply(&mut e, [C::SelectModel(IK), C::Undo]);
    assert_eq!(bone_keys(&e.doc, IK), had);
}

/// Each of the two left a step in the undo ring.
#[test]
fn a_key_and_its_deletion_leave_no_step_to_undo() {
    let mut e = person(Person::Model);
    let twin = person(Person::Model);
    let mut agent = e.connect();
    e.transact(&mut agent, |tx| {
        tx.at(Target::Model(IK), 50)?;
        run(tx, key(3, [1.0, 2.0, 3.0]))
    })
    .unwrap();
    e.transact(&mut agent, |tx| {
        tx.at(Target::Model(IK), 50)?;
        let track = mds_doc::Track::Bone(3);
        let at = C::SelectKeys {
            track,
            from: 50,
            to: 50,
        };
        run(tx, [at, C::DeleteSelectedKeys])
    })
    .unwrap();
    assert_eq!(e.revert(&mut agent, 0), Ok(2));
    alike(e, twin, "deleted again");
}

#[test]
fn another_project_leaves_no_way_back_and_nothing_read() {
    let come: [Act; 2] = [
        |e| {
            let other = Person::Model.editor();
            e.adopt(Editor::new(other.doc, other.path).unwrap())
                .unwrap();
        },
        |e| e.apply(C::NewScene).unwrap(),
    ];
    for come in come {
        let mut e = Person::Model.editor();
        let mut agent = e.connect();
        let start = e.revision();
        e.transact(&mut agent, |tx| camera(tx, 45, -50.0)).unwrap();
        come(&mut e);
        let before = all(&e);
        let r = e.revert(&mut agent, start);
        assert!(matches!(r, Err(Refused::Failed(_))), "{r:?}");
        // The camera may well be the same in both.
        let r = e.transact(&mut agent, |tx| camera(tx, 45, -50.0));
        assert_eq!(r, Err(conflict(&[Scope::Camera])));
        assert_eq!(all(&e), before);
        e.saw(&mut agent, &[Scope::Camera]);
        e.transact(&mut agent, |tx| camera(tx, 45, -50.0)).unwrap();
        assert_eq!(e.revert(&mut agent, start + 2), Ok(1));
    }
}

#[test]
fn the_way_back_is_closed_while_the_scene_plays() {
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    e.transact(&mut agent, |tx| bone(tx, IK, 45)).unwrap();
    e.toggle_play(3000).unwrap();
    assert_eq!(e.revert(&mut agent, 0), Err(Refused::Busy));
    e.toggle_play(3100).unwrap();
    assert_eq!(e.revert(&mut agent, 0), Ok(1));
}

#[test]
fn the_last_32_edits_go_back() {
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    let mut revisions = vec![e.revision()];
    for i in 0..34 {
        e.transact(&mut agent, |tx| camera(tx, 100 + i, -50.0))
            .unwrap();
        revisions.push(e.revision());
    }
    let r = e.revert(&mut agent, revisions[1]);
    assert!(matches!(r, Err(Refused::Failed(_))), "{r:?}");
    assert!(distance(&e, 100).is_some() && distance(&e, 133).is_some());
    assert_eq!(e.revert(&mut agent, revisions[2]), Ok(32));
    let left = [101, 102].map(|f| distance(&e, f).is_some());
    assert_eq!(left, [true, false]);
}

/// Each edit of a pool of 34 MB keeps a copy of it.
#[test]
fn no_more_than_256_mib_are_kept_to_go_back() {
    let mut e = Person::Model.editor();
    let m = &mut e.doc.pmm.models[usize::from(IK)];
    let mut previous = 1;
    let (first, count) = (100_000, 500_000);
    for i in first..first + count {
        let next = if i + 1 < first + count { i + 1 } else { 0 };
        let k = mds_formats::pmm::BoneKey {
            frame: 1000 + i,
            previous,
            next,
            rotation: super::TURN,
            ..Default::default()
        };
        m.bone_keys.insert(i, k).unwrap();
        previous = i;
    }
    // The track of bone 1 goes on there.
    let last = m.bone_keys.records().iter();
    let last = last.filter(|(i, k)| *i < first && k.frame == 60);
    let last: Vec<u32> = last.map(|r| r.0).collect();
    let track = |mut i: u32| {
        while m.bone_keys.get(i).unwrap().next != 0 {
            i = m.bone_keys.get(i).unwrap().next;
        }
        i
    };
    let end = track(1);
    assert!(last.contains(&end));
    m.bone_keys.get_mut(end).unwrap().next = first;
    m.bone_keys.get_mut(first).unwrap().previous = end;
    m.bone_keys.validate_tracks().unwrap();

    let mut agent = e.connect();
    let mut revisions = vec![e.revision()];
    for i in 0..12 {
        e.transact(&mut agent, |tx| {
            tx.at(Target::Model(IK), 200 + i)?;
            run(tx, key(3, [1.0; 3]))
        })
        .unwrap();
        revisions.push(e.revision());
    }
    let size = 500_000 * size_of::<(u32, mds_formats::pmm::BoneKey)>();
    let fit = (256 << 20) / size;
    assert!((2..12).contains(&fit), "{fit}");
    let back = |e: &mut Editor, agent: &mut Conn, n: usize| e.revert(agent, revisions[12 - n]);
    let r = back(&mut e, &mut agent, fit + 1);
    assert!(matches!(r, Err(Refused::Failed(_))), "{r:?}");
    assert_eq!(back(&mut e, &mut agent, fit - 1), Ok(fit - 1));
}

/// The camera of an agent that has just come is the person's as well.
#[test]
fn an_edit_without_a_change_counts_as_none() {
    let mut e = Person::Model.editor();
    let start = e.revision();
    e.edit(|tx| tx.at(Target::Model(IK), 45)).unwrap();
    assert_eq!(e.revision(), start);
    persons_camera(&mut e, 50, -61.0);
    assert_ne!(e.revision(), start);
    let now = e.revision();
    persons_camera(&mut e, 50, -61.0);
    assert_eq!(e.revision(), now);
}

fn load(tx: &mut Tx) -> Result<u8, String> {
    tx.load_model("chain8.pmx".as_ref())
}

/// The model of one of the edits is neither here nor there.
#[test]
fn a_model_that_came_and_went_is_not_in_the_way() {
    let goes: [fn(&mut Editor, &mut Conn, u8); 2] = [
        |e, agent, _| assert_eq!(e.revert(agent, 0), Ok(1)),
        |e, agent, new| {
            let delete = |tx: &mut Tx| run(tx, [C::DeleteModel(new)]);
            e.transact(agent, delete).unwrap();
        },
    ];
    for go in goes {
        let mut e = person(Person::Model);
        let before = content(&e.doc);
        let mut agent = e.connect();
        let new = e.transact(&mut agent, load).unwrap();
        go(&mut e, &mut agent, new);
        assert!(content(&e.doc) == before);
        // Already without a further edit, and after one.
        for _ in 0..2 {
            assert!(e.revert(&mut agent, 0).unwrap() >= 2);
            assert!(content(&e.doc) == before);
            e.transact(&mut agent, |tx| bone(tx, IK, 45)).unwrap();
        }
    }
}

/// `file` with an effect beside it, which a load finds. Returns both.
fn with_effect(file: &str) -> (std::path::PathBuf, String) {
    let model = files().join(file);
    std::fs::copy(files().join("chain8.pmx"), &model).unwrap();
    let effect = model.with_extension("fx");
    std::fs::write(&effect, b"").unwrap();
    (model, effect.to_string_lossy().into_owned())
}

fn effect_of(e: &Editor, slot: u8) -> &str {
    let i = e.doc.pmm.models.iter().position(|m| m.slot == slot);
    &e.mme.assignments[i.unwrap()].effect
}

/// A model with an effect beside it has it when it comes, and only then.
#[test]
fn an_effect_that_the_person_took_off_stays_off() {
    let (own, effect) = with_effect("own.pmx");
    let mut e = Person::Model.editor();
    e.load_model(&own).unwrap();
    // Its effect is not there yet when it comes.
    let late = files().join("late.pmx");
    std::fs::copy(files().join("chain8.pmx"), &late).unwrap();
    e.load_model(&late).unwrap();
    std::fs::write(late.with_extension("fx"), b"").unwrap();
    assert_eq!([8, 9].map(|slot| effect_of(&e, slot)), [&effect, ""]);
    let mut agent = e.connect();
    e.mme.assignments[8].assign(-1, String::new());
    let saved = e.mme.save_emm(&e.doc);

    // The agent has not read the effects, and touches none.
    let steps: [Steps; 3] = [
        |tx| bone(tx, IK, 45),
        |tx| camera(tx, 45, -50.0),
        |tx| run(tx, [C::SetFloorVisible(false)]),
    ];
    for steps in steps {
        e.transact(&mut agent, steps).unwrap();
        assert!(e.mme.save_emm(&e.doc) == saved);
    }
    assert_eq!(e.revert(&mut agent, 0), Ok(3));
    assert!(e.mme.save_emm(&e.doc) == saved);

    // Nor does another model bring them, which comes with its own.
    e.saw(&mut agent, &[Scope::Objects]);
    let start = e.revision();
    let (other, effect) = with_effect("other_own.pmx");
    let new = e.transact(&mut agent, |tx| tx.load_model(&other)).unwrap();
    assert_eq!(effect_of(&e, new), effect);
    assert_eq!([8, 9].map(|slot| effect_of(&e, slot)), [""; 2]);
    assert_eq!(e.revert(&mut agent, start), Ok(1));
    assert!(e.mme.save_emm(&e.doc) == saved);
}

/// The last model, so that the order stays the same, and the agent changes the list after.
#[test]
fn an_edit_of_the_list_is_no_look_at_who_came_into_it() {
    let hang = |tx: &mut Tx| {
        tx.at(Target::Scene, 50)?;
        let track = C::RegisterGlobalKeys(vec![G::Camera]);
        run(tx, [C::SetCameraParentModel(Some(LIPS)), track])
    };
    let steps: [Steps; 3] = [
        |tx| load(tx).map(|_| ()),
        |tx| run(tx, [C::SetModelDrawOrder(vec![7, 0, 1, 2, 3, 4, 5, 6])]),
        |tx| run(tx, [C::DeleteModel(CHAIN)]),
    ];
    for (i, steps) in steps.into_iter().enumerate() {
        let mut e = Person::Model.editor();
        let mut agent = e.connect();
        let read = [Scope::Objects, Scope::Model(LIPS), Scope::Camera];
        e.saw(&mut agent, &read);
        swap(&mut e, LIPS);
        let before = all(&e);
        let r = e.transact(&mut agent, steps);
        assert_eq!(r, Err(conflict(&[Scope::Objects])), "{i}");
        let r = e.transact(&mut agent, hang);
        assert_eq!(r, Err(conflict(&[Scope::Model(LIPS)])), "{i}");
        assert_eq!(all(&e), before, "{i}");
        e.saw(&mut agent, &[Scope::Objects]);
        e.transact(&mut agent, steps).unwrap();
        e.transact(&mut agent, hang).unwrap();
    }

    // Another accessory in the slot of the last one.
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    let (path, data) = (".\\cube.x".into(), read("cube.x"));
    apply(
        &mut e,
        [C::DeleteAccessory(1), C::LoadAccessory { path, data }],
    );
    let order = |tx: &mut Tx| run(tx, [C::SetAccessoryOrder(vec![1, 0])]);
    let r = e.transact(&mut agent, order);
    assert_eq!(r, Err(conflict(&[Scope::Objects])));

    // The way back of an order of the models is not for another one either.
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    let order = C::SetModelDrawOrder(vec![1, 0, 2, 3, 4, 5, 6, 7]);
    e.transact(&mut agent, |tx| run(tx, [order])).unwrap();
    swap(&mut e, LIPS);
    no_way_back(&mut e, &mut agent, 0, &[Scope::Objects]);
}

/// The steps do not get as far as a change of the model.
#[test]
fn steps_that_fail_on_another_model_tell_that_it_is_another() {
    let steps: [(&str, Steps); 5] = [
        ("a key", |tx| {
            tx.at(Target::Model(IK), 45)?;
            run(tx, key(6, [1.0; 3]))
        }),
        ("a delete", |tx| {
            run(tx, [C::DeleteModel(IK), C::DeleteModel(IK)])
        }),
        ("the camera on it", |tx| {
            tx.at(Target::Scene, 50)?;
            run(
                tx,
                [C::SetCameraParentModel(Some(IK)), C::SetCameraParentBone(6)],
            )?;
            Err("the bone is not the one".into())
        }),
        ("an accessory on it", |tx| {
            tx.at(Target::Accessory(0), 50)?;
            run(tx, [C::SetAccessoryParentModel(Some(IK))])?;
            Err("the bone is not the one".into())
        }),
        ("a model on it", |tx| {
            tx.at(Target::Model(CHAIN), 50)?;
            let (selector, bone) = (0, 6);
            let parent = OutsideParent::Bone { model: IK, bone };
            run(tx, [C::ApplyOutsideParent { selector, parent }])?;
            Err("the bone is not the one".into())
        }),
    ];
    let person: [Act; 2] = [
        |e| apply(e, [C::DeleteModel(IK)]),
        |e| {
            apply(e, [C::DeleteModel(IK)]);
            e.load_model(&files().join("morph4.pmx")).unwrap();
            assert_eq!(e.doc.pmm.selected_model_slot, IK);
        },
    ];
    for (name, steps) in steps {
        for person in person {
            let mut e = Person::Model.editor();
            let mut agent = e.connect();
            person(&mut e);
            let before = all(&e);
            let r = e.transact(&mut agent, steps);
            assert_eq!(r, Err(conflict(&[Scope::Model(IK)])), "{name}");
            assert_eq!(all(&e), before, "{name}");
            // Once it knows, they fail on their own account.
            e.saw(&mut agent, &[Scope::Objects]);
            let r = e.transact(&mut agent, steps);
            assert!(matches!(r, Err(Refused::Failed(_))), "{name}: {r:?}");
        }
    }

    // A model that the steps bring themselves is none that they had to read.
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    apply(&mut e, [C::DeleteModel(LIPS)]);
    let r = e.transact(&mut agent, |tx| {
        assert_eq!(load(tx), Ok(LIPS));
        tx.at(Target::Model(LIPS), 45)?;
        run(tx, key(99, [1.0; 3]))
    });
    assert!(matches!(r, Err(Refused::Failed(_))), "{r:?}");
}

/// Neither the steps to undo of the one before, nor none in place of the person's own.
#[test]
fn another_model_keeps_its_own_undo_ring_when_an_edit_elsewhere_goes_back() {
    for file in ["chain8.pmx", "chain8_ik.pmx"] {
        for edited in [false, true] {
            let come = |e: &mut Editor| {
                apply(e, [C::DeleteModel(IK)]);
                e.load_model(&files().join(file)).unwrap();
                if edited {
                    apply(e, key(2, [2.0; 3]));
                }
            };
            let mut e = Person::Model.with_history();
            let mut twin = Person::Model.with_history();
            let mut agent = e.connect();
            e.transact(&mut agent, |tx| bone(tx, CHAIN, 45)).unwrap();
            come(&mut e);
            come(&mut twin);
            assert_eq!(e.revert(&mut agent, 0), Ok(1));
            for c in [C::Undo, C::Undo, C::Redo, C::Redo] {
                let ran = (e.apply(c.clone()), twin.apply(c));
                assert_eq!(ran.0, ran.1, "{file}");
                assert_eq!(keys(&e), keys(&twin), "{file}");
            }
            for m in &e.doc.pmm.models {
                m.bone_keys.validate_tracks().unwrap();
            }
        }
    }
}

#[test]
fn the_persons_effect_on_what_an_edit_brought_keeps_it() {
    let brings: [Steps; 2] = [
        |tx| load(tx).map(|_| ()),
        |tx| {
            let (path, data) = (".\\cube.x".into(), read("cube.x"));
            run(tx, [C::LoadAccessory { path, data }])
        },
    ];
    for (i, bring) in brings.into_iter().enumerate() {
        // The models come before the accessories.
        let at = [8, 10][i];
        let mut e = Person::Model.editor();
        let mut agent = e.connect();
        e.transact(&mut agent, bring).unwrap();
        e.mme.assignments[at].assign(-1, "person.fx".into());
        no_way_back(&mut e, &mut agent, 0, &[Scope::Effects]);
        assert_eq!(e.mme.assignments[at].effect, "person.fx");
        // The agent's to take when it is as the edit left it, whatever the others have.
        e.mme.assignments[at].assign(-1, String::new());
        e.mme.assignments[0].assign(-1, "person.fx".into());
        e.revert(&mut agent, 0).unwrap();
        assert_eq!(e.mme.assignments.len(), 10);
        assert_eq!(e.mme.assignments[0].effect, "person.fx");
    }
}

/// To hang on a model that is not there does nothing and does not fail.
#[test]
fn nothing_is_said_to_hang_on_a_model_that_the_person_deleted() {
    let model = [
        C::SetCameraParentModel(Some(IK)),
        C::SetAccessoryParentModel(Some(IK)),
    ];
    let bone = [C::SetCameraParentBone(3), C::SetAccessoryParentBone(3)];
    let at = [
        (Target::Scene, G::Camera),
        (Target::Accessory(0), G::Accessory(0)),
    ];
    // At frame 0 the key is there already, and the edit changes nothing.
    for (frame, with_bone) in [(50, false), (50, true), (0, false)] {
        for (i, (target, track)) in at.into_iter().enumerate() {
            let name = format!("{target:?} at {frame}, bone {with_bone}");
            let mut hang = vec![model[i].clone()];
            hang.extend(with_bone.then(|| bone[i].clone()));
            hang.push(C::RegisterGlobalKeys(vec![track]));
            let mut e = Person::Model.editor();
            let mut agent = e.connect();
            let read = [Scope::Objects, Scope::Camera, Scope::Model(IK)];
            e.saw(&mut agent, &read);
            apply(&mut e, [C::DeleteModel(IK)]);
            let before = all(&e);
            let r = e.transact(&mut agent, |tx| {
                tx.at(target, frame)?;
                run(tx, hang)
            });
            assert_eq!(r, Err(conflict(&[Scope::Model(IK)])), "{name}");
            assert_eq!(all(&e), before, "{name}");
        }
    }
}

/// The way back of a model that came with an effect changes the effects too.
#[test]
fn a_way_back_is_no_look_at_the_effects() {
    let (own, effect) = with_effect("back_own.pmx");
    let delete = |tx: &mut Tx| run(tx, [C::DeleteModel(IK)]);
    for back in [false, true] {
        let mut e = Person::Model.editor();
        let mut agent = e.connect();
        e.mme.assignments[usize::from(IK)].assign(-1, "person.fx".into());
        if back {
            let start = e.revision();
            let new = e.transact(&mut agent, |tx| tx.load_model(&own)).unwrap();
            assert_eq!(effect_of(&e, new), effect);
            assert_eq!(e.revert(&mut agent, start), Ok(1));
        }
        let r = e.transact(&mut agent, delete);
        assert_eq!(r, Err(conflict(&[Scope::Effects])), "{back}");
        assert_eq!(effect_of(&e, IK), "person.fx");
        e.saw(&mut agent, &[Scope::Effects]);
        e.transact(&mut agent, delete).unwrap();
    }
}

/// The person changed it and put it back: what the agent knows is what is there.
#[test]
fn a_way_back_is_a_look_at_what_its_edits_changed() {
    let mut e = Person::Model.editor();
    let mut agent = e.connect();
    let edit = |tx: &mut Tx| camera(tx, 50, -50.0);
    e.transact(&mut agent, edit).unwrap();
    persons_camera(&mut e, 50, -99.0);
    no_way_back(&mut e, &mut agent, 0, &[Scope::Camera]);
    persons_camera(&mut e, 50, -50.0);
    assert_eq!(e.revert(&mut agent, 0), Ok(1));
    assert_eq!(distance(&e, 50), None);
    e.transact(&mut agent, edit).unwrap();
    assert_eq!(distance(&e, 50), Some(-50.0));

    persons_camera(&mut e, 50, -99.0);
    let r = e.transact(&mut agent, edit);
    assert_eq!(r, Err(conflict(&[Scope::Camera])));
}
