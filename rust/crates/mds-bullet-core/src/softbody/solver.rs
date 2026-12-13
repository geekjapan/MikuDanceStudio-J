//! Altered Rust translation of btSoftBody.cpp. See mod.rs for the zlib notice.
use super::{Forces, SoftBody};
use crate::math::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solver {
    Positions,
    Velocities,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub solver: Solver,
    pub forces: Forces,
    pub margin: f32,
    pub rigid_mode: super::RigidMode,
    pub soft_mode: super::SoftMode,
    pub self_collision: bool,
    pub dynamic_friction: f32,
    pub rigid_hardness: f32,
    pub soft_hardness: f32,
    pub cluster_soft_hardness: f32,
    pub cluster_rigid_hardness: f32,
    pub cluster_kinetic_hardness: f32,
    pub cluster_soft_split: f32,
    pub cluster_rigid_split: f32,
    pub cluster_kinetic_split: f32,
    pub kinetic_hardness: f32,
    pub anchor_hardness: f32,
    pub pose_matching: f32,
    pub max_volume: f32,
    pub damping: f32,
    pub velocity_correction: f32,
    pub time_scale: f32,
    pub position_iterations: usize,
    pub velocity_iterations: usize,
    pub drift_iterations: usize,
    pub cluster_iterations: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            solver: Solver::Positions,
            forces: Forces::default(),
            margin: 0.25,
            rigid_mode: super::RigidMode::Sdf,
            soft_mode: super::SoftMode::Off,
            self_collision: false,
            dynamic_friction: 0.2,
            rigid_hardness: 1.,
            soft_hardness: 1.,
            cluster_soft_hardness: 0.5,
            cluster_rigid_hardness: 0.1,
            cluster_kinetic_hardness: 1.,
            cluster_soft_split: 0.5,
            cluster_rigid_split: 0.5,
            cluster_kinetic_split: 0.5,
            kinetic_hardness: 0.1,
            anchor_hardness: 0.7,
            pose_matching: 0.,
            max_volume: 1.,
            damping: 0.,
            velocity_correction: 1.,
            time_scale: 1.,
            position_iterations: 1,
            velocity_iterations: 0,
            drift_iterations: 0,
            cluster_iterations: 4,
        }
    }
}

impl SoftBody {
    pub fn predict_motion(&mut self, dt: f32, gravity: Vec3) {
        if self.stale {
            self.update_constants();
        }
        self.dt = dt * self.config.time_scale;
        assert!(self.dt > 0.);
        for n in &mut self.nodes {
            n.add_velocity(gravity.scale(self.dt));
        }
        self.apply_forces();
        for n in &mut self.nodes {
            n.previous = n.position;
            n.velocity = n.velocity.add(n.force.scale(n.inverse_mass).scale(self.dt));
            n.position = n.position.add(n.velocity.scale(self.dt));
            n.force = Vec3::ZERO;
        }
        self.update_clusters();
        self.update_pose();
        self.contacts.clear();
    }
    fn solve_positions(&mut self, iterations: usize) {
        for _ in 0..iterations {
            for l in &self.links {
                let [a, b] = l.nodes;
                let delta = self.nodes[b].position.sub(self.nodes[a].position);
                let len = delta.length2();
                let denom = l.mass_factor * (l.rest_length_squared + len);
                if denom > 0. {
                    let k = (l.rest_length_squared - len) / denom;
                    self.nodes[a].position = self.nodes[a]
                        .position
                        .sub(delta.scale(k * self.nodes[a].inverse_mass));
                    self.nodes[b].position = self.nodes[b]
                        .position
                        .add(delta.scale(k * self.nodes[b].inverse_mass));
                }
            }
        }
    }
    fn solve_velocities(&mut self, iterations: usize) {
        for l in &mut self.links {
            let [a, b] = l.nodes;
            l.axis = self.nodes[b].previous.sub(self.nodes[a].previous);
            let denom = l.axis.length2() * l.mass_factor;
            l.velocity_factor = if denom > 0. { 1. / denom } else { 0. };
        }
        for _ in 0..iterations {
            for l in &self.links {
                let [a, b] = l.nodes;
                let j = -l
                    .axis
                    .dot(self.nodes[a].velocity.sub(self.nodes[b].velocity))
                    * l.velocity_factor;
                self.nodes[a].velocity = self.nodes[a]
                    .velocity
                    .add(l.axis.scale(j * self.nodes[a].inverse_mass));
                self.nodes[b].velocity = self.nodes[b]
                    .velocity
                    .sub(l.axis.scale(j * self.nodes[b].inverse_mass));
            }
        }
    }
    pub fn static_solve(&mut self, iterations: usize) {
        if self.config.solver == Solver::Positions {
            self.solve_positions(iterations);
        }
    }
    pub fn solve_constraints(&mut self) {
        self.solve_with_rigids(&mut []);
    }
    /// Supply the same body indices as append_anchor and collide_rigid.
    pub fn solve_with_rigids(&mut self, rigids: &mut [crate::body::RigidBody]) {
        self.solve_contacts(rigids, |_| {});
    }
    pub(super) fn solve_contacts(
        &mut self,
        rigids: &mut [crate::body::RigidBody],
        mut soft: impl FnMut(&mut Self),
    ) {
        self.prepare_anchors(rigids);
        self.apply_clusters(super::ImpulseKind::Velocity);
        let cfg = self.config;
        let inv_dt = 1. / self.dt;
        if cfg.velocity_iterations > 0 {
            if cfg.solver == Solver::Velocities {
                self.solve_velocities(cfg.velocity_iterations);
            }
            for n in &mut self.nodes {
                n.position = n.previous.add(n.velocity.scale(self.dt));
            }
        }
        if cfg.position_iterations > 0 {
            for _ in 0..cfg.position_iterations {
                self.solve_rigid_constraints(rigids);
                soft(self);
                self.static_solve(1);
            }
            let k = inv_dt * (1. - cfg.damping);
            for n in &mut self.nodes {
                n.velocity = n.position.sub(n.previous).scale(k);
                n.force = Vec3::ZERO;
            }
        }
        if cfg.drift_iterations > 0 {
            for n in &mut self.nodes {
                n.previous = n.position;
            }
            if cfg.solver == Solver::Velocities {
                self.solve_positions(cfg.drift_iterations);
            }
            let k = cfg.velocity_correction * inv_dt;
            for n in &mut self.nodes {
                n.velocity = n.velocity.add(n.position.sub(n.previous).scale(k));
            }
        }
        self.damp_clusters();
        self.apply_clusters(super::ImpulseKind::Drift);
    }
    pub fn step(&mut self, dt: f32, gravity: Vec3) {
        self.predict_motion(dt, gravity);
        self.solve_constraints();
        self.update_normals();
    }
}
