//! tests/model_frame_seek_test.cpp の 16 構成 × 5 モード × 11 フレーム。
//! ボーン補間カーブを線形にして共通に観測できる状態を記録した。採取手順は docs/RUST_TEST_PARITY.md。
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmd::Pmd;
use mds_formats::pmm::{BoneKey, DisplayKey, MorphKey};
use mds_pose::keys::seek_model_frame;
use mds_pose::model::{IkChain, Model, Morph, Selector};

fn tracks<K: Key>(n: u32, make: impl Fn(u32, u32, u32, u32, u32) -> K) -> KeyPool<K> {
    let mut pool = KeyPool::new(3 * n, (0..n).map(|i| make(i, 0, 0, i, i + n)).collect()).unwrap();
    for i in 0..n {
        pool.insert(i + n, make(i, 1, 10, i, i + 2 * n)).unwrap();
        pool.insert(i + 2 * n, make(i, 2, 30, i + n, 0)).unwrap();
    }
    pool
}

fn fixture(variant: u8) -> Model {
    let pmd = Pmd::read(include_bytes!("../../../../tests/fixtures/rust/chain8.pmd")).unwrap();
    let mut m = Model::from_pmd(0, &pmd).unwrap();
    m.bones.truncate(3);
    m.rigids.clear();
    m.morphs = vec![
        Morph {
            kind: 0,
            value: 0.0,
            bone_entries: vec![],
            group_entries: vec![],
        };
        if variant == 15 { 0 } else { 2 }
    ];
    m.iks = vec![
        IkChain {
            bone_index: 0,
            target_bone: 0,
            links: vec![],
            iterations: 0,
            enabled: 0,
            max_angle: 0.0,
        };
        2
    ];
    m.selectors = vec![
        Selector {
            bone_index: 0,
            window_start: 0,
            window_end: 0,
            linked_model: 0,
            linked_bone: 0,
        };
        2
    ];
    for (b, bone) in m.bones.iter_mut().enumerate() {
        bone.kind = match b {
            2 if variant & 1 != 0 => 7,
            2 => 255,
            _ if variant & 2 != 0 => 8,
            _ => 0,
        };
        bone.slot_index = if variant & 4 != 0 { -1 } else { (b % 2) as i32 };
        bone.has_rigid_body = u8::from(variant & 8 == 0);
        bone.physics_disabled = variant % 2;
        bone.rigid_idx = if variant.is_multiple_of(3) { 40 } else { 3 };
        bone.ik_backup = std::array::from_fn(|c| (c + 1) as f32 * 0.125);
        bone.rot_quat = [0.0; 4];
    }
    m.display_keys = tracks(1, |_, k, frame, previous, next| DisplayKey {
        frame,
        previous,
        next,
        visible: u8::from(k != 1),
        ik_enabled: [[1, 0], [0, 1], [1, 1]][k as usize].to_vec(),
        selectors: vec![
            if k == 0 || variant & 1 != 0 {
                [-1, -1]
            } else {
                [2, 5]
            },
            if k == 2 { [3, 9] } else { [-1, -1] },
        ],
        ..Default::default()
    });
    m.bone_keys = tracks(3, |_, k, frame, previous, next| {
        let mut w = if k == 1 { 0.8 } else { 1.0 };
        if variant & 2 != 0 {
            w = -w;
        }
        if variant == 14 {
            w = 1.00001;
        }
        BoneKey {
            frame,
            previous,
            next,
            position: std::array::from_fn(|c| (c as f32 - 1.125) * (k as f32 + 0.625)),
            rotation: [0.0, if k == 1 { 0.6 } else { 0.0 }, 0.0, w],
            physics_disabled: (k as u8 + variant) % 2,
            ..Default::default()
        }
    });
    m.morph_keys = tracks(2, |i, k, frame, previous, next| MorphKey {
        frame,
        previous,
        next,
        value: (k as f32 - 0.3125) * (i as f32 + 0.1),
        ..Default::default()
    });
    m
}

fn state(m: &Model) -> Vec<u32> {
    let mut words = Vec::new();
    for b in &m.bones {
        words.extend(b.trans.map(f32::to_bits));
        words.extend(b.rot_quat.map(f32::to_bits));
        words.extend(b.ik_working_pos.map(f32::to_bits));
        words.extend(b.ik_working_quat.map(f32::to_bits));
        words.extend([b.rigid_idx as u32, u32::from(b.physics_disabled)]);
    }
    words.extend(m.morphs.iter().map(|v| v.value.to_bits()));
    for s in &m.selectors {
        words.extend([
            s.window_start,
            s.window_end,
            s.linked_model as u32,
            s.linked_bone as u32,
        ]);
    }
    words.extend(m.iks.iter().map(|ik| u32::from(ik.enabled)));
    words
}

#[test]
fn each_seek_restores_pose_physics_ik_and_outside_parents() {
    let expected = [
        0x2c07_2877_161b_4b73,
        0xf61c_85c7_f405_5739,
        0x52db_f940_4c6b_a7fa,
        0xfc07_9aa0_7a89_6e3a,
        0xa5a1_fb96_0165_d373,
        0x4022_b514_0fdc_9e5a,
        0xc7fd_8d20_9d87_11f0,
        0x9fbc_1b3d_37c2_0d5a,
        0xd3d1_d67a_7f50_9819,
        0x78c4_d57f_e6a9_3814,
        0x8303_50ae_c5ce_3399,
        0xa246_3c6e_e60e_ffb7,
        0x4c33_2e62_84cf_7c03,
        0x2087_d3db_e5fe_0b7e,
        0x7c59_f7a1_9d94_7fcd,
        0x1cff_0206_2f2b_c967,
    ];
    let mut actual = [0xcbf2_9ce4_8422_2325u64; 16];
    for (variant, hash) in actual.iter_mut().enumerate() {
        let base = fixture(variant as u8);
        for mode in 0..=4 {
            for frame in [u32::MAX, 0, 1, 7, 10, 11, 19, 29, 30, 31, 50] {
                let mut m = base.clone();
                seek_model_frame(&mut m, frame, mode);
                let words = state(&m);
                for byte in words.into_iter().flat_map(u32::to_le_bytes) {
                    *hash = (*hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                }
            }
        }
    }
    assert_eq!(actual, expected);
}

#[test]
fn position_rounds_after_the_multiply_before_the_add() {
    // 旧試験の曲線代用関数は 4/10 × 0.75。線形の 3/10 でも同じ f32 を得る。
    let mut model = fixture(12);
    for (left, right, expected) in [
        (0.1, 0.2, 0x3e05_1eb8),
        (-0.1, 0.2, 0xbc23_d708),
        (1.1, -2.3, 0x3da3_d700),
        (100_000.0, -100_000.0, 0x471c_3fff),
        (-0.0, 0.0, 0x8000_0000),
    ] {
        model.bone_keys.heads_mut()[0].position = [left; 3];
        model.bone_keys.get_mut(3).unwrap().position = [right; 3];
        seek_model_frame(&mut model, 3, 0);
        assert_eq!(model.bones[0].trans.map(f32::to_bits), [expected; 3]);
    }
}
