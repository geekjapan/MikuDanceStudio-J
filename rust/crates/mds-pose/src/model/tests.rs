//! 旧 InitBoneSortOrder と同じ境界で外部親の選択表と逆参照を調べる。
use super::{Bone, Model};

fn rebuild(model: &mut Model, kinds: &[u8], selected: &[usize]) {
    model.bones = kinds
        .iter()
        .map(|&kind| Bone {
            kind,
            ..Bone::new([0; 20], -1, [0.0; 3])
        })
        .collect();
    model.init_selectors();

    assert_eq!(model.selectors.len(), selected.len() + 1, "{kinds:?}");
    assert_eq!(model.selectors[0].bone_index, -1);
    for s in &model.selectors {
        assert_eq!((s.window_start, s.window_end), (0, 0));
        assert_eq!((s.linked_model, s.linked_bone), (-1, 0));
    }
    let mut slots = vec![-1; kinds.len()];
    for (i, &bone) in selected.iter().enumerate() {
        assert_eq!(model.selectors[i + 1].bone_index, bone as i32);
        slots[bone] = (i + 1) as i32;
    }
    let actual: Vec<_> = model.bones.iter().map(|b| b.slot_index).collect();
    assert_eq!(actual, slots, "{kinds:?}");

    // 次回の再構築では古い外部親も適用区間も残らない。
    model.selectors[0].linked_model = 99;
    model.selectors[0].window_start = 500;
}

#[test]
fn rebuilding_outside_parents_keeps_the_root_and_source_order() {
    let mut model = Model::empty(0, false, Vec::new());
    rebuild(&mut model, &[], &[]);
    rebuild(&mut model, &[1, 0, 2, 1, 0], &[0, 2, 3]);
    rebuild(&mut model, &[], &[]);

    for kind in 0..=u8::MAX {
        let slots: &[usize] = match kind {
            1 | 2 => &[0],
            _ => &[],
        };
        rebuild(&mut model, &[kind], slots);
    }
    // 0 と 3 の間にある Move と IK は、種別でソートせず元の順に並ぶ。
    for a in 0..=3 {
        for b in 0..=3 {
            for c in 0..=3 {
                let kinds = [a, b, c];
                let indices: Vec<_> = (0..3).filter(|&i| matches!(kinds[i], 1 | 2)).collect();
                rebuild(&mut model, &kinds, &indices);
            }
        }
    }
    let mut kinds: Vec<_> = [1, 2].into_iter().cycle().take(257).collect();
    rebuild(&mut model, &kinds, &(0..257).collect::<Vec<_>>());
    kinds.fill(0);
    kinds[256] = 2;
    rebuild(&mut model, &kinds, &[256]);
    rebuild(&mut model, &[], &[]);
}
