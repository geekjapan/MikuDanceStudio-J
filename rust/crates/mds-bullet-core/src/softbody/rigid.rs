//! Altered Rust translation of btSoftBody.cpp and btSoftBodyInternals.h. See mod.rs.
use super::{pose::determinant, SoftBody, SparseSdf};
use crate::{
    body::RigidBody,
    math::{Basis, Vec3},
    shape::Shape,
};

#[derive(Clone, Debug)]
pub(super) struct Anchor {
    pub(super) node: usize,
    pub(super) body: usize,
    pub(super) local: Vec3,
    disable_collision: bool,
    offset: Vec3,
    matrix: Basis,
}
#[derive(Clone, Debug)]
pub(super) struct Contact {
    pub(super) node: usize,
    pub(super) body: usize,
    offset: Vec3,
    matrix: Basis,
    pub(super) normal: Vec3,
    pub(super) plane: f32,
    friction: f32,
    hardness: f32,
}
fn diagonal(value: f32) -> Basis {
    Basis([[value, 0., 0.], [0., value, 0.], [0., 0., value]])
}
pub(super) fn mass_matrix(im: f32, inertia: Basis, r: Vec3) -> Basis {
    let [x, y, z] = r.0;
    let cross = Basis([[0., -z, y], [z, 0., -x], [-y, x, 0.]]);
    let product = cross.multiply(inertia).multiply(cross);
    let mut mass = diagonal(im);
    for (row, term) in mass.0.iter_mut().zip(product.0) {
        *row = Vec3(*row).sub(Vec3(term)).0;
    }
    mass
}
fn impulse_matrix(dt: f32, im: f32, rigid: &RigidBody, r: Vec3) -> Basis {
    let s = rigid.snapshot();
    let mut mass = mass_matrix(s.inverse_mass, s.inverse_inertia_world, r);
    for i in 0..3 {
        mass.0[i][i] += im;
    }
    if determinant(mass) == 0. {
        return diagonal(0.);
    }
    diagonal(1. / dt).multiply(mass.inverse())
}
pub(super) fn velocity(body: &RigidBody, r: Vec3) -> Vec3 {
    let s = body.snapshot();
    s.linear_velocity.add(s.angular_velocity.cross(r))
}
fn product(a: Vec3, b: Vec3) -> Vec3 {
    Vec3(std::array::from_fn(|i| a.0[i] * b.0[i]))
}
pub(super) fn impulse(body: &mut RigidBody, r: Vec3, impulse: Vec3) {
    let s = body.snapshot();
    if s.inverse_mass == 0. {
        return;
    }
    let impulse = product(impulse, body.linear_factor());
    body.set_linear_velocity(s.linear_velocity.add(impulse.scale(s.inverse_mass)));
    let angular = product(
        s.inverse_inertia_world.apply(r.cross(impulse)),
        body.angular_factor(),
    );
    body.set_angular_velocity(s.angular_velocity.add(angular));
}

impl SoftBody {
    /// Keep the rigid slice order stable while anchors refer to it.
    pub fn append_anchor(
        &mut self,
        node: usize,
        body: usize,
        rigids: &[RigidBody],
        disable_collision: bool,
    ) {
        let local = rigids[body]
            .snapshot()
            .interpolation_world
            .inverse()
            .apply(self.nodes[node].position);
        self.anchors.push(Anchor {
            node,
            body,
            local,
            disable_collision,
            offset: Vec3::ZERO,
            matrix: Basis::IDENTITY,
        });
    }
    pub(super) fn collision_disabled(&self, body: usize) -> bool {
        self.anchors
            .iter()
            .any(|a| a.body == body && a.disable_collision)
    }
    pub fn clear_anchors(&mut self) {
        self.anchors.clear();
    }
    pub fn rigid_contacts(&self) -> usize {
        self.contacts.len()
    }
    pub(super) fn prepare_anchors(&mut self, rigids: &[RigidBody]) {
        for a in &mut self.anchors {
            let body = &rigids[a.body];
            a.offset = body.snapshot().world.basis.apply(a.local);
            a.matrix = impulse_matrix(self.dt, self.nodes[a.node].inverse_mass, body, a.offset);
        }
    }
    /// Narrow phase after predict_motion. The caller supplies candidate nodes
    /// in traversal order and a stable, shape-specific cache key.
    pub fn collide_rigid(
        &mut self,
        body: usize,
        rigids: &[RigidBody],
        shape_id: u64,
        shape: Shape,
        cache: &mut SparseSdf,
        candidates: impl IntoIterator<Item = usize>,
    ) {
        self.collide_samples(body, rigids, candidates, |p, m| {
            cache.evaluate(p, shape_id, shape, m)
        });
    }

    pub(super) fn collide_samples(
        &mut self,
        body: usize,
        rigids: &[RigidBody],
        candidates: impl IntoIterator<Item = usize>,
        mut sample_at: impl FnMut(Vec3, f32) -> super::SdfSample,
    ) {
        if self.collision_disabled(body) {
            return;
        }
        let rigid = &rigids[body];
        let s = rigid.snapshot();
        let transform = s.interpolation_world;
        let extra = transform.origin.sub(s.world.origin).length();
        let friction = self.config.dynamic_friction * rigid.contact_body().friction;
        let hardness = if s.is_static || s.is_kinematic {
            self.config.kinetic_hardness
        } else {
            self.config.rigid_hardness
        };
        for node in candidates {
            let n = &self.nodes[node];
            if self.anchors.iter().any(|a| a.node == node) || n.inverse_mass + s.inverse_mass <= 0.
            {
                continue;
            }
            let margin = self.config.margin + if n.inverse_mass > 0. { extra } else { 0. };
            let sample = sample_at(transform.inverse_apply(n.position), margin);
            if sample.distance >= 0. {
                continue;
            }
            let normal = transform.basis.apply(sample.normal);
            let plane = -normal.dot(n.position.sub(normal.scale(sample.distance)));
            let offset = n.position.sub(transform.origin);
            let relative = n
                .position
                .sub(n.previous)
                .sub(velocity(rigid, offset).scale(self.dt));
            let speed = relative.dot(normal);
            let tangent = relative.sub(normal.scale(speed));
            let matrix = impulse_matrix(self.dt, n.inverse_mass, rigid, offset);
            self.contacts.push(Contact {
                node,
                body,
                offset,
                matrix,
                normal,
                plane,
                friction: if tangent.length2() < speed.abs() * friction {
                    0.
                } else {
                    1. - friction
                },
                hardness,
            });
        }
    }
    pub(super) fn solve_rigid_constraints(&mut self, rigids: &mut [RigidBody]) {
        for a in &self.anchors {
            let n = &mut self.nodes[a.node];
            let rigid = &mut rigids[a.body];
            let target = rigid.snapshot().interpolation_world.apply(a.local);
            let motion = velocity(rigid, a.offset).scale(self.dt);
            let error = target.sub(n.position).scale(self.config.anchor_hardness);
            let j = a
                .matrix
                .apply(motion.sub(n.position.sub(n.previous)).add(error));
            n.position = n.position.add(j.scale(self.dt * n.inverse_mass));
            impulse(rigid, a.offset, j.negate());
        }
        for c in &self.contacts {
            let n = &mut self.nodes[c.node];
            let rigid = &mut rigids[c.body];
            let relative = n
                .position
                .sub(n.previous)
                .sub(velocity(rigid, c.offset).scale(self.dt));
            let speed = relative.dot(c.normal);
            if speed <= f32::EPSILON {
                let depth = (n.position.dot(c.normal) + c.plane).min(self.config.margin);
                let tangent = relative.sub(c.normal.scale(speed));
                let j = c.matrix.apply(
                    relative
                        .sub(tangent.scale(c.friction))
                        .add(c.normal.scale(depth * c.hardness)),
                );
                n.position = n.position.sub(j.scale(n.inverse_mass * self.dt));
                impulse(rigid, c.offset, j);
            }
        }
    }
}
