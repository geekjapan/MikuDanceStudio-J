//! tests/drag_precision_test.cpp の x64 SSE 実測値。画面座標から編集値までを通す。
use super::*;

// Shift, Ctrl, dy, アクセサリ位置, カメラ位置, 共通の角度
const CASES: [(bool, bool, i32, u32, u32, u32); 12] = [
    (false, false, 3, 0xbd4cccce, 0x3e800000, 0x3e23d70a),
    (false, false, -3, 0x3e800000, 0xbd4cccce, 0x3d23d70b),
    (false, false, 16777217, 0xc94ccccb, 0x494ccccf, 0x48a3d70d),
    (true, false, 3, 0xbfb33333, 0x3fcccccd, 0x3f333334),
    (true, false, -3, 0x3fcccccd, 0xbfb33333, 0xbf000000),
    (true, false, 16777217, 0xcb000000, 0x4b000000, 0x4a4ccccd),
    (false, true, 3, 0x3dae147b, 0x3deb851f, 0x3dd91687),
    (false, true, -3, 0x3deb851f, 0x3dae147b, 0x3dc08313),
    (false, true, 16777217, 0xc7a3d6fd, 0x47a3d717, 0x47031289),
    (true, true, 3, 0xbfb33333, 0x3fcccccd, 0x3f333334),
    (true, true, -3, 0x3fcccccd, 0xbfb33333, 0xbf000000),
    (true, true, 16777217, 0xcb000000, 0x4b000000, 0x4a4ccccd),
];

fn drag(r: &mut Rig, axis: usize, rotate: bool, shift: bool, ctrl: bool, dy: i32) {
    let x = [690.0, 730.0, 770.0][axis];
    // 開始座標を奇数にして、dy = 2^24 + 1 でも終点を f32 で正確に表す。
    let y = if rotate { 535 } else { 575 };
    let end = [x, (y + dy) as f32];
    for (pos, key) in [
        ([x, y as f32], KeyState::Pressed),
        (end, KeyState::Held),
        (end, KeyState::Released),
    ] {
        let mut event = input(Some(pos), key, shift);
        event.ctrl = ctrl;
        r.pass(event);
    }
}

#[test]
fn camera_rows_match_x64_bits_in_local_and_global_space() {
    let mut r = Rig::new(startup());
    for global in [false, true] {
        if global {
            r.run("key:L");
        }
        for (shift, ctrl, dy, _, position, angle) in CASES {
            for axis in 0..3 {
                r.e.edit_camera_controls(|c| {
                    c.target = [0.1; 3];
                    c.rotation = [0.0; 3];
                })
                .unwrap();
                drag(&mut r, axis, false, shift, ctrl, dy);
                let mut expected = [0.1f32.to_bits(); 3];
                expected[axis] = position;
                assert_eq!(
                    r.e.doc.camera_controls().target.map(f32::to_bits),
                    expected,
                    "{global} {axis} {shift} {ctrl} {dy}"
                );
                r.e.edit_camera_controls(|c| c.rotation = [0.1; 3]).unwrap();
                drag(&mut r, axis, true, shift, ctrl, dy);
                expected[axis] = angle;
                assert_eq!(
                    r.e.doc.camera_controls().rotation.map(f32::to_bits),
                    expected,
                    "{global} {axis} {shift} {ctrl} {dy}"
                );
            }
        }
    }
}

#[test]
fn accessory_rows_match_x64_bits_and_leave_other_targets_alone() {
    let mut r = Rig::new(startup());
    let data = std::fs::read(fixtures().join("accessory/cube.x")).unwrap();
    for n in 0..2 {
        r.apply(Command::LoadAccessory {
            path: format!("C:\\acc\\cube{n}.x"),
            data: data.clone(),
        });
    }
    let slot = r.e.doc.pmm.accessories[1].slot;
    r.apply(Command::SelectAccessory(slot));
    r.run("key:L");
    r.run("key:L");
    let camera = r.e.doc.camera_controls();
    let initial = r.e.doc.pmm.accessories[0].state.clone();
    for (shift, ctrl, dy, position, _, angle) in CASES {
        for axis in 0..3 {
            let state = &mut r.e.doc.pmm.accessories[1].state;
            state.position = [0.1; 3];
            state.rotation = [0.1; 3];
            drag(&mut r, axis, false, shift, ctrl, dy);
            drag(&mut r, axis, true, shift, ctrl, dy);
            let state = &r.e.doc.pmm.accessories[1].state;
            let mut expected = [0.1f32.to_bits(); 3];
            expected[axis] = position;
            assert_eq!(
                state.position.map(f32::to_bits),
                expected,
                "{axis} {shift} {ctrl} {dy}"
            );
            expected[axis] = angle;
            assert_eq!(
                state.rotation.map(f32::to_bits),
                expected,
                "{axis} {shift} {ctrl} {dy}"
            );
            let other = &r.e.doc.pmm.accessories[0].state;
            assert_eq!(other.position, initial.position);
            assert_eq!(other.rotation, initial.rotation);
            assert_eq!(r.e.doc.camera_controls(), camera);
        }
    }
}

#[test]
fn missing_accessory_does_not_turn_the_camera() {
    let mut r = Rig::new(startup());
    r.run("key:L");
    r.run("key:L");
    let camera = r.e.doc.camera_controls();
    for axis in 0..3 {
        drag(&mut r, axis, true, false, false, 3);
        drag(&mut r, axis, false, false, false, 3);
        assert_eq!(r.e.doc.camera_controls(), camera);
    }
}
