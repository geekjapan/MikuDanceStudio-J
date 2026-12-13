//! Rust translation of the MikuDanceStudio Bullet 2.75 kernels.

// The measured Bullet API has named add/sub methods. Its native address
// rank hooks are used by the standalone integration test harnesses.
#[allow(clippy::should_implement_trait)]
#[cfg_attr(test, allow(dead_code))]
#[path = "../../mds-bullet/src/core/mod.rs"]
mod core;

pub use core::*;
pub mod convex;
pub mod geometry;
pub mod gimpact;
pub mod mesh;
pub mod narrowphase;
pub mod softbody;

pub mod broadphase;
pub mod bvh;
pub mod collision;
pub mod raycast;

mod mmd_step_clock;
pub use mmd_step_clock::MmdStepClock;

impl Default for time::StepClock {
    fn default() -> Self {
        Self::new()
    }
}
mod mmd_world;
pub use mmd_world::MmdWorld;
pub mod character;
pub mod constraints;
pub mod continuous;
pub mod diagnostics;
pub mod dynamics;
mod linear;
pub mod sdk;
pub mod util;
