//! tests/global_key_registration_test.cpp の登録順、コピー元の相対フレーム、満杯時の上書き。
use mds_doc::global::{CameraClip, GravityClip, LightClip, ShadowClip};
use mds_doc::{Command, Document, GlobalClipboard};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmm::{CameraKey, GravityKey, LightKey, Pmm, SelfShadowKey};

fn paste(doc: &mut Document, frame: u32) {
    doc.edit.global_clipboard = GlobalClipboard {
        cameras: vec![CameraClip {
            frame,
            distance: -35.0,
            eye: [0.0, 12.5, 0.0],
            target: [0.0; 3],
            parent_model: 2,
            parent_bone: 4,
            interpolation: [[0; 6]; 4],
            perspective: 0,
            fov: 30,
        }],
        lights: vec![LightClip {
            frame,
            color: [0.75, 0.0, 0.0],
            direction: [0.0, -1.0, 0.0],
        }],
        shadows: vec![ShadowClip {
            frame,
            mode: 2,
            distance: 0.125,
        }],
        gravity: vec![GravityClip {
            frame,
            acceleration: 9.8,
            direction: [0.0, -1.0, 0.0],
            noise: 12,
            noise_enabled: 1,
        }],
        ..Default::default()
    };
    doc.apply(Command::Paste).unwrap();
}

#[track_caller]
fn payload(p: &Pmm, index: u32) {
    let c = p.camera.get(index).unwrap();
    let l = p.light.get(index).unwrap();
    let s = p.self_shadow.get(index).unwrap();
    let g = p.gravity.get(index).unwrap();
    assert_eq!([c.selected, l.selected, s.selected, g.selected], [1; 4]);
    assert_eq!(
        (c.distance, c.eye[1], c.parent_model, c.parent_bone),
        (-35.0, 12.5, 2, 4)
    );
    assert_eq!((l.color[0], l.direction[1]), (0.75, -1.0));
    assert_eq!((s.mode, s.distance), (2, 0.125));
    assert_eq!(
        (g.acceleration, g.direction[1], g.noise, g.noise_enabled),
        (9.8, -1.0, 12, 1)
    );
}

fn check_links<K: Key>(pool: &KeyPool<K>, chain: &[(u32, u32)]) {
    assert_eq!(pool.records().len() + 1, chain.len());
    let mut prev = 0;
    for (i, &(index, frame)) in chain.iter().enumerate() {
        let key = pool.get(index).unwrap();
        let next = chain.get(i + 1).map_or(0, |&(index, _)| index);
        assert_eq!(
            (key.frame(), key.previous(), key.next()),
            (frame, prev, next),
            "record {index}"
        );
        prev = index;
    }
}

fn all_tracks(p: &Pmm, chain: &[(u32, u32)]) {
    check_links(&p.camera, chain);
    check_links(&p.light, chain);
    check_links(&p.self_shadow, chain);
    check_links(&p.gravity, chain);
}

#[test]
fn paste_overwrites_the_head_and_existing_keys_without_allocating() {
    let mut doc = Document::startup();
    paste(&mut doc, 10);
    all_tracks(&doc.pmm, &[(0, 0), (1, 10)]);
    for frame in [20, 0, 0] {
        paste(&mut doc, frame);
    }
    payload(&doc.pmm, 0);
    all_tracks(&doc.pmm, &[(0, 0), (1, 10), (2, 20)]);
    assert_eq!(doc.pmm.timeline.last_registered_frame, 20);
    for frame in [30, 5, 10] {
        paste(&mut doc, frame);
    }
    payload(&doc.pmm, 1);
    doc.pmm.timeline.current_frame = 17;
    let chain = [(0, 0), (4, 5), (1, 10), (2, 20), (3, 30)];
    for (offset, index) in [(3, 2), (0u32.wrapping_sub(17), 0)] {
        paste(&mut doc, offset);
        payload(&doc.pmm, index);
        all_tracks(&doc.pmm, &chain);
        assert_eq!(doc.pmm.timeline.last_registered_frame, 30);
    }
}

#[test]
fn a_full_track_can_still_overwrite_the_head_and_last_key() {
    let mut doc = Document::startup();
    let p = &mut doc.pmm;
    macro_rules! full {
        ($pool:expr, $key:ident) => {{
            $pool.heads_mut()[0].next = 1;
            for frame in 1..10_000 {
                $pool
                    .insert(
                        frame,
                        $key {
                            frame,
                            previous: frame - 1,
                            next: if frame == 9999 { 0 } else { frame + 1 },
                            ..Default::default()
                        },
                    )
                    .unwrap();
            }
        }};
    }
    full!(p.camera, CameraKey);
    full!(p.light, LightKey);
    full!(p.self_shadow, SelfShadowKey);
    full!(p.gravity, GravityKey);
    p.timeline.last_registered_frame = 9999;
    let chain: Vec<_> = (0..10_000).map(|frame| (frame, frame)).collect();
    for index in [0, 9999] {
        paste(&mut doc, index);
        payload(&doc.pmm, index);
        all_tracks(&doc.pmm, &chain);
        assert_eq!(doc.pmm.timeline.last_registered_frame, 9999);
    }
}
