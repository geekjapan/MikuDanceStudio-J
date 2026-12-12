//! 単体で実行すると固定版の C++ shim の実測値を出力する。
//! Cargo のテストでは同じ操作を Rust の C ABI に渡して実測値と照合する。
//! tests/fixtures/rust/mmd_dynamics/README.md のコマンドでビルドする。
#[path = "../../rust/crates/mds-physics/tests/mmd_dynamics/cases.rs"]
mod cases;

use cases::{Case, World, FIXED, ROTATION, SIZE};
use mds_bullet_sys as sys;
use std::path::PathBuf;
use std::ptr;

struct NativeWorld {
    inner: *mut sys::mds_mmd_world,
    bodies: Vec<*mut sys::mds_mmd_body>,
}

impl NativeWorld {
    fn new() -> Self {
        // SAFETY: 呼び出しで生成したワールドの所有権はこのインスタンスにある。
        let inner = unsafe { sys::mds_mmd_world_create() };
        assert!(!inner.is_null());
        Self {
            inner,
            bodies: Vec::new(),
        }
    }
}

impl Drop for NativeWorld {
    fn drop(&mut self) {
        // SAFETY: shim が所有している剛体・ジョイントも一緒に解放する。
        unsafe { sys::mds_mmd_world_destroy(self.inner) };
    }
}

fn ok(status: i32) {
    assert_eq!(status, sys::MDS_BT_OK);
}

// このドライバーではすべてのポインターは生存中のワールドで生成されたもの、
// または呼び出し中生存する規定長の配列を指す。
impl World for NativeWorld {
    fn add_body(&mut self, shape: i32, origin: [f32; 3], mode: i32) {
        let mut body = ptr::null_mut();
        let [x, y, z] = SIZE;
        ok(unsafe {
            sys::mds_mmd_body_create(
                self.inner,
                shape,
                x,
                y,
                z,
                origin.as_ptr(),
                ROTATION.as_ptr(),
                mode,
                2.0,
                0.02,
                0.05,
                0.125,
                0.375,
                1,
                -1,
                &mut body,
            )
        });
        assert!(!body.is_null());
        self.bodies.push(body);
    }
    fn add_joint(&mut self, a: usize, b: usize, uid: i32) {
        ok(unsafe {
            sys::mds_mmd_joint_create(
                self.inner,
                self.bodies[a],
                self.bodies[b],
                [0.0; 3].as_ptr(),
                ROTATION.as_ptr(),
                [0.0; 3].as_ptr(),
                ROTATION.as_ptr(),
                [-0.25; 3].as_ptr(),
                [0.25; 3].as_ptr(),
                [-0.5; 3].as_ptr(),
                [0.5; 3].as_ptr(),
                [2.0; 6].as_ptr(),
                uid,
            )
        });
    }
    fn kinematic(&mut self, body: usize, on: bool) {
        ok(unsafe { sys::mds_mmd_body_set_kinematic(self.bodies[body], on.into()) });
    }
    fn motion(&mut self, body: usize, matrix: [f32; 16]) {
        ok(unsafe { sys::mds_mmd_body_set_motion_state(self.bodies[body], matrix.as_ptr()) });
    }
    fn gravity(&mut self, [x, y, z]: [f32; 3]) {
        ok(unsafe { sys::mds_mmd_world_set_gravity(self.inner, x, y, z) });
    }
    fn floor(&mut self, on: bool) {
        ok(unsafe { sys::mds_mmd_world_set_floor(self.inner, on.into()) });
    }
    fn reseat(&mut self, body: usize, matrix: [f32; 16]) {
        ok(unsafe { sys::mds_mmd_body_reseat(self.bodies[body], matrix.as_ptr()) });
    }
    fn step(&mut self, dt: f32) {
        ok(unsafe { sys::mds_mmd_world_step(self.inner, dt, 10, FIXED) });
    }
    fn matrix(&self, body: usize) -> [f32; 16] {
        let mut out = [0.0; 16];
        ok(unsafe { sys::mds_mmd_body_matrix(self.bodies[body], out.as_mut_ptr()) });
        out
    }
    fn pose(&self, body: usize) -> ([f32; 3], [f32; 4]) {
        let (mut p, mut q) = ([0.0; 3], [0.0; 4]);
        ok(unsafe { sys::mds_mmd_body_pose(self.bodies[body], p.as_mut_ptr(), q.as_mut_ptr()) });
        (p, q)
    }
}

const CASES: [Case; 5] = [
    Case::Contacts,
    Case::JointAndGround,
    Case::KinematicFloor,
    Case::SharedKinematic,
    Case::BasisPose,
];

#[cfg(not(test))]
fn main() {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("出力先ディレクトリを指定"),
    );
    std::fs::create_dir_all(&dir).unwrap();
    for case in CASES {
        let bytes = case.capture(&mut NativeWorld::new());
        std::fs::write(dir.join(case.filename()), bytes).unwrap();
    }
}

#[test]
fn rust_c_abi_matches_the_recorded_native_worlds() {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/mmd_dynamics");
    for case in CASES {
        let expected = std::fs::read(dir.join(case.filename())).unwrap();
        let actual = case.capture(&mut NativeWorld::new());
        assert_eq!(actual.len(), expected.len(), "{}", case.filename());
        if let Some(i) = actual.iter().zip(&expected).position(|(a, b)| a != b) {
            panic!(
                "{}: byte {i}, got {} expected {}",
                case.filename(),
                actual[i],
                expected[i]
            );
        }
    }
}
