//! Edits of the values on screen: steps that name no frame. They stay as if the person had set
//! them, the person's selection and mode stay too, and one Ctrl+Z takes a pose back.

use super::scene::{accessory, Person, CHAIN, FACE, IK};
use super::{apply, key, run, spread, Agent as _, TURN};
use mds_app::editor::Editor;
use mds_app::transact::{Refused, Tx};
use mds_doc::retarget::Target;
use mds_doc::scope::Scope;
use mds_doc::value::Value as V;
use mds_doc::{Command as C, Document, ModelFlag, Track};
use mds_formats::key_pool::{Key, KeyPool};
use std::collections::BTreeMap;

pub fn pose(bone: u32, x: f32) -> C {
    C::SetBonePose {
        bone,
        translation: [x; 3],
        rotation: TURN,
    }
}

/// The person with a step of `IK` to undo and one to redo, unless they pose it themselves.
pub fn person_at(who: Person) -> Editor {
    match who {
        Person::SameModel | Person::CameraFollows => who.editor(),
        _ => who.with_history(),
    }
}

pub type Steps = fn(&mut Tx) -> Result<(), String>;

/// An agent poses a bone on screen.
pub fn poses(tx: &mut Tx, slot: u8, bone: u32, x: f32) -> Result<(), String> {
    tx.here(Some(Target::Model(slot)))?;
    run(tx, [pose(bone, x)])
}

/// An agent registers a bone at `frame`.
pub fn keys_bone(tx: &mut Tx, slot: u8, bone: u32, frame: u32, x: f32) -> Result<(), String> {
    tx.at(Target::Model(slot), frame)?;
    run(tx, key(bone, [x; 3]))
}

/// The person selects a bone and poses it.
pub fn person_poses(e: &mut Editor, slot: u8, bone: u32, x: f32) {
    let select = [C::SelectModel(slot), C::SelectBones(vec![bone])];
    apply(e, select.into_iter().chain([pose(bone, x)]));
}

/// Where a bone is, by the first of its position, and whether it is marked as edited.
pub fn bone(e: &Editor, slot: u8, bone: usize) -> (f32, bool) {
    let m = e.doc.pmm.models.iter().find(|m| m.slot == slot).unwrap();
    let b = &m.bone_pose[bone];
    (b.translation[0], b.flags[1] != 0)
}

/// The first of the position in the key of `bone` at `frame`, which is not 0.
pub fn key_at(e: &Editor, slot: u8, bone: u32, frame: u32) -> Option<f32> {
    let m = e.doc.pmm.models.iter().find(|m| m.slot == slot).unwrap();
    let mut key = m.bone_keys.get(bone)?;
    while key.next != 0 {
        key = m.bone_keys.get(key.next)?;
        if key.frame == frame {
            return Some(key.position[0]);
        }
    }
    None
}

/// All keys, without their marks.
pub fn keys(doc: &Document) -> String {
    fn pool<K: Key + Clone + std::fmt::Debug>(p: &KeyPool<K>, unmark: fn(&mut K)) -> String {
        let mut p = p.clone();
        p.values_mut().for_each(unmark);
        format!("{:?} {:?}\n", p.heads(), p.records())
    }
    let p = &doc.pmm;
    let mut out = String::new();
    for m in &p.models {
        out += &format!("{}\n", m.slot);
        out += &pool(&m.bone_keys, |k| k.allocated = 0);
        out += &pool(&m.morph_keys, |k| k.allocated = 0);
        out += &pool(&m.display_keys, |k| k.allocated = 0);
    }
    out += &pool(&p.camera, |k| k.selected = 0);
    out += &pool(&p.light, |k| k.selected = 0);
    out += &pool(&p.self_shadow, |k| k.selected = 0);
    out += &pool(&p.gravity, |k| k.selected = 0);
    for a in &p.accessories {
        out += &pool(&a.keys, |k| k.selected = 0);
    }
    out
}

/// What the person sees and has in hand, by name.
pub fn view(doc: &Document) -> BTreeMap<String, String> {
    let (p, e) = (&doc.pmm, &doc.edit);
    let mut out = BTreeMap::new();
    let mut add = |name: String, value: &dyn std::fmt::Debug| {
        out.insert(name, format!("{value:?}"));
    };
    let t = &p.timeline;
    add("mode".into(), &p.settings.options);
    add("fov".into(), &p.settings.camera_fov);
    add("selected model".into(), &p.selected_model_slot);
    add("selected accessory".into(), &p.selected_accessory_slot);
    add(
        "frame".into(),
        &(t.current_frame, t.start_frame, t.edit_mode),
    );
    let c = &p.camera_state;
    add("camera".into(), &(&c[..3], &c[5..]));
    add("camera offset".into(), &&c[3..5]);
    add("perspective".into(), &p.camera_perspective);
    add("appearance".into(), &p.appearance);
    add("light".into(), &p.light_state);
    add("physics".into(), &p.physics);
    add("shadow".into(), &(p.physics_interval, e.self_shadow_mode));
    add("track list".into(), &p.display_list_scroll);
    add(
        "copied keys".into(),
        &(&e.model_clipboard, &e.global_clipboard),
    );
    add(
        "copied pose".into(),
        &(&e.bone_pose_clipboard, &e.curve_clipboard),
    );
    for m in &p.models {
        let slot = m.slot;
        for (i, b) in m.bone_pose.iter().enumerate() {
            add(format!("{slot} bone {i}"), &(b.translation, b.rotation));
            add(format!("{slot} edited {i}"), &b.flags[1]);
            add(format!("{slot} selected {i}"), &b.flags[2]);
        }
        add(format!("{slot} morphs"), &m.morph_pose);
        add(format!("{slot} IK"), &m.ik_pose);
        add(format!("{slot} parents"), &m.selector_pose);
        let mut selection = m.selection.clone();
        selection.max_frame = 0;
        add(format!("{slot} selection"), &selection);
    }
    for a in &p.accessories {
        add(format!("accessory {}", a.slot), &a.state);
    }
    out
}

/// The names of what is not the same in both views.
pub fn differ(a: &Document, b: &Document) -> Vec<String> {
    let (a, b) = (view(a), view(b));
    let names = a
        .keys()
        .chain(b.keys().filter(|name| !a.contains_key(*name)));
    names.filter(|n| a.get(*n) != b.get(*n)).cloned().collect()
}

/// Everything that a refused edit must leave alone.
pub fn state(e: &Editor) -> String {
    let bodies = e.physics.body_poses().unwrap();
    let settles = e.physics.settling();
    format!(
        "{:?} {:?} {bodies:?} {settles} {}",
        e.doc, e.options, e.modified
    )
}

/// Where an operation acts.
enum At {
    /// On the values of the target, or of the mode the person is in.
    Here(Option<Target>),
    /// It is a setting of the scene.
    Anywhere,
}

/// An operation without a frame.
struct Operation {
    name: &'static str,
    at: At,
    /// The model that the person selects for the same command.
    model: Option<u8>,
    command: fn(&Document) -> C,
    /// What an agent must have read for it.
    scope: Scope,
    /// What is not as before on screen.
    shows: &'static [&'static str],
}

impl Operation {
    fn run(&self, tx: &mut Tx) -> Result<(), String> {
        if let At::Here(target) = self.at {
            tx.here(target)?;
        }
        let command = (self.command)(tx.doc());
        run(tx, [command])
    }
}

fn ik(doc: &Document) -> C {
    let on = doc.pmm.models[usize::from(IK)].ik_pose[0] == 0;
    C::SetIkEnabled { chain: 0, on }
}

fn model_visible(doc: &Document) -> C {
    let m = &doc.pmm.models[usize::from(IK)];
    C::SetModelFlag {
        flag: ModelFlag::Visible,
        on: m.selection.load_complete == 0,
    }
}

fn gravity(acceleration: f32, noise: i32, direction: [f32; 3]) -> C {
    C::SetGravity {
        acceleration,
        noise,
        direction,
        noise_enabled: noise != 0,
    }
}

const RANGE: C = C::SetPlayback {
    looped: true,
    return_to_start: true,
    from_current: false,
    start_frame: 5,
    stop_frame: 25,
};

/// The 17 of the prototype.
fn operations() -> [Operation; 17] {
    let on_model = |name, slot, command, value, shows| Operation {
        name,
        at: At::Here(Some(Target::Model(slot))),
        model: Some(slot),
        command,
        scope: Scope::Shown(value),
        shows,
    };
    let on_scene = |name, command, value, shows| Operation {
        name,
        at: At::Here(Some(Target::Scene)),
        model: None,
        command,
        scope: Scope::Shown(value),
        shows,
    };
    let setting = |name, command, scope, shows| Operation {
        name,
        at: At::Anywhere,
        model: None,
        command,
        scope,
        shows,
    };
    [
        on_model(
            "bone pose",
            IK,
            |_| pose(1, 9.0),
            V::Bone(IK, 1),
            &["4 bone 1", "4 edited 1"],
        ),
        on_model(
            "morph",
            FACE,
            |_| C::SetMorph {
                morph: 1,
                value: 0.99,
            },
            V::Morph(FACE, 1),
            &["6 morphs"],
        ),
        on_scene(
            "camera",
            |doc| {
                let mut camera = doc.camera_controls();
                camera.distance = -12.0;
                camera.into()
            },
            V::Camera,
            &["camera", "camera offset"],
        ),
        on_scene(
            "light",
            |_| C::SetLight {
                color: [0.3; 3],
                direction: [1.0, 0.0, 0.0],
            },
            V::Light,
            &["light"],
        ),
        on_scene(
            "gravity",
            |_| gravity(1.0, 0, [1.0, 0.0, 0.0]),
            V::Gravity,
            &["physics"],
        ),
        on_scene(
            "gravity noise",
            |_| gravity(9.8, 5, [0.0, -1.0, 0.0]),
            V::Gravity,
            &["physics"],
        ),
        on_scene(
            "self shadow",
            |_| C::SetSelfShadow {
                mode: 2,
                distance: 0.03,
            },
            V::SelfShadow,
            &["shadow"],
        ),
        on_scene(
            "accessory",
            |doc| accessory(doc, 0, |a| (a.position, a.scale) = ([7.0; 3], 3.0)),
            V::Accessory(0),
            &["accessory 0"],
        ),
        on_model("IK", IK, ik, V::Ik(IK, 0), &["4 IK"]),
        on_model(
            "model visible",
            IK,
            model_visible,
            V::Visible(IK),
            &["4 selection"],
        ),
        setting("play range", |_| RANGE, Scope::Playback, &[]),
        Operation {
            name: "camera follow",
            at: At::Here(None),
            model: None,
            command: |doc| C::SetFollowCamera(doc.pmm.appearance.follow_camera == 0),
            scope: Scope::Playback,
            // To follow it takes all of these from the keys.
            shows: &[
                "appearance",
                "camera",
                "camera offset",
                "fov",
                "perspective",
                "light",
                "physics",
                "shadow",
                "accessory 0",
                "accessory 1",
            ],
        },
        setting(
            "auto interpolation",
            |doc| C::SetAutoInterpolation(!doc.edit.auto_interpolation),
            Scope::KeyOptions,
            &[],
        ),
        setting(
            "physics mode",
            |_| C::SetPhysicsMode(1),
            Scope::Settings,
            &["physics"],
        ),
        Operation {
            scope: Scope::Model(IK),
            ..on_model(
                "edge scale",
                IK,
                |_| C::SetEdgeScale(0.77),
                V::Visible(IK),
                &[],
            )
        },
        setting(
            "picture size",
            |_| C::SetRenderSize {
                width: 333,
                height: 222,
            },
            Scope::Settings,
            &[],
        ),
        setting(
            "frames a second",
            |_| C::SetFpsLimit(7.5),
            Scope::Settings,
            &[],
        ),
    ]
}

/// What an operation may leave that is not on screen.
fn settings(doc: &Document) -> String {
    let (p, e) = (&doc.pmm, &doc.edit);
    let size = (p.settings.render_width, p.settings.render_height);
    let t = &p.timeline;
    let play = (t.playback_loop, t.return_to_start, t.start_at_current);
    let range = (t.play_start_frame, t.play_stop_frame);
    let edges: Vec<f32> = p.models.iter().map(|m| m.edge_scale).collect();
    let boxes = (e.auto_interpolation, e.physics_checkbox);
    format!(
        "{size:?} {:?} {play:?} {range:?} {edges:?} {boxes:?}",
        p.view
    )
}

/// 17 operations and 6 people: each leaves what the same command of the window leaves, nothing
/// else on screen, and goes back without a trace, whether it fails later or is taken back.
#[test]
fn an_operation_without_a_frame_stays_as_the_command_of_the_window_does() {
    let people = &Person::ALL[..6];
    for person in people {
        let (mut e, mut window) = (person_at(*person), person_at(*person));
        let start = window.snapshot();
        for operation in operations() {
            let name = format!("{person:?}, {}", operation.name);
            let mut agent = e.connect();
            let revision = e.revision();
            e.modified = false;
            let before = (state(&e), e.doc.save().unwrap(), e.doc.clone());

            let failed = e.transact(&mut agent, |tx| {
                operation.run(tx)?;
                keys_bone(tx, CHAIN, 1, 45, 3.0)?;
                operation.run(tx)?;
                Err::<(), _>("stop".to_string())
            });
            assert_eq!(failed, Err(Refused::Failed("stop".into())), "{name}");
            let panicked = e.transact(&mut agent, |tx| -> Result<(), String> {
                operation.run(tx)?;
                panic!("stop");
            });
            assert_eq!(panicked, Err(Refused::Panicked("stop".into())), "{name}");
            assert!(state(&e) == before.0, "{name}: left something");

            e.transact(&mut agent, |tx| operation.run(tx)).unwrap();
            window.restore(start.clone()).unwrap();
            if let Some(slot) = operation.model {
                apply(&mut window, [C::SelectModel(slot)]);
            }
            let command = (operation.command)(&window.doc);
            apply(&mut window, [command]);
            let (seen, by_window) = (view(&e.doc), view(&window.doc));
            for shown in operation.shows.iter().filter(|n| **n != "camera offset") {
                assert_eq!(seen[*shown], by_window[*shown], "{name}: {shown}");
            }
            assert_eq!(settings(&e.doc), settings(&window.doc), "{name}");
            assert_eq!(e.options, window.options, "{name}");
            let mut other = differ(&e.doc, &before.2);
            other.retain(|n| !operation.shows.contains(&n.as_str()));
            assert_eq!(other, [""; 0], "{name}");

            let changed = state(&e) != before.0;
            assert!(changed || *person != Person::Model, "{name}: did nothing");
            assert_eq!(e.revision() != revision, changed, "{name}: counted");
            let kept = operation.scope != Scope::KeyOptions;
            assert_eq!(e.modified, changed && kept, "{name}");
            for i in 0..3 {
                e.pump(3000 + i * 33).unwrap();
            }
            let back = e.revert(&mut agent, revision);
            assert_eq!(back, Ok(usize::from(changed)), "{name}");
            assert_eq!(differ(&e.doc, &before.2), [""; 0], "{name}: taken back");
            assert!(e.doc.save().unwrap() == before.1, "{name}: saved bytes");
            assert_eq!(settings(&e.doc), settings(&before.2), "{name}");
        }
    }
}

/// What the person does, by the operation of the agent, and whether that is in its way.
type Interruption = (&'static str, &'static str, fn(&mut Editor), bool);

const INTERRUPTIONS: [Interruption; 20] = [
    (
        "bone pose",
        "the same bone",
        |e| person_poses(e, IK, 1, 4.0),
        true,
    ),
    (
        "bone pose",
        "another bone",
        |e| person_poses(e, IK, 3, 4.0),
        false,
    ),
    ("bone pose", "another frame", |e| e.seek(50).unwrap(), true),
    (
        "bone pose",
        "another frame and back",
        |e| {
            e.seek(50).unwrap();
            // Another agent looks.
            e.revision();
            e.seek(30).unwrap();
        },
        true,
    ),
    (
        "bone pose",
        "another frame and back, unseen",
        |e| {
            e.seek(50).unwrap();
            e.seek(30).unwrap();
        },
        false,
    ),
    (
        "bone pose",
        "a key of another bone",
        |e| {
            let select = [C::SelectModel(IK), C::SelectBones(vec![3])];
            apply(e, select.into_iter().chain([C::RegisterBoneKeys]));
        },
        false,
    ),
    ("morph", "the same morph", |e| slide(e, 1), true),
    ("morph", "another morph", |e| slide(e, 2), false),
    ("camera", "the camera", turn_camera, true),
    ("light", "the camera", turn_camera, false),
    (
        "gravity noise",
        "the gravity noise",
        |e| apply(e, [gravity(9.8, 7, [0.0, -1.0, 0.0])]),
        true,
    ),
    (
        "play range",
        "the range",
        |e| e.options.start_frame = 11,
        true,
    ),
    ("play range", "the loop", |e| e.options.looped ^= true, true),
    (
        "play range",
        "camera follow",
        |e| {
            let on = e.doc.pmm.appearance.follow_camera == 0;
            apply(e, [C::SetFollowCamera(on)]);
        },
        true,
    ),
    (
        "camera follow",
        "the range",
        |e| e.options.start_frame = 11,
        true,
    ),
    (
        "auto interpolation",
        "the same box",
        |e| apply(e, [C::SetAutoInterpolation(false)]),
        true,
    ),
    (
        "IK",
        "the same chain",
        |e| {
            let ik = ik(&e.doc);
            apply(e, [C::SelectModel(IK), ik]);
        },
        true,
    ),
    (
        "model visible",
        "the same model",
        |e| {
            let hide = model_visible(&e.doc);
            apply(e, [C::SelectModel(IK), hide]);
        },
        true,
    ),
    (
        "accessory",
        "the same accessory",
        |e| {
            let moved = accessory(&e.doc, 0, |a| a.position = [2.0; 3]);
            apply(e, [moved]);
        },
        true,
    ),
    (
        "self shadow",
        "its distance",
        |e| apply(e, [C::SetSelfShadowSlider(77)]),
        true,
    ),
];

fn slide(e: &mut Editor, morph: u32) {
    let value = 0.11;
    apply(e, [C::SelectModel(FACE), C::SetMorph { morph, value }]);
}

fn turn_camera(e: &mut Editor) {
    e.edit_camera_controls(|c| c.rotation[1] += 0.3).unwrap();
}

/// 15 of the 20 are in the way, and are not any more once the agent has read what they changed.
#[test]
fn only_a_change_of_the_same_value_is_in_the_way() {
    let operations = operations();
    let mut e = person_at(Person::Model);
    let start = e.snapshot();
    let refused = INTERRUPTIONS.iter().filter(|i| i.3).count();
    assert_eq!(refused, 15);
    for (name, what, act, in_the_way) in INTERRUPTIONS {
        e.restore(start.clone()).unwrap();
        let operation = operations.iter().find(|o| o.name == name).unwrap();
        let mut agent = e.connect();
        act(&mut e);
        e.revision();
        let before = state(&e);
        let r = e.transact(&mut agent, |tx| operation.run(tx));
        if !in_the_way {
            assert_eq!(r, Ok(()), "{name}, {what}");
            continue;
        }
        let conflict = Refused::Conflict(vec![operation.scope]);
        assert_eq!(r, Err(conflict), "{name}, {what}");
        assert!(state(&e) == before, "{name}, {what}: changed something");
        e.saw(&mut agent, &[operation.scope]);
        let r = e.transact(&mut agent, |tx| operation.run(tx));
        assert_eq!(r, Ok(()), "{name}, {what}: read again");
    }
}

#[test]
fn a_key_does_not_care_for_the_pose_on_screen() {
    let mut e = person_at(Person::Model);
    let mut agent = e.connect();
    e.seek(52).unwrap();
    person_poses(&mut e, IK, 1, 4.0);
    let r = e.transact(&mut agent, |tx| keys_bone(tx, IK, 1, 45, 3.0));
    assert_eq!((r, bone(&e, IK, 1)), (Ok(()), (4.0, true)));
}

/// What an agent does itself, it has read.
#[test]
fn an_agent_is_not_in_its_own_way() {
    let conflict = Err(Refused::Conflict(vec![Scope::Shown(V::Bone(IK, 1))]));
    let mut e = person_at(Person::Model);
    let start = e.snapshot();
    let mut agent = e.connect();
    e.look(&mut agent, |e| e.seek(50)).unwrap();
    let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0));
    assert_eq!(r, Ok(()), "after a seek");

    // To look around is no look at another model that came into the slot.
    for (file, looked) in [
        ("chain8.pmx", false),
        ("chain8.pmx", true),
        ("morph4.pmx", true),
    ] {
        e.restore(start.clone()).unwrap();
        let mut agent = e.connect();
        e.saw(&mut agent, &[Scope::Objects, Scope::Model(IK)]);
        apply(&mut e, [C::DeleteModel(IK)]);
        if looked {
            e.revision();
        }
        e.load_model(&super::files().join(file)).unwrap();
        apply(&mut e, [C::SelectModel(IK)]);
        e.seek(50).unwrap();
        apply(&mut e, key(1, [3.0; 3]));
        e.seek(30).unwrap();
        for _ in 0..2 {
            e.look(&mut agent, |e| e.seek(50)).unwrap();
            let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0));
            let other = Err(Refused::Conflict(vec![Scope::Model(IK)]));
            assert_eq!(r, other, "{file}, looked {looked}");
        }
        e.saw(&mut agent, &[Scope::Shown(V::Bone(IK, 1))]);
        let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0));
        assert_eq!(r, Ok(()), "{file}, looked {looked}: read again");
    }

    // The first writes the bone itself, then a key that moves it.
    let steps: [Steps; 2] = [
        |tx| poses(tx, IK, 1, 9.0),
        |tx| keys_bone(tx, IK, 1, 30, 9.0),
    ];
    for first in steps {
        e.restore(start.clone()).unwrap();
        let [mut agent, mut other] = [(); 2].map(|()| e.connect());
        e.transact(&mut agent, first).unwrap();
        assert_eq!(bone(&e, IK, 1).0, 9.0);
        let r = e.transact(&mut other, |tx| poses(tx, IK, 1, 8.0));
        assert_eq!(r, conflict);
        let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 7.0));
        assert_eq!((r, bone(&e, IK, 1).0), (Ok(()), 7.0));
    }
}

/// The keys and the pose of `IK`.
fn model(e: &Editor) -> String {
    let m = &e.doc.pmm.models[usize::from(IK)];
    let bones: Vec<_> = m
        .bone_pose
        .iter()
        .map(|b| (b.translation, b.rotation, b.flags[1]))
        .collect();
    format!("{} {bones:?}", keys(&e.doc))
}

/// One Ctrl+Z, also with keys in the same edit and from another frame. Ctrl+X brings the edit
/// back, and the steps before it are those of the person.
#[test]
fn one_ctrl_z_takes_a_pose_back_and_one_ctrl_x_brings_it_again() {
    for person in [Person::Model, Person::Unregistered, Person::SameModel] {
        let [mut e, mut twin] = [(); 2].map(|()| person_at(person));
        for e in [&mut e, &mut twin] {
            apply(e, [C::SelectModel(IK), C::SelectBones(Vec::new())]);
        }
        let start = [e.snapshot(), twin.snapshot()];
        for (keyed, elsewhere) in [(false, false), (false, true), (true, false), (true, true)] {
            let name = format!("{person:?}, with keys {keyed}, elsewhere {elsewhere}");
            for (e, start) in [&mut e, &mut twin].into_iter().zip(&start) {
                e.restore(start.clone()).unwrap();
            }
            let before = model(&e);
            e.edit(|tx| {
                poses(tx, IK, 1, 9.0)?;
                poses(tx, IK, 3, 8.0)?;
                if keyed {
                    keys_bone(tx, IK, 2, 45, 1.0)?;
                    keys_bone(tx, IK, 5, 30, 1.5)?;
                }
                Ok(())
            })
            .unwrap();
            let after = model(&e);
            assert!(before != after, "{name}");
            if elsewhere {
                e.seek(50).unwrap();
            }
            apply(&mut e, [C::Undo]);
            assert!(model(&e) == before, "{name}: Ctrl+Z");
            assert_eq!(e.current_frame(), 30, "{name}");
            apply(&mut e, [C::Redo]);
            assert!(model(&e) == after, "{name}: Ctrl+X");
            assert_eq!(e.current_frame(), 30, "{name}");
            apply(&mut e, [C::Undo]);
            for n in 0..8 {
                let undone = [&mut e, &mut twin].map(|e| e.apply(C::Undo));
                assert_eq!(undone[0], undone[1], "{name}: step {n}");
                assert!(model(&e) == model(&twin), "{name}: step {n}");
            }
        }
    }
}

/// A pose, a key of the same bone elsewhere, a key at the frame of the person and a switch.
fn mixed(tx: &mut Tx, step: usize) -> Result<(), String> {
    match step {
        0 => poses(tx, IK, 1, 9.0),
        1 => keys_bone(tx, IK, 1, 45, 2.0),
        2 => keys_bone(tx, IK, 5, 30, 5.0),
        _ => {
            tx.here(Some(Target::Model(IK)))?;
            let switch = ik(tx.doc());
            run(tx, [switch])
        }
    }
}

#[test]
fn values_and_keys_mix_in_every_order() {
    let digits = |n: usize| [n / 64, n / 16 % 4, n / 4 % 4, n % 4];
    let orders: Vec<[usize; 4]> = (0..256)
        .map(digits)
        .filter(|order| (0..4).all(|step| order.contains(&step)))
        .collect();
    assert_eq!(orders.len(), 24);
    for person in [Person::Model, Person::UnregisteredScene, Person::SameModel] {
        let mut e = person_at(person);
        let (start, before) = (e.snapshot(), e.doc.clone());
        let switch = |e: &Editor| e.doc.pmm.models[usize::from(IK)].ik_pose[0];
        let (switched, untouched) = (switch(&e), bone(&e, IK, 2));
        let mut first = None;
        for order in &orders {
            let name = format!("{person:?}, {order:?}");
            e.restore(start.clone()).unwrap();
            let mut agent = e.connect();
            let revision = e.revision();
            e.transact(&mut agent, |tx| {
                order.iter().try_for_each(|step| mixed(tx, *step))
            })
            .unwrap();
            assert_eq!(bone(&e, IK, 1), (9.0, true), "{name}");
            assert_eq!(bone(&e, IK, 5), (5.0, false), "{name}");
            assert_eq!(bone(&e, IK, 2), untouched, "{name}");
            assert_ne!(switch(&e), switched, "{name}");
            assert_eq!(key_at(&e, IK, 1, 45), Some(2.0), "{name}");
            assert_eq!(key_at(&e, IK, 5, 30), Some(5.0), "{name}");
            let seen = view(&e.doc);
            assert_eq!(*first.get_or_insert_with(|| seen.clone()), seen, "{name}");
            assert_eq!(e.revert(&mut agent, revision), Ok(1), "{name}");
            assert_eq!(differ(&e.doc, &before), [""; 0], "{name}");
            assert!(keys(&e.doc) == keys(&before), "{name}");
        }
    }
}

#[test]
fn a_step_sees_what_the_steps_before_it_left_on_screen() {
    let mut e = person_at(Person::Model);
    let start = e.snapshot();
    let at = |e: &Editor| e.doc.pmm.models[usize::from(IK)].bone_pose[1].translation;
    e.edit(|tx| {
        keys_bone(tx, IK, 1, 30, 6.0)?;
        tx.here(Some(Target::Model(IK)))?;
        let mut translation = tx.doc().pmm.models[usize::from(IK)].bone_pose[1].translation;
        translation[1] = 77.0;
        let up = C::SetBonePose {
            bone: 1,
            translation,
            rotation: TURN,
        };
        run(tx, [up])
    })
    .unwrap();
    assert_eq!(at(&e), [6.0, 77.0, 6.0]);

    // What is posed and then registered is not unregistered any more.
    e.restore(start).unwrap();
    e.edit(|tx| {
        poses(tx, IK, 1, 9.0)?;
        let value = 0.9;
        tx.here(Some(Target::Model(FACE)))?;
        run(
            tx,
            [C::SetMorph { morph: 1, value }, C::RegisterMorphKey(1)],
        )?;
        tx.here(Some(Target::Model(IK)))?;
        run(tx, [C::SelectBones(vec![1]), C::RegisterBoneKeys])
    })
    .unwrap();
    let morph = |e: &Editor| e.doc.pmm.models[usize::from(FACE)].morph_pose[1];
    assert_eq!(key_at(&e, IK, 1, 30), Some(9.0));
    assert_eq!((bone(&e, IK, 1), morph(&e)), ((9.0, false), 0.9));
    e.seek(50).unwrap();
    e.seek(30).unwrap();
    assert_eq!((bone(&e, IK, 1), morph(&e)), ((9.0, false), 0.9));

    // The pose that the person has not registered, onto another model.
    let mut e = person_at(Person::SameModel);
    let copied = bone(&e, IK, 2);
    e.edit(|tx| {
        tx.here(Some(Target::Model(IK)))?;
        run(tx, [C::SelectBones(vec![2]), C::CopyBonePose])?;
        tx.here(Some(Target::Model(CHAIN)))?;
        let paste = C::PasteBonePose { mirror: false };
        run(tx, [C::SelectBones(vec![2]), paste])
    })
    .unwrap();
    assert_eq!(copied, (7.0, true));
    assert_eq!([bone(&e, IK, 2), bone(&e, CHAIN, 2)], [copied; 2]);
}

/// The window reads the pose from the keys again after these. The bone that the person has posed
/// and not registered stays for an edit, and so does what the edit posed itself.
#[test]
fn a_key_operation_on_screen_keeps_what_no_key_holds() {
    let marked = C::SelectKeys {
        track: Track::Bone(1),
        from: 40,
        to: 40,
    };
    let scale = mds_ops::BoneScale {
        add: [1.0; 6],
        ..Default::default()
    };
    let operations = [
        ("delete", vec![marked.clone(), C::DeleteSelectedKeys]),
        ("paste", vec![marked.clone(), C::Copy, C::Paste]),
        ("move", vec![marked.clone(), C::MoveSelectedKeys(1)]),
        ("motion", vec![C::LoadMotion(super::read("swing600.vmd"))]),
        ("scale", vec![marked, C::MultiplyBone(scale)]),
    ];
    let operations = operations.into_iter();
    for ((name, commands), posed) in operations.flat_map(|o| [(o.clone(), true), (o, false)]) {
        let mut e = person_at(Person::SameModel);
        let before = e.doc.clone();
        let mut window = person_at(Person::SameModel);
        apply(&mut window, [C::ClearKeySelection]);
        apply(&mut window, commands.clone());
        let mut agent = e.connect();
        let revision = e.revision();
        e.transact(&mut agent, |tx| {
            match posed {
                true => poses(tx, IK, 5, 9.0)?,
                false => tx.here(Some(Target::Model(IK)))?,
            }
            run(tx, commands.clone())?;
            // The next step sees them, too.
            assert_eq!(
                tx.doc().pmm.models[usize::from(IK)].bone_pose[2].translation,
                [7.0; 3]
            );
            Ok(())
        })
        .unwrap();
        assert!(keys(&e.doc) == keys(&window.doc), "{name}: the keys");
        assert_eq!(bone(&e, IK, 1).0, bone(&window, IK, 1).0, "{name}: keyed");
        assert_ne!(bone(&window, IK, 2).0, 7.0, "{name}: the window drops it");
        assert_eq!(bone(&e, IK, 2), (7.0, true), "{name}");
        if posed {
            assert_eq!(bone(&e, IK, 5), (9.0, true), "{name}");
        }
        assert_eq!(view(&e.doc)["4 IK"], view(&before)["4 IK"], "{name}");
        assert_eq!(e.revert(&mut agent, revision), Ok(1), "{name}");
        assert_eq!(differ(&e.doc, &before), [""; 0], "{name}");
    }
}

/// The ring of the edit has only its own steps, from the frames that they were made at. To redo a
/// key would take the pose of the person from the keys.
#[test]
fn an_edit_undoes_no_step_from_elsewhere() {
    let mut e = person_at(Person::SameModel);
    let before = state(&e);
    for here in [true, false] {
        let r = e.edit(|tx| {
            keys_bone(tx, IK, 1, 60, 3.0)?;
            if here {
                tx.here(Some(Target::Model(IK)))?;
                run(tx, key(1, [9.0; 3]))?;
            } else {
                tx.at(Target::Model(IK), 45)?;
            }
            run(tx, [C::Undo])
        });
        assert!(matches!(r, Err(Refused::Failed(_))), "{here}: {r:?}");
        assert!(state(&e) == before, "{here}");
    }
}

/// The physics holds bone 6. A pose that this edit gave it is what it registers, and otherwise
/// what the last step left on it, as the button of the window does.
#[test]
fn a_bone_of_the_physics_is_registered_on_screen_as_the_window_does() {
    let mut e = person_at(Person::Model);
    let mut window = person_at(Person::Model);
    let register = [C::SelectBones(vec![6]), C::RegisterBoneKeys];
    e.edit(|tx| {
        tx.here(Some(Target::Model(IK)))?;
        run(tx, register.clone())
    })
    .unwrap();
    apply(&mut window, [C::SelectModel(IK)]);
    apply(&mut window, register.clone());
    assert!(key_at(&e, IK, 6, 30).is_some());
    assert!(keys(&e.doc) == keys(&window.doc));

    e.edit(|tx| {
        poses(tx, IK, 6, 5.0)?;
        run(tx, register)
    })
    .unwrap();
    assert_eq!(key_at(&e, IK, 6, 30), Some(5.0));
}

/// A step that names a frame, or that is for the content, keeps nothing on screen, and tells so.
#[test]
fn what_an_edit_sets_on_screen_elsewhere_is_told_to_be_gone() {
    let mut e = person_at(Person::UnregisteredScene);
    let (before, revision) = (e.doc.clone(), e.revision());
    let dropped = e.edit(|tx| {
        tx.at(Target::Model(IK), 45)?;
        run(tx, [pose(1, 9.0)])?;
        let posed = tx.dropped();
        run(tx, [C::SelectBones(vec![1]), C::RegisterBoneKeys])?;
        let registered = tx.dropped();
        tx.at(Target::Scene, 45)?;
        run(tx, [gravity(1.0, 0, [1.0, 0.0, 0.0])])?;
        let scene = tx.dropped();
        poses(tx, IK, 1, 9.0)?;
        assert_eq!(tx.dropped(), []);
        Err::<(), _>(format!("{posed:?} {registered:?} {scene:?}"))
    });
    let told = "[Bone(4, 1)] [] [Gravity]".to_string();
    assert_eq!(dropped, Err(Refused::Failed(told)));

    // A value of the scene is told of in model mode too, and what the person has there is not.
    let dropped = e.edit(|tx| {
        tx.at(Target::Model(IK), 45)?;
        let mut camera = tx.doc().camera_controls();
        camera.distance = -12.0;
        let light = C::SetLight {
            color: [0.3; 3],
            direction: [1.0, 0.0, 0.0],
        };
        let (mode, distance) = (1, 0.07);
        let shadow = C::SetSelfShadow { mode, distance };
        let moved = accessory(tx.doc(), 0, |a| a.position = [7.0; 3]);
        run(tx, [pose(1, 9.0)])?;
        assert_eq!(tx.dropped(), [V::Bone(IK, 1)]);
        let scene = [gravity(1.0, 0, [1.0, 0.0, 0.0]), light, shadow, moved];
        run(tx, scene.into_iter().chain([camera.into()]))?;
        let dropped = tx.dropped();
        tx.at(Target::Model(IK), 45)?;
        assert_eq!(tx.dropped(), []);
        Ok(dropped)
    });
    let scene = [
        V::Bone(IK, 1),
        V::Camera,
        V::Light,
        V::SelfShadow,
        V::Gravity,
        V::Accessory(0),
    ];
    let mut dropped = dropped.unwrap();
    dropped.sort_unstable();
    assert_eq!(dropped, scene);
    assert_eq!(differ(&e.doc, &before), [""; 0]);

    // The window reads the camera again when it draws the models in another order.
    let order: Vec<u8> = (0..8).rev().collect();
    e.edit(|tx| {
        run(tx, [C::SetModelDrawOrder(order)])?;
        assert_eq!(tx.dropped(), []);
        Ok(())
    })
    .unwrap();
    assert_ne!(e.revision(), revision);
    let mut names = differ(&e.doc, &before);
    names.retain(|n| !n.ends_with("selection"));
    assert_eq!(names, [""; 0]);
}

fn pumps(e: &mut Editor, from: u64, n: u64) {
    for i in 0..n {
        e.pump(from + i * 33).unwrap();
    }
}

/// The bones of these models that the physics moves.
fn hair(e: &Editor, of: impl Fn(u8) -> bool) -> Vec<f32> {
    let models = e.physics.scene.models.iter().filter(|m| of(m.slot));
    let bones = models.flat_map(|m| m.bones.iter().filter(|b| b.has_rigid_body != 0));
    bones.flat_map(|b| b.mat_init.0).collect()
}

#[test]
fn a_value_on_screen_moves_the_hair_of_no_other_model() {
    let edits: [(&str, Steps, bool); 3] = [
        ("pose", |tx| poses(tx, IK, 1, 5.0), true),
        (
            "morph",
            |tx| {
                tx.here(Some(Target::Model(FACE)))?;
                let (morph, value) = (0, 0.5);
                run(tx, [C::SetMorph { morph, value }])
            },
            false,
        ),
        (
            "camera",
            |tx| {
                tx.here(Some(Target::Scene))?;
                let mut camera = tx.doc().camera_controls();
                camera.distance = -5.0;
                run(tx, [camera.into()])
            },
            false,
        ),
    ];
    for (name, steps, moves) in edits {
        let [mut e, mut twin] = [(); 2].map(|()| person_at(Person::Model));
        let opens = e.physics_opens;
        e.edit(steps).unwrap();
        let mut most = [0.0f32; 2];
        for i in 0..60 {
            pumps(&mut e, 2000 + i * 33, 1);
            pumps(&mut twin, 2000 + i * 33, 1);
            let of = |own: bool| {
                let hair = |e| hair(e, |slot| (slot == IK) == own);
                spread(&hair(&e), &hair(&twin))
            };
            most = [most[0].max(of(true)), most[1].max(of(false))];
        }
        assert_eq!(most[1], 0.0, "{name}: the others");
        assert_eq!(most[0] > 0.1, moves, "{name}: {}", most[0]);
        assert_eq!(e.physics_opens, opens, "{name}");
    }
}

/// The window's own command does not reach the world that is there, only the next one.
#[test]
fn a_gravity_and_a_floor_of_an_edit_are_those_of_the_world_too() {
    let sideways = gravity(9.8, 0, [1.0, 0.0, 0.0]);
    let mut e = person_at(Person::Model);
    e.edit(|tx| {
        tx.here(Some(Target::Scene))?;
        run(tx, [sideways.clone(), C::SetFloorVisible(false)])
    })
    .unwrap();
    let of = |e: &Editor| (e.physics.gravity().direction, e.physics.floor());
    assert_eq!(of(&e), ([1.0, 0.0, 0.0], false));
    let mut still = person_at(Person::Model);
    pumps(&mut e, 2000, 60);
    pumps(&mut still, 2000, 60);
    let moved = spread(&hair(&e, |_| true), &hair(&still, |_| true));
    assert!(moved > 0.1, "{moved}");
}

/// A drag of the person writes the document pass by pass.
#[test]
fn nothing_is_edited_while_the_person_holds_a_button() {
    let mut e = person_at(Person::Model);
    let mut agent = e.connect();
    let revision = e.revision();
    e.transact(&mut agent, |tx| poses(tx, IK, 1, 9.0)).unwrap();
    e.held = true;
    let before = state(&e);
    let r = e.transact(&mut agent, |tx| poses(tx, IK, 1, 8.0));
    assert_eq!(r, Err(Refused::Busy));
    assert_eq!(e.revert(&mut agent, revision), Err(Refused::Busy));
    assert!(state(&e) == before);
    e.held = false;
    assert_eq!(e.revert(&mut agent, revision), Ok(1));
}
