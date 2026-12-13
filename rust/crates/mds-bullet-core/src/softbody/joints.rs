//! Altered Rust translation of the soft body joint solver in btSoftBody.cpp. See mod.rs.
use super::{pose::determinant, rigid, ImpulseKind, SoftBody};
use crate::{
    body::RigidBody,
    math::{Basis, Transform, Vec3},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointBody {
    Cluster(usize, usize),
    Rigid(usize),
}
#[derive(Clone, Copy, Debug)]
pub enum JointType {
    Linear { position: Vec3 },
    Angular { axis: Vec3 },
}
#[derive(Clone, Copy, Debug)]
pub struct JointSettings {
    pub erp: f32,
    pub cfm: f32,
    pub split: f32,
}
impl Default for JointSettings {
    fn default() -> Self {
        Self {
            erp: 1.,
            cfm: 1.,
            split: 1.,
        }
    }
}

#[derive(Clone, Copy)]
struct State {
    frame: Transform,
    inverse_mass: f32,
    inertia: Basis,
    linear: Vec3,
    angular: Vec3,
}
impl State {
    fn velocity(self, r: Vec3) -> Vec3 {
        self.linear.add(self.angular.cross(r))
    }
}

impl JointBody {
    fn state(self, bodies: &[SoftBody], rigids: &[RigidBody]) -> State {
        match self {
            Self::Cluster(body, index) => {
                let c = &bodies[body].clusters[index];
                State {
                    frame: c.frame,
                    inverse_mass: c.inverse_mass,
                    inertia: c.world_inverse,
                    linear: c.linear_velocity,
                    angular: c.angular_velocity,
                }
            }
            Self::Rigid(i) => {
                let s = rigids[i].snapshot();
                State {
                    frame: s.interpolation_world,
                    inverse_mass: s.inverse_mass,
                    inertia: s.inverse_inertia_world,
                    linear: s.linear_velocity,
                    angular: s.angular_velocity,
                }
            }
        }
    }
    fn apply(
        self,
        bodies: &mut [SoftBody],
        rigids: &mut [RigidBody],
        kind: ImpulseKind,
        offset: Option<Vec3>,
        j: Vec3,
    ) {
        match self {
            Self::Cluster(body, index) => {
                let c = &mut bodies[body].clusters[index];
                if let Some(r) = offset {
                    c.impulse(kind, r, j);
                } else {
                    c.angular_impulse(kind, j);
                }
            }
            Self::Rigid(i) => {
                let body = &mut rigids[i];
                if let Some(r) = offset {
                    rigid::impulse(body, r, j);
                } else {
                    let s = body.snapshot();
                    let delta = s.inverse_inertia_world.apply(j);
                    let factor = body.angular_factor();
                    body.set_angular_velocity(
                        s.angular_velocity
                            .add(Vec3(std::array::from_fn(|i| delta.0[i] * factor.0[i]))),
                    );
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct ClusterJoint {
    endpoints: [JointBody; 2],
    references: [Vec3; 2],
    angular: bool,
    pub settings: JointSettings,
    /// Optional speed controller for angular joints.
    pub speed: Option<fn(f32) -> f32>,
}
struct Prepared<'a> {
    joint: &'a ClusterJoint,
    offsets: [Vec3; 2],
    matrix: Basis,
    drift: Vec3,
    split: Vec3,
}

impl ClusterJoint {
    pub fn new(
        bodies: &[SoftBody],
        rigids: &[RigidBody],
        endpoints: [JointBody; 2],
        kind: JointType,
    ) -> Self {
        assert!(matches!(endpoints[0], JointBody::Cluster(..)) && endpoints[0] != endpoints[1]);
        let references = endpoints.map(|id| {
            let inverse = id.state(bodies, rigids).frame.inverse();
            match kind {
                JointType::Linear { position } => inverse.apply(position),
                JointType::Angular { axis } => inverse.basis.apply(axis),
            }
        });
        Self {
            endpoints,
            references,
            angular: matches!(kind, JointType::Angular { .. }),
            settings: JointSettings::default(),
            speed: None,
        }
    }

    fn prepare(
        &self,
        bodies: &[SoftBody],
        rigids: &[RigidBody],
        iterations: usize,
    ) -> Prepared<'_> {
        let JointBody::Cluster(i, _) = self.endpoints[0] else {
            unreachable!()
        };
        let dt = bodies[i].dt;
        let states = self.endpoints.map(|id| id.state(bodies, rigids));
        let mut offsets = self.references;
        let mut drift;
        let terms = if self.angular {
            for (axis, state) in offsets.iter_mut().zip(states) {
                *axis = state.frame.basis.apply(*axis);
            }
            let [a, b] = offsets;
            let cross = b.cross(a);
            let dir = if cross.length() > f32::EPSILON {
                cross.normalize()
            } else {
                Vec3::ZERO
            };
            let angle = mds_crtmath::acosf(a.dot(b).clamp(-1., 1.)).min(std::f32::consts::PI / 16.);
            drift = dir.scale(angle).scale(self.settings.erp / dt);
            states.map(|s| s.inertia)
        } else {
            for (x, s) in offsets.iter_mut().zip(states) {
                *x = s.frame.apply(*x);
            }
            let mut delta = offsets[0].sub(offsets[1]);
            if delta.length2() > 16. {
                delta = delta.scale(4.).scale(1. / delta.length());
            }
            drift = delta.scale(self.settings.erp).scale(1. / dt);
            std::array::from_fn(|i| {
                let state = states[i];
                offsets[i] = offsets[i].sub(state.frame.origin);
                rigid::mass_matrix(state.inverse_mass, state.inertia, offsets[i])
            })
        };
        let mut sum = terms[0];
        for (row, rhs) in sum.0.iter_mut().zip(terms[1].0) {
            *row = Vec3(*row).add(Vec3(rhs)).0;
        }
        let matrix = if determinant(sum) != 0. {
            sum.inverse()
        } else {
            Basis([[0.; 3]; 3])
        };
        let mut split = Vec3::ZERO;
        if self.settings.split > 0. {
            split = matrix.apply(drift.scale(self.settings.split));
            drift = drift.scale(1. - self.settings.split);
        }
        Prepared {
            joint: self,
            offsets,
            matrix,
            drift: drift.scale(1. / iterations as f32),
            split,
        }
    }

    /// Prepare all joints before iteration, then distribute split drift.
    pub fn solve(joints: &[Self], bodies: &mut [SoftBody], rigids: &mut [RigidBody]) {
        let iterations = bodies
            .iter()
            .map(|b| b.config.cluster_iterations)
            .max()
            .unwrap_or(0);
        if iterations == 0 {
            return;
        }
        let prepared: Vec<_> = joints
            .iter()
            .map(|j| j.prepare(bodies, rigids, iterations))
            .collect();
        for _ in 0..iterations {
            for p in &prepared {
                let [a, b] = p.joint.endpoints.map(|id| id.state(bodies, rigids));
                let [x, y] = p.offsets;
                let relative = if p.joint.angular {
                    let v = a.angular.sub(b.angular);
                    let speed = v.dot(x);
                    v.sub(x.scale(p.joint.speed.map_or(speed, |control| control(speed))))
                } else {
                    a.velocity(x).sub(b.velocity(y))
                };
                let j = p
                    .matrix
                    .apply(p.drift.add(relative.scale(p.joint.settings.cfm)));
                p.apply(bodies, rigids, ImpulseKind::Velocity, j);
            }
        }
        for p in prepared {
            if p.joint.settings.split > 0. {
                p.apply(bodies, rigids, ImpulseKind::Drift, p.split);
            }
        }
    }
}
impl Prepared<'_> {
    fn apply(&self, bodies: &mut [SoftBody], rigids: &mut [RigidBody], kind: ImpulseKind, j: Vec3) {
        for (i, id) in self.joint.endpoints.into_iter().enumerate() {
            let r = (!self.joint.angular).then_some(self.offsets[i]);
            id.apply(bodies, rigids, kind, r, if i == 0 { j.negate() } else { j });
        }
    }
}
