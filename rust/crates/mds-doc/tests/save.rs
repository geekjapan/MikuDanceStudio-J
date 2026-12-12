//! The load and save gate: every PMM fixture loads into a document and
//! saves back to its own bytes, except where `pmm_save.cpp` normalizes.

use mds_doc::{Document, ModelFile};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust")
}

fn load(name: &str) -> (Vec<u8>, Document) {
    let data = std::fs::read(dir().join(name)).unwrap();
    let doc = Document::load(&data, |p| std::fs::read(dir().join(p)).ok()).unwrap();
    (data, doc)
}

/// `(offset, input byte, saved byte)` of every byte that differs.
fn diff(a: &[u8], b: &[u8]) -> Vec<(usize, u8, u8)> {
    assert_eq!(a.len(), b.len(), "length");
    a.iter()
        .zip(b)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(i, (x, y))| (i, *x, *y))
        .collect()
}

/// Bytes 11 and 12 of the model paths of slots 1, 2 and 3: the shared
/// scratch buffer still holds "mx" of slot 0's "chain8_ik.pmx" after the
/// 10-byte paths and their NUL. The offsets are the same in all four files.
const PATH_RESIDUE: [(usize, u8, u8); 6] = [
    (5341, 0, b'm'),
    (5342, 0, b'x'),
    (6300, 0, b'm'),
    (6301, 0, b'x'),
    (7495, 0, b'm'),
    (7496, 0, b'x'),
];

fn fixtures() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir())
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".pmm"))
        .collect();
    names.sort();
    names
}

#[test]
fn every_fixture_saves_back() {
    let names = fixtures();
    assert_eq!(
        names,
        [
            "camera3.pmm",
            "swing600-golden.pmm",
            "swing600-nophys.pmm",
            "swing600.pmm"
        ]
    );
    for name in &names {
        let (data, doc) = load(name);
        assert!(doc.models.iter().all(|m| !matches!(m, ModelFile::Missing)));
        let out = doc.save().unwrap();
        let path = |slot: usize| &out[PATH_RESIDUE[2 * slot - 2].0 - 11..][..13];
        assert_eq!(path(1), b"morph4.pmx\0mx", "{name}");
        assert_eq!(diff(&data, &out), PATH_RESIDUE, "{name}");
        let again = Document::load(&out, |p| std::fs::read(dir().join(p)).ok()).unwrap();
        assert_eq!(
            again.save().unwrap(),
            out,
            "{name}: a saved file saves back"
        );
    }
}

/// Each mutation sets a flag that is 1 to another non-zero value, or puts
/// bytes where the C++ writes zeros; saving undoes it.
#[test]
fn save_normalizes_what_pmm_save_rewrites() {
    let (data, mut doc) = load("swing600.pmm");
    let reference = doc.save().unwrap();
    let p = &mut doc.pmm;
    p.header[27] = 0x5a;
    p.settings.options[1] = 2;
    let m = &mut p.models[0];
    m.selection.load_complete = 7;
    m.selection.group_count_repeat = 0;
    m.selection.group_flags[0] = 9;
    m.bone_keys.heads_mut()[0].allocated = 2;
    let first = m.bone_keys.records()[0].0;
    m.bone_keys.get_mut(first).unwrap().allocated = 3;
    m.display_keys.heads_mut()[0].ik_enabled[0] = 4;
    m.ik_pose[0] = 5;
    m.path.raw[200] = 0x41;
    p.camera_perspective = 6;
    p.wave.path.raw[3] = 0x42;
    p.view.ground_grid = 8;
    p.physics.projected_shadow_blend = 2;
    p.appearance.max_frame = -3;
    p.appearance.floor_visible = 4;
    let saved = doc.save().unwrap();
    let mut expect = reference.clone();
    // max frame -3 is written as 0: the last i32 before the tail.
    let at = expect.len() - (1 + 5 * 4) - 4;
    expect[at..at + 4].copy_from_slice(&0i32.to_le_bytes());
    assert_eq!(diff(&expect, &saved), []);
    assert_eq!(diff(&data, &reference), PATH_RESIDUE);
}

#[test]
fn a_file_without_the_tail_gets_registration_3() {
    let (_, mut doc) = load("swing600.pmm");
    let reference = doc.save().unwrap();
    doc.pmm.tail = mds_formats::pmm::Tail::Absent;
    let saved = doc.save().unwrap();
    let mut expect = reference;
    let tail = expect.len() - 4 * 5;
    for slot in 0..4 {
        expect[tail + 5 * slot + 1..tail + 5 * slot + 5].copy_from_slice(&3i32.to_le_bytes());
    }
    assert_eq!(saved, expect);
}

/// tests/pmm_display_group_save_test.cpp の 0 / 1 / 255 グループ。255 個を一つずらして
/// 0..=255 の全フラグを通し、後続の二つの i32 を目印にファイル上の幅も調べる。
#[test]
fn every_nonzero_group_flag_occupies_one_byte_and_the_source_stays_intact() {
    let (_, mut doc) = load("swing600.pmm");
    for count in [0u8, 1, 255] {
        for shift in [0u8, 1] {
            let flags: Vec<_> = (0..count).map(|i| i + shift).collect();
            let m = &mut doc.pmm.models[0];
            m.group_count = count;
            m.selection.group_flags = flags.clone();
            m.selection.bone_list_pos = 0x12345678;
            m.selection.max_frame = 0x23456789;
            let bytes = doc.save().unwrap();
            let marker = [0x78, 0x56, 0x34, 0x12, 0x89, 0x67, 0x45, 0x23];
            let at = bytes
                .windows(marker.len())
                .position(|w| w == marker)
                .unwrap();
            let first = at - usize::from(count);
            let expected: Vec<_> = flags.iter().map(|&v| u8::from(v != 0)).collect();
            assert_eq!(bytes[first - 1], count);
            assert_eq!(&bytes[first..at], &expected);
            assert_eq!(doc.pmm.models[0].selection.group_flags, flags);
        }
    }
}

/// tests/pmm_playback_options_test.cpp の 12 バイトを PMM の読込と保存に通す。
#[test]
fn raw_camera_reference_mode_keeps_the_following_playback_fields_aligned() {
    let mut doc = Document::startup();
    for mode in [0, 1, 2, 255] {
        let t = &mut doc.pmm.timeline;
        t.camera_reference_mode = mode;
        t.playback_loop = 1;
        t.return_to_start = 0;
        t.start_at_current = 1;
        t.play_start_frame = 12;
        t.play_stop_frame = 34;
        let bytes = doc.save().unwrap();
        let expected = [mode, 1, 0, 1, 12, 0, 0, 0, 34, 0, 0, 0];
        assert_eq!(bytes.windows(12).filter(|&s| s == expected).count(), 1);
        let t = Document::load(&bytes, |_| None).unwrap().pmm.timeline;
        assert_eq!(t.camera_reference_mode, mode);
        assert_eq!(
            (t.playback_loop, t.return_to_start, t.start_at_current),
            (1, 0, 1)
        );
        assert_eq!((t.play_start_frame, t.play_stop_frame), (12, 34));
    }
}

/// tests/camera_position_test.cpp の両方向の XYZ コピーと隣接する再生設定。
#[test]
fn all_three_eye_components_survive_replay_registration_and_save() {
    use mds_doc::{Command, GlobalTrack};
    let mut doc = Document::startup();
    doc.pmm.camera.heads_mut()[0].eye = [1.25, -2.5, 37.75];
    doc.pmm.camera_state[2] = -99.;
    let t = &mut doc.pmm.timeline;
    t.camera_reference_mode = 1;
    t.playback_loop = 1;
    t.return_to_start = 1;
    doc.apply(Command::SetFrame(17)).unwrap();
    assert_eq!(&doc.pmm.camera_state[..3], &[1.25, -2.5, 37.75]);
    let position = [-11., 23., -47.];
    doc.apply(Command::SetCamera {
        position,
        rotation: [0.; 3],
        distance: -45.,
        fov: 30.,
        perspective: true,
    })
    .unwrap();
    doc.apply(Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]))
        .unwrap();
    let saved = doc.save().unwrap();
    let pmm = mds_formats::pmm::Pmm::read(&saved).unwrap();
    assert_eq!(pmm.camera.heads()[0].eye, [1.25, -2.5, 37.75]);
    assert_eq!(pmm.camera.records()[0].1.frame, 17);
    assert_eq!(pmm.camera.records()[0].1.eye, position);
    assert_eq!(&pmm.camera_state[..3], &position);
    let t = pmm.timeline;
    assert_eq!(
        (t.camera_reference_mode, t.playback_loop, t.return_to_start),
        (1, 1, 1)
    );
}
