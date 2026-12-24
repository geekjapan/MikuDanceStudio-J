//! What the person can still undo and redo once the agents have taken their edits back: the steps
//! that they could without the agents, with none missing in between, so that no key is lost.

use super::random::{count, Dice};
use super::scene::{Person, IK};
use super::shown::{differ, key_at, keys, keys_bone, person_poses, pose, poses};
use super::{apply, key, run};
use mds_app::editor::Editor;
use mds_app::revision::Conn;
use mds_app::transact::Tx;
use mds_doc::retarget::Target;
use mds_doc::scope::Scope;
use mds_doc::value::Value as V;
use mds_doc::{Command as C, Track};

/// As many as a ring holds.
const SLOTS: usize = 30;

/// The person is at `IK`, whose bones 3 and 5 are theirs, and has nothing to undo. The agents have
/// bones 1 and 2.
pub fn at_ik() -> Editor {
    let mut e = Person::Model.editor();
    apply(&mut e, [C::SelectModel(IK)]);
    let m = e.doc.pmm.models.iter().position(|m| m.slot == IK).unwrap();
    e.doc.edit.models[m].history = Default::default();
    e
}

pub fn person_keys(e: &mut Editor, bone: u32, frame: u32, x: f32) {
    if e.current_frame() != frame {
        e.seek(frame).unwrap();
    }
    apply(e, key(bone, [x; 3]));
}

/// Every key of `IK` is on its track, and the links between them are sound.
fn check(e: &Editor, name: &str) {
    let m = e.doc.pmm.models.iter().find(|m| m.slot == IK).unwrap();
    assert_eq!(m.bone_keys.validate_tracks(), Ok(()), "{name}");
}

/// The person sees the same in both, and has the same keys. Not so the mark of a bone that is not
/// registered: one of an agent may stay when the person undid and did much around its edits.
pub fn same(e: &Editor, twin: &Editor, name: &str) {
    let mut names = differ(&e.doc, &twin.doc);
    names.retain(|n| !n.contains(" edited "));
    assert_eq!(names, [""; 0], "{name}");
    assert!(keys(&e.doc) == keys(&twin.doc), "{name}");
}

/// Steps back `undo` times and forward again. The twin sees the same all the way.
pub fn walk(e: &mut Editor, twin: &mut Editor, undo: usize, name: &str) {
    let steps = [vec![C::Undo; undo], vec![C::Redo; undo]].concat();
    for (n, step) in steps.into_iter().enumerate() {
        let name = format!("{name}: {n}, {step:?}");
        let r = [&mut *e, &mut *twin].map(|e| e.apply(step.clone()));
        assert_eq!(r, [Ok(()), Ok(())], "{name}");
        same(e, twin, &name);
        check(e, &name);
    }
}

/// The keys of an agent move a bone at the frames in between, too. A step that the person makes
/// there holds every bone, and is as if the keys had never been, taken back at once or one by one.
#[test]
fn a_step_from_where_the_keys_of_an_agent_showed_forgets_them() {
    for frames in [[40, 60, 45], [35, 50, 40]] {
        for bones in [[1, 1, 1], [1, 2, 1]] {
            for at_once in [true, false] {
                let name = format!("keys of {bones:?} at {frames:?}, at once {at_once}");
                let [mut e, mut twin] = [(); 2].map(|()| at_ik());
                let mut agent = e.connect();
                let mut revisions = Vec::new();
                for (n, seen) in [34, 47, 55].into_iter().enumerate() {
                    revisions.push(e.revision());
                    let x = 100.5 + n as f32;
                    let done =
                        e.transact(&mut agent, |tx| keys_bone(tx, IK, bones[n], frames[n], x));
                    done.unwrap();
                    for e in [&mut e, &mut twin] {
                        e.seek(seen).unwrap();
                        person_poses(e, IK, 5, n as f32 + 0.5);
                        e.seek(30).unwrap();
                    }
                }
                revisions.truncate(if at_once { 1 } else { 3 });
                for revision in revisions.into_iter().rev() {
                    e.revert(&mut agent, revision).unwrap();
                }
                same(&e, &twin, &name);
                walk(&mut e, &mut twin, 6, &name);
            }
        }
    }
}

/// The ring is full of the person's keys when the agent comes, and they go on after it.
#[test]
fn no_step_is_missing_between_those_that_an_agent_pushed_out() {
    let orders: [fn(u32) -> u32; 3] = [|n| 100 + n, |n| 200 - n, |n| 100 + (n * 17) % 41];
    for (edits, more) in [(1, 1), (2, 1), (3, 5), (25, 3), (3, 29), (25, 33)] {
        for (order, frame) in orders.iter().enumerate() {
            let name = format!("{edits} edits, {more} more, order {order}");
            let [mut e, mut twin] = [(); 2].map(|()| {
                let mut e = at_ik();
                (0..34).for_each(|n| person_keys(&mut e, 3, frame(n), n as f32 + 0.5));
                e
            });
            let mut agent = e.connect();
            let revision = e.revision();
            for n in 0..edits {
                let x = 100.5 + n as f32;
                e.transact(&mut agent, |tx| poses(tx, IK, 1, x)).unwrap();
            }
            for n in 0..more {
                let x = 60.5 + n as f32;
                person_poses(&mut e, IK, 5, x);
                person_poses(&mut twin, IK, 5, x);
            }
            assert_eq!(e.revert(&mut agent, revision), Ok(edits), "{name}");
            walk(&mut e, &mut twin, SLOTS, &name);
        }
    }
}

/// As above, but the person takes some of their last steps back and goes on from there, so that
/// the ring is no longer full.
#[test]
fn a_ring_that_was_full_misses_no_step_either() {
    for (more, back) in [(3, 1), (3, 3), (3, 5), (20, 19), (30, 10)] {
        let name = format!("{more} more, {back} back");
        let [mut e, mut twin] = [(); 2].map(|()| {
            let mut e = at_ik();
            (0..34).for_each(|n| person_keys(&mut e, 3, 100 + n, n as f32 + 0.5));
            e
        });
        let mut agent = e.connect();
        let revision = e.revision();
        for x in [100.5, 101.5, 102.5] {
            e.transact(&mut agent, |tx| poses(tx, IK, 1, x)).unwrap();
        }
        for e in [&mut e, &mut twin] {
            (0..more).for_each(|n| person_poses(e, IK, 5, 60.5 + n as f32));
        }
        // Beyond their own steps come those of the agent.
        let agents = if back > more { 3 } else { 0 };
        apply(&mut e, vec![C::Undo; back + agents]);
        apply(&mut twin, vec![C::Undo; back]);
        for e in [&mut e, &mut twin] {
            person_poses(e, IK, 5, 90.5);
        }
        assert_eq!(e.revert(&mut agent, revision), Ok(3), "{name}");
        walk(&mut e, &mut twin, SLOTS - back + 1, &name);
        // Whatever else there is.
        while e.apply(C::Undo).is_ok() {
            check(&e, &name);
        }
    }
}

/// The person's undone key hangs on a key of the agent. It cannot be done again without that one,
/// in however many steps the agent goes back, and whoever else goes back after it.
#[test]
fn an_undone_key_goes_with_the_key_that_it_hangs_on() {
    for frame in [25, 31, 35] {
        for steps in 0..5 {
            let name = format!("a key at {frame}, way {steps}");
            let mut e = at_ik();
            let before = keys(&e.doc);
            let [mut agent, mut other] = [(); 2].map(|()| e.connect());
            let first = e.revision();
            e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
            let posed = e.revision();
            let does = |tx: &mut Tx| keys_bone(tx, IK, 3, frame, 5.0);
            e.transact(&mut agent, does).unwrap();
            person_keys(&mut e, 3, 30, 4.0);
            apply(&mut e, [C::Undo]);
            let others = e.revision();
            let with = keys(&e.doc);
            if steps >= 3 {
                e.saw(&mut other, &[Scope::Model(IK)]);
                let r = e.transact(&mut other, |tx| poses(tx, IK, 2, 8.0));
                r.unwrap();
            }
            let back = match steps {
                0 => vec![(false, first)],
                1 => vec![(false, posed), (false, first)],
                2 => vec![(false, posed), (false, others)],
                3 => vec![(false, posed), (true, others), (false, first)],
                _ => vec![(true, others), (false, posed), (false, first)],
            };
            for (others, revision) in back {
                let conn = if others { &mut other } else { &mut agent };
                e.revert(conn, revision).unwrap();
                check(&e, &name);
            }
            match steps {
                // The key of the agent is there again.
                2 => {
                    assert!(keys(&e.doc) == with, "{name}");
                    apply(&mut e, [C::Redo]);
                    assert!(key_at(&e, IK, 3, 30).is_some(), "{name}");
                    check(&e, &name);
                }
                _ => {
                    assert!(keys(&e.doc) == before, "{name}");
                    assert!(e.apply(C::Redo).is_err(), "{name}");
                    assert!(keys(&e.doc) == before, "{name}");
                }
            }
            person_keys(&mut e, 3, 33, 8.0);
            check(&e, &name);
        }
    }
}

/// The person undid a key before the agent registered one: it does not hang on it, and can be done
/// again.
#[test]
fn an_undone_key_from_before_those_of_an_agent_stays() {
    for posed in [false, true] {
        let [mut e, mut twin] = [(); 2].map(|()| at_ik());
        let mut agent = e.connect();
        let revision = e.revision();
        if posed {
            e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
        }
        for e in [&mut e, &mut twin] {
            person_keys(e, 5, 30, 4.0);
            apply(e, [C::Undo]);
        }
        e.saw(&mut agent, &[Scope::Model(IK)]);
        let does = |tx: &mut Tx| keys_bone(tx, IK, 2, 60, 5.0);
        e.transact(&mut agent, does).unwrap();
        let edits = 1 + usize::from(posed);
        assert_eq!(e.revert(&mut agent, revision), Ok(edits), "{posed}");
        for e in [&mut e, &mut twin] {
            apply(e, [C::Redo]);
        }
        walk(&mut e, &mut twin, 2, &format!("posed {posed}"));
        assert!(key_at(&e, IK, 5, 30).is_some());
    }
}

/// The person undid the agent's edit and one of their own, and did both again by hand. The agent
/// may go back, but the steps from before know nothing of the new ones.
#[test]
fn what_was_done_again_by_hand_leaves_no_broken_step() {
    let delete = |frame| {
        let track = Track::Bone(3);
        let (from, to) = (frame, frame);
        [
            C::ClearKeySelection,
            C::SelectKeys { track, from, to },
            C::DeleteSelectedKeys,
        ]
    };
    let mut e = at_ik();
    // Between two others, which it is linked to.
    person_keys(&mut e, 3, 50, 1.5);
    apply(&mut e, delete(40));
    let before = keys(&e.doc);
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| {
        tx.at(Target::Model(IK), 0)?;
        run(tx, delete(60))
    })
    .unwrap();
    let after = keys(&e.doc);
    apply(&mut e, [C::Undo, C::Undo]);
    apply(&mut e, delete(40));
    apply(&mut e, delete(60));
    assert!(keys(&e.doc) == after);
    assert_eq!(e.revert(&mut agent, revision), Ok(1));
    assert!(keys(&e.doc) == before);
    while e.apply(C::Undo).is_ok() {
        check(&e, "undone");
    }
    while e.apply(C::Redo).is_ok() {
        check(&e, "redone");
    }
    assert!(keys(&e.doc) == before);
}

/// Two agents, the edits of whom are apart from what the person does.
struct Agents {
    conns: [Conn; 2],
    /// The revisions before their edits.
    before: [Vec<u64>; 2],
}

impl Agents {
    fn new(e: &mut Editor) -> Agents {
        Agents {
            conns: [(); 2].map(|()| e.connect()),
            before: Default::default(),
        }
    }

    /// `frame` for a key, else a pose.
    fn edit(&mut self, e: &mut Editor, who: usize, x: f32, frame: Option<u32>) -> bool {
        let bone = who as u32 + 1;
        let revision = e.revision();
        let conn = &mut self.conns[who];
        let value = Scope::Shown(V::Bone(IK, bone));
        e.saw(conn, &[Scope::Model(IK), value]);
        let r = e.transact(conn, |tx| match frame {
            // Also a bone of the person.
            Some(frame) => keys_bone(tx, IK, if frame % 2 == 0 { bone } else { 3 }, frame, x),
            None => poses(tx, IK, bone, x),
        });
        self.before[who].extend(r.is_ok().then_some(revision));
        r.is_ok()
    }

    /// Goes back to before one of the edits.
    fn back(&mut self, e: &mut Editor, who: usize, dice: &mut Dice) -> bool {
        let before = &mut self.before[who];
        let n = dice.below(before.len() as u64) as usize;
        let done = e.revert(&mut self.conns[who], before[n]).is_ok();
        if done {
            before.truncate(n);
        }
        done
    }
}

/// The person works in a full ring, with undo and redo, while agents pose other bones. Each agent
/// goes back in one step or in several. `None` when that is refused.
fn full(seed: u64) -> Option<()> {
    let mut dice = Dice::new(seed);
    let [mut e, mut twin] = [(); 2].map(|()| at_ik());
    let mut n = 0;
    // How many steps it was.
    let mut does = |e: &mut Editor, twin: &mut Editor, dice: &mut Dice| {
        n += 1;
        let (bone, x) = (dice.of(&[3, 5]), n as f32 + 0.5);
        let keyed = dice.below(3) > 0;
        for e in [e, twin] {
            match keyed {
                true => apply(e, key(bone, [x; 3])),
                false => apply(e, [C::SelectBones(vec![bone]), pose(bone, x)]),
            }
        }
        // The pose and the key are a step each.
        1 + usize::from(keyed)
    };
    let two = seed % 2 == 1;
    let before = dice.of(&[0, 20, 28, 34]);
    let mut agents = Agents::new(&mut e);
    // Whether the steps in the ring are of an agent, the oldest first, and how many of them are not
    // undone; and that many of the twin.
    let (mut steps, mut at, mut twins) = (Vec::<bool>::new(), 0, 0);
    for step in 0..before + dice.of(&[6, 15, 50]) {
        let x = 100.0 + step as f32;
        let (agent, new) = match if step < before { 0 } else { dice.below(10) } {
            0..=3 => (false, does(&mut e, &mut twin, &mut dice)),
            4..=5 if at > 0 => {
                at -= 1;
                apply(&mut e, [C::Undo]);
                if !steps[at] {
                    twins -= 1;
                    apply(&mut twin, [C::Undo]);
                }
                continue;
            }
            6 if at < steps.len() => {
                apply(&mut e, [C::Redo]);
                if !steps[at] {
                    twins += 1;
                    apply(&mut twin, [C::Redo]);
                }
                at += 1;
                continue;
            }
            who => {
                let who = if two { who as usize % 2 } else { 0 };
                if !agents.edit(&mut e, who, x, None) {
                    continue;
                }
                (true, 1)
            }
        };
        steps.truncate(at);
        steps.extend(vec![agent; new]);
        steps.drain(..steps.len().saturating_sub(SLOTS));
        at = steps.len();
        twins = (twins + if agent { 0 } else { new }).min(SLOTS);
    }
    while !agents.before.iter().all(Vec::is_empty) {
        let who = dice.below(2) as usize;
        if !agents.before[who].is_empty() && !agents.back(&mut e, who, &mut dice) {
            return None;
        }
        check(&e, &format!("{seed}"));
    }
    let name = format!("{seed}");
    same(&e, &twin, &name);
    if two {
        // The oldest step may be known to the one agent alone, and pushed out by the other.
        let start = e.snapshot();
        let steps = (0..).take_while(|_| e.apply(C::Undo).is_ok()).count();
        e.restore(start).unwrap();
        assert!(steps + 2 >= twins, "{name}: {steps} of {twins}");
        twins = twins.min(steps);
    }
    walk(&mut e, &mut twin, twins, &name);
    Some(())
}

/// The agents register keys too, also of the person's bones, and go back at any time. What is left
/// to undo and redo leads through sound keys, and to the same ones again.
fn keyed(seed: u64) -> usize {
    let mut dice = Dice::new(seed);
    let mut e = at_ik();
    let mut agents = Agents::new(&mut e);
    let mut backs = 0;
    // No more than a ring holds.
    for n in 0..15 {
        let x = 10.5 + n as f32;
        match dice.below(9) {
            0 => person_poses(&mut e, IK, dice.of(&[3, 5]), x),
            1..=2 => {
                let bone = dice.of(&[3, 5]);
                apply(&mut e, key(bone, [x; 3]));
            }
            3..=4 => drop(e.apply(C::Undo)),
            5 => drop(e.apply(C::Redo)),
            n => {
                let who = n as usize % 2;
                let frame = (dice.below(2) == 0).then(|| 25 + dice.below(11) as u32);
                if dice.below(3) > 0 || agents.before[who].is_empty() {
                    agents.edit(&mut e, who, x, frame);
                } else {
                    backs += usize::from(agents.back(&mut e, who, &mut dice));
                }
            }
        }
        check(&e, &format!("{seed}, step {n}"));
    }
    while e.apply(C::Redo).is_ok() {
        check(&e, &format!("{seed}, redone"));
    }
    let end = keys(&e.doc);
    while e.apply(C::Undo).is_ok() {
        check(&e, &format!("{seed}, undone"));
    }
    while e.apply(C::Redo).is_ok() {}
    assert!(keys(&e.doc) == end, "{seed}");
    backs
}

#[test]
fn random_steps_in_a_full_ring_are_all_there() {
    let count = count();
    let compared = (0..count).filter_map(full).count() as u64;
    println!("{compared} of {count} compared");
    assert!(compared * 3 >= count, "{compared} of {count}");
}

#[test]
fn random_ways_back_leave_sound_keys_to_undo() {
    let count = count();
    let backs: usize = (0..count).map(keyed).sum();
    println!("{backs} ways back in {count}");
    assert!(backs as u64 * 2 >= count, "{backs}");
}
