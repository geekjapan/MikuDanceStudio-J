//! Altered Rust translation of btSliderConstraint.cpp, see constraints.rs.
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct Slider {
    pub bodies: [usize; 2],
    pub frames: [Transform; 2],
    pub reference_a: bool,
    pub linear: AxisMotor,
    pub angular: AxisMotor,
    /// Linear then angular, as in the two limit rows.
    pub ortho_softness: [f32; 2],
    pub limit_softness: [f32; 2],
    pub limit_damping: [f32; 2],
}
impl Slider {
    pub fn new(bodies: [usize; 2], frames: [Transform; 2], reference_a: bool) -> Self {
        Self {
            bodies,
            frames,
            reference_a,
            linear: axis_motor(1., -1.),
            angular: axis_motor(0., 0.),
            ortho_softness: [1.; 2],
            limit_softness: [1.; 2],
            limit_damping: [1.; 2],
        }
    }
    pub(super) fn rows(&mut self, [a, b]: [BodySnapshot; 2], step: JointStep) -> JointRows {
        let ta = a.world.multiply(self.frames[0]);
        let tb = b.world.multiply(self.frames[1]);
        let [x, p, q] = columns(ta);
        let [other, swing, _] = columns(tb);
        let angular_error = x.cross(other);
        let k = step.fps * step.erp;
        let mut rows = JointRows::default();
        let offset = tb.origin.sub(ta.origin);
        let delta = b.world.origin.sub(a.world.origin);
        let total = a.inverse_mass + b.inverse_mass;
        let factor = if total > 0. {
            (b.inverse_mass / total).clamp(0.01, 0.99)
        } else {
            0.5
        };
        let linear = |i: usize, axis: Vec3, rhs: f32| {
            let torque = delta.cross(axis);
            JointRow {
                axis: LINEAR[i],
                j1_linear: axis,
                j1_angular: torque.scale(factor),
                j2_angular: torque.scale(1. - factor),
                positional_rhs: rhs,
                ..JointRow::default()
            }
        };
        for (i, n) in [(1, p), (2, q)] {
            rows.push(angular_row(
                i,
                n,
                k * self.ortho_softness[1] * angular_error.dot(n),
            ));
        }
        for (i, n) in [(1, p), (2, q)] {
            rows.push(linear(i, n, k * self.ortho_softness[0] * n.dot(offset)));
        }
        let sign = if self.reference_a { 1. } else { -1. };
        let angle = atan2_fast(swing.dot(q), swing.dot(p));
        let angle = adjust_angle(angle, self.angular.lower, self.angular.upper);
        test(&mut self.linear, sign * offset.dot(x));
        test(&mut self.angular, angle);
        let velocities = [
            sign * (a.linear_velocity.dot(x) - b.linear_velocity.dot(x)),
            a.angular_velocity.dot(x) - b.angular_velocity.dot(x),
        ];
        for (i, m) in [self.linear, self.angular].into_iter().enumerate() {
            let limited = m.current_limit != 0;
            if !limited && !m.enabled {
                continue;
            }
            let mut row = if i == 0 {
                linear(0, x, 0.)
            } else {
                angular_row(0, x, 0.)
            };
            if m.enabled && !(limited && m.lower == m.upper) {
                let factor = motor_factor(m, m.target_velocity, k);
                row.positional_rhs = if i == 0 { -sign } else { 1. } * factor * m.target_velocity;
                row.lower_impulse = -m.max_motor_force * step.fps;
                row.upper_impulse = m.max_motor_force * step.fps;
            }
            if limited {
                let error = m.current_limit_error * if i == 0 { sign } else { 1. };
                row.positional_rhs += k * error;
                if m.lower == m.upper {
                    row.lower_impulse = -f32::MAX;
                    row.upper_impulse = f32::MAX;
                } else if error > 0. {
                    row.lower_impulse = 0.;
                    row.upper_impulse = f32::MAX;
                } else {
                    row.lower_impulse = -f32::MAX;
                    row.upper_impulse = 0.;
                }
                let bounce = (1. - self.limit_damping[i]).abs();
                let v = velocities[i];
                // Bullet's linear and angular rows use opposite limit numbering.
                let low = if i == 0 { error < 0. } else { error > 0. };
                if bounce > 0. {
                    if low && v < 0. {
                        row.positional_rhs = row.positional_rhs.max(-bounce * v);
                    }
                    if !low && v > 0. {
                        row.positional_rhs = row.positional_rhs.min(-bounce * v);
                    }
                }
                row.positional_rhs *= self.limit_softness[i];
            }
            rows.push(row);
        }
        rows
    }
}
fn test(m: &mut AxisMotor, position: f32) {
    m.current_position = position;
    (m.current_limit, m.current_limit_error) = if m.lower > m.upper {
        (0, 0.)
    } else if position < m.lower {
        (1, position - m.lower)
    } else if position > m.upper {
        (2, position - m.upper)
    } else {
        (0, 0.)
    };
}
