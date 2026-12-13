use mds_bullet_core::{
    dbvt::DbvtPolicy,
    softbody::{RigidMode, RigidProxy, SoftMode, SoftWorld},
};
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

use mds_bullet_core::softbody::{SoftBody, Solver};
fn state_hash(b: &SoftBody) -> u64 {
    rigid_state_hash(b, None)
}
fn rigid_state_hash(b: &SoftBody, rigid: Option<&mds_bullet_core::body::RigidBody>) -> u64 {
    let mut h = 14695981039346656037u64;
    let mut word = |w: u32| {
        for byte in w.to_le_bytes() {
            h = (h ^ u64::from(byte)).wrapping_mul(1099511628211);
        }
    };
    for n in b.nodes() {
        for vector in [n.position, n.previous, n.velocity, n.normal] {
            for x in vector.0 {
                word(x.to_bits());
            }
        }
        word(n.area.to_bits());
        word(n.inverse_mass.to_bits());
    }
    for l in b.links() {
        for i in l.nodes {
            word(i as u32);
        }
        word(u32::from(l.bending));
        word(l.rest_length.to_bits());
        word(l.mass_factor.to_bits());
        word(l.rest_length_squared.to_bits());
    }
    for f in b.faces() {
        for i in f.nodes {
            word(i as u32);
        }
        for x in f.normal.0 {
            word(x.to_bits());
        }
        word(f.rest_area.to_bits());
    }
    word(b.total_mass().to_bits());
    word(b.volume().to_bits());
    if let Some(r) = rigid {
        word(b.rigid_contacts() as u32);
        for v in [r.snapshot().linear_velocity, r.snapshot().angular_velocity] {
            for x in v.0 {
                word(x.to_bits());
            }
        }
    }
    for c in b.clusters() {
        word(c.collide as u32);
        word(c.indices().len() as u32);
        for &i in c.indices() {
            word(i as u32);
        }
        for v in [c.frame.origin, c.linear_velocity, c.angular_velocity] {
            for x in v.0 {
                word(x.to_bits());
            }
        }
        for i in 0..3 {
            for x in c.frame.basis.0[i].into_iter().chain(c.world_inverse.0[i]) {
                word(x.to_bits());
            }
        }
    }
    if let Some(p) = b.pose() {
        for x in p.center.0 {
            word(x.to_bits());
        }
        for i in 0..3 {
            for x in p.rotation.0[i].into_iter().chain(p.stretch.0[i]) {
                word(x.to_bits());
            }
        }
    }
    h
}

#[test]
fn ropes_and_patches() {
    let mut reference = include_str!("fixtures/softbody-solver.txt").lines();
    let a = Vec3([-2., 4., 1.]);
    let b = Vec3([3., 2., -1.]);
    for s in 0..4 {
        let mut body = if s < 2 {
            SoftBody::rope(a, b, 7, s + 1)
        } else {
            SoftBody::patch(
                [a, b, Vec3([-3., 3., 5.]), Vec3([1., 5., 5.])],
                [5, 4],
                3,
                s == 2,
            )
            .unwrap()
        };
        body.config.position_iterations = 3;
        body.config.damping = 0.04;
        if s == 1 {
            body.config.solver = Solver::Velocities;
            body.config.velocity_iterations = 4;
            body.config.drift_iterations = 2;
            body.config.velocity_correction = 0.8;
        }
        if s == 2 {
            body.generate_bending_constraints(2, 1.);
            body.randomize_constraints();
        }
        if s == 3 {
            body.generate_bending_constraints(3, 1.);
            body.set_total_mass(5., true);
        }
        body.set_stiffness(0.85);
        body.set_velocity(Vec3([0.3, 0.4, 1.]));
        for t in 0..20 {
            body.add_force(4, Vec3([1., 2., 3.]));
            body.step(1. / 60., Vec3([0., -9.81, 0.]));
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    body.nodes().len(),
                    body.links().len(),
                    body.faces().len(),
                    state_hash(&body)
                ),
                reference.next().unwrap()
            );
        }
    }
    assert_eq!(reference.next(), None);
}

#[test]
fn degenerate_constraints_remain_finite() {
    assert!(SoftBody::patch([Vec3::ZERO; 4], [1, 3], 0, false).is_none());
    let mut b = SoftBody::rope(Vec3::ZERO, Vec3::ZERO, 1, 3);
    b.append_link([0, 2], 1.);
    b.config.solver = Solver::Velocities;
    b.config.velocity_iterations = 1;
    b.config.drift_iterations = 1;
    b.step(0.1, Vec3::ZERO);
    assert!(b
        .nodes()
        .iter()
        .all(|n| n.position == Vec3::ZERO && n.velocity == Vec3::ZERO));
}

#[test]
fn meshes_and_medium_forces() {
    use mds_bullet_core::{
        math::Transform,
        softbody::{AeroModel::*, Forces},
    };
    let mut reference = include_str!("fixtures/softbody-force.txt").lines();
    let models = [
        Point,
        VertexTwoSided,
        VertexOneSided,
        FaceTwoSided,
        FaceOneSided,
    ];
    for s in 0..=5 {
        let mut body = if let Some(&model) = models.get(s) {
            let mut body = SoftBody::from_tri_mesh(
                &[
                    Vec3::ZERO,
                    Vec3([1., 0., 0.]),
                    Vec3([0., 2., 0.]),
                    Vec3([0., 0., 3.]),
                ],
                &[[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
            )
            .unwrap();
            body.set_total_density(2.);
            body.capture_volume();
            body.config.forces = Forces {
                model,
                air_density: 1.2,
                water_density: 39.,
                water_offset: -1.,
                water_normal: Vec3([0., 1., 0.]),
                drag: 0.22,
                lift: 0.15,
                pressure: 0.75,
                volume_conservation: 5.,
            };
            body
        } else {
            let mut body = SoftBody::from_tetgen(
                "5 3 0 0\n1 1 0 0\n0 0 0 0\n2 0 2 0\n3 0 0 3\n4 1 1 1\n",
                "2 4 0\n0 0 1 2 3\n1 2 1 3 4\n",
                true,
            )
            .unwrap();
            body.set_volume_density(1.25);
            body
        };
        body.scale(Vec3([1.25, 0.75, 1.]));
        body.transform(Transform {
            origin: Vec3([0.1, 0.2, 0.3]),
            ..Transform::IDENTITY
        });
        body.set_velocity(Vec3([2., 1., 1.]));
        for t in 0..16 {
            body.step(1. / 60., Vec3([0., -9.81, 0.]));
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    body.nodes().len(),
                    body.links().len(),
                    body.faces().len(),
                    state_hash(&body)
                ),
                reference.next().unwrap()
            );
        }
    }
    assert!(reference.next().is_none());
}
#[test]
fn bad_mesh_indices_are_rejected() {
    assert!(SoftBody::from_tri_mesh(&[Vec3::ZERO; 2], &[[0, 1, 2]]).is_none());
    assert!(SoftBody::from_tetgen("2 3 0 0\n0 1 2 3\n0 1 2 3", "", true).is_none());
    assert!(SoftBody::from_tetgen("1 3 0 0\n0 1 2 3", "1 4 0\n0 0 1 2 3", true).is_none());
}

#[test]
fn pose_matching() {
    let mut reference = include_str!("fixtures/softbody-pose.txt").lines();
    for s in 0..2 {
        let mut body = SoftBody::patch(
            [
                Vec3([-2., 4., 1.]),
                Vec3([3., 2., -1.]),
                Vec3([-3., 3., 5.]),
                Vec3([1., 5., 5.]),
            ],
            [5, 4],
            s * 3,
            true,
        )
        .unwrap();
        body.set_pose(true, true);
        body.config.pose_matching = 0.2;
        body.config.max_volume = 1.25;
        body.scale(Vec3([0.8, 0.8, 0.9]));
        for t in 0..16 {
            body.add_force(10, Vec3([-20., 40., 50.]));
            body.step(1. / 60., Vec3([0., -9.81, 0.]));
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    body.nodes().len(),
                    body.links().len(),
                    body.faces().len(),
                    state_hash(&body)
                ),
                reference.next().unwrap()
            );
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn cluster_dynamics() {
    use mds_bullet_core::softbody::ImpulseKind::{Drift, Velocity};
    let mut reference = include_str!("fixtures/softbody-cluster.txt").lines();
    for (s, k) in [0, 1, 4].into_iter().enumerate() {
        let mut body = SoftBody::patch(
            [
                Vec3([-2., 4., 1.]),
                Vec3([3., 2., -1.]),
                Vec3([-3., 3., 5.]),
                Vec3([1., 5., 5.]),
            ],
            [5, 4],
            u8::from(s == 1),
            true,
        )
        .unwrap();
        body.generate_clusters(k, 100);
        let c = body.cluster_mut(0);
        c.node_damping = 0.2;
        c.linear_damping = 0.1;
        c.angular_damping = 0.3;
        c.matching = 0.12;
        for t in 0..10 {
            body.add_force(10, Vec3([-20., 40., 50.]));
            body.predict_motion(1. / 60., Vec3([0., -9.81, 0.]));
            let c = body.cluster_mut(0);
            let offset = Vec3([0.1, 0.2, 0.3]);
            c.impulse(Velocity, offset, Vec3([0.2, -0.3, 0.1]));
            c.impulse(Drift, offset, Vec3([0.3, 0.2, -0.1]));
            c.angular_impulse(Drift, Vec3([-0.1, 0.1, 0.2]));
            body.solve_constraints();
            body.update_normals();
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    body.nodes().len(),
                    body.links().len(),
                    body.faces().len(),
                    state_hash(&body)
                ),
                reference.next().unwrap()
            );
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn anchors_and_rigid_contacts() {
    use mds_bullet_core::{
        body::{BodyInit, RigidBody},
        math::Transform,
    };
    let mut reference = include_str!("fixtures/softbody-rigid.txt").lines();

    for s in 0..3 {
        let mut body = SoftBody::rope(Vec3([0.1, 0.8, 0.03]), Vec3([3., 2., -1.]), 2, 2);
        body.config.position_iterations = 3;
        let mut rigids = [RigidBody::new(BodyInit {
            mass: if s == 2 { 0. } else { 2. },
            local_inertia: if s == 2 {
                Vec3::ZERO
            } else {
                Vec3([1., 2., 3.])
            },
            center_of_mass: Transform::IDENTITY,
            linear_damping: 0.,
            angular_damping: 0.,
        })];
        if s == 0 {
            body.append_anchor(0, 0, &rigids, true);
        }
        body.set_velocity(Vec3([0.2, -1., 0.1]));
        let mut world = SoftWorld::new(DbvtPolicy::GenericReference);
        world.add(body, Default::default());
        let proxy = RigidProxy {
            body: 0,
            shape_id: 1,
            shape: Shape::Sphere { radius: 0.625 },
            filter: Default::default(),
        };
        for t in 0..12 {
            world.predict(1. / 60., Vec3([0., -9.81, 0.]));
            world.solve(&mut rigids, &[proxy], &[]);
            let body = &world.bodies()[0];
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    body.nodes().len(),
                    body.links().len(),
                    body.faces().len(),
                    rigid_state_hash(body, Some(&rigids[0]))
                ),
                reference.next().unwrap()
            );
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn vertex_face_pairs() {
    let mut reference = include_str!("fixtures/softbody-pair.txt").lines();
    for s in 0..3 {
        let mut b = SoftBody::default();
        b.append_node(Vec3([-2., 0., -2.]), if s == 1 { 0. } else { 2. });
        b.append_node(Vec3([2., 0., -2.]), 1.);
        b.append_node(Vec3([0., 0., 2.]), 3.);
        b.append_face([0, 1, 2]);
        b.config.dynamic_friction = 0.4;
        let mut a = SoftBody::rope(
            Vec3([0.2, 0.3, if s == 2 { -2.1 } else { 0.1 }]),
            Vec3([0.1, 3., 0.1]),
            0,
            2,
        );
        a.config.position_iterations = 2;
        a.set_velocity(Vec3([0.4, -1., 0.1]));
        let mut world = SoftWorld::new(DbvtPolicy::GenericReference);
        a.config.soft_mode = SoftMode::VertexFace;
        b.config.soft_mode = SoftMode::VertexFace;
        world.add(a, Default::default());
        world.add(b, Default::default());
        for t in 0..8 {
            world.predict(1. / 60., Vec3::ZERO);
            world.solve(&mut [], &[], &[]);
            for b in world.bodies() {
                assert_eq!(
                    format!(
                        "{s} {t} {} {} {} {:016x}",
                        b.nodes().len(),
                        b.links().len(),
                        b.faces().len(),
                        state_hash(b)
                    ),
                    reference.next().unwrap()
                );
            }
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn rays() {
    let body = SoftBody::patch(
        [
            Vec3([-2., 4., 1.]),
            Vec3([3., 2., -1.]),
            Vec3([-3., 3., 5.]),
            Vec3([1., 5., 5.]),
        ],
        [5, 4],
        3,
        true,
    )
    .unwrap();
    let mut output = String::new();
    for i in -3..=3 {
        for j in 0..=5 {
            let at = |y| Vec3([i as f32 + 0.1, y, j as f32 + 0.2]);
            let (face, t) = body
                .ray_test(at(6.), at(1.))
                .map_or((-1, 1.), |h| (h.face as i32, h.fraction));
            writeln!(output, "{i} {j} {face} {:08x}", t.to_bits()).unwrap();
        }
    }
    assert_eq!(output, include_str!("fixtures/softbody-ray.txt"));
}

#[test]
fn cloth_uv_and_cutting() {
    let mut reference = include_str!("fixtures/softbody-cutting.txt").lines();
    let expected = reference.next().unwrap();
    for s in 0..4 {
        let (mut body, uv) = SoftBody::patch_uv(
            [
                Vec3([-2., 4., 1.]),
                Vec3([3., 2., -1.]),
                Vec3([-3., 3., 5.]),
                Vec3([1., 5., 5.]),
            ],
            [5, 4],
            341,
            true,
        )
        .unwrap();
        let mut hash = 14695981039346656037u64;
        for byte in uv
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(f32::to_le_bytes)
        {
            hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
        }
        assert_eq!(format!("uv {hash:016x}"), expected);
        body.set_velocity(Vec3([0.3, 0.4, 1.]));
        assert!(!body.cut_link(0, 19, 0.3));
        if s == 1 {
            assert!(body.cut_link(7, 6, 0.4));
        }
        if s > 1 {
            body.generate_bending_constraints(2, 1.);
            body.refine(|x| x.0[0] - 0.25, 0.0001, s == 3);
        }
        for t in 0..10 {
            body.step(1. / 60., Vec3([0., -9.81, 0.]));
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    body.nodes().len(),
                    body.links().len(),
                    body.faces().len(),
                    state_hash(&body)
                ),
                reference.next().unwrap()
            );
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn cluster_joints() {
    use mds_bullet_core::{
        math::Transform,
        softbody::{ClusterJoint, JointBody, JointSettings, JointType},
    };
    let mut reference = include_str!("fixtures/softbody-joints.txt").lines();
    for s in 0..3 {
        let mut bodies = [0, 1].map(|i| {
            let mut b = SoftBody::patch(
                [
                    Vec3([-2., 4., 1.]),
                    Vec3([3., 2., -1.]),
                    Vec3([-3., 3., 5.]),
                    Vec3([1., 5., 5.]),
                ],
                [5, 4],
                0,
                true,
            )
            .unwrap();
            b.transform(Transform {
                origin: Vec3([i as f32 * 3., 0., 0.]),
                ..Transform::IDENTITY
            });
            b.generate_clusters(1, 100);
            b
        });
        let endpoints = [JointBody::Cluster(0, 0), JointBody::Cluster(1, 0)];
        let mut joints = Vec::new();
        if s != 1 {
            let mut j = ClusterJoint::new(
                &bodies,
                &[],
                endpoints,
                JointType::Linear {
                    position: Vec3([1., 4., 2.]),
                },
            );
            j.settings = JointSettings {
                erp: 0.6,
                cfm: 0.8,
                split: 0.25,
            };
            joints.push(j);
        }
        if s != 0 {
            let mut j = ClusterJoint::new(
                &bodies,
                &[],
                endpoints,
                JointType::Angular {
                    axis: Vec3([1., 0., 0.]),
                },
            );
            j.settings = JointSettings {
                erp: 0.5,
                cfm: 0.7,
                split: 0.4,
            };
            joints.push(j);
        }
        bodies[0].set_velocity(Vec3([0.1, 1.2, 0.3]));
        for t in 0..12 {
            bodies[0].add_force(10, Vec3([-20., 40., 50.]));
            for b in &mut bodies {
                b.predict_motion(1. / 60., Vec3([0., -9.81, 0.]));
            }
            ClusterJoint::solve(&joints, &mut bodies, &mut []);
            for b in &mut bodies {
                b.solve_constraints();
                b.update_normals();
                assert_eq!(
                    format!(
                        "{s} {t} {} {} {} {:016x}",
                        b.nodes().len(),
                        b.links().len(),
                        b.faces().len(),
                        state_hash(b)
                    ),
                    reference.next().unwrap()
                );
            }
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn hulls_and_ellipsoids() {
    let mut reference = include_str!("fixtures/softbody-hull.txt").lines();
    let mut points: Vec<_> = (0..8)
        .map(|i| Vec3([(i >> 2) as f32, ((i >> 1) & 1) as f32, (i & 1) as f32]))
        .collect();
    points.push(Vec3([0.3, 0.4, 0.5]));
    for (s, mut b) in [
        SoftBody::from_convex_hull(&points).unwrap(),
        SoftBody::ellipsoid(Vec3([2., 3., 4.]), Vec3([1., 2., 3.]), 14).unwrap(),
    ]
    .into_iter()
    .enumerate()
    {
        for t in 0..10 {
            b.add_force(1, Vec3([1., 2., 3.]));
            b.step(1. / 60., Vec3([0., -9.81, 0.]));
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    b.nodes().len(),
                    b.links().len(),
                    b.faces().len(),
                    state_hash(&b)
                ),
                reference.next().unwrap()
            );
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn cluster_contacts() {
    use mds_bullet_core::{
        body::{BodyInit, RigidBody},
        math::Transform,
    };
    let mut reference = include_str!("fixtures/softbody-cluster-contact.txt").lines();
    let points: Vec<_> = (0..8)
        .map(|i| Vec3([(i >> 2) as f32, ((i >> 1) & 1) as f32, (i & 1) as f32]))
        .collect();
    for s in 0..3 {
        let mut bodies = Vec::new();
        for i in 0..if s == 2 { 1 } else { 2 } {
            let mut b = SoftBody::from_convex_hull(&points).unwrap();
            let k = i as f32;
            b.transform(Transform {
                origin: Vec3([k * if s == 0 { 0.95 } else { 0.85 }, k * 0.1, k * 0.2]),
                ..Transform::IDENTITY
            });
            b.generate_clusters(1, 100);
            bodies.push(b);
        }
        let mut rigids = [RigidBody::new(BodyInit {
            mass: 0.,
            local_inertia: Vec3::ZERO,
            linear_damping: 0.,
            angular_damping: 0.,
            center_of_mass: Transform {
                origin: Vec3([1.75, 0.5, 0.5]),
                ..Transform::IDENTITY
            },
        })];
        bodies[0].set_velocity(Vec3([1., 0.2, 0.1]));
        let mut world = SoftWorld::new(DbvtPolicy::GenericReference);
        for mut b in bodies {
            b.config.soft_mode = SoftMode::Cluster;
            b.config.rigid_mode = RigidMode::Cluster;
            world.add(b, Default::default());
        }
        let proxy = (s == 2).then_some(RigidProxy {
            body: 0,
            shape_id: 1,
            shape: Shape::Sphere { radius: 0.625 },
            filter: Default::default(),
        });
        for t in 0..5 {
            world.predict(1. / 60., Vec3::ZERO);
            let count = world.solve(&mut rigids, proxy.as_slice(), &[]);
            assert_eq!(
                format!("contacts {count}"),
                reference.next().unwrap(),
                "{s} {t}"
            );
            for b in world.bodies() {
                assert_eq!(
                    format!(
                        "{s} {t} {} {} {} {:016x}",
                        b.nodes().len(),
                        b.links().len(),
                        b.faces().len(),
                        state_hash(b)
                    ),
                    reference.next().unwrap()
                );
            }
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn world_registration_filters_and_topology_changes() {
    use mds_bullet_core::{
        body::{BodyInit, RigidBody},
        math::Transform,
        softbody::CollisionFilter,
    };
    let mut world = SoftWorld::new(DbvtPolicy::GenericReference);
    let mut rigids = [RigidBody::new(BodyInit {
        mass: 0.,
        local_inertia: Vec3::ZERO,
        linear_damping: 0.,
        angular_damping: 0.,
        center_of_mass: Transform::IDENTITY,
    })];
    let proxy = RigidProxy {
        body: 0,
        shape_id: 2,
        shape: Shape::Sphere { radius: 0.625 },
        filter: CollisionFilter { group: 2, mask: 1 },
    };
    for mask in [0, 2] {
        let b = SoftBody::rope(Vec3([0.1, 0.8, 0.03]), Vec3([3., 2., -1.]), 2, 2);
        world.add(b, CollisionFilter { group: 1, mask });
    }
    world.predict(1. / 60., Vec3::ZERO);
    world.solve(&mut rigids, &[proxy], &[]);
    assert_eq!(world.bodies()[0].rigid_contacts(), 0);
    assert_eq!(world.bodies()[1].rigid_contacts(), 1);
    assert_eq!(world.remove(0).rigid_contacts(), 0);
    assert_eq!(world.bodies()[0].rigid_contacts(), 1);
    assert!(world.edit(0).cut_link(1, 2, 0.5));
    world.predict(1. / 60., Vec3::ZERO);
    world.solve(&mut rigids, &[proxy], &[]);
    assert_eq!(world.bodies()[0].nodes().len(), 6);
}

#[test]
fn debug_draw() {
    use mds_bullet_core::{
        diagnostics::DebugDraw,
        softbody::{DrawFlags, Note},
    };
    struct Recorder {
        hash: u64,
        lines: usize,
        labels: usize,
    }
    impl Recorder {
        fn word(&mut self, word: u32) {
            for byte in word.to_le_bytes() {
                self.hash = (self.hash ^ u64::from(byte)).wrapping_mul(1099511628211);
            }
        }
        fn vector(&mut self, v: Vec3) {
            for x in v.0 {
                self.word(x.to_bits());
            }
        }
    }
    impl DebugDraw for Recorder {
        fn line(&mut self, a: Vec3, b: Vec3, c: Vec3) {
            self.lines += 1;
            self.vector(a);
            self.vector(b);
            self.vector(c);
        }
        fn text(&mut self, p: Vec3, s: &str) {
            self.labels += 1;
            self.vector(p);
            for byte in s.bytes() {
                self.word(u32::from(byte));
            }
        }
    }
    let mut b = SoftBody::patch(
        [
            Vec3([-2., 4., 1.]),
            Vec3([3., 2., -1.]),
            Vec3([-3., 3., 5.]),
            Vec3([1., 5., 5.]),
        ],
        [5, 4],
        3,
        true,
    )
    .unwrap();
    b.append_tetra([0, 1, 6, 10]);
    b.set_pose(true, true);
    b.append_note(Note::centered(
        "test",
        Vec3([0.1, 0.2, 0.3]),
        &b.faces()[2].nodes,
    ));
    let mut world = SoftWorld::new(DbvtPolicy::GenericReference);
    world.add(b, Default::default());
    world.predict(1. / 60., Vec3([0., -9.81, 0.]));
    world.solve(&mut [], &[], &[]);
    let mut output = String::new();
    for i in 0..5 {
        let mut d = Recorder {
            hash: 14695981039346656037,
            lines: 0,
            labels: 0,
        };
        match i {
            0 => world.draw(&mut d, &[], &[], DrawFlags::STANDARD),
            1 => world.draw(&mut d, &[], &[], 255),
            2 => world.bodies()[0].draw_frame(&mut d),
            3 => world.bodies()[0].draw_infos(&mut d, true, true),
            _ => world.draw_trees(0, &mut d, DrawFlags::NODE_TREE, 0, 0),
        }
        writeln!(output, "{i} {} {} {:016x}", d.lines, d.labels, d.hash).unwrap();
    }
    assert_eq!(output, include_str!("fixtures/softbody-draw.txt"));
}

#[test]
fn triangle_contacts() {
    use mds_bullet_core::{
        body::{BodyInit, RigidBody},
        math::Transform,
    };
    let mut reference = include_str!("fixtures/softbody-concave.txt").lines();

    for s in 0..3 {
        let mut body = SoftBody::rope(Vec3([0.1, 0.17, 0.03]), Vec3([3., 2., -1.]), 2, 2);
        body.config.position_iterations = 3;
        let mut rigids = [RigidBody::new(BodyInit {
            mass: if s == 2 { 0. } else { 2. },
            local_inertia: if s == 2 {
                Vec3::ZERO
            } else {
                Vec3([1., 2., 3.])
            },
            center_of_mass: Transform::IDENTITY,
            linear_damping: 0.,
            angular_damping: 0.,
        })];
        if s == 0 {
            body.append_anchor(0, 0, &rigids, true);
        }
        body.set_velocity(Vec3([0.2, -1., 0.1]));
        let mut world = SoftWorld::new(DbvtPolicy::GenericReference);
        world.add(body, Default::default());
        use mds_bullet_core::{
            collision::Surface,
            mesh::{Mesh, MeshPart},
            softbody::SurfaceProxy,
        };
        let mut part = MeshPart::default();
        part.add_triangle(
            [
                Vec3([-5., 0., -5.]),
                Vec3([0., 0., 5.]),
                Vec3([5., 0., -5.]),
            ],
            None,
        );
        let mesh = Mesh {
            parts: vec![part],
            ..Default::default()
        };
        let proxy = SurfaceProxy {
            body: 0,
            surface: Surface::Mesh(&mesh, 0.),
            filter: Default::default(),
        };
        for t in 0..12 {
            world.predict(1. / 60., Vec3([0., -9.81, 0.]));
            world.solve_with_surfaces(&mut rigids, &[], &[proxy], &[]);
            let body = &world.bodies()[0];
            assert_eq!(
                format!(
                    "{s} {t} {} {} {} {:016x}",
                    body.nodes().len(),
                    body.links().len(),
                    body.faces().len(),
                    rigid_state_hash(body, Some(&rigids[0]))
                ),
                reference.next().unwrap()
            );
        }
        assert_eq!(world.clear_surface_cache(1), 0);
        assert_eq!(world.clear_surface_cache(0), usize::from(s != 0));
        assert_eq!(world.clear_surface_cache(0), 0);
    }
    assert!(reference.next().is_none());
}
