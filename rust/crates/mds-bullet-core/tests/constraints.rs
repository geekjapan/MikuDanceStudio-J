//! 旧版 56cc6c79 の getInfo1/getInfo2 を GCC 13、det_math.h、-ffp-contract=off で実行。
//! 各行に名前、行番号、J1 線形・J1 回転・J2 回転、誤差、CFM、上下限のビット列を保存。
use mds_bullet_core::{
    activation::{BodyActivation, CollisionClassification},
    body::{BodyInit, RigidBody},
    constraints::{hinge2, universal, Constraint, Hinge},
    islands::IslandObject,
    joint_rows::JointStep,
    math::{Basis, Quat, Transform, Vec3},
    solver::{GroupSelection, GroupSolver, SolverMode, SolverWorkspace, TypedConstraint},
};
const X: Vec3 = Vec3([1., 0., 0.]);
const Y: Vec3 = Vec3([0., 1., 0.]);
const Z: Vec3 = Vec3([0., 0., 1.]);
const IDS: [usize; 2] = [0, 1];
fn pos(x: f32, y: f32, z: f32) -> Transform {
    Transform {
        origin: Vec3([x, y, z]),
        ..Transform::IDENTITY
    }
}
fn frames() -> [Transform; 2] {
    [pos(0.25, -0.5, 0.125), pos(-0.25, 0.125, 0.5)]
}
fn bodies() -> [RigidBody; 2] {
    let mut tb = pos(-0.125, 0.5, 0.25);
    tb.basis = Basis::from_rotation(Quat::from_axis_angle(Z, 0.5));
    let mut bodies = [(1., pos(0.5, 1., 0.)), (2., tb)].map(|(mass, center_of_mass)| {
        RigidBody::new(BodyInit {
            mass,
            center_of_mass,
            local_inertia: Vec3([1., 2., 4.]).scale(mass),
            linear_damping: 0.,
            angular_damping: 0.,
        })
    });
    bodies[0].set_linear_velocity(Vec3([-1., 2., 3.]));
    bodies[1].set_linear_velocity(Vec3([1., 0., -1.]));
    bodies[0].set_angular_velocity(Vec3([2., -1., -4.]));
    bodies[1].set_angular_velocity(Vec3([1., 1., 3.]));
    bodies
}
fn point() -> Constraint {
    Constraint::Point2Point {
        bodies: IDS,
        pivots: frames().map(|t| t.origin),
        impulse_clamp: 0.375,
    }
}
fn compare(name: &str, c: Constraint) {
    compare_at(name, c, bodies());
}
fn compare_at(name: &str, mut c: Constraint, pair: [RigidBody; 2]) {
    let rows = c.rows(
        pair.each_ref().map(RigidBody::snapshot),
        JointStep {
            fps: 60.,
            erp: 0.2,
            iterations: 10,
        },
    );
    let expected: Vec<_> = include_str!("fixtures/constraints.txt")
        .lines()
        .filter(|line| line.split_whitespace().next() == Some(name))
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(rows.as_slice().len(), expected.len(), "{name}");
    for (i, (row, line)) in rows.as_slice().iter().zip(expected).enumerate() {
        assert_eq!(line.split_whitespace().count(), 15);
        let fields = row
            .j1_linear
            .0
            .into_iter()
            .chain(row.j1_angular.0)
            .chain(row.j2_angular.0)
            .chain([
                row.positional_rhs,
                row.cfm,
                row.lower_impulse,
                row.upper_impulse,
            ]);
        for (j, (value, bits)) in fields.zip(line.split_whitespace().skip(2)).enumerate() {
            let expected = f32::from_bits(u32::from_str_radix(bits, 16).unwrap());
            assert_eq!(value, expected, "{name} row={i} field={j}");
        }
    }
}
#[test]
fn point_and_hinge_rows_match_legacy() {
    compare("point", point());
    let mut h = Hinge::new(IDS, frames());
    compare("hinge", Constraint::Hinge(h));
    h.motor.enabled = true;
    h.motor.target_velocity = 0.75;
    h.motor.max_motor_force = 0.5;
    compare("motor", Constraint::Hinge(h));
    h.set_limit(-0.25, 0.25);
    compare("limit", Constraint::Hinge(h));
}
#[test]
fn universal_and_suspension_rows_match_legacy() {
    let anchor = Vec3([0.25, 0.5, -0.5]);
    let world = [Transform::IDENTITY; 2];
    compare(
        "universal",
        Constraint::SixDof(Box::new(universal(IDS, world, anchor, Z, Y))),
    );
    compare(
        "hinge2",
        Constraint::SixDof(Box::new(hinge2(IDS, world, anchor, Z, X))),
    );
}
#[test]
fn mixed_constraints_share_solver_slots_and_write_back() {
    let mut objects = IDS.map(|_| IslandObject {
        activation: BodyActivation::default(),
        classification: CollisionClassification::Dynamic,
        contact_response: true,
        island_tag: 0,
        companion_id: -1,
        hit_fraction: 1.,
    });
    let mut bodies = bodies();
    let mut joints = [
        point(),
        Constraint::Hinge(Hinge::new(IDS, [Transform::IDENTITY; 2])),
    ];
    let mut workspace = SolverWorkspace::default();
    let mut solver = GroupSolver::setup_constraints(
        &mut workspace,
        &mut objects,
        &bodies,
        &mut joints,
        &mut [],
        GroupSelection {
            bodies: &IDS,
            joints: &IDS,
            manifolds: &[],
        },
        1. / 60.,
        SolverMode::Simd,
    )
    .unwrap();
    assert_eq!(solver.joint_rows.len(), 8);
    assert_eq!(solver.bodies.live_len(), 3);
    solver
        .iterate_constraints(&bodies, &joints, |_, _| {})
        .unwrap();
    assert!(solver.joint_rows[..3]
        .iter()
        .all(|row| row.applied_impulse.abs() <= 0.375));
    solver.writeback(&mut bodies, &mut []);
    let [a, b] = bodies.each_ref().map(RigidBody::snapshot);
    let line = include_str!("fixtures/constraints.txt")
        .lines()
        .find(|line| line.starts_with("velocities "))
        .unwrap();
    assert_eq!(line.split_whitespace().count(), 13);
    let velocities = [
        a.linear_velocity,
        a.angular_velocity,
        b.linear_velocity,
        b.angular_velocity,
    ]
    .into_iter()
    .flat_map(|v| v.0);
    for (v, bits) in velocities.zip(line.split_whitespace().skip(1)) {
        assert_eq!(v, f32::from_bits(u32::from_str_radix(bits, 16).unwrap()));
    }
    assert_ne!(a.linear_velocity, Vec3([-1., 2., 3.]));
    assert!(
        a.linear_velocity
            .add(b.linear_velocity.scale(2.))
            .sub(Vec3([1., 2., 1.]))
            .length()
            < 1e-5
    );
}

fn tilted() -> [RigidBody; 2] {
    let mut pair = bodies();
    let mut world = pair[1].snapshot().world;
    world.basis = Basis::from_rotation(Quat::from_axis_angle(X, 0.375));
    pair[1].set_center_of_mass_transform(world);
    pair
}

#[test]
fn slider_rows_match_legacy() {
    use mds_bullet_core::constraints::Slider;
    let mut s = Slider::new(IDS, frames(), true);
    compare("slider", Constraint::Slider(s));
    s.linear.enabled = true;
    s.linear.max_motor_force = 0.125;
    s.linear.target_velocity = 0.5;
    s.angular.enabled = true;
    s.angular.target_velocity = -0.25;
    s.angular.max_motor_force = 0.25;
    s.angular.lower = -1.;
    s.angular.upper = 1.;
    compare("slidermotor", Constraint::Slider(s));
    let mut r = Slider::new(IDS, frames(), false);
    r.linear.lower = -0.25;
    r.linear.upper = 0.25;
    r.angular.lower = -0.1;
    r.angular.upper = 0.1;
    r.limit_damping = [0.5, 0.25];
    compare_at("sliderlimit", Constraint::Slider(r), tilted());
}
#[test]
fn linear_pair_and_single_bilateral_match_legacy() {
    use mds_bullet_core::constraints::pair::{
        resolve_single_bilateral, LinearContact, Solve2LinearConstraint,
    };
    let bodies = tilted().each_ref().map(RigidBody::snapshot);
    let [a, b] = frames().map(|t| t.origin);
    let contacts = [
        LinearContact {
            normal: X,
            depth: 0.4,
            relative: [a, b],
        },
        LinearContact {
            normal: Z,
            depth: -0.2,
            relative: [b, a],
        },
    ];
    let solve = Solve2LinearConstraint {
        tau: 0.3,
        damping: 0.8,
    };
    let values = solve
        .unilateral(bodies, contacts)
        .into_iter()
        .chain(solve.bilateral(bodies, contacts))
        .chain([resolve_single_bilateral(bodies, [a, b], Z)]);
    let line = include_str!("fixtures/constraints.txt")
        .lines()
        .find(|line| line.starts_with("solve2 "))
        .unwrap();
    assert_eq!(line.split_whitespace().count(), 6);
    for (value, hex) in values.zip(line.split_whitespace().skip(1)) {
        assert_eq!(value.to_bits(), u32::from_str_radix(hex, 16).unwrap());
    }
}

#[test]
fn cone_twist_ellipse_fixed_swing_and_motor_match_legacy() {
    use mds_bullet_core::constraints::ConeTwist;
    let mut c = ConeTwist::new(IDS, frames());
    c.swing = [0.2, 0.3];
    c.twist = 0.1;
    compare_at("twist", Constraint::ConeTwist(c), tilted());
    let pair = || {
        let mut pair = bodies();
        let mut world = pair[1].snapshot().world;
        world.basis = Basis::from_rotation(
            Quat::from_axis_angle(Z, 0.5)
                .multiply(Quat::from_axis_angle(Y, 0.25))
                .multiply(Quat::from_axis_angle(X, 0.375)),
        );
        pair[1].set_center_of_mass_transform(world);
        pair
    };
    compare_at("cone", Constraint::ConeTwist(c), pair());
    c.swing = [0.; 2];
    c.twist = 0.;
    compare_at("fixed", Constraint::ConeTwist(c), pair());
    c.twist = 0.1;
    for (name, swing) in [("coney", [0.2, 0.]), ("conez", [0., 0.3])] {
        c.swing = swing;
        compare_at(name, Constraint::ConeTwist(c), pair());
    }
    c.swing = [0.2, 0.3];
    c.motor_enabled = true;
    c.set_motor_target(Quat::from_axis_angle(Y, 0.5).multiply(Quat::from_axis_angle(X, 0.375)));
    compare_at("conemotor", Constraint::ConeTwist(c), pair());
}

#[test]
fn contact_copy_writes_impulses_without_mutating_source() {
    use mds_bullet_core::{
        constraints::pair::ContactConstraint, contact::PairManifold,
        contact_solver::ContactManifold, shape::Shape,
    };
    let mut pair = bodies();
    let shape = Shape::Sphere { radius: 1. };
    let mut source = PairManifold::new(shape, shape).unwrap();
    source.process(
        pair[0].contact_body(),
        pair[1].contact_body(),
        &mut Default::default(),
    );
    assert_eq!(source.contacts().len(), 1);
    let mut points = source.contacts().to_vec();
    let mut copy = ContactConstraint::from_manifold(&ContactManifold::new(IDS, &mut points));
    let mut manifolds = [copy.manifold()];
    let mut objects = IDS.map(|_| IslandObject {
        activation: BodyActivation::default(),
        classification: CollisionClassification::Dynamic,
        contact_response: true,
        island_tag: 0,
        companion_id: -1,
        hit_fraction: 1.,
    });
    let mut workspace = SolverWorkspace::default();
    let mut joints = [point()];
    let mut solver = GroupSolver::setup_constraints(
        &mut workspace,
        &mut objects,
        &pair,
        &mut joints,
        &mut manifolds,
        GroupSelection {
            bodies: &IDS,
            joints: &[0],
            manifolds: &[0],
        },
        1. / 60.,
        SolverMode::Simd,
    )
    .unwrap();
    solver
        .iterate_constraints(&pair, &joints, |_, _| {})
        .unwrap();
    solver.writeback(&mut pair, &mut manifolds);
    assert!(copy.points[0].applied_impulse > 0.);
    assert_eq!(points[0].applied_impulse, 0.);
}
