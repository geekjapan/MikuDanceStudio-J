//! Models, accessories and media that an edit loads and deletes.

use super::parity::content;
use super::scene::{accessory, Person, CHAIN, HAIR, IK, LIPS};
use super::{apply, bones, files, key, read, run, Agent as _};
use mds_app::editor::Editor;
use mds_app::transact::{Refused, Tx};
use mds_doc::retarget::Target;
use mds_doc::{Command as C, GlobalTrack as G, OutsideParent as O};
use mds_media::avi::{AviWriter, Config};
use std::path::PathBuf;

type Step = Box<dyn Fn(&mut Tx) -> Result<(), String>>;

/// `chain8_ik.pmx` in other clothes: the same bones and morphs.
fn other_clothes() -> &'static str {
    let mut p = mds_formats::pmx::Pmx::read(&read("chain8_ik.pmx")).unwrap();
    p.materials[0].diffuse = [0.1, 0.2, 0.3, 1.0];
    let file = "other.pmx";
    std::fs::write(files().join(file), p.write().unwrap()).unwrap();
    file
}

/// Runs the two halves on the scene of `editor` in one edit and in two, which leave the same
/// document and the same poses on screen.
fn in_one_and_in_two(
    editor: impl Fn() -> Editor,
    name: &str,
    delete: &Step,
    load: &Step,
) -> Editor {
    let (mut one, mut two) = (editor(), editor());
    one.edit(|tx| {
        delete(tx)?;
        load(tx)
    })
    .unwrap();
    two.edit(|tx| delete(tx)).unwrap();
    two.edit(|tx| load(tx)).unwrap();
    let (a, b) = (format!("{:#?}", one.doc), format!("{:#?}", two.doc));
    let differ = a.lines().zip(b.lines()).find(|(a, b)| a != b);
    assert_eq!(differ, None, "{name}");
    assert!(a == b, "{name}");
    // How the hair swings depends on the order in which the models came.
    for e in [&mut one, &mut two] {
        apply(e, [C::SetPhysicsMode(0)]);
        e.pump(3000).unwrap();
    }
    assert_eq!(bones(&one), bones(&two), "{name}");
    one
}

/// The bones and morphs are those of the model before, but neither its poses nor its steps to undo
/// are for this one.
#[test]
fn a_model_in_the_slot_of_a_deleted_one_is_new() {
    let file = other_clothes();
    for person in Person::ALL {
        for slot in [IK, CHAIN, HAIR, LIPS] {
            let delete: Step = Box::new(move |tx| run(tx, [C::DeleteModel(slot)]));
            let load: Step = Box::new(move |tx| {
                assert_eq!(tx.load_model(file.as_ref()), Ok(slot));
                tx.at(Target::Model(slot), 100)?;
                run(tx, key(2, [1.0, 2.0, 3.0]))?;
                let on = if slot == IK { CHAIN } else { IK };
                tx.at(Target::Model(on), 30)?;
                let mut models = tx.doc().pmm.models.iter();
                let m = models.find(|m| m.slot == on).unwrap();
                let mut parents = vec![O::None; m.selector_pose.len()];
                parents[0] = O::Bone {
                    model: slot,
                    bone: 3,
                };
                run(tx, [C::RegisterOutsideParents(parents)])?;
                tx.at(Target::Scene, 30)?;
                run(
                    tx,
                    [
                        C::SetCameraParentModel(Some(slot)),
                        C::SetCameraParentBone(3),
                        C::RegisterGlobalKeys(vec![G::Camera]),
                    ],
                )
            });
            let name = format!("{person:?}, model {slot}");
            let mut e = in_one_and_in_two(|| person.with_history(), &name, &delete, &load);
            let keys = |e: &Editor| {
                let mut models = e.doc.pmm.models.iter();
                let m = models.find(|m| m.slot == slot).unwrap();
                format!("{:?}", m.bone_keys)
            };
            apply(&mut e, [C::SelectModel(slot), C::ClearKeySelection]);
            let before = keys(&e);
            assert!(e.apply(C::Undo).is_err(), "{name}");
            assert_eq!(keys(&e), before, "{name}");
        }
    }
}

/// What hangs on what, one line for each model, the camera and each accessory: the values on screen
/// and the keys at frame 30.
fn ties(e: &Editor) -> Vec<String> {
    let p = &e.doc.pmm;
    let models = p.models.iter().map(|m| {
        let keys = m.display_keys.records().iter().map(|(_, k)| k);
        let keys = keys.filter(|k| k.frame == 30).map(|k| &k.selectors);
        let keys: Vec<_> = keys.collect();
        format!("model {}: {:?}, keys {keys:?}", m.slot, m.selector_pose)
    });
    let keys = p.camera.records().iter().map(|(_, k)| k);
    let keys = keys.filter(|k| k.frame == 30);
    let keys: Vec<_> = keys.map(|k| (k.parent_model, k.parent_bone)).collect();
    let a = &p.appearance;
    let shown = (a.camera_parent_model, a.camera_parent_bone);
    let camera = format!("camera: {shown:?}, keys {keys:?}");
    let accessories = p.accessories.iter().map(|a| {
        let keys = a.keys.records().iter().map(|(_, k)| k);
        let keys = keys.filter(|k| k.frame == 30);
        let keys = keys.map(|k| (k.parent_model, k.parent_bone, k.opacity_visible));
        let (s, keys) = (&a.state, keys.collect::<Vec<_>>());
        let shown = (s.parent_model, s.parent_bone, s.opacity_visible);
        format!("accessory {}: {shown:?}, keys {keys:?}", a.slot)
    });
    models.chain([camera]).chain(accessories).collect()
}

fn orders(e: &Editor) -> Vec<String> {
    let p = &e.doc.pmm;
    let models = p.models.iter();
    let models = models.map(|m| (m.slot, m.selection.combo_index, m.display_order));
    let accessories = p.accessories.iter().map(|a| (a.slot, a.order));
    let models = models.map(|m| format!("model {m:?}"));
    models
        .chain(accessories.map(|a| format!("accessory {a:?}")))
        .collect()
}

/// Runs `tie`, and then an edit that puts another object in the place of one and runs it again.
/// `what` is as before, and a change of frame changes nothing on screen.
fn stays(
    what: fn(&Editor) -> Vec<String>,
    tie: impl Fn(&mut Tx) -> Result<(), String> + Copy + 'static,
    delete: impl Fn(&mut Tx) -> Result<(), String> + 'static,
    load: impl Fn(&mut Tx) -> Result<(), String> + 'static,
) {
    let editor = || {
        let mut e = Person::Scene.editor();
        apply(&mut e, [C::SetPhysicsMode(0)]);
        e.edit(tie).unwrap();
        e
    };
    let before = what(&editor());
    let load: Step = Box::new(move |tx| {
        load(tx)?;
        tie(tx)
    });
    let mut e = in_one_and_in_two(editor, "", &(Box::new(delete) as Step), &load);
    assert_eq!(what(&e), before);
    let shown = (ties(&e), bones(&e));
    e.seek(31).unwrap();
    e.seek(30).unwrap();
    e.pump(6000).unwrap();
    assert_eq!(ties(&e), shown.0, "after a change of frame");
    assert_eq!(bones(&e), shown.1, "after a change of frame");
}

/// [`stays`] with other clothes for `IK`.
fn stays_with_a_model(
    what: fn(&Editor) -> Vec<String>,
    tie: impl Fn(&mut Tx) -> Result<(), String> + Copy + 'static,
) {
    let file = other_clothes();
    stays(
        what,
        tie,
        |tx| run(tx, [C::DeleteModel(IK)]),
        move |tx| {
            assert_eq!(tx.load_model(file.as_ref()), Ok(IK));
            Ok(())
        },
    );
}

#[test]
fn an_outside_parent_tied_again_as_it_was_stays() {
    stays_with_a_model(ties, |tx| {
        tx.at(Target::Model(CHAIN), 30)?;
        let mut models = tx.doc().pmm.models.iter();
        let m = models.find(|m| m.slot == CHAIN).unwrap();
        let mut parents = vec![O::None; m.selector_pose.len()];
        parents[0] = O::Bone { model: IK, bone: 3 };
        run(tx, [C::RegisterOutsideParents(parents)])
    });
}

#[test]
fn a_camera_tied_again_as_it_was_stays() {
    stays_with_a_model(ties, |tx| {
        tx.at(Target::Scene, 30)?;
        run(
            tx,
            [
                C::SetCameraParentModel(Some(IK)),
                C::SetCameraParentBone(3),
                C::RegisterGlobalKeys(vec![G::Camera]),
            ],
        )
    });
}

#[test]
fn an_accessory_tied_again_as_it_was_stays() {
    stays_with_a_model(ties, |tx| {
        tx.at(Target::Accessory(1), 30)?;
        let hang = accessory(tx.doc(), 1, |a| {
            (a.parent_model, a.parent_bone) = (IK.into(), 3);
            a.opacity_visible |= 1;
        });
        run(tx, [hang, C::RegisterGlobalKeys(vec![G::Accessory(1)])])
    });
}

#[test]
fn model_orders_set_again_as_they_were_stay() {
    stays_with_a_model(orders, |tx| {
        let slots: Vec<u8> = (0..=LIPS).collect();
        let calc = C::SetModelCalcOrder(slots.clone());
        run(tx, [C::SetModelDrawOrder(slots), calc])
    });
}

#[test]
fn an_accessory_order_set_again_as_it_was_stays() {
    stays(
        orders,
        |tx| run(tx, [C::SetAccessoryOrder(vec![0, 1])]),
        |tx| run(tx, [C::DeleteAccessory(0)]),
        |tx| {
            let (path, data) = ("C:\\a\\cube.x".into(), read("cube.x"));
            run(tx, [C::LoadAccessory { path, data }])
        },
    );
}

#[test]
fn an_accessory_in_the_slot_of_a_deleted_one_is_new() {
    std::fs::copy(files().join("cube.x"), files().join("other.x")).unwrap();
    for person in Person::ALL {
        for slot in [0, 1] {
            // The second is the path of the one before.
            for path in [
                ".\\other.x",
                ["C:\\a\\cube.x", "C:\\a\\cube2.x"][usize::from(slot)],
            ] {
                let delete: Step = Box::new(move |tx| run(tx, [C::DeleteAccessory(slot)]));
                let load: Step = Box::new(move |tx| {
                    let data = read("cube.x");
                    let path = path.into();
                    run(tx, [C::LoadAccessory { path, data }])?;
                    tx.at(Target::Accessory(slot), 100)?;
                    let there = accessory(tx.doc(), slot, |a| a.position = [50.0, 0.0, 0.0]);
                    run(tx, [there, C::RegisterGlobalKeys(vec![G::Accessory(slot)])])
                });
                let name = format!("{person:?}, accessory {slot} from {path}");
                let e = in_one_and_in_two(|| person.with_history(), &name, &delete, &load);
                let mut accessories = e.doc.pmm.accessories.iter();
                let a = accessories.find(|a| a.slot == slot).unwrap();
                assert_eq!(a.state.position, [0.0; 3], "{name}");
            }
        }
    }
}

/// How many accessories the viewport draws.
fn drawn_accessories(e: &Editor) -> usize {
    e.with_stage([64, 48], &[[0.0; 2]], |_, s| s.accessories.len())
        .unwrap()
}

#[test]
fn an_accessory_loaded_again_is_drawn_from_the_file_as_it_is_now() {
    let again = || C::LoadAccessory {
        path: ".\\again.x".into(),
        data: read("cube.x"),
    };
    let file = files().join("again.x");
    std::fs::write(&file, "half of a file").unwrap();
    let mut e = Person::Model.editor();
    e.edit(|tx| run(tx, [again()])).unwrap();
    let before = drawn_accessories(&e);
    std::fs::write(&file, read("cube.x")).unwrap();
    e.edit(|tx| run(tx, [C::DeleteAccessory(2), again()]))
        .unwrap();
    assert_eq!(drawn_accessories(&e), before + 1);
}

/// The person had the model selected, the camera and an accessory on it.
#[test]
fn a_model_that_goes_lets_go_of_what_the_person_had_on_it() {
    let editor = || {
        let mut e = Person::CameraFollows.editor();
        let hang = accessory(&e.doc, 1, |a| (a.parent_model, a.parent_bone) = (5, 2));
        apply(&mut e, [hang]);
        let p = &e.doc.pmm;
        assert_eq!(p.selected_model_slot, CHAIN);
        assert_eq!(p.appearance.camera_parent_model, i32::from(CHAIN));
        assert_eq!(p.settings.options[0], 0);
        e
    };
    let (mut e, mut window) = (editor(), editor());
    e.edit(|tx| run(tx, [C::DeleteModel(CHAIN)])).unwrap();
    apply(&mut window, [C::DeleteModel(CHAIN)]);
    for e in [&e, &window] {
        let p = &e.doc.pmm;
        assert_ne!(p.settings.options[0], 0, "camera mode");
        let a = &p.appearance;
        assert_eq!((a.camera_parent_model, a.camera_parent_bone), (-1, 0));
        let state = &p.accessories[1].state;
        assert_eq!((state.parent_model, state.parent_bone), (-1, 0));
    }
    assert_eq!(e.doc.save().unwrap(), window.doc.save().unwrap());
}

/// The delete button of the window, which only takes the selected one, goes to the first.
#[test]
fn an_accessory_that_goes_leaves_another_selected() {
    for (gone, selected) in [(0, 1), (1, 0)] {
        let mut e = Person::UnregisteredScene.editor();
        assert_eq!(e.doc.pmm.selected_accessory_slot, 1);
        e.edit(|tx| run(tx, [C::DeleteAccessory(gone)])).unwrap();
        assert_eq!(e.doc.pmm.selected_accessory_slot, selected);
    }
}

/// The effects are those of the objects in their order, which moves up behind one that goes.
#[test]
fn the_effects_stay_with_their_objects() {
    let mut e = Person::Model.editor();
    let models = e.doc.pmm.models.len();
    let objects = models + e.doc.pmm.accessories.len();
    let effects = |e: &Editor| -> Vec<String> {
        let assigned = e.mme.assignments.iter();
        assigned.map(|a| a.effect.clone()).collect()
    };
    for (i, a) in e.mme.assignments.iter_mut().enumerate() {
        a.effect = format!("{i}.fx");
    }
    let mut left = effects(&e);
    assert_eq!(left.len(), objects);
    e.edit(|tx| run(tx, [C::DeleteAccessory(0)])).unwrap();
    left.remove(models);
    assert_eq!(effects(&e), left);
    e.edit(|tx| run(tx, [C::DeleteModel(IK)])).unwrap();
    left.remove(usize::from(IK));
    assert_eq!(effects(&e), left);
    e.edit(|tx| tx.load_model("chain8.pmx".as_ref())).unwrap();
    left.insert(usize::from(IK), String::new());
    assert_eq!(effects(&e), left);
}

/// `samples` samples of silence at 8 kHz.
fn sound(samples: u32) -> Vec<u8> {
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + samples).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data");
    wav.extend(samples.to_le_bytes());
    wav.resize(wav.len() + samples as usize, 0x80);
    wav
}

/// A picture of one gray.
fn still(gray: u8) -> Vec<u8> {
    mds_render::encode_png(8, 4, &[gray, gray, gray, 255].repeat(32))
}

/// A movie of one gray.
fn clip(gray: u8) -> Vec<u8> {
    let config = Config {
        width: 8,
        height: 4,
        fps_num: 30,
        fps_den: 1,
        audio: None,
    };
    let mut data = std::io::Cursor::new(Vec::new());
    let mut movie = AviWriter::new(&mut data, config).unwrap();
    movie.write_frame(&[gray; 96]).unwrap();
    movie.finish().unwrap();
    data.into_inner()
}

/// The length of the sound, and the first pixel of the movie and of the picture.
fn media(e: &Editor) -> (Option<usize>, Option<u8>, Option<u8>) {
    let wave = e.wave.as_ref().map(|w| w.data.size as usize);
    let (movie, picture) = e
        .with_stage([64, 48], &[[0.0; 2]], |_, s| {
            [s.movie, s.picture].map(|p| p.map(|p| p.image.rgba[0]))
        })
        .unwrap()
        .into();
    (wave, movie, picture)
}

/// Writes the file and gives the command that loads it.
fn load(kind: &str, folder: &std::path::Path, data: Vec<u8>) -> C {
    let path = folder.join(kind);
    std::fs::write(&path, &data).unwrap();
    let path = path.to_string_lossy().into_owned();
    match kind {
        "sound.wav" => C::LoadWave { path, data },
        "clip.avi" => C::LoadBackgroundMovie { path, data },
        _ => C::LoadBackgroundPicture { path, data },
    }
}

fn beside_the_media(name: &str) -> (Editor, PathBuf) {
    let folder = files().join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let mut e = Person::Model.editor();
    e.doc.edit.viewport = Some(mds_app::viewport::media_viewport([0, 0, 640, 480]));
    (e, folder)
}

/// The document names a file by its path alone, and that stays.
#[test]
fn media_loaded_again_from_the_same_path_are_those_of_the_file_now() {
    let (mut e, folder) = beside_the_media("again");
    let mut window = Editor::new(e.doc.clone(), e.path.clone()).unwrap();
    window.doc.edit.viewport = e.doc.edit.viewport;
    let mut edit = |kind, data: Vec<u8>| {
        let command = load(kind, &folder, data);
        e.modified = false;
        e.edit(|tx| run(tx, [command.clone()])).unwrap();
        assert!(e.modified, "{kind}");
        window.apply(command).unwrap();
        assert_eq!(e.doc.save().unwrap(), window.doc.save().unwrap(), "{kind}");
        assert_eq!(media(&e), media(&window), "{kind}");
        media(&e)
    };
    edit("sound.wav", sound(800));
    edit("clip.avi", clip(10));
    assert_eq!(
        edit("still.png", still(20)),
        (Some(800), Some(10), Some(20))
    );
    assert_eq!(edit("sound.wav", sound(8000)).0, Some(8000));
    assert_eq!(edit("clip.avi", clip(200)).1, Some(200));
    assert_eq!(edit("still.png", still(210)).2, Some(210));
}

#[test]
fn an_edit_of_one_file_keeps_the_others_that_are_gone_from_the_disk() {
    let (mut e, folder) = beside_the_media("gone");
    let sound_file = |samples| load("sound.wav", &folder, sound(samples));
    let loads = [
        sound_file(800),
        load("clip.avi", &folder, clip(10)),
        load("still.png", &folder, still(20)),
    ];
    e.edit(|tx| run(tx, loads)).unwrap();
    assert_eq!(media(&e), (Some(800), Some(10), Some(20)));
    std::fs::remove_file(folder.join("clip.avi")).unwrap();
    std::fs::remove_file(folder.join("still.png")).unwrap();
    e.edit(|tx| run(tx, [sound_file(1600)])).unwrap();
    assert_eq!(media(&e), (Some(1600), Some(10), Some(20)));
    std::fs::remove_file(folder.join("sound.wav")).unwrap();
    let still = load("still.png", &folder, still(30));
    e.edit(|tx| run(tx, [still])).unwrap();
    assert_eq!(media(&e), (Some(1600), Some(10), Some(30)));
}

#[test]
fn the_media_and_accessories_before_an_edit_come_back() {
    let (mut e, folder) = beside_the_media("back");
    let names = ["sound.wav", "clip.avi", "still.png"];
    let first = [sound(800), clip(10), still(20)];
    for (kind, data) in names.into_iter().zip(first) {
        apply(&mut e, [load(kind, &folder, data)]);
    }
    let state = |e: &Editor| (media(e), ties(e), drawn_accessories(e));
    let (before, saved) = (state(&e), content(&e.doc));
    assert_eq!(before.0, (Some(800), Some(10), Some(20)));

    let others = folder.join("others");
    std::fs::create_dir_all(&others).unwrap();
    let loads = names
        .into_iter()
        .zip([sound(8000), clip(200), still(210)])
        .map(|(kind, data)| load(kind, &others, data));
    let mut agent = e.connect();
    e.transact(&mut agent, |tx| {
        run(tx, loads)?;
        run(tx, [C::DeleteAccessory(0)])
    })
    .unwrap();
    assert_eq!(state(&e).0, (Some(8000), Some(200), Some(210)));
    assert_ne!(state(&e).2, before.2);
    let edited = e.revision();
    e.revert(&mut agent, 0).unwrap();
    assert_eq!(state(&e), before);
    assert!(content(&e.doc) == saved);

    // Without the sound of before nothing goes back.
    e.revert(&mut agent, edited).unwrap();
    std::fs::remove_file(folder.join("sound.wav")).unwrap();
    let after = state(&e);
    let r = e.revert(&mut agent, 0);
    assert!(matches!(r, Err(Refused::Failed(_))), "{r:?}");
    assert_eq!(state(&e), after);
}
