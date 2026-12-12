use super::model::{IkChain, Model, Morph, Selector};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmd::Pmd;
use mds_formats::pmm::{BoneKey, DisplayKey, MorphKey};

fn tracks<K: Key>(n: u32, make: impl Fn(u32, u32, u32, u32, u32) -> K) -> KeyPool<K> {
    let mut pool = KeyPool::new(3 * n, (0..n).map(|i| make(i, 0, 0, i, i + n)).collect()).unwrap();
    for i in 0..n {
        pool.insert(i + n, make(i, 1, 10, i, i + 2 * n)).unwrap();
        pool.insert(i + 2 * n, make(i, 2, 30, i + n, 0)).unwrap();
    }
    pool
}

pub(super) fn fixture(variant: u8) -> Model {
    let pmd = Pmd::read(include_bytes!(
        "../../../../../tests/fixtures/rust/chain8.pmd"
    ))
    .unwrap();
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

pub(super) fn bone_words(words: &mut Vec<u32>, b: &super::model::Bone) {
    words.extend(b.trans.map(f32::to_bits));
    words.extend(b.rot_quat.map(f32::to_bits));
    words.extend(b.ik_working_pos.map(f32::to_bits));
    words.extend(b.ik_working_quat.map(f32::to_bits));
    words.extend([b.rigid_idx as u32, u32::from(b.physics_disabled)]);
}

pub(super) fn state(m: &Model) -> Vec<u32> {
    let mut words = Vec::new();
    for b in &m.bones {
        bone_words(&mut words, b);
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

pub(super) const FRAMES: [u32; 11] = [u32::MAX, 0, 1, 7, 10, 11, 19, 29, 30, 31, 50];
pub(super) const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

pub(super) fn capture(hash: &mut u64, words: impl IntoIterator<Item = u32>) {
    for byte in words.into_iter().flat_map(u32::to_le_bytes) {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    }
}
