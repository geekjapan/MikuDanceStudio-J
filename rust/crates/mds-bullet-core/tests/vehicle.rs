//! Bullet 2.75 車両の比較。参照値は 56cc6c79 の recipes/bullet275/bullet-src/src
//! から GCC 13 x86-64、-O2 -ffp-contract=off で採取した。
//! 当時の rust/crates/mds-bullet-sys/shim/det_math.h を強制インクルードし、
//! 旧版と Rust 側で同じ mds-crtmath の UCRT 互換関数を使って車両の演算を比較した。
//! glibc の三角関数を使うと 1,208 語中 17 語が異なる。
//! 1 行は updateVehicle 後の速度 7 語と 4 輪各 36 語。各語は f32 のビット列。
//! 初期化、入力、車輪順と記録順は下記の比較関数に対応する。

use mds_bullet_core::{
    body::{BodyInit, RigidBody},
    math::{Basis, Quat, Transform, Vec3},
    vehicle::{
        ClosestHit, DefaultVehicleRaycaster, RayHit, RaycastVehicle, VehicleRaycaster,
        VehicleTuning, WheelConfig,
    },
    world_objects::{BodyDesc, Pose, WorldObjects},
    InvalidArgument,
};

const X: Vec3 = Vec3([1.0, 0.0, 0.0]);
const Y: Vec3 = Vec3([0.0, 1.0, 0.0]);
const Z: Vec3 = Vec3([0.0, 0.0, 1.0]);

fn chassis() -> RigidBody {
    RigidBody::new(BodyInit {
        mass: 1250.0,
        local_inertia: Vec3([600.0, 800.0, 500.0]),
        center_of_mass: Transform::IDENTITY,
        linear_damping: 0.0,
        angular_damping: 0.0,
    })
}

fn wheel() -> WheelConfig {
    WheelConfig {
        connection: Vec3::ZERO,
        direction: Vec3([0.0, 0.0, -1.0]),
        axle: X,
        rest_length: 0.625,
        radius: 0.375,
        tuning: VehicleTuning::default(),
        front: false,
    }
}

#[test]
fn matches_four_wheels_over_eight_steps() {
    let mut body = chassis();
    body.set_center_of_mass_transform(Transform {
        basis: Basis::from_rotation(Quat([0.0, 0.0, 0.6, 0.8])),
        origin: Vec3([1.0, -2.0, 3.0]),
    });
    body.set_linear_velocity(Vec3([4.0, -6.0, -1.5]));
    body.set_angular_velocity(Vec3([0.125, -0.25, 0.5]));
    body.set_linear_factor(Vec3([1.0, 0.75, 1.0]));
    body.set_angular_factor(Vec3([0.75, 1.0, 0.5]));
    let mut car = RaycastVehicle::default();
    for i in 0..4 {
        let w = car.add_wheel(
            &body,
            WheelConfig {
                connection: Vec3([
                    if i % 2 == 1 { 0.75 } else { -0.75 },
                    if i < 2 { 1.25 } else { -1.25 },
                    0.0,
                ]),
                front: i < 2,
                tuning: VehicleTuning {
                    max_suspension_travel_cm: 20.0,
                    friction_slip: if i % 2 == 1 { 0.5 } else { 10.5 },
                    ..VehicleTuning::default()
                },
                ..wheel()
            },
        );
        w.steering = if i < 2 { 0.25 } else { 0.0 };
    }
    car.reset_suspension();
    let mut reference = include_str!("fixtures/vehicle.txt").lines();
    for frame in 0..8 {
        for (i, w) in car.wheels.iter_mut().enumerate() {
            w.engine_force = if frame < 3 && i >= 2 { 7000.0 } else { 0.0 };
            w.brake = if frame > 3 { 120.0 } else { 0.0 };
        }
        let mut rays = 0;
        car.update_vehicle(
            &mut body,
            &mut |from: Vec3, to: Vec3| {
                let n = rays;
                rays += 1;
                if frame == 3 || (frame == 1 && n == 2) || (frame == 6 && n < 2) {
                    return None;
                }
                let fraction = if frame == 4 {
                    0.0625
                } else {
                    0.5 + n as f32 * 0.125
                };
                let normal = match frame {
                    2 => Vec3([0.0, 0.6, 0.8]),
                    5 => Y,
                    _ => Z,
                };
                Some(RayHit {
                    point: from.add(to.sub(from).scale(fraction)),
                    normal,
                    fraction,
                })
            },
            1.0 / 60.0,
        );
        assert_eq!(rays, 4);
        let state = body.snapshot();
        let mut actual = vec![car.speed_kmh()];
        actual.extend(state.linear_velocity.0);
        actual.extend(state.angular_velocity.0);
        for w in &car.wheels {
            actual.extend([
                w.rotation,
                w.delta_rotation,
                w.suspension_relative_velocity,
                w.clipped_inv_contact_dot,
                w.suspension_force,
                w.skid_info,
            ]);
            let r = w.raycast;
            actual.extend([
                u8::from(r.in_contact) as f32,
                u8::from(r.fixed_ground) as f32,
                r.suspension_length,
            ]);
            for vector in [
                r.hard_point,
                r.direction,
                r.axle,
                r.contact_normal,
                r.contact_point,
                w.world.origin,
            ] {
                actual.extend(vector.0);
            }
            actual.extend(w.world.basis.0.into_iter().flatten());
        }
        let expected: Vec<_> = reference
            .next()
            .unwrap()
            .split_whitespace()
            .map(|word| u32::from_str_radix(word, 16).unwrap())
            .collect();
        assert_eq!(actual.len(), 151);
        assert_eq!(actual.len(), expected.len());
        for (index, (value, bits)) in actual.into_iter().zip(expected).enumerate() {
            assert_eq!(value.to_bits(), bits, "frame {frame}, word {index}");
        }
    }
    assert!(reference.next().is_none());
}

#[test]
fn closest_result_requires_a_rigid_body_with_contact_response() {
    for (rigid_body, contact_response) in
        [(false, false), (false, true), (true, false), (true, true)]
    {
        let mut raycaster = DefaultVehicleRaycaster(|_, _| {
            Some(ClosestHit {
                hit: RayHit {
                    point: Z,
                    normal: Z.scale(4.0),
                    fraction: 0.5,
                },
                rigid_body,
                contact_response,
            })
        });
        let result = raycaster.cast_ray(Z.scale(2.0), Vec3::ZERO);
        assert_eq!(
            result,
            (rigid_body && contact_response).then_some(RayHit {
                point: Z,
                normal: Z,
                fraction: 0.5
            })
        );
    }
}

#[test]
fn longitudinal_drive_survives_zero_grip_without_side_impulse() {
    let mut body = chassis();
    let mut car = RaycastVehicle::default();
    let w = car.add_wheel(&body, wheel());
    w.config.tuning.friction_slip = 0.0;
    w.engine_force = 1250.0;
    w.brake = 1.0;
    car.update_vehicle(
        &mut body,
        &mut |_, to| {
            Some(RayHit {
                point: to,
                normal: Z,
                fraction: 1.0,
            })
        },
        1.0,
    );
    assert_eq!(car.wheels[0].skid_info, 0.0);
    assert_eq!(body.snapshot().linear_velocity, Y);
}

#[test]
fn update_action_checks_handle_and_uses_the_solver_body() {
    let mut world = WorldObjects::public();
    let handle = world
        .create_public_body(BodyDesc {
            shape_kind: 0,
            shape_params: [1.0, 0.0, 0.0, 0.0],
            mass: 1.0,
            pose: Pose {
                position: Vec3::ZERO,
                rotation: Quat::IDENTITY,
            },
            kinematic: false,
            linear_damping: 0.0,
            angular_damping: 0.0,
            restitution: 0.0,
            friction: 0.5,
            filter: None,
        })
        .unwrap();
    let mut car = RaycastVehicle::default();
    car.add_wheel(&world.bodies()[0], wheel());
    let mut rays = |_, _| {
        Some(RayHit {
            point: Z.negate().scale(0.5),
            normal: Z,
            fraction: 0.5,
        })
    };
    assert_eq!(
        car.update_action(&mut WorldObjects::public(), handle, &mut rays, 0.5),
        Err(InvalidArgument)
    );
    car.update_action(&mut world, handle, &mut rays, 0.5)
        .unwrap();
    assert_eq!(world.bodies()[0].snapshot().linear_velocity, Z.scale(1.47));
}

#[test]
fn transforms_and_debug_lines_keep_the_last_ground_contact() {
    let body = chassis();
    let mut car = RaycastVehicle::default();
    assert_eq!(car.coordinate_system(), [0, 2, 1]);
    assert_eq!(car.set_coordinate_system([3, 1, 2]), Err(InvalidArgument));
    car.set_coordinate_system([0, 1, 2]).unwrap();
    assert_eq!(car.forward_vector(&body), Z);
    let w = car.add_wheel(&body, wheel());
    let point = Vec3([0.0, 0.0, -0.75]);
    let depth = w.ray_cast(&body, &mut |from, to| {
        assert_eq!(from, Vec3::ZERO);
        assert_eq!(to, Z.negate());
        Some(RayHit {
            point,
            normal: Z,
            fraction: 0.75,
        })
    });
    assert_eq!(depth, 0.75);
    let mut lines = Vec::new();
    car.debug_draw(|from, to, color| lines.push((from, to, color)));
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].1, point);
    assert_eq!(lines[1].2, Z.scale(255.0));

    car.wheels[0].update_transform(Transform {
        basis: Basis::IDENTITY,
        origin: Z,
    });
    let origin = Z.scale(0.625);
    assert_eq!(car.wheels[0].world.origin, origin);
    assert!(!car.wheels[0].raycast.in_contact);
    assert!(car.wheels[0].raycast.fixed_ground);
    lines.clear();
    car.debug_draw(|from, to, color| lines.push((from, to, color)));
    let color = Vec3([255.0, 0.0, 255.0]);
    assert_eq!(
        lines,
        [(origin, origin.add(X), color), (origin, point, color)]
    );
    let w = &mut car.wheels[0];
    assert_eq!(w.ray_cast(&body, &mut |_, _| None), -1.0);
    assert!(!w.raycast.fixed_ground);
    assert_eq!(w.raycast.suspension_length, w.config.rest_length);
}

#[test]
fn suspension_clamps_the_impulse_without_changing_the_reported_force() {
    let mut body = chassis();
    let mut car = RaycastVehicle::default();
    let w = car.add_wheel(&body, wheel());
    w.config.tuning.suspension_stiffness = 100.0;
    let mut rays = |_, _| {
        Some(RayHit {
            point: Z.scale(-0.5),
            normal: Z,
            fraction: 0.5,
        })
    };
    car.update_vehicle(&mut body, &mut rays, 0.25);
    assert_eq!(car.wheels[0].suspension_force, 62500.0);
    assert_eq!(
        body.snapshot().linear_velocity,
        Z.scale(1500.0 * (1.0 / 1250.0))
    );
}
