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

fn empty_model(pmx: bool) -> Vec<u8> {
    if pmx {
        // PMX 2.0、UTF-16、全インデックス幅 1。文字列 4 件と各配列の長さを 0 にする。
        let mut bytes = b"PMX ".to_vec();
        bytes.extend(2.0f32.to_le_bytes());
        bytes.extend([8, 0, 0, 1, 1, 1, 1, 1, 1]);
        bytes.resize(bytes.len() + (4 + 9) * 4, 0);
        bytes
    } else {
        // PMD 1.0、モデル名・コメント・各配列は空。ボーン表示枠の後で終了。
        let mut bytes = b"Pmd".to_vec();
        bytes.extend(1.0f32.to_le_bytes());
        bytes.resize(bytes.len() + 20 + 256 + 3 * 4 + 3 * 2 + 2 + 4, 0);
        bytes
    }
}

#[test]
fn models_without_bones_survive_a_project_round_trip() {
    for (path, pmx) in [("empty.pmd", false), ("empty.pmx", true)] {
        let data = empty_model(pmx);
        let mut editor = Editor::empty();
        editor.apply(load(path, data.clone())).unwrap();
        let bytes = editor.doc.save().unwrap();
        let doc = mds_doc::Document::load(&bytes, |_| Some(data.clone())).unwrap();
        let mut opened = Editor::new(doc, None).unwrap();
        opened.seek(10).unwrap();
        let model = &opened.doc.pmm.models[0];
        assert!(model.bone_pose.is_empty());
        assert!(model.bone_keys.heads().is_empty());
        assert_eq!(model.selection.selected_bone, 0);
        assert_eq!(model.name.text, if pmx { "Null_00" } else { "" });
        assert_eq!(model.name_en.text, if pmx { "Null_01" } else { "" });
        assert!(opened.physics.scene.models[0].bones.is_empty());
    }
}

#[test]
fn model_header_selects_the_format_even_after_renaming() {
    for (name, renamed) in [("chain8.pmd", "file.pmx"), ("chain8.pmx", "file.pmd")] {
        let mut editor = Editor::empty();
        let data = fixture(name);
        editor.apply(load(renamed, data.clone())).unwrap();
        let bytes = editor.doc.save().unwrap();
        let doc = mds_doc::Document::load(&bytes, |_| Some(data.clone())).unwrap();
        assert_eq!(doc.pmm.models[0].path.text, renamed);
        assert_eq!(doc.pmm.models[0].bone_pose.len(), 8);
    }
}

#[test]
fn inconsistent_vertex_weights_preserve_models_across_a_project_round_trip() {
    let mut source = Pmx::read(&fixture("chain8.pmx")).unwrap();
    source.bones[0].flags = 0;
    source.bones[0].parent = -1;
    let cases = [
        (0, 0, [0, 0, 0, 0], [0.0; 4]),
        (0, 0, [1, 0, 0, 0], [0.0; 4]),
        (1, 0, [1, 0, 0, 0], [0.0; 4]),
        (1, 0, [-2, 0, 0, 0], [0.0; 4]),
        (1, 1, [0, 1, 0, 0], [1.0, 0.0, 0.0, 0.0]),
        (1, 2, [0, 1, 1, 1], [1.0, 0.0, 0.0, 0.0]),
        (1, 3, [0, 1, 0, 0], [1.0, 0.0, 0.0, 0.0]),
        (1, 1, [1, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]),
        (1, 0, [0, 0, 0, 0], [0.0; 4]),
        (0, 0, [-1, 0, 0, 0], [0.0; 4]),
    ];
    for (bone_count, weight_kind, bones, weights) in cases {
        let mut model = Pmx::read(&empty_model(true)).unwrap();
        model.bones.extend_from_slice(&source.bones[..bone_count]);
        model.vertices.push(mds_formats::pmx::Vertex {
            bones,
            weights,
            weight_kind,
            ..Default::default()
        });
        let data = model.write().unwrap();
        let path = "model.pmx";
        let mut editor = Editor::empty();
        editor.apply(load(path, data.clone())).unwrap();
        let saved = editor.doc.save().unwrap();
        let doc = mds_doc::Document::load(&saved, |_| Some(data.clone())).unwrap();
        let mut reopened = Editor::new(doc, None).unwrap();
        assert!(
            reopened.doc.save().unwrap() == saved,
            "{bone_count} bones, weight kind {weight_kind}, indices {bones:?}"
        );
        reopened.seek(10).unwrap();
        assert_eq!(reopened.doc.pmm.models.len(), 1);
        assert_eq!(reopened.doc.pmm.models[0].path.text, path);
        assert_eq!(reopened.physics.scene.models[0].bones.len(), bone_count);
        assert_eq!(Pmx::read(&data).unwrap().vertices[0].bones, bones);
    }
}

#[test]
fn an_invalid_pmx_bone_parent_leaves_the_live_project_intact() {
    let mut editor = Editor::empty();
    editor
        .apply(load("live.pmx", fixture("chain8.pmx")))
        .unwrap();
    editor.modified = false;
    let before = editor.doc.save().unwrap();
    let poses = trace(&editor);
    let opens = editor.physics_opens;
    let mut source = Pmx::read(&fixture("chain8.pmx")).unwrap();
    source.bones[0].flags = 0;
    source.bones[0].parent = 1;
    let mut invalid = Pmx::read(&empty_model(true)).unwrap();
    invalid.bones.push(source.bones.remove(0));
    assert!(editor
        .apply(load("bad-parent.pmx", invalid.write().unwrap()))
        .is_err());
    assert!(!editor.modified);
    assert_eq!(editor.physics_opens, opens);
    assert_eq!(trace(&editor), poses);
    assert_eq!(editor.doc.save().unwrap(), before);
}

#[test]
fn unsupported_pmx_headers_leave_the_live_model_untouched() {
    let mut editor = Editor::empty();
    editor
        .apply(load("live.pmd", fixture("chain8.pmd")))
        .unwrap();
    let before = editor.doc.save().unwrap();
    let mut utf8 = empty_model(true);
    utf8[9] = 1;
    let mut newer = utf8.clone();
    newer[4..8].copy_from_slice(&2.1f32.to_le_bytes());
    for (data, reason) in [(utf8, "UTF16"), (newer, "2.0")] {
        let error = editor.apply(load("new.pmx", data)).unwrap_err();
        assert!(error.contains(reason), "{error}");
        assert_eq!(editor.doc.save().unwrap(), before);
    }
}
