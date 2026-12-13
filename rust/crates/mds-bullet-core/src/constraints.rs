//! Altered Rust translation of Bullet 2.75 constraint row generators.
//! See mds-bullet/src/core/{mod,joint_rows}.rs for the Bullet zlib notices.
use crate::{
    body::BodySnapshot,
    contact::plane_space,
    joint_coordinates::calculate_coordinates,
    joint_rows::{
        adjust_angle, motor_factor, normalize_angle, AngularMotor, AxisMotor, JointAxis, JointRow,
        JointRows, JointState, JointStep, Spring,
    },
    math::{Basis, Quat, Transform, Vec3},
    solver::{Joint, TypedConstraint},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
mod cone;
pub use cone::ConeTwist;
mod slider;
pub use slider::Slider;
pub mod pair;

/// A mixed group can be passed directly to GroupSolver::setup_constraints
/// and GroupSolver::iterate_constraints, alongside contact manifolds.
#[derive(Clone, Debug)]
pub enum Constraint {
    SixDof(Box<Joint>),
    Point2Point {
        bodies: [usize; 2],
        pivots: [Vec3; 2],
        impulse_clamp: f32,
    },
    Hinge(Hinge),
    Slider(Slider),
    ConeTwist(ConeTwist),
}

impl TypedConstraint for Constraint {
    fn bodies(&self) -> [usize; 2] {
        match self {
            Self::SixDof(j) => j.bodies,
            Self::Point2Point { bodies, .. } => *bodies,
            Self::Hinge(h) => h.bodies,
            Self::Slider(s) => s.bodies,
            Self::ConeTwist(c) => c.bodies,
        }
    }

    fn rows(&mut self, bodies: [BodySnapshot; 2], step: JointStep) -> JointRows {
        match self {
            Self::SixDof(j) => j.rows(bodies, step),
            Self::Point2Point {
                pivots,
                impulse_clamp,
                ..
            } => {
                let [a, b] = bodies.map(|b| b.world);
                let ra = a.basis.apply(pivots[0]);
                let rb = b.basis.apply(pivots[1]);
                let error = rb.add(b.origin).sub(ra).sub(a.origin);
                pivot_rows(ra, rb, error, step.fps * step.erp, *impulse_clamp)
            }
            Self::Hinge(h) => h.rows(bodies, step),
            Self::Slider(s) => s.rows(bodies, step),
            Self::ConeTwist(c) => c.rows(bodies, step),
        }
    }
}

fn frame(origin: Vec3, x: Vec3, y: Vec3, z: Vec3) -> Transform {
    Transform {
        origin,
        basis: Basis([x.0, y.0, z.0]).transpose(),
    }
}
fn columns(t: Transform) -> [Vec3; 3] {
    t.basis.transpose().0.map(Vec3)
}

fn axis_motor(lower: f32, upper: f32) -> AxisMotor {
    AxisMotor {
        lower,
        upper,
        enabled: false,
        target_velocity: 0.,
        max_motor_force: 0.,
        current_position: 0.,
        current_limit: 0,
        current_limit_error: 0.,
    }
}

/// Hinge2 supplies suspension on local Z. The second axis is local X.
pub fn hinge2(
    bodies: [usize; 2],
    world: [Transform; 2],
    anchor: Vec3,
    axis1: Vec3,
    axis2: Vec3,
) -> Joint {
    let z = axis1.normalize();
    let x = axis2.normalize();
    let mut joint = two_axis(
        bodies,
        world,
        frame(anchor, x, z.cross(x), z),
        [(1., -1.), (0., 0.), (-FRAC_PI_4, FRAC_PI_4)],
    );
    joint.state.linear[2] = AxisMotor {
        enabled: true,
        ..axis_motor(-1., 1.)
    };
    let c = calculate_coordinates(world[0], world[1], joint.frames[0], joint.frames[1]);
    joint.state.springs[2] = Spring {
        enabled: true,
        equilibrium: c.coordinates.linear_diff.0[2],
        stiffness: PI * PI * 4.,
        damping: 0.01,
    };
    joint
}

/// Universal joint with the two perpendicular axes in world space.
pub fn universal(
    bodies: [usize; 2],
    world: [Transform; 2],
    anchor: Vec3,
    axis1: Vec3,
    axis2: Vec3,
) -> Joint {
    let z = axis1.normalize();
    let y = axis2.normalize();
    two_axis(
        bodies,
        world,
        frame(anchor, y.cross(z), y, z),
        [
            (0., 0.),
            (-FRAC_PI_2 + 0.01, FRAC_PI_2 - 0.01),
            (-PI + 0.01, PI - 0.01),
        ],
    )
}
fn two_axis(
    bodies: [usize; 2],
    world: [Transform; 2],
    anchor: Transform,
    limits: [(f32, f32); 3],
) -> Joint {
    Joint {
        bodies,
        frames: world.map(|t| t.inverse().multiply(anchor)),
        state: JointState {
            linear: [axis_motor(0., 0.); 3],
            angular: limits.map(|(low, high)| AngularMotor {
                motor: AxisMotor {
                    max_motor_force: 0.1,
                    ..axis_motor(low, high)
                },
                erp: 0.5,
                bounce: 0.,
            }),
            linear_erp: 0.5,
            springs: [Spring {
                enabled: false,
                equilibrium: 0.,
                stiffness: 0.,
                damping: 1.,
            }; 6],
        },
    }
}

const LINEAR: [JointAxis; 3] = [JointAxis::LinearX, JointAxis::LinearY, JointAxis::LinearZ];
const ANGULAR: [JointAxis; 3] = [
    JointAxis::AngularX,
    JointAxis::AngularY,
    JointAxis::AngularZ,
];

fn pivot_rows(ra: Vec3, rb: Vec3, error: Vec3, k: f32, clamp: f32) -> JointRows {
    let mut rows = JointRows::default();
    let limit = if clamp > 0. { clamp } else { f32::MAX };
    for (i, axis) in LINEAR.into_iter().enumerate() {
        let n = Vec3(Basis::IDENTITY.0[i]);
        rows.push(JointRow {
            axis,
            j1_linear: n,
            j1_angular: ra.cross(n),
            j2_angular: n.cross(rb),
            positional_rhs: k * error.0[i],
            lower_impulse: -limit,
            upper_impulse: limit,
            cfm: 0.,
        });
    }
    rows
}

fn angular_row(i: usize, n: Vec3, rhs: f32) -> JointRow {
    JointRow {
        axis: ANGULAR[i],
        j1_angular: n,
        j2_angular: n.negate(),
        positional_rhs: rhs,
        ..JointRow::default()
    }
}

fn atan2_fast(y: f32, x: f32) -> f32 {
    let v = y.abs();
    let angle = if x >= 0. {
        FRAC_PI_4 - FRAC_PI_4 * ((x - v) / (x + v))
    } else {
        3. * FRAC_PI_4 - FRAC_PI_4 * ((x + v) / (v - x))
    };
    if y < 0. {
        -angle
    } else {
        angle
    }
}

fn shortest_arc(from: Vec3, to: Vec3) -> Quat {
    let d = from.dot(to);
    if d < -1. + f32::EPSILON {
        let [x, y, z] = plane_space(from).0;
        return Quat([x, y, z, 0.]);
    }
    let s = ((1. + d) * 2.).sqrt();
    let [x, y, z] = from.cross(to).scale(1. / s).0;
    Quat([x, y, z, s * 0.5])
}

#[derive(Clone, Copy, Debug)]
pub struct Hinge {
    pub bodies: [usize; 2],
    pub frames: [Transform; 2],
    pub reference_a: bool,
    pub motor: AxisMotor,
    pub bias: f32,
    pub relaxation: f32,
}

impl Hinge {
    pub fn new(bodies: [usize; 2], frames: [Transform; 2]) -> Self {
        Self {
            bodies,
            frames,
            reference_a: false,
            motor: axis_motor(1., -1.),
            bias: 0.3,
            relaxation: 1.,
        }
    }
    pub fn from_axes(
        bodies: [usize; 2],
        body_a: Transform,
        pivots: [Vec3; 2],
        [a, b]: [Vec3; 2],
    ) -> Self {
        let [x, y, z] = columns(body_a);
        let d = a.dot(x);
        let (p, q) = if d >= 1. - f32::EPSILON {
            (z.negate(), y)
        } else if d <= -1. + f32::EPSILON {
            (z, y)
        } else {
            let q = a.cross(x);
            (q.cross(a), q)
        };
        let r = shortest_arc(a, b).rotate(p);
        Self::new(
            bodies,
            [
                frame(pivots[0], p, q, a),
                frame(pivots[1], r, b.cross(r), b),
            ],
        )
    }
    pub fn set_limit(&mut self, lower: f32, upper: f32) {
        self.motor.lower = normalize_angle(lower);
        self.motor.upper = normalize_angle(upper);
    }
    fn sign(self) -> f32 {
        if self.reference_a {
            -1.
        } else {
            1.
        }
    }
    pub fn angle(self, [a, b]: [Transform; 2]) -> f32 {
        let [x, y, _] = columns(a.multiply(self.frames[0]));
        let swing = columns(b.multiply(self.frames[1]))[1];
        self.sign() * atan2_fast(swing.dot(x), swing.dot(y))
    }
    pub fn set_target(&mut self, world: [Transform; 2], mut angle: f32, dt: f32) {
        if self.motor.lower < self.motor.upper {
            angle = angle.clamp(self.motor.lower, self.motor.upper);
        }
        self.motor.target_velocity = (angle - self.angle(world)) / dt;
    }
    pub fn set_target_rotation(&mut self, world: [Transform; 2], relative: Quat, dt: f32) {
        let q = self.frames[1]
            .basis
            .rotation()
            .inverse()
            .multiply(relative)
            .multiply(self.frames[0].basis.rotation())
            .normalize();
        let z = Vec3([0., 0., 1.]);
        let swing = shortest_arc(z, q.rotate(z).normalize());
        let mut twist = swing.inverse().multiply(q).normalize();
        if twist.0[3] < 0. {
            twist = Quat(twist.0.map(|v| -v));
        }
        let angle = 2. * mds_crtmath::acosf(twist.0[3].clamp(-1., 1.));
        self.set_target(world, if twist.0[2] < 0. { -angle } else { angle }, dt);
    }
    fn rows(&mut self, [a, b]: [BodySnapshot; 2], step: JointStep) -> JointRows {
        let ta = a.world.multiply(self.frames[0]);
        let tb = b.world.multiply(self.frames[1]);
        let k = step.fps * step.erp;
        let mut rows = pivot_rows(
            ta.origin.sub(a.world.origin),
            tb.origin.sub(b.world.origin),
            tb.origin.sub(ta.origin),
            k,
            0.,
        );
        let [p, q, z] = columns(ta);
        let error = z.cross(columns(tb)[2]);
        rows.push(angular_row(0, p, k * error.dot(p)));
        rows.push(angular_row(1, q, k * error.dot(q)));
        let sign = self.sign();
        let angle = self.angle([a.world, b.world]);
        let m = &mut self.motor;
        let angle = adjust_angle(angle, m.lower, m.upper);
        m.current_position = angle;
        m.current_limit = if m.lower > m.upper {
            0
        } else if angle <= m.lower {
            1
        } else if angle >= m.upper {
            2
        } else {
            0
        };
        m.current_limit_error = match m.current_limit {
            1 => m.lower - angle,
            2 => m.upper - angle,
            _ => 0.,
        };
        if m.current_limit == 0 && !m.enabled {
            return rows;
        }
        let mut row = angular_row(2, z, 0.);
        if m.enabled && (m.current_limit == 0 || m.lower != m.upper) {
            row.positional_rhs = motor_factor(*m, m.target_velocity, k) * m.target_velocity * sign;
            row.lower_impulse = -m.max_motor_force;
            row.upper_impulse = m.max_motor_force;
        }
        if m.current_limit != 0 {
            let error = m.current_limit_error * sign;
            row.positional_rhs += k * error;
            let low = error > 0.;
            (row.lower_impulse, row.upper_impulse) = if m.lower == m.upper {
                (-f32::MAX, f32::MAX)
            } else if low {
                (0., f32::MAX)
            } else {
                (-f32::MAX, 0.)
            };
            let velocity = a.angular_velocity.dot(z) - b.angular_velocity.dot(z);
            if self.relaxation > 0. {
                let bounce = -self.relaxation * velocity;
                if low && velocity < 0. {
                    row.positional_rhs = row.positional_rhs.max(bounce);
                }
                if !low && velocity > 0. {
                    row.positional_rhs = row.positional_rhs.min(bounce);
                }
            }
            row.positional_rhs *= self.bias;
        }
        rows.push(row);
        rows
    }
}
