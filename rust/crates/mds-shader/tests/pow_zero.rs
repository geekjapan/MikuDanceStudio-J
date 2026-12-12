//! Exercise the compiler library directly, before the effect loader retries E5027.
mod common;

use mds_shader::vkd3d::Target;

#[test]
fn positive_powers_of_zero_fold_to_exact_zero() {
    let vk = common::vkd3d();
    let cases = [
        (
            "float3 c = 0; return float4(pow(c, 2.2), 1);",
            "return float4(0, 0, 0, 1);",
        ),
        (
            "float4 c = float4(0, 4, 0, 16); return pow(c, float4(0.5, 2, 0.001, 0.5));",
            "return float4(0, 16, 0, 4);",
        ),
        (
            "float2x2 c = {0, 4, 0, 16}; return float4(pow(c, 0.5));",
            "return float4(0, 2, 0, 4);",
        ),
    ];
    for target in [Target::SpirvBinary, Target::D3dBytecode] {
        for (power, literal) in cases {
            let compile = |body: &str| {
                let source = format!("float4 main() : COLOR {{ {body} }}");
                vk.compile_hlsl(&source, "pow.hlsl", "ps_3_0", "main", target)
                    .unwrap()
            };
            assert_eq!(compile(power), compile(literal), "{target:?}: {power}");
        }
    }
}

#[test]
fn legacy_shader_model_still_rejects_nonfinite_logarithms() {
    let vk = common::vkd3d();
    for target in [Target::SpirvBinary, Target::D3dBytecode] {
        for expression in ["log2(0.0)", "pow(0.0, -1.0)", "pow(0.0, 0.0)"] {
            let source = format!("float4 main() : COLOR {{ return {expression}; }}");
            let error = vk
                .compile_hlsl(&source, "pow.hlsl", "ps_3_0", "main", target)
                .unwrap_err();
            assert!(error.summary().starts_with("E5027"), "{error:?}");
        }
    }
}

#[test]
fn runtime_power_retains_the_legacy_instructions() {
    let vk = common::vkd3d();
    let source = "uniform float e; float4 main(float4 c : COLOR) : COLOR { return pow(c, e); }";
    let asm = vk
        .compile_hlsl(source, "pow.hlsl", "ps_3_0", "main", Target::D3dAsm)
        .unwrap();
    let asm = std::str::from_utf8(&asm).unwrap();
    for op in ["log", "mul", "exp"] {
        assert!(
            asm.lines()
                .any(|line| line.split_whitespace().next() == Some(op)),
            "missing {op} in {asm}"
        );
    }
}
