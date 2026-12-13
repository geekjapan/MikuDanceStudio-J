use mds_bullet_core::{
    collision::*,
    convex::Convex,
    gjk_epa::PenDepth,
    gjk_pair::Contact,
    math::{Basis, Transform, Vec3},
    narrowphase::*,
    shape::Shape,
    simplex::VoronoiSimplexSolver,
};

fn tr(origin: Vec3, r: i32) -> Transform {
    let basis = match r {
        1 => Basis([[0.8, -0.6, 0.], [0.6, 0.8, 0.], [0., 0., 1.]]),
        2 => Basis([[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]]),
        _ => Transform::IDENTITY.basis,
    };
    Transform { origin, basis }
}
fn query(k: i32, ra: i32, rb: i32, flag: i32, points: [Vec3; 4]) -> Vec<f32> {
    let [p, q, r, s] = points;
    let world = [tr(p, ra), tr(q, rb)];
    let half = [Vec3([1.5, 1., 0.1]), Vec3([0.8, 1.4, 0.1])];
    let plane = half.map(|half| Collider::Convex(Convex::Box2d { half }));
    let box3 = [Vec3([1.5, 1., 0.75]), Vec3([0.8, 1.4, 0.95])].map(|h| Shape::Box {
        half_extents_without_margin: h.sub(Vec3([0.04; 3])),
    });
    let mut out = vec![];
    let mut emit = |c: Contact| {
        out.extend(c.normal_on_b.0);
        out.extend(c.point_on_b.0);
        out.push(c.distance);
    };
    match k {
        0 => {
            if let Some(c) = sphere_triangle(
                p,
                0.85,
                [
                    Vec3([-2., -1., 0.]),
                    Vec3([2., -1., 0.]),
                    Vec3([0., 2., 0.]),
                ],
                world[1],
                0.02,
                flag != 0,
            ) {
                emit(c);
            }
        }
        1 => {
            if let Some(c) = sphere_box(
                p,
                0.85,
                Vec3([1.5, 1., 0.75]).sub(Vec3([0.04; 3])),
                0.04,
                world[1],
            ) {
                emit(c);
            }
        }
        2 => {
            for c in box2d_contacts(half, world) {
                emit(c);
            }
        }
        3 | 4 => {
            let shape = if k == 3 {
                Shape::Sphere { radius: 0.85 }
            } else {
                box3[1]
            };
            if let Some(hit) = gjk_convex_cast([shape, box3[0]], world, [r, s], flag as f32) {
                emit(Contact {
                    normal_on_b: hit.normal,
                    point_on_b: hit.point,
                    distance: hit.fraction,
                });
            }
        }
        5 | 6 => {
            if let PenDepth::Penetrating(hit) = minkowski_penetration(
                if k == 5 {
                    box3.map(Collider::Primitive)
                } else {
                    plane
                },
                world,
            ) {
                out.extend(hit.normal.0);
                for v in hit.witnesses {
                    out.extend(v.0);
                }
            }
        }
        7 => {
            if let Some(c) = convex_contact(
                plane,
                world,
                0.02,
                Solver::Epa,
                &mut VoronoiSimplexSolver::default(),
            ) {
                emit(c);
            }
        }
        _ => unreachable!(),
    }
    out
}

// 旧 56cc6c79 の単精度出力。各行は検査番号、2 つの姿勢、交換または侵入許容値、
// 開始・終了原点 4 組と、区切りの後に返された接触点などの f32 ビット列。
#[test]
fn native_contact_words() {
    for line in include_str!("fixtures/collision.txt").lines() {
        let (input, expected) = line.split_once('|').unwrap();
        let mut it = input.split_whitespace();
        let mut read = || it.next().unwrap().parse().unwrap();
        let [k, a, b, f] = std::array::from_fn(|_| read());
        let points = std::array::from_fn(|_| {
            Vec3(std::array::from_fn(|_| it.next().unwrap().parse().unwrap()))
        });
        let words: Vec<_> = query(k, a, b, f, points)
            .into_iter()
            .map(f32::to_bits)
            .collect();
        let expected: Vec<_> = expected
            .split_whitespace()
            .map(|w| u32::from_str_radix(w, 16).unwrap())
            .collect();
        assert_eq!(words, expected, "{input}");
    }
}

#[test]
fn coplanar_sphere_and_degenerate_triangles_are_finite() {
    let v = [
        Vec3([-1., -1., 0.]),
        Vec3([1., -1., 0.]),
        Vec3([0., 1., 0.]),
    ];
    let hit = sphere_triangle(Vec3::ZERO, 1., v, Transform::IDENTITY, 0.02, false).unwrap();
    assert_eq!(hit.distance, -1.);
    assert_eq!(hit.normal_on_b, Vec3([0., 0., 1.]));
    assert!(sphere_triangle(
        Vec3::ZERO,
        1.,
        [Vec3::ZERO; 3],
        Transform::IDENTITY,
        0.02,
        false
    )
    .is_none());
}

#[test]
fn swept_spheres_respect_motion_threshold_and_previous_hit() {
    let mut motions = [-3., 3.].map(|x| CcdMotion {
        shape: Collider::Primitive(Shape::Sphere { radius: 1. }),
        from: tr(Vec3([x, 0., 0.]), 0),
        to: Vec3([-x, 0., 0.]),
        radius: 1.,
        squared_threshold: 40.,
    });
    let mut fractions = [1., 0.1];
    assert_eq!(convex_time_of_impact(motions, &mut fractions), 1.);
    motions[0].squared_threshold = 0.;
    let hit = convex_time_of_impact(motions, &mut fractions);
    assert_eq!(hit, 1. / 3.);
    assert_eq!(fractions, [hit, 0.1]);
}
