//! Altered Rust translation of btSoftBody.cpp. See mod.rs for the zlib notice.
use super::Config;
use crate::math::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub position: Vec3,
    pub previous: Vec3,
    pub velocity: Vec3,
    pub force: Vec3,
    pub normal: Vec3,
    pub area: f32,
    pub inverse_mass: f32,
}

fn reciprocal(x: f32) -> f32 {
    if x > 0. {
        1. / x
    } else {
        0.
    }
}

impl Node {
    pub fn mass(&self) -> f32 {
        reciprocal(self.inverse_mass)
    }
    pub fn add_force(&mut self, f: Vec3) {
        if self.inverse_mass > 0. {
            self.force = self.force.add(f);
        }
    }
    pub fn add_velocity(&mut self, v: Vec3) {
        if self.inverse_mass > 0. {
            self.velocity = self.velocity.add(v);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Link {
    pub nodes: [usize; 2],
    pub bending: bool,
    pub rest_length: f32,
    pub stiffness: f32,
    pub mass_factor: f32,
    pub rest_length_squared: f32,
    pub(super) axis: Vec3,
    pub(super) velocity_factor: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub nodes: [usize; 3],
    pub normal: Vec3,
    /// Twice the area, as used by Bullet's AreaOf.
    pub rest_area: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Tetra {
    pub nodes: [usize; 4],
    /// Signed volume multiplied by six.
    pub rest_volume: f32,
}

#[derive(Debug, Clone, Default)]
pub struct SoftBody {
    pub config: Config,
    pub(super) nodes: Vec<Node>,
    pub(super) links: Vec<Link>,
    pub(super) faces: Vec<Face>,
    pub(super) tetras: Vec<Tetra>,
    pub(super) stale: bool,
    pub(super) dt: f32,
    pub(super) rest_volume: f32,
    pub(super) pose: Option<super::Pose>,
    pub(super) clusters: Vec<super::Cluster>,
    pub(super) anchors: Vec<super::rigid::Anchor>,
    pub(super) notes: Vec<super::Note>,
    pub(super) contacts: Vec<super::rigid::Contact>,
}

fn normal(nodes: &[Node], indices: [usize; 3]) -> Vec3 {
    let [a, b, c] = indices.map(|i| nodes[i].position);
    b.sub(a).cross(c.sub(a))
}

impl SoftBody {
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    pub fn links(&self) -> &[Link] {
        &self.links
    }
    pub fn faces(&self) -> &[Face] {
        &self.faces
    }
    pub fn tetras(&self) -> &[Tetra] {
        &self.tetras
    }
    pub fn append_node(&mut self, position: Vec3, mass: f32) -> usize {
        self.pose = None;
        let index = self.nodes.len();
        self.stale = true;
        self.nodes.push(Node {
            position,
            previous: position,
            inverse_mass: reciprocal(mass),
            velocity: Vec3::ZERO,
            force: Vec3::ZERO,
            normal: Vec3::ZERO,
            area: 0.,
        });
        index
    }
    pub fn append_link(&mut self, nodes: [usize; 2], stiffness: f32) {
        let [a, b] = nodes.map(|i| self.nodes[i].position);
        self.links.push(Link {
            nodes,
            bending: false,
            rest_length: a.sub(b).length(),
            stiffness,
            mass_factor: 0.,
            rest_length_squared: 0.,
            axis: Vec3::ZERO,
            velocity_factor: 0.,
        });
        self.stale = true;
    }
    pub fn append_face(&mut self, nodes: [usize; 3]) {
        let [a, b, c] = nodes;
        if a != b && a != c && b != c {
            self.faces.push(Face {
                nodes,
                normal: Vec3::ZERO,
                rest_area: normal(&self.nodes, nodes).length(),
            });
            self.stale = true;
        }
    }
    pub fn append_tetra(&mut self, nodes: [usize; 4]) {
        let [a, b, c, d] = nodes.map(|i| self.nodes[i].position);
        self.tetras.push(Tetra {
            nodes,
            rest_volume: b.sub(a).dot(c.sub(a).cross(d.sub(a))),
        });
    }
    pub fn set_stiffness(&mut self, k: f32) {
        for link in &mut self.links {
            link.stiffness = k;
        }
        self.stale = true;
    }
    pub fn set_mass(&mut self, i: usize, mass: f32) {
        self.nodes[i].inverse_mass = reciprocal(mass);
        self.stale = true;
    }
    pub fn total_mass(&self) -> f32 {
        self.nodes.iter().map(Node::mass).sum()
    }
    pub fn set_total_mass(&mut self, mass: f32, from_faces: bool) {
        if from_faces {
            let mut weights = vec![0.; self.nodes.len()];
            for face in &self.faces {
                let area = normal(&self.nodes, face.nodes).length();
                for i in face.nodes {
                    weights[i] += area;
                }
            }
            for (n, w) in self.nodes.iter_mut().zip(weights) {
                n.inverse_mass = reciprocal(w);
            }
        }
        let scale = reciprocal(self.total_mass()) * mass;
        for n in &mut self.nodes {
            n.inverse_mass = if scale > 0. {
                n.inverse_mass / scale
            } else {
                0.
            };
        }
        self.stale = true;
    }
    pub fn set_volume_mass(&mut self, mass: f32) {
        let mut weights = vec![(0., 0.); self.nodes.len()];
        for t in &self.tetras {
            for i in t.nodes {
                weights[i].0 += 1.;
                weights[i].1 += t.rest_volume.abs();
            }
        }
        for (n, (count, w)) in self.nodes.iter_mut().zip(weights) {
            n.inverse_mass = if w > 0. { count / w } else { 0. };
        }
        self.set_total_mass(mass, false);
    }
    pub fn set_volume_density(&mut self, density: f32) {
        let mut volume = 0.;
        for t in &self.tetras {
            // Bullet adds the same contribution once per vertex.
            for _ in t.nodes {
                volume += t.rest_volume.abs();
            }
        }
        self.set_volume_mass(volume * density / 6.);
    }
    pub fn volume(&self) -> f32 {
        let Some(first) = self.nodes.first() else {
            return 0.;
        };
        let mut volume = 0.;
        for f in &self.faces {
            let [a, b, c] = f.nodes.map(|i| self.nodes[i].position.sub(first.position));
            volume += a.dot(b.cross(c));
        }
        volume / 6.
    }
    pub fn add_force(&mut self, i: usize, f: Vec3) {
        self.nodes[i].add_force(f);
    }
    pub fn add_velocity(&mut self, i: usize, v: Vec3) {
        self.nodes[i].add_velocity(v);
    }
    pub fn set_velocity(&mut self, v: Vec3) {
        for n in &mut self.nodes {
            if n.inverse_mass > 0. {
                n.velocity = v;
            }
        }
    }

    pub fn update_constants(&mut self) {
        self.stale = false;
        for link in &mut self.links {
            let [a, b] = link.nodes.map(|i| &self.nodes[i]);
            link.rest_length = a.position.sub(b.position).length();
            link.mass_factor = if link.stiffness > 0. {
                (a.inverse_mass + b.inverse_mass) / link.stiffness
            } else {
                0.
            };
            link.rest_length_squared = link.rest_length * link.rest_length;
        }
        let mut counts = vec![0; self.nodes.len()];
        for n in &mut self.nodes {
            n.area = 0.;
        }
        for f in &mut self.faces {
            f.rest_area = normal(&self.nodes, f.nodes).length();
            for i in f.nodes {
                counts[i] += 1;
                self.nodes[i].area += f.rest_area;
            }
        }
        for (n, count) in self.nodes.iter_mut().zip(counts) {
            if count > 0 {
                n.area /= count as f32;
            }
        }
    }
    pub fn update_normals(&mut self) {
        for n in &mut self.nodes {
            n.normal = Vec3::ZERO;
        }
        for face in &mut self.faces {
            let vector = normal(&self.nodes, face.nodes);
            face.normal = if vector.length2() > 0. {
                vector.normalize()
            } else {
                Vec3::ZERO
            };
            for i in face.nodes {
                self.nodes[i].normal = self.nodes[i].normal.add(vector);
            }
        }
        for n in &mut self.nodes {
            if n.normal.length() > f32::EPSILON {
                n.normal = n.normal.normalize();
            }
        }
    }
}

impl SoftBody {
    pub fn set_total_density(&mut self, density: f32) {
        self.set_total_mass(self.volume() * density, true);
    }
    pub fn transform(&mut self, transform: crate::math::Transform) {
        for n in &mut self.nodes {
            n.position = transform.apply(n.position);
            n.previous = transform.apply(n.previous);
        }
        self.update_normals();
        self.update_constants();
    }
    pub fn scale(&mut self, scale: Vec3) {
        for n in &mut self.nodes {
            for i in 0..3 {
                n.position.0[i] *= scale.0[i];
                n.previous.0[i] *= scale.0[i];
            }
        }
        self.update_normals();
        self.update_constants();
    }
}
