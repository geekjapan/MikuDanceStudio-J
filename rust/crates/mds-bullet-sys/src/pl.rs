//! Altered Rust translation of the Bullet 2.75 C SDK entry points.
//! Callers serialize all use and retain each non-null handle until the corresponding delete.
//! Arrays contain 3 (vector), 4 (quaternion) or 16 (matrix) contiguous floats.
#![allow(non_snake_case)]
use mds_bullet_core::{
    math::{Basis, Quat, Transform, Vec3},
    sdk::{self, Body, BodyRef, Geometry, Kind, ShapeRef, World},
};
use std::{ffi::c_void, ptr, rc::Rc};

pub struct Sdk {
    _opaque: u8,
}
fn handle<T>(v: T) -> *mut T {
    Box::into_raw(Box::new(v))
}
fn shape(kind: Kind) -> *mut ShapeRef {
    handle(Geometry::new(kind))
}
unsafe fn read<const N: usize>(p: *const f32) -> Option<[f32; N]> {
    unsafe { p.cast::<[f32; N]>().as_ref().copied() }
}
unsafe fn write<const N: usize>(p: *mut f32, v: [f32; N]) {
    if !p.is_null() {
        unsafe { p.cast::<[f32; N]>().write(v) }
    }
}

macro_rules! delete {
    ($name:ident,$t:ty) => {
        /// # Safety
        /// The pointer is null or a live matching handle, released exactly once.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(h: *mut $t) {
            if !h.is_null() {
                unsafe { drop(Box::from_raw(h)) }
            }
        }
    };
}
delete!(plDeletePhysicsSdk, Sdk);
delete!(plDeleteDynamicsWorld, World);
delete!(plDeleteRigidBody, BodyRef);
delete!(plDeleteShape, ShapeRef);

#[unsafe(no_mangle)]
pub extern "C" fn plNewBulletSdk() -> *mut Sdk {
    handle(Sdk { _opaque: 0 })
}
#[unsafe(no_mangle)]
pub extern "C" fn plCreateDynamicsWorld(sdk: *const Sdk) -> *mut World {
    if sdk.is_null() {
        ptr::null_mut()
    } else {
        handle(World::default())
    }
}
/// # Safety
/// The world must be live and exclusively accessed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plStepSimulation(w: *mut World, dt: f32) {
    if let Some(w) = unsafe { w.as_mut() } {
        w.step(dt)
    }
}
/// # Safety
/// The shape must be live during construction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plCreateRigidBody(
    data: *mut c_void,
    mass: f32,
    s: *const ShapeRef,
) -> *mut BodyRef {
    let Some(s) = (unsafe { s.as_ref() }) else {
        return ptr::null_mut();
    };
    handle(Body::new(Rc::clone(s), mass, data as usize))
}
macro_rules! registration {
    ($name:ident,$op:ident) => {
        /// # Safety
        /// Use live handles and exclusive access to the world.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(w: *mut World, b: *const BodyRef) {
            if let (Some(w), Some(b)) = unsafe { (w.as_mut(), b.as_ref()) } {
                w.$op(b)
            }
        }
    };
}
registration!(plAddRigidBody, add);
registration!(plRemoveRigidBody, remove);

#[unsafe(no_mangle)]
pub extern "C" fn plNewSphereShape(r: f32) -> *mut ShapeRef {
    shape(Kind::Sphere(r))
}
#[unsafe(no_mangle)]
pub extern "C" fn plNewBoxShape(x: f32, y: f32, z: f32) -> *mut ShapeRef {
    shape(Kind::Box(Vec3([x, y, z])))
}
#[unsafe(no_mangle)]
pub extern "C" fn plNewCylinderShape(r: f32, h: f32) -> *mut ShapeRef {
    shape(Kind::Cylinder(r, h))
}
#[unsafe(no_mangle)]
pub extern "C" fn plNewConeShape(r: f32, h: f32) -> *mut ShapeRef {
    shape(Kind::Cone(r, h))
}
#[unsafe(no_mangle)]
pub extern "C" fn plNewCapsuleShape(r: f32, h: f32) -> *mut ShapeRef {
    shape(Kind::Capsule([h, -h].map(|y| (Vec3([0., y, 0.]), r))))
}
#[unsafe(no_mangle)]
pub extern "C" fn plNewCompoundShape() -> *mut ShapeRef {
    shape(Kind::Compound(vec![]))
}
#[unsafe(no_mangle)]
pub extern "C" fn plNewConvexHullShape() -> *mut ShapeRef {
    shape(Kind::Hull(vec![]))
}
/// The original SDK left this constructor unimplemented.
#[unsafe(no_mangle)]
pub extern "C" fn plNewMeshInterface() -> *mut c_void {
    ptr::null_mut()
}
/// # Safety
/// Use a live hull handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plAddVertex(h: *const ShapeRef, x: f32, y: f32, z: f32) {
    if let Some(h) = unsafe { h.as_ref() } {
        if let Kind::Hull(v) = &mut h.borrow_mut().kind {
            v.push(Vec3([x, y, z]));
        }
    }
}
/// # Safety
/// Use a live shape and three readable floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plSetScaling(h: *const ShapeRef, p: *const f32) {
    if let (Some(h), Some(v)) = unsafe { (h.as_ref(), read(p)) } {
        h.borrow_mut().scale = Vec3(v);
    }
}
/// # Safety
/// Both handles are live. Position and orientation have three and four floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plAddChildShape(
    h: *const ShapeRef,
    child: *const ShapeRef,
    p: *const f32,
    q: *const f32,
) {
    if let (Some(h), Some(child), Some(p), Some(q)) =
        unsafe { (h.as_ref(), child.as_ref(), read(p), read(q)) }
    {
        Geometry::add_child(
            h,
            child,
            Transform {
                origin: Vec3(p),
                basis: Basis::from_rotation(Quat(q)),
            },
        );
    }
}
/// # Safety
/// The output has room for four floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plSetEuler(yaw: f32, pitch: f32, roll: f32, out: *mut f32) {
    unsafe { write(out, sdk::euler(yaw, pitch, roll).0) }
}
macro_rules! pose {
    ($get:ident,$set:ident,$n:literal,$extract:expr,$update:expr) => {
        /// # Safety
        #[doc=concat!("Use a live body and space for ",stringify!($n)," output floats.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $get(b: *const BodyRef, p: *mut f32) {
            if let Some(b) = unsafe { b.as_ref() } {
                unsafe { write::<$n>(p, ($extract)(b.borrow().world())) }
            }
        }
        /// # Safety
        #[doc=concat!("Use a live body and ",stringify!($n)," readable floats.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $set(b: *const BodyRef, p: *const f32) {
            if let (Some(b), Some(v)) = unsafe { (b.as_ref(), read::<$n>(p)) } {
                let mut b = b.borrow_mut();
                let t = ($update)(b.world(), v);
                b.rigid.set_world_transform(t);
            }
        }
    };
}
pose!(
    plGetPosition,
    plSetPosition,
    3,
    |t: Transform| t.origin.0,
    |t: Transform, p| Transform {
        origin: Vec3(p),
        ..t
    }
);
pose!(
    plGetOrientation,
    plSetOrientation,
    4,
    |t: Transform| t.basis.rotation().0,
    |t: Transform, q| Transform {
        basis: Basis::from_rotation(Quat(q)),
        ..t
    }
);
pose!(
    plGetOpenGLMatrix,
    plSetOpenGLMatrix,
    16,
    sdk::matrix,
    |_, v| sdk::transform(v)
);

/// # Safety
/// Each non-null input or output points to three readable or writable floats respectively.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn plNearestPoints(
    a: *const f32,
    b: *const f32,
    c: *const f32,
    d: *const f32,
    e: *const f32,
    f: *const f32,
    pa: *mut f32,
    pb: *mut f32,
    n: *mut f32,
) -> f64 {
    if [a, b, c, d, e, f, pa, pb, n].iter().any(|p| p.is_null()) {
        return -1.;
    }
    let [a, b, c, d, e, f] = [a, b, c, d, e, f].map(|p| Vec3(unsafe { read(p) }.unwrap()));
    let Some(hit) = sdk::nearest([[a, b, c], [d, e, f]]) else {
        return -1.;
    };
    unsafe {
        write(pa, hit.point_on_b.0);
        write(
            pb,
            hit.point_on_b.add(hit.normal_on_b.scale(hit.distance)).0,
        );
        write(n, hit.normal_on_b.0);
    }
    hit.distance as f64
}
