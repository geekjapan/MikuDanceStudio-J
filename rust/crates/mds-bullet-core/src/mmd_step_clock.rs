//! MMD's altered translation of Bullet 2.75's btDiscreteDynamicsWorld::stepSimulation clock.
//! See mds-bullet/src/core/mod.rs for the zlib notice.

use crate::{time::Step, InvalidArgument};

/// Fractional simulation time carried between MMD window pumps.
#[derive(Clone, Debug)]
pub struct MmdStepClock {
    local_time: f32,
}

pub(crate) const FIXED_STEP: f32 = 1.0 / 60.0;
pub(crate) const MAX_SUBSTEPS: i32 = 10;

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
        self.advance_with(dt, MAX_SUBSTEPS, FIXED_STEP)
    }

    /// The C interface can override both parameters, including a variable step.
    pub fn advance_with(
        &mut self,
        dt: f32,
        max_substeps: i32,
        fixed: f32,
    ) -> Result<Step, InvalidArgument> {
        if !dt.is_finite() {
            return Err(InvalidArgument);
        }
        if max_substeps == 0 {
            let count = i32::from(dt.abs() >= f32::EPSILON);
            self.local_time = dt;
            return Ok(Step {
                requested: count,
                executed: count,
                dt,
                remainder: dt,
            });
        }
        if !fixed.is_finite() || fixed == 0.0 {
            return Err(InvalidArgument);
        }
        let mut remainder = self.local_time + dt;
        if !remainder.is_finite() {
            return Err(InvalidArgument);
        }
        let requested = if remainder >= fixed {
            let count = remainder / fixed;
            if !(-2_147_483_648.0..2_147_483_648.0).contains(&count) {
                return Err(InvalidArgument);
            }
            let count = count as i32;
            remainder -= count as f32 * fixed;
            count
        } else {
            0
        };
        self.local_time = remainder;
        Ok(Step {
            requested,
            // The MMD ABI passes signed limits through. A negative loop bound
            // takes no iterations, but still enters the nonzero requested branch.
            executed: if requested == 0 {
                0
            } else {
                requested.min(max_substeps)
            },
            dt: fixed,
            remainder,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mmd_accepts_the_signed_step_parameters_of_the_native_interface() {
        let mut clock = MmdStepClock::default();
        let step = clock.advance_with(0.03125, -1, 0.015625).unwrap();
        assert_eq!(step.requested, 3);
        assert_eq!(step.executed, -1);
        assert_eq!(clock.advance_with(0.0, -2, 0.015625).unwrap().executed, 0);
        assert_eq!(clock.advance_with(-0.03125, 0, 1.0).unwrap().executed, 1);
        let step = clock.advance_with(0.125, 2, -0.03125).unwrap();
        assert_eq!(step.requested, -3);
        assert_eq!(step.remainder, 0.0);
    }

    #[test]
    fn variable_steps_replace_the_clock_and_fixed_steps_return_the_unclamped_count() {
        let mut clock = MmdStepClock::default();
        assert_eq!(clock.advance_with(0.0, 0, 0.0).unwrap().executed, 0);
        let step = clock.advance_with(0.375, 0, 0.0).unwrap();
        assert_eq!(
            (step.requested, step.executed, step.dt, step.remainder),
            (1, 1, 0.375, 0.375)
        );
        let step = clock.advance_with(-0.0625, 1, 0.125).unwrap();
        assert_eq!(
            (step.requested, step.executed, step.dt, step.remainder),
            (2, 1, 0.125, 0.0625)
        );
        for args in [
            (1.0, 1, f32::NAN),
            (1.0, 1, 0.0),
            (f32::NAN, 0, 0.0),
            (f32::MAX, 2, 0.125),
        ] {
            assert!(clock.advance_with(args.0, args.1, args.2).is_err());
        }
        assert_eq!(clock.advance_with(0.0625, 2, 0.125).unwrap().executed, 1);
    }
}
