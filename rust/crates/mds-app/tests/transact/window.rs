//! A person works in the window, pass by pass, while an agent edits another model.

use super::parity::content;
use super::scene::{large_edit, Person, CHAIN, HAIR, IK, LIPS};
use super::{apply, bones, key, run, spread, Agent as _};
use egui::{Event, Key, Modifiers, Pos2, Rect};
use mds_app::editor::Editor;
use mds_app::ui::{self, Ctx, Place, AREAS};
use mds_doc::retarget::Target;
use mds_doc::{Command as C, Document};

/// An editor in the window passes of `window.rs`, without a GPU.
struct Rig {
    editor: Editor,
    egui: egui::Context,
    now_ms: u64,
    status: String,
}

impl Rig {
    fn new(editor: Editor) -> Rig {
        let mut rig = Rig {
            editor,
            egui: egui::Context::default(),
            now_ms: 2000,
            status: String::new(),
        };
        rig.passes(3);
        rig
    }

    fn pass(&mut self, events: Vec<Event>) {
        self.now_ms += 33;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_max(Pos2::ZERO, Pos2::new(1600.0, 1000.0))),
            events,
            focused: true,
            ..Default::default()
        };
        let mut output = self.egui.clone().run_ui(input, |ui| {
            let mut c = Ctx {
                editor: &mut self.editor,
                now_ms: self.now_ms,
                egui: Some(ui.ctx().clone()),
                viewport: None,
                status: &mut self.status,
            };
            for area in &AREAS {
                (area.pass)(ui, &mut c);
            }
            ui::keys(ui, &mut c);
            c.editor.pump(c.now_ms).unwrap();
            for area in &AREAS {
                match area.place {
                    Place::Side => area.show_side(ui, &mut c),
                    Place::Bottom => (area.show)(ui, &mut c),
                    Place::Menu(_) | Place::Viewport | Place::Dialog => {}
                }
            }
        });
        output.textures_delta.clear();
    }

    fn passes(&mut self, n: usize) {
        for _ in 0..n {
            self.pass(Vec::new());
        }
    }

    fn chord(&mut self, key: Key) {
        let modifiers = Modifiers::CTRL;
        for pressed in [true, false] {
            self.pass(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }
}

/// The bone keys of a model without their marks.
pub fn bone_keys(doc: &Document, slot: u8) -> String {
    let mut models = doc.pmm.models.iter();
    let mut keys = models.find(|m| m.slot == slot).unwrap().bone_keys.clone();
    keys.values_mut().for_each(|k| k.allocated = 0);
    format!("{:?} {:?}", keys.heads(), keys.records())
}

/// What the person sees as selected, where they stand and the camera that no key holds.
fn view(doc: &Document) -> String {
    let p = &doc.pmm;
    let selected = (p.selected_model_slot, p.selected_accessory_slot);
    let m = p.models.iter().find(|m| m.slot == p.selected_model_slot);
    let bones = m.map(|m| {
        let marks = m.bone_pose.iter().map(|b| b.flags);
        (m.selection.selected_bone, marks.collect::<Vec<_>>())
    });
    let camera = (p.camera_state, p.camera_perspective, p.settings.camera_fov);
    let light = p.light_state;
    let frame = (p.timeline.current_frame, p.settings.options);
    format!("{selected:?} {bones:?} {camera:?} {light:?} {frame:?}")
}

#[test]
fn an_edit_between_window_passes_leaves_the_person_and_one_ctrl_z_takes_it_back() {
    let mut rig = Rig::new(Person::Unregistered.editor());
    let person = view(&rig.editor.doc);
    let before = bone_keys(&rig.editor.doc, IK);
    for frame in [45, 30] {
        rig.editor
            .edit(|tx| {
                for bone in [1, 3] {
                    tx.at(Target::Model(IK), frame + bone)?;
                    run(tx, key(bone, [1.0, 2.0, 3.0]))?;
                }
                Ok(())
            })
            .unwrap();
        rig.passes(5);
        assert_eq!(view(&rig.editor.doc), person, "at {frame}");
        assert_eq!(rig.status, "");
        let edited = bone_keys(&rig.editor.doc, IK);
        assert_ne!(edited, before, "at {frame}");

        // The person goes to the model to undo, and comes back.
        let distance = rig.editor.doc.pmm.camera_state;
        apply(&mut rig.editor, [C::SelectModel(IK)]);
        rig.passes(2);
        rig.chord(Key::Z);
        assert_eq!(bone_keys(&rig.editor.doc, IK), before, "at {frame}");
        assert_eq!(rig.editor.current_frame(), 30);
        assert_eq!(rig.editor.doc.pmm.camera_state, distance);
        rig.chord(Key::X);
        assert_eq!(bone_keys(&rig.editor.doc, IK), edited, "at {frame}");
        rig.chord(Key::Z);
        apply(
            &mut rig.editor,
            [C::SelectModel(HAIR), C::SelectBones(vec![1, 2])],
        );
        rig.passes(2);
        // The bones of the hair that were posed are not touched by any of it.
        assert_eq!(rig.editor.doc.pmm.selected_model_slot, HAIR);
        let shown = view(&rig.editor.doc);
        assert_eq!(shown, person, "at {frame}, back");
    }
}

/// Next to a window at which only the person works.
#[test]
fn only_the_edits_of_the_agent_go_back_between_window_passes() {
    let [mut rig, mut twin] = [(); 2].map(|()| Rig::new(Person::Unregistered.editor()));
    let before = content(&rig.editor.doc);
    let mut agent = rig.editor.connect();
    let start = rig.editor.revision();
    rig.editor.transact(&mut agent, large_edit).unwrap();
    rig.passes(5);
    twin.passes(5);
    let edited = content(&rig.editor.doc);
    assert!(edited != before);

    let register = |rig: &mut Rig| {
        apply(&mut rig.editor, [C::SelectModel(LIPS)]);
        apply(&mut rig.editor, key(1, [2.0; 3]));
        rig.passes(5);
    };
    register(&mut rig);
    register(&mut twin);
    let person = view(&rig.editor.doc);
    assert!(content(&twin.editor.doc) != before);
    assert!(content(&rig.editor.doc) != edited);

    assert_eq!(rig.editor.revert(&mut agent, start), Ok(1));
    rig.passes(5);
    twin.passes(5);
    assert_eq!(rig.status, "");
    assert_eq!(view(&rig.editor.doc), person);
    assert!(content(&rig.editor.doc) == content(&twin.editor.doc));
    assert_eq!(drawn(&rig.editor), drawn(&twin.editor));

    // The person's own step is the next to undo.
    rig.chord(Key::Z);
    twin.chord(Key::Z);
    for slot in [LIPS, IK] {
        let keys = |rig: &Rig| bone_keys(&rig.editor.doc, slot);
        assert_eq!(keys(&rig), keys(&twin));
    }
}

#[test]
fn an_edit_of_many_steps_is_one_step_to_undo_on_each_model() {
    let mut e = Person::Unregistered.with_history();
    let slots = [IK, CHAIN, HAIR];
    let before = slots.map(|slot| bone_keys(&e.doc, slot));
    let new = e.edit(large_edit).unwrap();
    assert_eq!(new, 8);
    let edited = slots.map(|slot| bone_keys(&e.doc, slot));
    for (i, slot) in slots.into_iter().enumerate() {
        assert_ne!(edited[i], before[i], "{slot}");
        apply(&mut e, [C::SelectModel(slot), C::Undo]);
        assert_eq!(bone_keys(&e.doc, slot), before[i], "{slot}");
        apply(&mut e, [C::Redo]);
        assert_eq!(bone_keys(&e.doc, slot), edited[i], "{slot}");
        apply(&mut e, [C::Undo]);
    }
    // The steps of the person come after it: a pose, then a key.
    apply(&mut e, [C::SelectModel(IK), C::Undo]);
    assert_eq!(bone_keys(&e.doc, IK), before[0]);
    apply(&mut e, [C::Undo]);
    assert_ne!(bone_keys(&e.doc, IK), before[0]);
}

/// The world stands at the frame of the person, so what it does to a bone is no value for a key
/// elsewhere.
#[test]
fn a_bone_that_the_physics_moves_is_registered_as_the_edit_poses_it() {
    let mut e = Person::Model.editor();
    e.edit(|tx| {
        tx.at(Target::Model(IK), 45)?;
        run(tx, key(6, [0.0; 3]))
    })
    .unwrap();
    let m = &e.doc.pmm.models[usize::from(IK)];
    let mut keys = m.bone_keys.records().iter().map(|(_, k)| k);
    let key = keys.find(|k| k.frame == 45).unwrap();
    assert_eq!(key.rotation, super::TURN);
}

/// The models on screen play on their own copies of the keys. Here no other command, which would
/// hand them over, comes between the edit and the playback.
#[test]
fn a_key_of_an_edit_plays_at_once() {
    let mut e = Person::Model.editor();
    e.apply(C::SetPhysicsMode(0)).unwrap();
    let mut unedited = Editor::new(e.doc.clone(), e.path.clone()).unwrap();
    e.edit(|tx| {
        for frame in [45, 50] {
            tx.at(Target::Model(IK), frame)?;
            run(tx, key(1, [50.0, 2.0, 3.0]))?;
        }
        Ok(())
    })
    .unwrap();
    let mut fresh = Editor::new(e.doc.clone(), e.path.clone()).unwrap();
    for e in [&mut e, &mut fresh, &mut unedited] {
        e.toggle_play(2000).unwrap();
    }
    let mut most = 0.0f32;
    for i in 1..60 {
        for e in [&mut e, &mut fresh, &mut unedited] {
            e.pump(2000 + i * 33).unwrap();
        }
        assert!(e.playing());
        assert_eq!(bones(&e), bones(&fresh), "pass {i}");
        most = most.max(spread(&bones(&e), &bones(&unedited)));
    }
    assert!(most > 40.0, "{most}");
}

/// What the viewport draws: the meshes and accessories, and the models as the world has them.
fn drawn(e: &Editor) -> String {
    let stage = e.with_stage([64, 48], &[[0.0; 2]], |f, s| {
        let meshes = f.models.iter().map(|(m, _)| m.edge_probe(None, &f.view));
        let accessories = s.accessories.iter().map(|a| a.world);
        format!(
            "{:?} {:?}",
            meshes.collect::<Vec<_>>(),
            accessories.collect::<Vec<_>>()
        )
    });
    let models = e.physics.scene.models.iter();
    let models: Vec<_> = models
        .map(|m| (m.slot, m.order, m.visible, m.bones.len()))
        .collect();
    format!("{} {models:?}", stage.unwrap())
}

#[test]
fn the_window_draws_the_models_and_accessories_of_an_edit_as_after_an_open() {
    let mut e = Person::Model.editor();
    e.apply(C::SetPhysicsMode(0)).unwrap();
    let edit = e.edit(|tx| {
        large_edit(tx)?;
        let (path, data) = (".\\cube.x".into(), super::read("cube.x"));
        run(
            tx,
            [
                C::LoadAccessory { path, data },
                C::DeleteModel(CHAIN),
                C::DeleteAccessory(0),
                C::SetFloorVisible(false),
            ],
        )?;
        tx.at(Target::Model(IK), 30)?;
        let order = C::SetModelDrawOrder(vec![4, 8, 0, 1, 2, 3, 7, 6]);
        run(tx, [C::SetEdgeScale(0.3), order])
    });
    assert_eq!(edit, Ok(()));
    let mut fresh = Editor::new(e.doc.clone(), e.path.clone()).unwrap();
    for e in [&mut e, &mut fresh] {
        e.pump(3000).unwrap();
        e.pump(3033).unwrap();
    }
    assert_eq!(e.physics.scene.models.len(), 8);
    assert!(
        e.with_stage([64, 48], &[[0.0; 2]], |_, s| s.accessories.len())
            .unwrap()
            > 0
    );
    assert_eq!(drawn(&e), drawn(&fresh));
}
