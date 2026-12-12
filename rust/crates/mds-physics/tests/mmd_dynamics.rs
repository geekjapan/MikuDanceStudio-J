//! 固定版 C++ の5ケースすべてで Rust の全出力ビットを照合する。
//! 再採取・照合の手順は tests/fixtures/rust/mmd_dynamics/README.md を参照。
#[path = "mmd_dynamics/cases.rs"]
mod cases;

use cases::{Case, World, ROTATION, SIZE};
use mds_bullet_core::math::{Basis, Quat, Transform, Vec3};
use mds_bullet_core::world_objects::{BodyDesc, BodyHandle, JointDesc, Pose};
use mds_bullet_core::MmdWorld;
use std::path::Path;

#[derive(Default)]
struct RustWorld {
    inner: MmdWorld,
    bodies: Vec<BodyHandle>,
}

fn transform(m: [f32; 16]) -> Transform {
    Transform {
        basis: Basis([[m[0], m[4], m[8]], [m[1], m[5], m[9]], [m[2], m[6], m[10]]]),
        origin: Vec3([m[12], m[13], m[14]]),
    }
}

impl World for RustWorld {
    fn add_body(&mut self, shape: i32, origin: [f32; 3], mode: i32) {
        let [x, y, z] = SIZE;
        let body = self
            .inner
            .create_body(
                BodyDesc {
                    shape_kind: shape,
                    shape_params: [x, y, z, 0.0],
                    pose: Pose {
                        position: Vec3(origin),
                        rotation: Quat(ROTATION),
                    },
                    mass: 2.0,
                    kinematic: false,
                    linear_damping: 0.02,
                    angular_damping: 0.05,
                    restitution: 0.125,
                    friction: 0.375,
                    filter: Some([1, -1]),
                },
                mode,
            )
            .unwrap();
        self.bodies.push(body);
    }

    fn add_joint(&mut self, a: usize, b: usize, uid: i32) {
        let desc = JointDesc {
            bodies: [self.bodies[a], self.bodies[b]],
            frames: [Pose {
                position: Vec3::ZERO,
                rotation: Quat(ROTATION),
            }; 2],
            linear_lower: Vec3([-0.25; 3]),
            linear_upper: Vec3([0.25; 3]),
            angular_lower: Vec3([-0.5; 3]),
            angular_upper: Vec3([0.5; 3]),
            spring_enabled: [true; 6],
            spring_stiffness: [2.0; 6],
            use_linear_reference_frame_a: true,
            disable_collisions: false,
        };
        self.inner.create_joint(desc, uid).unwrap();
    }
    fn kinematic(&mut self, body: usize, on: bool) {
        self.inner.set_kinematic(self.bodies[body], on).unwrap();
    }
    fn motion(&mut self, body: usize, matrix: [f32; 16]) {
        self.inner
            .set_motion_state(self.bodies[body], transform(matrix))
            .unwrap();
    }
    fn gravity(&mut self, acceleration: [f32; 3]) {
        self.inner.set_gravity(Vec3(acceleration)).unwrap();
    }
    fn floor(&mut self, on: bool) {
        self.inner.set_floor(on).unwrap();
    }
    fn reseat(&mut self, body: usize, matrix: [f32; 16]) {
        self.inner
            .reseat(self.bodies[body], transform(matrix))
            .unwrap();
    }
    fn step(&mut self, dt: f32) {
        self.inner.step(dt).unwrap();
    }
    fn matrix(&self, body: usize) -> [f32; 16] {
        let Transform {
            basis: Basis([a, b, c]),
            origin: Vec3([x, y, z]),
        } = self.inner.body_transform(self.bodies[body]).unwrap();
        [
            a[0], b[0], c[0], 0.0, a[1], b[1], c[1], 0.0, a[2], b[2], c[2], 0.0, x, y, z, 1.0,
        ]
    }
    fn pose(&self, body: usize) -> ([f32; 3], [f32; 4]) {
        let t = self.inner.body_transform(self.bodies[body]).unwrap();
        (t.origin.0, t.basis.rotation().0)
    }
}

fn compare(case: Case) {
    let actual = case.capture(&mut RustWorld::default());
    let file = case.filename();
    let dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/mmd_dynamics");
    let expected = std::fs::read(dir.join(file)).unwrap();
    assert_eq!(actual.len(), expected.len(), "{file} byte count");
    for (word, (a, b)) in actual
        .chunks_exact(4)
        .zip(expected.chunks_exact(4))
        .enumerate()
    {
        assert_eq!(a, b, "{file}, f32 word {word}");
    }
}

#[test]
fn sweep_floor_and_body_pairs_match_bullet_through_contact() {
    compare(Case::Contacts);
}
#[test]
fn sweep_joint_and_ground_share_the_solver() {
    compare(Case::JointAndGround);
}
#[test]
fn positive_mass_kinematic_body_resumes_and_floor_can_switch_off() {
    compare(Case::KinematicFloor);
}
#[test]
fn positive_mass_kinematic_endpoint_shared_by_two_islands() {
    compare(Case::SharedKinematic);
}
#[test]
fn body_pose_matches_native_for_every_basis_diagonal() {
    compare(Case::BasisPose);
}
