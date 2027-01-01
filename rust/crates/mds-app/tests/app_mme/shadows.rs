//! 旧 Win64 の --mds-mme-dump で観測した描画順、手法の選択、影の色を照合する。
use super::{check_index, check_parameter, effect_scene, read_png, shadow_probe, shadow_project};
use mds_formats::{pmm::Pmm, pmx::Pmx};
use std::fs;
use std::path::Path;

const FX: &str = include_str!("shadows.fx");
const MODEL_ALPHA: &str = "0.649999976";

fn project(dir: &Path, owner: &str) -> Pmm {
    let fx = dir.join("probes.fx");
    fs::write(&fx, FX).unwrap();
    let mut pmm = shadow_project(dir, owner, &fx);
    pmm.timeline.edit_mode = 2;
    pmm.view.ground_grid = 0;
    pmm.view.ground_shadow = 1;
    for model in &mut pmm.models {
        model.edge_scale = 8.0;
    }
    pmm
}

fn signals(dir: &Path, pmm: &Pmm, expected: [i32; 3]) {
    shadow_probe(dir, pmm, &["0"]);
    for (name, index) in ["Ground", "Edge", "Depth"].into_iter().zip(expected) {
        check_index(dir, 0, name, index);
    }
}

fn ground_color(dir: &Path, alpha: &str) {
    check_parameter(
        dir,
        0,
        &format!("param GroundColor GROUNDSHADOWCOLOR 1 3 1x4x0 0.625 0.625 0.625 {alpha}"),
    );
}

fn area(pixels: &[u8], color: [u8; 3]) -> usize {
    pixels.chunks_exact(4).filter(|p| p[..3] == color).count()
}

#[test]
fn models_and_accessories_project_onto_the_same_stencil() {
    let Some(dir) = effect_scene("projected") else {
        return;
    };
    for owner in ["Pmd0", "Pmd1", "Acs0"] {
        let pmm = project(&dir, owner);
        let accessory = owner == "Acs0";
        signals(&dir, &pmm, if accessory { [1, -1, -1] } else { [1, 1, 1] });
        ground_color(
            &dir,
            if accessory {
                "0.699999988"
            } else {
                MODEL_ALPHA
            },
        );
        let pixels = read_png(&dir.join("shadow-0.png"));
        let red = area(&pixels, [255, 0, 0]);
        let green = area(&pixels, [0, 255, 0]);
        let blue = area(&pixels, [0, 0, 255]);
        // 床自身の投影は PMD の影を覆う。PMX の影は床からはみ出す。
        match owner {
            "Pmd0" => assert!(red > 1500 && green > 5000 && blue > 10),
            "Pmd1" => assert!(red < 500 && green > 5000 && blue > 10),
            _ => assert!(red > 25_000 && blue == 0),
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn programmable_passes_inherit_legacy_alpha_blending() {
    let Some(dir) = effect_scene("passes-alpha") else {
        return;
    };
    let pmm = project(&dir, "Pmd0");
    let draw = |fx: &str| {
        fs::write(dir.join("probes.fx"), fx).unwrap();
        signals(&dir, &pmm, [1, 1, 1]);
        read_png(&dir.join("shadow-0.png"))
    };
    for (shader, opaque, translucent) in [
        ("Red", "float4(1, 0, 0, 1)", "float4(1, 0, 0, 0.65)"),
        ("Green", "float4(0, 1, 0, 1)", "float4(0, 1, 0, 0.65)"),
        ("Blue", "float4(0, 0, 1, 1)", "float4(0, 0, 1, 0.65)"),
    ] {
        let source = FX.replace(opaque, translucent);
        let pass = format!("pass P {{ VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 {shader}(); }}");
        let inherited = draw(&source);
        let separate = draw(&source.replace(
            &pass,
            &pass.replace("pass P {", "pass P { SeparateAlphaBlendEnable = true; BlendOpAlpha = Add; SrcBlendAlpha = One; DestBlendAlpha = Zero;"),
        ));
        assert!(
            inherited == separate,
            "{shader}: D3DX9 keeps the host alpha MAX"
        );
        assert!(inherited.chunks_exact(4).all(|pixel| pixel[3] == 255));

        let disabled = draw(&source.replace(
            &pass,
            &pass.replace("pass P {", "pass P { SeparateAlphaBlendEnable = false;"),
        ));
        let mut changed = 0;
        for (default, ordinary) in inherited.chunks_exact(4).zip(disabled.chunks_exact(4)) {
            assert_eq!(default[..3], ordinary[..3]);
            if default[3] != ordinary[3] {
                assert!(ordinary[3] < default[3]);
                changed += 1;
            }
        }
        assert!(changed > 0, "{shader} alpha override did not affect pixels");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn pmx_flags_and_alpha_gate_each_pass_independently() {
    let Some(dir) = effect_scene("shadow-flags") else {
        return;
    };
    let pmm = project(&dir, "Pmd0");
    let file = dir.join("chain8.pmx");
    let source = Pmx::read(&fs::read(&file).unwrap()).unwrap();
    for (off, edge, diffuse, expected) in [
        (0x02, 1.0, 1.0, [-1, 1, 1]),
        (0x04, 1.0, 1.0, [1, 1, -1]),
        (0x10, 1.0, 1.0, [1, -1, 1]),
        (0, 0.0, 1.0, [-1, 1, -1]),
        (0, 1.0, 0.0, [1, 1, 1]),
        (0, 1.0, 0.98, [1, 1, -1]),
    ] {
        let mut model = source.clone();
        for material in &mut model.materials {
            material.flags &= !off;
            material.edge_color[3] = edge;
            material.diffuse[3] = diffuse;
        }
        fs::write(&file, model.write().unwrap()).unwrap();
        signals(&dir, &pmm, expected);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn edge_color_uses_the_first_indexed_vertex_in_fixed_function_mode() {
    let Some(dir) = effect_scene("shadow-color") else {
        return;
    };
    let mut pmm = project(&dir, "Pmd0");
    let file = dir.join("chain8.pmx");
    let mut model = Pmx::read(&fs::read(&file).unwrap()).unwrap();
    model.materials[0].edge_color = [0.25, 0.75, 0.5, 0.45];
    fs::write(&file, model.write().unwrap()).unwrap();
    for (master, mode, edge, alpha) in [
        (1, 1, "0.25 0.75 0.5 0.449999988", MODEL_ALPHA),
        (1, 0, "0.498039246 0.749019623 0.247058839 1", MODEL_ALPHA),
        (
            0,
            1,
            "0.498039246 0.749019623 0.247058839 0.447058856",
            "0.29058826",
        ),
    ] {
        pmm.self_shadow_mode = master;
        pmm.self_shadow.heads_mut()[0].mode = mode;
        shadow_probe(&dir, &pmm, &["0"]);
        ground_color(&dir, alpha);
        check_parameter(
            &dir,
            0,
            &format!("param EdgeColor EDGECOLOR 1 3 1x4x0 {edge}"),
        );
    }
    // shadow の手法を外しても、標準描画の地面影は同じ頂点アルファを使う。
    pmm.accessories[0].state.shadow = 0;
    pmm.accessories[0].keys.heads_mut()[0].shadow = 0;
    fs::write(
        dir.join("probes.fx"),
        FX.replace("MmdPass = \"shadow\"", "MmdPass = \"object\""),
    )
    .unwrap();
    shadow_probe(&dir, &pmm, &["0"]);
    ground_color(&dir, "0.29058826");
    let pixels = read_png(&dir.join("shadow-0.png"));
    assert!(area(&pixels, [227; 3]) > 2000 && area(&pixels, [193; 3]) > 2000);
    pmm.physics.projected_shadow_blend = 0;
    shadow_probe(&dir, &pmm, &["0"]);
    let opaque = read_png(&dir.join("shadow-0.png"));
    assert!(
        opaque
            .chunks_exact(4)
            .filter(|pixel| pixel[3] == 166)
            .count()
            > 2000
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn disabling_outlines_keeps_both_shadows_and_pass_blend_overrides() {
    let Some(dir) = effect_scene("shadow-suppression") else {
        return;
    };
    let mut pmm = project(&dir, "Pmd0");
    for (width, post, edge) in [(0.0, 0, -1), (-1.0, 0, -1), (8.0, 2, 1), (8.0, 1, -1)] {
        pmm.models[0].edge_scale = width;
        pmm.models[0].post_load = post;
        signals(&dir, &pmm, [1, edge, 1]);
    }
    let file = dir.join("shadow-0.png");
    assert!(area(&read_png(&file), [0, 255, 0]) < 500);
    fs::write(
        dir.join("probes.fx"),
        FX.replace("pass P {", "pass P { DestBlend=InvSrcAlpha;"),
    )
    .unwrap();
    signals(&dir, &pmm, [1, -1, 1]);
    assert!(area(&read_png(&file), [0, 255, 0]) > 5000);
    pmm.light_state[4] = 1.0;
    pmm.light.heads_mut()[0].direction[1] = 1.0;
    signals(&dir, &pmm, [-1, -1, 1]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn zplot_changes_the_standard_receivers_even_without_an_object_technique() {
    let Some(dir) = effect_scene("zplot-color") else {
        return;
    };
    let mut pmm = project(&dir, "Pmd0");
    pmm.view.ground_shadow = 0;
    let zplot = format!(
        "{}{}",
        &FX[..FX.find("technique Body").unwrap()],
        &FX[FX.find("technique ZPlot").unwrap()..]
    );
    let draw = |color: &str| {
        fs::write(
            dir.join("probes.fx"),
            zplot.replace("float4(0, 0, 0, 1)", color),
        )
        .unwrap();
        signals(&dir, &pmm, [-1, -1, 1]);
        let pixels = read_png(&dir.join("shadow-0.png"));
        (area(&pixels, [92; 3]), area(&pixels, [147; 3]))
    };
    let near = draw("float4(0, 0, 0, 1)");
    let far = draw("float4(1, 1, 1, 1)");
    assert!(
        near.0 > far.0 + 300 && near.1 > far.1 + 3000,
        "{near:?} {far:?}"
    );
    fs::remove_dir_all(dir).unwrap();
}

fn light_scale(dir: &Path, frame: u32) -> f32 {
    let probe = fs::read_to_string(dir.join(format!("shadow-{frame}.mme.txt"))).unwrap();
    probe
        .lines()
        .find(|s| s.starts_with("param LV "))
        .unwrap()
        .split_ascii_whitespace()
        .nth(6)
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn turning_off_self_shadow_preserves_the_last_light_matrix() {
    let Some(dir) = effect_scene("shadow-last") else {
        return;
    };
    let mut pmm = project(&dir, "Pmd0");
    pmm.settings.options[0] = 1;
    pmm.appearance.follow_camera = 1;
    let next = pmm.self_shadow.heads()[0].next;
    let key = pmm.self_shadow.get_mut(next).unwrap();
    key.frame = 2;
    key.mode = 0;
    for (split, scale) in [(0, 4.0), (1, 1.0)] {
        pmm.physics.accessory_render_order = split;
        shadow_probe(&dir, &pmm, &["1", "2"]);
        let active = light_scale(&dir, 1);
        assert!((active + 0.020526089).abs() < 1.0e-5);
        assert!((light_scale(&dir, 2) - scale * active).abs() < 1.0e-5);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn offscreen_and_script_external_draw_shadows_without_replaying_zplot() {
    let Some(dir) = effect_scene("shadow-targets") else {
        return;
    };
    let mut pmm = project(&dir, "Pmd1");
    let post = fs::read_to_string(dir.join("mmegold/post.fx")).unwrap();
    let capture = r#"
        texture Capture : OFFSCREENRENDERTARGET <
            float2 ViewportRatio = { 1.0, 1.0 };
            string Format = "A8R8G8B8";
            float4 ClearColor = { 0.125, 0.75, 0.375, 1.0 };
            float ClearDepth = 1.0;
            string DefaultEffect = "self=hide; chain8.pmx=child.fx; *=hide;";
        >;
        sampler2D WorkSamp = sampler_state { texture = <Capture>;"#;
    let offscreen = post.replace(
        "sampler2D WorkSamp = sampler_state { texture = <Work>;",
        capture,
    );
    fs::write(dir.join("child.fx"), FX).unwrap();
    fs::write(dir.join("probes.fx"), offscreen).unwrap();
    signals(&dir, &pmm, [1, 1, -1]);
    fs::write(dir.join("probes.fx"), post).unwrap();
    let file = dir.join("shadow.emm");
    let mut mapping = fs::read_to_string(&file).unwrap();
    mapping.push_str(&format!("Pmd0 = {}\n", dir.join("child.fx").display()));
    fs::write(file, mapping).unwrap();
    signals(&dir, &pmm, [1, 1, 1]);
    pmm.view.ground_shadow = 0;
    signals(&dir, &pmm, [-1, 1, 1]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn additive_standard_models_keep_the_other_models_effect() {
    let Some(dir) = effect_scene("mixed-standard-blend") else {
        return;
    };
    for (owner, standard) in [("Pmd0", 1), ("Pmd1", 0)] {
        let mut pmm = project(&dir, owner);
        pmm.view.ground_shadow = 0;
        let mut draw = |flag| {
            pmm.models[standard].post_load = flag;
            shadow_probe(&dir, &pmm, &["0"]);
            let px = read_png(&dir.join("shadow-0.png"));
            (area(&px, [255; 3]), area(&px, [0, 255, 0]))
        };
        let normal = draw(0);
        let added = draw(1);
        // 旧 Win64 では白が 6,184 / 6,852 画素増え、緑の物体は変化しない。
        assert!(added.0 > normal.0 + 5000, "{owner} {normal:?} {added:?}");
        assert!(normal.1 > 5000);
        assert_eq!(normal.1, added.1);
        assert_eq!(draw(2), normal);
    }
    fs::remove_dir_all(dir).unwrap();
}
