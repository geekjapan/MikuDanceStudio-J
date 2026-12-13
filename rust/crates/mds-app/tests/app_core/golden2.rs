//! `mds-app --frame-dump` of the golden2 scenes (`tests/fixtures/rust/golden2/`) against the
//! direct render of `mds-render/tests/golden2.rs`: the same pixels, so the dump meets the numbers
//! that test prints for every scene. [`direct`] is `render_at` of that file, copied, because a
//! test file of another crate cannot be imported.
//!
//! The scenes are staged into one folder first ([`stage_golden2`]). The background picture is
//! placed in the viewport of the edge probe (`MDS_FRAME_DUMP_PICTURE_VIEWPORT`), as golden2.rs
//! places it.

use super::{fixtures, scratch, stage_golden2};
use mds_formats::pmm::Pmm;
use mds_formats::{pmd::Pmd, pmx::Pmx};
use mds_physics::PhysicsScene;
use mds_render::picture::PictureQuad;
use mds_render::{
    render_frame_with, scene, AccessoryDraw, AccessoryMesh, Frame, Gpu, Image, Mesh, Picture, Pose,
    ShadowMapSize, Stage, PIXEL_OFFSET_D3D9, SAMPLES_8X,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

const W: u32 = 640;
const H: u32 = 360;
const SCENES: [(&str, &[u32]); 6] = [
    ("selfshadow", &[0, 30]),
    ("groundshadow", &[0, 30]),
    ("accessory", &[0, 30]),
    ("skin", &[0, 30]),
    ("background", &[0]),
    ("perspective", &[0, 30]),
];

fn golden2() -> PathBuf {
    fixtures().join("golden2")
}

fn read_png(path: &Path) -> Vec<u8> {
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut reader = png::Decoder::new(std::io::Cursor::new(data))
        .read_info()
        .unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (W, H));
    buf
}

/// The viewport of the `picture` line of the background scene's edge probe.
fn probe_viewport() -> [f32; 4] {
    let probe = std::fs::read_to_string(golden2().join("background.edge.txt")).unwrap();
    let line = probe
        .lines()
        .find(|l| l.split(' ').nth(1) == Some("picture"))
        .unwrap();
    let v: Vec<f32> = line
        .split(' ')
        .skip(2)
        .map(|w| w.parse().unwrap())
        .collect();
    [v[6], v[7], v[8], v[9]]
}

fn scene_file(path: &str) -> Result<Vec<u8>, String> {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    let file = [golden2(), fixtures(), fixtures().join("accessory")]
        .into_iter()
        .map(|d| d.join(name))
        .find(|f| f.is_file())
        .unwrap_or_else(|| golden2().join(name));
    std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))
}

fn mesh_of(path: &str) -> Mesh {
    let data = scene_file(path).unwrap();
    let mut mesh = if path.to_ascii_lowercase().ends_with(".pmd") {
        Mesh::from_pmd(&Pmd::read(&data).unwrap()).unwrap()
    } else {
        Mesh::from_pmx(&Pmx::read(&data).unwrap()).unwrap()
    };
    if path.contains('\\') {
        let errors = mesh.load_textures(|name| scene_file(name).ok());
        assert!(errors.is_empty(), "{errors:?}");
    }
    mesh
}

/// `render_at` of `mds-render/tests/golden2.rs`.
fn direct(
    gpu: &Gpu,
    pmm: &Pmm,
    frame: u32,
    shadow_map: ShadowMapSize,
    background: [u8; 4],
) -> Vec<u8> {
    direct_with_view(
        gpu,
        pmm,
        frame,
        shadow_map,
        scene::camera_at(pmm, frame).unwrap().view(W, H),
        scene::light_at(pmm, frame).unwrap(),
        background,
    )
}

fn direct_with_view(
    gpu: &Gpu,
    pmm: &Pmm,
    frame: u32,
    shadow_map: ShadowMapSize,
    view: mds_render::View,
    light: mds_render::Light,
    background: [u8; 4],
) -> Vec<u8> {
    let meshes: Vec<Mesh> = pmm
        .models
        .iter()
        .map(|m| {
            let mut mesh = mesh_of(&m.path.text);
            mesh.set_edge_scale(m.edge_scale);
            mesh
        })
        .collect();
    let mut physics = PhysicsScene::new(pmm, scene_file).unwrap();
    for _ in 0..frame {
        physics.step().unwrap();
    }
    let posed: Vec<Pose> = pmm
        .models
        .iter()
        .map(|m| {
            let model = physics.scene.models.iter().find(|s| s.slot == m.slot);
            scene::pose_of(model.unwrap())
        })
        .collect();
    let accessories: Vec<AccessoryMesh> = pmm
        .accessories
        .iter()
        .map(|a| {
            let acc = mds_accessory::load_x(&scene_file(&a.path.text).unwrap()).unwrap();
            let mut mesh = AccessoryMesh::new(acc);
            assert!(mesh.load_textures(|n| scene_file(n).ok()).is_empty());
            mesh
        })
        .collect();
    let states: Vec<_> = pmm
        .accessories
        .iter()
        .map(|a| scene::accessory_at(a, frame, &physics.scene.models).unwrap())
        .collect();
    let draws: Vec<AccessoryDraw> = accessories
        .iter()
        .zip(&states)
        .map(|(mesh, (state, world))| AccessoryDraw {
            mesh,
            state,
            world: *world,
        })
        .collect();
    let image = (pmm.picture.enabled != 0).then(|| {
        let img = Image::decode(&scene_file(&pmm.picture.path.text).unwrap()).unwrap();
        let rect = PictureQuad::in_viewport(
            img.width,
            img.height,
            pmm.picture.scale,
            pmm.picture.offset,
            probe_viewport(),
            pmm.settings.render_width as u32,
        )
        .rect;
        (Arc::new(img), rect)
    });
    let picture = image
        .as_ref()
        .map(|(image, rect)| Picture { image, rect: *rect });
    let stage = Stage {
        accessories: &draws,
        picture,
        shadow_map,
        ..scene::stage_at(pmm, frame)
    };
    let models: Vec<_> = meshes
        .iter()
        .zip(&posed)
        .map(|(m, p)| (m, Some(p)))
        .collect();
    render_frame_with(
        gpu,
        &Frame {
            width: W,
            height: H,
            view,
            light,
            background,
            toon: true,
            models: &models,
            samples: &SAMPLES_8X,
            pixel_offset: PIXEL_OFFSET_D3D9,
        },
        &stage,
    )
    .unwrap()
}

#[test]
fn the_dump_of_every_golden2_scene_is_the_direct_render() {
    let gpu = Gpu::new().expect("device");
    let Some(gpu) = gpu else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let dir = scratch("golden2");
    std::fs::create_dir(dir.join("in")).unwrap();
    stage_golden2(&dir.join("in"));
    let [l, t, r, b] = probe_viewport();
    let mut compared = 0;
    for (name, frames) in SCENES {
        let out = dir.join("out");
        let status = Command::new(env!("CARGO_BIN_EXE_mds-app"))
            .env(
                "MDS_FRAME_DUMP_PICTURE_VIEWPORT",
                format!("{l},{t},{r},{b}"),
            )
            .arg("--frame-dump")
            .arg(dir.join("in").join(format!("{name}.pmm")))
            .arg(&out)
            .args(frames.iter().map(u32::to_string))
            .status()
            .unwrap();
        assert!(status.success(), "{name}: {status}");
        let pmm =
            Pmm::read(&std::fs::read(golden2().join(format!("{name}.pmm"))).unwrap()).unwrap();
        for &frame in frames {
            let dumped = read_png(&out.join(format!("{name}-{frame}.png")));
            let mut background = scene::clear_color(&pmm);
            background[3] = 0;
            let want = direct(&gpu, &pmm, frame, ShadowMapSize::default(), background);
            let differ = dumped
                .chunks(4)
                .zip(want.chunks(4))
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(differ, 0, "{name}-{frame}: pixels unlike the direct render");
            eprintln!("{name}-{frame}: the direct render's pixels");
            compared += 1;
        }
    }
    assert_eq!(compared, 11);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn cpp_frame_dump_commands_select_the_shadow_map() {
    let Some(gpu) = Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let dir = scratch("cpp-frame-dump");
    stage_golden2(&dir);
    let scene = dir.join("selfshadow.pmm");
    let pmm = Pmm::read(&std::fs::read(&scene).unwrap()).unwrap();
    let out = dir.join("out");
    let invoke = |flag| {
        Command::new(env!("CARGO_BIN_EXE_mds-app"))
            .arg(flag)
            .arg(&scene)
            .arg(&out)
            .args(["0", "30"])
            .status()
            .unwrap()
    };
    assert!(!invoke("--mds-frame-dump").success());
    assert!(!out.exists());
    std::fs::create_dir(&out).unwrap();
    for (flag, size) in [
        ("--mds-frame-dump", ShadowMapSize::Texels2048),
        ("--mds-frame-dump-4096", ShadowMapSize::Texels4096),
    ] {
        assert!(invoke(flag).success(), "{flag}");
        for frame in [0, 30] {
            let path = out.join(format!("selfshadow-{frame}.png"));
            assert!(
                read_png(&path) == direct(&gpu, &pmm, frame, size, scene::clear_color(&pmm)),
                "{flag} frame {frame}"
            );
            std::fs::remove_file(path).unwrap();
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// C++ の PMM 読み込み、ArmFrameStep、PlaybackPoseAdvance が描画に使うカメラと照明。
#[test]
fn cpp_frame_dump_starts_at_the_loaded_view_and_obeys_the_follow_camera_switch() {
    let Some(gpu) = Gpu::new().expect("device") else {
        return;
    };
    let dir = scratch("frame-dump-view");
    stage_golden2(&dir);
    let path = dir.join("groundshadow.pmm");
    let mut pmm = Pmm::read(&std::fs::read(&path).unwrap()).unwrap();
    pmm.timeline.current_frame = 30;
    pmm.timeline.camera_reference_mode = 0;
    pmm.camera_state[1] = 4.5;
    pmm.camera_state[5] = -20.0;
    pmm.light_state = [0.8, 0.4, 0.3, -0.5, -1.0, 0.5];
    let stored_light = mds_render::Light {
        color: [0.8, 0.4, 0.3],
        direction: [-0.5, -1.0, 0.5],
    };
    let keyed_light = scene::light_at(&pmm, 30).unwrap();
    let keyed = scene::camera_at(&pmm, 30).unwrap();
    let authored = mds_render::Camera {
        target: [0.0, 4.5, 0.0],
        distance: -20.0,
        ..keyed
    };
    let model = mds_render::Camera {
        target: [0.0; 3],
        ..authored
    };
    let out = dir.join("view");
    std::fs::create_dir(&out).unwrap();

    for (camera_mode, follow, frame, camera, light) in [
        (true, false, 0, authored, keyed_light),
        (false, false, 30, model, stored_light),
        (false, true, 30, keyed, keyed_light),
    ] {
        pmm.settings.options[0] = u8::from(camera_mode);
        pmm.appearance.follow_camera = u8::from(follow);
        std::fs::write(&path, pmm.write().unwrap()).unwrap();
        let run = Command::new(env!("CARGO_BIN_EXE_mds-app"))
            .arg("--mds-frame-dump")
            .arg(&path)
            .arg(&out)
            .arg(frame.to_string())
            .status()
            .unwrap();
        assert!(run.success());
        let saved = out.join(format!("groundshadow-{frame}.png"));
        // 旧版の PmdEdgeDistance はモデルの注視点に追従せず、パネルのカメラ位置を読む。
        let mut view = camera.view(W, H);
        if !camera_mode && !follow {
            view = view.with_edge_origin(authored.target);
            let probe = dir.join("model.edge.txt");
            let run = Command::new(env!("CARGO_BIN_EXE_mds-app"))
                .arg("--mds-edge-probe")
                .arg(&path)
                .arg(&probe)
                .arg("30")
                .status()
                .unwrap();
            assert!(run.success());
            // 同じ PMM で旧 x64 版から採取。両モデルの輪郭幅と距離を独立に照合する。
            let report = std::fs::read_to_string(probe).unwrap();
            let edges: Vec<_> = report
                .lines()
                .filter(|l| l.starts_with("30 edge "))
                .collect();
            assert_eq!(edges.len(), 2);
            for edge in edges {
                assert!(edge.ends_with(" 4.67711782 1 0.00399893569"), "{edge}");
            }
        }
        let want = direct_with_view(
            &gpu,
            &pmm,
            frame,
            ShadowMapSize::default(),
            view,
            light,
            scene::clear_color(&pmm),
        );
        assert!(
            read_png(&saved) == want,
            "frame {frame}, camera {camera_mode}, follow {follow}"
        );
        std::fs::remove_file(saved).unwrap();
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cpp_dump_saves_the_first_frame_before_reporting_a_missing_shadow_map() {
    let Some(_gpu) = Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let dir = scratch("frame-dump-no-shadow");
    stage_golden2(&dir);
    let path = dir.join("groundshadow.pmm");
    let mut pmm = Pmm::read(&std::fs::read(&path).unwrap()).unwrap();
    pmm.appearance.black_background = 1;
    pmm.self_shadow_mode = 0;
    pmm.view.ground_grid = 0;
    std::fs::write(&path, pmm.write().unwrap()).unwrap();
    let out = dir.join("frames");
    std::fs::create_dir(&out).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .arg("--mds-frame-dump-4096")
        .arg(path)
        .arg(&out)
        .args(["0", "30"])
        .output()
        .unwrap();
    assert!(!run.status.success());
    assert!(String::from_utf8_lossy(&run.stderr).contains("4096"));
    let pixels = read_png(&out.join("groundshadow-0.png"));
    assert_eq!(&pixels[..4], &[0, 0, 0, 255]);
    assert!(pixels.chunks_exact(4).any(|p| p[0..3] != [0; 3]));
    assert!(!out.join("groundshadow-30.png").exists());
    assert_eq!(std::fs::read_dir(out).unwrap().count(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_dump_keeps_existing_frames_when_a_scene_resource_fails() {
    if Gpu::new().expect("device").is_none() {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    }
    let dir = scratch("frame-dump-missing-resource");
    stage_golden2(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let target = out.join("scene-0.png");
    std::fs::write(&target, b"old").unwrap();
    let input = dir.join("scene.pmm");
    let load =
        |name: &str| Pmm::read(&std::fs::read(dir.join(format!("{name}.pmm"))).unwrap()).unwrap();
    let mut hidden = load("background");
    hidden.picture.enabled = 0;
    let mut avi = load("selfshadow");
    avi.avi.path.raw = [0; 256];
    avi.avi.path.raw[..6].copy_from_slice(b"bg.avi");
    avi.avi.enabled = 1;
    let mut movie_off = avi.clone();
    movie_off.avi.enabled = 0;
    let mut wav = load("selfshadow");
    wav.wave.path.raw = [0; 256];
    wav.wave.path.raw[..6].copy_from_slice(b"bg.wav");
    wav.wave.enabled = 1;
    for (scene, asset) in [
        (load("accessory"), "floor.x"),
        (load("background"), "background.png"),
        (hidden, "background.png"),
        (avi, "bg.avi"),
        (movie_off, "bg.avi"),
        (wav, "bg.wav"),
    ] {
        std::fs::write(&input, scene.write().unwrap()).unwrap();
        let path = dir.join(asset);
        if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
        for broken in [false, true] {
            if broken {
                std::fs::write(&path, b"broken").unwrap();
            }
            for flag in ["--mds-frame-dump", "--mds-frame-dump-4096", "--mds-trace"] {
                let mut cli = Command::new(env!("CARGO_BIN_EXE_mds-app"));
                cli.arg(flag).arg(&input);
                if flag == "--mds-trace" {
                    cli.arg(&target).arg("1");
                } else {
                    cli.arg(&out).arg("0");
                }
                let result = cli.output().unwrap();
                assert!(!result.status.success());
                let log = String::from_utf8_lossy(&result.stderr);
                assert!(log.contains(asset), "{flag} {asset}: {log}");
                assert_eq!(std::fs::read(&target).unwrap(), b"old");
            }
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
