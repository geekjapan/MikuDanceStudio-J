//! 56cc6c79 の btGeometryUtil と HullLibrary で得た各配列の件数と FNV 乗算による照合値。
//! 面の XYZW、交点の XYZ、出力頂点の XYZ、インデックスを旧版の列挙順で照合する。
use mds_bullet_core::{geometry::*, math::Vec3};

fn sample(case: usize) -> Vec<Vec3> {
    let n = [1, 2, 4, 8, 12, 16, 24, 50][case % 8];
    let mut state = case as u32 + 1;
    (0..n)
        .map(|j| {
            Vec3(std::array::from_fn(|axis| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                match n {
                    8 if j & (1 << axis) != 0 => 1.,
                    8 => -1.,
                    12 if axis == 2 => 0.,
                    _ => ((state >> 20) as f32 - 2048.) / 256.,
                }
            }))
        })
        .collect()
}

fn digest(words: impl Iterator<Item = u32>) -> u32 {
    words.fold(2166136261, |h, x| (h ^ x).wrapping_mul(16777619))
}

#[test]
fn original_vertex_order_and_plane_intersections() {
    let mut failures = Vec::new();
    let expected = include_str!("geometry.txt");
    assert_eq!(expected.lines().count(), 128);
    for (case, line) in expected.lines().enumerate() {
        let points = sample(case);
        let options = HullOptions {
            max_vertices: [0, 4, 8, 4096][case / 8 % 4],
            polygons: case & 32 == 0,
            reverse_order: case & 64 != 0,
            ..Default::default()
        };
        let mut planes = Vec::new();
        let mut back = Vec::new();
        if points.len() <= 32 {
            append_planes(&points, &mut planes);
            append_vertices(&planes, &mut back);
        }
        let ph = digest(
            planes
                .iter()
                .flat_map(|p| p.normal.0.into_iter().chain([p.offset]))
                .chain(back.iter().flat_map(|p| p.0))
                .map(f32::to_bits),
        );
        let hull = if let Some(h) = convex_hull(&points, options) {
            let v = digest(
                h.vertices
                    .iter()
                    .flat_map(|p| p.0)
                    .map(f32::to_bits)
                    .chain(h.indices.iter().map(|&i| i as u32)),
            );
            format!("{} {} {v:08x}", h.vertices.len(), h.indices.len())
        } else {
            "fail".into()
        };
        let actual = format!("{} {} {ph:08x} {hull}", planes.len(), back.len());
        if actual != line {
            failures.push(format!("{case} {actual} != {line}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn parallel_planes_and_skew_lines() {
    let x = Vec3([1., 0., 0.]);
    let y = Vec3([0., 1., 0.]);
    let z = Vec3([0., 0., 1.]);
    let p = Plane {
        normal: z,
        offset: -1.,
    };
    assert_eq!(p.project(x), x.add(z));
    assert_eq!(p.intersect_line(x, y), None);
    assert_eq!(three_plane_intersection(p, p, p), None);
    assert_eq!(distance_between_lines(x, x, y, x), None);
    assert_eq!(
        distance_between_lines(x, x, y.add(z), y),
        Some((1., Vec3::ZERO, z))
    );
    assert!(!inside(&[p], z.scale(2.), 0.5));
    assert!(inside(&[p], z.scale(2.), 1.));
}

#[test]
fn merged_vertices_and_an_interior_point() {
    let mut points = sample(3);
    points.extend([Vec3::ZERO, points[0], points[1].scale(1.0001)]);
    let h = convex_hull(&points, Default::default()).unwrap();
    assert_eq!(h.vertices.len(), 8);
    assert_eq!(h.mapping[8], None);
    assert_eq!(h.mapping[0], h.mapping[9]);
    assert_eq!(h.mapping[1], h.mapping[10]);
    assert_eq!(h.vertices[h.mapping[1].unwrap()], points[10]);
    assert!(convex_hull(&[], Default::default()).is_none());
    assert!(convex_hull(&[Vec3([f32::NAN; 3])], Default::default()).is_none());
}

#[test]
fn preferred_box_directions_and_sphere_samples() {
    use mds_bullet_core::shape::Shape;
    let hull = shape_hull(Shape::Box {
        half_extents_without_margin: Vec3([1., 2., 3.]),
    })
    .unwrap();
    assert_eq!(hull.vertices.len(), 8);
    assert_eq!(hull.indices.len(), 36);
    assert_eq!(hull.mapping.len(), 48);
    let sphere = shape_hull(Shape::Sphere { radius: 2. }).unwrap();
    assert_eq!(sphere.vertices.len(), 42);
    assert_eq!(sphere.indices.len(), 240);
    assert!(shape_hull(Shape::StaticPlane {
        normal: Vec3([0., 1., 0.]),
        constant: 0.
    })
    .is_none());
}
