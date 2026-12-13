//! Altered Rust translation of btSoftBody.cpp and btSoftBodyInternals.h. See mod.rs.
use super::{Node, SoftBody};
use crate::math::{Basis, Vec3};
#[derive(Clone, Debug)]
pub struct Pose {
    pub center: Vec3,
    pub rotation: Basis,
    pub stretch: Basis,
    weights: Vec<f32>,
    pub(super) offsets: Vec<Vec3>,
    inverse_covariance: Basis,
}
pub(super) fn determinant(b: Basis) -> f32 {
    let [x, y, z] = b.0.map(Vec3);
    x.dot(y.cross(z))
}
pub(super) fn scale(b: Basis, k: f32) -> Basis {
    Basis(b.0.map(|row| Vec3(row).scale(k).0))
}
pub(super) fn accumulate_outer(b: &mut Basis, left: Vec3, right: Vec3) {
    for (row, x) in b.0.iter_mut().zip(left.0) {
        *row = Vec3(*row).add(right.scale(x)).0;
    }
}
pub(super) fn polar_rotation(m: Basis) -> Basis {
    let diagonal = Vec3(std::array::from_fn(|i| m.0[i][i])).length();
    if diagonal == 0. {
        return Basis::IDENTITY;
    }
    let mut q = scale(m, 1. / diagonal);
    let mut det = determinant(q);
    if det.abs() < f32::EPSILON {
        return Basis::IDENTITY;
    }
    for _ in 0..16 {
        let inverse_transpose = q.inverse().transpose();
        for (row, rhs) in q.0.iter_mut().zip(inverse_transpose.0) {
            *row = Vec3(*row).add(Vec3(rhs)).scale(0.5).0;
        }
        let next = determinant(q);
        let diff = next - det;
        if diff * diff <= 0.0001 {
            break;
        }
        det = next;
    }
    let [x, y, _] = q.0.map(Vec3);
    let z = x.cross(y).normalize();
    let y = z.cross(x).normalize();
    let x = y.cross(z).normalize();
    Basis([x.0, y.0, z.0])
}
fn center(nodes: &[Node], weights: &[f32]) -> Vec3 {
    nodes
        .iter()
        .zip(weights)
        .fold(Vec3::ZERO, |sum, (node, &w)| {
            sum.add(node.position.scale(w))
        })
}
impl SoftBody {
    pub fn pose(&self) -> Option<&Pose> {
        self.pose.as_ref()
    }
    /// Capture the rest shape. Adding a node invalidates the saved frame.
    pub fn set_pose(&mut self, volume: bool, frame: bool) {
        self.rest_volume = if volume { self.volume() } else { 0. };
        self.update_constants();
        self.pose = None;
        let mass = self.total_mass();
        if !frame || mass <= 0. {
            return;
        }
        let fixed = mass * self.nodes.len() as f32 * 1000.;
        let mut total = mass;
        for n in &self.nodes {
            if n.inverse_mass <= 0. {
                total += fixed;
            }
        }
        let weights: Vec<_> = self
            .nodes
            .iter()
            .map(|n| {
                if n.inverse_mass > 0. {
                    1. / (n.inverse_mass * total)
                } else {
                    fixed / total
                }
            })
            .collect();
        let center = center(&self.nodes, &weights);
        let offsets: Vec<_> = self.nodes.iter().map(|n| n.position.sub(center)).collect();
        let mut covariance = Basis([[0.; 3]; 3]);
        for (&v, &w) in offsets.iter().zip(&weights) {
            accumulate_outer(&mut covariance, v.scale(w), v);
        }
        let inverse_covariance = if determinant(covariance) != 0. {
            covariance.inverse()
        } else {
            Basis::IDENTITY
        };
        self.pose = Some(Pose {
            center,
            weights,
            offsets,
            inverse_covariance,
            rotation: Basis::IDENTITY,
            stretch: Basis::IDENTITY,
        });
    }
    pub(super) fn update_pose(&mut self) {
        let Some(pose) = &mut self.pose else {
            return;
        };
        pose.center = center(&self.nodes, &pose.weights);
        let eps = f32::EPSILON;
        let mut cross = Basis([[eps, 0., 0.], [0., eps * 2., 0.], [0., 0., eps * 3.]]);
        for ((n, &w), &v) in self.nodes.iter().zip(&pose.weights).zip(&pose.offsets) {
            accumulate_outer(&mut cross, n.position.sub(pose.center).scale(w), v);
        }
        pose.rotation = polar_rotation(cross);
        pose.stretch = pose
            .inverse_covariance
            .multiply(pose.rotation.transpose())
            .multiply(cross);
        if self.config.max_volume > 1. {
            let k = (1. / determinant(pose.stretch)).clamp(1., self.config.max_volume);
            pose.stretch = scale(pose.stretch, k);
        }
        if self.config.pose_matching > 0. {
            for (n, &v) in self.nodes.iter_mut().zip(&pose.offsets) {
                if n.inverse_mass > 0. {
                    let target = pose.rotation.apply(v).add(pose.center);
                    n.position = n
                        .position
                        .add(target.sub(n.position).scale(self.config.pose_matching));
                }
            }
        }
    }
}
