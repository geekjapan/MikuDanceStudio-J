//! Altered Rust translation of btSoftBody.cpp and btSoftBodyInternals.h. See mod.rs.
use super::SoftBody;
use crate::{body::RigidBody, math::Vec3};

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub face: usize,
    pub fraction: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct VertexFacePair {
    pub vertex_body: usize,
    pub vertex: usize,
    pub face_body: usize,
    pub face: usize,
}

fn crosses([a, b, c]: [Vec3; 3], p: Vec3) -> [Vec3; 3] {
    let (a, b, c) = (a.sub(p), b.sub(p), c.sub(p));
    [a.cross(b), b.cross(c), c.cross(a)]
}

fn project([a, b, c]: [Vec3; 3]) -> Option<(Vec3, f32)> {
    let q = b.sub(a).cross(c.sub(a));
    if q.length2() <= f32::EPSILON {
        return None;
    }
    let n = q.normalize();
    let k = a.dot(n);
    let p = n.scale(k);
    if crosses([a, b, c], p).iter().all(|v| v.dot(q) > 0.) {
        return Some((p, k * k));
    }
    let mut best = None;
    let mut distance = f32::INFINITY;
    for [x, y] in [[a, b], [b, c], [c, a]] {
        let d = y.sub(x);
        let len = d.length2();
        if len > f32::EPSILON {
            let t = (-x.dot(d) / len).clamp(0., 1.);
            let p = x.add(d.scale(t));
            if p.length2() < distance {
                distance = p.length2();
                best = Some((p, distance));
            }
        }
    }
    best
}

struct Contact {
    vertex: usize,
    face_body: usize,
    nodes: [usize; 3],
    weights: [f32; 3],
    normal: Vec3,
    margin: f32,
    friction: f32,
    correction: [f32; 2],
}
impl Contact {
    fn detect(pair: VertexFacePair, bodies: &[SoftBody]) -> Option<Self> {
        if pair.vertex_body == pair.face_body {
            return None;
        }
        let a = &bodies[pair.vertex_body];
        let b = &bodies[pair.face_body];
        let n = &a.nodes[pair.vertex];
        let nodes = b.faces[pair.face].nodes;
        let positions = nodes.map(|i| b.nodes[i].position);
        let (p, distance) = project(positions.map(|x| x.sub(n.position)))?;
        let margin = a.config.margin + b.config.margin + n.position.sub(n.previous).length() * 2.;
        if distance <= 0. || distance >= margin * margin {
            return None;
        }
        let [ab, bc, ca] = crosses(positions, p.add(n.position)).map(Vec3::length);
        let inv = 1. / (ab + bc + ca);
        let weights = [bc * inv, ca * inv, ab * inv];
        let masses = nodes.map(|i| b.nodes[i].inverse_mass);
        let ma = n.inverse_mass;
        let mb = if masses.contains(&0.) {
            0.
        } else {
            masses[0] * weights[0] + masses[1] * weights[1] + masses[2] * weights[2]
        };
        let total = ma + mb;
        if total <= 0. {
            return None;
        }
        Some(Self {
            vertex: pair.vertex,
            face_body: pair.face_body,
            nodes,
            weights,
            normal: p.scale(1. / -distance.sqrt()),
            margin,
            friction: a.config.dynamic_friction.max(b.config.dynamic_friction),
            correction: [
                ma / total * a.config.soft_hardness,
                mb / total * b.config.soft_hardness,
            ],
        })
    }
    fn solve(&self, a: &mut SoftBody, b: &mut SoftBody) {
        let n = &mut a.nodes[self.vertex];
        let [u, v, w] = self.weights;
        let eval = |[x, y, z]: [Vec3; 3]| x.scale(u).add(y.scale(v)).add(z.scale(w));
        let p = eval(self.nodes.map(|i| b.nodes[i].position));
        let q = eval(self.nodes.map(|i| b.nodes[i].previous));
        let relative = n.position.sub(n.previous).sub(p.sub(q));
        let speed = relative.dot(self.normal);
        let mut delta = Vec3::ZERO;
        if speed < 0. {
            let depth = self.margin - (self.normal.dot(n.position) - self.normal.dot(p));
            delta = self.normal.scale(depth);
        }
        delta = delta.sub(relative.sub(self.normal.scale(speed)).scale(self.friction));
        n.position = n.position.add(delta.scale(self.correction[0]));
        for (i, w) in self.nodes.into_iter().zip(self.weights) {
            let x = &mut b.nodes[i].position;
            *x = x.sub(delta.scale(self.correction[1] * w));
        }
    }
}
impl SoftBody {
    /// Process a complete step's vertex/face candidates after all bodies have
    /// predicted motion. Supply both directions in collision traversal order.
    pub fn solve_all(
        bodies: &mut [Self],
        rigids: &mut [RigidBody],
        pairs: impl IntoIterator<Item = VertexFacePair>,
    ) {
        let mut contacts: Vec<Vec<Contact>> = (0..bodies.len()).map(|_| Vec::new()).collect();
        for pair in pairs {
            if let Some(c) = Contact::detect(pair, bodies) {
                contacts[pair.vertex_body].push(c);
            }
        }
        for (i, group) in contacts.iter().enumerate() {
            let (before, rest) = bodies.split_at_mut(i);
            let (body, after) = rest.split_first_mut().unwrap();
            body.solve_contacts(rigids, |a| {
                for c in group {
                    let b = if c.face_body < i {
                        &mut before[c.face_body]
                    } else {
                        &mut after[c.face_body - i - 1]
                    };
                    c.solve(a, b);
                }
            });
        }
    }
    /// Return the closest triangle strictly inside the segment.
    pub fn ray_test(&self, from: Vec3, to: Vec3) -> Option<RayHit> {
        let mut result = None;
        let mut bound = 1.;
        let direction = to.sub(from);
        let eps = f32::EPSILON * 10.;
        for (face, f) in self.faces.iter().enumerate() {
            let [a, b, c] = f.nodes.map(|i| self.nodes[i].position);
            let n = b.sub(a).cross(c.sub(a));
            let denominator = direction.dot(n);
            if denominator.abs() < f32::EPSILON {
                continue;
            }
            let fraction = -(from.dot(n) - a.dot(n)) / denominator;
            if fraction > eps && fraction < bound {
                let point = from.add(direction.scale(fraction));
                if crosses([a, b, c], point).iter().all(|v| v.dot(n) > -eps) {
                    result = Some(RayHit { face, fraction });
                    bound = fraction;
                }
            }
        }
        result
    }
}
