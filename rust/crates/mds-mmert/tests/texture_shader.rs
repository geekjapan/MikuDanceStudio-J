//! 生成後に TEXTUREVALUE から取り出したテクセルを D3DX の値と照合する。
mod common;

use mds_mmert::Effect;
use std::fs;

#[test]
fn generated_texture_supplies_position_and_pixel_size() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let dir = std::env::temp_dir().join(format!("mds-mmert-fill-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let fx = dir.join("generate.fx");
    fs::write(
        &fx,
        r#"
        float4 Paint(float3 p:POSITION,float3 s:PSIZE):COLOR {return float4(p.x,s.y,0,1);}
        texture2D Source < string Function="Paint"; int Width=2; int Height=2; >;
        float4 Samples[4] : TEXTUREVALUE < string TextureName="Source"; >;
        technique T {pass P {}}
    "#,
    )
    .unwrap();
    let mut effect = Effect::load(&gpu, &vk, &fx, &dir, (800, 600)).unwrap();
    effect.tick_animes(&gpu, 0.0);
    let samples = effect.sas.fx.param_by_name("Samples").unwrap();
    assert_eq!(
        effect.values[samples]
            .iter()
            .map(|x| (x * 255.0).round() as u8)
            .collect::<Vec<_>>(),
        [64, 128, 0, 255, 191, 127, 0, 255, 64, 128, 0, 255, 191, 127, 0, 255]
    );
    fs::remove_dir_all(dir).unwrap();
}
