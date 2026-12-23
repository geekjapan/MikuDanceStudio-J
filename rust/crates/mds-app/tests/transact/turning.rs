//! An agent undoes and redoes what the person did ([`Editor::turn_back`]), as the buttons of the
//! window do it, and takes that back.

use super::rings::{at_ik, person_keys, same, walk};
use super::scene::{Person, CHAIN, IK};
use super::shown::{keys, keys_bone, person_poses, poses};
use super::{apply, key};
use mds_app::editor::Editor;
use mds_app::transact::{Refused, Tx};
use mds_doc::scope::Scope;
use mds_doc::Command as C;

/// `n` keys of the person on bone 3 of `IK`, one step each.
fn with_steps(n: u32) -> Editor {
    let mut e = at_ik();
    (0..n).for_each(|i| person_keys(&mut e, 3, 100 + i, i as f32 + 0.5));
    e
}

fn turn(e: &mut Editor, undo: bool, steps: u32) -> u32 {
    let mut agent = e.connect();
    e.turn_back(&mut agent, IK, undo, steps).unwrap().0
}

/// The content is that after the same steps of the window, wherever the person is, and they stay
/// there.
#[test]
fn an_agent_undoes_as_the_window_does() {
    for who in Person::ALL {
        let mut e = who.editor();
        apply(&mut e, [C::SelectModel(IK)]);
        for x in [1.5, 2.5, 3.5] {
            apply(&mut e, key(3, [x; 3]));
        }
        let twin = e.doc.clone();
        apply(&mut e, [C::SelectModel(CHAIN)]);
        for (undo, steps) in [(true, 2), (false, 1), (true, 30), (false, 30)] {
            let mut window = twin.clone();
            let selected = e.doc.pmm.selected_model_slot;
            let command = || if undo { C::Undo } else { C::Redo };
            // The window from where the ring is now.
            let i = window.pmm.models.iter().position(|m| m.slot == IK).unwrap();
            window.pmm.models[i] = e.doc.pmm.models[i].clone();
            window.edit.models[i] = e.doc.edit.models[i].clone();
            let count = (0..steps)
                .take_while(|_| window.apply(command()).is_ok())
                .count() as u32;
            assert_eq!(turn(&mut e, undo, steps), count, "{undo} {steps}");
            let of = |doc: &mds_doc::Document| {
                let m = &doc.pmm.models[i];
                let marks = m.bone_pose.iter().map(|b| (b.translation, b.rotation));
                format!("{:?} {:?}", m.bone_keys, marks.collect::<Vec<_>>())
            };
            assert_eq!(of(&e.doc), of(&window), "{undo} {steps}");
            let (ring, there) = [&e.doc, &window]
                .map(|doc| {
                    let h = &doc.edit.models[i].history;
                    (h.undo_dirty, h.redo_dirty)
                })
                .into();
            assert_eq!(ring, there);
            assert_eq!(e.doc.pmm.selected_model_slot, selected);
        }
    }
}

/// Every order of three or four steps of an agent through a ring, with an edit of its own among them,
/// is taken back without a trace: also not in what the person can undo and redo.
#[test]
fn the_steps_of_an_agent_leave_no_trace() {
    for (undone, length) in [(0, 3), (1, 4), (2, 3)] {
        for order in 0..3u32.pow(length) {
            let [mut e, mut twin] = [(); 2].map(|()| {
                let mut e = with_steps(4);
                apply(&mut e, vec![C::Undo; undone]);
                e
            });
            let mut agent = e.connect();
            let start = e.revision();
            let mut name = format!("{undone} undone,");
            for n in 0..length {
                match order / 3u32.pow(n) % 3 {
                    0 => {
                        name += " undo";
                        e.turn_back(&mut agent, IK, true, 1).unwrap();
                    }
                    1 => {
                        name += " redo";
                        e.turn_back(&mut agent, IK, false, 1).unwrap();
                    }
                    _ => {
                        name += " key";
                        let steps = |tx: &mut Tx| keys_bone(tx, IK, 1, 60 + n, 9.5);
                        e.transact(&mut agent, steps).unwrap();
                    }
                }
            }
            e.revert(&mut agent, start).unwrap();
            same(&e, &twin, &name);
            let count = |e: &Editor, undo: bool| {
                let mut doc = e.doc.clone();
                let command = || if undo { C::Undo } else { C::Redo };
                (0..40).take_while(|_| doc.apply(command()).is_ok()).count()
            };
            // An edit drops what could be done again, and that stays so.
            let kept = !name.contains("key");
            assert_eq!(count(&e, true), count(&twin, true), "{name}");
            if kept {
                assert_eq!(count(&e, false), count(&twin, false), "{name}");
            }
            let steps = count(&twin, true);
            walk(&mut e, &mut twin, steps, &name);
        }
    }
}

/// The person poses on after an undo of the agent, which drops what it undid. Their values are as
/// without the agent; the steps that hang on what was dropped are gone.
#[test]
fn a_pose_after_an_undo_of_an_agent_stays() {
    for undone in [1, 2] {
        let [mut e, mut twin] = [(); 2].map(|()| {
            let mut e = at_ik();
            for x in [1.5, 2.5, 3.5] {
                person_poses(&mut e, IK, 5, x);
            }
            e
        });
        let mut agent = e.connect();
        let start = e.revision();
        e.turn_back(&mut agent, IK, true, undone).unwrap();
        for e in [&mut e, &mut twin] {
            person_poses(e, IK, 3, 7.5);
        }
        assert_eq!(e.revert(&mut agent, start), Ok(1));
        same(&e, &twin, "back");
        for n in 0.. {
            if e.apply(C::Undo).is_err() {
                assert_eq!(n, 1);
                break;
            }
            apply(&mut twin, [C::Undo]);
            same(&e, &twin, "undone");
        }
    }
}

/// Someone else's change of the model is not undone over, and an undo is not taken back over it.
#[test]
fn an_undo_is_refused_over_a_change_of_someone_else() {
    let mut e = with_steps(3);
    let mut agent = e.connect();
    person_keys(&mut e, 3, 150, 8.5);
    let before = keys(&e.doc);
    let turned = e.turn_back(&mut agent, IK, true, 1).map(|(done, _)| done);
    assert!(matches!(turned, Err(Refused::Conflict(s)) if s.contains(&Scope::Model(IK))));
    assert_eq!(keys(&e.doc), before);
    let mut agent = e.connect();
    let start = e.revision();
    e.turn_back(&mut agent, IK, true, 1).unwrap();
    person_keys(&mut e, 5, 160, 8.5);
    let before = keys(&e.doc);
    let conflict = Refused::Conflict(vec![Scope::Model(IK)]);
    assert_eq!(e.revert(&mut agent, start), Err(conflict));
    assert_eq!(keys(&e.doc), before);
}

/// There is nothing to undo on a model of a new scene, and a dry run only counts.
#[test]
fn nothing_to_undo_is_no_edit() {
    let mut e = with_steps(2);
    let mut models = e.doc.pmm.models.iter();
    let chain = models.position(|m| m.slot == CHAIN).unwrap();
    e.doc.edit.models[chain].history = Default::default();
    let mut agent = e.connect();
    let (revision, modified) = (e.revision(), e.modified);
    let before = keys(&e.doc);
    agent.dry_run = true;
    let (done, doc) = e.turn_back(&mut agent, IK, true, 30).unwrap();
    // Each is a pose and its key.
    assert_eq!(done, 4);
    assert_ne!(keys(&doc), before);
    assert_eq!(keys(&e.doc), before);
    agent.dry_run = false;
    assert_eq!(e.turn_back(&mut agent, CHAIN, true, 3).unwrap().0, 0);
    assert_eq!((e.revision(), e.modified), (revision, modified));
    let steps = |tx: &mut Tx| poses(tx, IK, 1, 4.5);
    e.transact(&mut agent, steps).unwrap();
    // The step that the agent made is the first to go, for whoever undoes.
    assert_eq!(turn(&mut e, true, 1), 1);
    assert!(e.modified);
}
