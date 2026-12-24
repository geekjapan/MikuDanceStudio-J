//! Random orders of a person and two agents. In the end the agents take all their edits back, and
//! the scene is compared with a twin to which they never came.

use super::scene::{Person, CHAIN, FACE, IK};
use super::shown::{differ, keys, person_at, pose};
use super::{apply, files, key, run};
use mds_app::editor::Editor;
use mds_app::revision::Conn;
use mds_app::transact::{Refused, Tx};
use mds_doc::retarget::Target;
use mds_doc::scope::Scope;
use mds_doc::value::Value as V;
use mds_doc::{Command as C, GlobalTrack as G};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// xorshift64, for the same orders everywhere.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..5 {
            dice.below(2);
        }
        dice
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }

    pub fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len() as u64) as usize]
    }
}

type Act = Box<dyn Fn(&mut Editor) -> Result<(), String>>;
type Steps = Box<dyn Fn(&mut Tx) -> Result<(), String>>;

fn all(e: &mut Editor, commands: impl IntoIterator<Item = C>) -> Result<(), String> {
    commands.into_iter().try_for_each(|c| e.apply(c))
}

/// `clock` is the time at which it is done.
fn person(dice: &mut Dice, undo: bool, clock: u64) -> (String, Act) {
    let x = 20.0 + dice.below(50) as f32 * 0.5;
    let slot = dice.of(&[IK, CHAIN]);
    let bone = dice.of(&[2, 4]);
    let frame = dice.of(&[20, 30, 45, 50]);
    let posed = move || {
        [
            C::SelectModel(slot),
            C::SelectBones(vec![bone]),
            pose(bone, x),
        ]
    };
    let step: Act;
    let name = match dice.below(if undo { 17 } else { 15 }) {
        0 | 1 => {
            step = Box::new(move |e| e.seek(frame));
            format!("to {frame}")
        }
        2 => {
            step = Box::new(move |e| e.apply(C::SelectModel(slot)));
            format!("selects {slot}")
        }
        3 => {
            step = Box::new(|e| e.apply(C::SelectCameraMode));
            "camera mode".into()
        }
        4 | 5 => {
            step = Box::new(move |e| all(e, posed()));
            format!("poses {slot} {bone} {x}")
        }
        6 => {
            step = Box::new(move |e| all(e, posed().into_iter().chain([C::RegisterBoneKeys])));
            format!("registers {slot} {bone} {x}")
        }
        7 => {
            let value = x / 50.0;
            let morph = [C::SelectModel(FACE), C::SetMorph { morph: 2, value }];
            step = Box::new(move |e| all(e, morph.clone()));
            format!("morph {value}")
        }
        8 => {
            step = Box::new(move |e| e.edit_camera_controls(|c| c.distance = -x));
            format!("camera {x}")
        }
        9 => {
            step = Box::new(move |e| {
                e.apply(C::SelectCameraMode)?;
                e.edit_camera_controls(|c| c.distance = -x)?;
                e.apply(C::RegisterGlobalKeys(vec![G::Camera]))
            });
            format!("registers the camera {x}")
        }
        10 => {
            step = Box::new(|e| {
                let on = e.doc.pmm.appearance.follow_camera == 0;
                e.apply(C::SetFollowCamera(on))
            });
            "camera follow".into()
        }
        11 => {
            let stop = dice.below(2) == 0;
            step = Box::new(move |e| {
                e.options.from_current = true;
                e.options.stop_at_playhead = stop;
                e.toggle_play(clock)?;
                for i in 0..6 {
                    e.pump(clock + i * 33)?;
                }
                match e.playing() {
                    true => e.toggle_play(clock + 200),
                    false => Ok(()),
                }
            });
            format!("plays, to the playhead {stop}")
        }
        12 => {
            step = Box::new(move |e| e.apply(C::DeleteModel(slot)));
            format!("deletes {slot}")
        }
        13 => {
            step = Box::new(|e| e.load_model(&files().join("chain8.pmx")));
            "loads a model".into()
        }
        14 => {
            step = Box::new(|e| {
                e.apply(C::SelectModel(IK))?;
                let m = e.doc.pmm.models.iter().find(|m| m.slot == IK);
                let ik = m.and_then(|m| m.ik_pose.first()).ok_or("no IK chain")?;
                let on = *ik == 0;
                e.apply(C::SetIkEnabled { chain: 0, on })
            });
            "switches the IK".into()
        }
        15 => {
            step = Box::new(move |e| all(e, [C::SelectModel(slot), C::Undo]));
            format!("Ctrl+Z on {slot}")
        }
        _ => {
            step = Box::new(move |e| all(e, [C::SelectModel(slot), C::Redo]));
            format!("Ctrl+X on {slot}")
        }
    };
    (name, step)
}

/// With `swaps` it also deletes models and puts others into their slots.
fn agent(dice: &mut Dice, swaps: bool) -> (String, Steps) {
    let x = 100.0 + dice.below(100) as f32;
    let slot = dice.of(&[IK, CHAIN]);
    let bone = dice.of(&[1, 3]);
    let frame = dice.of(&[30, 45, 90]);
    let steps: Steps;
    let camera = move |tx: &mut Tx| {
        let mut c = tx.doc().camera_controls();
        c.distance = -x;
        run(tx, [c.into()])
    };
    let name = match dice.below(if swaps { 16 } else { 11 }) {
        0..=2 => {
            steps = Box::new(move |tx| {
                tx.here(Some(Target::Model(slot)))?;
                run(tx, [pose(bone, x)])
            });
            format!("poses {slot} {bone} {x}")
        }
        3 | 4 => {
            steps = Box::new(move |tx| {
                tx.at(Target::Model(slot), frame)?;
                run(tx, key(bone, [x; 3]))
            });
            format!("key {slot} {bone} at {frame} {x}")
        }
        5 => {
            steps = Box::new(move |tx| {
                tx.here(Some(Target::Scene))?;
                camera(tx)
            });
            format!("camera {x}")
        }
        6 => {
            steps = Box::new(move |tx| {
                tx.at(Target::Scene, frame)?;
                camera(tx)?;
                run(tx, [C::RegisterGlobalKeys(vec![G::Camera])])
            });
            format!("camera key at {frame} {x}")
        }
        7 => {
            let (color, direction) = ([x / 300.0; 3], [1.0, 0.0, 0.0]);
            steps = Box::new(move |tx| {
                tx.here(Some(Target::Scene))?;
                run(tx, [C::SetLight { color, direction }])
            });
            format!("light {x}")
        }
        8 => {
            steps = Box::new(move |tx| {
                tx.here(Some(Target::Model(slot)))?;
                run(tx, [pose(bone, x)])?;
                tx.at(Target::Model(slot), 45)?;
                run(tx, key(0, [x; 3]))
            });
            format!("poses {slot} {bone} {x} and a key")
        }
        9 => {
            let value = x / 200.0;
            steps = Box::new(move |tx| {
                tx.here(Some(Target::Model(FACE)))?;
                run(tx, [C::SetMorph { morph: 1, value }])
            });
            format!("morph {value}")
        }
        10 => {
            steps = Box::new(|tx| tx.load_model(&files().join("chain8.pmx")).map(|_| ()));
            "loads a model".into()
        }
        11 => {
            steps = Box::new(move |tx| run(tx, [C::DeleteModel(slot)]));
            format!("deletes {slot}")
        }
        n => {
            let file = dice.of(&["chain8.pmx", "chain8_ik.pmx", "morph4.pmx"]);
            steps = Box::new(move |tx| {
                run(tx, [C::DeleteModel(slot)])?;
                let slot = tx.load_model(&files().join(file))?;
                if n < 14 {
                    return Ok(());
                }
                tx.here(Some(Target::Model(slot)))?;
                run(tx, [pose(1, x)])
            });
            format!("puts {file} for {slot}, posed {}", n >= 14)
        }
    };
    (name, steps)
}

/// What the agents of these orders may write.
fn everything() -> Vec<Scope> {
    let model = |slot| {
        let bones = (0..8).map(move |b| Scope::Shown(V::Bone(slot, b)));
        let morphs = (0..4).map(move |m| Scope::Shown(V::Morph(slot, m)));
        [Scope::Model(slot)].into_iter().chain(bones).chain(morphs)
    };
    let scene = [
        Scope::Objects,
        Scope::Camera,
        Scope::Light,
        Scope::Effects,
        Scope::Shown(V::Camera),
        Scope::Shown(V::Light),
    ];
    (0..8).flat_map(model).chain(scene).collect()
}

/// Everything that a refused edit must leave alone.
fn state(e: &Editor) -> String {
    let bodies = e.physics.body_poses().unwrap();
    format!("{:?} {:?} {bodies:?} {}", e.doc, e.options, e.modified)
}

/// What is not as in the twin. The view angle of the camera and, in model mode, where it looks
/// from may be: it is one value, and a key of an agent moved it before the person looked around.
fn differs(e: &Editor, twin: &Editor, swaps: bool) -> Vec<String> {
    let mut names = differ(&e.doc, &twin.doc);
    let model_mode = e.doc.pmm.settings.options[0] == 0;
    names.retain(|n| {
        let of_view = model_mode && n.starts_with("camera");
        // A model that comes back has its first bone selected.
        let selected = swaps && n.contains(" select");
        !n.contains("edited") && n != "mode" && n != "fov" && !of_view && !selected
    });
    if keys(&e.doc) != keys(&twin.doc) {
        names.push("keys".into());
    }
    names
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    /// As the twin.
    Same,
    /// Not as the twin.
    Differs,
    /// An edit could not be taken back.
    Refused,
    /// The person did something in the twin that has no equal, such as Ctrl+Z.
    NoTwin,
    /// A panic, a broken track, or a refusal that changed something.
    Broken,
}

struct Order {
    log: Vec<String>,
    e: Editor,
    twin: Editor,
    agents: Vec<Conn>,
    /// The edits that were not taken back: the agent, and the revision before.
    open: Vec<(usize, u64)>,
}

impl Order {
    fn say(&mut self, line: String) {
        self.log.push(line);
    }

    /// Takes the edit back, and with it the later ones of its agent.
    fn revert(&mut self, (agent, revision): (usize, u64)) -> bool {
        let r = self.e.revert(&mut self.agents[agent], revision);
        self.say(format!("agent {agent} back to {revision}: {r:?}"));
        if r.is_ok() {
            self.open.retain(|o| o.0 != agent || o.1 < revision);
        }
        r.is_ok()
    }
}

fn quiet<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        let text = p.downcast_ref::<String>().map(String::as_str);
        text.or_else(|| p.downcast_ref::<&str>().copied())
            .unwrap_or("a panic")
            .to_string()
    })
}

fn order(seed: u64, swaps: bool) -> (End, Vec<String>) {
    let mut dice = Dice::new(seed);
    let who = dice.of(&[
        Person::Model,
        Person::Unregistered,
        Person::UnregisteredScene,
        Person::SameModel,
        Person::Scene,
    ]);
    let undo = dice.below(3) == 0;
    let mut e = person_at(who);
    let agents = vec![e.connect(), e.connect()];
    let mut o = Order {
        log: vec![format!("order {seed}, {who:?}")],
        twin: person_at(who),
        e,
        agents,
        open: Vec::new(),
    };
    let mut has_twin = !undo;
    let start = [o.e.doc.clone(), o.twin.doc.clone()];
    // An agent that deletes the selected model leaves the person in camera mode.
    let same_mode = |o: &Order| {
        let mode = |e: &Editor| e.doc.pmm.settings.options[0];
        mode(&o.e) == mode(&o.twin)
    };
    // What the person does without the model that an agent deleted has no equal in the twin: with
    // the one in its place, in the other mode, or to the frame, which drops the pose and keeps it
    // to undo.
    let no_equal = |o: &Order, name: &str| {
        let gone = |slot| {
            let there = [&o.e, &o.twin].into_iter().zip(&start);
            let there = there.map(|(e, start)| e.doc.same_model(start, slot));
            there.collect::<Vec<_>>() == [false, true]
        };
        let gone: Vec<u8> = [IK, CHAIN].into_iter().filter(|s| gone(*s)).collect();
        let slot = match name {
            "switches the IK" => Some(IK),
            _ => name.split(' ').nth(1).and_then(|n| n.parse().ok()),
        };
        let moves = name.starts_with("to ") || name.starts_with("plays");
        !same_mode(o) || moves && !gone.is_empty() || slot.is_some_and(|s| gone.contains(&s))
    };
    let mut clock = 100_000;
    for _ in 0..4 + dice.below(9) {
        clock += 1000;
        if dice.below(5) < 2 {
            let (name, step) = person(&mut dice, undo, clock);
            has_twin &= !(swaps && no_equal(&o, &name));
            let r = quiet(|| step(&mut o.e));
            o.say(format!("the person {name}: {r:?}"));
            let Ok(r) = r else {
                return (End::Broken, o.log);
            };
            let in_twin = quiet(|| step(&mut o.twin));
            has_twin &= in_twin.is_ok_and(|t| t.is_ok() == r.is_ok());
            if dice.below(2) == 0 {
                o.e.revision();
            }
        } else if !o.open.is_empty() && dice.below(4) == 0 {
            let edit = o.open[dice.below(o.open.len() as u64) as usize];
            o.e.revision();
            let before = state(&o.e);
            if !o.revert(edit) && state(&o.e) != before {
                o.say("the refusal changed something".into());
                return (End::Broken, o.log);
            }
        } else {
            let agent_n = dice.below(2) as usize;
            let (name, steps) = agent(&mut dice, swaps);
            if dice.below(3) > 0 {
                o.e.saw(&mut o.agents[agent_n], &everything());
            }
            let revision = o.e.revision();
            let before = state(&o.e);
            let r = o.e.transact(&mut o.agents[agent_n], |tx| steps(tx));
            o.say(format!("agent {agent_n} {name}: {r:?}"));
            if r.is_ok() {
                if o.e.revision() != revision {
                    o.open.push((agent_n, revision));
                }
            } else if state(&o.e) != before || matches!(r, Err(Refused::Panicked(_))) {
                o.say("the refusal changed something, or it panicked".into());
                return (End::Broken, o.log);
            }
        }
        if dice.below(3) == 0 {
            for i in 0..3 {
                let now = clock + 500 + i * 33;
                let r = quiet(|| o.e.pump(now));
                let _ = quiet(|| o.twin.pump(now));
                if r != Ok(Ok(())) {
                    o.say(format!("the pump: {r:?}"));
                    return (End::Broken, o.log);
                }
            }
        }
    }
    while let Some(edit) = o.open.pop() {
        if !o.revert(edit) {
            return (End::Refused, o.log);
        }
    }
    let mut models = o.e.doc.pmm.models.iter();
    if !models.all(|m| m.bone_keys.validate_tracks().is_ok()) {
        o.say("a broken track".into());
        return (End::Broken, o.log);
    }
    let slots = |e: &Editor| -> Vec<u8> { e.doc.pmm.models.iter().map(|m| m.slot).collect() };
    if !has_twin || swaps && !same_mode(&o) || slots(&o.e) != slots(&o.twin) {
        return (End::NoTwin, o.log);
    }
    let names = differs(&o.e, &o.twin, swaps);
    if !names.is_empty() {
        o.say(format!("not as the twin: {names:?}"));
        return (End::Differs, o.log);
    }
    for slot in [IK, CHAIN] {
        if !slots(&o.e).contains(&slot) {
            continue;
        }
        for e in [&mut o.e, &mut o.twin] {
            apply(e, [C::SelectModel(slot)]);
        }
        let again = if swaps { 5 } else { 0 };
        for (n, step) in [vec![C::Undo; 5], vec![C::Redo; again]]
            .concat()
            .iter()
            .enumerate()
        {
            let done = [&mut o.e, &mut o.twin].map(|e| e.apply(step.clone()));
            let names = differs(&o.e, &o.twin, swaps);
            if done[0].is_ok() != done[1].is_ok() || !names.is_empty() {
                o.say(format!("{n}, {step:?} on {slot}: {done:?} {names:?}"));
                return (End::Differs, o.log);
            }
        }
    }
    (End::Same, o.log)
}

/// How the orders from 0 to `count` end.
fn ends(count: u64, swaps: bool) -> BTreeMap<End, usize> {
    let next = AtomicU64::new(0);
    let found = Mutex::new((BTreeMap::new(), Vec::new()));
    // With more of them, the kernel takes longer to give out the memory than they gain.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let seed = next.fetch_add(1, Ordering::Relaxed);
                if seed >= count {
                    break;
                }
                let r = quiet(|| order(seed, swaps));
                let (end, log) = r.unwrap_or_else(|e| (End::Broken, vec![format!("{seed}: {e}")]));
                let mut found = found.lock().unwrap();
                *found.0.entry(end).or_insert(0) += 1;
                if matches!(end, End::Differs | End::Broken) {
                    found.1.push(log);
                }
            });
        }
    });
    let (ends, mut logs) = found.into_inner().unwrap();
    logs.sort_by_key(Vec::len);
    for log in &logs {
        println!("{}\n", log.join("\n  "));
    }
    println!("{count} orders, swaps {swaps}: {ends:?}");
    ends
}

pub fn count() -> u64 {
    let count = std::env::var("MDS_RANDOM_ORDERS");
    count.map_or(200, |n| n.parse().unwrap())
}

/// `least` and `most` are for the first 200 orders and for all 8,000: how many come back as in the
/// twin at least, and how many are refused and differ at most.
fn check(swaps: bool, least: [usize; 2], most: [[usize; 2]; 2]) {
    let count = count();
    let ends = ends(count, swaps);
    let of = |end| ends.get(&end).copied().unwrap_or(0);
    assert_eq!(of(End::Broken), 0);
    let n = match count {
        200 => 0,
        8000 => 1,
        _ => return,
    };
    assert!(of(End::Same) >= least[n]);
    assert!(of(End::Refused) <= most[n][0] && of(End::Differs) <= most[n][1]);
}

/// The first 200 orders. `MDS_RANDOM_ORDERS=8000` runs all that `docs/RUST_TEST_PARITY.md` tells
/// of, which takes minutes. An agent that refused everything would also leave no difference, so
/// what comes back as in the twin is counted too.
#[test]
fn random_orders_leave_what_the_person_did() {
    check(false, [111, 4132], [[38, 1], [1793, 24]]);
}

/// The same, and the agents delete the models of the person and put others into their slots.
#[test]
fn random_orders_with_other_models_leave_what_the_person_did() {
    check(true, [63, 2491], [[57, 1], [2569, 21]]);
}
