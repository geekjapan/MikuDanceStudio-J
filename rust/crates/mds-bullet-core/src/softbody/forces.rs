//! Altered Rust translation of btSoftBody.cpp and btSoftBodyInternals.h. See mod.rs.
use super::{Node, SoftBody};
use crate::math::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub enum AeroModel {
    #[default]
    Point,
    VertexTwoSided,
    VertexOneSided,
    FaceTwoSided,
    FaceOneSided,
}

#[derive(Clone, Copy, Debug)]
pub struct Forces {
    pub model: AeroModel,
    pub lift: f32,
    pub drag: f32,
    pub pressure: f32,
    pub volume_conservation: f32,
    pub air_density: f32,
    pub water_density: f32,
    pub water_normal: Vec3,
    pub water_offset: f32,
}
impl Default for Forces {
    fn default() -> Self {
        Self {
            model: AeroModel::Point,
            lift: 0.,
            drag: 0.,
            pressure: 0.,
            volume_conservation: 0.,
            air_density: 1.2,
            water_density: 0.,
            water_normal: Vec3::ZERO,
            water_offset: 0.,
        }
    }
}
impl Forces {
    fn density(&self, x: Vec3) -> f32 {
        if self.water_density > 0. && x.dot(self.water_normal) + self.water_offset < 0. {
            self.water_density
        } else {
            self.air_density
        }
    }
    fn per_face(&self) -> bool {
        matches!(
            self.model,
            AeroModel::FaceTwoSided | AeroModel::FaceOneSided
        )
    }
    fn aerodynamic_force(&self, x: Vec3, v: Vec3, mut n: Vec3, area: f32) -> Option<Vec3> {
        let speed2 = v.length2();
        if speed2 <= f32::EPSILON {
            return None;
        }
        match self.model {
            AeroModel::Point => n = v.normalize(),
            AeroModel::FaceTwoSided | AeroModel::VertexTwoSided if n.dot(v) < 0. => n = n.negate(),
            _ => {}
        }
        let speed = v.dot(n);
        if speed <= 0. {
            return None;
        }
        let mut k = area * speed * speed2;
        if !self.per_face() {
            k *= 0.5;
        }
        k *= self.density(x);
        let force = n
            .scale(-k * self.lift)
            .add(v.normalize().scale(-k * self.drag));
        Some(if self.per_face() {
            force.scale(1. / 3.)
        } else {
            force
        })
    }
}

impl Node {
    fn apply_clamped_force(&mut self, force: Vec3, dt: f32) {
        let k = dt * self.inverse_mass;
        if force.scale(k).length2() > self.velocity.length2() {
            let axis = force.normalize();
            self.force = self
                .force
                .sub(axis.scale(self.velocity.dot(axis)).scale(1. / k));
        } else {
            self.force = self.force.add(force);
        }
    }
}

impl SoftBody {
    pub fn capture_volume(&mut self) {
        self.rest_volume = self.volume();
        self.update_constants();
    }
    pub(super) fn apply_forces(&mut self) {
        let cfg = self.config.forces;
        let aero = cfg.lift > 0. || cfg.drag > 0.;
        let volumetric = cfg.pressure != 0. || cfg.volume_conservation > 0.;
        if !aero && !volumetric {
            return;
        }
        let volume = if volumetric { self.volume() } else { 0. };
        let pressure = if volume != 0. {
            1. / volume.abs() * cfg.pressure
        } else {
            0.
        };
        let correction = (self.rest_volume - volume) * cfg.volume_conservation;
        for n in &mut self.nodes {
            if n.inverse_mass <= 0. {
                continue;
            }
            if aero && !cfg.per_face() {
                if let Some(force) = cfg.aerodynamic_force(n.position, n.velocity, n.normal, n.area)
                {
                    n.apply_clamped_force(force, self.dt);
                }
            }
            if cfg.pressure != 0. {
                n.force = n.force.add(n.normal.scale(n.area * pressure));
            }
            if cfg.volume_conservation > 0. {
                n.force = n.force.add(n.normal.scale(n.area * correction));
            }
        }
        if aero && cfg.per_face() {
            for f in &self.faces {
                let [a, b, c] = f.nodes.map(|i| &self.nodes[i]);
                let x = a.position.add(b.position).add(c.position).scale(1. / 3.);
                let v = a.velocity.add(b.velocity).add(c.velocity).scale(1. / 3.);
                if let Some(force) = cfg.aerodynamic_force(x, v, f.normal, f.rest_area) {
                    for i in f.nodes {
                        self.nodes[i].apply_clamped_force(force, self.dt);
                    }
                }
            }
        }
    }
}
