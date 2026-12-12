//! 表示キーをまたいだとき、選択していないモデルを含めて表示状態を PMM に戻す。
use mds_doc::{Command, Document};
use mds_formats::pmm::Pmm;

#[test]
fn frame_change_updates_and_saves_every_models_display_flag() {
    let mut doc = Document::startup();
    for name in ["first.pmd", "second.pmd"] {
        doc.apply(Command::LoadModel {
            path: name.into(),
            data: include_bytes!("../../../../tests/fixtures/rust/chain8.pmd").to_vec(),
        })
        .unwrap();
    }
    for (i, model) in doc.pmm.models.iter_mut().enumerate() {
        let keys = &mut model.display_keys;
        let first = &mut keys.heads_mut()[0];
        first.visible = 1 - i as u8;
        first.next = 1;
        let mut middle = first.clone();
        middle.frame = 10;
        middle.visible = i as u8;
        middle.next = 2;
        let mut last = middle.clone();
        last.frame = 30;
        last.previous = 1;
        last.next = 0;
        last.visible = 1 - i as u8;
        keys.insert(1, middle).unwrap();
        keys.insert(2, last).unwrap();
    }
    for frame in [10, 11, 29, 30, 31, 50, 7, 0, 19, 1] {
        doc.apply(Command::SetFrame(frame)).unwrap();
        let saved = Pmm::read(&doc.save().unwrap()).unwrap();
        let visible = u8::from(!(10..30).contains(&frame));
        for project in [&doc.pmm, &saved] {
            assert_eq!(
                [
                    project.models[0].selection.load_complete,
                    project.models[1].selection.load_complete
                ],
                [visible, 1 - visible],
                "フレーム {frame}"
            );
        }
    }
}

#[test]
fn outside_parent_slots_keep_full_width_through_pmd_and_pmm() {
    let mut model =
        mds_formats::pmd::Pmd::read(include_bytes!("../../../../tests/fixtures/rust/chain8.pmd"))
            .unwrap();
    model.bones.resize(257, model.bones[0].clone());
    model.ik_chains.clear();
    model.extension = None;
    for (i, b) in model.bones.iter_mut().enumerate() {
        b.kind = 1 + (i % 2) as u8;
        b.parent = -1;
        b.tail = 0;
        b.ik_parent = 0;
    }

    let mut doc = Document::startup();
    doc.apply(Command::LoadModel {
        path: "wide.pmd".into(),
        data: model.write().unwrap(),
    })
    .unwrap();
    let saved = Pmm::read(&doc.save().unwrap()).unwrap();
    let m = &saved.models[0];
    assert_eq!(m.selector_bones, (-1..=256).collect::<Vec<_>>());
    assert_eq!(m.selector_pose, vec![[0, 0, -1, 0]; 258]);
    assert_eq!(m.display_keys.heads()[0].selectors, vec![[-1, 0]; 258]);
}
