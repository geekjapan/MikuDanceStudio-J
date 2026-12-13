use mds_bullet_core::{
    dbvt::DbvtPolicy,
    discrete_collision_world::DiscreteCollisionWorld,
    math::{Basis, Quat, Transform, Vec3},
    raycast::*,
    world_objects::{BodyDesc, Pose},
    MmdWorld,
};

fn tr(x: f32, y: f32, z: f32) -> Transform {
    Transform {
        origin: Vec3([x, y, z]),
        ..Transform::IDENTITY
    }
}
fn desc(shape_kind: i32) -> BodyDesc {
    BodyDesc {
        shape_kind,
        shape_params: [
            [1.25, 0., 0., 0.],
            [1.5, 1., 0.75, 0.],
            [0.75, 2., 0., 0.],
            [0., 1., 0., -0.25],
        ][shape_kind as usize],
        mass: 0.,
        pose: Pose {
            position: Vec3([0., 6. - 4. * shape_kind as f32, 0.]),
            rotation: Quat([0., 0., 0., 1.]),
        },
        kinematic: false,
        linear_damping: 0.,
        angular_damping: 0.,
        restitution: 0.,
        friction: 0.5,
        filter: Some([1 << shape_kind, -1]),
    }
}
fn world() -> DiscreteCollisionWorld {
    let mut w = DiscreteCollisionWorld::public(DbvtPolicy::GenericReference);
    for i in 0..4 {
        w.create_body(desc(i)).unwrap();
    }
    w
}
// 56cc6c79 の btCollisionWorld と btSubsimplexConvexCast の単精度出力。
// 各行は形状・フラグ・姿勢・両端点に続き、miss または物体・部品・三角形番号と
// fraction・法線・交点のビット列。物体番号はワールド外で 0、ワールド内で 1 始まり。
fn check<B>(hit: RayHit<B>, id: i32, expected: &str) {
    let [part, index] = hit.triangle.unwrap_or([-1, -1]);
    let mut result = format!("{id} {part} {index}");
    for x in [hit.fraction]
        .into_iter()
        .chain(hit.normal.0)
        .chain(hit.point.0)
    {
        use std::fmt::Write;
        write!(result, " {:x}", x.to_bits()).unwrap();
    }
    assert_eq!(result, expected);
}
#[test]
fn native_hits() {
    let w = world();
    let shapes = w.objects().data();
    let [a, b, c, d] = [
        Vec3([-2., 0., -2.]),
        Vec3([2., 0., -2.]),
        Vec3([2., 0., 2.]),
        Vec3([-2., 0., 2.]),
    ];
    let triangles = [
        Triangle {
            vertices: [a, b, c],
            part: 0,
            index: 0,
        },
        Triangle {
            vertices: [c, d, a],
            part: 0,
            index: 1,
        },
    ];
    let children = [
        (tr(0., -1., 0.), RayShape::Primitive(shapes[1].shape)),
        (tr(1., 2., 0.), RayShape::Primitive(shapes[0].shape)),
    ];
    for line in include_str!("fixtures/raycast.txt").lines() {
        let mut it = line.split_whitespace();
        let k: usize = it.next().unwrap().parse().unwrap();
        let flags: i16 = it.next().unwrap().parse().unwrap();
        let t = it.next().unwrap() == "1";
        let mut v = || Vec3(std::array::from_fn(|_| it.next().unwrap().parse().unwrap()));
        let from = v();
        let to = v();
        let transform = if t {
            Transform {
                origin: Vec3([0.25, -0.5, 0.75]),
                basis: Basis([[0., 1., 0.], [-1., 0., 0.], [0., 0., 1.]]),
            }
        } else {
            Transform::IDENTITY
        };
        let mut ray = Ray::new(from, to);
        ray.filter_backfaces = flags & 1 != 0;
        ray.keep_unflipped_normal = flags & 2 != 0;
        let expected = it.collect::<Vec<_>>().join(" ");
        if k == 8 {
            let hit = w.ray_test(from, to, [1, flags]);
            assert_eq!(hit.is_none(), expected == "miss", "{line}");
            if let Some(hit) = hit {
                check(
                    hit,
                    w.objects().index(hit.body).unwrap() as i32 + 1,
                    &expected,
                );
            }
            continue;
        }
        let hit = if k == 9 {
            let a = ConvexMotion {
                support: &|dir| shapes[0].shape.supporting_vertex(dir).unwrap(),
                from: Transform {
                    origin: from,
                    ..Transform::IDENTITY
                },
                to,
            };
            let b = ConvexMotion {
                support: &|dir| shapes[1].shape.supporting_vertex(dir).unwrap(),
                from: transform,
                to: Vec3([0., 1., 0.]),
            };
            subsimplex_convex_cast(a, b, flags as f32)
        } else {
            let shape = match k {
                4 => RayShape::Triangles(&triangles),
                5 => RayShape::Compound(&children),
                _ => RayShape::Primitive(shapes[k].shape),
            };
            ray.ray_test_single(shape, transform)
        };
        assert_eq!(hit.is_none(), expected == "miss", "{line}");
        if let Some(hit) = hit {
            check(hit, 0, &expected);
        }
    }
}

const FROM: Vec3 = Vec3([0., 10., 0.]);
const TO: Vec3 = Vec3([0., -10., 0.]);

#[test]
fn all_hits_limit_and_masks() {
    let w = world();
    let mut ids = vec![];
    w.ray_test_with(Ray::new(FROM, TO), [1, -1], |h| {
        ids.push(w.objects().index(h.body).unwrap());
        1.
    });
    ids.sort_unstable();
    // 平面中央の共有辺では両方の三角形がヒットする。
    assert_eq!(ids, [0, 1, 2, 3, 3]);
    let mut calls = 0;
    w.ray_test_with(Ray::new(FROM, TO), [1, -1], |_| {
        calls += 1;
        0.
    });
    assert_eq!(calls, 1);
    for filter in [[0, -1], [1, 0]] {
        assert!(w.ray_test(FROM, TO, filter).is_none());
    }
    assert!(w.ray_test(TO, TO, [1, -1]).is_none());
    assert!(w.ray_test(FROM, Vec3([f32::NAN; 3]), [1, -1]).is_none());
    let sphere = w.objects().data()[0].shape;
    let support = |dir| sphere.supporting_vertex(dir).unwrap();
    let hit = Ray::new(FROM, TO)
        .ray_test_single(RayShape::Convex(&support), tr(0., 6., 0.))
        .unwrap();
    assert_eq!(
        w.ray_test(FROM, TO, [1, -1]).unwrap().fraction,
        hit.fraction
    );
}

#[test]
fn mmd_swap_remove_and_generation() {
    for mut w in [MmdWorld::default(), MmdWorld::with_ray_acceleration()] {
        let floor = w.ray_test(FROM, TO, [1, i16::MIN]).unwrap();
        assert_eq!(floor.fraction, 0.5);
        assert!(w.remove_body(floor.body).is_err());
        let sphere = w.create_body(desc(0), 0).unwrap();
        let cube = w.create_body(desc(1), 0).unwrap();
        let nearest = |w: &MmdWorld| w.ray_test(FROM, TO, [1, -1]).unwrap().body;
        assert_eq!(nearest(&w), sphere);
        w.remove_body(sphere).unwrap();
        assert_eq!(nearest(&w), cube);
        let replacement = w.create_body(desc(0), 0).unwrap();
        assert_ne!(replacement, sphere);
        assert_eq!(nearest(&w), replacement);
    }
}

// 56cc6c79 の btCollisionWorld::convexSweepTest。acosf, sinf, cosf は
// mds-crtmath の UCRT 互換実装を使用。入力 | DBVT | SAP 高速化あり | SAP 高速化なし。
#[test]
fn native_sweep_worlds() {
    use mds_bullet_core::{
        continuous::{ConvexShape, Sweep},
        shape::Shape,
    };
    let w = world();
    let mut sap = [MmdWorld::with_ray_acceleration(), MmdWorld::default()];
    let ids = sap
        .each_mut()
        .map(|s| [0, 1, 2].map(|i| s.create_body(desc(i), 0).unwrap()));
    for line in include_str!("fixtures/world-sweep.txt").lines() {
        let mut sections = line.split(" | ");
        let mut it = sections.next().unwrap().split_whitespace();
        let k: usize = it.next().unwrap().parse().unwrap();
        let flags: i16 = it.next().unwrap().parse().unwrap();
        let mut v = || Vec3(std::array::from_fn(|_| it.next().unwrap().parse().unwrap()));
        let from = Transform {
            origin: v(),
            ..Transform::IDENTITY
        };
        let to = Transform {
            origin: v(),
            basis: if k >= 3 {
                Basis([[0.8, -0.6, 0.], [0.6, 0.8, 0.], [0., 0., 1.]])
            } else {
                Basis::IDENTITY
            },
        };
        let shape = match k % 3 {
            0 => Shape::Sphere { radius: 0.5 },
            1 => Shape::Box {
                half_extents_without_margin: Vec3([0.6, 0.3, 0.5]).sub(Vec3([0.04; 3])),
            },
            _ => Shape::CapsuleY {
                radius: 0.25,
                half_height: 0.375,
            },
        };
        let sweep = Sweep {
            from,
            to,
            shape: ConvexShape::Primitive(shape),
        };
        let mut check_hit = |hit: Option<RayHit>, id: &dyn Fn(RayHit) -> i32| {
            let expected = sections.next().unwrap();
            assert_eq!(hit.is_none(), expected == "miss", "{line}");
            if let Some(hit) = hit {
                check(hit, id(hit), expected);
            }
        };
        check_hit(w.convex_sweep_test(sweep, [1, flags], 0.01), &|hit| {
            w.objects().index(hit.body).unwrap() as i32 + 1
        });
        let mask = (flags & 7) | if flags & 8 != 0 { i16::MIN } else { 0 };
        for (s, handles) in sap.iter().zip(ids) {
            check_hit(s.convex_sweep_test(sweep, [1, mask], 0.01), &|hit| {
                handles.iter().position(|&id| id == hit.body).unwrap_or(3) as i32 + 1
            });
        }
    }
}

#[test]
fn sweep_bounds_filters_and_early_stop() {
    use mds_bullet_core::{
        continuous::{ConvexShape, Sweep},
        shape::Shape,
    };
    let w = world();
    let sweep = Sweep {
        from: tr(0., 10., 0.),
        to: tr(0., -10., 0.),
        shape: ConvexShape::Primitive(Shape::Sphere { radius: 0.5 }),
    };
    let mut bodies = Vec::new();
    w.convex_sweep_test_with(sweep, [1, -1], 0., |h| {
        bodies.push(w.objects().index(h.body).unwrap());
        1.
    });
    bodies.sort();
    assert_eq!(bodies, [0, 1, 2, 3]);
    let mut calls = 0;
    w.convex_sweep_test_with(sweep, [1, -1], 0., |_| {
        calls += 1;
        0.
    });
    assert_eq!(calls, 1);
    assert!(w.convex_sweep_test(sweep, [0, -1], 0.).is_none());
    let grazing = Sweep {
        from: tr(1.6, 10., 0.),
        to: tr(1.6, -10., 0.),
        ..sweep
    };
    assert!(w
        .ray_test(grazing.from.origin, grazing.to.origin, [1, 1])
        .is_none());
    assert!(w.convex_sweep_test(grazing, [1, 1], 0.).is_some());
}
