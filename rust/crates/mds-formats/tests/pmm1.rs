//! 旧 C++ 版で保存した PMM 0001 の記録と、Rust の読み込み結果を比較する。
#[path = "../examples/support/pmm1.rs"]
mod pmm1;

use mds_formats::pmd::Pmd;
use mds_formats::pmm::{Pmm, Tail};
use mds_formats::text::FixedSjis;
use pmm1::render;
use std::path::PathBuf;

const ORACLE: [&str; 3] = ["v1_rig", "v1_scene", "v1_multi"];
const SCENES: [&str; 5] = ["v1_rig", "v1_scene", "v1_multi", "v1_noparent", "v1_edge"];

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/pmm1")
}

fn load(name: &str) -> Vec<u8> {
    let path = dir().join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn pmd_of(path: &FixedSjis<256>) -> Option<Pmd> {
    let end = path.raw.iter().position(|&b| b == 0).unwrap_or(256);
    let name = std::str::from_utf8(&path.raw[..end]).ok()?;
    Pmd::read(&std::fs::read(dir().join(name)).ok()?).ok()
}

fn read(data: &[u8]) -> Result<Pmm, mds_formats::Error> {
    Pmm::read_with(data, |_, _, path| pmd_of(path))
}

fn scene(name: &str) -> Pmm {
    read(&load(&format!("{name}.pmm"))).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn the_oracle_dumps_match() {
    for name in ORACLE {
        let path = dir().join("expected").join(format!("{name}.dump"));
        let expected = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let got = render(&scene(name));
        let mismatch = expected.iter().zip(&got).position(|(a, b)| a != b);
        assert_eq!(mismatch, None, "{name}: first differing byte");
        assert_eq!(expected.len(), got.len(), "{name}: byte count");
    }
}

#[test]
fn report_preserves_shift_jis_until_the_first_nul() {
    let mut p = scene("v1_scene");
    let path = b"\x89\xb9\x90\xbaA.wav\0hidden";
    p.wave.path.raw[..path.len()].copy_from_slice(path);
    let report = render(&p);
    let field = b" s:\x89\xb9\x90\xbaA.wav\n";
    assert!(report.windows(field.len()).any(|w| w == field));
}

#[test]
fn a_saved_scene_is_a_0002_that_reads_back_to_the_same_scene() {
    for name in SCENES {
        let p = scene(name);
        let bytes = p.write().unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(bytes.starts_with(b"Polygon Movie maker 0002\0"), "{name}");
        let q = Pmm::read(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(format!("{p:?}"), format!("{q:?}"), "{name}");
        assert!(q.write().unwrap() == bytes, "{name}: second write differs");
    }
}

#[test]
fn the_pmd_gives_the_counts_names_and_selectors_the_stream_leaves_out() {
    let p = scene("v1_multi");
    let slots: Vec<u8> = p.models.iter().map(|m| m.slot).collect();
    assert_eq!(slots, [1, 3, 5]);
    let chain = &p.models[0];
    assert_eq!(chain.bone_names.len(), 8);
    assert_eq!(chain.morph_names.len(), 0);
    assert_eq!(chain.group_count, 4);
    assert_eq!(chain.selector_bones, [-1, 0, 1]);
    let rig = &p.models[1];
    assert_eq!(rig.name.text, "rig3");
    assert_eq!(rig.name_en.text, "rig3");
    assert_eq!(rig.bone_names[3].text, "腕ＩＫ");
    assert_eq!(rig.morph_names.len(), 3);
    assert_eq!(rig.ik_bones, [3]);
    assert_eq!(rig.selector_bones, [-1, 0, 3]);
    assert_eq!(rig.group_count, 4);
    assert_eq!(rig.selector_pose, vec![[0, 0, -1, 0]; 3]);
    assert!(rig.display_keys.heads()[0]
        .selectors
        .iter()
        .all(|&s| s == [-1, 0]));
}

#[test]
fn a_group_flag_count_that_differs_from_the_pmd_keeps_the_pmd_count() {
    let p = scene("v1_edge");
    let m = &p.models[0];
    assert_eq!(m.group_count, 4);
    assert_eq!(m.selection.group_flags, [1, 0, 1, 0]);
}

#[test]
fn a_sparse_record_with_frame_zero_is_dropped() {
    let p = scene("v1_edge");
    let keys = &p.models[0].bone_keys;
    assert_eq!(keys.records().len(), 3);
    assert!(keys.records().iter().all(|(_, k)| k.frame != 0));
}

#[test]
fn without_a_camera_parent_the_list_is_not_read() {
    let p = scene("v1_noparent");
    assert_eq!(p.camera.heads()[0].parent_model, -1);
    assert_eq!(p.appearance.camera_parent_model, -1);
    assert_eq!(p.appearance.floor_visible, 1);
    assert_eq!(p.models[0].display_order, 4);
}

#[test]
fn a_tail_that_stops_at_a_gate_keeps_the_defaults_after_it() {
    let p = scene("v1_multi");
    assert_eq!(p.appearance.floor_visible, 1);
    assert_eq!(p.appearance.outline_color, [0; 3]);
    assert_eq!(
        p.models.iter().map(|m| m.display_order).collect::<Vec<_>>(),
        [1, 1, 3]
    );
    assert_eq!(
        p.models.iter().map(|m| m.toon).collect::<Vec<_>>(),
        [1, 0, 1]
    );
    let none = scene("v1_scene");
    assert_eq!(none.physics.playback_mode, 2);
    assert!(matches!(&none.tail, Tail::Registrations(r) if r.len() == 1 && r[0].selection == 3));
}

fn find(data: &[u8], needle: &[u8]) -> usize {
    let at: Vec<usize> = data
        .windows(needle.len())
        .enumerate()
        .filter(|(_, w)| *w == needle)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(at.len(), 1, "{needle:?} matches {at:?}");
    at[0]
}

fn links(frame: u32, previous: u32, next: u32) -> Vec<u8> {
    [frame, previous, next]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect()
}

#[test]
fn a_broken_bone_chain_ends_at_the_last_consistent_key() {
    let mut data = load("v1_rig.pmm");
    // Bone 2's chain is head 2, records 4 (frame 5), 8 (40) and 9 (41).
    let at = find(&data, &links(40, 4, 9));
    data[at + 4..at + 8].copy_from_slice(&99u32.to_le_bytes());
    let keys = read(&data).unwrap();
    let pool = &keys.models[0].bone_keys;
    assert_eq!(pool.get(4).unwrap().next, 0);
    assert_eq!(pool.get(8).unwrap().next, 9);
    assert_eq!(pool.get(2).unwrap().next, 4);
}

#[test]
fn a_scene_that_cannot_be_read_is_an_error() {
    let rig = load("v1_rig.pmm");
    let scene = load("v1_scene.pmm");
    let multi = load("v1_multi.pmm");
    assert!(
        read(&rig[..rig.len() - 1]).is_err(),
        "cut inside the last section"
    );
    assert!(
        read(&rig[..rig.len() - 40]).is_err(),
        "cut inside a section"
    );
    assert!(
        read(&scene[..scene.len() - 1]).is_err(),
        "cut inside the configuration"
    );
    let mut longer = scene.clone();
    longer.push(0);
    assert!(
        read(&longer).is_err(),
        "a byte after a scene without a tail"
    );
    let mut longer = multi.clone();
    longer.push(0);
    assert!(read(&longer).is_err(), "a byte after a gate byte of 0");

    let name = b"chain8.pmd";
    let slot = find(&multi, name) - 21;
    let mut dup = multi.clone();
    dup[slot] = 5;
    assert!(read(&dup).is_err(), "the same slot twice");
    dup[slot] = 255;
    assert!(read(&dup).is_err(), "slot 255");

    let missing = Pmm::read_with(&multi, |_, _, path| {
        pmd_of(path).filter(|pmd| pmd.bones.len() != 8)
    });
    assert!(missing.is_err(), "a model file that cannot be opened");
}

#[test]
fn the_0002_reader_names_the_missing_model_files() {
    let err = Pmm::read(&load("v1_rig.pmm")).unwrap_err().to_string();
    assert!(err.contains("version 1"), "{err}");
}
