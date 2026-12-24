//! MMD's ground plane, 32-bit axis sweep, and persistent dynamics solver.

use crate::axis_sweep::AxisSweep32;
use crate::core::discrete_dynamics_world::{DynamicsCollision, DynamicsState, StepError};
use crate::core::mmd_collision_world::MmdCollisionWorld;
use crate::math::{Quat, Transform, Vec3};
use crate::mmd_step_clock::{FIXED_STEP, MAX_SUBSTEPS};
use crate::raycast::{Ray, RayHit};
use crate::world_objects::{BodyDesc, BodyHandle, JointDesc};
use crate::{InvalidArgument, MmdStepClock};

#[derive(Clone)]
pub struct MmdWorld {
    collision: MmdCollisionWorld,
    dynamics: DynamicsState,
    clock: MmdStepClock,
}

impl Default for MmdWorld {
    fn default() -> Self {
        Self {
            collision: MmdCollisionWorld::new(),
            dynamics: DynamicsState::default(),
            clock: MmdStepClock::default(),
        }
    }
}

impl MmdWorld {
    /// 旧版と同じレイ用 DBVT を有効にする。接触ペアだけが必要な場合は既定で省く。
    pub fn with_ray_acceleration() -> Self {
        Self {
            collision: MmdCollisionWorld::with_sweep(AxisSweep32::new_mmd()),
            dynamics: DynamicsState::default(),
            clock: MmdStepClock::default(),
        }
    }

    /// filter はレイのグループとマスク。床のグループは i16::MIN。
    pub fn ray_test(&self, from: Vec3, to: Vec3, filter: [i16; 2]) -> Option<RayHit> {
        Ray::new(from, to).closest(self.collision.objects(), self.collision.sweep(), filter)
    }

    /// 軸スイープの候補に凸形状の掃引判定を行う。床のグループは i16::MIN。
    pub fn convex_sweep_test(
        &self,
        sweep: crate::continuous::Sweep<'_>,
        filter: [i16; 2],
        allowed: f32,
    ) -> Option<RayHit> {
        let objects = self.collision.objects();
        sweep.closest(objects, self.collision.sweep(), filter, allowed, |i| {
            crate::collision::CollisionShape::Convex(crate::narrowphase::Collider::Primitive(
                objects.data()[i].shape,
            ))
        })
    }

    pub fn create_body(
        &mut self,
        desc: BodyDesc,
        mode: i32,
    ) -> Result<BodyHandle, InvalidArgument> {
        self.collision.create_body(desc, mode)
    }

    /// Removes a model body after its joints have been removed. Foreign, stale
    /// or still constrained handles return an error without changing the world.
    pub fn remove_body(&mut self, body: BodyHandle) -> Result<(), InvalidArgument> {
        self.collision.remove_body(body)
    }

    /// Number of live model bodies, excluding the ground plane.
    pub fn body_count(&self) -> usize {
        self.collision.objects().bodies().len() - 1
    }

    /// Returns the current solver slot. Removing a joint can change this index.
    pub fn create_joint(&mut self, desc: JointDesc, uid: i32) -> Result<usize, InvalidArgument> {
        self.collision.create_joint(desc, uid)
    }

    /// Solver UIDs in Bullet's constraint array order.
    pub fn joint_uids(&self) -> impl ExactSizeIterator<Item = i32> + '_ {
        self.collision
            .objects()
            .joint_data()
            .iter()
            .map(|data| data.mmd_uid.expect("MMD joint UID"))
    }

    /// Removes the last matching constraint, as in ModelDispose and the physics dialog.
    /// Returns false if no constraint has this UID.
    pub fn remove_joint_by_uid(&mut self, uid: i32) -> bool {
        self.collision.objects_mut().remove_mmd_joint(uid)
    }

    pub fn set_gravity(&mut self, gravity: Vec3) -> Result<(), InvalidArgument> {
        self.collision.objects_mut().set_gravity(gravity)
    }

    pub fn set_floor(&mut self, on: bool) -> Result<(), InvalidArgument> {
        self.collision.set_floor(on)
    }

    pub fn set_kinematic(&mut self, body: BodyHandle, on: bool) -> Result<(), InvalidArgument> {
        self.collision.set_kinematic(body, on)
    }

    pub fn set_motion_state(
        &mut self,
        body: BodyHandle,
        world: Transform,
    ) -> Result<(), InvalidArgument> {
        self.collision.set_motion_state(body, world)
    }

    pub fn reseat(&mut self, body: BodyHandle, world: Transform) -> Result<(), InvalidArgument> {
        self.collision.reseat(body, world)
    }

    pub fn stop_at(&mut self, body: BodyHandle, origin: Vec3) -> Result<(), InvalidArgument> {
        self.collision.stop_at(body, origin)
    }

    pub fn body_transform(&self, body: BodyHandle) -> Result<Transform, InvalidArgument> {
        self.collision.body_transform(body)
    }

    pub fn body_matrix(&self, body: BodyHandle) -> Result<[f32; 16], InvalidArgument> {
        self.collision.body_matrix(body)
    }

    pub fn body_pose(&self, body: BodyHandle) -> Result<(Vec3, Quat), InvalidArgument> {
        self.collision.body_pose(body)
    }

    pub fn step(&mut self, dt: f32) -> Result<i32, StepError> {
        self.step_simulation(dt, MAX_SUBSTEPS, FIXED_STEP)
    }

    pub fn step_simulation(
        &mut self,
        dt: f32,
        max_substeps: i32,
        fixed: f32,
    ) -> Result<i32, StepError> {
        let step = self
            .clock
            .advance_with(dt, max_substeps, fixed)
            .map_err(|_| StepError::InvalidArgument)?;
        self.dynamics.step(&mut self.collision, step, |_| {})
    }
}
