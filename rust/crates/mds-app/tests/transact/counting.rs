//! Whatever the person changes at the window that a save keeps raises the revision, by whatever
//! way it comes into the document, and what they only look at does not.

use super::parity::{self, content};
use super::scene::{Person, FACE, IK};
use super::{apply, files, key};
use mds_app::actions::{self, Handler};
use mds_app::editor::Editor;
use mds_app::ui::Ctx;
use mds_doc::{Command as C, Track};

/// What a save keeps apart from the values on screen and from whether the camera follows, the
/// text of the EMM included.
fn saved(e: &Editor) -> (Vec<u8>, Vec<u8>) {
    let mut doc = e.doc.clone();
    doc.pmm.appearance.follow_camera = 0;
    (content(&doc), e.mme.save_emm(&e.doc))
}

/// Whether `act` changed what a save keeps, and whether that was counted.
fn count(e: &mut Editor, act: impl FnOnce(&mut Editor)) -> (bool, bool) {
    let (before, revision) = (saved(e), e.revision());
    act(e);
    (saved(e) != before, e.revision() != revision)
}

fn copy(start: &Editor) -> Editor {
    // To save goes beside the scene that the other tests open.
    let path = files().join(format!("counting-{:?}.pmm", std::thread::current().id()));
    Editor::new(start.doc.clone(), Some(path)).unwrap()
}

/// These open a dialog of the system also without a window. What follows the dialog is in
/// [`every_way_into_the_document_is_counted`].
const DIALOGS: [&str; 2] = ["ctl:435", "ctl:472"];

#[test]
fn no_button_or_menu_changes_the_content_uncounted() {
    let run = |who: Person| {
        let start = who.with_history();
        let mut e = copy(&start);
        let (mut runs, mut changes) = (0, Vec::new());
        for a in actions::all() {
            if !matches!(a.handler, Handler::Run(_)) || DIALOGS.contains(&a.id) {
                continue;
            }
            runs += 1;
            let mut status = String::new();
            let (changed, counted) = count(&mut e, |e| {
                let mut c = Ctx {
                    editor: e,
                    now_ms: 5000,
                    egui: None,
                    viewport: None,
                    status: &mut status,
                };
                // Many are refused in the mode of this person, or without a window.
                let _ = actions::run(&mut c, a.id);
            });
            assert!(counted || !changed, "{who:?}: {} is not counted", a.id);
            if changed {
                changes.push(a.id);
                // The next one finds the scene again, not what this one left of it.
                e = copy(&start);
            }
            if e.playing() {
                e.toggle_play(5100).unwrap();
            }
        }
        assert_eq!(runs + DIALOGS.len(), 307);
        changes
    };
    let mut changes = std::thread::scope(|scope| {
        let people = Person::ALL.map(|who| scope.spawn(move || run(who)));
        people.map(|p| p.join().unwrap()).concat()
    });
    changes.sort_unstable();
    changes.dedup();
    // Otherwise the test sees nothing.
    assert!(changes.len() > 25, "{changes:?}");
}

#[test]
fn no_key_operation_of_the_window_goes_uncounted() {
    let start = Person::Unregistered.editor();
    let mut changes = 0;
    for case in parity::cases() {
        for frame in [45, 30] {
            let mut e = copy(&start);
            let (changed, counted) = count(&mut e, |e| {
                parity::in_the_window(e, &case, frame).unwrap();
            });
            assert!(counted || !changed, "{} at {frame}", case.name);
            changes += usize::from(changed);
        }
    }
    assert!(changes > 100, "{changes}");
}

type Way = (&'static str, fn(&mut Editor));

#[test]
fn every_way_into_the_document_is_counted() {
    let start = Person::Unregistered.editor();
    let ways: [Way; 11] = [
        ("a model", |e| {
            e.load_model(&files().join("chain8.pmx")).unwrap();
        }),
        ("an accessory", |e| {
            let (path, data) = (".\\cube.x".into(), super::read("cube.x"));
            apply(e, [C::LoadAccessory { path, data }]);
        }),
        ("keys on the document alone", |e| {
            // As `lip_sync` writes them.
            let c = [
                C::SelectModel(FACE),
                C::SetMorph {
                    morph: 1,
                    value: 0.4,
                },
                C::RegisterMorphKey(1),
            ];
            for c in c {
                e.doc.apply(c).unwrap();
            }
        }),
        ("a key in its place", |e| {
            let keys = &mut e.doc.pmm.models[usize::from(IK)].bone_keys;
            keys.values_mut().nth(3).unwrap().position[0] += 1.0;
        }),
        ("a sound that no longer loads", |e| {
            e.doc.pmm.wave.enabled ^= 1;
        }),
        ("the frame rate of the sensor", |e| {
            e.doc.pmm.view.fps_limit = 7.5;
        }),
        ("a dropped effect", |e| {
            e.mme.assignments[0].effect = "a.fx".into();
        }),
        ("a hidden effect", |e| e.mme.assignments[1].shown ^= true),
        ("the default effect", |e| e.mme.default = "d.fx".into()),
        ("an EMM", |e| {
            let mut other = Editor::new(e.doc.clone(), e.path.clone()).unwrap();
            other.mme.assignments[0].effect = "q.fx".into();
            let path = files().join("counting.emm");
            std::fs::write(&path, other.mme.save_emm(&other.doc)).unwrap();
            e.mme.load_emm(&e.doc, &path).unwrap();
        }),
        ("another project", |e| {
            e.adopt(copy(&Person::Model.editor())).unwrap();
        }),
    ];
    for (name, way) in ways {
        let mut e = copy(&start);
        let revision = e.revision();
        way(&mut e);
        let once = e.revision();
        assert!(once > revision, "{name}");
        assert_eq!(e.revision(), once, "{name}, once");
    }
}

#[test]
fn to_look_around_changes_nothing() {
    let start = Person::Unregistered.editor();
    let ways: [Way; 7] = [
        ("a frame", |e| {
            e.seek(77).unwrap();
            for i in 0..9 {
                e.pump(5000 + i * 33).unwrap();
            }
        }),
        ("a playback", |e| {
            e.toggle_play(6000).unwrap();
            for i in 0..9 {
                e.pump(6000 + i * 33).unwrap();
            }
            e.toggle_play(6400).unwrap();
        }),
        ("the camera", |e| {
            e.edit_camera_controls(|c| c.distance = -77.0).unwrap();
        }),
        ("a selection", |e| {
            let (track, from, to) = (Track::Display, 0, 60);
            let keys = C::SelectKeys { track, from, to };
            apply(e, [C::SelectModel(IK), keys, C::Copy, C::SelectCameraMode]);
        }),
        ("a pose", |e| {
            let [select, pose, _] = key(2, [9.0; 3]);
            apply(e, [C::SelectModel(IK), select, pose]);
        }),
        ("a pose of the sensor", |e| {
            e.doc.seek_after_kinect(&mut e.physics.scene.models);
        }),
        ("a copy of the scene to go on with", |e| {
            let kept = e.snapshot();
            persons_key(e);
            e.restore(kept).unwrap();
        }),
    ];
    for (name, way) in ways {
        let mut e = copy(&start);
        assert_eq!(count(&mut e, way), (false, false), "{name}");
    }
}

fn persons_key(e: &mut Editor) {
    apply(e, [C::SelectModel(IK)]);
    apply(e, key(3, [4.0; 3]));
}
