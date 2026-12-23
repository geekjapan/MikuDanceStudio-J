//! [`Editor::snapshot`] and [`Editor::restore`]: after any edit and a restore, the editor is the
//! one that was never edited. A second editor, built the same way and left alone, is the measure.

use super::{fixtures, scratch};
use mds_app::editor::Editor;
use mds_doc::{Command, Document, EnglishName, GlobalTrack, Track};

const TURN: [f32; 4] = [0.0, 0.38268343, 0.0, 0.9238795];

fn apply(e: &mut Editor, commands: impl IntoIterator<Item = Command>) {
    for c in commands {
        let name = format!("{c:.0?}");
        e.apply(c).unwrap_or_else(|err| panic!("{name:.60}: {err}"));
    }
}

fn pose(bone: u32, x: f32) -> Command {
    Command::SetBonePose {
        bone,
        translation: [x, 0.5, 0.0],
        rotation: TURN,
    }
}

fn picture(file: &str) -> Command {
    let path = fixtures().join(file);
    Command::LoadBackgroundPicture {
        data: std::fs::read(&path).unwrap(),
        path: path.to_string_lossy().into_owned(),
    }
}

fn wave(file: &str) -> Command {
    let path = fixtures().join("media/wav").join(file);
    Command::LoadWave {
        data: std::fs::read(&path).unwrap(),
        path: path.to_string_lossy().into_owned(),
    }
}

fn accessory() -> Command {
    Command::LoadAccessory {
        path: "accessory\\cube.x".into(),
        data: std::fs::read(fixtures().join("accessory/cube.x")).unwrap(),
    }
}

/// Someone at work on two models: keys, both clipboards, a pose and a camera not registered, one
/// step to undo and one to redo.
fn person(camera_mode: bool, modified: bool) -> Editor {
    let mut e = Editor::new(
        Document::startup(),
        Some(fixtures().join("never-written.pmm")),
    )
    .unwrap();
    e.doc.edit.viewport = Some(mds_media::background::Viewport {
        hide_left: 0,
        hide_right: 640,
        hide_top: 0,
        hide_bottom: 480,
        view_scale: 1.0,
    });
    e.load_model("chain8.pmx".as_ref()).unwrap();
    e.load_model("chain8.pmd".as_ref()).unwrap();
    apply(
        &mut e,
        [
            accessory(),
            picture("script3/inputs/toonx.bmp"),
            Command::SetPhysicsMode(0),
            Command::SelectCameraMode,
            Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]),
            Command::SelectKeys {
                track: Track::Global(GlobalTrack::Camera),
                from: 0,
                to: 0,
            },
            Command::Copy,
            Command::SelectModel(0),
        ],
    );
    e.seek(10).unwrap();
    apply(
        &mut e,
        [
            Command::SelectBones(vec![1, 2]),
            pose(1, 1.0),
            Command::RegisterBoneKeys,
            Command::SelectKeys {
                track: Track::Bone(1),
                from: 10,
                to: 10,
            },
            Command::Copy,
            Command::SelectBones(vec![3]),
            pose(3, 2.0),
            Command::SelectBones(vec![4]),
            pose(4, 3.0),
            Command::Undo,
        ],
    );
    if camera_mode {
        apply(&mut e, [Command::SelectCameraMode]);
        e.edit_camera_controls(|c| c.distance = -33.0).unwrap();
    }
    e.options.looped = true;
    e.pump(0).unwrap();
    e.modified = modified;
    e
}

/// Everything a restore answers for, by name.
fn state(e: &Editor) -> Vec<(&'static str, String)> {
    let drawn = e
        .with_stage([64, 48], &[[0.0; 2]], |f, s| {
            let meshes = f.models.iter().map(|(m, _)| m.edge_probe(None, &f.view));
            let meshes: Vec<_> = meshes.collect();
            let picture = s.picture.as_ref().is_some();
            format!("{meshes:?} {} {picture}", s.accessories.len())
        })
        .unwrap();
    let mme = &e.mme;
    vec![
        ("saved bytes", format!("{:?}", e.doc.save().unwrap())),
        ("document", format!("{:?}", e.doc)),
        ("modified", format!("{}", e.modified)),
        ("play panel", format!("{:?}", e.options)),
        ("wave", format!("{}", e.wave.is_some())),
        (
            "effects",
            format!("{:?} {} {:?}", mme.assignments, mme.default, mme.offscreen),
        ),
        ("drawn", drawn),
        ("camera", format!("{:?}", e.camera_frame())),
        ("physics mode", format!("{}", e.physics.scene.physics_mode)),
        ("playtime switch", format!("{}", e.physics.always_on_off)),
        (
            "shadow controls",
            format!("{:?} {}", e.shadow_map, e.shadow_map_display),
        ),
        (
            "bodies",
            format!(
                "{:?}",
                e.physics
                    .body_poses()
                    .unwrap()
                    .iter()
                    .map(Vec::len)
                    .collect::<Vec<_>>()
            ),
        ),
        ("live models", format!("{:?}", e.physics.scene.models)),
    ]
}

/// The names of what differs.
fn differ(a: &Editor, b: &Editor) -> Vec<&'static str> {
    let pairs = state(a).into_iter().zip(state(b));
    pairs.filter(|(a, b)| a.1 != b.1).map(|p| p.0 .0).collect()
}

type Edit = (&'static str, fn(&mut Editor));

const EDITS: [Edit; 22] = [
    ("bone keys", |e| {
        apply(e, [Command::SelectModel(1)]);
        e.seek(40).unwrap();
        apply(
            e,
            [Command::SelectBones(vec![0, 5]), Command::RegisterBoneKeys],
        );
    }),
    ("deleted keys", |e| {
        let keys = Command::SelectKeys {
            track: Track::Bone(1),
            from: 10,
            to: 10,
        };
        apply(
            e,
            [Command::SelectModel(0), keys, Command::DeleteSelectedKeys],
        );
    }),
    ("display key", |e| {
        apply(e, [Command::SelectModel(0), Command::RegisterDisplayKey]);
    }),
    ("camera and light keys", |e| {
        apply(e, [Command::SelectCameraMode]);
        e.edit_camera_controls(|c| c.target = [1.0, 2.0, 3.0])
            .unwrap();
        let tracks = vec![GlobalTrack::Camera, GlobalTrack::Light];
        apply(e, [Command::RegisterGlobalKeys(tracks)]);
    }),
    ("unregistered pose", |e| {
        apply(e, [Command::SelectModel(1), pose(2, 7.0)]);
    }),
    ("undo", |e| {
        apply(e, [Command::SelectModel(0), Command::Undo]);
    }),
    ("redo", |e| {
        apply(e, [Command::SelectModel(0), Command::Redo]);
    }),
    ("a copy of other keys", |e| {
        let keys = Command::SelectKeys {
            track: Track::Bone(2),
            from: 0,
            to: 10,
        };
        apply(e, [Command::SelectModel(0), keys, Command::Copy]);
    }),
    ("a frame move", |e| e.seek(7).unwrap()),
    ("a loaded model", |e| {
        e.load_model("chain8_ik.pmx".as_ref()).unwrap();
    }),
    ("a deleted model", |e| apply(e, [Command::DeleteModel(0)])),
    ("a model in the place of another", |e| {
        apply(e, [Command::DeleteModel(0)]);
        e.load_model("morph4.pmx".as_ref()).unwrap();
        e.pump(40).unwrap();
    }),
    ("accessories", |e| {
        apply(e, [accessory(), Command::DeleteAccessory(0)]);
    }),
    ("a name inside the model file", |e| {
        let name = EnglishName::Bone(1);
        let text = "Renamed".into();
        apply(
            e,
            [
                Command::SelectModel(0),
                Command::SetEnglishName { name, text },
            ],
        );
    }),
    ("the bodies of a model", |e| {
        let bodies = Command::SetPhysicsModel {
            rigids: Vec::new(),
            joints: Vec::new(),
        };
        apply(e, [Command::SelectModel(1), bodies]);
    }),
    ("the edge of a model", |e| {
        apply(e, [Command::SelectModel(0), Command::SetEdgeScale(3.0)]);
    }),
    ("physics mode and floor", |e| {
        apply(
            e,
            [Command::SetPhysicsMode(1), Command::SetFloorVisible(false)],
        );
    }),
    ("switches the document does not hold", |e| {
        e.physics.always_on_off = true;
        e.shadow_map = mds_render::ShadowMapSize::Texels4096;
        e.shadow_map_display = true;
    }),
    ("a background that does not load", |e| {
        let path = fixtures().join("chain8.pmx").to_string_lossy().into_owned();
        let data = b"not a picture".to_vec();
        e.apply(Command::LoadBackgroundPicture { path, data })
            .unwrap_err();
    }),
    ("a wave", |e| {
        let file = std::fs::read_dir(fixtures().join("media/wav")).unwrap();
        let mut names: Vec<_> = file
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        let loads = names
            .iter()
            .any(|n| e.apply(wave(n)).is_ok() && e.wave.is_some());
        assert!(loads, "no fixture loads as a WAV");
    }),
    ("effects and the play panel", |e| {
        e.mme.assignments[0].effect = "other.fx".into();
        e.mme.default = "default.fx".into();
        e.options.stop_frame = 99;
    }),
    ("a new scene", |e| {
        apply(e, [Command::NewScene]);
        e.load_model("morph4.pmx".as_ref()).unwrap();
    }),
];

#[test]
fn a_restore_leaves_what_there_was_before_any_edit() {
    for camera_mode in [false, true] {
        for modified in [false, true] {
            for (name, edit) in EDITS {
                let what = format!("{name}, camera mode {camera_mode}, modified {modified}");
                let mut e = person(camera_mode, modified);
                let mut alone = person(camera_mode, modified);
                assert_eq!(differ(&e, &alone), [""; 0], "{what}: the start");
                let before = e.snapshot();
                edit(&mut e);
                assert_ne!(differ(&e, &alone), [""; 0], "{what}: the edit does nothing");
                e.restore(before).unwrap();
                // The bones of the live models take their place in the pump.
                let mut now = differ(&e, &alone);
                now.retain(|n| *n != "live models");
                assert_eq!(now, [""; 0], "{what}: restored, before the next pump");
                e.pump(100).unwrap();
                alone.pump(100).unwrap();
                assert_eq!(differ(&e, &alone), [""; 0], "{what}: restored");

                // The clipboards and both rings still work as they would have.
                for step in [
                    Command::SelectModel(0),
                    Command::Redo,
                    Command::Undo,
                    Command::Undo,
                    Command::Undo,
                    Command::Redo,
                    Command::SetFrame(25),
                    Command::Paste,
                    Command::RegisterBoneKeys,
                    Command::SelectCameraMode,
                    Command::Paste,
                ] {
                    let then = format!("{what}: then {step:?}");
                    assert_eq!(e.apply(step.clone()), alone.apply(step), "{then}");
                    assert_eq!(differ(&e, &alone), [""; 0], "{then}");
                }
            }
        }
    }
}

#[test]
fn a_snapshot_outlives_several_edits_and_restores() {
    let mut e = person(false, false);
    let alone = person(false, false);
    let before = e.snapshot();
    for (name, edit) in EDITS {
        edit(&mut e);
        e.restore(before.clone()).unwrap();
        e.pump(0).unwrap();
        assert_eq!(differ(&e, &alone), [""; 0], "after {name}");
    }
}

/// The swinging hair of `swing600.pmm` at frame 120, on its way down.
fn swinging() -> Editor {
    let mut e = Editor::open(&fixtures().join("swing600.pmm")).unwrap();
    e.seek(120).unwrap();
    for i in 0..20 {
        e.pump(i * 33).unwrap();
    }
    e
}

/// Hair in motion goes on as if nothing had happened, unless the edit moved what is on screen.
#[test]
fn a_restore_keeps_the_physics_world() {
    let (mut e, mut alone) = (swinging(), swinging());
    let before = e.snapshot();
    apply(
        &mut e,
        [
            Command::SelectBones(vec![1, 2]),
            Command::RegisterBoneKeys,
            Command::SelectCameraMode,
            Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]),
        ],
    );
    for e in [&mut e, &mut alone] {
        pumps(e, 20, 5);
    }
    e.restore(before).unwrap();
    assert_eq!(e.physics_opens, 1);
    assert_eq!(differ(&e, &alone), [""; 0], "restored");
    for i in 25..60 {
        e.pump(i * 33).unwrap();
        alone.pump(i * 33).unwrap();
        assert_eq!(differ(&e, &alone), [""; 0], "pump {i}");
    }
}

/// A restore that moves the models lets the hair settle there, as the person's own way back does.
#[test]
fn a_restore_to_another_frame_settles_as_a_seek() {
    let (mut e, mut alone) = (swinging(), swinging());
    let before = e.snapshot();
    for e in [&mut e, &mut alone] {
        e.seek(300).unwrap();
        e.pump(20 * 33).unwrap();
    }
    e.restore(before).unwrap();
    alone.seek(120).unwrap();
    for i in 21..40 {
        e.pump(i * 33).unwrap();
        alone.pump(i * 33).unwrap();
        let live = |e: &Editor| format!("{:?}", e.physics.body_poses().unwrap());
        assert_eq!(live(&e), live(&alone), "pump {i}");
    }
}

/// Registering a rigid-body bone takes the pose of the last physics step, also right after a
/// restore built a new world that has not stepped yet.
#[test]
fn hair_registered_right_after_a_restore_is_the_hair_there_was() {
    let register = [Command::SelectAllBones, Command::RegisterBoneKeys];
    let mut alone = swinging();
    apply(&mut alone, register.clone());
    for (name, edit) in [
        ("the same world", Command::SelectCameraMode),
        ("a new world", Command::DeleteModel(0)),
    ] {
        let mut e = swinging();
        let before = e.snapshot();
        apply(&mut e, [edit]);
        e.restore(before).unwrap();
        apply(&mut e, register.clone());
        assert!(e.doc.save().unwrap() == alone.doc.save().unwrap(), "{name}");
    }
}

/// The same after the models were elsewhere, or their world was another one, and no pump came
/// between.
#[test]
fn hair_registered_right_after_a_restore_from_elsewhere_is_the_hair_there_was() {
    let register = [Command::SelectAllBones, Command::RegisterBoneKeys];
    let mut alone = swinging();
    apply(&mut alone, register.clone());
    let edits: [Edit; 3] = [
        ("another frame", |e| {
            e.seek(300).unwrap();
            pumps(e, 20, 20);
        }),
        ("another frame and back", |e| {
            e.seek(300).unwrap();
            pumps(e, 20, 20);
            e.seek(120).unwrap();
        }),
        ("a model that came and went", |e| {
            e.load_model("chain8.pmx".as_ref()).unwrap();
            let slot = e.doc.pmm.selected_model_slot;
            apply(e, [Command::DeleteModel(slot)]);
        }),
    ];
    for (name, edit) in edits {
        let mut e = swinging();
        let before = e.snapshot();
        edit(&mut e);
        e.restore(before).unwrap();
        apply(&mut e, register.clone());
        assert!(e.doc.save().unwrap() == alone.doc.save().unwrap(), "{name}");
    }
}

/// Stopped in mode 3, hair moves only as it settles. What another mode did to it since does not
/// stay, neither in the keys registered right away nor after the pumps that follow.
#[test]
fn a_restore_to_traced_hair_leaves_none_of_the_swing_of_another_mode() {
    let open = || {
        let mut e = Editor::open(&fixtures().join("swing600.pmm")).unwrap();
        apply(&mut e, [Command::SetPhysicsMode(3)]);
        e.seek(120).unwrap();
        pumps(&mut e, 0, 20);
        e
    };
    let hair = |e: &Editor| -> Vec<[f32; 3]> {
        let models = e.physics.body_poses().unwrap().into_iter();
        models.flatten().map(|b| b.unwrap().0).collect()
    };
    let farthest = |a: &Editor, b: &Editor| {
        let (a, b) = (hair(a).into_flattened(), hair(b).into_flattened());
        let apart = a.iter().zip(&b).map(|(a, b)| (a - b).abs());
        apart.fold(0.0, f32::max)
    };
    let keys = [Command::SelectAllBones, Command::RegisterBoneKeys];
    for modes in [&[1][..], &[2], &[1, 0], &[1, 3]] {
        let (mut e, mut alone) = (open(), open());
        let before = e.snapshot();
        for (i, &mode) in modes.iter().enumerate() {
            apply(&mut e, [Command::SetPhysicsMode(mode)]);
            pumps(&mut e, 20 + 40 * i as u64, 40);
            if i == 0 {
                assert!(farthest(&e, &alone) > 1.0, "{modes:?}: the hair swings");
            }
        }
        e.restore(before.clone()).unwrap();
        let mut registered = open();
        for e in [&mut e, &mut registered] {
            apply(e, keys.clone());
        }
        let (now, want) = (e.doc.save().unwrap(), registered.doc.save().unwrap());
        assert!(now == want, "{modes:?}: registered right away");

        e.restore(before).unwrap();
        for e in [&mut e, &mut alone] {
            pumps(e, 100, 200);
        }
        let apart = farthest(&e, &alone);
        assert!(apart < 0.01, "{modes:?}: {apart} away after the pumps");
    }
}

fn pumps(e: &mut Editor, from: u64, count: u64) {
    for i in from..from + count {
        e.pump(i * 33).unwrap();
    }
}

fn register(physics: bool) -> [Command; 3] {
    [
        Command::SelectAllBones,
        Command::SetPhysicsCheckbox(physics),
        Command::RegisterBoneKeys,
    ]
}

/// `swing600.pmm` in physics `mode`, at frame 60, where every bone has a key with its physics off.
fn held(mode: u8) -> Editor {
    let mut e = Editor::open(&fixtures().join("swing600.pmm")).unwrap();
    apply(&mut e, [Command::SetPhysicsMode(mode)]);
    e.seek(60).unwrap();
    apply(&mut e, register(false));
    e.seek(0).unwrap();
    e.pump(0).unwrap();
    e.seek(60).unwrap();
    pumps(&mut e, 1, 19);
    e
}

/// Which bodies follow their bones, per model.
fn followers(e: &Editor) -> Vec<Vec<bool>> {
    let models = e.physics.scene.models.iter();
    models
        .map(|m| {
            let follows = m.rigids.iter().map(|r| {
                assert_eq!(r.kinematic, r.mode == 0);
                r.kinematic
            });
            follows.collect()
        })
        .collect()
}

fn bodies(e: &Editor) -> String {
    format!("{:?}", e.physics.body_poses().unwrap())
}

/// The keys that turn physics off hold the same bodies after a restore, and at every frame the
/// person goes to from there. Where no pump came between, every body also is where it would be.
#[test]
fn a_restore_leaves_the_bodies_held_that_were() {
    let edits: [Edit; 8] = [
        ("physics on again", |e| apply(e, register(true))),
        ("another frame", |e| {
            e.seek(0).unwrap();
            pumps(e, 20, 5);
        }),
        ("another mode and frame", |e| {
            let other = if e.doc.pmm.physics.playback_mode < 2 {
                2
            } else {
                1
            };
            apply(e, [Command::SetPhysicsMode(other)]);
            e.seek(0).unwrap();
            pumps(e, 20, 3);
        }),
        ("an English name", |e| {
            let name = EnglishName::Bone(1);
            let text = "Renamed".into();
            apply(e, [Command::SetEnglishName { name, text }]);
        }),
        ("a loaded model", |e| {
            e.load_model("chain8.pmx".as_ref()).unwrap();
        }),
        ("a deleted model", |e| apply(e, [Command::DeleteModel(0)])),
        ("a model that came and went", |e| {
            e.load_model("chain8.pmx".as_ref()).unwrap();
            let slot = e.doc.pmm.selected_model_slot;
            apply(e, [Command::DeleteModel(slot)]);
        }),
        ("playback", |e| {
            e.toggle_play(20 * 33).unwrap();
            pumps(e, 21, 10);
            e.toggle_play(31 * 33).unwrap();
        }),
    ];
    for mode in 0..4 {
        for (name, edit) in edits {
            let what = format!("mode {mode}, {name}");
            // Only this one neither moves a model nor pumps.
            let exact = name == "physics on again";
            let (mut e, mut alone) = (held(mode), held(mode));
            assert_eq!(bodies(&e), bodies(&alone), "{what}: the start");
            let before = e.snapshot();
            edit(&mut e);
            e.restore(before).unwrap();
            assert_eq!(followers(&e), followers(&alone), "{what}: restored");
            let same = |e: &Editor, alone: &Editor, then: &str| {
                assert_eq!(followers(e), followers(alone), "{what}: {then}");
                if exact {
                    assert_eq!(bodies(e), bodies(alone), "{what}: {then}");
                }
            };
            let mut at = 40;
            for frame in [60, 200, 30, 60] {
                for e in [&mut e, &mut alone] {
                    e.seek(frame).unwrap();
                    pumps(e, at, 5);
                }
                at += 5;
                same(&e, &alone, &format!("frame {frame}"));
            }
            for e in [&mut e, &mut alone] {
                e.toggle_play(at * 33).unwrap();
            }
            for i in at..at + 60 {
                pumps(&mut e, i, 1);
                pumps(&mut alone, i, 1);
                same(&e, &alone, "played");
            }
        }
    }
}

/// A restore while playing leaves the bones and bodies to the keys that play: from frame 0 into the
/// blend out of physics that ends at 60, or from 60, with physics on again at 62.
#[test]
fn a_restore_while_playing_stops_as_if_nothing_had_happened() {
    for (mode, from_current) in (0..4).flat_map(|m| [(m, false), (m, true)]) {
        let play = if from_current { 10 } else { 45 };
        let open = || {
            let mut e = held(mode);
            if from_current {
                e.seek(62).unwrap();
                apply(&mut e, register(true));
                e.seek(60).unwrap();
            }
            pumps(&mut e, 20, 5);
            e.options.from_current = from_current;
            e
        };
        let (mut e, mut alone) = (open(), open());
        let before = e.snapshot();
        for e in [&mut e, &mut alone] {
            e.toggle_play(25 * 33).unwrap();
            pumps(e, 26, play);
        }
        e.restore(before).unwrap();
        for i in 26 + play..70 + play {
            if i == 36 + play {
                e.toggle_play(i * 33).unwrap();
                alone.toggle_play(i * 33).unwrap();
            }
            pumps(&mut e, i, 1);
            pumps(&mut alone, i, 1);
            let what = format!("mode {mode}, from current {from_current}, pump {i}");
            assert_eq!(followers(&e), followers(&alone), "{what}");
            assert_eq!(bodies(&e), bodies(&alone), "{what}");
        }
    }
}

/// A model that loads stops the playback, so a restore to when it played is a stop too.
#[test]
fn a_restore_to_a_playing_state_stops_it() {
    for mode in 0..4 {
        let play = || {
            let mut e = held(mode);
            e.seek(62).unwrap();
            apply(&mut e, register(true));
            e.seek(60).unwrap();
            pumps(&mut e, 20, 5);
            e.options.from_current = true;
            e.toggle_play(25 * 33).unwrap();
            pumps(&mut e, 26, 10);
            e
        };
        let (mut e, mut alone) = (play(), play());
        let before = e.snapshot();
        e.load_model("chain8.pmx".as_ref()).unwrap();
        e.restore(before).unwrap();
        assert!(!e.playing());
        alone.toggle_play(36 * 33).unwrap();
        assert_eq!(e.current_frame(), alone.current_frame());
        assert_eq!(followers(&e), followers(&alone), "mode {mode}");
    }
}

/// Between a key with physics on and one with it off (here 30 to 60, and 180 to 200), mode 3 blends
/// from where the hair was, which only the live model knows.
#[test]
fn a_restore_keeps_a_blend_out_of_physics() {
    let edits: [Edit; 3] = [
        ("a pose", |e| {
            apply(e, [Command::SelectBones(vec![0]), pose(0, 4.0)])
        }),
        ("another frame", |e| {
            e.seek(110).unwrap();
            pumps(e, 30, 5);
        }),
        ("another blend", |e| {
            e.seek(110).unwrap();
            pumps(e, 30, 5);
            e.seek(190).unwrap();
        }),
    ];
    for (name, edit) in edits {
        for frames in [[45, 190, 50], [190, 185, 45]] {
            let blend = || {
                let mut e = held(3);
                for (frame, physics) in [(90, true), (120, true), (200, false)] {
                    e.seek(frame).unwrap();
                    apply(&mut e, register(physics));
                }
                e.seek(100).unwrap();
                pumps(&mut e, 20, 5);
                e.seek(40).unwrap();
                pumps(&mut e, 25, 5);
                e
            };
            let (mut e, mut alone) = (blend(), blend());
            let before = e.snapshot();
            edit(&mut e);
            e.restore(before).unwrap();
            let live = |e: &Editor| format!("{:?}", e.physics.scene.models);
            for (i, frame) in frames.into_iter().enumerate() {
                for e in [&mut e, &mut alone] {
                    e.seek(frame).unwrap();
                    pumps(e, 35 + 5 * i as u64, 5);
                }
                let what = format!("{name}, then {frames:?}, at {frame}");
                assert_eq!(live(&e), live(&alone), "{what}");
                assert_eq!(bodies(&e), bodies(&alone), "{what}");
            }
        }
    }
    let (mut e, mut alone) = (held(3), held(3));
    for e in [&mut e, &mut alone] {
        e.seek(40).unwrap();
        pumps(e, 20, 5);
    }
    let before = e.snapshot();
    apply(&mut e, [Command::SetPhysicsCheckbox(true)]);
    e.restore(before).unwrap();
    for e in [&mut e, &mut alone] {
        pumps(e, 25, 1);
    }
    assert_eq!(
        differ(&e, &alone),
        [""; 0],
        "an edit that moves nothing, then a pump"
    );
}

/// Keys that turned physics off while they played no longer hold the bodies once they are gone.
#[test]
fn a_restore_takes_back_the_keys_that_play() {
    for mode in [2, 3] {
        let open = || {
            let mut e = Editor::open(&fixtures().join("swing600.pmm")).unwrap();
            apply(&mut e, [Command::SetPhysicsMode(mode)]);
            e.seek(60).unwrap();
            pumps(&mut e, 0, 20);
            e
        };
        let (mut e, mut alone) = (open(), open());
        let before = e.snapshot();
        apply(&mut e, register(false));
        for e in [&mut e, &mut alone] {
            e.toggle_play(20 * 33).unwrap();
            pumps(e, 21, 5);
        }
        assert_ne!(followers(&e), followers(&alone), "mode {mode}: playing");
        e.restore(before).unwrap();
        for e in [&mut e, &mut alone] {
            e.toggle_play(26 * 33).unwrap();
        }
        assert_eq!(followers(&e), followers(&alone), "mode {mode}: stopped");
    }
}

/// A gravity that is not registered lives in the document and in the world it was given to; a
/// model that came and went has built that world again with another one.
#[test]
fn a_restore_brings_the_gravity_back() {
    let weightless = || {
        let mut e = Editor::new(
            Document::startup(),
            Some(fixtures().join("never-written.pmm")),
        )
        .unwrap();
        apply(
            &mut e,
            [Command::SetPhysicsMode(1), Command::SelectCameraMode],
        );
        apply(&mut e, [Command::SetGravityChannel(0, 0.0)]);
        e.load_model("chain8.pmx".as_ref()).unwrap();
        pumps(&mut e, 0, 60);
        e
    };
    let (mut e, mut alone) = (weightless(), weightless());
    let before = e.snapshot();
    e.load_model("chain8.pmd".as_ref()).unwrap();
    let slot = e.doc.pmm.selected_model_slot;
    apply(&mut e, [Command::DeleteModel(slot)]);
    assert_ne!(e.doc.pmm.physics.gravity_magnitude, 0.0);
    e.restore(before).unwrap();
    for e in [&mut e, &mut alone] {
        e.reset_physics();
        pumps(e, 60, 300);
    }
    assert_eq!(bodies(&e), bodies(&alone));

    // The playback goes on with it, and the stop leaves it there.
    let (mut e, mut alone) = (weightless(), weightless());
    for e in [&mut e, &mut alone] {
        e.options.stop_frame = 300;
    }
    let before = e.snapshot();
    e.load_model("chain8.pmd".as_ref()).unwrap();
    let slot = e.doc.pmm.selected_model_slot;
    apply(&mut e, [Command::DeleteModel(slot)]);
    for e in [&mut e, &mut alone] {
        e.toggle_play(60 * 33).unwrap();
        pumps(e, 61, 5);
    }
    e.restore(before).unwrap();
    for e in [&mut e, &mut alone] {
        assert!(e.playing());
        e.toggle_play(66 * 33).unwrap();
        e.reset_physics();
        pumps(e, 67, 300);
    }
    assert_eq!(bodies(&e), bodies(&alone), "restored while playing");
}

/// An edit that fails has changed nothing, so the world has no reason to go.
#[test]
fn a_failed_edit_of_a_model_file_keeps_the_world() {
    for model in ["chain8.pmx", "chain8.pmd"] {
        let mut e = person(false, false);
        let slot = u8::from(model == "chain8.pmd");
        apply(&mut e, [Command::SelectModel(slot)]);
        let (before, opens) = (e.snapshot(), e.physics_opens);
        let mut fails = vec![];
        for name in [
            EnglishName::Bone(99_999),
            EnglishName::Morph(99_999),
            EnglishName::Group(99_999),
        ] {
            let text = "Renamed".into();
            fails.push(Command::SetEnglishName { name, text });
        }
        let (rigids, joints) = e.doc.models[usize::from(slot)].physics_records().unwrap();
        fails.push(Command::SetPhysicsModel {
            rigids: Vec::new(),
            joints: joints.clone(),
        });
        let mut boneless = rigids;
        boneless[0].bone = i16::MAX;
        fails.push(Command::SetPhysicsModel {
            rigids: boneless,
            joints,
        });
        if slot == 1 {
            let mut names = vec!["toon.bmp".to_string(); 10];
            names[9] = "n".repeat(100);
            fails.push(Command::SetToonFileNames(names));
        }
        for edit in fails {
            e.apply(edit.clone()).unwrap_err();
            e.restore(before.clone()).unwrap();
            assert_eq!(e.physics_opens, opens, "{model}: {edit:?}");
        }
    }
}

/// The document says the same after the files it was loaded from are gone.
#[test]
fn a_restore_does_not_read_the_model_again() {
    let dir = scratch("snapshot-model-gone");
    let model = dir.join("chain8.pmx");
    std::fs::copy(fixtures().join("chain8.pmx"), &model).unwrap();
    let mut e = Editor::new(Document::startup(), Some(dir.join("scene.pmm"))).unwrap();
    e.load_model(&model).unwrap();
    let (before, saved) = (e.snapshot(), e.doc.save().unwrap());
    apply(&mut e, [Command::DeleteModel(0)]);
    std::fs::remove_file(&model).unwrap();
    e.restore(before).unwrap();
    assert!(e.doc.save().unwrap() == saved);
    assert_eq!(e.physics.scene.models.len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}
