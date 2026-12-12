//! Function で作る MANAGED テクスチャは、画面サイズではなく生の寸法を使う。
use mds_mme::fx::Fx;
use mds_mme::sas::{parse, Location, Sas, TexKind, BACKBUFFER};
use std::path::Path;

fn load(declarations: &str) -> Result<Sas, String> {
    let source = format!(
        "float4 Paint(float3 p:POSITION):COLOR {{ return float4(p,1); }}
        {declarations}
        technique T {{ pass P {{}} }}"
    );
    let fx = mds_fx::Effect::parse_bytes(Path::new("fill.fx"), source.as_bytes()).unwrap();
    parse(
        Fx::new(&fx),
        "fill.fx",
        &Location {
            root: Path::new("."),
            dir: String::new(),
            backbuffer: BACKBUFFER,
        },
    )
}

#[test]
fn generated_dimensions_mips_and_bindings() {
    let sas=load(r#"
        texture2D Flat < string Function="Paint"; >;
        texture CubeMap < string ResourceType="Cube"; string Function="Paint"; int Width=16; int Height=2; int Levels=3; >;
        texture3D Volume < string Function="Paint"; string Target="tx_1_0"; int3 Dimensions={4,8,32}; >;
        texture3D DefaultDepth < string Function="Paint"; int Width=2; int Height=2; >;
    "#).unwrap();
    assert_eq!(sas.resources.len(), 4);
    for (i, (kind, w, h, levels)) in [
        (TexKind::Plain, 64, 64, 7),
        (TexKind::Cube, 16, 16, 3),
        (TexKind::Volume, 4, 8, 6),
        (TexKind::Volume, 2, 2, 7),
    ]
    .into_iter()
    .enumerate()
    {
        let r = &sas.resources[i];
        assert_eq!(sas.bound[r.param], Some(i));
        let t = r.texture.unwrap();
        assert_eq!((t.kind, t.width, t.height, t.levels), (kind, w, h, levels));
        assert_eq!((t.pool, t.usage, r.default_pool), (1, 0, false));
    }
}

#[test]
fn invalid_function_or_target_rejects_effect() {
    for (annotation, code) in [
        (r#"string Function="Absent";"#, "X3501"),
        (r#"string Function="Paint"; string Target="bad";"#, "X3506"),
    ] {
        let error = load(&format!("texture2D Generated < {annotation} >;"))
            .err()
            .unwrap();
        assert!(
            error.contains(&format!(
                "failed to fill texture (parameter: 'Generated'): error {code}"
            )),
            "{error}"
        );
    }
}
