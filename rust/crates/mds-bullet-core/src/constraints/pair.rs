//! Altered Rust translation of btSolve2LinearConstraint and btContactConstraint.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.
use crate::{
    body::BodySnapshot, contact::ContactPoint, contact_solver::ContactManifold, math::Vec3,
    solver::product,
};

/// btContactConstraint owns a manifold copy. It emits no joint rows in 2.75.
/// Use its manifold view in the contact pass of GroupSolver.
#[derive(Clone, Debug)]
pub struct ContactConstraint {
    pub bodies: [usize; 2],
    pub points: Vec<ContactPoint>,
    pub processing_threshold: f32,
}
impl ContactConstraint {
    pub fn from_manifold(source: &ContactManifold<'_>) -> Self {
        Self {
            bodies: source.bodies,
            points: source.points.to_vec(),
            processing_threshold: source.processing_threshold,
        }
    }
    pub fn manifold(&mut self) -> ContactManifold<'_> {
        ContactManifold {
            bodies: self.bodies,
            points: &mut self.points,
            processing_threshold: self.processing_threshold,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct LinearContact {
    pub relative: [Vec3; 2],
    pub depth: f32,
    pub normal: Vec3,
}
struct Jacobian {
    angular: [Vec3; 2],
    weighted: [Vec3; 2],
    diagonal: f32,
}
impl LinearContact {
    fn jacobian(self, [a, b]: [BodySnapshot; 2]) -> Jacobian {
        let [ra, rb] = self.relative;
        let ja = a.world.basis.transpose().apply(ra.cross(self.normal));
        let jb = b
            .world
            .basis
            .transpose()
            .apply(rb.cross(self.normal.negate()));
        let ia = product(a.inverse_inertia_local, ja);
        let ib = product(b.inverse_inertia_local, jb);
        Jacobian {
            angular: [ja, jb],
            weighted: [ia, ib],
            diagonal: a.inverse_mass + ia.dot(ja) + b.inverse_mass + ib.dot(jb),
        }
    }
}

fn velocity(body: BodySnapshot, relative: Vec3) -> Vec3 {
    body.linear_velocity
        .add(body.angular_velocity.cross(relative))
}
pub fn resolve_single_bilateral(bodies: [BodySnapshot; 2], points: [Vec3; 2], normal: Vec3) -> f32 {
    if normal.length2() > 1.1 {
        return 0.;
    }
    let [a, b] = bodies;
    let relative = [points[0].sub(a.world.origin), points[1].sub(b.world.origin)];
    let jac = LinearContact {
        relative,
        normal,
        depth: 0.,
    }
    .jacobian(bodies);
    let v = velocity(a, relative[0]).sub(velocity(b, relative[1]));
    -0.2 * normal.dot(v) * (1. / jac.diagonal)
}

#[derive(Clone, Copy, Debug)]
pub struct Solve2LinearConstraint {
    pub tau: f32,
    pub damping: f32,
}
impl Solve2LinearConstraint {
    pub fn unilateral(self, bodies: [BodySnapshot; 2], contacts: [LinearContact; 2]) -> [f32; 2] {
        self.resolve(bodies, contacts, false)
    }
    pub fn bilateral(self, bodies: [BodySnapshot; 2], contacts: [LinearContact; 2]) -> [f32; 2] {
        self.resolve(bodies, contacts, true)
    }
    fn resolve(
        self,
        bodies: [BodySnapshot; 2],
        contacts: [LinearContact; 2],
        bilateral: bool,
    ) -> [f32; 2] {
        if (contacts[0].normal.length() - 1.).abs() >= f32::EPSILON {
            return [0.; 2];
        }
        let [a, b] = bodies;
        let [u, v] = contacts.map(|c| c.jacobian(bodies));
        let mass = if bilateral {
            1.
        } else {
            1. / (a.inverse_mass + b.inverse_mass)
        };
        let [x, y] = contacts.map(|c| {
            // The old solver samples both velocities using the first arm.
            let arm = c.relative[0];
            let speed = c.normal.dot(velocity(a, arm).sub(velocity(b, arm)));
            c.depth * self.tau * mass - speed * self.damping
        });
        let linear = product(contacts[0].normal, contacts[1].normal);
        let [r, s, t] = product(u.weighted[0], v.angular[0])
            .add(product(u.weighted[1], v.angular[1]))
            .add(linear.scale(a.inverse_mass))
            .add(linear.scale(b.inverse_mass))
            .0;
        let off = r + s + t;
        let inv = 1. / (u.diagonal * v.diagonal - off * off);
        let first = x * u.diagonal * inv + y * (-off) * inv;
        let second = y * v.diagonal * inv + x * (-off) * inv;
        if !bilateral || (first > 0. && second > 0.) {
            return [first, second];
        }
        if first <= 0. && y / v.diagonal > 0. {
            return [0., y / v.diagonal];
        }
        [(x / u.diagonal).max(0.), 0.]
    }
}
