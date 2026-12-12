use super::*;
use mds_bullet_core::dbvt::DbvtPolicy;
use mds_bullet_core::discrete_dynamics_world::DiscreteDynamicsWorld;
use std::sync::atomic::{AtomicI64, Ordering::SeqCst};

static WORLDS: AtomicI64 = AtomicI64::new(0);
static BODIES: AtomicI64 = AtomicI64::new(0);
static JOINTS: AtomicI64 = AtomicI64::new(0);

pub struct mds_bt_world {
    simulation: DiscreteDynamicsWorld,
    bodies: Vec<Rc<mds_bt_body>>,
    joints: Vec<Rc<mds_bt_joint>>,
}

pub struct mds_bt_body(BodyHandle);
pub struct mds_bt_joint {
    _index: usize,
}

/// # Safety
/// A non-null output must have space for three signed 64-bit counts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_live_counts(out: *mut i64) -> c_int {
    if out.is_null() {
        return MDS_BT_ERR_NULL;
    }
    let counts = [
        WORLDS.load(SeqCst),
        BODIES.load(SeqCst),
        JOINTS.load(SeqCst),
    ];
    unsafe { out.cast::<[i64; 3]>().write(counts) };
    MDS_BT_OK
}

/// # Safety
/// Release the result once with `mds_bt_world_destroy`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_world_create() -> *mut mds_bt_world {
    catch_unwind(|| {
        let policy = if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            DbvtPolicy::MmdWin64Sse
        } else {
            DbvtPolicy::GenericReference
        };
        let world = Box::new(mds_bt_world {
            simulation: DiscreteDynamicsWorld::public(policy),
            bodies: Vec::new(),
            joints: Vec::new(),
        });
        WORLDS.fetch_add(1, SeqCst);
        Box::into_raw(world)
    })
    .unwrap_or(ptr::null_mut())
}

/// # Safety
/// The world must be null or live, and no further calls may use its handles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_world_destroy(world: *mut mds_bt_world) {
    if !world.is_null() {
        let world = unsafe { Box::from_raw(world) };
        JOINTS.fetch_sub(world.joints.len() as i64, SeqCst);
        BODIES.fetch_sub(world.bodies.len() as i64, SeqCst);
        WORLDS.fetch_sub(1, SeqCst);
    }
}

/// # Safety
/// The caller must have exclusive access to the live world.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_world_set_gravity(
    world: *mut mds_bt_world,
    x: f32,
    y: f32,
    z: f32,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_mut() }.ok_or(MDS_BT_ERR_NULL)?;
        world
            .simulation
            .set_gravity(Vec3([x, y, z]))
            .map_err(invalid)
    })
}

/// # Safety
/// The world must be exclusively accessible. A non-null count must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_world_step(
    world: *mut mds_bt_world,
    dt: f32,
    max_sub_steps: i32,
    fixed_step: f32,
    out_substeps: *mut i32,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_mut() }.ok_or(MDS_BT_ERR_NULL)?;
        let count = world
            .simulation
            .step_simulation(dt, max_sub_steps, fixed_step, |_| {})
            .map_err(step_error)?;
        if !out_substeps.is_null() {
            unsafe { out_substeps.write(count) };
        }
        Ok(())
    })
}

/// # Safety
/// The world must be live and the output must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_world_state_hash(
    world: *mut mds_bt_world,
    out_hash: *mut u64,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        if out_hash.is_null() {
            return Err(MDS_BT_ERR_NULL);
        }
        unsafe { out_hash.write(world.simulation.state_hash()) };
        Ok(())
    })
}

/// # Safety
/// Provide exclusive world access, a readable descriptor and a writable handle slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_body_create(
    world: *mut mds_bt_world,
    desc: *const mds_bt_body_desc,
    out_body: *mut *mut mds_bt_body,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_mut() }.ok_or(MDS_BT_ERR_NULL)?;
        let d = unsafe { desc.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        if out_body.is_null() {
            return Err(MDS_BT_ERR_NULL);
        }
        unsafe { out_body.write(ptr::null_mut()) };
        world.bodies.try_reserve(1).map_err(|_| MDS_BT_ERR_ALLOC)?;
        let body = world
            .simulation
            .create_body(BodyDesc {
                shape_kind: d.shape_kind,
                shape_params: d.shape_params,
                mass: d.mass,
                pose: pose(d.position, d.rotation),
                kinematic: d.kinematic != 0,
                linear_damping: d.linear_damping,
                angular_damping: d.angular_damping,
                restitution: d.restitution,
                friction: d.friction,
                filter: (d.has_filter != 0)
                    .then_some([d.collision_group as i16, d.collision_mask as i16]),
            })
            .map_err(invalid)?;
        let token = Rc::new(mds_bt_body(body));
        unsafe { out_body.write(Rc::as_ptr(&token).cast_mut()) };
        world.bodies.push(token);
        BODIES.fetch_add(1, SeqCst);
        Ok(())
    })
}

/// # Safety
/// The world must be live. Provide writable arrays of three and four floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_body_get_transform(
    world: *mut mds_bt_world,
    body: *mut mds_bt_body,
    out_position: *mut f32,
    out_rotation: *mut f32,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        let body = owned(&world.bodies, body)?;
        let t = world.simulation.public_transform(body.0).map_err(invalid)?;
        unsafe { write_pose((t.origin, t.basis.rotation()), out_position, out_rotation) }
    })
}

/// # Safety
/// Provide exclusive world access and readable arrays of three and four floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_body_set_transform(
    world: *mut mds_bt_world,
    body: *mut mds_bt_body,
    position: *const f32,
    rotation: *const f32,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_mut() }.ok_or(MDS_BT_ERR_NULL)?;
        let body = owned(&world.bodies, body)?;
        let pose = unsafe { pose(array(position)?, array(rotation)?) };
        world
            .simulation
            .set_public_transform(body.0, pose)
            .map_err(invalid)
    })
}

/// # Safety
/// Provide exclusive world access, a readable descriptor and a writable handle slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mds_bt_joint_create(
    world: *mut mds_bt_world,
    desc: *const mds_bt_joint_desc,
    out_joint: *mut *mut mds_bt_joint,
) -> c_int {
    guarded(|| {
        let world = unsafe { world.as_mut() }.ok_or(MDS_BT_ERR_NULL)?;
        let d = unsafe { desc.as_ref() }.ok_or(MDS_BT_ERR_NULL)?;
        if out_joint.is_null() {
            return Err(MDS_BT_ERR_NULL);
        }
        unsafe { out_joint.write(ptr::null_mut()) };
        let a = owned(&world.bodies, d.body_a)?.0;
        let b = owned(&world.bodies, d.body_b)?.0;
        world.joints.try_reserve(1).map_err(|_| MDS_BT_ERR_ALLOC)?;
        let index = world
            .simulation
            .create_joint(JointDesc {
                bodies: [a, b],
                frames: [
                    pose(d.frame_a_position, d.frame_a_rotation),
                    pose(d.frame_b_position, d.frame_b_rotation),
                ],
                linear_lower: Vec3(d.linear_lower),
                linear_upper: Vec3(d.linear_upper),
                angular_lower: Vec3(d.angular_lower),
                angular_upper: Vec3(d.angular_upper),
                spring_enabled: d.spring_enabled.map(|n| n != 0),
                spring_stiffness: d.spring_stiffness,
                use_linear_reference_frame_a: d.use_linear_reference_frame_a != 0,
                disable_collisions: d.disable_collision_between_bodies != 0,
            })
            .map_err(invalid)?;
        let token = Rc::new(mds_bt_joint { _index: index });
        unsafe { out_joint.write(Rc::as_ptr(&token).cast_mut()) };
        world.joints.push(token);
        JOINTS.fetch_add(1, SeqCst);
        Ok(())
    })
}
