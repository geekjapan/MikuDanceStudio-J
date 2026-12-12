use super::*;
use mds_bullet_core::math::Basis;
use mds_bullet_core::MmdWorld;
use std::cell::RefCell;

type Simulation = Rc<RefCell<MmdWorld>>;

pub struct mds_mmd_world {
    simulation: Simulation,
    bodies: Vec<Rc<mds_mmd_body>>,
}

// Body operations in the original ABI do not take a world argument.
pub struct mds_mmd_body {
    simulation: Simulation,
    handle: BodyHandle,
}

fn transform(m: [f32; 16]) -> Transform {
    Transform {
        basis: Basis([[m[0], m[4], m[8]], [m[1], m[5], m[9]], [m[2], m[6], m[10]]]),
        origin: Vec3([m[12], m[13], m[14]]),
    }
}

/// # Safety
/// Release the result once with `mds_mmd_world_destroy`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_world_create() -> *mut mds_mmd_world {
    catch_unwind(|| {
        Box::into_raw(Box::new(mds_mmd_world {
            simulation: Rc::default(),
            bodies: Vec::new(),
        }))
    })
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// The world must be null or live, and no further calls may use its handles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_world_destroy(world: *mut mds_mmd_world) {
    if !world.is_null() {
        unsafe { drop(Box::from_raw(world)) };
    }
}

/// # Safety
/// The caller must have exclusive access to the live world.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_world_set_gravity(
    world: *mut mds_mmd_world,
    x: f32,
    y: f32,
    z: f32,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        world
            .simulation
            .borrow_mut()
            .set_gravity(Vec3([x, y, z]))
            .map_err(invalid)
    })
}

/// # Safety
/// The caller must have exclusive access to the live world.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_world_step(
    world: *mut mds_mmd_world,
    dt: f32,
    max_sub_steps: i32,
    fixed_step: f32,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        world
            .simulation
            .borrow_mut()
            .step_simulation(dt, max_sub_steps, fixed_step)
            .map_err(step_error)?;
        Ok(())
    })
}

/// # Safety
/// The caller must have exclusive access to the live world.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_world_set_floor(world: *mut mds_mmd_world, on: i32) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        world
            .simulation
            .borrow_mut()
            .set_floor(on != 0)
            .map_err(invalid)
    })
}

/// # Safety
/// Provide exclusive world access, readable position (3) and quaternion (4)
/// arrays, and a writable handle slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_body_create(
    world: *mut mds_mmd_world,
    shape: i32,
    sx: f32,
    sy: f32,
    sz: f32,
    origin: *const f32,
    rotation: *const f32,
    mode: i32,
    mass: f32,
    linear_damping: f32,
    angular_damping: f32,
    restitution: f32,
    friction: f32,
    group: i16,
    mask: i16,
    out_body: *mut *mut mds_mmd_body,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_mut() }.ok_or(MDS_BT_ERR_NULL)?;
        if out_body.is_null() || origin.is_null() || rotation.is_null() {
            return Err(MDS_BT_ERR_NULL);
        }
        unsafe { out_body.write(ptr::null_mut()) };
        let desc = BodyDesc {
            shape_kind: shape,
            shape_params: [sx, sy, sz, 0.0],
            mass,
            pose: unsafe { pose(array(origin)?, array(rotation)?) },
            kinematic: mode == 0,
            linear_damping,
            angular_damping,
            restitution,
            friction,
            filter: Some([group, mask]),
        };
        world.bodies.try_reserve(1).map_err(|_| MDS_BT_ERR_ALLOC)?;
        let handle = world
            .simulation
            .borrow_mut()
            .create_body(desc, mode)
            .map_err(invalid)?;
        let body = Rc::new(mds_mmd_body {
            simulation: world.simulation.clone(),
            handle,
        });
        unsafe { out_body.write(Rc::as_ptr(&body).cast_mut()) };
        world.bodies.push(body);
        Ok(())
    })
}

/// # Safety
/// Provide exclusive world access, readable origins and limits (3),
/// rotations (4), and spring stiffnesses (6).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_joint_create(
    world: *mut mds_mmd_world,
    a: *mut mds_mmd_body,
    b: *mut mds_mmd_body,
    a_origin: *const f32,
    a_rotation: *const f32,
    b_origin: *const f32,
    b_rotation: *const f32,
    linear_lower: *const f32,
    linear_upper: *const f32,
    angular_lower: *const f32,
    angular_upper: *const f32,
    springs: *const f32,
    uid: i32,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        let a = owned(&world.bodies, a)?.handle;
        let b = owned(&world.bodies, b)?.handle;
        let desc = unsafe {
            let stiffness: [f32; 6] = array(springs)?;
            JointDesc {
                bodies: [a, b],
                frames: [
                    pose(array(a_origin)?, array(a_rotation)?),
                    pose(array(b_origin)?, array(b_rotation)?),
                ],
                linear_lower: Vec3(array(linear_lower)?),
                linear_upper: Vec3(array(linear_upper)?),
                angular_lower: Vec3(array(angular_lower)?),
                angular_upper: Vec3(array(angular_upper)?),
                spring_enabled: stiffness.map(|v| v > 0.0),
                spring_stiffness: stiffness,
                use_linear_reference_frame_a: true,
                disable_collisions: false,
            }
        };
        world
            .simulation
            .borrow_mut()
            .create_joint(desc, uid)
            .map_err(invalid)?;
        Ok(())
    })
}

/// # Safety
/// The body must be live and its world exclusively accessible.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_body_set_kinematic(
    body: *mut mds_mmd_body,
    kinematic: i32,
) -> c_int {
    guarded(|| {
        let body = unsafe { body.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        body.simulation
            .borrow_mut()
            .set_kinematic(body.handle, kinematic != 0)
            .map_err(invalid)
    })
}

/// # Safety
/// Provide exclusive access to the body's world and a readable 4x4 matrix.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_body_set_motion_state(
    body: *mut mds_mmd_body,
    matrix: *const f32,
) -> c_int {
    guarded(|| {
        let body = unsafe { body.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        let t = transform(unsafe { array(matrix)? });
        body.simulation
            .borrow_mut()
            .set_motion_state(body.handle, t)
            .map_err(invalid)
    })
}

/// # Safety
/// Provide exclusive access to the body's world and a readable 4x4 matrix.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_body_reseat(body: *mut mds_mmd_body, matrix: *const f32) -> c_int {
    guarded(|| {
        let body = unsafe { body.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        let t = transform(unsafe { array(matrix)? });
        body.simulation
            .borrow_mut()
            .reseat(body.handle, t)
            .map_err(invalid)
    })
}

/// # Safety
/// Provide exclusive access to the body's world and a readable position (3).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_body_stop_at(
    body: *mut mds_mmd_body,
    origin: *const f32,
) -> c_int {
    guarded(|| {
        let body = unsafe { body.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        let origin = Vec3(unsafe { array(origin)? });
        body.simulation
            .borrow_mut()
            .stop_at(body.handle, origin)
            .map_err(invalid)
    })
}

/// # Safety
/// The body must be live. Provide space for a D3DX row-vector 4x4 matrix.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_body_matrix(
    body: *const mds_mmd_body,
    out_matrix: *mut f32,
) -> c_int {
    guarded(|| {
        let body = unsafe { body.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        if out_matrix.is_null() {
            return Err(MDS_BT_ERR_NULL);
        }
        let Transform {
            basis: Basis([a, b, c]),
            origin: Vec3([x, y, z]),
        } = body
            .simulation
            .borrow()
            .body_transform(body.handle)
            .map_err(invalid)?;
        let matrix = [
            a[0], b[0], c[0], 0.0, a[1], b[1], c[1], 0.0, a[2], b[2], c[2], 0.0, x, y, z, 1.0,
        ];
        unsafe { out_matrix.cast::<[f32; 16]>().write(matrix) };
        Ok(())
    })
}

/// # Safety
/// The body must be live. Provide writable origin (3) and quaternion (4) arrays.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_mmd_body_pose(
    body: *const mds_mmd_body,
    out_origin: *mut f32,
    out_rotation: *mut f32,
) -> c_int {
    guarded(|| {
        let body = unsafe { body.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        let t = body
            .simulation
            .borrow()
            .body_transform(body.handle)
            .map_err(invalid)?;
        unsafe { write_pose(t, out_origin, out_rotation) }
    })
}
