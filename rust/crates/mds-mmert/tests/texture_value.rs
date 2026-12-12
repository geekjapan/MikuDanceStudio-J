//! tests/mme_anime_timeline_test.cpp の固定ビット列を DDS として読み込む。
//! 赤と青を交換したテクスチャが TEXTUREVALUE として取得できるまで確かめる。
mod common;

use mds_mmert::Effect;
use std::fs;

fn dds(red_high: bool) -> Vec<u8> {
    let mut bytes = vec![0u8; 128];
    bytes[..4].copy_from_slice(b"DDS ");
    let (red, blue) = if red_high {
        (0x3ff00000, 0x3ff)
    } else {
        (0x3ff, 0x3ff00000)
    };
    for (offset, value) in [
        (4, 124u32),
        (8, 0x100f),
        (12, 2),
        (16, 1),
        (20, 4),
        (76, 32),
        (80, 0x41),
        (88, 32),
        (92, red),
        (96, 0xffc00),
        (100, blue),
        (104, 0xc0000000),
        (108, 0x1000),
    ] {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    let pixel = (2u32 << 30) | (769 << 20) | (513 << 10) | 257;
    bytes.extend(pixel.to_le_bytes());
    bytes.extend(0xffffffffu32.to_le_bytes());
    bytes
}

#[test]
fn dds_masks_and_padded_rows_are_read_as_rgba() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let dir = std::env::temp_dir().join(format!("mds-mmert-ten-bit-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let fx = dir.join("read.fx");
    fs::write(
        &fx,
        r#"
        texture2D Source < string ResourceName = "source.dds"; >;
        float4 Samples[3] : TEXTUREVALUE < string TextureName = "Source"; >;
        technique T {pass P {}}
    "#,
    )
    .unwrap();
    let ((), errors) = gpu.scoped(|| {
        for red_high in [true, false] {
            fs::write(dir.join("source.dds"), dds(red_high)).unwrap();
            let mut effect = Effect::load(&gpu, &vk, &fx, &dir, (64, 64)).unwrap();
            let samples = effect.sas.fx.param_by_name("Samples").unwrap();
            effect.values[samples].fill(-1.0);
            effect.tick_animes(&gpu, 0.0);
            let (r, b) = if red_high {
                (769.0, 257.0)
            } else {
                (257.0, 769.0)
            };
            assert_eq!(
                effect.values[samples],
                [
                    r / 1023.0,
                    513.0 / 1023.0,
                    b / 1023.0,
                    2.0 / 3.0,
                    1.0,
                    1.0,
                    1.0,
                    1.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0
                ]
            );
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
    fs::remove_dir_all(dir).unwrap();
}

/// tests/mme_anime_recovery_test.cpp の同時刻の再選択。GPU の画素も
/// TEXTUREVALUE で読み、同一デバイスのコマ送りではテクスチャを作り直さない。
#[test]
fn reloading_gif_and_apng_invalidates_the_frame_and_reuses_the_new_texture() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let dir = std::env::temp_dir().join(format!("mds-mmert-anime-reset-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let fx = dir.join("read.fx");
    let ((), errors) = gpu.scoped(|| {
        for file in ["blink.gif", "blink.png"] {
            fs::copy(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/data")
                    .join(file),
                dir.join(file),
            )
            .unwrap();
            fs::write(
                &fx,
                format!(
                    r#"
                texture Source : ANIMATEDTEXTURE < string ResourceName = "{file}"; >;
                float4 Sample[1] : TEXTUREVALUE < string TextureName = "Source"; >;
                technique T {{pass P {{}}}}
            "#
                ),
            )
            .unwrap();
            let load = || Effect::load(&gpu, &vk, &fx, &dir, (64, 64)).unwrap();
            let mut first = load();
            first.tick_animes(&gpu, 0.0);
            let old = first.animes[0].texture.clone();
            drop(first);
            let mut effect = load();
            let sample = effect.sas.fx.param_by_name("Sample").unwrap();
            let texture = effect.animes[0].texture.clone();
            assert_ne!(old, texture);
            assert_eq!(effect.animes[0].shown, None);
            for (time, frame, pixel) in [
                (0.0, 0, [0.0, 0.0, 0.0, 0.0]),
                (0.11, 1, [1.0, 0.0, 0.0, 1.0]),
                (0.11, 1, [0.0, 1.0, 0.0, 1.0]),
                (0.0, 0, [0.0, 1.0, 0.0, 1.0]),
                (0.0, 0, [1.0, 0.0, 0.0, 1.0]),
            ] {
                effect.tick_animes(&gpu, time);
                assert_eq!(effect.values[sample], pixel, "{file} at {time}");
                assert_eq!(effect.animes[0].shown, Some(frame));
                assert_eq!(effect.animes[0].texture, texture);
            }
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
    fs::remove_dir_all(dir).unwrap();
}
