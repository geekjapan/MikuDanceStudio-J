//! Source-derived camera expectations from `PostModelReload` and its callers.

use mds_doc::{Command, Document, ModelFile};
use mds_math::Mat4;
use mds_pose::model::Model;
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    std::fs::read(dir.join(name)).unwrap()
}

fn doc() -> Document {
    let mut d = Document::startup();
    for _ in 0..3 {
        d.apply(Command::LoadModel {
            path: "chain8.pmx".into(),
            data: fixture("chain8.pmx"),
        })
        .unwrap();
    }
    for (i, m) in d.pmm.models.iter_mut().enumerate() {
        m.bone_pose[0].translation = [3.0 + i as f32, -2.0, 5.0];
        m.bone_pose[0].rotation = [0.0, 0.0, 0.6, 0.8];
        m.selection.selected_bone = 2;
    }
    d
}

fn pose(d: &Document, slot: usize) -> Model {
    let ModelFile::Pmx(p) = &d.models[slot] else {
        panic!("PMX")
    };
    let mut p = Model::from_pmx(slot as u8, p).unwrap();
    p.apply_pmm(&d.pmm.models[slot]).unwrap();
    mds_pose::pose::apply_morphs(&mut p);
    mds_pose::pose::set_physics_mode(
        &mut p,
        0,
        &mds_pose::pose::Others { models: [&[], &[]] },
        i32::from(d.pmm.physics.playback_mode),
    );
    p
}

fn configure(d: &mut Document, parent: bool, reference: u8, follow: bool) {
    d.pmm.settings.options[0] = 1;
    d.pmm.timeline.camera_reference_mode = reference;
    d.pmm.appearance.follow_camera = u8::from(follow);
    d.pmm.appearance.camera_parent_model = if parent { 0 } else { -1 };
    d.pmm.appearance.camera_parent_bone = 2;
    d.pmm.appearance.suppress_camera_transform = 1;
    d.pmm.camera_state = [11.0, 13.0, 17.0, 19.0, 23.0, -29.0, 0.2, -0.4, 0.3];
    let k = &mut d.pmm.camera.heads_mut()[0];
    k.eye = [31.0, 37.0, 41.0];
    k.target = [0.1, -0.3, 0.5];
    k.distance = -43.0;
    k.parent_model = if parent { 0 } else { -1 };
    k.parent_bone = 2;
}

fn close(got: &[f32], want: &[f32]) -> bool {
    got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.00005)
}

fn transform(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|c| {
        (f64::from(m.0[12 + c])
            + (0..3)
                .map(|a| f64::from(p[a]) * f64::from(m.0[a * 4 + c]))
                .sum::<f64>()) as f32
    })
}

fn camera_values(text: &str) -> [f32; 25] {
    let mut words = text.split_whitespace();
    let values = std::array::from_fn(|_| words.next().unwrap().parse().unwrap());
    assert!(words.next().is_none());
    values
}

fn recorded_expected(d: &Document, selected: usize, s: [f32; 9]) -> ([f32; 3], Mat4) {
    use std::fmt::Write;
    const MODELS: &str = include_str!("../../../../tests/fixtures/rust/camera-reload/models.txt");
    const CASES: &str = include_str!("../../../../tests/fixtures/rust/camera-reload/cases.tsv");
    let a = &d.pmm.appearance;
    let mut input = format!(
        "{} {} {selected} {} {}\n",
        a.camera_parent_model,
        a.camera_parent_bone,
        d.pmm.timeline.camera_reference_mode,
        d.models.len()
    );
    for v in s {
        write!(input, "{v} ").unwrap();
    }
    let model_start = input.len();
    for i in 0..d.models.len() {
        let p = pose(d, i);
        write!(
            input,
            "{} {} {} ",
            p.center_bone,
            d.pmm.models[i].selection.selected_bone,
            p.bones.len()
        )
        .unwrap();
        for b in p.bones {
            for v in b.mat_init.0.into_iter().chain(b.position) {
                write!(input, "{v} ").unwrap();
            }
        }
    }
    // 固定 C++ 版で採取した全モデルとカメラ入力が一致する行だけを使う。
    let models = MODELS
        .lines()
        .position(|line| line == input[model_start..].trim_end())
        .expect("旧版の比較データにないモデル姿勢");
    let key = format!(
        "{models} {}",
        input[..model_start].trim_end().replace('\n', " ")
    );
    let recorded = CASES
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(case, _)| *case == key)
        .unwrap_or_else(|| panic!("旧版の比較データにないカメラ入力 {key}"));
    let frozen = camera_values(recorded.1);
    let values = native_expected(&input).unwrap_or(frozen);
    assert!(close(&values, &frozen), "{key}: {values:?} != {frozen:?}");
    (
        values[3..6].try_into().unwrap(),
        Mat4(values[9..].try_into().unwrap()),
    )
}

fn native_expected(input: &str) -> Option<[f32; 25]> {
    use std::io::Write;
    use std::process::{Command as Process, Stdio};
    let exe = std::env::var_os("MDS_CAMERA_RELOAD_ORACLE")?;
    let mut child = Process::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    if let Some(dir) = std::env::var_os("MDS_CAMERA_RELOAD_LOG_DIR") {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CASE: AtomicUsize = AtomicUsize::new(0);
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let case = CASE.fetch_add(1, Ordering::Relaxed);
        std::fs::write(dir.join(format!("{case}.input.txt")), input).unwrap();
        std::fs::write(dir.join(format!("{case}.output.txt")), &out.stdout).unwrap();
        std::fs::write(dir.join(format!("{case}.stderr.txt")), &out.stderr).unwrap();
    }
    assert!(out.status.success(), "native camera oracle failed");
    Some(camera_values(std::str::from_utf8(&out.stdout).unwrap()))
}

fn expected(d: &Document, selected: usize, reload: bool) -> ([f32; 3], Mat4) {
    let mut s = d.pmm.camera_state;
    if reload {
        let k = &d.pmm.camera.heads()[0];
        s[..3].copy_from_slice(&k.eye);
        s[6..].copy_from_slice(&k.target);
        s[3..5].fill(0.0);
        s[5] = k.distance;
    }
    let (offset, recorded_basis) = recorded_expected(d, selected, s);
    let parent = d.pmm.appearance.camera_parent_model >= 0;
    let p = pose(d, selected);
    let point = |b: &mds_pose::model::Bone| transform(&b.mat_init, b.position);
    let reference = match d.pmm.timeline.camera_reference_mode {
        1 => {
            let m = &p.bones[p.center_bone].mat_init.0;
            [m[12], m[13], m[14]]
        }
        2 if parent || d.pmm.models[selected].selection.selected_bone >= 0 => {
            point(&p.bones[d.pmm.models[selected].selection.selected_bone.max(0) as usize])
        }
        _ => [0.0; 3],
    };
    let mut basis = Mat4::IDENTITY;
    let target = if parent {
        let p = pose(d, 0);
        let b = &p.bones[2];
        basis = Mat4(std::array::from_fn(|i| b.mat_init.0[(i % 4) * 4 + i / 4]));
        for i in [3, 7, 11, 12, 13, 14] {
            basis.0[i] = 0.0;
        }
        point(b)
    } else {
        [s[0], s[1], s[2]]
    };
    let r = Mat4::multiply(
        &Mat4::multiply(&Mat4::rotation_y(s[7]), &Mat4::rotation_x(s[6])),
        &Mat4::rotation_z(s[8]),
    );
    let r = Mat4::multiply(&basis, &r);
    let delta = std::array::from_fn(|i| target[i] - reference[i]);
    let delta = transform(&r, delta);
    let out: [f32; 3] = std::array::from_fn(|i| {
        if parent {
            delta[i] + s[i]
        } else {
            delta[i] + s[3 + i]
        }
    });
    assert!(close(&out, &offset));
    if parent {
        assert!(close(&basis.0, &recorded_basis.0));
    }
    (offset, recorded_basis)
}

#[test]
fn camera_to_model_parent_reference_follow_matrix() {
    let mut failures = Vec::new();
    for parent in [false, true] {
        for reference in 0..=2 {
            for follow in [false, true] {
                let mut d = doc();
                configure(&mut d, parent, reference, follow);
                let before = d.pmm.models[1].bone_pose.clone();
                let history = format!("{:?}", d.edit.models[1].history);
                let (want, basis) = expected(&d, 1, follow);
                let result = d.apply(Command::SelectModel(1));
                if result.is_err() || !close(&d.pmm.camera_state[3..6], &want) {
                    failures.push(format!("parent={parent} reference={reference} follow={follow}: {result:?}, {:?} != {want:?}", &d.pmm.camera_state[3..6]));
                    continue;
                }
                assert_eq!(d.pmm.settings.options[0], 0);
                assert_eq!(d.pmm.appearance.suppress_camera_transform, 0);
                if parent {
                    assert!(close(&d.pmm.appearance.camera_attachment_basis, &basis.0));
                }
                assert_eq!(
                    format!("{:?}", d.pmm.models[1].bone_pose),
                    format!("{before:?}")
                );
                assert_eq!(format!("{:?}", d.edit.models[1].history), history);
                let saved = d.save().unwrap();
                let saved = Document::load(&saved, |_| Some(fixture("chain8.pmx"))).unwrap();
                assert_eq!(saved.pmm.camera_state, d.pmm.camera_state);
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} / 12 failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn model_selection_reloads_only_across_the_followed_parent() {
    for parent in [false, true] {
        for reference in 0..=2 {
            for follow in [false, true] {
                for (old, new) in [(0, 1), (1, 0), (1, 2)] {
                    let mut d = doc();
                    configure(&mut d, parent, reference, follow);
                    d.pmm.settings.options[0] = 0;
                    d.pmm.selected_model_slot = old;
                    let before = d.pmm.camera_state;
                    let want = expected(&d, new as usize, true).0;
                    d.apply(Command::SelectModel(new)).unwrap();
                    if parent && follow && (old == 0 || new == 0) {
                        assert!(close(&d.pmm.camera_state[3..6], &want));
                        assert_eq!(d.pmm.appearance.suppress_camera_transform, 0);
                    } else {
                        assert_eq!(d.pmm.camera_state, before);
                        assert_eq!(d.pmm.appearance.suppress_camera_transform, 1);
                    }
                }
            }
        }
    }
}

#[test]
fn camera_model_loading_uses_the_new_model_as_reference() {
    for parent in [false, true] {
        for reference in 0..=2 {
            for follow in [false, true] {
                let mut d = doc();
                configure(&mut d, parent, reference, follow);
                let mut expected_doc = d.clone();
                expected_doc.pmm.settings.options[0] = 0;
                let load = || Command::LoadModel {
                    path: "chain8.pmx".into(),
                    data: fixture("chain8.pmx"),
                };
                let before = expected_doc.pmm.camera_state;
                expected_doc.apply(load()).unwrap();
                assert_eq!(
                    expected_doc.pmm.camera_state, before,
                    "model-mode loading keeps the view"
                );
                let want = expected(&expected_doc, 3, follow).0;
                d.apply(load()).unwrap();
                assert_eq!(d.pmm.selected_model_slot, 3);
                assert!(close(&d.pmm.camera_state[3..6], &want));
            }
        }
    }
}

#[test]
fn model_mode_frame_follow_refreshes_global_tracks_and_camera() {
    for parent in [false, true] {
        for reference in 0..=2 {
            for follow in [false, true] {
                let mut d = doc();
                configure(&mut d, parent, reference, follow);
                d.pmm.settings.options[0] = 0;
                d.pmm.selected_model_slot = 1;
                d.apply(Command::LoadAccessory {
                    path: r"C:\fixtures\cube.x".into(),
                    data: fixture("accessory/cube.x"),
                })
                .unwrap();
                let root = &mut d.pmm.models[0].bone_keys.heads_mut()[0];
                root.position = [9.0, -7.0, 3.0];
                root.rotation = [0.0, 0.0, 0.6, 0.8];
                d.pmm.light_state.fill(77.0);
                d.edit.self_shadow_mode = 8;
                d.pmm.accessories[0].state.scale = 77.0;
                d.pmm.physics.gravity_magnitude = 91.0;
                let before = d.pmm.camera_state;
                d.apply(Command::SetFrame(0)).unwrap();
                let mut original = d.clone();
                original.pmm.camera_state = before;
                let want = expected(&original, 1, true).0;
                if follow {
                    assert!(close(&d.pmm.camera_state[3..6], &want));
                    assert_ne!(d.pmm.light_state, [77.0; 6]);
                    assert_ne!(d.pmm.physics.gravity_magnitude, 91.0);
                    assert_ne!(d.edit.self_shadow_mode, 8);
                    assert_ne!(d.pmm.accessories[0].state.scale, 77.0);
                } else {
                    assert_eq!(d.pmm.camera_state, before);
                    assert_eq!(d.edit.self_shadow_mode, 8);
                    assert_eq!(d.pmm.accessories[0].state.scale, 77.0);
                }
                assert_eq!(d.pmm.models[0].bone_pose[0].translation, [9.0, -7.0, 3.0]);
            }
        }
    }
}

#[test]
fn negative_selected_bone_uses_zero_only_with_a_parent() {
    for parent in [false, true] {
        let mut d = doc();
        configure(&mut d, parent, 2, false);
        d.pmm.models[1].selection.selected_bone = -1;
        let want = expected(&d, 1, false).0;
        d.apply(Command::SelectModel(1)).unwrap();
        assert!(close(&d.pmm.camera_state[3..6], &want));
    }
}

#[test]
fn live_provider_runs_after_selection_once_and_uses_live_matrix() {
    use mds_doc::{CameraAnchors, CameraBone, CameraPoseRequest};
    let mut d = doc();
    configure(&mut d, true, 0, false);
    let live = CameraBone {
        mat_init: Mat4::translation(123.0, 456.0, 789.0),
        position: [0.0; 3],
    };
    let mut calls = 0;
    d.apply_with_camera_pose(Command::SelectModel(1), &mut |doc, request| {
        calls += 1;
        assert_eq!(doc.pmm.selected_model_slot, 1);
        assert!(matches!(request, CameraPoseRequest::Current));
        Ok(CameraAnchors {
            parent: Some(live),
            ..Default::default()
        })
    })
    .unwrap();
    assert_eq!(calls, 1);
    let r = Mat4::multiply(
        &Mat4::multiply(&Mat4::rotation_y(-0.4), &Mat4::rotation_x(0.2)),
        &Mat4::rotation_z(0.3),
    );
    let t = Mat4::multiply(&live.mat_init, &r);
    assert!(close(
        &d.pmm.camera_state[3..6],
        &[t.0[12] + 11.0, t.0[13] + 13.0, t.0[14] + 17.0]
    ));
    d.apply_with_camera_pose(Command::SetFollowCamera(false), &mut |_, _| {
        panic!("unmatched Follow-off must retain state")
    })
    .unwrap();
}

#[test]
fn stop_clears_parent_before_shared_refresh_without_dirtying() {
    let mut d = doc();
    d.pmm.settings.options[0] = 0;
    d.pmm.appearance.follow_camera = 1;
    d.pmm.appearance.camera_parent_model = 1;
    d.pmm.camera.heads_mut()[0].parent_model = -1;
    let command = Command::FinishPlayback { frame: Some(0) };
    assert!(!command.marks_modified());
    let mut calls = 0;
    d.apply_with_camera_pose(command, &mut |doc, request| {
        calls += 1;
        assert_eq!(doc.pmm.appearance.camera_parent_model, -1);
        assert!(matches!(request, mds_doc::CameraPoseRequest::Current));
        Ok(Default::default())
    })
    .unwrap();
    assert_eq!(calls, 1);
}

#[test]
fn draw_composes_live_matrix_once_and_keeps_saved_basis_lifetime() {
    use mds_doc::{CameraAnchors, CameraBone};
    let mut d = doc();
    configure(&mut d, true, 2, false);
    let parent = CameraBone {
        mat_init: Mat4::rotation_z(0.7),
        position: [2.0, 3.0, 4.0],
    };
    let anchors = CameraAnchors {
        parent: Some(parent),
        ..Default::default()
    };
    let saved = Mat4::rotation_y(0.8).0;
    d.pmm.appearance.camera_attachment_basis = saved;
    d.pmm.appearance.suppress_camera_transform = 0;
    for pitch in [0.2, std::f32::consts::FRAC_PI_2 - 0.000001] {
        d.pmm.camera_state[6..].copy_from_slice(&[pitch, -0.4, 0.3]);
        let frame = d.prepare_camera_frame(anchors, false);
        let mut basis = Mat4::IDENTITY;
        for i in 0..3 {
            for j in 0..3 {
                basis.0[i * 4 + j] = parent.mat_init.0[j * 4 + i];
            }
        }
        let expected = Mat4::multiply(
            &basis,
            &Mat4::multiply(
                &Mat4::multiply(&Mat4::rotation_y(-0.4), &Mat4::rotation_x(pitch)),
                &Mat4::rotation_z(0.3),
            ),
        );
        assert_eq!(
            frame.rotation,
            std::array::from_fn::<_, 3, _>(|i| std::array::from_fn(|j| expected.0[i * 4 + j]))
        );
        assert_eq!(frame.target, parent.point());
        assert_eq!(frame.offset, [11.0, 13.0]);
        assert_eq!(frame.distance, 17.0);
        assert_eq!(d.pmm.appearance.camera_attachment_basis, saved);
    }
    d.pmm.appearance.suppress_camera_transform = 1;
    d.prepare_camera_frame(anchors, true);
    assert_eq!(d.pmm.appearance.camera_attachment_basis, Mat4::IDENTITY.0);
    d.pmm.settings.options[0] = 0;
    d.pmm.appearance.follow_camera = 0;
    d.pmm.appearance.camera_attachment_basis = saved;
    let frame = d.prepare_camera_frame(Default::default(), false);
    assert_eq!(d.pmm.appearance.camera_attachment_basis, saved);
    assert_ne!(
        frame.rotation,
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
    );
}

#[test]
fn menu_and_numpad_presets_keep_their_distinct_native_flags() {
    use mds_doc::CameraViewPreset as Preset;
    for reference in 0..=2 {
        let mut d = doc();
        configure(&mut d, true, reference, true);
        d.pmm.settings.options[0] = 0;
        d.pmm.selected_model_slot = 0;
        let before = d.pmm.camera_state;
        let basis = d.pmm.appearance.camera_attachment_basis;
        d.apply_with_camera_pose(
            Command::ResetViewPreset {
                preset: Preset::Left,
                playing: false,
            },
            &mut |_, _| panic!("menu skip must not reload"),
        )
        .unwrap();
        assert_eq!(d.pmm.camera_state, before);
        assert_eq!(d.pmm.appearance.camera_attachment_basis, basis);
        d.apply(Command::NumpadViewPreset(4)).unwrap();
        assert_eq!(d.pmm.camera_state[3], 0.0);
        assert_eq!(
            d.pmm.camera_state[4],
            if reference == 2 { 0.0 } else { 10.0 }
        );
        assert_eq!(d.pmm.camera_state[5], -45.0);
        assert_eq!(d.pmm.camera_state[7].to_bits(), 0x3fc90ff9);
        assert_eq!(d.pmm.appearance.suppress_camera_transform, 1);
        assert_eq!(d.pmm.appearance.camera_attachment_basis, Mat4::IDENTITY.0);
        d.apply(Command::NumpadViewPreset(1)).unwrap();
        assert_eq!(d.pmm.camera_state[5], -30.0);
        assert_eq!(d.pmm.camera_state[4], 0.0);
        let mut calls = 0;
        d.apply_with_camera_pose(Command::NumpadViewPreset(0), &mut |doc, _| {
            calls += 1;
            assert_eq!(doc.pmm.appearance.suppress_camera_transform, 0);
            assert_eq!(&doc.pmm.camera_state[3..5], &[0.0, 0.0]);
            Ok(Default::default())
        })
        .unwrap();
        assert_eq!(calls, 1);
    }
}

#[test]
fn provider_observes_seek_and_model_insertion_at_native_transition() {
    use mds_doc::CameraPoseRequest;
    let mut d = doc();
    configure(&mut d, true, 0, true);
    d.pmm.settings.options[0] = 0;
    let mut calls = 0;
    d.apply_with_camera_pose(Command::SetFrame(30), &mut |doc, request| {
        calls += 1;
        assert_eq!(doc.pmm.timeline.current_frame, 30);
        assert!(matches!(request, CameraPoseRequest::AfterFrameSeek));
        Ok(Default::default())
    })
    .unwrap();
    assert_eq!(calls, 1);
    d.pmm.settings.options[0] = 1;
    let count = d.pmm.models.len();
    let mut calls = 0;
    d.apply_with_camera_pose(
        Command::LoadModel {
            path: "chain8.pmx".into(),
            data: fixture("chain8.pmx"),
        },
        &mut |doc, request| {
            calls += 1;
            let CameraPoseRequest::AfterModelLoad { slot } = request else {
                panic!("new slot request")
            };
            assert_eq!(doc.pmm.models.len(), count + 1);
            assert_eq!(doc.pmm.selected_model_slot, slot);
            assert_eq!(doc.pmm.settings.options[0], 0);
            Ok(Default::default())
        },
    )
    .unwrap();
    assert_eq!(calls, 1);
    d.pmm.appearance.camera_parent_model = -1;
    d.apply_with_camera_pose(Command::SetCameraParentModel(None), &mut |_, _| {
        panic!("already detached does not request a pose")
    })
    .unwrap();
}
