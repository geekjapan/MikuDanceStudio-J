//! Altered Rust translation of btSoftBody.cpp cluster dynamics. See mod.rs.
use super::{
    pose::{accumulate_outer, determinant, polar_rotation},
    Node, SoftBody,
};
use crate::math::{Basis, Transform, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpulseKind {
    Velocity,
    Drift,
}

#[derive(Clone, Copy, Debug)]
struct Accumulator {
    linear: Vec3,
    angular: Vec3,
    count: usize,
}
impl Accumulator {
    const EMPTY: Self = Self {
        linear: Vec3::ZERO,
        angular: Vec3::ZERO,
        count: 0,
    };
}

#[derive(Clone, Debug)]
pub struct Cluster {
    indices: Vec<usize>,
    masses: Vec<f32>,
    offsets: Vec<Vec3>,
    local_inverse: Basis,
    impulses: [Accumulator; 2],
    pub collide: bool,
    pub contains_anchor: bool,
    pub inverse_mass: f32,
    pub frame: Transform,
    pub world_inverse: Basis,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub matching: f32,
    pub node_damping: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
}

fn center(nodes: &[Node], indices: &[usize], masses: &[f32], inv: f32) -> Vec3 {
    indices
        .iter()
        .zip(masses)
        .fold(Vec3::ZERO, |sum, (&i, &m)| {
            sum.add(nodes[i].position.scale(m))
        })
        .scale(inv)
}

impl Cluster {
    fn new(nodes: &[Node], indices: Vec<usize>, collide: bool) -> Self {
        let contains_anchor = indices.iter().any(|&i| nodes[i].inverse_mass == 0.);
        let masses: Vec<_> = indices
            .iter()
            .map(|&i| {
                if nodes[i].inverse_mass == 0. {
                    1e18
                } else {
                    nodes[i].mass()
                }
            })
            .collect();
        let inverse_mass = 1. / masses.iter().sum::<f32>();
        let origin = center(nodes, &indices, &masses, inverse_mass);
        let offsets: Vec<_> = indices
            .iter()
            .map(|&i| nodes[i].position.sub(origin))
            .collect();
        let mut inertia = [[0.; 3]; 3];
        for (&v, &m) in offsets.iter().zip(&masses) {
            let [x, y, z] = v.0;
            inertia[0][0] += m * (y * y + z * z);
            inertia[1][1] += m * (x * x + z * z);
            inertia[2][2] += m * (x * x + y * y);
            inertia[0][1] -= m * x * y;
            inertia[0][2] -= m * x * z;
            inertia[1][2] -= m * y * z;
        }
        inertia[1][0] = inertia[0][1];
        inertia[2][0] = inertia[0][2];
        inertia[2][1] = inertia[1][2];
        let inertia = Basis(inertia);
        let local_inverse = if determinant(inertia) != 0. {
            inertia.inverse()
        } else {
            Basis([[0.; 3]; 3])
        };
        Self {
            indices,
            masses,
            offsets,
            local_inverse,
            collide,
            contains_anchor,
            inverse_mass,
            frame: Transform {
                origin,
                ..Transform::IDENTITY
            },
            world_inverse: local_inverse,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            impulses: [Accumulator::EMPTY; 2],
            matching: 0.,
            node_damping: 0.,
            linear_damping: 0.,
            angular_damping: 0.,
        }
    }
    pub fn indices(&self) -> &[usize] {
        &self.indices
    }
    pub fn connected(&self, other: &Self) -> bool {
        self.indices.iter().any(|i| other.indices.contains(i))
    }
    pub fn velocity(&self, relative: Vec3) -> Vec3 {
        self.linear_velocity
            .add(self.angular_velocity.cross(relative))
    }
    pub fn impulse(&mut self, kind: ImpulseKind, relative: Vec3, impulse: Vec3) {
        self.accumulate(
            kind,
            impulse.scale(self.inverse_mass),
            self.world_inverse.apply(relative.cross(impulse)),
        );
    }
    pub fn angular_impulse(&mut self, kind: ImpulseKind, impulse: Vec3) {
        self.accumulate(kind, Vec3::ZERO, self.world_inverse.apply(impulse));
    }
    fn accumulate(&mut self, kind: ImpulseKind, linear: Vec3, angular: Vec3) {
        let sum = &mut self.impulses[kind as usize];
        sum.linear = sum.linear.add(linear);
        sum.angular = sum.angular.add(angular);
        sum.count += 1;
        if kind == ImpulseKind::Velocity {
            self.linear_velocity = self.linear_velocity.add(linear);
            self.angular_velocity = self.angular_velocity.add(angular);
        }
    }
    fn update(&mut self, nodes: &mut [Node]) {
        let origin = center(nodes, &self.indices, &self.masses, self.inverse_mass);
        let eps = 0.0001f32;
        let mut cross = Basis([[eps, 0., 0.], [0., 2. * eps, 0.], [0., 0., 3. * eps]]);
        let mut linear = Vec3::ZERO;
        let mut angular = Vec3::ZERO;
        for ((&i, &m), &offset) in self.indices.iter().zip(&self.masses).zip(&self.offsets) {
            let r = nodes[i].position.sub(origin);
            accumulate_outer(&mut cross, r, offset);
            let momentum = nodes[i].velocity.scale(m);
            linear = linear.add(momentum);
            angular = angular.add(r.cross(momentum));
        }
        let basis = polar_rotation(cross);
        self.frame = Transform { basis, origin };
        self.world_inverse = basis
            .multiply(self.local_inverse)
            .multiply(basis.transpose());
        self.linear_velocity = linear
            .scale(self.inverse_mass)
            .scale(1. - self.linear_damping);
        self.angular_velocity = self
            .world_inverse
            .apply(angular)
            .scale(1. - self.angular_damping);
        self.impulses = [Accumulator::EMPTY; 2];
        if self.matching > 0. {
            for (&i, &offset) in self.indices.iter().zip(&self.offsets) {
                let x = &mut nodes[i].position;
                *x = x.add(self.frame.apply(offset).sub(*x).scale(self.matching));
            }
        }
    }
}

impl SoftBody {
    pub fn clusters(&self) -> &[Cluster] {
        &self.clusters
    }
    pub fn cluster_mut(&mut self, index: usize) -> &mut Cluster {
        &mut self.clusters[index]
    }
    pub fn release_clusters(&mut self) {
        self.clusters.clear();
    }
    pub fn release_cluster(&mut self, index: usize) {
        self.clusters.swap_remove(index);
    }
    /// A count of zero selects one cluster per tetrahedron or triangle.
    pub fn generate_clusters(&mut self, count: usize, max_iterations: usize) -> usize {
        let k = count.min(self.nodes.len());
        let mut groups = if k == 0 {
            if self.tetras.is_empty() {
                self.faces.iter().map(|f| f.nodes.to_vec()).collect()
            } else {
                self.tetras.iter().map(|t| t.nodes.to_vec()).collect()
            }
        } else {
            self.partition(k, max_iterations)
        };
        if k > 1 {
            groups.push((0..self.nodes.len()).collect());
            groups.swap(0, k);
        }
        let mut i = 0;
        while i < groups.len() {
            if groups[i].is_empty() {
                groups.swap_remove(i);
            } else {
                i += 1;
            }
        }
        self.clusters = groups
            .into_iter()
            .enumerate()
            .map(|(i, ids)| Cluster::new(&self.nodes, ids, k <= 1 || i != 0))
            .collect();
        self.update_clusters();
        self.clusters.len()
    }
    fn partition(&self, k: usize, max_iterations: usize) -> Vec<Vec<usize>> {
        let mut groups = vec![vec![]; k];
        let mut sum = Vec3::ZERO;
        for (i, n) in self.nodes.iter().enumerate() {
            sum = sum.add(n.position);
            groups[(i * 29873) % k].push(i);
        }
        let mut centers = vec![sum.scale(1. / self.nodes.len() as f32); k];
        let mut owners = vec![0; self.nodes.len()];
        for iteration in 0..max_iterations.max(1) {
            let factor = 2. - (iteration as f32 / 16.).min(1.);
            let mut changed = false;
            for (center, group) in centers.iter_mut().zip(&mut groups) {
                if group.is_empty() {
                    continue;
                }
                let sum = group
                    .iter()
                    .fold(Vec3::ZERO, |acc, &i| acc.add(self.nodes[i].position));
                let mean = sum.scale(1. / group.len() as f32);
                let next = center.add(mean.sub(*center).scale(factor));
                changed |= next.sub(*center).length2() > f32::EPSILON;
                *center = next;
                group.clear();
            }
            for (i, n) in self.nodes.iter().enumerate() {
                let mut best = 0;
                let mut distance = f32::INFINITY;
                for (j, &c) in centers.iter().enumerate() {
                    let [x, y, z] = c.sub(n.position).0;
                    let d = x.abs() + y.abs() + z.abs();
                    if d < distance {
                        distance = d;
                        best = j;
                    }
                }
                owners[i] = best;
                groups[best].push(i);
            }
            if !changed {
                break;
            }
        }
        // Add shared boundary nodes in face order, preserving the initial ownership.
        for face in &self.faces {
            for j in 0..3 {
                let owner = owners[face.nodes[j]];
                for offset in 1..=2 {
                    let i = face.nodes[(j + offset) % 3];
                    if owners[i] != owner && !groups[owner].contains(&i) {
                        groups[owner].push(i);
                    }
                }
            }
        }
        groups
    }
    pub(super) fn update_clusters(&mut self) {
        for c in &mut self.clusters {
            c.update(&mut self.nodes);
        }
    }
    pub(super) fn damp_clusters(&mut self) {
        for c in &self.clusters {
            if c.node_damping > 0. {
                for &i in &c.indices {
                    let n = &mut self.nodes[i];
                    let v = c.velocity(n.previous.sub(c.frame.origin));
                    if n.inverse_mass > 0. && v.length2() <= n.velocity.length2() {
                        n.velocity = n.velocity.add(v.sub(n.velocity).scale(c.node_damping));
                    }
                }
            }
        }
    }
    pub(super) fn apply_clusters(&mut self, kind: ImpulseKind) {
        if self
            .clusters
            .iter()
            .all(|c| c.impulses[kind as usize].count == 0)
        {
            return;
        }
        let mut changes = vec![(Vec3::ZERO, 0.); self.nodes.len()];
        for c in &self.clusters {
            let mut sum = c.impulses[kind as usize];
            if sum.count == 0 {
                continue;
            }
            if kind == ImpulseKind::Drift {
                sum.linear = sum.linear.scale(1. / sum.count as f32);
                sum.angular = sum.angular.scale(1. / sum.count as f32);
            }
            let v = sum.linear.scale(self.dt);
            let w = sum.angular.scale(self.dt);
            for (&i, &mass) in c.indices.iter().zip(&c.masses) {
                let displacement = v.add(w.cross(self.nodes[i].position.sub(c.frame.origin)));
                changes[i].0 = changes[i].0.add(displacement.scale(mass));
                changes[i].1 += mass;
            }
        }
        for (n, (delta, weight)) in self.nodes.iter_mut().zip(changes) {
            if weight > 0. {
                n.position = n.position.add(delta.scale(1. / weight));
            }
        }
    }
}
