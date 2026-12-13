//! Rust implementation of the C interfaces in `mds_bt.h` and `mds_mmd.h`.
//!
//! # Safety
//!
//! Serialize access to each world and its handles. Non-null handles must come
//! from this library and remain valid until the call returns. Non-null buffers
//! must be aligned, valid for the lengths in the headers, and disjoint from
//! mutable inputs. Destroying the world invalidates all its handles.
#![allow(non_camel_case_types)]
#![deny(unsafe_op_in_unsafe_fn)]

mod mmd;
pub mod pl;
mod world;
pub use mmd::*;
pub use world::*;

use mds_bullet_core::discrete_dynamics_world::StepError;
use mds_bullet_core::math::{Quat, Transform, Vec3};
use mds_bullet_core::world_objects::{BodyDesc, BodyHandle, JointDesc, Pose};
use mds_bullet_core::InvalidArgument;
use std::os::raw::c_int;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::rc::Rc;

pub const MDS_BT_OK: c_int = 0;
pub const MDS_BT_ERR_NULL: c_int = -1;
pub const MDS_BT_ERR_INVALID: c_int = -2;
pub const MDS_BT_ERR_ALLOC: c_int = -3;
pub const MDS_BT_ERR_EXCEPTION: c_int = -4;

pub const MDS_BT_SHAPE_SPHERE: i32 = 0;
pub const MDS_BT_SHAPE_BOX: i32 = 1;
pub const MDS_BT_SHAPE_CAPSULE: i32 = 2;
pub const MDS_BT_SHAPE_STATIC_PLANE: i32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mds_bt_body_desc {
    pub shape_kind: i32,
    pub shape_params: [f32; 4],
    pub mass: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub restitution: f32,
    pub friction: f32,
    pub has_filter: i32,
    pub collision_group: u16,
    pub collision_mask: u16,
    pub kinematic: i32,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct mds_bt_joint_desc {
    pub body_a: *mut mds_bt_body,
    pub body_b: *mut mds_bt_body,
    pub frame_a_position: [f32; 3],
    pub frame_a_rotation: [f32; 4],
    pub frame_b_position: [f32; 3],
    pub frame_b_rotation: [f32; 4],
    pub use_linear_reference_frame_a: i32,
    pub disable_collision_between_bodies: i32,
    pub linear_lower: [f32; 3],
    pub linear_upper: [f32; 3],
    pub angular_lower: [f32; 3],
    pub angular_upper: [f32; 3],
    pub spring_enabled: [i32; 6],
    pub spring_stiffness: [f32; 6],
}

type Status = Result<(), c_int>;

fn guarded(f: impl FnOnce() -> Status) -> c_int {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => MDS_BT_OK,
        Ok(Err(code)) => code,
        Err(_) => MDS_BT_ERR_EXCEPTION,
    }
}

fn invalid(_: InvalidArgument) -> c_int {
    MDS_BT_ERR_INVALID
}

fn step_error(error: StepError) -> c_int {
    match error {
        StepError::InvalidArgument => MDS_BT_ERR_INVALID,
        StepError::UninitializedSolverSlot(_) => MDS_BT_ERR_EXCEPTION,
    }
}

fn pose(position: [f32; 3], rotation: [f32; 4]) -> Pose {
    Pose {
        position: Vec3(position),
        rotation: Quat(rotation),
    }
}

// Rc keeps handles stable across reallocations. Compare addresses before
// dereferencing a handle supplied with a world, including foreign handles.
fn owned<T>(handles: &[Rc<T>], ptr: *const T) -> Result<&T, c_int> {
    handles
        .iter()
        .find(|h| ptr::eq(Rc::as_ptr(h), ptr))
        .map(Rc::as_ref)
        .ok_or(MDS_BT_ERR_NULL)
}

unsafe fn array<const N: usize>(ptr: *const f32) -> Result<[f32; N], c_int> {
    if ptr.is_null() {
        return Err(MDS_BT_ERR_NULL);
    }
    Ok(unsafe { ptr.cast::<[f32; N]>().read() })
}

unsafe fn write_pose(
    (position, orientation): (Vec3, Quat),
    origin: *mut f32,
    rotation: *mut f32,
) -> Status {
    if origin.is_null() || rotation.is_null() {
        return Err(MDS_BT_ERR_NULL);
    }
    unsafe {
        origin.cast::<[f32; 3]>().write(position.0);
        rotation.cast::<[f32; 4]>().write(orientation.0);
    }
    Ok(())
}
