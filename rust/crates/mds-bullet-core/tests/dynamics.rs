//! 56cc6c79、GCC 13、det_math.h、-ffp-contract=off。旧版の簡易ワールドは
//! 抽象クラスのため、未実装の描画・アクション登録メソッドだけを空実装にした。
//! 行はモード、フレーム、剛体座標、速度、角速度、描画用座標、追加値の順。
use mds_bullet_core::{
    dbvt::DbvtPolicy,
    discrete_collision_world::DiscreteCollisionWorld,
    dynamics::SimpleDynamicsWorld,
    math::{Quat, Vec3},
    world_objects::{BodyDesc, BodyHandle, Pose},
};
const POLICY: DbvtPolicy = DbvtPolicy::GenericReference;
fn ball(y: f32) -> BodyDesc {
    BodyDesc {
        shape_kind: 0,
        shape_params: [0.25, 0., 0., 0.],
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
fn floor() -> BodyDesc {
    BodyDesc {
        shape_kind: 1,
        shape_params: [5., 0.5, 5., 0.],
        mass: 0.,
        ..ball(-0.5)
    }
}
fn compare(
    world: &DiscreteCollisionWorld,
    handle: BodyHandle,
    mode: usize,
    frame: usize,
    extra: &[f32],
) {
    let state = world.objects().bodies()[world.objects().index(handle).unwrap()].snapshot();
    let motion = world.public_transform(handle).unwrap().origin;
    let values = [
        state.world.origin,
        state.linear_velocity,
        state.angular_velocity,
        motion,
    ]
    .into_iter()
    .flat_map(|v| v.0)
    .chain(extra.iter().copied());
    let key = format!("{mode} {frame} ");
    let line = include_str!("fixtures/dynamics.txt")
        .lines()
        .find_map(|s| s.strip_prefix(&key))
        .unwrap();
    assert_eq!(line.split_whitespace().count(), 12 + extra.len());
    for (i, (v, hex)) in values.zip(line.split_whitespace()).enumerate() {
        let expected = f32::from_bits(u32::from_str_radix(hex, 16).unwrap());
        assert_eq!(v, expected, "{key}field={i}");
    }
}

#[test]
fn simple_variable_step_gravity_force_and_motion_match_legacy() {
    let mut world = SimpleDynamicsWorld::new(POLICY);
    let a = world.create_body(ball(1.)).unwrap();
    world.create_body(floor()).unwrap();
    let body = world.body_mut(a).unwrap();
    body.set_linear_velocity(Vec3([1., -0.5, 0.5]));
    body.add_force(Vec3([0., 1., 0.]));
    for frame in 0..4 {
        assert_eq!(world.step_simulation(0.125), Ok(1));
        compare(world.collision(), a, 0, frame, &[]);
    }
}
#[test]
fn simple_removal_preserves_moved_proxy_and_live_contacts() {
    let mut world = SimpleDynamicsWorld::new(POLICY);
    world.set_gravity(Vec3::ZERO).unwrap();
    let removed = world.create_body(ball(8.)).unwrap();
    world.create_body(floor()).unwrap();
    let moved = world.create_body(ball(0.2)).unwrap();
    world.step_simulation(0.125).unwrap();
    assert_eq!(world.collision().manifolds().len(), 1);
    world.remove_body(removed).unwrap();
    assert!(world.remove_body(removed).is_err());
    assert_eq!(world.collision().objects().index(moved).unwrap(), 0);
    world.step_simulation(0.125).unwrap();
    assert_eq!(
        world
            .collision()
            .ray_test(Vec3([0., 2., 0.]), Vec3::ZERO, [1, -1])
            .unwrap()
            .body,
        moved
    );
}

use mds_bullet_core::{
    constraints::Constraint,
    dynamics::{Ccd, ContinuousDynamicsWorld, DynamicsWorld},
    vehicle::{RaycastVehicle, WheelConfig},
};

#[test]
fn continuous_world_matches_legacy_toi_and_interpolation() {
    let mut world = ContinuousDynamicsWorld::new(POLICY);
    world.set_gravity(Vec3::ZERO).unwrap();
    let a = world.create_body(ball(2.)).unwrap();
    world.create_body(floor()).unwrap();
    world
        .body_mut(a)
        .unwrap()
        .set_linear_velocity(Vec3([0., -4., 0.]));
    world
        .set_ccd(
            a,
            Ccd {
                motion_threshold: 0.,
                swept_sphere_radius: 0.2,
            },
        )
        .unwrap();
    assert_eq!(world.step_simulation(1., 0, 1. / 60., |_| {}), Ok(1));
    compare(world.collision(), a, 1, 0, &[world.time_of_impact()]);
}

#[test]
fn registered_point_constraint_matches_legacy_and_restores_collision() {
    let mut world = DynamicsWorld::new(POLICY);
    world.set_gravity(Vec3::ZERO).unwrap();
    let a = world.create_body(ball(1.)).unwrap();
    let b = world.create_body(floor()).unwrap();
    let make = |bodies| Constraint::Point2Point {
        bodies,
        pivots: [Vec3([0., -0.25, 0.]), Vec3([0., 1., 0.])],
        impulse_clamp: 0.125,
    };
    assert!(world.add_constraint([a, a], false, make).is_err());
    assert!(world
        .add_constraint([a, b], false, |_| make([1, 0]))
        .is_err());
    let idx = world.add_constraint([a, b], true, make).unwrap();
    for frame in 0..4 {
        world.step_simulation(0.125, 0, 1. / 60., |_| {}).unwrap();
        compare(world.collision(), a, 2, frame, &[]);
    }
    assert_eq!(world.constraints().len(), 1);
    assert!(world
        .collision()
        .objects()
        .data()
        .iter()
        .all(|d| d.disabled_collision_refs.len() == 1));
    world.remove_constraint(idx).unwrap();
    assert!(world
        .collision()
        .objects()
        .data()
        .iter()
        .all(|d| d.disabled_collision_refs.is_empty()));
}

#[test]
fn registered_vehicle_casts_against_real_floor() {
    let mut world = DynamicsWorld::new(POLICY);
    world.set_gravity(Vec3::ZERO).unwrap();
    let a = world.create_body(ball(1.)).unwrap();
    world.create_body(floor()).unwrap();
    let mut vehicle = RaycastVehicle::default();
    vehicle.set_coordinate_system([0, 1, 2]).unwrap();
    vehicle.add_wheel(
        world.body_mut(a).unwrap(),
        WheelConfig {
            connection: Vec3([0.5, 0., 0.]),
            direction: Vec3([0., -1., 0.]),
            axle: Vec3([-1., 0., 0.]),
            rest_length: 0.875,
            radius: 0.25,
            tuning: Default::default(),
            front: true,
        },
    );
    world.add_vehicle(a, vehicle).unwrap();
    for frame in 0..4 {
        world.step_simulation(0.125, 0, 1. / 60., |_| {}).unwrap();
        let wheel = &world.vehicle_mut(a).unwrap().wheels[0];
        let [x, y, z] = wheel.raycast.contact_point.0;
        let extra = [
            wheel.raycast.suspension_length,
            wheel.suspension_force,
            x,
            y,
            z,
        ];
        compare(world.collision(), a, 3, frame, &extra);
    }
    assert!(world.remove_action(a));
    assert!(!world.remove_action(a));
}

#[test]
fn dbvt_notifies_both_ghosts_and_releases_separated_pairs() {
    let mut world = DynamicsWorld::new(POLICY);
    let a = world.create_body(ball(0.)).unwrap();
    world.add_sensor(a, true).unwrap();
    let b = world.create_body(ball(0.25)).unwrap();
    world.add_sensor(b, false).unwrap();
    world.detect();
    assert_eq!(world.overlaps(a).unwrap(), [b]);
    assert_eq!(world.overlaps(b).unwrap(), [a]);
    assert_eq!(
        world
            .ghost_ray_test(a, Vec3([0., 2., 0.]), Vec3([0., -1., 0.]), [1, -1])
            .unwrap()
            .body,
        b
    );
    assert_eq!(
        world.ghost(a).unwrap().pair_cache().unwrap().pairs().len(),
        1
    );
    world.set_public_transform(b, ball(5.).pose).unwrap();
    world.detect();
    assert!(world.overlaps(b).unwrap().is_empty());
    assert!(world
        .ghost(a)
        .unwrap()
        .pair_cache()
        .unwrap()
        .pairs()
        .is_empty());
    world.remove_action(a);
    assert!(world.ghost(a).is_none());
}

#[test]
fn registered_character_uses_real_ghost_pairs() {
    let mut world = DynamicsWorld::new(POLICY);
    let mut desc = ball(0.25);
    desc.kinematic = true;
    desc.filter = Some([32, -1]);
    let a = world.create_body(desc).unwrap();
    world.add_character(a, 0.3).unwrap();
    let b = world.create_body(floor()).unwrap();
    world
        .character_mut(a)
        .unwrap()
        .set_walk_direction(Vec3([0.125, 0., 0.]));
    world.step_simulation(0.125, 0, 1. / 60., |_| {}).unwrap();
    assert_eq!(world.overlaps(a).unwrap(), [b]);
    let p = world
        .collision()
        .objects()
        .body_transform(a)
        .unwrap()
        .origin;
    assert!(p.sub(Vec3([0.125, 0.25, 0.])).length() < 1e-5, "{p:?}");
}

#[test]
fn continuous_uses_previous_static_transform_for_relative_motion() {
    let mut world = ContinuousDynamicsWorld::new(POLICY);
    world.set_gravity(Vec3::ZERO).unwrap();
    let a = world.create_body(ball(2.)).unwrap();
    let b = world.create_body(floor()).unwrap();
    let ground = world.body_mut(b).unwrap();
    ground.set_center_of_mass_transform(mds_bullet_core::math::Transform::IDENTITY);
    ground.set_center_of_mass_transform(floor().pose.transform());
    world
        .body_mut(a)
        .unwrap()
        .set_linear_velocity(Vec3([0., -4., 0.]));
    world
        .set_ccd(
            a,
            Ccd {
                motion_threshold: 0.,
                swept_sphere_radius: 0.2,
            },
        )
        .unwrap();
    world.step_simulation(1., 0, 1. / 60., |_| {}).unwrap();
    compare(world.collision(), a, 4, 0, &[world.time_of_impact()]);
}
#[test]
fn discrete_world_swept_sphere_clamp_matches_legacy() {
    let mut world = DynamicsWorld::new(POLICY);
    world.set_gravity(Vec3::ZERO).unwrap();
    let a = world.create_body(ball(2.)).unwrap();
    world.create_body(floor()).unwrap();
    world
        .body_mut(a)
        .unwrap()
        .set_linear_velocity(Vec3([0., -4., 0.]));
    world
        .set_ccd(
            a,
            Ccd {
                motion_threshold: 0.5,
                swept_sphere_radius: 0.2,
            },
        )
        .unwrap();
    world.step_simulation(1., 0, 1. / 60., |_| {}).unwrap();
    compare(world.collision(), a, 5, 0, &[]);
}
