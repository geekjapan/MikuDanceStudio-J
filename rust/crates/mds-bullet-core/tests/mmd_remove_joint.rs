use mds_bullet_core::math::{Quat, Vec3};
use mds_bullet_core::world_objects::{BodyDesc, JointDesc, Pose};
use mds_bullet_core::MmdWorld;

#[test]
fn removing_by_uid_preserves_bullet_constraint_order_and_motion() {
    let mut world = MmdWorld::default();
    let frame = Pose {
        position: Vec3::ZERO,
        rotation: Quat([0.0, 0.0, 0.0, 1.0]),
    };
    let sphere = BodyDesc {
        shape_kind: 0,
        shape_params: [0.5, 0.0, 0.0, 0.0],
        mass: 1.0,
        pose: Pose {
            position: Vec3([0.0, 10.0, 0.0]),
            ..frame
        },
        kinematic: false,
        linear_damping: 0.0,
        angular_damping: 0.0,
        restitution: 0.0,
        friction: 0.5,
        filter: Some([0, 0]),
    };
    let anchor = world.create_body(sphere, 0).unwrap();
    let bodies = [7, 11, 7, 19, -1, 23, 0, 11].map(|uid| {
        let body = world.create_body(sphere, 1).unwrap();
        let joint = JointDesc {
            bodies: [anchor, body],
            frames: [frame; 2],
            linear_lower: Vec3::ZERO,
            linear_upper: Vec3::ZERO,
            angular_lower: Vec3::ZERO,
            angular_upper: Vec3::ZERO,
            spring_enabled: [false; 6],
            spring_stiffness: [0.0; 6],
            use_linear_reference_frame_a: true,
            disable_collisions: false,
        };
        world.create_joint(joint, uid).unwrap();
        body
    });

    let trace = include_str!("fixtures/mmd-remove-joint.tsv");
    assert_eq!(trace.lines().count(), 12);
    for (step, line) in trace.lines().enumerate() {
        let mut fields = line.split('\t');
        let uid = fields.next().unwrap().parse().unwrap();
        let count: usize = fields.next().unwrap().parse().unwrap();
        let substeps: i32 = fields.next().unwrap().parse().unwrap();
        let before = world.joint_uids().len();
        assert_eq!(
            world.remove_joint_by_uid(uid),
            count < before,
            "step {step}"
        );
        let dt = if step == 0 { 0.0 } else { 1.0 / 60.0 };
        assert_eq!(world.step(dt).unwrap(), substeps);
        assert_eq!(world.joint_uids().len(), count);
        for actual in world.joint_uids() {
            assert_eq!(
                actual,
                fields.next().unwrap().parse::<i32>().unwrap(),
                "step {step}"
            );
        }
        for body in bodies {
            let y = world.body_transform(body).unwrap().origin.0[1];
            let expected = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            assert_eq!(y.to_bits(), expected, "step {step}, {body:?}");
        }
        assert_eq!(fields.next(), None);
    }
}
