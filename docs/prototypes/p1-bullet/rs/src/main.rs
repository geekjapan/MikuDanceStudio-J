#![forbid(unsafe_code)]

use mds_bullet_core::{
    dbvt::DbvtPolicy,
    discrete_dynamics_world::DiscreteDynamicsWorld,
    math::{Quat, Vec3},
    world_objects::{BodyDesc, BodyHandle, JointDesc, Pose},
};
use std::fmt::Write;

struct Chain {
    world: DiscreteDynamicsWorld,
    root: BodyHandle,
    tip: BodyHandle,
}

fn pose(position: [f32; 3]) -> Pose {
    Pose {
        position: Vec3(position),
        rotation: Quat::IDENTITY,
    }
}

impl Chain {
    fn new(links: i32) -> Self {
        let mut world = DiscreteDynamicsWorld::public(DbvtPolicy::GenericReference);
        world.set_gravity(Vec3([0., -98., 0.])).unwrap();
        let ground = BodyDesc {
            shape_kind: 3,
            shape_params: [0., 1., 0., 0.],
            pose: pose([0.; 3]),
            mass: 0.,
            kinematic: false,
            linear_damping: 0.,
            angular_damping: 0.,
            friction: 0.5,
            restitution: 0.,
            filter: None,
        };
        world.create_body(ground).unwrap();
        let capsule = BodyDesc {
            shape_kind: 2,
            shape_params: [0.4, 1.2, 0., 0.],
            pose: pose([0., 20., 0.]),
            linear_damping: 0.5,
            angular_damping: 0.5,
            ..ground
        };
        let root = world
            .create_body(BodyDesc {
                kinematic: true,
                ..capsule
            })
            .unwrap();
        let mut tip = root;
        for i in 1..=links {
            let i = i as f32;
            let body = world
                .create_body(BodyDesc {
                    pose: pose([0.3 * i, 20. - 1.6 * i, 0.1 * i]),
                    mass: 1.,
                    ..capsule
                })
                .unwrap();
            world
                .create_joint(JointDesc {
                    bodies: [tip, body],
                    frames: [pose([0., -0.8, 0.]), pose([0., 0.8, 0.])],
                    linear_lower: Vec3::ZERO,
                    linear_upper: Vec3::ZERO,
                    angular_lower: Vec3([-0.6, -0.3, -0.6]),
                    angular_upper: Vec3([0.6, 0.3, 0.6]),
                    spring_enabled: [false, false, false, true, true, true],
                    spring_stiffness: [0., 0., 0., 30., 30., 30.],
                    use_linear_reference_frame_a: true,
                    disable_collisions: true,
                })
                .unwrap();
            tip = body;
        }
        Self { world, root, tip }
    }

    fn step(&mut self, frame: i32) {
        let t = frame as f32 / 60.;
        let x = 4. * t * (1. - t / 10.);
        self.world
            .set_public_transform(
                self.root,
                Pose {
                    position: Vec3([x, 20., 0.]),
                    rotation: Quat::from_axis_angle(Vec3([0., 0., 1.]), 0.02 * frame as f32),
                },
            )
            .unwrap();
        self.world
            .step_simulation(1. / 30., 1, 1. / 60., |_| {})
            .unwrap();
    }
}

fn simulate(frames: i32) -> (String, u64, f32) {
    let mut scene = Chain::new(8);
    let mut trace = String::new();
    for f in 0..frames {
        scene.step(f);
        writeln!(trace, "{f} {:016x}", scene.world.state_hash()).unwrap();
    }
    let tip = scene.world.public_transform(scene.tip).unwrap();
    (trace, scene.world.state_hash(), tip.origin.0[1])
}

fn main() {
    let frames = std::env::args().nth(1).map_or(600, |s| s.parse().unwrap());
    let (trace, hash, y) = simulate(frames);
    std::fs::write("trace.txt", trace).unwrap();
    println!("final {hash:016x} tip_y {y:.9}");
}
