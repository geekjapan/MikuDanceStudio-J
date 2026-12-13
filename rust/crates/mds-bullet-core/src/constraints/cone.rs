//! Altered Rust translation of btConeTwistConstraint.cpp, see constraints.rs.
use super::*;

const X: Vec3 = Vec3([1., 0., 0.]);

#[derive(Clone, Copy, Debug)]
pub struct ConeTwist {
    pub bodies: [usize; 2],
    pub frames: [Transform; 2],
    pub swing: [f32; 2],
    pub twist: f32,
    pub softness: f32,
    pub bias: f32,
    pub relaxation: f32,
    pub fix_threshold: f32,
    pub motor_enabled: bool,
    target: Quat,
}

fn rotation(mut q: Quat, short: bool) -> (f32, Vec3) {
    let mut angle = 2. * mds_crtmath::acosf(q.0[3]);
    if short && angle > PI {
        q = Quat(q.0.map(|v| -v));
        angle = 2. * mds_crtmath::acosf(q.0[3]);
    }
    let [x, y, z, _] = q.0;
    let axis = Vec3([x, y, z]);
    (
        angle,
        if angle > f32::EPSILON {
            axis.normalize()
        } else {
            axis
        },
    )
}

fn decompose(q: Quat, normalize: bool) -> (Quat, Quat) {
    let v = q.rotate(X);
    let cone = shortest_arc(X, if normalize { v.normalize() } else { v }).normalize();
    (cone, cone.inverse().multiply(q).normalize())
}

impl ConeTwist {
    pub fn new(bodies: [usize; 2], frames: [Transform; 2]) -> Self {
        Self {
            bodies,
            frames,
            swing: [1e18; 2],
            twist: 1e18,
            softness: 1.,
            bias: 0.3,
            relaxation: 1.,
            fix_threshold: 0.05,
            motor_enabled: false,
            target: Quat::IDENTITY,
        }
    }

    pub fn set_motor_target(&mut self, relative: Quat) {
        let q = self.frames[1]
            .basis
            .rotation()
            .inverse()
            .multiply(relative)
            .multiply(self.frames[0].basis.rotation());
        self.set_constraint_target(q);
    }

    pub fn set_constraint_target(&mut self, target: Quat) {
        let (mut cone, mut twist) = decompose(target, false);
        if self.swing.iter().all(|&s| s >= 0.05) {
            let (angle, axis) = rotation(cone, false);
            if angle.abs() > f32::EPSILON {
                cone = Quat::from_axis_angle(axis, angle.min(self.ellipse_limit(axis)));
            }
        }
        if self.twist >= 0.05 {
            let (angle, axis) = rotation(twist, true);
            if angle.abs() > f32::EPSILON {
                twist = Quat::from_axis_angle(axis, angle.min(self.twist));
            }
        }
        self.target = cone.multiply(twist);
    }

    pub fn motor_target(&self) -> Quat {
        self.target
    }

    pub fn point_for_angle(&self, angle: f32, length: f32) -> Vec3 {
        let axis = Vec3([0., mds_crtmath::cosf(angle), -mds_crtmath::sinf(angle)]);
        Quat::from_axis_angle(axis, self.ellipse_limit(axis)).rotate(X.scale(length))
    }

    fn ellipse_limit(&self, axis: Vec3) -> f32 {
        let [a, b] = self.swing;
        let [_, x, y] = axis.0;
        if x.abs() <= f32::EPSILON {
            return a;
        }
        let slope = (y * y) / (x * x);
        ((1. + slope) / (1. / (b * b) + slope / (a * a))).sqrt()
    }

    fn ellipse_normal(&self, mut axis: Vec3) -> Vec3 {
        let y = -axis.0[2];
        let z = axis.0[1];
        if z.abs() > f32::EPSILON {
            let grad = y / z * (self.swing[1] / self.swing[0]);
            let corrected = (grad * z).abs();
            axis.0[2] = if y > 0. { -corrected } else { corrected };
            axis = axis.normalize();
        }
        axis
    }

    fn restricted_swing(&self, ta: Transform, tb: Transform) -> Option<(Vec3, f32)> {
        let [a, b, c] = columns(ta);
        let d = columns(tb)[0];
        let (mut x, mut y, mut z) = (d.dot(a), d.dot(b), d.dot(c));
        let [first, second] = self.swing;
        let fixed = self.swing.map(|s| s < self.fix_threshold);
        if fixed == [true, true] {
            return (y.abs() >= f32::EPSILON || z.abs() >= f32::EPSILON)
                .then_some((d.cross(a).negate(), 0.));
        }
        let (s, span) = if fixed[0] {
            if y.abs() < f32::EPSILON {
                return None;
            }
            y = 0.;
            (&mut z, second)
        } else {
            if z.abs() < f32::EPSILON {
                return None;
            }
            z = 0.;
            (&mut y, first)
        };
        let angle = mds_crtmath::atan2f(*s, x);
        if angle.abs() > span {
            x = mds_crtmath::cosf(span);
            *s = mds_crtmath::sinf(span).copysign(angle);
        }
        let target = a.scale(x).add(b.scale(y)).add(c.scale(z)).normalize();
        let axis = d.cross(target).negate();
        (axis.length2() > 0.).then(|| (axis.normalize(), axis.length()))
    }

    pub(super) fn rows(&self, [a, b]: [BodySnapshot; 2], step: JointStep) -> JointRows {
        let [fa, fb] = self.frames;
        let ra = a.world.basis.apply(fa.origin);
        let rb = b.world.basis.apply(fb.origin);
        let error = rb.add(b.world.origin).sub(ra).sub(a.world.origin);
        let mut rows = pivot_rows(ra, rb, error, step.fps * step.erp, 0.);
        let ta = a.world.multiply(fa);
        let tb = b.world.multiply(fb);
        let mut twist = None;
        let swing = if self.motor_enabled {
            let pose = Transform {
                basis: Basis::from_rotation(self.target),
                origin: Vec3::ZERO,
            };
            let delta = tb.multiply(pose).multiply(ta.inverse());
            let (angle, axis) = rotation(delta.basis.rotation(), false);
            (angle.abs() >= f32::EPSILON).then_some((axis, angle))
        } else {
            let qa = a.world.basis.rotation().multiply(fa.basis.rotation());
            let qb = b.world.basis.rotation().multiply(fb.basis.rotation());
            let (cone, q_twist) = decompose(qb.inverse().multiply(qa), true);
            if self.twist >= 0. {
                let (angle, axis) = rotation(q_twist, true);
                let limit = self.twist * self.softness;
                if angle > limit {
                    twist = Some((qb.rotate(axis.negate()), angle - limit));
                }
            }
            if self.swing.iter().all(|&s| s >= self.fix_threshold) {
                let (angle, axis) = rotation(cone, false);
                let limit = self.ellipse_limit(axis) * self.softness;
                (angle > limit)
                    .then(|| (qb.rotate(self.ellipse_normal(axis).negate()), angle - limit))
            } else {
                self.restricted_swing(ta, tb)
            }
        };
        let limited = |i, axis: Vec3, correction| {
            let scaled = axis.scale(self.relaxation).scale(self.relaxation);
            angular_row(i, scaled, step.fps * self.bias * correction)
        };
        if let Some((axis, error)) = swing {
            if self.swing.iter().all(|&s| s < self.fix_threshold) {
                let [_, p, q] = columns(ta);
                for (i, n) in [(1, p), (2, q)] {
                    rows.push(angular_row(i, n, step.fps * self.relaxation * axis.dot(n)));
                }
            } else {
                let mut row = limited(1, axis, error);
                row.lower_impulse = 0.;
                rows.push(row);
            }
        }
        if let Some((axis, error)) = twist {
            let mut row = limited(0, axis, error);
            if self.twist > 0. {
                row.lower_impulse = 0.;
            }
            rows.push(row);
        }
        rows
    }
}
