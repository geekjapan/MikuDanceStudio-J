//! A failure at any point of a large edit leaves everything as it was: compared with a twin that
//! nobody edited, at once and after the physics ran on.

use super::scene::{large_edit, Person, FACE, IK};
use super::{bones, key, run, spread, Agent as _};
use mds_app::editor::Editor;
use mds_app::transact::{Refused, Tx};
use mds_doc::retarget::{Edit, Target};
use mds_doc::Command as C;

/// Everything of an editor that an edit may touch.
fn state(e: &Editor) -> [(&'static str, String); 7] {
    let mme = &e.mme;
    [
        ("document", format!("{:?}", e.doc)),
        ("saved bytes", format!("{:?}", e.doc.save().unwrap())),
        ("modified", format!("{}", e.modified)),
        (
            "effects",
            format!("{:?} {} {:?}", mme.assignments, mme.default, mme.offscreen),
        ),
        ("bodies", format!("{:?}", e.physics.body_poses().unwrap())),
        ("settle", format!("{}", e.physics.settling())),
        ("worlds", format!("{}", e.physics_opens)),
    ]
}

fn differ(a: &Editor, b: &Editor) -> Vec<&'static str> {
    let pairs = state(a).into_iter().zip(state(b));
    pairs.filter(|(a, b)| a.1 != b.1).map(|p| p.0 .0).collect()
}

fn pumps(e: &mut Editor, n: u64) {
    for i in 0..n {
        e.pump(2000 + i * 33).unwrap();
    }
}

/// A second of silence.
fn sound() -> Vec<u8> {
    let mut wav = b"RIFF\x64\x1f\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
    wav.extend(b"\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x40\x1f\0\0");
    wav.resize(wav.len() + 8000, 0x80);
    wav
}

/// Its name, the text of its error, and what the edit does after [`large_edit`].
type Failure = (
    &'static str,
    &'static str,
    fn(&mut Tx) -> Result<u8, String>,
);

const FAILURES: [Failure; 7] = [
    ("no such bone", "no such bone", |tx| {
        tx.at(Target::Model(IK), 46)?;
        run(tx, key(9999, [0.0; 3]))?;
        Ok(0)
    }),
    ("no such model", "no model in that slot", |tx| {
        tx.at(Target::Model(77), 46).map(|_| 0)
    }),
    ("no room for a display key", "pool: \"display\"", |tx| {
        for frame in 1000..2200 {
            tx.at(Target::Model(IK), frame)?;
            run(tx, [C::RegisterDisplayKey])?;
        }
        Ok(0)
    }),
    ("no room for a morph key", "pool: \"morph\"", |tx| {
        for frame in 1000..22000 {
            tx.at(Target::Model(FACE), frame)?;
            run(tx, [C::RegisterAllMorphFrames])?;
        }
        Ok(0)
    }),
    ("a panic", "index out of bounds", |tx| {
        let none: Vec<u8> = Vec::new();
        Ok(none[tx.doc().pmm.models.len()])
    }),
    ("no such model file", "nope.pmx", |tx| {
        tx.load_model("nope.pmx".as_ref())
    }),
    ("no such sound file", "nope.wav", |tx| {
        run(
            tx,
            [C::LoadWave {
                path: "nope.wav".into(),
                data: sound(),
            }],
        )?;
        Ok(0)
    }),
];

#[test]
fn a_failure_leaves_everything_as_it_was() {
    let modified = [(Person::Unregistered, true)];
    let people = Person::ALL.map(|person| (person, false));
    for (person, modified) in people.into_iter().chain(modified) {
        for (name, text, fail) in FAILURES {
            let name = format!("{person:?}, modified {modified}, {name}");
            // To fill a pool takes long, and who watches does not matter to it.
            if name.contains("no room") && (modified || person != Person::Unregistered) {
                continue;
            }
            let (mut e, mut twin) = (person.with_history(), person.with_history());
            (e.modified, twin.modified) = (modified, modified);
            assert_eq!(differ(&e, &twin), [""; 0], "{name}: twins");
            let mut reached = false;
            let r = e.edit(|tx| {
                large_edit(tx)?;
                reached = true;
                fail(tx)
            });
            assert!(reached, "{name}: {r:?}");
            let failed = match &r {
                Err(Refused::Panicked(e)) => name.ends_with("panic") && e.contains(text),
                Err(Refused::Failed(e)) => !name.ends_with("panic") && e.contains(text),
                _ => false,
            };
            assert!(failed, "{name}: {r:?}");
            assert_eq!(differ(&e, &twin), [""; 0], "{name}");
            pumps(&mut e, 30);
            pumps(&mut twin, 30);
            assert_eq!(spread(&bones(&e), &bones(&twin)), 0.0, "{name}: later");
            for c in [C::SelectModel(IK), C::Redo, C::Undo, C::Undo] {
                let ran = (e.apply(c.clone()), twin.apply(c));
                assert_eq!(ran.0, ran.1, "{name}");
                assert_eq!(differ(&e, &twin), [""; 0], "{name}: undo and redo");
            }
        }
    }
}

#[test]
fn an_edit_is_refused_while_the_scene_plays() {
    let mut e = Person::Model.editor();
    e.toggle_play(0).unwrap();
    let before = e.doc.save().unwrap();
    let mut ran = false;
    let r = e.edit(|_| {
        ran = true;
        Ok(())
    });
    assert_eq!((r, ran), (Err(Refused::Busy), false));
    assert_eq!(e.doc.save().unwrap(), before);
}

/// The agent may ask for more, and gets the settings: they move no pose, now or later.
#[test]
fn a_playing_scene_takes_settings_and_no_keys() {
    let [mut e, mut twin] = [(); 2].map(|()| {
        let mut e = Person::Model.editor();
        e.toggle_play(0).unwrap();
        pumps(&mut e, 3);
        e
    });
    let mut conn = e.connect();
    conn.while_playing = true;
    let before = state(&e);
    let r = e.transact(&mut conn, |tx| {
        tx.apply(Edit::new(C::SetFpsLimit(1000.0)).unwrap())?;
        tx.at(Target::Model(IK), 45)?;
        run(tx, key(1, [1.0, 2.0, 3.0]))
    });
    assert_eq!((r, state(&e)), (Err(Refused::Busy), before));
    let limit = |tx: &mut Tx| tx.apply(Edit::new(C::SetFpsLimit(1000.0)).unwrap());
    e.held = true;
    assert_eq!(e.transact(&mut conn, limit), Err(Refused::Busy));
    e.held = false;
    assert_eq!(e.transact(&mut conn, limit), Ok(()));
    assert_eq!(e.doc.pmm.view.fps_limit, 1000.0);
    assert!(e.playing());
    for e in [&mut e, &mut twin] {
        pumps(e, 30);
    }
    assert_eq!(differ(&e, &twin), ["document", "saved bytes"]);
}

#[test]
fn an_edit_that_registers_nothing_changes_nothing() {
    let mut e = Person::Unregistered.with_history();
    e.modified = false;
    let before = state(&e);
    e.edit(|tx| {
        tx.at(Target::Model(IK), 45)?;
        let [select, pose, _register] = key(1, [1.0, 2.0, 3.0]);
        run(tx, [select, pose])
    })
    .unwrap();
    assert_eq!(state(&e), before);
}
