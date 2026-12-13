//! P1 の旧ビルドには USE_SIMD がない。製品と同じ Rust の各モジュールを
//! 読み込み、拘束の解決にはスカラーの行演算を指定する。
#![forbid(unsafe_code)]

#[path = "../../../../../rust/crates/mds-bullet/src/core"]
pub mod core {
    pub mod activation;
    pub mod axis_sweep;
    pub mod body;
    pub mod box_box;
    pub mod contact;
    pub mod contact_solver;
    #[cfg_attr(test, allow(dead_code, reason = "DBVT 単体試験専用の順位指定"))]
    pub mod dbvt;
    #[cfg_attr(test, allow(dead_code, reason = "DBVT 単体試験専用の順位指定"))]
    pub mod dbvt_broadphase;
    pub mod discrete_collision_world;
    pub mod discrete_dynamics_world;
    pub mod dispatcher;
    pub mod gjk_epa;
    pub mod gjk_pair;
    pub mod islands;
    pub mod joint_coordinates;
    pub mod joint_rows;
    #[allow(clippy::should_implement_trait)]
    pub mod math;
    pub mod pair_cache;
    #[path = "solver.rs"]
    pub mod rows;
    pub mod shape;
    pub mod simplex;
    pub mod time;
    pub mod world_objects;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct InvalidArgument;

    impl Default for time::StepClock {
        fn default() -> Self {
            Self::new()
        }
    }

    pub mod solver {
        pub(crate) use super::rows::product;
        pub use super::rows::{
            GroupSelection, ImpulseRow, Joint, SolverBodies, SolverWorkspace, TypedConstraint,
            UninitializedSolverSlot,
        };
        use super::rows::{GroupSolver, SolverMode};
        use super::{body::RigidBody, contact_solver::ContactManifold, islands::IslandObject};

        pub fn solve_group(
            workspace: &mut SolverWorkspace,
            objects: &mut [IslandObject],
            bodies: &mut [RigidBody],
            joints: &mut [Joint],
            manifolds: &mut [ContactManifold<'_>],
            selection: GroupSelection<'_>,
            dt: f32,
        ) -> Result<(), UninitializedSolverSlot> {
            solve_typed_group(workspace, objects, bodies, joints, manifolds, selection, dt)
        }

        pub fn solve_typed_group<C: TypedConstraint>(
            workspace: &mut SolverWorkspace,
            objects: &mut [IslandObject],
            bodies: &mut [RigidBody],
            joints: &mut [C],
            manifolds: &mut [ContactManifold<'_>],
            selection: GroupSelection<'_>,
            dt: f32,
        ) -> Result<(), UninitializedSolverSlot> {
            let mut solver = GroupSolver::setup_constraints(
                workspace,
                objects,
                bodies,
                joints,
                manifolds,
                selection,
                dt,
                SolverMode::Scalar,
            )?;
            solver.iterate_constraints(bodies, joints, |_, _| {})?;
            solver.writeback(bodies, manifolds);
            Ok(())
        }
    }
}

pub use core::{dbvt, discrete_dynamics_world, math, world_objects};
