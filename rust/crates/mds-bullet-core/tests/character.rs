//! 56cc6c79 の Bullet 2.75 を GCC 13、det_math.h、-ffp-contract=off で実行。
//! 行はモード、フレーム、重複数、preStep 後および playerStep 後の座標。
//! 末尾の cast は番号、衝突時刻、法線、接触点。浮動小数点値は f32 のビット列。
use mds_bullet_core::{
    activation::BodyActivation,
    character::{CharacterWorld, GhostObject, KinematicCharacterController},
    contact::ContactBody,
    continuous::{ConvexShape, Sweep, Target},
    dispatcher::{CollisionDispatcher, DispatchObject},
    math::{Basis, Quat, Transform, Vec3},
    pair_cache::{ProxyKey, ProxyState},
    shape::Shape,
};

const REFERENCE: &str = include_str!("fixtures/character.txt");
const SPHERE: Shape = Shape::Sphere { radius: 0.5 };
const TRI: [Vec3; 3] = [
    Vec3([-2., 0., -2.]),
    Vec3([0., 0., 2.]),
    Vec3([2., 0., -2.]),
];

fn pos(x: f32, y: f32, z: f32) -> Transform {
    Transform {
        origin: Vec3([x, y, z]),
        ..Transform::IDENTITY
    }
}
fn block(half: [f32; 3]) -> Shape {
    Shape::Box {
        half_extents_without_margin: Vec3(half.map(|v| v - 0.04)),
    }
}
fn proxy(i: u32) -> ProxyKey {
    ProxyKey(i)
}
fn states() -> [ProxyState; 3] {
    [0, 1, 2].map(|uid| ProxyState {
        uid,
        group: if uid == 0 { 32 } else { 1 },
        mask: -1,
    })
}
fn reference(row: usize, skip: usize) -> Vec<f32> {
    REFERENCE
        .lines()
        .nth(row)
        .unwrap()
        .split_whitespace()
        .skip(skip)
        .map(|s| f32::from_bits(u32::from_str_radix(s, 16).unwrap()))
        .collect()
}

#[test]
fn character_legacy_sphere_capsule_floor_wall_and_timed_walk() {
    for mode in 0..3 {
        let activation = BodyActivation::default();
        let shape = if mode == 2 {
            Shape::CapsuleY {
                radius: 0.5,
                half_height: 0.5,
            }
        } else {
            SPHERE
        };
        let y = [0.5, 0.42, 1.][mode];
        let mut objects = [
            (shape, pos(0., y, 0.)),
            (block([4., 0.5, 4.]), pos(0., -0.5, 0.)),
            (block([0.5, 2., 4.]), pos(1.45, 1., 0.)),
        ]
        .map(|(shape, world)| DispatchObject {
            shape,
            contact: ContactBody {
                world,
                friction: 0.5,
                restitution: 0.,
            },
            activation: &activation,
            constraints: &[],
            processing_threshold: 1e18,
        });
        let mut world = CharacterWorld {
            objects: &mut objects,
            states: &states(),
            dispatcher: &mut CollisionDispatcher::new(),
            allowed_penetration: 0.04,
        };
        let mut player = KinematicCharacterController::new(proxy(0), 0.3);
        player.use_ghost_sweep = mode != 1;
        player.set_walk_direction(Vec3([0.125, 0., 0.0625]));
        player.ghost_mut().add_overlap(proxy(1), world.states);
        for step in 0..8 {
            if step == 3 {
                player.ghost_mut().add_overlap(proxy(2), world.states);
            }
            if step == 5 {
                player.set_velocity_for_time_interval(Vec3([-1., 0., 0.]), 0.1875);
            }
            let row = 8 * mode + step;
            let expected = reference(row, 3);
            assert_eq!(expected.len(), 6);
            let count = REFERENCE
                .lines()
                .nth(row)
                .unwrap()
                .split_whitespace()
                .nth(2)
                .unwrap()
                .parse::<usize>()
                .unwrap();
            assert_eq!(player.ghost().overlaps().len(), count);
            player.pre_step(&mut world);
            let pre = world.objects[0].contact.world.origin;
            player.player_step(&mut world, 0.125);
            let post = world.objects[0].contact.world.origin;
            for (a, b) in pre.0.into_iter().chain(post.0).zip(expected) {
                assert_eq!(a.to_bits(), b.to_bits(), "mode={mode} step={step}");
            }
        }
        for key in [proxy(2), proxy(1)] {
            player
                .ghost_mut()
                .remove_overlap(key, world.states, world.dispatcher);
        }
        assert!(world.dispatcher.manifolds().is_empty());
    }
}

#[test]
fn continuous_legacy_translation_moving_box_triangle_rotation() {
    for i in 0..4 {
        let mut a = Sweep {
            shape: ConvexShape::Primitive(SPHERE),
            from: pos(-3., 0., 0.),
            to: pos(1., 0., 0.),
        };
        let mut b = Sweep {
            shape: ConvexShape::Primitive(block([0.5, 2., 4.])),
            from: Transform::IDENTITY,
            to: Transform::IDENTITY,
        };
        match i {
            1 => b.to = pos(-1., 0., 0.),
            2 => {
                a.from = pos(0., 2., 0.);
                a.to = pos(0., -2., 0.);
                b.shape = ConvexShape::Triangle(TRI, 0.);
            }
            3 => b.to.basis = Basis::from_rotation(Quat::from_axis_angle(Vec3([0., 0., 1.]), 0.2)),
            _ => {}
        }
        let hit = a.time_of_impact(b, 0.).unwrap();
        let actual = std::iter::once(hit.fraction)
            .chain(hit.normal.0)
            .chain(hit.point.0)
            .collect::<Vec<_>>();
        let expected = reference(24 + i, 2);
        assert_eq!(actual.len(), expected.len());
        for (a, b) in actual.iter().zip(expected) {
            assert_eq!(a.to_bits(), b.to_bits(), "cast={i}");
        }
    }
}

#[test]
fn ghost_callback_is_symmetric_deduplicated_and_uses_swap_remove() {
    let mut ghosts = [
        Some(GhostObject::new(proxy(0))),
        Some(GhostObject::pair_caching(proxy(1))),
        None,
    ];
    let mut dispatcher = CollisionDispatcher::new();
    let states = states();
    for (a, b) in [(0, 1), (1, 0), (1, 2), (2, 0)] {
        GhostObject::pair_callback(
            &mut ghosts,
            [proxy(a), proxy(b)],
            true,
            &states,
            &mut dispatcher,
        );
    }
    let first = ghosts[0].as_ref().unwrap();
    assert!(first.pair_cache().is_none());
    assert_eq!(first.overlaps(), [proxy(1), proxy(2)]);
    let second = ghosts[1].as_ref().unwrap();
    assert_eq!(second.pair_cache().unwrap().pairs().len(), 2);
    let mut calls = Vec::new();
    second.ray_test(&states, [1, 32], Vec3::ZERO, TRI[0], |key, a, b| {
        calls.push((key, a, b))
    });
    assert_eq!(calls, [(proxy(0), Vec3::ZERO, TRI[0])]);
    GhostObject::pair_callback(
        &mut ghosts,
        [proxy(0), proxy(1)],
        false,
        &states,
        &mut dispatcher,
    );
    assert_eq!(ghosts[0].as_ref().unwrap().overlaps(), [proxy(2)]);
    assert_eq!(ghosts[1].as_ref().unwrap().overlaps(), [proxy(2)]);
    assert_eq!(
        ghosts[1]
            .as_ref()
            .unwrap()
            .pair_cache()
            .unwrap()
            .pairs()
            .len(),
        1
    );
}

#[test]
fn compound_closest_mesh_part_and_plane() {
    let cast = Sweep {
        shape: ConvexShape::Primitive(SPHERE),
        from: pos(0., 2., 0.),
        to: pos(0., -2., 0.),
    };
    let triangles = [(TRI, [4, 7])];
    let mesh = Target::Triangles {
        triangles: &triangles,
        margin: 0.,
    };
    let children = [(pos(0., -1., 0.), mesh), (Transform::IDENTITY, mesh)];
    let hit = cast
        .object_query_single(Target::Compound(&children), Transform::IDENTITY, 0., 1.)
        .unwrap();
    assert_eq!(hit.triangle, Some([4, 7]));
    assert_eq!(hit.fraction, 0.375);
    assert!(cast
        .object_query_single(mesh, Transform::IDENTITY, 0., 0.375)
        .is_none());
    let plane = Shape::StaticPlane {
        normal: Vec3([0., 1., 0.]),
        constant: 0.,
    };
    let hit = cast
        .object_query_single(Target::Primitive(plane), Transform::IDENTITY, 0., 1.)
        .unwrap();
    assert!((hit.fraction - 0.375).abs() < 1e-6);
}

#[test]
fn stationary_and_receding_sweeps_and_allowed_penetration() {
    let stationary = Sweep {
        shape: ConvexShape::Primitive(SPHERE),
        from: Transform::IDENTITY,
        to: Transform::IDENTITY,
    };
    let mut subject = Sweep {
        from: pos(1., 0., 0.),
        to: pos(1., 0., 0.),
        ..stationary
    };
    assert!(subject.time_of_impact(stationary, 0.).is_none());
    subject.to = pos(2., 0., 0.);
    assert!(subject.time_of_impact(stationary, 0.).is_none());
    subject.to = pos(0.99, 0., 0.);
    assert!(subject.time_of_impact(stationary, 0.04).is_none());
    assert_eq!(subject.time_of_impact(stationary, 0.).unwrap().fraction, 0.);
}

#[test]
fn warp_axis_clamping_and_legacy_jump_stubs() {
    let activation = BodyActivation::default();
    let mut objects = [DispatchObject {
        shape: SPHERE,
        contact: ContactBody {
            world: Transform::IDENTITY,
            friction: 0.5,
            restitution: 0.,
        },
        activation: &activation,
        constraints: &[],
        processing_threshold: 1e18,
    }];
    let mut world = CharacterWorld {
        objects: &mut objects,
        states: &states(),
        dispatcher: &mut CollisionDispatcher::new(),
        allowed_penetration: 0.04,
    };
    let mut player = KinematicCharacterController::new(proxy(0), 0.25);
    player.warp(&mut world, Vec3([1., 1., 1.]));
    assert!(player.on_ground() && player.can_jump());
    player.jump();
    player.set_up_axis(-5);
    player.update_action(&mut world, 0.1);
    player.set_up_axis(5);
    player.reset();
    player.update_action(&mut world, 0.1);
    assert_eq!(world.objects[0].contact.world, pos(0.75, 1., 0.75));
}
