use mds_bullet_core::math::{Quat, Vec3};
use mds_bullet_core::world_objects::{BodyDesc, BodyHandle, JointDesc, Pose};
use mds_bullet_core::{InvalidArgument, MmdWorld};

const FRAME: Pose = Pose {
    position: Vec3::ZERO,
    rotation: Quat([0.0, 0.0, 0.0, 1.0]),
};

fn add_sphere(world: &mut MmdWorld, id: usize) -> BodyHandle {
    let position = match id {
        0 | 13 | 14 => [0.0, 10.0, 0.0],
        3 | 6 | 9 | 12 | 15 => [2.0 * id as f32, 0.48, 0.0],
        _ => [2.0 * id as f32, 10.0 + id as f32, 0.0],
    };
    let sphere = BodyDesc {
        shape_kind: 0,
        shape_params: [0.5, 0.0, 0.0, 0.0],
        mass: 1.0,
        pose: Pose {
            position: Vec3(position),
            ..FRAME
        },
        kinematic: id == 0,
        linear_damping: 0.0,
        angular_damping: 0.0,
        restitution: 0.0,
        friction: 0.5,
        filter: Some([1, i16::MIN]),
    };
    world.create_body(sphere, i32::from(id != 0)).unwrap()
}

#[test]
fn removing_bodies_preserves_contacts_constraints_and_surviving_handles() {
    let mut world = MmdWorld::default();
    let mut bodies: Vec<_> = (0..15).map(|id| Some(add_sphere(&mut world, id))).collect();
    let anchor = bodies[0].unwrap();
    for id in [13, 14] {
        let joint = JointDesc {
            bodies: [anchor, bodies[id].unwrap()],
            frames: [FRAME; 2],
            linear_lower: Vec3::ZERO,
            linear_upper: Vec3::ZERO,
            angular_lower: Vec3::ZERO,
            angular_upper: Vec3::ZERO,
            spring_enabled: [false; 6],
            spring_stiffness: [0.0; 6],
            use_linear_reference_frame_a: true,
            disable_collisions: false,
        };
        world.create_joint(joint, id as i32).unwrap();
    }
    world.step(0.0).unwrap();
    assert_eq!(world.remove_body(anchor), Err(InvalidArgument));
    assert_eq!(world.remove_body(bodies[14].unwrap()), Err(InvalidArgument));
    let trace = include_str!("fixtures/mmd-remove-body.tsv");
    assert_eq!(trace.lines().count(), 17);
    for (step, line) in trace.lines().enumerate() {
        let mut fields = line.split('\t');
        let id: usize = fields.next().unwrap().parse().unwrap();
        let extra: i32 = fields.next().unwrap().parse().unwrap();
        let count: usize = fields.next().unwrap().parse().unwrap();
        let joints: usize = fields.next().unwrap().parse().unwrap();
        let substeps: i32 = fields.next().unwrap().parse().unwrap();
        if matches!(id, 13 | 14) {
            assert!(world.remove_joint_by_uid(id as i32));
        }
        let removed = bodies[id].take().unwrap();
        world.remove_body(removed).unwrap();
        if extra >= 0 {
            assert_eq!(extra as usize, bodies.len());
            bodies.push(Some(add_sphere(&mut world, extra as usize)));
        }
        assert_eq!(world.remove_body(removed), Err(InvalidArgument));
        assert_eq!(world.body_transform(removed), Err(InvalidArgument));
        assert_eq!(world.body_count(), count);
        assert_eq!(world.joint_uids().len(), joints);
        assert_eq!(world.step(1.0 / 60.0).unwrap(), substeps);
        for &body in bodies.iter().flatten() {
            let y = world.body_transform(body).unwrap().origin.0[1];
            let expected = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            assert_eq!(y.to_bits(), expected, "step {step}, {body:?}");
        }
        assert_eq!(fields.next(), None);
    }
}

#[test]
fn foreign_body_cannot_remove_the_local_body_at_the_same_position() {
    let mut world = MmdWorld::default();
    let local = add_sphere(&mut world, 1);
    let foreign = add_sphere(&mut MmdWorld::default(), 1);
    assert_eq!(world.remove_body(foreign), Err(InvalidArgument));
    assert_eq!(world.body_count(), 1);
    world.remove_body(local).unwrap();
    assert_eq!(world.body_count(), 0);
}
