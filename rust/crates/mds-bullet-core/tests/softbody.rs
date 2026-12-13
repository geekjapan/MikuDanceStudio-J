use mds_bullet_core::{math::Vec3, shape::Shape, softbody::SparseSdf};
use std::fmt::Write;

#[test]
fn sdf_interpolation_eviction_and_collisions() {
    let mut field = SparseSdf::<3>::new(1);
    let shapes = [
        Shape::Sphere { radius: 0.625 },
        Shape::Box {
            half_extents_without_margin: Vec3([0.5, 0.75, 1.0].map(|v| v - 0.04)),
        },
        Shape::CapsuleY {
            radius: 0.3,
            half_height: 0.4,
        },
    ];
    let mut out = String::new();
    for (i, shape) in shapes.into_iter().enumerate() {
        for j in -7..=7 {
            let p = Vec3([
                j as f32 * 0.137,
                (j % 3) as f32 * 0.281,
                (j % 4) as f32 * -0.169,
            ]);
            let sample = field.evaluate(p, i as u64, shape, 0.045);
            let [x, y, z] = sample.normal.0.map(f32::to_bits);
            writeln!(
                out,
                "{i} {j} {:08x} {x:08x} {y:08x} {z:08x} {} {} {}",
                sample.distance.to_bits(),
                field.cell_count,
                field.queries,
                field.probes
            )
            .unwrap();
        }
    }
    writeln!(out, "remove {}", field.remove_references(0)).unwrap();
    writeln!(out, "after {}", field.cell_count).unwrap();
    for i in 1..=4 {
        field.garbage_collect(1);
        let sample = field.evaluate(Vec3([0.125, 0.375, -0.25]), 1, shapes[1], 0.0);
        writeln!(
            out,
            "gc {i} {} {} {} {:08x}",
            field.cell_count,
            field.queries,
            field.probes,
            sample.distance.to_bits()
        )
        .unwrap();
    }
    assert_eq!(out, include_str!("fixtures/softbody-sdf.txt"));
    field.reset();
    assert_eq!((field.cell_count, field.queries, field.probes), (0, 1, 1));
}

#[test]
fn sdf_cached_custom_shape_and_negative_cell_boundaries() {
    let mut field = SparseSdf::<3>::default();
    field.set_voxel_size(0.5);
    let mut samples = 0;
    let first = field.evaluate_with(Vec3([-1.5, 0.0, 1.5]), 11, 0.125, |p| {
        samples += 1;
        p.0[0] - p.0[2]
    });
    assert_eq!(samples, 64);
    assert_eq!(first.distance, -3.125);
    let second = field.evaluate_with(Vec3([-1.25, 0.5, 1.5]), 11, 0.0, |_| {
        panic!("cell not retained")
    });
    assert_eq!(second.distance, -2.75);
    assert_eq!(first.normal, second.normal);
    assert_eq!(field.remove_references(11), 1);
}
