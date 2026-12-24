//! 旧 InitBoneSortOrder と同じ境界で外部親の選択表と逆参照を調べる。
use super::{flag, Bone, Model};
use crate::pose::{set_physics_mode, Others};
use mds_formats::pmx::Pmx;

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

fn chain_with_ik() -> Pmx {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../tests/fixtures/rust/chain8_ik.pmx"
    );
    Pmx::read(&std::fs::read(file).unwrap()).unwrap()
}

/// Only the order of the layers counts, however large their numbers are.
#[test]
fn a_huge_transform_layer_takes_no_time() {
    let posed = |layers: [i32; 2]| {
        let mut pmx = chain_with_ik();
        pmx.bones[4].layer = layers[0];
        pmx.bones[6].layer = layers[1];
        let mut model = Model::from_pmx(0, &pmx).unwrap();
        for bone in &mut model.bones {
            bone.rot_quat = [0.0, 0.0, 0.38268343, 0.9238795];
        }
        for after in [0, 1] {
            set_physics_mode(&mut model, after, &Others::NONE, 0);
        }
        let worlds: Vec<_> = model.bones.iter().map(|b| b.mat_world.0).collect();
        worlds
    };
    for (small, huge) in [
        ([1, 2], [1 << 30, i32::MAX - 1]),
        ([2, 1], [i32::MAX - 1, 7]),
        ([-1, 1], [i32::MIN, 1 << 30]),
    ] {
        assert_eq!(posed(small), posed(huge), "{huge:?}");
    }
}

#[test]
fn a_chain_that_cannot_be_solved_is_refused() {
    let ik = |pmx: &Pmx| {
        pmx.bones
            .iter()
            .position(|b| !b.ik.links.is_empty())
            .unwrap()
    };
    for with_physics in [true, false] {
        let load = |target: i32| {
            let mut pmx = chain_with_ik();
            if !with_physics {
                pmx.rigids.clear();
                pmx.joints = None;
            }
            let ik = ik(&pmx);
            pmx.bones[ik].ik.target = target;
            Model::from_pmx(0, &pmx).and_then(|model| model.check_iks())
        };
        load(chain_with_ik().bones[ik(&chain_with_ik())].ik.target).unwrap();
        let root = chain_with_ik()
            .bones
            .iter()
            .position(|b| b.parent < 0)
            .unwrap();
        for target in [-1, root as i32, 9999] {
            load(target).unwrap_err();
        }
    }
}

/// A link without a parent, or a bone without one that turns with a link. A model that rests on
/// its IK opened in a window all the time, so only [`Model::check_parents`] refuses it.
#[test]
fn a_bone_without_a_parent_does_not_stop_the_ik() {
    let whole = chain_with_ik();
    Model::from_pmx(0, &whole).unwrap().check_parents().unwrap();
    let ik = whole.bones.iter().position(|b| !b.ik.links.is_empty());
    let ik = &whole.bones[ik.unwrap()].ik;
    for link in &ik.links {
        let mut lost = whole.clone();
        lost.bones[link.bone as usize].parent = -1;
        let mut turned = whole.clone();
        let mut bone = whole.bones[0].clone();
        (bone.parent, bone.flags) = (-1, bone.flags | flag::ROT_INHERIT);
        (bone.inherit_parent, bone.inherit_ratio) = (link.bone, 0.5);
        turned.bones.push(bone);
        for mut pmx in [lost, turned] {
            for with_physics in [true, false] {
                if !with_physics {
                    pmx.rigids.clear();
                    pmx.joints = None;
                }
                let mut model = Model::from_pmx(0, &pmx).unwrap();
                set_physics_mode(&mut model, 0, &Others::NONE, 0);
                let worlds = model.bones.iter().flat_map(|b| b.mat_world.0);
                assert!(worlds.into_iter().all(f32::is_finite));
                model.check_iks().unwrap();
                model.check_parents().unwrap_err();
            }
        }
    }
}
