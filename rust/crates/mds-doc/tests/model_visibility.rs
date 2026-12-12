//! PMM の読込時に限ってモデル表示フラグを「1 のみ有効」にする。
use mds_doc::{Command, Document, ModelFlag};
use mds_formats::key_pool::{KeyPool, DISPLAY_KEY_CAPACITY};
use mds_formats::pmm::Pmm;
use mds_pose::keys::{advance_model_keyframes, init_track_cursors, seek_model_frame};

fn asset(path: &str) -> Option<Vec<u8>> {
    let bytes: &[u8] = match path {
        "chain8.pmx" => include_bytes!("../../../../tests/fixtures/rust/chain8.pmx"),
        "chain8.pmd" => include_bytes!("../../../../tests/fixtures/rust/chain8.pmd"),
        "morph4.pmx" => include_bytes!("../../../../tests/fixtures/rust/morph4.pmx"),
        "rig3.pmd" => include_bytes!("../../../../tests/fixtures/rust/pmm1/rig3.pmd"),
        _ => return None,
    };
    Some(bytes.to_vec())
}
const LAST: u32 = DISPLAY_KEY_CAPACITY - 1;

fn pmm2([initial, head, sparse]: [u8; 3]) -> Vec<u8> {
    let mut project = Pmm::read(include_bytes!(
        "../../../../tests/fixtures/rust/golden2/perspective.pmm"
    ))
    .unwrap();
    let m = &mut project.models[0];
    m.selection.load_complete = initial;
    let mut first = m.display_keys.heads()[0].clone();
    first.visible = head;
    first.next = LAST;
    let mut last = first.clone();
    last.frame = 10;
    last.visible = sparse;
    last.next = 0;
    last.previous = 0;
    m.display_keys = KeyPool::new(DISPLAY_KEY_CAPACITY, vec![first]).unwrap();
    m.display_keys.insert(LAST, last).unwrap();
    project.write().unwrap()
}

fn flags(p: &Pmm) -> [u8; 3] {
    let m = &p.models[0];
    [
        m.selection.load_complete,
        m.display_keys.heads()[0].visible,
        m.display_keys.get(LAST).unwrap().visible,
    ]
}

#[test]
fn version_two_keeps_raw_bytes_but_normalizes_the_document() {
    for byte in 0..=u8::MAX {
        let bytes = pmm2([byte; 3]);
        let raw = Pmm::read(&bytes).unwrap();
        assert_eq!(flags(&raw), [byte; 3]);
        assert_eq!(raw.write().unwrap(), bytes);
        let expected = [u8::from(byte == 1); 3];
        let doc = Document::load(&bytes, asset).unwrap();
        assert_eq!(flags(&doc.pmm), expected);
        assert_eq!(flags(&Pmm::read(&doc.save().unwrap()).unwrap()), expected);
        let mut reopened = Document::startup();
        reopened.load_scene(&bytes, asset).unwrap();
        assert_eq!(flags(&reopened.pmm), expected);
    }
}

#[test]
fn display_track_agrees_with_scene_evaluation_at_and_around_each_key() {
    for input in [[0, 2, 255], [2, 255, 1], [255, 1, 0], [1, 0, 2]] {
        let bytes = pmm2(input);
        let raw = Pmm::read(&bytes).unwrap();
        let mut doc = Document::load(&bytes, asset).unwrap();
        assert_eq!(flags(&doc.pmm), input.map(|v| u8::from(v == 1)));
        for frame in [0, 9, 10, 11, 0] {
            doc.apply(Command::SetFrame(frame)).unwrap();
            let saved = Pmm::read(&doc.save().unwrap()).unwrap();
            let scene = mds_scene::evaluate_scene_frame(&raw, frame).unwrap();
            let expected = u8::from(input[if frame < 10 { 1 } else { 2 }] == 1);
            assert_eq!(scene.models[0].visible, expected);
            assert_eq!(
                [flags(&doc.pmm)[0], flags(&saved)[0]],
                [expected; 2],
                "{input:?} {frame}"
            );
        }
    }
}

#[test]
fn pose_import_handles_the_saved_value_before_any_seek() {
    for input in [[0, 1, 0], [2, 1, 255], [1, 2, 0], [255, 1, 1], [0, 255, 2]] {
        let raw = Pmm::read(&pmm2(input)).unwrap();
        let mut scene =
            mds_pose::Scene::load(&raw, |path| asset(path).ok_or_else(|| path.into())).unwrap();
        let model = &mut scene.models[0];
        assert_eq!(model.visible, u8::from(input[0] == 1));
        seek_model_frame(model, 0, 0);
        assert_eq!(model.visible, u8::from(input[1] == 1));
        init_track_cursors(model, 0.0, 0);
        advance_model_keyframes(model, 11.0 / 30.0, 0);
        assert_eq!(model.visible, u8::from(input[2] == 1));
        assert_eq!(flags(&raw), input);
        // 実行時に設定したキーには、ファイル読込時の判定を繰り返さない。
        model.display_keys.heads_mut()[0].visible = 2;
        seek_model_frame(model, 0, 0);
        assert_eq!(model.visible, 2);
    }
}

#[test]
fn edits_and_saving_use_the_current_runtime_values() {
    let mut doc = Document::load(&pmm2([2, 2, 255]), asset).unwrap();
    let slot = doc.pmm.models[0].slot;
    doc.apply(Command::SelectModel(slot)).unwrap();
    doc.apply(Command::SetFrame(10)).unwrap();
    doc.apply(Command::SetModelFlag {
        flag: ModelFlag::Visible,
        on: true,
    })
    .unwrap();
    doc.apply(Command::RegisterDisplayKey).unwrap();
    assert_eq!(flags(&Pmm::read(&doc.save().unwrap()).unwrap()), [1, 0, 1]);
    let model = &mut doc.pmm.models[0];
    model.selection.load_complete = 2;
    model.display_keys.heads_mut()[0].visible = 255;
    assert_eq!(flags(&Pmm::read(&doc.save().unwrap()).unwrap()), [1, 1, 1]);
}

#[test]
fn version_one_already_loads_only_one_as_visible() {
    let mut data = include_bytes!("../../../../tests/fixtures/rust/pmm1/v1_rig.pmm").to_vec();
    // gen_pmm1.py の model_block。初期状態、先頭とフレーム 12、24 の表示バイト。
    let offsets = [352, 1114, 1137, 1156];
    assert_eq!(offsets.map(|i| data[i]), [1, 1, 0, 1]);
    for (i, v) in offsets.into_iter().zip([255, 2, 1, 255]) {
        data[i] = v;
    }
    let mut doc = Document::load(&data, asset).unwrap();
    assert_eq!(doc.pmm.models[0].selection.load_complete, 0);
    for (frame, expected) in [(0, 0), (11, 0), (12, 1), (23, 1), (24, 0), (25, 0)] {
        doc.apply(Command::SetFrame(frame)).unwrap();
        let saved = Pmm::read(&doc.save().unwrap()).unwrap();
        assert_eq!(saved.models[0].selection.load_complete, expected, "{frame}");
    }
}
