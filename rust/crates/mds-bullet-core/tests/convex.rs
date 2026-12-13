//! 56cc6c79 の形状ごとに、8方向の支持点（マージンなし・あり）、
//! 単位変換の AABB、質量 2.5 の慣性、回転と並進後の AABB を記録。
use mds_bullet_core::{
    convex::{Axis::*, Convex::*},
    math::{Basis, Transform, Vec3},
};
#[test]
fn original_shape_words() {
    let p = [
        Vec3([1., 2., 3.]),
        Vec3([-3., 0., 4.]),
        Vec3([-2., 3., -5.]),
        Vec3([0., -2., -1.]),
    ];
    let scale = Vec3([-1., 2., 0.5]);
    let balls = [(p[0], 1.), (p[1], 1.5), (p[2], 0.5), (p[3], 2.)];
    let cylinder = |axis| Cylinder { half: p[0], axis };
    let cone = |axis| Cone {
        radius: 1.,
        height: 4.,
        axis,
    };
    let capsule = |axis| Capsule {
        radius: 1.,
        height: 4.,
        axis,
    };
    let base = Box2d { half: p[0] };
    let hull = Hull { points: &p, scale };
    let cy = cylinder(Y);
    let co = cone(Y);
    let id = Transform::IDENTITY;
    let t = Transform {
        basis: Basis([[0., 1., 0.], [-1., 0., 0.], [0., 0., 1.]]),
        origin: Vec3([7., -3., 1.]),
    };
    let shapes = [
        base,
        Flat(&base),
        cylinder(X),
        cy,
        cylinder(Z),
        co,
        cone(X),
        cone(Z),
        capsule(Y),
        capsule(X),
        capsule(Z),
        MultiSphere {
            balls: &balls,
            scale: Vec3([1.; 3]),
        },
        hull,
        PointCloud { points: &p, scale },
        Simplex(&p),
        Triangle([p[0], p[1], p[2]]),
        Uniform(&hull, 1.5),
        Minkowski {
            a: &cy,
            ta: id,
            b: &co,
            tb: id,
        },
    ];
    let expected = include_str!("fixtures/convex.txt");
    assert_eq!(expected.lines().count(), shapes.len());
    let mut errors = Vec::new();
    for (s, line) in shapes.iter().zip(expected.lines()) {
        let mut values = Vec::new();
        for dir in [
            [1., 0., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [0., 0., 0.],
            [-0.0001, 0., 0.],
            [3., -4., 5.],
            [-8., -2., -3.],
            [0.6, 0.8, 0.],
        ]
        .map(Vec3)
        {
            values.extend([s.support_without_margin(dir), s.supporting_vertex(dir)]);
        }
        let (lo, hi) = s.aabb(id);
        let (a, b) = s.aabb(t);
        values.extend([lo, hi, s.inertia(2.5), a, b]);
        let mut words = line.split_whitespace();
        let name = words.next().unwrap();
        for (i, x) in values.iter().flat_map(|v| v.0).enumerate() {
            let y = u32::from_str_radix(words.next().unwrap(), 16).unwrap();
            if x.to_bits() != y {
                errors.push(format!("{name} {i}: {x} != {}", f32::from_bits(y)));
            }
        }
        assert!(words.next().is_none());
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn shape_queries_respect_each_topology() {
    let a = Vec3([0., 0., 0.]);
    let b = Vec3([1., 0., 0.]);
    let c = Vec3([0., 1., 0.]);
    let tri = Triangle([a, b, c]);
    assert_eq!(tri.edge(2), Some([c, a]));
    assert_eq!(tri.plane(0).unwrap().normal, Vec3([0., 0., 1.]));
    // btTriangleShape uses edge.cross(normal), including its signed tolerance test.
    assert!(!tri.inside(Vec3([0.25, 0.25, 0.]), 0.));
    assert!(tri.inside(Vec3([0.25, 0.25, 0.]), 0.5));
    let flat = Box2d {
        half: Vec3([1.; 3]),
    };
    assert!(flat.inside(a, 0.));
    assert!(!flat.inside(b, 0.));
    assert_eq!(
        flat.edge(11),
        Some([flat.vertex(6).unwrap(), flat.vertex(7).unwrap()])
    );
    assert_eq!(flat.edge(12), None);
    assert_eq!(Simplex(&[a, b]).edge(2), None);
    assert_eq!(Simplex(&[a, b, c, b]).edge(5), Some([c, b]));
    let hull = Hull {
        points: &[a, b, c],
        scale: Vec3([2., 1., 1.]),
    };
    assert_eq!(hull.batch_support(&[b, c]), [b.scale(2.), c]);
    let rounded = hull.hull().unwrap();
    assert_eq!(rounded.vertices.len(), 42);
    assert_eq!(rounded.indices.len(), 80 * 3);
}
