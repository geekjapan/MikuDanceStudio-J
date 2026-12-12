//! 旧版の実際の曲線、通知直前の姿勢、剛体フラグ、再生カーソルを照合する。
//! 採取元と比較範囲は docs/RUST_MODEL_SEEK.md を参照。
use super::{
    advance_model_keyframes, init_track_cursors, seek_model_frame, Bone, BoneKey, Model, Rigid,
};
use crate::model::{self, Cursors};
use std::cell::RefCell;

#[path = "seek.rs"]
mod seek;

thread_local! {
    static EVENTS: RefCell<Option<Vec<u32>>> = const { RefCell::new(None) };
}

pub(super) fn notify(bone: &Bone, index: usize, mode: u8) {
    EVENTS.with_borrow_mut(|events| {
        let Some(words) = events else { return };
        words.extend([u32::from(b'N'), index as u32, u32::from(mode)]);
        seek::bone_words(words, bone);
    });
}

pub(super) fn ease(key: &BoneKey, channel: usize, t: f32) {
    EVENTS.with_borrow_mut(|events| {
        let Some(words) = events else { return };
        words.extend([
            u32::from(b'E'),
            channel as u32,
            u32::from(key.interpolation[0]),
            t.to_bits(),
        ]);
    });
}

fn nonlinear(variant: u8) -> Model {
    let mut m = seek::fixture(variant);
    for i in 0..9 {
        let k = m.bone_keys.get_mut(i).unwrap();
        // x1 でキーを区別。Y は線形、Z の y1 は符号付きの -11。
        k.interpolation = [
            i as u8, 30, 20, 67, 82, 30, 245, 9, 59, 105, 112, 124, 113, 105, 14, 79,
        ];
    }
    m.display_cursor = 1;
    if !m.morphs.is_empty() {
        m.morph_cursors = Cursors {
            index: vec![2, 5],
            active: vec![true, false],
        };
    }
    m.bone_cursors = Cursors {
        index: vec![6, 4, 2],
        active: vec![false, true, true],
    };
    // ボーン0を共有する物理モード1と2、固定、剛体を生成しない形状を含める。
    m.rigids = [0, 0, 1, 2, 0, 1]
        .into_iter()
        .enumerate()
        .map(|(i, bone)| Rigid {
            bone,
            group: 0,
            mask: 0,
            shape: if i == 5 { 3 } else { 0 },
            size: [0.1; 3],
            position: [0.0; 3],
            rotation: [0.0; 3],
            mass: if i == 4 { 0.0 } else { 1.0 },
            linear_damping: 0.0,
            angular_damping: 0.0,
            restitution: 0.0,
            friction: 0.0,
            mode: [1, 2, 1, 1, 0, 1][i],
            kinematic_flag: u8::from(i == 1),
            static_flag: u8::from(i == 4),
            start_origin: [0.0; 3],
            start_rotation: [0.0, 0.0, 0.0, 1.0],
            inv_transform: mds_math::Mat4::IDENTITY,
            kinematic: i == 4,
        })
        .collect();
    m
}

fn state(m: &Model) -> Vec<u32> {
    let mut words = seek::state(m);
    words.extend([
        u32::from(m.visible),
        m.display_cursor,
        u32::from(m.display_active),
    ]);
    for c in [&m.morph_cursors, &m.bone_cursors] {
        for i in 0..c.index.len() {
            words.extend([c.index[i], u32::from(c.active[i])]);
        }
    }
    for r in &m.rigids {
        words.extend([u32::from(r.mode), u32::from(r.kinematic)]);
    }
    words
}

enum Step {
    Init(f32),
    Advance(f32),
    Seek(u32),
}

const PLAYBACK: [Step; 24] = {
    use Step::*;
    [
        Init(0.0),
        Advance(0.0),
        Advance(1.0),
        Advance(7.375),
        Advance(9.99975),
        Advance(10.0),
        Advance(11.0),
        Advance(19.0),
        Advance(29.0),
        Advance(30.0),
        Advance(31.0),
        Advance(50.0),
        Seek(7),
        Init(7.0),
        Advance(7.0),
        Advance(10.0),
        Advance(19.0),
        Advance(30.0),
        Seek(0),
        Init(10.0),
        Advance(10.0),
        Advance(30.0),
        Init(50.0),
        Seek(0),
    ]
};

fn check_step(m: &mut Model, mode: i32, step: &Step, hashes: &mut [u64; 2]) {
    EVENTS.set(Some(Vec::new()));
    match *step {
        Step::Init(f) => init_track_cursors(m, f / 30.0, mode),
        Step::Advance(f) => advance_model_keyframes(m, f / 30.0, mode),
        Step::Seek(f) => seek_model_frame(m, f, mode),
    }
    let events = EVENTS.take().unwrap();
    seek::capture(&mut hashes[0], state(m));
    // 呼び出しのないステップも、順序の境界がわかるよう語数を先に記録する。
    seek::capture(&mut hashes[1], [events.len() as u32]);
    seek::capture(&mut hashes[1], events);
}

// 各行は旧 x64 の構成 0..15。操作直後の状態、操作中の通知と補間要求の順。
#[test]
fn nonlinear_seek_preserves_cursors_and_notifies_in_order() {
    let expected = [
        [0x884b_aa8c_7e70_6df4, 0xcf2b_aca2_90b3_c7b6],
        [0xcc97_6370_9252_d394, 0x3383_56e7_f160_78d5],
        [0x49b8_7266_c9f4_eef0, 0xa9f7_49b8_6767_82a5],
        [0xf3b6_c444_3640_727b, 0x1a9b_4f3b_63f9_7a49],
        [0x45b6_4f08_d3e7_6ccc, 0x39ab_3ac5_6cbb_e919],
        [0x193a_1885_ef4d_0f1f, 0xc033_6bde_75ee_a849],
        [0xc827_469a_0026_2f3b, 0x755e_e411_cef3_35da],
        [0x0b28_b77f_6379_5d1f, 0xa328_5c63_fc70_c949],
        [0x0355_5fdb_0d62_5e1d, 0xde2b_de4e_2353_68a9],
        [0x282b_17e7_e9c2_7fb6, 0x7971_7208_528f_d709],
        [0x50f5_e571_97af_a09d, 0xde2b_de4e_2353_68a9],
        [0x9536_c925_4a31_6d0d, 0x7971_7208_528f_d709],
        [0x70c6_0a65_ccb9_6201, 0xead7_dd3c_6d3c_461d],
        [0x6a4d_c111_1873_855e, 0x5101_9068_3eb4_204d],
        [0x3af4_8d26_e9cd_bb57, 0xead7_dd3c_6d3c_461d],
        [0x2d6a_1772_a751_c871, 0x5101_9068_3eb4_204d],
    ];
    for (variant, reference) in expected.into_iter().enumerate() {
        let mut hashes = [seek::OFFSET; 2];
        let base = nonlinear(variant as u8);
        for mode in 0..=4 {
            for frame in seek::FRAMES {
                check_step(&mut base.clone(), mode, &Step::Seek(frame), &mut hashes);
            }
        }
        assert_eq!(hashes, reference, "シーク構成 {variant}");
    }
}

#[test]
fn playback_reinitializes_cursors_and_switches_physics() {
    let expected = [
        [0xbe8f_590d_1db7_1c6b, 0x4bf7_980e_3afd_db22],
        [0x0fca_e86f_6af0_2ccf, 0x1486_4905_95b1_dbf1],
        [0x0dae_f2e7_7f12_e002, 0x7cbe_1104_b672_aadc],
        [0xf633_4027_e95a_2ecf, 0xd2e9_df18_9b63_ad21],
        [0xb573_3081_b7d5_f4bf, 0x64e4_7461_f897_2f3d],
        [0x5b31_be06_935b_4712, 0x409c_31dd_e4d0_bcc9],
        [0xc923_00d9_db34_02ee, 0xe206_07f4_8f05_371f],
        [0xdd62_2854_c1db_5512, 0x9975_c961_a07d_92c9],
        [0x4049_cbe5_4a16_311b, 0x6810_4829_bce8_1eeb],
        [0x3e55_479d_4130_1ad4, 0x6f02_e856_c659_a417],
        [0x03a5_e3f6_36b5_429b, 0x6810_4829_bce8_1eeb],
        [0x2aca_609e_e4c4_98e4, 0x6f02_e856_c659_a417],
        [0x2dbf_2108_0ae4_dd7a, 0x1117_70aa_b087_8b7a],
        [0x2c63_2eff_9dda_e80d, 0x33ab_dac7_935b_6c76],
        [0x4109_52ec_d23b_2bc0, 0x1117_70aa_b087_8b7a],
        [0x6206_bed7_cce9_e18a, 0x33ab_dac7_935b_6c76],
    ];
    for (variant, reference) in expected.into_iter().enumerate() {
        let mut hashes = [seek::OFFSET; 2];
        let mut base = nonlinear(variant as u8);
        // ボーン1の Y が変わらない区間では、その軸の補間を省く。
        for k in [1, 4, 7] {
            base.bone_keys.get_mut(k).unwrap().position[1] = 0.0;
        }
        for mode in 0..=4 {
            let mut m = base.clone();
            for step in &PLAYBACK {
                check_step(&mut m, mode, step, &mut hashes);
            }
        }
        assert_eq!(hashes, reference, "再生構成 {variant}");
    }
}

#[test]
fn seek_from_the_end_switches_rigids_without_restarting_playback() {
    let mut m = nonlinear(0);
    let parked = |m: &Model| {
        assert_eq!((m.display_cursor, m.display_active), (2, false));
        assert_eq!(m.morph_cursors.index, [4, 5]);
        assert_eq!(m.morph_cursors.active, [false; 2]);
        assert_eq!(m.bone_cursors.index, [6, 7, 8]);
        assert_eq!(m.bone_cursors.active, [false; 3]);
    };
    init_track_cursors(&mut m, 50.0 / 30.0, 3);
    parked(&m);
    seek_model_frame(&mut m, 7, 3);
    parked(&m);
    assert!(m.rigids[..4].iter().all(|r| r.mode == 0 && r.kinematic));

    init_track_cursors(&mut m, 7.0 / 30.0, 3);
    assert_eq!((m.display_cursor, m.display_active), (1, true));
    assert_eq!(m.morph_cursors.index, [2, 3]);
    assert_eq!(m.bone_cursors.index, [3, 4, 5]);
    advance_model_keyframes(&mut m, 10.0 / 30.0, 3);
    assert_eq!(m.visible, 0);
    advance_model_keyframes(&mut m, 1.0, 3);
    assert_eq!(m.visible, 1);
    assert_eq!((m.rigids[0].mode, m.rigids[1].mode), (1, 2));
    assert!(m.rigids[..4].iter().all(|r| !r.kinematic));
}
