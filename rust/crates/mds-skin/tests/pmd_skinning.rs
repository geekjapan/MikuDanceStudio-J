//! tests/pmd_skinning_test.cpp の二つのボーンと 4099 頂点を使い、更新前のバッファの
//! 内容が結果に影響せず、エッジの色と UV が保たれることを確かめる。
use mds_formats::pmd::{Pmd, Vertex};
use mds_skin::{Mat4, Skin, View};

#[test]
fn pmd_weight_percent_edge_flag_and_repeated_updates_match_x64() {
    let mut pmd = Pmd::read(include_bytes!("../../../../tests/fixtures/rust/chain8.pmd")).unwrap();
    pmd.morphs.clear();
    pmd.bones.truncate(2);
    pmd.bones[1].position = [0.0; 3];
    pmd.vertices = (0..4099)
        .map(|i| Vertex {
            position: std::array::from_fn(|c| (i % 31 + c + 1) as f32 * 0.25),
            normal: [0.125, 0.25, 0.375],
            uv: [i as f32 * 0.125, -(i as f32) * 0.25],
            bones: [0, 1],
            weight: (i % 101) as u8,
            edge_disabled: (i % 2) as u8,
        })
        .collect();
    let mut skin = Skin::from_pmd(&pmd).unwrap();
    for (i, edge) in skin.edge.iter_mut().enumerate() {
        edge.diffuse = 0xff00_0000 | i as u32;
    }
    let mut bones = [Mat4::IDENTITY; 2];
    for c in 0..3 {
        bones[0].0[12 + c] = 4.0 * (c + 1) as f32;
        bones[1].0[5 * c] = 2.0;
        bones[1].0[12 + c] = -8.0 * (c + 1) as f32;
    }
    // 2 番目のボーンからの距離を 1 とし、旧版の試験が渡すエッジ幅 0.125 にする。
    let view = View {
        world: Mat4::IDENTITY,
        camera_position: [-8.0, -16.0, -23.0],
        camera_fov: 0.0,
        edge_scale: 0.125 / 4.5e-5,
        self_shadow: false,
    };
    skin.update(&[], &bones, &view);
    assert_eq!(skin.main.len(), 4099 * 8);
    assert_eq!(skin.edge.len(), 4099);
    for (i, vertex) in pmd.vertices.iter().enumerate() {
        let w = f32::from(vertex.weight) * 0.01;
        let main = &skin.main[i * 8..][..8];
        let edge = skin.edge[i];
        for c in 0..3 {
            let p = vertex.position[c];
            let n = vertex.normal[c];
            let a = (c + 1) as f32;
            let position = (p * 2.0 - 8.0 * a) * (1.0 - w) + (p + 4.0 * a) * w;
            let normal = (n * 2.0) * (1.0 - w) + n * w;
            let amount = if i % 2 == 0 { 0.125 } else { -0.005 };
            assert_eq!(main[c].to_bits(), position.to_bits(), "{i} / {c}");
            assert_eq!(main[3 + c].to_bits(), normal.to_bits(), "{i} / {c}");
            assert_eq!(
                edge.position[c].to_bits(),
                (position + normal * amount).to_bits(),
                "{i} / {c}"
            );
        }
        assert_eq!(
            [main[6], main[7]].map(f32::to_bits),
            vertex.uv.map(f32::to_bits)
        );
        assert_eq!(edge.diffuse, 0xff00_0000 | i as u32);
    }
    let first: Vec<_> = skin.main.iter().map(|v| v.to_bits()).collect();
    let edge = skin.edge.clone();
    for _ in 0..8 {
        skin.main.fill(f32::from_bits(0xcdcd_cdcd));
        for vertex in &mut skin.edge {
            vertex.position = [f32::NAN; 3];
        }
        skin.update(&[], &bones, &view);
        assert!(skin
            .main
            .iter()
            .map(|v| v.to_bits())
            .eq(first.iter().copied()));
        assert_eq!(skin.edge, edge);
    }
}
