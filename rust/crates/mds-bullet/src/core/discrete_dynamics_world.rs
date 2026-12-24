//! Altered translation of Bullet 2.75's default-DBVT dynamics orchestration.
//! Public FFI adoption and CCD sweeps remain external. See mod.rs for the zlib notice.

use super::activation::DeactivationSettings;
use super::dbvt::DbvtPolicy;
use super::discrete_collision_world::{DiscreteCollisionWorld, DynamicsParts};
use super::islands::{IslandConstraint, SimulationIslands, SolverEvent};
use super::math::{Transform, Vec3};
use super::solver::{
    solve_typed_group as solve_group, GroupSelection, SolverWorkspace, TypedConstraint,
    UninitializedSolverSlot,
};
use super::time::{Step, StepClock};
use super::world_objects::{BodyDesc, BodyHandle, JointDesc, Pose, WorldObjects};
use super::InvalidArgument;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepError {
    InvalidArgument,
    UninitializedSolverSlot(usize),
}

pub enum DynamicsEvent<'a> {
    Clock(Step),
    Solver(SolverEvent<'a>),
    Workspace { live: usize, capacity: usize },
}

pub struct DiscreteDynamicsWorld {
    collision: DiscreteCollisionWorld,
    clock: StepClock,
    dynamics: DynamicsState,
}

#[derive(Clone, Default)]
pub(crate) struct DynamicsState {
    islands: SimulationIslands,
    solver: SolverWorkspace,
}

pub(crate) trait DynamicsCollision {
    fn objects_mut(&mut self) -> &mut WorldObjects;
    fn detect(&mut self);
    fn dynamics_parts(&mut self) -> DynamicsParts<'_, impl Iterator<Item = [usize; 2]> + '_>;
}

impl DiscreteDynamicsWorld {
    pub fn public(policy: DbvtPolicy) -> Self {
        Self {
            collision: DiscreteCollisionWorld::public(policy),
            clock: StepClock::new(),
            dynamics: DynamicsState::default(),
        }
    }

    pub fn collision(&self) -> &DiscreteCollisionWorld {
        &self.collision
    }

    pub fn solver_workspace(&self) -> &SolverWorkspace {
        &self.dynamics.solver
    }

    pub fn create_body(&mut self, desc: BodyDesc) -> Result<BodyHandle, InvalidArgument> {
        self.collision.create_body(desc)
    }

    pub fn create_joint(&mut self, desc: JointDesc) -> Result<usize, InvalidArgument> {
        self.collision.create_joint(desc)
    }

    pub fn public_transform(&self, body: BodyHandle) -> Result<Transform, InvalidArgument> {
        self.collision.public_transform(body)
    }

    pub fn set_public_transform(
        &mut self,
        body: BodyHandle,
        pose: Pose,
    ) -> Result<(), InvalidArgument> {
        self.collision.set_public_transform(body, pose)
    }

    pub fn set_gravity(&mut self, gravity: Vec3) -> Result<(), InvalidArgument> {
        self.collision.objects_mut().set_gravity(gravity)
    }

    pub fn state_hash(&self) -> u64 {
        self.collision.objects().public_state_hash()
    }

    pub fn step_simulation(
        &mut self,
        dt: f32,
        max_substeps: i32,
        fixed: f32,
        observe: impl FnMut(DynamicsEvent<'_>),
    ) -> Result<i32, StepError> {
        let step = self
            .clock
            .advance(dt, max_substeps, fixed)
            .map_err(|_| StepError::InvalidArgument)?;
        self.dynamics.step(&mut self.collision, step, observe)
    }
}

impl DynamicsState {
    pub(crate) fn step(
        &mut self,
        collision: &mut impl DynamicsCollision,
        step: Step,
        mut observe: impl FnMut(DynamicsEvent<'_>),
    ) -> Result<i32, StepError> {
        observe(DynamicsEvent::Clock(step));
        if step.requested != 0 {
            let objects = collision.objects_mut();
            objects.save_kinematic_state(step.dt);
            objects.apply_gravity();
            for _ in 0..step.executed {
                collision.objects_mut().predict_unconstraint_motion(step.dt);
                collision.detect();
                self.solve_constraints(collision, step.dt, &mut observe)?;
                let objects = collision.objects_mut();
                objects.integrate_transforms(step.dt);
                objects.update_activation_state(step.dt, DeactivationSettings::default());
                objects.synchronize_motion_states(step.remainder, false);
            }
        }
        let objects = collision.objects_mut();
        if step.executed == 0 {
            objects.synchronize_motion_states(step.remainder, false);
        }
        objects.clear_forces();
        Ok(step.requested)
    }

    fn solve_constraints(
        &mut self,
        collision: &mut impl DynamicsCollision,
        dt: f32,
        observe: &mut impl FnMut(DynamicsEvent<'_>),
    ) -> Result<(), StepError> {
        self.solve_registered(collision.dynamics_parts(), std::iter::empty(), dt, observe)
    }

    pub(crate) fn solve_registered<'a, C: TypedConstraint>(
        &mut self,
        parts: DynamicsParts<'a, impl Iterator<Item = [usize; 2]>, C>,
        additional: impl Iterator<Item = super::contact_solver::ContactManifold<'a>>,
        dt: f32,
        observe: &mut impl FnMut(DynamicsEvent<'_>),
    ) -> Result<(), StepError> {
        let (bodies, objects, joints, pairs, manifolds) = parts;
        let constraints: Vec<_> = joints
            .iter()
            .map(|joint| IslandConstraint {
                bodies: joint.bodies(),
            })
            .collect();
        let mut island_manifolds: Vec<_> = manifolds.iter().map(|m| m.island_view()).collect();
        self.islands.calculate(objects, pairs, &constraints);
        let mut contacts: Vec<_> = manifolds.iter_mut().map(|m| m.contact_view()).collect();
        for contact in additional {
            island_manifolds.push(super::islands::IslandManifold {
                bodies: contact.bodies,
            });
            contacts.push(contact);
        }
        let workspace = &mut self.solver;
        let mut result = Ok(());
        self.islands.solve_constraints(
            objects,
            &island_manifolds,
            &constraints,
            true,
            |objects, event| {
                let group = matches!(&event, SolverEvent::SolveGroup { .. });
                if !group {
                    observe(DynamicsEvent::Solver(event));
                    return;
                }
                if let SolverEvent::SolveGroup {
                    island,
                    constraints,
                } = &event
                {
                    observe(DynamicsEvent::Solver(SolverEvent::SolveGroup {
                        island: super::islands::IslandCallback {
                            island_id: island.island_id,
                            bodies: island.bodies,
                            manifolds: island.manifolds,
                        },
                        constraints,
                    }));
                    if result.is_ok() {
                        result = solve_group(
                            workspace,
                            objects,
                            bodies,
                            joints,
                            &mut contacts,
                            GroupSelection {
                                bodies: island.bodies,
                                joints: constraints,
                                manifolds: island.manifolds,
                            },
                            dt,
                        );
                    }
                }
                observe(DynamicsEvent::Workspace {
                    live: workspace.live_len(),
                    capacity: workspace.native_capacity(),
                });
            },
        );
        result.map_err(|UninitializedSolverSlot(slot)| StepError::UninitializedSolverSlot(slot))
    }
}
