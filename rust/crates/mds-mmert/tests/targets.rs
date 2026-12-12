//! Win64 の --mds-mme-dump で得たサンプル値を Vulkan でも検査する。
mod common;

use mds_mmert::{bind::DRAW_OBJECT, DrawInput, Effect, Gpu, Scene, Target};
use mds_shader::vkd3d::Vkd3d;
use std::fs;

const SIZE: (u32, u32) = (16, 16);

fn load(gpu: &Gpu, vk: &Vkd3d, source: &str) -> Result<Effect, mds_mmert::LoadError> {
    let dir = std::env::temp_dir().join(format!(
        "mds-mmert-targets-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("targets.fx");
    fs::write(&file, source).unwrap();
    let loaded = Effect::load(gpu, vk, &file, &dir, SIZE);
    fs::remove_dir_all(&dir).unwrap();
    loaded
}

fn frame(gpu: &Gpu, effect: &mut Effect, draws: u32) -> Vec<u8> {
    frame_at(gpu, effect, draws, SIZE)
}

fn frame_at(gpu: &Gpu, effect: &mut Effect, draws: u32, size: (u32, u32)) -> Vec<u8> {
    let scene = Scene::default_view(size.0, size.1);
    let input = DrawInput {
        scene: &scene,
        geometry: None,
        draw_type: DRAW_OBJECT,
        controls: None,
        owner: None,
        offscreen_owner: None,
    };
    let target = Target::new(gpu, size);
    let report = effect.frame(gpu, &target, &input);
    assert_eq!(
        (report.draws, report.drawn),
        (draws, draws),
        "{:?}",
        report.skipped
    );
    target.read(gpu).unwrap()
}

const EFFECT: &str = include_str!("data/targets.fx");

#[test]
fn only_auto_targets_filter_the_written_level() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let ((), errors) = gpu.scoped(|| {
        let green = [0, 255, 64, 255];
        let average = [128, 128, 64, 255];
        for (annotation, lod, filter, levels, expected) in [
            ("", 1, "POINT", 1, green),
            ("int MipLevels = 0;", 1, "POINT", 1, average),
            ("int MipLevels = 1;", 1, "POINT", 1, green),
            ("int MipLevels = 2;", 1, "POINT", 2, [0, 0, 0, 255]),
            ("int Levels = 0;", 4, "POINT", 1, average),
            ("int MipLevels = 0;", 1, "NONE", 1, green),
            ("int MipLevels = 0;", 0, "POINT", 1, green),
            ("int MipLevels = 10;", 1, "POINT", 5, [0, 0, 0, 255]),
        ] {
            let source = EFFECT
                .replace("// annotation", annotation)
                .replace("0.035,0,1", &format!("0.035,0,{lod}"))
                .replace("MipFilter = POINT", &format!("MipFilter = {filter}"));
            let mut effect = load(&gpu, &vk, &source).unwrap();
            let pixels = frame(&gpu, &mut effect, 2);
            assert_eq!(pixels[..4], expected, "{annotation} {lod} {filter}");
            assert_eq!(
                effect.created[0]
                    .as_ref()
                    .unwrap()
                    .plan_lines(&effect.sas.resources[0]),
                [format!(
                    "created texture 16x16 levels={levels} format=A8R8G8B8"
                )]
            );
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn anti_alias_resolves_the_turn_before_sampling() {
    use mds_mmert::{bind::look_at_lh, Model};
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let ((), errors) = gpu.scoped(|| {
        let pmx =
            mds_formats::pmx::Pmx::read(&fs::read(common::fixtures().join("chain8.pmx")).unwrap())
                .unwrap();
        let model = Model::from_pmx(&gpu.device, &pmx).unwrap();
        let mut drawer = load(&gpu, &vk, include_str!("data/draw.fx")).unwrap();
        let mut scene = Scene::default_view(640, 360);
        scene.view = look_at_lh([0.0, 4.0, 20.0], [0.0, 4.0, 0.0], [0.0, 1.0, 0.0]);
        let input = DrawInput {
            scene: &scene,
            geometry: Some((&model, 0)),
            draw_type: DRAW_OBJECT,
            controls: None,
            owner: None,
            offscreen_owner: Some(1),
        };
        for aa in [true, false] {
            let source = include_str!("data/anti-alias.fx")
                .replace("AntiAlias = true", &format!("AntiAlias = {aa}"));
            let mut carrier = load(&gpu, &vk, &source).unwrap();
            let turn = carrier.begin_offscreen(&gpu, 0).unwrap();
            let report = drawer.draw(&gpu, &turn, &input);
            assert_eq!(report.drawn, 1, "{:?}", report.skipped);
            let back = Target::new(&gpu, (640, 360));
            assert_eq!(carrier.frame(&gpu, &back, &input).drawn, 1);
            let pixels = back.read(&gpu).unwrap();
            assert!(pixels.chunks_exact(4).any(|p| p[0] == 255));
            assert_eq!(pixels.chunks_exact(4).any(|p| (1..255).contains(&p[0])), aa);
            assert!(pixels == turn.read(&gpu).unwrap());
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn target_formats_follow_d3d_creation_and_sampling() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let ((), errors) = gpu.scoped(|| {
        for ann in [
            "int MipLevels = -1;",
            "string Format = \"D24S8\";",
            "string Format = \"Invalid\";",
            "string Format = \"FMT_不明\";",
            "string Format = \"不明\";",
            "int MipLevels = 0; string Format = \"DXT1\";",
        ] {
            let src = EFFECT.replace("// annotation", ann);
            assert!(
                matches!(
                    load(&gpu, &vk, &src),
                    Err(mds_mmert::LoadError::Rejected(_))
                ),
                "{ann}"
            );
        }
        let rgba = [96, 159, 64, 191];
        for (fmt, actual, expected) in [
            ("A8R8G8B8", 21, rgba),
            ("DXT1", 21, rgba),
            ("YUY2", 22, [96, 159, 64, 255]),
            ("X8R8G8B8", 22, [96, 159, 64, 255]),
            ("R5G6B5", 23, [96, 159, 64, 255]),
            ("A8", 28, [0, 0, 0, 191]),
            ("L8", 50, [96, 96, 96, 255]),
            ("G16R16", 34, [96, 159, 255, 255]),
            ("A16B16G16R16", 36, rgba),
            ("D3DFMT_R32F", 114, [96, 255, 255, 255]),
            ("G16R16F", 112, [96, 159, 255, 255]),
            ("A16B16G16R16F", 113, rgba),
            ("A2R10G10B10", 35, [96, 159, 64, 170]),
        ] {
            let src = EFFECT
                .replace("// annotation", &format!("string Format = \"{fmt}\";"))
                .replace("float4(f,1-f,0.25,1)", "float4(0.375,0.625,0.25,0.75)")
                .replace("float4(c.rgb,1)", "float4(i.Tex.x<0.5 ? c.rgb : c.aaa,1)");
            let mut effect = load(&gpu, &vk, &src).unwrap();
            assert_eq!(effect.created[0].as_ref().unwrap().format, actual);
            if fmt == "DXT1" {
                assert!(effect.sas.log.contains("Warning: texture format of 'Work' was automatically adjusted: 16x16(DXT1) -> 16x16(A8R8G8B8)"));
            }
            let p = frame(&gpu, &mut effect, 2);
            assert_eq!([p[0], p[1], p[2], p[60]], expected, "{fmt}");
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn clear_invalidates_previously_sampled_mips() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let ((), errors) = gpu.scoped(|| {
        let source = EFFECT
            .replace("// annotation", "int MipLevels = 0;")
            .replace("texture2D Work", "float4 Ink = { 0.25, 0.75, 0.0, 1.0 };\ntexture2D Work")
            .replace("Pass=Read;", "Pass=Read; RenderColorTarget0=Work; ClearSetColor=Ink; Clear=Color; RenderColorTarget0=; Pass=Read;");
        let mut effect = load(&gpu, &vk, &source).unwrap();
        let pixels = frame(&gpu, &mut effect, 3);
        assert_eq!(pixels[..4], [63, 191, 0, 255]);
    });
    assert!(errors.is_empty(), "{errors:?}");
}

fn check_range(gpu: &Gpu, vk: &Vkd3d) {
    let ((), errors) = gpu.scoped(|| {
        for (format, expected) in [
            ("A16B16G16R16F", [128, 64, 159, 255]),
            ("A32B32G32R32F", [128, 64, 159, 255]),
            ("A8R8G8B8", [0, 0, 159, 255]),
            ("A16B16G16R16", [0, 0, 159, 255]),
            ("G16R16", [0, 0, 255, 255]),
            ("V8U8", [0, 64, 255, 255]),
            ("V16U16", [0, 64, 255, 255]),
            ("Q8W8V8U8", [0, 64, 159, 255]),
            ("Q16W16V16U16", [0, 64, 159, 255]),
            ("R32F", [128, 0, 255, 255]),
        ] {
            let source = EFFECT
                .replace("// annotation", &format!("string Format = \"{format}\";"))
                .replace("float4(f,1-f,0.25,1)", "float4(1.5,-0.25,0.625,1)")
                .replace("float4(c.rgb,1)", "float4(c.r-1.0,-c.g,c.b,1)");
            let mut effect = load(gpu, vk, &source).unwrap();
            let pixels = frame(gpu, &mut effect, 2);
            assert_eq!(pixels[..4], expected, "{format}");
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn float_and_signed_targets_preserve_their_ranges() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    check_range(&gpu, &vk);
}

#[test]
fn targets_work_without_optional_device_features() {
    let Some(vk) = common::vkd3d() else { return };
    let desc = wgpu::InstanceDescriptor::new_without_display_handle();
    let instance = wgpu::Instance::new(desc.with_env());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: wgpu::Features::empty(),
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .unwrap();
    let gpu = Gpu::from_device(&device, &queue, "window").with_adapter(&adapter);
    assert!(gpu.features.is_empty());
    check_range(&gpu, &vk);
}

#[test]
fn fixed_point_targets_keep_their_bit_depth() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    if !gpu.features.contains(wgpu::Features::FLOAT32_FILTERABLE) {
        eprintln!("SKIP: 16 ビット整数の補完に必要な 32 ビット浮動小数点フィルターがありません");
        return;
    }
    let ((), errors) = gpu.scoped(|| {
        // 0.5 からの差を 256 倍して 16 ビットの正規化と半精度浮動小数点を区別する。
        for (format, expected) in [
            ("V8U8", [255, 255, 255]),
            ("V16U16", [37, 37, 255]),
            ("Q8W8V8U8", [255, 255, 255]),
            ("Q16W16V16U16", [37, 37, 37]),
            ("A16B16G16R16", [36, 36, 36]),
            ("G16R16", [36, 36, 255]),
        ] {
            let source = EFFECT
                .replace("// annotation", &format!("string Format = \"{format}\";"))
                .replace(
                    "float4(f,1-f,0.25,1)",
                    "float4(0.50055,0.50055,0.50055,0.50055)",
                )
                .replace("float4(c.rgb,1)", "float4((c.rgb-0.5)*256.,1)");
            let mut effect = load(&gpu, &vk, &source).unwrap();
            let pixels = frame(&gpu, &mut effect, 2);
            assert_eq!(pixels[..3], expected, "{format}");
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn buffer_threshold_uses_the_interpolated_clip_position() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let ((), errors) = gpu.scoped(|| {
        let source = EFFECT
            .replace(
                "RenderColorTarget0=Work; Pass=Write; RenderColorTarget0=; ",
                "",
            )
            .replace("float4(c.rgb,1)", "float4(i.Tex.x < 0.75,0,0,1)");
        let mut effect = load(&gpu, &vk, &source).unwrap();
        let pixels = frame_at(&gpu, &mut effect, 1, (640, 360));
        // 境界上の補間の丸めはデバイスに依存する。Win64 と照合した環境では
        // 旧版の 360 行すべてで x=480 が右側。ビューポート補正だと 270 行が左側。
        let recorded = gpu.adapter == "llvmpipe (LLVM 20.1.2, 256 bits)|Vulkan";
        for (y, row) in pixels.chunks_exact(640 * 4).enumerate() {
            for (x, p) in row.chunks_exact(4).enumerate() {
                if recorded || x != 480 {
                    assert_eq!(p[0], if x < 480 { 255 } else { 0 }, "({x},{y})");
                }
            }
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}
