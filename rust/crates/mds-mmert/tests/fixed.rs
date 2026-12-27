//! 旧 Win64 の object パスを単一材質の中心画素で照合する。輪郭と地面影は無効。
mod common;

use mds_formats::pmx::Pmx;
use mds_mmert::{bind::DRAW_OBJECT, host::scene, DrawInput, Effect, Model, Target};
use mds_render::Camera;
use std::path::Path;

#[test]
fn omitted_and_explicitly_cleared_stages_draw_the_selected_pass() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let size = (160, 90);
    let ((), errors) = gpu.scoped(|| {
        let path = common::fixtures().join("chain8.pmx");
        let mut pmx = Pmx::read(&std::fs::read(path).unwrap()).unwrap();
        let m = &mut pmx.materials[0];
        m.flags = 0;
        m.diffuse = [0.8, 0.56, 0.24, 1.0];
        m.ambient = [0.06, 0.11, 0.21];
        m.specular = [0.0; 3];
        let mut model = Model::from_pmx(&gpu.device, &pmx).unwrap();
        model.load_textures(&gpu, |_| None, |_| None);
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let mut effect = Effect::load(&gpu, &vk, &dir.join("fixed.fx"), &dir, size).unwrap();
        let camera = Camera {
            target: [0.0, 4.0, 0.0],
            rotation: [0.0, std::f32::consts::PI, 0.0],
            distance: -20.0,
            fov_deg: 30.0,
            orthographic: false,
        };
        let (scene, ..) = scene(
            &camera.into(),
            [0.0; 2],
            [0.625, 0.625, 0.625, -1.0, -2.0, 1.0],
            0,
            0.0,
            size,
        )
        .unwrap();
        let target = Target::new(&gpu, size);
        let mut check = |model: &Model, name: &str, x: usize, y: usize, expected: [u8; 4]| {
            target.clear_turn(&gpu, Some(0xffffffff), 1.0, false);
            let input = DrawInput {
                scene: &scene,
                geometry: Some((model, 0)),
                draw_type: DRAW_OBJECT,
                controls: None,
                owner: None,
                offscreen_owner: None,
            };
            let tech = effect
                .sas
                .techniques
                .iter()
                .position(|t| t.name == name)
                .unwrap();
            let report = effect.draw_technique(&gpu, &target, &input, tech);
            assert!(report.skipped.is_empty(), "{name}: {:?}", report.skipped);
            assert_eq!(
                report.drawn,
                match name {
                    "Ordered" => 2,
                    "Hidden" => 0,
                    _ => 1,
                },
                "{name}"
            );
            let image = target.read(&gpu).unwrap();
            let offset = (y * size.0 as usize + x) * 4;
            // 76.5 is 76 on one GPU and 77 on another.
            let near = |(a, b): (&u8, u8)| a.abs_diff(b) <= 1;
            let pixel = &image[offset..offset + 4];
            assert!(
                pixel.iter().zip(expected).all(near),
                "{name}, ({x},{y}): {pixel:?}, not {expected:?}"
            );
        };
        for (name, rgba) in [
            ("Omitted", [115, 94, 74, 255]),
            ("BothNull", [115, 94, 74, 255]),
            ("Pixel", [143, 117, 92, 255]),
            ("Vertex", [64, 128, 191, 255]),
            ("Both", [0, 128, 255, 255]),
            ("Unlit", [205, 205, 205, 255]),
            ("NoToon", [143, 117, 92, 255]),
            ("NullTexture", [143, 117, 92, 255]),
            ("MaterialAlpha", [255; 4]),
            ("MaterialRed", [26, 0, 0, 0]),
            ("MaterialRef", [26, 0, 0, 255]),
            ("ExtraUv", [0, 0, 0, 255]),
            ("RejectZero", [255; 4]),
            ("RejectAll", [255; 4]),
            ("AcceptZero", [0, 255, 0, 0]),
            ("Dot", [219, 219, 219, 255]),
            ("NoSeparate", [227, 151, 179, 191]),
            ("MaxLast", [255; 4]),
            ("AddLast", [227, 151, 179, 255]),
            ("Blend", [227, 151, 179, 255]),
            ("Cutoff", [255; 4]),
            ("Ordered", [200, 48, 104, 255]),
            ("Hidden", [255; 4]),
        ] {
            check(&model, name, 80, 49, rgba);
        }
        check(&model, "Last", 80, 49, [255; 4]);
        check(&model, "Last", 100, 49, [200, 48, 104, 255]);
        check(&model, "Screen", 2, 49, [200, 48, 104, 255]);
        check(&model, "Culled", 80, 77, [255; 4]);
        check(&model, "Projected", 80, 49, [255; 4]);
        check(&model, "Projected", 80, 77, [200, 48, 104, 255]);

        let mut png = Vec::new();
        let mut encoder = png::Encoder::new(&mut png, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[96, 224, 48, 255])
            .unwrap();
        model.load_textures(&gpu, |_| Some(png.clone()), |_| None);
        check(&model, "Material", 80, 49, [96, 224, 48, 255]);
        check(&model, "NoBase", 80, 49, [115, 94, 74, 255]);
        check(&model, "Omitted", 80, 49, [43, 83, 14, 255]);

        // 通常テクスチャを省くと第 1 段がスフィアに切り替わる。
        for (texture, mode, expected) in [
            (-1, 1, [43, 83, 14, 255]),
            (-1, 2, [211, 255, 122, 255]),
            (0, 1, [16, 73, 3, 255]),
            (0, 2, [139, 255, 62, 255]),
        ] {
            pmx.materials[0].texture = texture;
            pmx.materials[0].sphere = 0;
            pmx.materials[0].sphere_mode = mode;
            let mut sphere = Model::from_pmx(&gpu.device, &pmx).unwrap();
            sphere.load_textures(&gpu, |_| Some(png.clone()), |_| None);
            check(&sphere, "Omitted", 80, 49, expected);
        }
        // 法線を鏡面反射が見える方向に向け、COLOR0 の有無で COLOR1 の違いを確認する。
        let m = &mut pmx.materials[0];
        m.texture = -1;
        m.sphere = -1;
        m.sphere_mode = 0;
        m.specular = [0.75, 0.36, 0.23];
        m.specular_power = 2.0;
        for v in &mut pmx.vertices {
            v.normal = [0.4, 0.8, 0.45].map(|x| x / 1.0025_f32.sqrt());
        }
        let mut shine = Model::from_pmx(&gpu.device, &pmx).unwrap();
        shine.load_textures(&gpu, |_| None, |_| None);
        for (name, rgba) in [
            ("Omitted", [255, 174, 128, 255]),
            ("Highlight", [0, 0, 0, 255]),
            ("SelectSpec", [0, 0, 0, 255]),
            ("LightSum", [255, 174, 128, 255]),
            ("DisableSpec", [143, 117, 92, 255]),
            ("VertexBoth", [76, 128, 179, 255]),
            ("VertexNoSpec", [26, 26, 26, 255]),
            ("VertexSpec", [102, 204, 255, 255]),
        ] {
            check(&shine, name, 80, 49, rgba);
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn inspection_rejects_invalid_assignments_instead_of_drawing_with_defaults() {
    let Some(vk) = common::vkd3d() else { return };
    let path = std::env::temp_dir().join(format!("mds-mmert-fixed-{}.fx", std::process::id()));
    for (source, expected) in [
        ("float4 color;", "There were no techniques"),
        (
            "technique T { pass P { VertexShader=0; } }",
            "invalid VertexShader",
        ),
        (
            "technique T { pass P { PixelShader=1; } }",
            "invalid PixelShader",
        ),
        (
            "technique T { pass P { ColorOp[0]=Typo; } }",
            "invalid ColorOp",
        ),
        (
            "technique T { pass P { Texture[0]=<Missing>; } }",
            "invalid Texture",
        ),
        (
            "technique T { pass P { ColorOp[8]=Add; } }",
            "invalid ColorOp",
        ),
    ] {
        std::fs::write(&path, source).unwrap();
        let result = Effect::validate_file(&path, (160, 90), &vk);
        std::fs::remove_file(&path).unwrap();
        let Err(mds_mmert::LoadError::Rejected(message)) = result else {
            panic!("不正な指定を検出できませんでした {source} {result:?}")
        };
        assert!(message.contains(expected), "{source} {message}");
    }
}
