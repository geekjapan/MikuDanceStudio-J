//! 同梱の Bullet 2.75 で MMD ワールドを構築し、各ステップの剛体行列を Rust と比較する。
//! rust/ から CXX=clang++ cargo test --release -p mds-physics --test mmd_dynamics で再実行できる。

use mds_bullet_core::math::{Quat, Transform, Vec3};
use mds_bullet_core::world_objects::{BodyDesc, BodyHandle, JointDesc, Pose};
use mds_bullet_core::MmdWorld;
use mds_bullet_sys as sys;
use std::ptr;

const FIXED: f32 = 1.0 / 60.0;
const IDENTITY: Pose = Pose {
    position: Vec3::ZERO,
    rotation: Quat::IDENTITY,
};

struct Worlds {
    rust: MmdWorld,
    native: *mut sys::mds_mmd_world,
    bodies: Vec<(BodyHandle, *mut sys::mds_mmd_body)>,
}

impl Drop for Worlds {
    fn drop(&mut self) {
        // SAFETY: this world owns all test bodies and is destroyed once.
        unsafe { sys::mds_mmd_world_destroy(self.native) };
    }
}

impl Worlds {
    fn new() -> Self {
        // SAFETY: the shim allocates a world with its own dispatcher, sweep and solver.
        let native = unsafe { sys::mds_mmd_world_create() };
        assert!(!native.is_null());
        Self {
            rust: MmdWorld::default(),
            native,
            bodies: Vec::new(),
        }
    }

    fn add_body(&mut self, shape: i32, origin: [f32; 3], mode: i32) {
        let desc = BodyDesc {
            shape_kind: shape,
            shape_params: [0.5, 0.75, 0.625, 0.0],
            pose: Pose {
                position: Vec3(origin),
                ..IDENTITY
            },
            mass: 2.0,
            kinematic: false,
            linear_damping: 0.02,
            angular_damping: 0.05,
            restitution: 0.125,
            friction: 0.375,
            filter: Some([1, -1]),
        };
        let rust = self.rust.create_body(desc, mode).unwrap();
        let mut native = ptr::null_mut();
        let [sx, sy, sz, _] = desc.shape_params;
        // SAFETY: the world is live and the input/output arrays span the call.
        assert_eq!(
            unsafe {
                sys::mds_mmd_body_create(
                    self.native,
                    shape,
                    sx,
                    sy,
                    sz,
                    origin.as_ptr(),
                    desc.pose.rotation.0.as_ptr(),
                    mode,
                    desc.mass,
                    desc.linear_damping,
                    desc.angular_damping,
                    desc.restitution,
                    desc.friction,
                    1,
                    -1,
                    &mut native,
                )
            },
            sys::MDS_BT_OK
        );
        self.bodies.push((rust, native));
    }

    fn add_joint(&mut self) {
        let (a, b) = (self.bodies[0], self.bodies[1]);
        let desc = JointDesc {
            bodies: [a.0, b.0],
            frames: [IDENTITY; 2],
            linear_lower: Vec3([-0.25; 3]),
            linear_upper: Vec3([0.25; 3]),
            angular_lower: Vec3([-0.5; 3]),
            angular_upper: Vec3([0.5; 3]),
            spring_enabled: [true; 6],
            spring_stiffness: [2.0; 6],
            use_linear_reference_frame_a: true,
            disable_collisions: false,
        };
        self.rust.create_joint(desc, 0).unwrap();
        // SAFETY: both bodies belong to this world and the arrays span the call.
        assert_eq!(
            unsafe {
                sys::mds_mmd_joint_create(
                    self.native,
                    a.1,
                    b.1,
                    IDENTITY.position.0.as_ptr(),
                    IDENTITY.rotation.0.as_ptr(),
                    IDENTITY.position.0.as_ptr(),
                    IDENTITY.rotation.0.as_ptr(),
                    desc.linear_lower.0.as_ptr(),
                    desc.linear_upper.0.as_ptr(),
                    desc.angular_lower.0.as_ptr(),
                    desc.angular_upper.0.as_ptr(),
                    desc.spring_stiffness.as_ptr(),
                    0,
                )
            },
            sys::MDS_BT_OK
        );
    }

    fn step_and_compare(&mut self, frame: usize, dt: f32) {
        self.rust.step(dt).unwrap();
        // SAFETY: the world and each body remain live during the synchronous calls.
        assert_eq!(
            unsafe { sys::mds_mmd_world_step(self.native, dt, 10, FIXED) },
            sys::MDS_BT_OK
        );
        for (i, &(rust, native)) in self.bodies.iter().enumerate() {
            let Transform {
                basis,
                origin: Vec3([x, y, z]),
            } = self.rust.body_transform(rust).unwrap();
            let [r, s, t] = basis.0;
            let actual = [
                r[0], s[0], t[0], 0.0, r[1], s[1], t[1], 0.0, r[2], s[2], t[2], 0.0, x, y, z, 1.0,
            ];
            let mut expected = [0.0; 16];
            // SAFETY: the destination has the shim's required 16 floats.
            assert_eq!(
                unsafe { sys::mds_mmd_body_matrix(native, expected.as_mut_ptr()) },
                sys::MDS_BT_OK
            );
            assert_eq!(
                actual.map(f32::to_bits),
                expected.map(f32::to_bits),
                "frame {frame}, body {i}"
            );
        }
    }
}

#[test]
fn sweep_floor_and_body_pairs_match_bullet_through_contact() {
    let mut w = Worlds::new();
    w.add_body(0, [0.0, 4.0, 0.0], 1);
    w.add_body(1, [0.125, 2.0, 0.0], 2);
    w.add_body(2, [2.0, 3.0, 0.0], 1);
    let mut deltas = vec![0.0, FIXED, -0.02, FIXED, 0.0, 0.5];
    deltas.extend([FIXED; 120]);
    for (frame, dt) in deltas.into_iter().enumerate() {
        w.step_and_compare(frame, dt);
    }
}

#[test]
fn sweep_joint_and_ground_share_the_solver() {
    let mut w = Worlds::new();
    w.add_body(0, [0.0, 2.0, 0.0], 0);
    w.add_body(1, [0.25, 0.5, 0.0], 1);
    w.add_joint();
    for frame in 0..90 {
        w.step_and_compare(frame, FIXED);
    }
}

#[test]
fn positive_mass_kinematic_body_resumes_and_floor_can_switch_off() {
    let mut w = Worlds::new();
    w.add_body(1, [0.0, 2.0, 0.0], 1);
    let (rust, native) = w.bodies[0];
    let origin = [0.125, 2.5, 0.25];
    let target = Pose {
        position: Vec3(origin),
        ..IDENTITY
    }
    .transform();
    let matrix = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, origin[0], origin[1],
        origin[2], 1.0,
    ];
    w.rust.set_kinematic(rust, true).unwrap();
    w.rust.set_motion_state(rust, target).unwrap();
    // SAFETY: native is registered and the matrix spans the call.
    unsafe {
        assert_eq!(sys::mds_mmd_body_set_kinematic(native, 1), sys::MDS_BT_OK);
        assert_eq!(
            sys::mds_mmd_body_set_motion_state(native, matrix.as_ptr()),
            sys::MDS_BT_OK
        );
    }
    w.step_and_compare(0, 0.0);
    w.rust.set_kinematic(rust, false).unwrap();
    w.rust.set_gravity(Vec3([1.25, -30.0, 0.0])).unwrap();
    // SAFETY: w owns the live native world and body.
    unsafe {
        assert_eq!(sys::mds_mmd_body_set_kinematic(native, 0), sys::MDS_BT_OK);
        assert_eq!(
            sys::mds_mmd_world_set_gravity(w.native, 1.25, -30.0, 0.0),
            sys::MDS_BT_OK
        );
    }
    for frame in 1..120 {
        w.step_and_compare(frame, FIXED);
    }
    w.rust.set_floor(false).unwrap();
    // SAFETY: the live world still owns its ground plane.
    assert_eq!(
        unsafe { sys::mds_mmd_world_set_floor(w.native, 0) },
        sys::MDS_BT_OK
    );
    for frame in 120..240 {
        w.step_and_compare(frame, FIXED);
    }
    assert!(w.rust.body_transform(rust).unwrap().origin.0[1] < -10.0);
}

#[test]
fn body_pose_matches_native_for_every_basis_diagonal() {
    let mut worlds = Worlds::new();
    worlds.add_body(1, [0.0; 3], 1);
    let (rust, native) = worlds.bodies[0];
    for [x, y, z] in [
        [1.0, 1.0, 1.0],
        [1.0, -1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
    ] {
        let matrix = [
            x, 0.125, 0.25, 0.0, -0.25, y, 0.375, 0.0, 0.5, -0.625, z, 0.0, -0.0, 4.0, -5.0, 1.0,
        ];
        let transform = Transform {
            basis: mds_bullet_core::math::Basis([
                [x, -0.25, 0.5],
                [0.125, y, -0.625],
                [0.25, 0.375, z],
            ]),
            origin: Vec3([-0.0, 4.0, -5.0]),
        };
        worlds.rust.reseat(rust, transform).unwrap();
        let (mut origin, mut rotation) = ([0.0; 3], [0.0; 4]);
        // SAFETY: the scene owns the body and the matrix and pose buffers span the calls.
        unsafe {
            assert_eq!(
                sys::mds_mmd_body_reseat(native, matrix.as_ptr()),
                sys::MDS_BT_OK
            );
            assert_eq!(
                sys::mds_mmd_body_pose(native, origin.as_mut_ptr(), rotation.as_mut_ptr()),
                sys::MDS_BT_OK
            );
        }
        let read = worlds.rust.body_transform(rust).unwrap();
        assert_eq!(read.origin.0.map(f32::to_bits), origin.map(f32::to_bits));
        assert_eq!(
            read.basis.rotation().0.map(f32::to_bits),
            rotation.map(f32::to_bits)
        );
    }
}
