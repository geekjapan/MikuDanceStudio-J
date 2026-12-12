use super::{Frame, Mesh, Renderer, Stage};
use crate::AccessoryDraw;

fn selected() -> bool {
    std::thread::current().name() == Some("selfshadow_30")
}

fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|x| x.to_bits()).collect()
}

pub(super) fn posed(frame: &Frame, mesh: &Mesh, materials: &[mds_skin::Material]) {
    if !selected() {
        return;
    }
    let slot = frame
        .models
        .iter()
        .position(|(m, _)| std::ptr::eq(*m, mesh))
        .unwrap();
    for (i, m) in materials.iter().enumerate() {
        eprintln!(
            "RR posed [{slot}, {i}, {}, {}]",
            m.diffuse[3].to_bits(),
            m.edge_color[3].to_bits()
        );
    }
}

pub(super) fn prepare(index_data: &[u8], ranges: &[(u32, u32)]) {
    if !selected() {
        return;
    }
    eprintln!("RR prepared {index_data:?}");
    for &(start, count) in ranges {
        eprintln!("RR range [{start}, {count}]");
    }
}

pub(super) fn upload(a: &AccessoryDraw, data: &[f32]) {
    if !selected() {
        return;
    }
    let s = a.state;
    eprintln!(
        "RR state [{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}]",
        u8::from(s.visible),
        u8::from(s.shadow_enabled),
        u8::from(s.additive_blend),
        s.parent_model,
        s.parent_bone,
        s.opacity.to_bits(),
        s.rotation[0].to_bits(),
        s.rotation[1].to_bits(),
        s.rotation[2].to_bits(),
        s.scale.to_bits(),
        s.position[0].to_bits(),
        s.position[1].to_bits(),
        s.position[2].to_bits()
    );
    eprintln!("RR world {:?}", bits(&a.world));
    eprintln!("RR upload {:?}", bits(data));
    let mesh = &a.mesh.accessory;
    for v in &mesh.vertices {
        eprintln!("RR vertex {:?}", bits(&[v.position, v.normal].concat()));
    }
    eprintln!("RR indices {:?}", mesh.indices);
    eprintln!("RR attributes {:?}", mesh.face_material);
    for t in &mesh.attribute_table {
        eprintln!(
            "RR table {:?}",
            [
                t.id,
                t.face_start,
                t.face_count,
                t.vertex_start,
                t.vertex_count
            ]
        );
    }
    for m in &mesh.materials {
        let material: Vec<_> = m
            .diffuse
            .iter()
            .chain(&m.ambient)
            .chain(&m.specular)
            .chain(&m.emissive)
            .chain(std::iter::once(&m.power))
            .map(|v| v.to_bits())
            .collect();
        eprintln!("RR material {material:?}");
    }
}

pub(super) fn begin(
    renderer: &Renderer,
    frame: &Frame,
    stage: &Stage,
    shift: [f32; 2],
    samples: u32,
) {
    if !selected() {
        return;
    }
    assert!(wgpu::PrimitiveState::default().cull_mode.is_none());
    eprintln!(
        "RR encode [{}, {}, {samples}]",
        shift[0].to_bits(),
        shift[1].to_bits()
    );
    for (slot, (&(mesh, _), key)) in frame.models.iter().zip(Renderer::keys(frame)).enumerate() {
        let res = &renderer.models[&key];
        assert_eq!(mesh.materials.len(), res.alpha.len());
        for (i, (m, alpha)) in mesh.materials.iter().zip(&res.alpha).enumerate() {
            eprintln!(
                "RR model [{slot}, {i}, {}, {}, {}, {}]",
                m.start,
                m.count,
                m.flags,
                alpha.to_bits()
            );
        }
    }
    for (slot, (a, key)) in stage
        .accessories
        .iter()
        .zip(Renderer::accessory_keys(stage))
        .enumerate()
    {
        let res = &renderer.models[&key];
        let materials = &a.mesh.accessory.materials;
        assert_eq!(materials.len(), res.alpha.len());
        for (i, (m, alpha)) in materials.iter().zip(&res.alpha).enumerate() {
            eprintln!(
                "RR accessory [{slot}, {i}, {}, {}]",
                m.diffuse[3].to_bits(),
                alpha.to_bits()
            );
        }
    }
}

pub(super) fn draw(slot: usize, mesh: &Mesh, m: &crate::mesh::Material) {
    if selected() {
        let i = mesh
            .materials
            .iter()
            .position(|item| std::ptr::eq(item, m))
            .unwrap();
        eprintln!("RR draw [{slot}, {i}, {}, {}, 1]", m.start, m.count);
    }
}
