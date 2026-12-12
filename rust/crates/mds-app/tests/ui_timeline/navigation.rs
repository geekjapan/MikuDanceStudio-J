//! tests/accessory_selection_test.cpp と tests/morph_navigation_test.cpp の行選択と前後移動。
use super::*;
use mds_formats::key_pool::KeyPool;
use mds_formats::pmm::{AccessoryKey, MorphKey};

fn check_jumps(rig: &mut Rig, cases: &[(u32, &str, u32)]) {
    for &(start, command, end) in cases {
        rig.goto(start);
        rig.run(command).unwrap();
        assert_eq!(rig.editor.current_frame(), end, "{command} at {start}");
    }
}

const NEXT: &str = "ctl:532";
const PREV: &str = "ctl:533";
const FIRST: &[(u32, &str, u32)] = &[
    (0, NEXT, 10),
    (10, NEXT, 30),
    (20, NEXT, 30),
    (30, NEXT, 30),
    (31, PREV, 30),
    (30, PREV, 10),
    (20, PREV, 10),
    (10, PREV, 0),
    (0, PREV, 0),
];
const BOTH: &[(u32, &str, u32)] = &[(10, NEXT, 15), (30, PREV, 25)];
const SECOND: &[(u32, &str, u32)] = &[(0, NEXT, 15), (30, PREV, 25)];
const NONE: &[(u32, &str, u32)] = &[(12, NEXT, 12), (12, PREV, 0)];

#[test]
fn morph_jumps_follow_the_selected_targets_in_reverse_display_order() {
    let mut rig = Rig::replay("morphs", 5);
    let model = &mut rig.editor.doc.pmm.models[0];
    let make = |frame, previous, next| MorphKey {
        frame,
        previous,
        next,
        ..Default::default()
    };
    let mut pool =
        KeyPool::new(20_000, vec![MorphKey::default(); model.morph_names.len()]).unwrap();
    let n = pool.heads().len() as u32;
    for (i, a, b) in [(0u32, 10, 30), (1, 15, 25)] {
        let first = n + i * 2;
        pool.heads_mut()[i as usize].next = first;
        pool.insert(first, make(a, i, first + 1)).unwrap();
        pool.insert(first + 1, make(b, first, 0)).unwrap();
    }
    model.morph_keys = pool;
    for (selected, cases) in [
        ([-1, 0, -1, -1], FIRST),
        ([1, 0, -1, -1], BOTH),
        ([1, -1, -1, -1], SECOND),
        ([-1; 4], NONE),
    ] {
        rig.editor.doc.pmm.models[0].selection.selected_morphs = selected;
        check_jumps(&mut rig, cases);
    }
    let mut without_morphs = Rig::replay("bones", 5);
    check_jumps(&mut without_morphs, NONE);
}

#[test]
fn accessory_jumps_reach_slot_254_and_do_not_change_the_shadows() {
    let mut rig = Rig::replay("accessory", 7);
    let mut first = rig.editor.doc.pmm.accessories[0].clone();
    first.slot = 0;
    let mut last = first.clone();
    last.slot = 254;
    last.order = 1;
    let make = |frame, previous, next, shadow| AccessoryKey {
        frame,
        previous,
        next,
        shadow,
        parent_model: -1,
        scale: 1.0,
        ..Default::default()
    };
    for (obj, a, b, shadow) in [(&mut first, 15, 25, 1), (&mut last, 10, 30, 0)] {
        obj.state.shadow = shadow;
        obj.keys = KeyPool::new(10_000, vec![make(0, 0, 1, shadow)]).unwrap();
        obj.keys.insert(1, make(a, 0, 2, shadow)).unwrap();
        obj.keys.insert(2, make(b, 1, 0, shadow)).unwrap();
    }
    rig.editor.doc.pmm.accessories = vec![first, last];
    // 全体トラックの選択ではアクセサリの行だけが外れ、影の有無には触れない。
    let row = rig.row(global(GlobalTrack::Accessory(254)));
    for (index, target) in [
        GlobalTrack::Camera,
        GlobalTrack::Light,
        GlobalTrack::SelfShadow,
        GlobalTrack::Gravity,
    ]
    .into_iter()
    .enumerate()
    {
        timeline::click_name(&mut rig.ctx(), &row, false).unwrap();
        assert_eq!(rig.panel().accessory_rows, [254]);
        assert_eq!(rig.panel().global_rows, [false; 4]);
        let global_row = rig.row(global(target));
        timeline::click_name(&mut rig.ctx(), &global_row, false).unwrap();
        assert!(rig.panel().accessory_rows.is_empty());
        assert_eq!(rig.panel().global_rows, std::array::from_fn(|i| i == index));
    }
    for (rows, cases) in [
        (vec![254], FIRST),
        (vec![0, 254], BOTH),
        (vec![0], SECOND),
        (vec![], NONE),
    ] {
        rig.update(|p| {
            p.global_rows = [false; 4];
            p.accessory_rows = rows;
        });
        check_jumps(&mut rig, cases);
        let objects = &rig.editor.doc.pmm.accessories;
        assert_eq!((objects[0].state.shadow, objects[1].state.shadow), (1, 0));
    }
}
