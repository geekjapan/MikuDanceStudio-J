//! C++ のビューポート入力と同じ手順を再生し、保存した PMM を検査する。
use mds_doc::script::Runner;
use mds_formats::pmm::Pmm;
use std::path::Path;

const SCRIPT: &str = include_str!("../../../../tests/fixtures/rust/camera-drag/view.txt");
// C++ のドラッグ処理と SetupFrameWorldTransform の親カメラ書き戻しを Wine 上で実行した camera_state。
// 行列演算には Microsoft の d3dx9_43.dll を使用。
// 同じ入力で MikuDanceStudio.exe が保存した PMM 全体とも比較する。
const STATES: &str = include_str!("../../../../tests/fixtures/rust/camera-drag/state.txt");

#[test]
fn camera_drags_save_the_cpp_camera_states() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let native = fixtures.join("camera-drag/expected");
    let mut runner = Runner::new();
    let mut expected = STATES.lines();
    for line in SCRIPT.lines() {
        let saved = runner
            .run_line(line, &mut |name| {
                let name = name.trim_start_matches(".\\");
                let path = match name {
                    "v1_rig.pmm" => fixtures.join("script2/pmm1/expected/v1_rig/v1_rig.pmm"),
                    "rig3.pmd" => fixtures.join("pmm1/rig3.pmd"),
                    _ => return None,
                };
                std::fs::read(path).ok()
            })
            .unwrap_or_else(|e| panic!("{line}: {e}"));
        for save in saved.into_iter().filter(|s| s.name.ends_with(".pmm")) {
            let words: Vec<_> = expected.next().unwrap().split_whitespace().collect();
            assert_eq!(words[0], save.name);
            let want: Vec<_> = words[1..]
                .iter()
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            let pmm = Pmm::read(&save.bytes).unwrap();
            assert_eq!(
                pmm.camera_state.map(f32::to_bits).as_slice(),
                want,
                "{}",
                save.name
            );
            assert_eq!(
                pmm.appearance.camera_parent_model,
                if save.name.starts_with("parent-") {
                    3
                } else {
                    -1
                }
            );
            let bytes = std::fs::read(native.join(&save.name)).unwrap();
            let first = bytes.iter().zip(&save.bytes).position(|(a, b)| a != b);
            assert!(
                bytes == save.bytes,
                "{}: first different byte {first:?}, sizes {} and {}",
                save.name,
                bytes.len(),
                save.bytes.len()
            );
        }
    }
    assert_eq!(expected.next(), None);
}

#[test]
fn view_drag_rejects_invalid_input_before_moving_the_camera() {
    let mut runner = Runner::new();
    let before = runner.doc.camera_controls();
    for line in [
        "view drag left none 10 5",
        "view drag right alt 10 5",
        "view drag middle none 10.5 4",
        "view drag middle none 8 delta",
    ] {
        assert!(runner.run_line(line, &mut |_| None).is_err(), "{line}");
        assert_eq!(runner.doc.camera_controls(), before);
    }
}

#[test]
fn view_drag_matches_win32_mouse_coordinates() {
    let mut runner = Runner::new();
    // Windows x64, --mds-script. The high half of a WORD is not all negative.
    for (line, y, pitch, yaw) in [
        ("view drag right none 65536 0", 0x41200000, 0, 0),
        ("view drag middle none 0 -65536", 0x41200000, 0, 0),
        (
            "view drag right none 32768 1",
            0x41200000,
            0xbc23d70a,
            0xc3a3d70a,
        ),
        (
            "view drag right none -7000 0",
            0x41200000,
            0xbc23d70a,
            0xc464428f,
        ),
    ] {
        runner.run_line(line, &mut |_| None).unwrap();
        let s = runner.doc.pmm.camera_state.map(f32::to_bits);
        assert_eq!([s[1], s[6], s[7]], [y, pitch, yaw], "{line}");
    }
}

#[test]
fn mouse_wrapping_uses_the_actual_viewport_centre() {
    let mut runner = Runner::new();
    runner.doc.edit.viewport = Some(mds_media::background::Viewport {
        hide_left: 1000,
        hide_right: 200,
        hide_top: 100,
        hide_bottom: 700,
        view_scale: 1.0,
    });
    // 600 + 59400 = 60000 is positive. 400 + 59601 = 60001 is negative.
    runner
        .run_line("view drag right none 59400 59601", &mut |_| None)
        .unwrap();
    let s = runner.doc.pmm.camera_state;
    assert_eq!([s[6], s[7]], [59.35, -594.0]);
    runner
        .run_line("view drag right none 2147483647 -2147483648", &mut |_| None)
        .unwrap();
    assert_eq!(runner.doc.pmm.camera_state[7], -593.99);
}
