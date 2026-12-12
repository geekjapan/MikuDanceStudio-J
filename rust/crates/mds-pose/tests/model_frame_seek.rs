//! tests/model_frame_seek_test.cpp の 16 構成 × 5 モード × 11 フレーム。
//! ボーン補間カーブを線形にして共通に観測できる状態を記録した。採取手順は docs/RUST_TEST_PARITY.md。
use mds_pose::{keys::seek_model_frame, model};

#[path = "common/seek.rs"]
mod seek;

use seek::{fixture, state};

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
    let mut actual = [seek::OFFSET; 16];
    for (variant, hash) in actual.iter_mut().enumerate() {
        let base = fixture(variant as u8);
        for mode in 0..=4 {
            for frame in seek::FRAMES {
                let mut m = base.clone();
                seek_model_frame(&mut m, frame, mode);
                seek::capture(hash, state(&m));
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
