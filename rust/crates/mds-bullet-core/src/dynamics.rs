//! Altered Rust translation of Bullet 2.75 dynamics worlds.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.
use crate::{
    activation::ActivationState,
    body::RigidBody,
    dbvt::{Aabb, DbvtPolicy},
    discrete_collision_world::DiscreteCollisionWorld,
    discrete_dynamics_world::{DynamicsCollision, StepError},
    math::Vec3,
    solver::{solve_group, GroupSelection, SolverWorkspace, UninitializedSolverSlot},
    world_objects::{BodyDesc, BodyHandle},
    InvalidArgument,
};

/// Single variable step, no island splitting or fixed-step accumulator.
pub struct SimpleDynamicsWorld {
    collision: DiscreteCollisionWorld,
    solver: SolverWorkspace,
}

impl SimpleDynamicsWorld {
    pub fn new(policy: DbvtPolicy) -> Self {
        let mut world = Self {
            collision: DiscreteCollisionWorld::public(policy),
            solver: SolverWorkspace::default(),
        };
        world.set_gravity(Vec3([0., 0., -10.])).unwrap();
        world
    }
    pub fn collision(&self) -> &DiscreteCollisionWorld {
        &self.collision
    }
    pub fn create_body(&mut self, mut desc: BodyDesc) -> Result<BodyHandle, InvalidArgument> {
        desc.filter.get_or_insert([1, -1]);
        self.collision.create_body(desc)
    }
    pub fn remove_body(&mut self, handle: BodyHandle) -> Result<(), InvalidArgument> {
        let i = self.collision.objects.index(handle)?;
        self.collision.unregister_proxy(i);
        self.collision.objects.remove_unconstrained_body(handle, i);
        Ok(())
    }
    pub fn body_mut(&mut self, handle: BodyHandle) -> Result<&mut RigidBody, InvalidArgument> {
        let i = self.collision.objects.index(handle)?;
        Ok(&mut self.collision.objects.solver_parts().0[i])
    }
    pub fn set_gravity(&mut self, gravity: Vec3) -> Result<(), InvalidArgument> {
        self.collision.objects.set_gravity(gravity)?;
        for body in self.collision.objects.solver_parts().0 {
            body.set_gravity(gravity);
        }
        Ok(())
    }
    fn update_aabbs(&mut self) {
        let world = &mut self.collision;
        for (i, data) in world.objects.data().iter().enumerate() {
            if data.collision_flags & 1 == 0 && world.objects.objects()[i].activation.is_active() {
                let (min, max) = data.shape.aabb(world.objects.bodies()[i].snapshot().world);
                world
                    .broadphase
                    .set_aabb(world.proxy_by_body[i], Aabb { min, max });
            }
        }
    }
    pub fn step_simulation(&mut self, dt: f32) -> Result<i32, StepError> {
        if dt <= 0. || !dt.is_finite() {
            return Err(StepError::InvalidArgument);
        }
        let (bodies, objects, _) = self.collision.objects_mut().solver_parts();
        for (body, object) in bodies.iter_mut().zip(objects) {
            if object.activation.is_active() && !body.snapshot().is_static {
                body.apply_gravity();
                body.integrate_velocities(dt);
                body.apply_damping(dt);
                body.set_interpolation_world_transform(body.predict_transform(dt));
            }
        }
        self.update_aabbs();
        self.collision.dispatch_pairs();
        let (bodies, objects, _, _, manifolds) = self.collision.dynamics_parts();
        if !manifolds.is_empty() {
            let mut contacts: Vec<_> = manifolds.iter_mut().map(|m| m.contact_view()).collect();
            let indices: Vec<_> = (0..contacts.len()).collect();
            solve_group(
                &mut self.solver,
                objects,
                bodies,
                &mut [],
                &mut contacts,
                GroupSelection {
                    bodies: &[],
                    joints: &[],
                    manifolds: &indices,
                },
                dt,
            )
            .map_err(|UninitializedSolverSlot(i)| StepError::UninitializedSolverSlot(i))?;
        }
        for (body, object) in bodies.iter_mut().zip(objects) {
            if object.activation.is_active() && !body.snapshot().is_static {
                body.set_center_of_mass_transform(body.predict_transform(dt));
            }
        }
        self.update_aabbs();
        let world = &mut self.collision.objects;
        for i in 0..world.data.len() {
            if world.objects()[i].activation.state != ActivationState::IslandSleeping {
                let t = world.bodies()[i].snapshot().world;
                world.data[i].motion.set_world_transform(t);
            }
        }
        for body in world.solver_parts().0 {
            body.clear_forces();
        }
        Ok(1)
    }
}

mod actions;
mod ccd;
mod extended;
pub use actions::{ActionContext, ActionId, ActionWorld, ContinuousDynamicsWorld, DynamicsWorld};
pub use ccd::Ccd;
