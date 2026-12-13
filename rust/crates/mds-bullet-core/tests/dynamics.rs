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
