//! The hair of the models that an edit does not touch, against a twin that nobody edited: the
//! same after 30 passes of the window and after 300, in every physics mode. The hair of those that
//! it touches goes where they go.

use super::scene::{select, Person, CHAIN, HAIR, IK};
use super::{apply, files, key, read, run, spread};
use mds_app::editor::Editor;
use mds_app::transact::Tx;
use mds_doc::retarget::Target;
use mds_doc::{Command as C, Document, EnglishName, OutsideParent as O, Track};

fn pumps(e: &mut Editor, from: u64, n: u64) {
    for i in 0..n {
        e.pump(from + i * 33).unwrap();
    }
}

/// The bones of these models that the physics moves.
fn hair(e: &Editor, slots: &[u8]) -> Vec<f32> {
    let models = e.physics.scene.models.iter();
    let models = models.filter(|m| slots.contains(&m.slot));
    let bones = models.flat_map(|m| m.bones.iter().filter(|b| b.has_rigid_body != 0));
    bones.flat_map(|b| b.mat_init.0).collect()
}

/// A person in physics `mode` with the hair in motion.
fn swinging(mode: u8) -> Editor {
    let mut e = Person::Model.editor();
    if mode != e.doc.pmm.physics.playback_mode {
        e.apply(C::SetPhysicsMode(mode)).unwrap();
    }
    pumps(&mut e, 1000, 10);
    e
}

/// The largest difference of the hair of `slots` in the 300 passes after `edit`, after which the
/// world has not been built again.
fn hair_moved_by(mode: u8, slots: &[u8], edit: impl FnOnce(&mut Tx) -> Result<(), String>) -> f32 {
    let (mut e, mut twin) = (swinging(mode), swinging(mode));
    let still = hair(&twin, slots);
    e.transact(edit).unwrap();
    let mut most = 0.0f32;
    let mut swung = 0.0f32;
    for i in 0..300 {
        pumps(&mut e, 2000 + i * 33, 1);
        pumps(&mut twin, 2000 + i * 33, 1);
        let now = hair(&twin, slots);
        most = most.max(spread(&hair(&e, slots), &now));
        swung = swung.max(spread(&still, &now));
        if i == 29 {
            assert_eq!(most, 0.0, "after 30 passes");
        }
    }
    assert!(mode == 0 || mode == 3 || swung > 0.1, "nothing swings");
    assert_eq!(e.physics_opens, twin.physics_opens);
    most
}

#[test]
fn a_key_moves_no_hair_of_another_model() {
    for mode in 0..4 {
        for frame in [30, 40, 45] {
            let moved = hair_moved_by(mode, &[HAIR, 1, CHAIN], |tx| {
                tx.at(Target::Model(IK), frame)?;
                run(tx, key(1, [1.0, 2.0, 3.0]))
            });
            assert_eq!(moved, 0.0, "mode {mode}, key at {frame}");
        }
        let moved = hair_moved_by(mode, &[HAIR, CHAIN], |tx| {
            tx.at(Target::Model(IK), 30)?;
            let keys = select(Track::Bone(1), 20, 60);
            run(tx, [keys, C::DeleteSelectedKeys])
        });
        assert_eq!(moved, 0.0, "mode {mode}, keys deleted");
    }
}

/// The hair of the others goes on from where it is, and the world stays. How it swings later is
/// not the same for every model, probably by the order in which the solver takes the joints; for
/// this one it is.
#[test]
fn a_model_that_goes_leaves_the_hair_of_another_as_it_is() {
    let (mut e, mut twin) = (swinging(2), swinging(2));
    e.transact(|tx| run(tx, [C::DeleteModel(CHAIN)])).unwrap();
    assert_eq!(e.physics_opens, twin.physics_opens);
    for i in 0..60 {
        for e in [&mut e, &mut twin] {
            pumps(e, 2000 + i * 33, 1);
        }
        let moved = spread(&hair(&e, &[IK]), &hair(&twin, &[IK]));
        assert_eq!(moved, 0.0, "pass {i}");
    }
}

/// Both models have their bodies in one place in the file, where they collide. The edit puts the
/// new one somewhere else.
#[test]
fn a_new_model_pushes_nothing_on_its_way_to_its_first_key() {
    let mut p = mds_formats::pmx::Pmx::read(&read("chain8.pmx")).unwrap();
    for r in &mut p.rigids {
        (r.group, r.mask) = (1, 0xffff);
        r.size = r.size.map(|s| s * 2.0);
    }
    std::fs::write(files().join("touch.pmx"), p.write().unwrap()).unwrap();
    let editor = || {
        let mut e = Editor::open(&files().join("swing600.pmm")).unwrap();
        e.load_model(&files().join("touch.pmx")).unwrap();
        pumps(&mut e, 0, 60);
        e
    };
    let (mut e, mut twin) = (editor(), editor());
    let new = e.transact(|tx| {
        let new = tx.load_model("touch.pmx".as_ref())?;
        tx.at(Target::Model(new), 0)?;
        run(tx, key(0, [1000.0, 0.0, 0.0]))?;
        Ok(new)
    });
    assert_eq!(new, Ok(5));
    assert_eq!(e.physics_opens, twin.physics_opens);
    for i in 0..5 {
        for e in [&mut e, &mut twin] {
            pumps(e, 3000 + i * 33, 1);
        }
        let moved = spread(&hair(&e, &[4]), &hair(&twin, &[4]));
        assert_eq!(moved, 0.0, "pass {i}");
    }
}

/// Nor does an English name of the very model, although its file is another one then.
#[test]
fn an_english_name_moves_no_hair_at_all() {
    for (text, name) in [("arm", EnglishName::Bone(1)), ("doll", EnglishName::Model)] {
        let moved = hair_moved_by(2, &[HAIR, IK, CHAIN], |tx| {
            tx.at(Target::Model(CHAIN), 30)?;
            let text = text.into();
            run(tx, [C::SetEnglishName { name, text }])
        });
        assert_eq!(moved, 0.0, "{text}");
    }
}

/// `CHAIN` on a bone of `IK`.
fn parents(doc: &Document) -> Vec<O> {
    let selectors = doc.pmm.models.iter().find(|m| m.slot == CHAIN);
    let mut parents = vec![O::None; selectors.unwrap().selector_pose.len()];
    parents[0] = O::Bone { model: IK, bone: 1 };
    parents
}

/// A person with `CHAIN` hanging on `IK` and the hair in motion.
fn hang() -> Editor {
    let mut e = Person::Model.editor();
    apply(&mut e, [C::SelectModel(CHAIN)]);
    let parents = parents(&e.doc);
    apply(
        &mut e,
        [
            C::RegisterOutsideParents(parents),
            C::CloseOutsideParentDialog,
            C::SelectModel(HAIR),
        ],
    );
    e.seek(30).unwrap();
    pumps(&mut e, 1000, 10);
    e
}

/// The bodies of a model are built again where it stands, so what hangs on it swings on.
#[test]
fn new_bodies_of_a_model_move_no_hair_of_one_that_hangs_on_it() {
    let (mut e, mut twin) = (hang(), hang());
    assert_eq!(e.doc.pmm.physics.playback_mode, 2);
    e.transact(|tx| {
        tx.at(Target::Model(IK), 30)?;
        let (rigids, joints) = (Vec::new(), Vec::new());
        run(tx, [C::SetPhysicsModel { rigids, joints }])
    })
    .unwrap();
    let still = hair(&twin, &[CHAIN]);
    for i in 0..5 {
        for e in [&mut e, &mut twin] {
            pumps(e, 2000 + i * 33, 1);
        }
        let moved = spread(&hair(&e, &[CHAIN]), &hair(&twin, &[CHAIN]));
        assert_eq!(moved, 0.0, "pass {i}");
    }
    assert!(
        spread(&still, &hair(&twin, &[CHAIN])) > 0.1,
        "nothing swings"
    );
}

/// The edited model itself settles at its new pose, and with it the one that hangs on it.
#[test]
fn the_edited_model_and_those_that_hang_on_it_settle() {
    for (edited, replaced) in [(IK, false), (CHAIN, false), (IK, true)] {
        let (mut e, mut twin) = (hang(), hang());
        e.transact(|tx| {
            if replaced {
                run(tx, [C::DeleteModel(IK)])?;
                assert_eq!(tx.load_model("chain8_ik.pmx".as_ref()), Ok(IK));
                tx.at(Target::Model(CHAIN), 30)?;
                run(tx, [C::RegisterOutsideParents(parents(tx.doc()))])?;
            }
            tx.at(Target::Model(edited), 30)?;
            run(tx, key(0, [100.0, 0.0, 0.0]))
        })
        .unwrap();
        pumps(&mut e, 2000, 1);
        pumps(&mut twin, 2000, 1);
        // How the hair of the others swings depends on the order in which the models came.
        if !replaced {
            assert_eq!(spread(&hair(&e, &[HAIR]), &hair(&twin, &[HAIR])), 0.0);
        }
        // No key turns the three bones of the hair of `CHAIN`: at the start its bodies stand in
        // one line with the body before them, but for the little the readback moves. Pulled over by
        // the joints they are 1.4 off.
        let bend = |e: &Editor| {
            let bodies = e.physics.body_poses().unwrap().swap_remove(CHAIN.into());
            let at: Vec<_> = bodies.into_iter().map(|b| b.unwrap().0).collect();
            assert_eq!(at.len(), 8);
            let bends = at[4..]
                .windows(3)
                .flat_map(|b| [0, 1, 2].map(|i| (b[2][i] - 2.0 * b[1][i] + b[0][i]).abs()));
            (at[7][0], bends.fold(0.0, f32::max))
        };
        let ((x, _), (moved_x, start)) = (bend(&twin), bend(&e));
        assert!(
            x < 50.0 && moved_x > 80.0,
            "{edited}, replaced {replaced}: from {x} to {moved_x}"
        );
        assert!(start < 0.1, "{edited}, replaced {replaced}: {start}");
    }
}

/// Stopped in mode 3 no step brings the bodies to the bones. The hair stands where it does
/// after an open, but for the three steps that settle a whole world.
#[test]
fn the_hair_of_an_edited_model_goes_with_it_while_the_physics_stands_still() {
    let off = |e: &mut Editor, slot| {
        let mut fresh = Editor::new(e.doc.clone(), e.path.clone()).unwrap();
        pumps(e, 2000, 60);
        pumps(&mut fresh, 2000, 60);
        spread(&hair(e, &[slot]), &hair(&fresh, &[slot]))
    };
    for (slot, by) in [(HAIR, 3.0), (HAIR, 50.0), (IK, 50.0), (CHAIN, 10.0)] {
        let mut e = swinging(3);
        let before = hair(&e, &[slot]);
        let at = e.doc.pmm.models[usize::from(slot)].bone_pose[0].translation;
        e.transact(|tx| {
            tx.at(Target::Model(slot), 30)?;
            run(tx, key(0, [at[0] + by, at[1], at[2]]))
        })
        .unwrap();
        let off = off(&mut e, slot);
        assert!(off < by / 2.0, "model {slot} by {by}: {off}");
        let moved = spread(&hair(&e, &[slot]), &before);
        assert!(moved > by - 1.0, "model {slot} by {by}: {moved}");
    }
    let mut e = swinging(3);
    let new = e.transact(|tx| {
        let new = tx.load_model("chain8.pmx".as_ref())?;
        tx.at(Target::Model(new), 30)?;
        run(tx, key(0, [50.0, 0.0, 0.0]))?;
        Ok(new)
    });
    let new = new.unwrap();
    let off = off(&mut e, new);
    assert!(off < 5.0, "a new model: {off}");
}

#[test]
fn a_physics_mode_of_an_edit_runs_as_that_of_the_window() {
    for from in 0..4 {
        for to in (0..4).filter(|to| *to != from) {
            let (mut e, mut window) = (swinging(from), swinging(from));
            e.transact(|tx| run(tx, [C::SetPhysicsMode(to)])).unwrap();
            window.apply(C::SetPhysicsMode(to)).unwrap();
            assert_eq!(e.physics.scene.physics_mode, i32::from(to), "from {from}");
            for i in 0..20 {
                for e in [&mut e, &mut window] {
                    pumps(e, 2000 + i * 33, 1);
                }
            }
            let all = [HAIR, IK, CHAIN];
            let apart = spread(&hair(&e, &all), &hair(&window, &all));
            assert_eq!(apart, 0.0, "from {from} to {to}");
        }
    }
}
