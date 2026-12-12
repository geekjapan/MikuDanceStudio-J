//! 途中で失敗したモデルを、編集中のシーンや次の物理再構築に持ち込まない。

use mds_app::editor::Editor;
use mds_doc::Command;
use mds_formats::pmx::Pmx;
use std::path::Path;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/rust")
            .join(name),
    )
    .unwrap()
}

fn load(path: &str, data: Vec<u8>) -> Command {
    Command::LoadModel {
        path: path.into(),
        data,
    }
}

fn trace(editor: &Editor) -> String {
    let mut text = String::new();
    editor
        .physics
        .write_frame(&mut text, editor.current_frame())
        .unwrap();
    text
}

#[test]
fn a_rejected_file_does_not_replace_the_source_of_a_live_model() {
    let mut editor = Editor::empty();
    editor.apply(load("a.pmx", fixture("chain8.pmx"))).unwrap();
    let before = editor.doc.save().unwrap();
    let poses = trace(&editor);
    let opens = editor.physics_opens;
    assert!(editor.apply(load("a.pmx", vec![0; 8])).is_err());
    assert_eq!(editor.physics_opens, opens);
    assert_eq!(trace(&editor), poses);
    assert!(editor.doc.save().unwrap() == before);

    editor.apply(load("b.pmx", fixture("morph4.pmx"))).unwrap();
    assert_eq!(editor.physics.scene.models.len(), 2);
    assert_eq!(editor.physics.scene.models[0].bones.len(), 8);
    assert_eq!(editor.doc.pmm.selected_model_slot, 1);
}

#[test]
fn a_rejected_mesh_leaves_the_selection_and_the_saved_scene_intact() {
    let mut editor = Editor::empty();
    editor.apply(load("a.pmx", fixture("chain8.pmx"))).unwrap();
    let before = editor.doc.save().unwrap();
    editor.modified = false;
    let poses = trace(&editor);
    let opens = editor.physics_opens;
    let mut bad = Pmx::read(&fixture("morph4.pmx")).unwrap();
    bad.indices[0] = bad.vertices.len() as i32;
    let result = editor.apply(load("b.pmx", bad.write().unwrap()));
    assert_eq!(result, Err("vertex index 4 out of range".into()));
    assert!(!editor.modified);
    assert_eq!(editor.physics_opens, opens);
    assert_eq!(trace(&editor), poses);
    assert_eq!(editor.doc.pmm.selected_model_slot, 0);
    assert!(editor.doc.save().unwrap() == before);
    editor.apply(load("b.pmx", fixture("morph4.pmx"))).unwrap();
    assert!(editor.modified);
    assert_eq!(editor.doc.pmm.selected_model_slot, 1);
    assert_eq!(editor.physics.scene.models.len(), 2);
}

#[test]
fn models_loaded_from_the_same_name_keep_their_own_rigid_bodies() {
    let mut editor = Editor::empty();
    editor
        .apply(load("same.pmx", fixture("chain8.pmx")))
        .unwrap();
    editor
        .apply(load("same.pmx", fixture("morph4.pmx")))
        .unwrap();
    let bodies = editor.physics.body_poses().unwrap();
    assert_eq!(bodies[0].len(), 8);
    assert_eq!(bodies[1].len(), 1);
    let reopened = Editor::new(editor.doc.clone(), None).unwrap();
    assert_eq!(reopened.physics.body_poses().unwrap(), bodies);
    editor.apply(Command::DeleteModel(1)).unwrap();
    let bodies = editor.physics.body_poses().unwrap();
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0].len(), 8);
}

#[test]
fn swapping_worlds_discards_the_previous_fractional_step() {
    let scene = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/rust/swing600-golden.pmm");
    let mut editor = Editor::open(&scene).unwrap();
    let half = 1.0 / 120.0;
    editor.physics.tick(0.0).unwrap();
    let initial = editor.physics.body_poses().unwrap();
    assert_eq!(initial.iter().flatten().count(), 25);
    editor.physics.tick(half).unwrap();
    assert_eq!(editor.physics.body_poses().unwrap(), initial);
    editor.physics.tick(half).unwrap();
    assert_ne!(editor.physics.body_poses().unwrap(), initial);
    for _ in 0..2 {
        editor.physics.tick(half).unwrap();
        editor.adopt(Editor::open(&scene).unwrap()).unwrap();
        editor.physics.tick(0.0).unwrap();
        editor.physics.tick(half).unwrap();
        assert_eq!(editor.physics.body_poses().unwrap(), initial);
        editor.physics.tick(half).unwrap();
        assert_ne!(editor.physics.body_poses().unwrap(), initial);
    }
}

#[path = "model_load/gpu.rs"]
mod gpu;
