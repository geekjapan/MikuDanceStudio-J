//! 56cc6c79 のインライン関数を SSE と mds-crtmath で実行した結果。
use mds_bullet_core::{
    body::{BodyInit, RigidBody},
    math::{Basis, Quat, Transform, Vec3},
    narrowphase::Collider,
    shape::Shape,
};
use std::f32::consts::FRAC_PI_2;

fn check(kind: &str, case: usize, values: Vec<f32>) {
    let line = include_str!("fixtures/inline.txt")
        .lines()
        .filter(|s| s.starts_with(kind))
        .nth(case)
        .unwrap();
    let expected: Vec<_> = line
        .split_ascii_whitespace()
        .skip(1)
        .map(|v| u32::from_str_radix(v, 16).unwrap())
        .collect();
    assert_eq!(values.len(), expected.len());
    for (i, (n, bits)) in values.into_iter().zip(expected).enumerate() {
        assert_eq!(
            n.to_bits(),
            bits,
            "{kind} {case} [{i}] {n} vs {}",
            f32::from_bits(bits)
        );
    }
}

#[test]
fn euler_singularities_and_nonunit_negative_dot_slerp() {
    for (case, y) in [0., 0.37, -0.78, FRAC_PI_2, -FRAC_PI_2]
        .into_iter()
        .enumerate()
    {
        let (x, z) = (-0.5, 2.5);
        let m = Basis::from_euler_zyx(x, y, z);
        let mut values: Vec<_> = m.0.into_iter().flatten().collect();
        values.extend(m.euler_ypr());
        values.extend(m.euler_zyx().into_iter().flatten());
        let q = Quat::from_euler_zyx(z, y, x);
        let t = Quat([0.5, -0.25, -0.75, 0.125]);
        values.extend(q.0);
        values.push(q.rotation_angle());
        values.extend(q.axis().0);
        values.extend(q.nearest(t).0);
        values.extend(q.farthest(t).0);
        values.push(q.angle(t));
        values.extend(q.slerp(t, 0.25).0);
        check("rot", case, values);
    }
    let unit = Quat::IDENTITY;
    assert_eq!(unit.axis(), Vec3([1., 0., 0.]));
    assert_eq!(unit.slerp(unit, 0.25), unit);
    let x = Quat([1., 0., 0., 0.]);
    assert_eq!(unit.nearest(x), unit.farthest(x));
}

#[test]
fn static_and_dynamic_impulses_with_rotated_inertia() {
    for (case, mass) in [0., 2.].into_iter().enumerate() {
        let mut body = RigidBody::new(BodyInit {
            mass,
            local_inertia: Vec3([1., 2., 4.]),
            center_of_mass: Transform::IDENTITY,
            linear_damping: 0.,
            angular_damping: 0.,
        });
        body.set_center_of_mass_transform(Transform {
            origin: Vec3([3., 2., -1.]),
            basis: Basis::from_euler_zyx(0.5, -0.75, 0.25),
        });
        body.set_linear_factor(Vec3([1., 0., 0.25]));
        body.set_angular_factor(Vec3([0.5, 1., 0.]));
        let f = Vec3([3., 1., -2.]);
        let r = Vec3([-1., 0.5, 2.]);
        body.apply_force(f, r);
        body.apply_impulse(f, r);
        body.apply_solver_impulse(f, r, -0.25);
        let s = body.snapshot();
        let mut values: Vec<_> = [
            s.total_force,
            s.total_torque,
            s.linear_velocity,
            s.angular_velocity,
            s.velocity_at(r),
        ]
        .into_iter()
        .flat_map(|v| v.0)
        .collect();
        values.extend([
            s.impulse_denominator(r, f),
            s.angular_impulse_denominator(f),
        ]);
        check("body", case, values);
    }
}

#[test]
fn box_topology_and_margin_boundary() {
    let shape = Shape::Box {
        half_extents_without_margin: Vec3([1.2, 2.5, 0.125]).sub(Vec3([0.04; 3])),
    };
    let b = shape.box_features().unwrap();
    let mut values: Vec<_> = (0..8).flat_map(|i| b.vertex(i).unwrap().0).collect();
    values.extend((0..12).flat_map(|i| b.edge(i).unwrap()).flat_map(|v| v.0));
    let (dirs, count) = Collider::Primitive(shape).preferred();
    for (n, direction) in dirs.iter().take(count).enumerate() {
        let plane = b.plane(n).unwrap();
        values.extend(plane.normal.0);
        values.push(plane.offset);
        values.extend(direction.0);
    }
    for t in [0., 0.04, 0.05] {
        values.push(if b.inside(Vec3([-1.2, 0., 0.]), t) {
            1.
        } else {
            0.
        });
    }
    check("box", 0, values);
    assert!(b.edge(12).is_none() && b.vertex(8).is_none() && b.plane(6).is_none());
}

#[test]
fn empty_shape_ignores_scale_and_rotation() {
    use mds_bullet_core::collision::{CollisionShape, Surface};
    let surface = Surface::Empty {
        scale: Vec3([2., 1., -3.]),
        margin: 0.25,
    };
    let bounds = CollisionShape::Concave(surface).bounds(Transform {
        origin: Vec3([2.75, 1., -5.25]),
        basis: Basis::from_euler_zyx(0.2, 0.3, 0.4),
    });
    check("empty", 0, [bounds.min.0, bounds.max.0].concat());
    surface.process(bounds, |_| panic!("empty shape produced a triangle"));
}
