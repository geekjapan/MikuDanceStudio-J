//! tests/dialog_order_arrays_test.cpp、option_dialog_test.cpp、bone_binding_test.cpp、
//! timeline_selection_test.cpp で使った末尾スロットと欠番。
use mds_doc::{Command, Document};
use mds_formats::key_pool::KeyPool;
use mds_formats::pmm::{AccessoryKey, CameraKey};
use std::path::PathBuf;

fn scene() -> Document {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let bytes = std::fs::read(root.join("swing600.pmm")).unwrap();
    Document::load(&bytes, |name| std::fs::read(root.join(name)).ok()).unwrap()
}

fn accessory(d: &mut Document) {
    d.apply(Command::LoadAccessory {
        path: "C:\\acc\\cube.x".into(),
        data: include_bytes!("../../../../tests/fixtures/rust/accessory/cube.x").to_vec(),
    })
    .unwrap();
}

#[test]
fn draw_calculation_and_accessory_orders_use_independent_slot_numbers() {
    let mut d = scene();
    d.pmm.models[3].slot = 99;
    d.apply(Command::SetModelDrawOrder(vec![99, 2, 1, 0]))
        .unwrap();
    d.apply(Command::SetModelCalcOrder(vec![0, 2, 1, 99]))
        .unwrap();
    accessory(&mut d);
    accessory(&mut d);
    d.pmm.accessories[0].slot = 254;
    d.pmm.accessories[1].slot = 7;
    for (slot, name) in [(7, "first row"), (254, "second row")] {
        d.apply(Command::RenameAccessory {
            slot,
            name: name.into(),
        })
        .unwrap();
    }
    assert_eq!(d.pmm.accessories[0].slot, 254);
    d.apply(Command::SetAccessoryOrder(vec![7, 254])).unwrap();
    assert_eq!(d.pmm.selected_accessory_slot, 7);
    let a = &d.pmm.accessories;
    assert_eq!(
        (a[0].slot, a[0].order, a[0].name.text.as_str()),
        (7, 0, "first row")
    );
    assert_eq!(
        (a[1].slot, a[1].order, a[1].name.text.as_str()),
        (254, 1, "second row")
    );
    let orders: Vec<_> = d
        .pmm
        .models
        .iter()
        .map(|m| (m.slot, m.selection.combo_index, m.display_order))
        .collect();
    assert_eq!(orders, [(0, 4, 0), (1, 3, 2), (2, 2, 1), (99, 1, 3)]);
}

#[test]
fn removing_an_outside_parent_preserves_windows_ground_and_other_models() {
    let mut d = scene();
    let m = &mut d.pmm.models[0];
    assert_eq!(m.selector_bones, [-1, 0, 1, 8]);
    m.selector_pose = vec![[0, 0, -1, 0], [9, 300, 1, 63], [0, 0, -2, 0], [1, 22, 2, 5]];
    m.display_keys.heads_mut()[0].selectors = vec![[-1, 0], [1, 63], [-2, 0], [2, 5]];
    d.apply(Command::DeleteModel(1)).unwrap();
    let m = &d.pmm.models[0];
    assert_eq!(
        m.selector_pose,
        [[0, 0, -1, 0], [9, 300, -1, 0], [0, 0, -2, 0], [1, 22, 2, 5]]
    );
    assert_eq!(
        m.display_keys.heads()[0].selectors,
        [[-1, 0], [-1, 0], [-2, 0], [2, 5]]
    );
}

#[test]
fn clearing_full_tracks_reaches_the_last_accessory_after_unused_slots() {
    let mut d = Document::startup();
    accessory(&mut d);
    d.pmm.accessories[0].slot = 254;
    d.pmm.selected_accessory_slot = 254;
    let camera = |frame: u32| CameraKey {
        frame,
        selected: 0x80,
        perspective: 7,
        previous: frame.saturating_sub(1),
        next: if frame == 9999 { 0 } else { frame + 1 },
        ..Default::default()
    };
    let acc = |frame: u32| AccessoryKey {
        frame,
        selected: 0xff,
        shadow: 2,
        parent_bone: 19,
        previous: frame.saturating_sub(1),
        next: if frame == 9999 { 0 } else { frame + 1 },
        ..Default::default()
    };
    let a = &mut d.pmm.accessories[0];
    a.keys = KeyPool::new(10_000, vec![acc(0)]).unwrap();
    d.pmm.camera = KeyPool::new(10_000, vec![camera(0)]).unwrap();
    for i in 1..10_000 {
        d.pmm.camera.insert(i, camera(i)).unwrap();
        a.keys.insert(i, acc(i)).unwrap();
    }
    d.pmm.light.heads_mut()[0].selected = 0xff;
    d.pmm.self_shadow.heads_mut()[0].selected = 2;
    d.pmm.gravity.heads_mut()[0].selected = 1;
    d.apply(Command::ClearKeySelection).unwrap();
    for i in 0..10_000 {
        let c = d.pmm.camera.get(i).unwrap();
        let a = d.pmm.accessories[0].keys.get(i).unwrap();
        assert_eq!((c.selected, c.frame, c.perspective), (0, i, 7));
        assert_eq!(
            (a.selected, a.frame, a.shadow, a.parent_bone),
            (0, i, 2, 19)
        );
    }
    assert_eq!(d.pmm.light.heads()[0].selected, 0);
    assert_eq!(d.pmm.self_shadow.heads()[0].selected, 0);
    assert_eq!(d.pmm.gravity.heads()[0].selected, 0);
    d.pmm.camera.validate_tracks().unwrap();
    d.pmm.accessories[0].keys.validate_tracks().unwrap();
}
