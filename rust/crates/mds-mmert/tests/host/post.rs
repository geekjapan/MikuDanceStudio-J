//! MME の主画面で複数の効果が受け渡す色と深度。
use super::*;
use mds_mmert::{DrawInput, Effect, Scene, Target};
use std::fs;
use std::path::Path;

const POST: &str = include_str!("../data/snapshot.fx");

#[test]
fn posts_nest_in_model_order_and_a_failed_inner_script_does_not_stop_the_outer() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let (mut host, mut pmm, poses) = visibility::models(&gpu);
    let dir = std::env::temp_dir().join(format!("mds-post-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, source: &str| {
        let path = dir.join(name);
        fs::write(&path, source).unwrap();
        effect(&path.to_string_lossy())
    };
    let inner = write("red.fx", POST);
    let outer = write(
        "swap.fx",
        &POST
            .replace("1, 0, 0, 1", "0, 1, 0, 1")
            .replace("0.5, 0.5));", "0.5, 0.5)).bgra;"),
    );
    let broken = write(
        "invalid.fx",
        &POST.replace("RenderColorTarget0=;", "RenderColorTarget0=Work[0];"),
    );
    let mut assignments = [inner, outer];
    let ((), errors) = gpu.scoped(|| {
        let draw = |host: &mut Host, project: &Pmm, rows: &[Assignment], rgb: [u8; 3]| {
            let pixels = draw_scene(&gpu, &vk, host, project, &poses, rows);
            assert!(
                pixels.chunks_exact(4).all(|p| p[..3] == rgb),
                "{:?}",
                &pixels[..4]
            );
        };
        draw(&mut host, &pmm, &assignments, [0, 0, 255]);
        pmm.models[0].selection.combo_index = 3;
        draw(&mut host, &pmm, &assignments, [0, 255, 0]);
        pmm.models[0].selection.combo_index = 1;
        assignments[0] = broken;
        for _ in 0..2 {
            draw(&mut host, &pmm, &assignments, [0, 255, 0]);
        }
        let failed = &host
            .effects()
            .iter()
            .find(|l| l.owner == 0)
            .unwrap()
            .effect
            .sas;
        assert!(failed.run_failed);
        assert_eq!(failed.log.matches("runFailed latch").count(), 1);
        assignments[0] = write("recovered.fx", POST);
        draw(&mut host, &pmm, &assignments, [0, 0, 255]);
        pmm.models[0].selection.combo_index = pmm.models[1].selection.combo_index;
        assignments[1] = Assignment::default();
        let collision = draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments);
        assignments[0].shown = false;
        assert!(collision == draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments));
    });
    fs::remove_dir_all(dir).unwrap();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn external_draws_use_separate_surfaces_and_refresh_only_the_saved_color() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let ((), errors) = gpu.scoped(|| {
        let main = Target::new(&gpu, (32, 16));
        let mut post = Effect::load(&gpu, &vk, &data.join("snapshot.fx"), &data, (32, 16)).unwrap();
        let resource = |name: &str| {
            let i = post
                .sas
                .resources
                .iter()
                .position(|r| r.name == name)
                .unwrap();
            post.created[i].as_ref().unwrap()
        };
        let saved = Target {
            color: resource("Work").texture.clone().unwrap(),
            depth: resource("Z").depth.clone().unwrap(),
        };
        let input = DrawInput {
            scene: &Scene::default_view(32, 16),
            geometry: None,
            draw_type: mds_mmert::bind::DRAW_OBJECT,
            controls: None,
            owner: None,
            offscreen_owner: None,
        };
        let mut turns = Vec::new();
        for color in [0xff00_ff00, 0xff00_00ff] {
            let report = post.frame_with_scene(&gpu, &main, &input, &mut |gpu, t| {
                assert_ne!(t.color, saved.color);
                assert_ne!(t.depth, saved.depth);
                assert_eq!(t.depth.format(), wgpu::TextureFormat::Depth16Unorm);
                assert_eq!(&t.read(gpu).unwrap()[..4], &[255, 0, 0, 255]);
                t.clear_turn(gpu, Some(color), 1.0, false);
                assert_eq!(&saved.read(gpu).unwrap()[..4], &[255, 0, 0, 255]);
                turns.push((t.color.clone(), t.depth.clone()));
            });
            assert!(report.skipped.is_empty(), "{:?}", report.skipped);
            let [a, r, g, b] = color.to_be_bytes();
            for target in [&saved, &main] {
                assert!(target
                    .read(&gpu)
                    .unwrap()
                    .chunks_exact(4)
                    .all(|p| p == [r, g, b, a]));
            }
        }
        assert_eq!(turns.len(), 2);
        assert_eq!(turns[0], turns[1]);

        let pmx = Pmx::read(&fs::read(common::fixtures().join("chain8.pmx")).unwrap()).unwrap();
        let model = mds_mmert::Model::from_pmx(&gpu.device, &pmx).unwrap();
        let mut body = Effect::load(&gpu, &vk, &data.join("draw.fx"), &data, (64, 32)).unwrap();
        let mut scene = Scene::default_view(64, 32);
        scene.view =
            mds_mmert::bind::look_at_lh([0.0, 4.0, 20.0], [0.0, 4.0, 0.0], [0.0, 1.0, 0.0]);
        let model_input = DrawInput {
            scene: &scene,
            geometry: Some((&model, 0)),
            ..input
        };
        let mut red_visible = || {
            assert_eq!(body.draw(&gpu, &saved, &model_input).drawn, 1);
            saved
                .read(&gpu)
                .unwrap()
                .chunks_exact(4)
                .any(|p| p == [255, 0, 0, 255])
        };
        // 作業面を深度1でクリアしても、効果のZには0.125が残っている。
        assert!(!red_visible());
        saved.clear_turn(&gpu, None, 1.0, false);
        assert!(red_visible());
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_scene_uses_the_main_viewport_when_writing_both_hdr_targets() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let (mut host, pmm, poses) = visibility::models(&gpu);
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let assignments = ["snapshot-object.fx", "snapshot-mrt.fx"]
        .map(|name| effect(&data.join(name).to_string_lossy()));
    let (pixels, errors) =
        gpu.scoped(|| draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments));
    assert!(errors.is_empty(), "{errors:?}");
    let body = &host.effects().iter().find(|l| l.owner == 0).unwrap().effect;
    let viewport = body.sas.fx.param_by_name("ViewportSize").unwrap();
    assert_eq!(body.values[viewport], [W as f32, H as f32]);
    assert!(
        pixels.chunks_exact(4).all(|p| p == [255, 255, 0, 255]),
        "{:?}",
        &pixels[..4]
    );
}
