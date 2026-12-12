//! Tests through the real vkd3d-shader 2.1 library and the two standard effects. They fail
//! when the library is missing: a skipped check is not a pass.

mod common;

use std::path::Path;

use common::vkd3d;
use mds_fx::Effect;
use mds_shader::vkd3d::Target;
use mds_shader::{backend, ctab, entry_source, reflect, spirv_fix};

fn effect(name: &str) -> Effect {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../res/assets")
        .join(name);
    Effect::parse_file(&p).unwrap()
}

/// The vkd3d input and entry point of `function` in `fx`.
fn source(fx: &Effect, function: &str) -> (String, String, String) {
    let e = fx
        .entries()
        .into_iter()
        .find(|e| e.function == function)
        .unwrap_or_else(|| panic!("no entry {function}"));
    let (src, ep) = entry_source(fx, &e).unwrap();
    (src, ep, e.profile)
}

fn has_point_size(words: &[u32]) -> bool {
    spirv_fix::disassemble(words).contains("BuiltIn PointSize")
}

#[test]
fn point_size_removal_leaves_a_module_naga_validates() {
    let vk = vkd3d();
    let fx = effect("skin_effect_sm3.fx");
    let (src, ep, profile) = source(&fx, "BufferShadow_VS");
    assert_eq!(profile, "vs_3_0");
    let bytes = vk
        .compile_hlsl(&src, "sm3", &profile, &ep, Target::SpirvBinary)
        .unwrap();
    let raw = spirv_fix::words(&bytes).unwrap();
    assert!(has_point_size(&raw), "vkd3d no longer adds PointSize");
    // Without the fix naga's WGSL and HLSL writers reject the module.
    let out = backend::translate(backend::parse_spirv(&raw, true).unwrap());
    assert!(out.wgsl.is_err() && out.hlsl.is_err());

    let (fixed, removed) = spirv_fix::strip_point_size(&raw).unwrap();
    assert!(removed && !has_point_size(&fixed));
    let out = backend::translate(backend::parse_spirv(&fixed, true).unwrap());
    let wgsl = out.wgsl.unwrap();
    out.msl.unwrap();
    out.hlsl.unwrap();
    backend::reparse_wgsl(&wgsl).unwrap();

    // A module without PointSize is returned as it was.
    let (same, removed) = spirv_fix::strip_point_size(&fixed).unwrap();
    assert!(!removed && same == fixed);
}

#[test]
fn legacy_sqrt_preserves_literal_errors_and_unrelated_instructions() {
    let vk = vkd3d();
    for profile in ["ps_2_0", "ps_3_0"] {
        let shader = |expr: &str| {
            let src = format!(
                "float x; float4 PS() : COLOR {{ return {expr}; }}
                 technique T {{ pass P {{ PixelShader = compile {profile} PS(); }} }}"
            );
            let fx = Effect::parse_bytes(Path::new("rsq.fx"), src.as_bytes()).unwrap();
            let entry = fx.entries().pop().unwrap();
            mds_shader::compile(&vk, &fx, &entry, "rsq")
        };
        let dynamic = shader("float4(sqrt(x), rsqrt(x), sqrt(-x), 1)");
        assert_eq!(
            dynamic.status,
            mds_shader::Status::Ok,
            "{:?}",
            dynamic.error
        );
        let wgsl = dynamic.outputs.unwrap().wgsl.unwrap();
        assert!(wgsl.contains("inverseSqrt(abs("), "{profile}: {wgsl}");

        for expr in ["sqrt(-0.25)", "rsqrt(-0.25)"] {
            let result = shader(expr);
            assert_eq!(result.status, mds_shader::Status::Fail, "{profile} {expr}");
            assert!(result.error.unwrap().starts_with("E5027"));
        }

        // vkd3d は奇数べきも Log2 に変換する。絶対値を取ると負の底の符号が失われる。
        let result = shader("float4(pow(x, 3), log2(x), exp2(x), 1)");
        let raw = vk
            .compile_hlsl(
                &result.source,
                "rsq",
                profile,
                &result.entry_point,
                Target::SpirvBinary,
            )
            .unwrap();
        assert_eq!(result.spirv.unwrap(), spirv_fix::words(&raw).unwrap());
    }
}

#[test]
fn ctab_names_of_buffer_shadow_ps() {
    let vk = vkd3d();
    let fx = effect("skin_effect_sm3.fx");
    let (src, ep, profile) = source(&fx, "BufferShadow_PS");
    let d3dbc = vk
        .compile_hlsl(&src, "sm3", &profile, &ep, Target::D3dBytecode)
        .unwrap();
    let c = ctab::parse(&d3dbc).unwrap();
    let names: Vec<&str> = c.iter().map(|c| c.name.as_str()).collect();
    for n in ["EgColor", "LightDir", "SpcColor", "ToonColor"] {
        assert!(names.contains(&n), "{n} missing from {names:?}");
    }
    let mut regs: Vec<String> = c.iter().map(|c| c.to_string()).collect();
    regs.sort();
    assert_eq!(
        regs,
        [
            "DefSampler=s0",
            "EgColor=c0",
            "LightDir=c2",
            "SpcColor=c3",
            "ToonColor=c1",
            "parthf=c4",
            "transp=c5"
        ]
    );

    // The table covers exactly the registers the SPIR-V of the same entry reads.
    let spv = vk
        .compile_hlsl(&src, "sm3", &profile, &ep, Target::SpirvBinary)
        .unwrap();
    let words = spirv_fix::words(&spv).unwrap();
    reflect::check_coverage(&words, &c).unwrap();
    let without_light: Vec<_> = c.iter().filter(|c| c.name != "LightDir").cloned().collect();
    let err = reflect::check_coverage(&words, &without_light).unwrap_err();
    assert!(err.contains("c2 is read and lies in 0 parameters"), "{err}");
}

#[test]
fn probe_matches_ctab_on_the_standard_effects() {
    let vk = vkd3d();
    let mut checked = 0;
    for file in ["skin_effect_sm2.fx", "skin_effect_sm3.fx"] {
        let fx = effect(file);
        for e in fx.entries() {
            let (src, ep) = entry_source(&fx, &e).unwrap();
            let r = reflect::reflect(&vk, &fx.ast, &src, file, &e.profile, &ep).unwrap();
            assert_eq!(r.source, reflect::Source::Ctab);
            let p = reflect::verify_probe(&vk, &fx.ast, &src, file, &e.profile, &ep).unwrap();
            assert_eq!(p, r.constants, "{file} {}", e.function);
            checked += 1;
        }
    }
    assert!(checked > 20);
}

#[test]
fn compile_reports_vkd3d_errors() {
    let vk = vkd3d();
    let e = vk
        .compile_hlsl(
            "float4 main() : COLOR { return nope; }",
            "bad",
            "ps_3_0",
            "main",
            Target::SpirvBinary,
        )
        .unwrap_err();
    assert!(e.code < 0);
    assert!(e.summary().starts_with('E'), "{}", e.summary());
}

#[test]
fn disassemble_lists_every_pass_in_d3d_assembly() {
    let vk = vkd3d();
    let fx = effect("skin_effect_sm3.fx");
    let text = mds_shader::disassemble(&vk, &fx, "sm3").unwrap();
    let passes: usize = fx.ast.techniques.iter().map(|t| t.passes.len()).sum();
    let count = |prefix: &str| text.lines().filter(|l| l.starts_with(prefix)).count();
    assert_eq!(count("  pass "), passes);
    assert_eq!(count("technique "), fx.ast.techniques.len());
    // Each shader state is followed by its program: the version token, then instructions.
    let states = text.lines().filter(|l| l.contains(" = compile ")).count();
    assert!(states >= 2 * passes, "{states} shader states");
    let versions = text
        .lines()
        .filter(|l| matches!(l.trim(), "vs_3_0" | "ps_3_0"))
        .count();
    assert_eq!(versions, states, "{text}");
    assert!(!text.contains("// error"), "{text}");
    assert!(text.contains("mov "), "{text}");
}

#[test]
fn disassemble_file_rejects_entry_compile_errors() {
    let vk = vkd3d();
    let path =
        std::env::temp_dir().join(format!("mds-disassemble-invalid-{}.fx", std::process::id()));
    std::fs::write(&path, "float4 main() : COLOR { return nope; } technique T { pass P { PixelShader = compile ps_3_0 main(); } }").unwrap();
    assert!(Effect::parse_file(&path).is_ok());
    let result = mds_shader::disassemble_file(&vk, &path);
    std::fs::remove_file(&path).unwrap();
    assert!(
        result.is_err(),
        "compiler failure returned a listing: {result:?}"
    );
    let error = result.unwrap_err();
    assert!(error.contains("E5005"), "{error}");
}

#[test]
fn disassemble_file_rejects_parse_errors() {
    let vk = vkd3d();
    let path =
        std::env::temp_dir().join(format!("mds-disassemble-parse-{}.fx", std::process::id()));
    std::fs::write(&path, "technique T { pass P {").unwrap();
    let result = mds_shader::disassemble_file(&vk, &path);
    std::fs::remove_file(&path).unwrap();
    assert!(result.is_err(), "{result:?}");
}
