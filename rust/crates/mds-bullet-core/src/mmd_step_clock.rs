//! MMD's altered translation of Bullet 2.75's btDiscreteDynamicsWorld::stepSimulation clock.
//! See mds-bullet/src/core/mod.rs for the zlib notice.

use crate::{time::Step, InvalidArgument};

/// Fractional simulation time carried between MMD window pumps.
#[derive(Debug)]
pub struct MmdStepClock {
    local_time: f32,
}

const FIXED_STEP: f32 = 1.0 / 60.0;
const MAX_SUBSTEPS: i32 = 10;

impl Default for MmdStepClock {
    fn default() -> Self {
        Self {
            local_time: FIXED_STEP,
        }
    }
}

impl MmdStepClock {
    /// A playback pump passes a negative delta when catch-up spends more than its budget.
    pub fn advance(&mut self, dt: f32) -> Result<Step, InvalidArgument> {
        let mut remainder = self.local_time + dt;
        if !remainder.is_finite() {
            return Err(InvalidArgument);
        }
        let requested = if remainder >= FIXED_STEP {
            let count = remainder / FIXED_STEP;
            if count >= 2_147_483_648.0 {
                return Err(InvalidArgument);
            }
            let count = count as i32;
            remainder -= count as f32 * FIXED_STEP;
            count
        } else {
            0
        };
        self.local_time = remainder;
        Ok(Step {
            requested,
            executed: requested.min(MAX_SUBSTEPS),
            dt: FIXED_STEP,
            remainder,
        })
    }
}
