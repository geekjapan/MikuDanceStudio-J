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
use mds_bullet_core::{
    contact::ContactBody,
    mesh::{BvhMesh, Compound, Mesh, MeshPart},
};
fn ground() -> BvhMesh {
    let mut part = MeshPart::default();
    let [a, b, c, d] = [
        Vec3([-2., -2., 0.]),
        Vec3([2., -2., 0.]),
        Vec3([2., 2., 0.]),
        Vec3([-2., 2., 0.]),
    ];
    part.add_triangle([a, b, c], None);
    part.add_triangle([c, d, a], None);
    BvhMesh::build(
        Mesh {
            parts: vec![part],
            ..Default::default()
        },
        true,
    )
    .unwrap()
}
fn dispatch(k: i32, ra: i32, rb: i32, points: [Vec3; 4], ground: &BvhMesh) -> String {
    use std::fmt::Write;
    let [p, q, r, s] = points;
    let world = [tr(p, ra), tr(q, rb)];
    let bodies = world.map(|world| ContactBody {
        world,
        friction: 0.5,
        restitution: 0.,
    });
    let sphere = Collider::Primitive(Shape::Sphere { radius: 0.85 });
    let box3 = Collider::Primitive(Shape::Box {
        half_extents_without_margin: Vec3([1.5, 1., 0.75]).sub(Vec3([0.04; 3])),
    });
    let surface = Surface::Bvh(ground, Vec3([1.; 3]));
    let mut out = String::new();
    if k >= 3 {
        let mut fractions = [1., 1.];
        let a = CcdMotion {
            from: world[0],
            to: r,
            shape: if k == 4 { box3 } else { sphere },
            radius: 0.5,
            squared_threshold: 0.04,
        };
        let b = CcdMotion {
            from: world[1],
            to: s,
            shape: sphere,
            radius: 0.25,
            squared_threshold: 0.04,
        };
        let t = if k == 3 {
            surface_time_of_impact(a, surface, world[1], &mut fractions[0])
        } else {
            convex_time_of_impact([a, b], &mut fractions)
        };
        for x in [t, fractions[0], fractions[1]] {
            write!(out, " {:x}", x.to_bits()).unwrap();
        }
    } else {
        let mut c = Compound::default();
        for x in [-1., 1.] {
            c.add_child(tr(Vec3([x, 0., 0.]), 0), Convex::Sphere(0.75));
        }
        use CollisionShape::{Concave, Convex as Solid};
        let shapes = match k {
            0 => [Solid(sphere), Concave(surface)],
            1 => [Solid(box3), Concave(surface)],
            _ => [CollisionShape::Compound(&c), Solid(sphere)],
        };
        let mut pair = CollisionPair::new(if k == 1 {
            Vec3([1.5, 1., 0.75]).length() * 0.02
        } else {
            Vec3([0.85; 3]).length() * 0.02
        });
        pair.process(shapes, bodies);
        for m in pair.manifolds() {
            for (hit, tag) in m.contacts().iter().zip(m.tags()) {
                for i in tag.iter().flatten() {
                    write!(out, " {i}").unwrap();
                }
                for x in hit
                    .normal_on_b
                    .0
                    .into_iter()
                    .chain(hit.world_b.0)
                    .chain([hit.distance])
                {
                    write!(out, " {:x}", x.to_bits()).unwrap();
                }
            }
        }
    }
    out
}

// 0 球とメッシュ、1 箱とメッシュ、2 複合と球、3 メッシュ掃引、4 凸形状掃引。
// 旧版の btCollisionDispatcher から接触の識別子・法線・座標・深さまたは衝突時刻を取得。
#[test]
fn native_dispatch_and_ccd_words() {
    let ground = ground();
    for line in include_str!("fixtures/dispatch.txt").lines() {
        let (input, expected) = line.split_once('|').unwrap();
        let mut it = input.split_whitespace();
        let [k, a, b] = std::array::from_fn(|_| it.next().unwrap().parse().unwrap());
        let points = std::array::from_fn(|_| {
            Vec3(std::array::from_fn(|_| it.next().unwrap().parse().unwrap()))
        });
        assert_eq!(dispatch(k, a, b, points, &ground), expected, "{input}");
    }
}

#[test]
fn compound_updates_and_removal_invalidate_only_live_children() {
    use mds_bullet_core::dbvt::DbvtPolicy;
    let body = ContactBody {
        world: Transform::IDENTITY,
        friction: 0.5,
        restitution: 0.,
    };
    let sphere = CollisionShape::Convex(Collider::Convex(Convex::Sphere(1.)));
    for policy in [None, Some(DbvtPolicy::GenericReference)] {
        let mut c = Compound::new(policy);
        let near = tr(Vec3([1., 0., 0.]), 0);
        let far = tr(Vec3([5., 0., 0.]), 0);
        c.add_child(far, Convex::Sphere(1.));
        c.add_child(near, Convex::Sphere(1.));
        let mut pair = CollisionPair::new(0.02);
        let step = |pair: &mut CollisionPair, c: &Compound| {
            pair.process([CollisionShape::Compound(c), sphere], [body; 2])
        };
        step(&mut pair, &c);
        assert_eq!(pair.manifolds().count(), 1);
        assert_eq!(
            pair.manifolds().next().unwrap().tags(),
            [[[-1, 1], [-1, -1]]]
        );
        pair.manifolds_mut().next().unwrap().contacts_mut()[0].applied_impulse = 7.;
        step(&mut pair, &c);
        assert_eq!(
            pair.manifolds().next().unwrap().contacts()[0].applied_impulse,
            7.
        );
        c.remove_child(0).unwrap();
        step(&mut pair, &c);
        assert_eq!(
            pair.manifolds().next().unwrap().tags(),
            [[[-1, 0], [-1, -1]]]
        );
        assert_eq!(
            pair.manifolds().next().unwrap().contacts()[0].applied_impulse,
            0.
        );
        c.update_child(0, far).unwrap();
        step(&mut pair, &c);
        assert_eq!(pair.manifolds().count(), 0);
    }
}

#[test]
fn swept_compound_and_swapped_mesh_use_root_coordinates() {
    let ground = ground();
    let surface = CollisionShape::Concave(Surface::Bvh(&ground, Vec3([1.; 3])));
    let mut c = Compound::default();
    c.add_child(tr(Vec3([0.5, 0., 0.]), 0), Convex::Sphere(1.));
    let compound = CollisionShape::Compound(&c);
    let shape = CollisionMotion {
        shape: compound,
        from: tr(Vec3([0., 0., 4.]), 0),
        to: Vec3([0., 0., -4.]),
        radius: 0.5,
        squared_threshold: 0.01,
    };
    let target = CollisionMotion {
        shape: surface,
        from: Transform::IDENTITY,
        to: Vec3::ZERO,
        ..shape
    };
    let mut fractions = [1.; 2];
    let t = time_of_impact([target, shape], &mut fractions);
    assert!(t > 0.4 && t < 0.5);
    assert_eq!(fractions, [1., t]);
    let bodies = [Transform::IDENTITY, tr(Vec3([0., 0., 0.5]), 0)].map(|world| ContactBody {
        world,
        friction: 1.,
        restitution: 0.,
    });
    let mut pair = CollisionPair::new(0.02);
    pair.process([surface, compound], bodies);
    let hits = pair.manifolds().next().unwrap();
    assert_eq!(hits.tags()[0], [[0, 0], [-1, 0]]);
    let point = hits.contacts()[0];
    assert_eq!(point.normal_on_b, Vec3([0., 0., -1.]));
    assert_eq!(point.local_b, Vec3([0.5, 0., -1.]));
}
