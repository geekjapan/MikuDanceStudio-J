//! 56cc6c79 の btDiscreteDynamicsWorld、GCC 13、SSE、det_math.h、-ffp-contract=off。
//! フレームごとに位置・速度・角速度・描画位置、動作の積算値と実行回数を照合する。
use mds_bullet_core::{
    collision::{CollisionShape, Surface},
    convex::{Axis, Convex},
    dbvt::DbvtPolicy,
    dynamics::{ActionContext, Ccd, DynamicsWorld},
    math::{Quat, Transform, Vec3},
    mesh::{BvhMesh, Compound, Mesh, MeshPart},
    narrowphase::Collider,
    world_objects::{BodyDesc, BodyHandle, Pose},
};
use std::cell::Cell;
fn tr(x: f32) -> Transform {
    Transform {
        origin: Vec3([x, 0., 0.]),
        ..Transform::IDENTITY
    }
}
fn ball(y: f32) -> BodyDesc {
    BodyDesc {
        shape_kind: 0,
        shape_params: [0.5, 0., 0., 0.],
        mass: 1.,
        pose: Pose {
            position: Vec3([0., y, 0.]),
            rotation: Quat::IDENTITY,
        },
        kinematic: false,
        linear_damping: 0.,
        angular_damping: 0.,
        friction: 0.5,
        restitution: 0.,
        filter: None,
    }
}
fn ground() -> BvhMesh {
    let mut p = MeshPart::default();
    p.add_triangle(
        [
            Vec3([-3., 0., -3.]),
            Vec3([0., 0., 3.]),
            Vec3([3., 0., -3.]),
        ],
        None,
    );
    BvhMesh::build(
        Mesh {
            parts: vec![p],
            ..Mesh::default()
        },
        true,
    )
    .unwrap()
}
fn inner() -> Compound<'static> {
    let mut c = Compound::default();
    c.add_child(tr(2.), Convex::Sphere(0.5));
    c.add_child(tr(4.), Convex::Sphere(0.25));
    c
}
fn kick(
    ctx: &mut ActionContext<'_, '_>,
    dt: f32,
    a: BodyHandle,
    factor: f32,
    sum: &Cell<f32>,
    count: &Cell<f32>,
) {
    let b = ctx.body_mut(a).unwrap();
    let s = b.snapshot();
    let mut v = s.linear_velocity;
    sum.set(sum.get() + (v.0[0] + s.world.origin.0[0]));
    count.set(count.get() + 1.);
    v.0[0] = v.0[0] * factor + dt;
    b.set_linear_velocity(v);
}
fn compare(mode: usize) {
    let nested = inner();
    let mut outer = Compound::default();
    outer.add_compound(tr(-2.), &nested);
    let mesh = ground();
    let (sum1, sum2, n1, n2) = (Cell::new(0.), Cell::new(0.), Cell::new(0.), Cell::new(0.));
    let mut world = DynamicsWorld::new(DbvtPolicy::GenericReference);
    world.set_gravity(Vec3([0., -1., 0.])).unwrap();
    let desc = ball([0.875, 0.375, 0.4375, 5., 0.375, 2.][mode]);
    let a = match mode {
        2 => world.create_shaped_body(
            desc,
            CollisionShape::Convex(Collider::Convex(Convex::Cylinder {
                half: Vec3([0.5; 3]),
                axis: Axis::Y,
            })),
        ),
        4 => world.create_shaped_body(desc, CollisionShape::Compound(&outer)),
        _ => world.create_body(desc),
    }
    .unwrap();
    let base = BodyDesc {
        mass: 0.,
        ..ball(0.)
    };
    match mode {
        1 | 5 => world.create_shaped_body(
            base,
            CollisionShape::Concave(Surface::Bvh(&mesh, Vec3([1.; 3]))),
        ),
        2 => world.create_shaped_body(base, CollisionShape::plane(Vec3([0., 1., 0.]), 0.)),
        4 => world.create_body(BodyDesc {
            shape_kind: 3,
            shape_params: [0., 1., 0., 0.],
            ..base
        }),
        _ => world.create_shaped_body(base, CollisionShape::Compound(&outer)),
    }
    .unwrap();
    let mut first = None;
    if mode == 3 {
        let (s1, s2, c1, c2) = (&sum1, &sum2, &n1, &n2);
        first = Some(world.add_action(move |ctx, dt| kick(ctx, dt, a, 2., s1, c1)));
        world.add_action(move |ctx, dt| kick(ctx, dt, a, -1., s2, c2));
    }
    if mode == 5 {
        world
            .set_ccd(
                a,
                Ccd {
                    motion_threshold: 0.25,
                    swept_sphere_radius: 0.25,
                },
            )
            .unwrap();
        world
            .body_mut(a)
            .unwrap()
            .set_linear_velocity(Vec3([0., -4., 0.]));
    }
    for frame in 0..if mode == 5 { 1 } else { 4 } {
        if mode == 3 && frame == 2 {
            let id = first.unwrap();
            assert!(world.remove_custom_action(id));
            assert!(!world.remove_custom_action(id));
        }
        world
            .step_simulation(if mode == 5 { 1. } else { 0.125 }, 0, 0.125, |_| {})
            .unwrap();
        let state = world.body_mut(a).unwrap().snapshot();
        let motion = world.collision().public_transform(a).unwrap().origin;
        let mut actual: Vec<_> = [
            state.world.origin,
            state.linear_velocity,
            state.angular_velocity,
            motion,
        ]
        .into_iter()
        .flat_map(|v| v.0)
        .collect();
        if mode == 3 {
            actual.extend([sum1.get(), sum2.get(), n1.get(), n2.get()]);
        }
        let prefix = format!("{mode} {frame} ");
        let expected = include_str!("fixtures/extended.txt")
            .lines()
            .find_map(|x| x.strip_prefix(&prefix))
            .unwrap()
            .split_whitespace();
        assert_eq!(actual.len(), expected.clone().count());
        for (i, (n, hex)) in actual.into_iter().zip(expected).enumerate() {
            assert_eq!(
                n,
                f32::from_bits(u32::from_str_radix(hex, 16).unwrap()),
                "{mode} {frame} {i}"
            );
        }
    }
}
#[test]
fn nested_floor() {
    compare(0);
}
#[test]
fn bvh_contacts() {
    compare(1);
}
#[test]
fn cylinder_on_plane() {
    compare(2);
}
#[test]
fn actions_run_after_integration_in_registration_order() {
    compare(3);
}
#[test]
fn nested_moving_body() {
    compare(4);
}
#[test]
fn swept_sphere_against_bvh() {
    compare(5);
}

#[test]
fn nested_child_update_and_swap_remove_keep_leaf_indices_consistent() {
    let nested = inner();
    let mut parent = Compound::default();
    parent.add_child(tr(0.), Convex::Sphere(1.));
    let i = parent.add_compound(tr(-2.), &nested);
    parent.add_child(tr(10.), Convex::Sphere(0.25));
    assert_eq!(parent.members().len(), 3);
    assert_eq!(parent.children().len(), 4);
    assert!(parent.principal_axes(&[1., 2., 1.]).is_some());
    parent.update_child(i, tr(3.)).unwrap();
    assert_eq!(parent.children()[1].0, tr(5.));
    assert_eq!(parent.children()[2].0, tr(7.));
    parent.remove_child(i).unwrap();
    assert_eq!(parent.children().len(), 2);
    let mut leaves = vec![];
    parent.process(nested.bounds(tr(8.)), |j| leaves.push(j));
    assert_eq!(leaves, [1]);
    assert_eq!(parent.children()[1].0, tr(10.));
}

#[test]
fn ray_and_ghost_skip_nested_gap_and_return_mesh_triangle() {
    let nested = inner();
    let mut parent = Compound::default();
    parent.add_compound(tr(-2.), &nested);
    let mesh = ground();
    let mut world = DynamicsWorld::new(DbvtPolicy::GenericReference);
    let floor = world
        .create_shaped_body(
            BodyDesc {
                mass: 0.,
                ..ball(-1.)
            },
            CollisionShape::Concave(Surface::Bvh(&mesh, Vec3([1.; 3]))),
        )
        .unwrap();
    let compound = world
        .create_shaped_body(
            BodyDesc {
                mass: 0.,
                ..ball(0.)
            },
            CollisionShape::Compound(&parent),
        )
        .unwrap();
    let sensor = world
        .create_body(BodyDesc {
            shape_params: [3., 0., 0., 0.],
            filter: Some([32, -1]),
            ..ball(0.)
        })
        .unwrap();
    world.add_sensor(sensor, true).unwrap();
    world.detect();
    for (x, body, triangle) in [
        (0., compound, None),
        (1., floor, Some([0, 0])),
        (2., compound, None),
    ] {
        let from = Vec3([x, 2., 0.]);
        let to = Vec3([x, -2., 0.]);
        let hit = world.ray_test(from, to, [1, 2]).unwrap();
        let ghost = world.ghost_ray_test(sensor, from, to, [1, 2]).unwrap();
        assert_eq!(hit.body, body);
        assert_eq!(hit.triangle, triangle);
        assert_eq!(ghost.body, body);
        assert_eq!(ghost.point, hit.point);
        assert!(world.ray_test(from, to, [1, 0]).is_none());
    }
}

#[test]
fn character_uses_mesh_instead_of_its_enclosing_box() {
    let mesh = ground();
    let mut w = DynamicsWorld::new(DbvtPolicy::GenericReference);
    let a = w
        .create_body(BodyDesc {
            filter: Some([32, -1]),
            kinematic: true,
            ..ball(0.5)
        })
        .unwrap();
    w.add_character(a, 0.3).unwrap();
    let floor = w
        .create_shaped_body(
            BodyDesc {
                mass: 0.,
                ..ball(0.)
            },
            CollisionShape::Concave(Surface::Bvh(&mesh, Vec3([1.; 3]))),
        )
        .unwrap();
    w.character_mut(a)
        .unwrap()
        .set_walk_direction(Vec3([0.125, 0., 0.]));
    w.step_simulation(0.125, 0, 0.125, |_| {}).unwrap();
    assert_eq!(w.overlaps(a).unwrap(), [floor]);
    let p = w.body_mut(a).unwrap().snapshot().world.origin;
    assert!(p.sub(Vec3([0.125, 0.5, 0.])).length() < 1e-5, "{p:?}");
}

#[test]
fn failed_registration_does_not_insert_body_and_contacts_expire() {
    let mesh = ground();
    let mut w = DynamicsWorld::new(DbvtPolicy::GenericReference);
    let surface = CollisionShape::Concave(Surface::Bvh(&mesh, Vec3([1.; 3])));
    assert!(w.create_shaped_body(ball(0.), surface).is_err());
    assert!(w.collision().objects().bodies().is_empty());
    let a = w.create_body(ball(0.375)).unwrap();
    let floor = w
        .create_shaped_body(
            BodyDesc {
                mass: 0.,
                ..ball(0.)
            },
            surface,
        )
        .unwrap();
    w.detect();
    let (ids, m) = w.extended_manifolds().next().unwrap();
    assert!(ids.contains(&a) && ids.contains(&floor));
    assert_eq!(m.contacts().len(), 1);
    w.set_public_transform(a, ball(10.).pose).unwrap();
    w.detect();
    assert!(w.extended_manifolds().all(|(_, m)| m.contacts().is_empty()));
}

#[test]
fn plane_first_manifold_and_solver_use_convex_body_first() {
    let mut w = DynamicsWorld::new(DbvtPolicy::GenericReference);
    let plane = w
        .create_shaped_body(
            BodyDesc {
                mass: 0.,
                ..ball(0.)
            },
            CollisionShape::plane(Vec3([0., 1., 0.]), 0.),
        )
        .unwrap();
    let cylinder = w
        .create_shaped_body(
            ball(0.375),
            CollisionShape::Convex(Collider::Convex(Convex::Cylinder {
                half: Vec3([0.5; 3]),
                axis: Axis::Y,
            })),
        )
        .unwrap();
    w.detect();
    let (ids, m) = w.extended_manifolds().next().unwrap();
    assert_eq!(ids, [cylinder, plane]);
    assert_eq!(m.contacts()[0].normal_on_b, Vec3([0., 1., 0.]));
    w.step_simulation(1. / 60., 0, 1. / 60., |_| {}).unwrap();
    assert!(w.body_mut(cylinder).unwrap().snapshot().linear_velocity.0[1] > 0.);
}

#[test]
fn sweep_queries_use_registered_shapes_in_actions_and_world() {
    use mds_bullet_core::{
        continuous::{ConvexShape, Sweep},
        shape::Shape,
    };
    let mesh = ground();
    let observed = Cell::new(None);
    let mut w = DynamicsWorld::new(DbvtPolicy::GenericReference);
    let floor = w
        .create_shaped_body(
            BodyDesc {
                mass: 0.,
                ..ball(0.)
            },
            CollisionShape::Concave(Surface::Bvh(&mesh, Vec3([1.; 3]))),
        )
        .unwrap();
    let sweep = Sweep {
        from: ball(3.).pose.transform(),
        to: ball(-1.).pose.transform(),
        shape: ConvexShape::Primitive(Shape::Sphere { radius: 0.5 }),
    };
    let hit = w.convex_sweep_test(sweep, [1, -1], 0.).unwrap();
    assert_eq!(hit.body, floor);
    assert_eq!(hit.triangle, Some([0, 0]));
    let mut calls = 0;
    w.convex_sweep_test_with(sweep, [1, -1], 0., |other| {
        calls += 1;
        assert_eq!(other, hit);
        0.
    });
    assert_eq!(calls, 1);
    let output = &observed;
    w.add_action(move |ctx, _| output.set(ctx.convex_sweep_test(sweep, [1, -1], 0.)));
    w.step_simulation(1. / 60., 0, 1. / 60., |_| {}).unwrap();
    assert_eq!(observed.get(), Some(hit));
}

#[test]
fn sweep_reports_both_layers_and_obeys_the_returned_limit() {
    use mds_bullet_core::{
        continuous::{ConvexShape, Sweep},
        shape::Shape,
    };
    let mut part = MeshPart::default();
    for y in [1., 0.] {
        part.add_triangle(
            [Vec3([-3., y, -3.]), Vec3([0., y, 3.]), Vec3([3., y, -3.])],
            None,
        );
    }
    let mesh = Mesh {
        parts: vec![part],
        ..Mesh::default()
    };
    let mut w = DynamicsWorld::new(DbvtPolicy::GenericReference);
    let floor = w
        .create_shaped_body(
            BodyDesc {
                mass: 0.,
                ..ball(0.)
            },
            CollisionShape::Concave(Surface::Mesh(&mesh, 0.)),
        )
        .unwrap();
    let sweep = Sweep {
        from: ball(3.).pose.transform(),
        to: ball(-1.).pose.transform(),
        shape: ConvexShape::Primitive(Shape::Sphere { radius: 0.5 }),
    };
    let mut hits = vec![];
    w.convex_sweep_test_with(sweep, [1, -1], 0., |hit| {
        hits.push(hit);
        1.
    });
    assert_eq!(hits.len(), 2);
    for (i, h) in hits.iter().enumerate() {
        assert_eq!(h.body, floor);
        assert_eq!(h.triangle, Some([0, i as i32]));
        assert!((h.fraction - [0.375, 0.625][i]).abs() < 1e-5);
    }
    assert_eq!(w.convex_sweep_test(sweep, [1, -1], 0.), Some(hits[0]));
    for limit in [0., 0.5] {
        let mut calls = 0;
        w.convex_sweep_test_with(sweep, [1, -1], 0., |_| {
            calls += 1;
            limit
        });
        assert_eq!(calls, 1);
    }
}
