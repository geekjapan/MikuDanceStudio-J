//! Altered Rust translation of btSoftBodyHelpers.cpp. See mod.rs for the zlib notice.
use super::SoftBody;
use crate::{
    body::RigidBody,
    diagnostics::DebugDraw,
    geometry::{convex_hull, HullOptions},
    math::Vec3,
};
use std::fmt::Write;

#[derive(Clone, Debug)]
pub struct Note {
    pub text: String,
    pub offset: Vec3,
    pub weights: Vec<(usize, f32)>,
}
impl Note {
    pub fn centered(text: impl Into<String>, offset: Vec3, nodes: &[usize]) -> Self {
        Self {
            text: text.into(),
            offset,
            weights: nodes
                .iter()
                .map(|&i| (i, 1. / nodes.len() as f32))
                .collect(),
        }
    }
}
pub struct DrawFlags;
impl DrawFlags {
    pub const NODES: u32 = 1;
    pub const LINKS: u32 = 2;
    pub const FACES: u32 = 4;
    pub const TETRAS: u32 = 8;
    pub const NORMALS: u32 = 16;
    pub const CONTACTS: u32 = 32;
    pub const ANCHORS: u32 = 64;
    pub const NOTES: u32 = 128;
    pub const CLUSTERS: u32 = 256;
    pub const NODE_TREE: u32 = 512;
    pub const FACE_TREE: u32 = 1024;
    pub const CLUSTER_TREE: u32 = 2048;
    pub const JOINTS: u32 = 4096;
    pub const STANDARD: u32 =
        Self::LINKS | Self::FACES | Self::TETRAS | Self::ANCHORS | Self::NOTES | Self::JOINTS;
}
const AXES: [Vec3; 3] = [Vec3([1., 0., 0.]), Vec3([0., 1., 0.]), Vec3([0., 0., 1.])];
pub(super) fn vertex(out: &mut impl DebugDraw, x: Vec3, size: f32, color: Vec3) {
    for axis in AXES {
        let d = axis.scale(size);
        out.line(x.sub(d), x.add(d), color);
    }
}
impl SoftBody {
    pub fn append_note(&mut self, note: Note) {
        assert!(note.weights.iter().all(|&(i, _)| i < self.nodes.len()));
        self.notes.push(note);
    }
    pub fn draw_infos(&self, out: &mut impl DebugDraw, masses: bool, areas: bool) {
        for n in &self.nodes {
            let mut text = String::new();
            if masses {
                write!(text, " M({:.2})", 1. / n.inverse_mass).unwrap();
            }
            if areas {
                write!(text, " A({:.2})", n.area).unwrap();
            }
            if !text.is_empty() {
                out.text(n.position, &text);
            }
        }
    }
    pub fn draw_frame(&self, out: &mut impl DebugDraw) {
        let Some(p) = self.pose() else {
            return;
        };
        let transform = p.rotation.multiply(p.stretch);
        for axis in AXES {
            let vector = transform.apply(axis);
            if vector.length2() > 0. {
                out.line(p.center, p.center.add(vector.normalize().scale(10.)), axis);
            }
        }
        for &offset in &p.offsets {
            vertex(
                out,
                p.center.add(transform.apply(offset)),
                0.1,
                Vec3([1., 0., 1.]),
            );
        }
    }
    pub fn draw(&self, out: &mut impl DebugDraw, rigids: &[RigidBody], flags: u32) {
        let enabled = |mask| flags & mask != 0;
        if enabled(DrawFlags::NODES) {
            for n in &self.nodes {
                for axis in AXES {
                    let d = axis.scale(0.1);
                    out.line(n.position.sub(d), n.position.add(d), axis);
                }
            }
        }
        if enabled(DrawFlags::LINKS) {
            for l in &self.links {
                let [a, b] = l.nodes.map(|i| self.nodes[i].position);
                out.line(a, b, Vec3::ZERO);
            }
        }
        if enabled(DrawFlags::NORMALS) {
            for n in &self.nodes {
                let d = n.normal.scale(0.5);
                out.line(n.position, n.position.add(d), Vec3([1.; 3]));
                out.line(n.position, n.position.sub(d), Vec3([0.5; 3]));
            }
        }
        if enabled(DrawFlags::CONTACTS) {
            for c in &self.contacts {
                let point = self.nodes[c.node].position;
                let normal = c.normal;
                let center = point.sub(normal.scale(point.dot(normal) + c.plane));
                let mut axis = 2;
                for i in [1, 0] {
                    if normal.0[i] < normal.0[axis] {
                        axis = i;
                    }
                }
                let mut x = normal.cross(AXES[axis]);
                if x.length2() == 0. {
                    x = normal.cross(AXES[(axis + 1) % 3]);
                }
                if x.length2() == 0. {
                    continue;
                }
                let x = x.normalize();
                let y = x.cross(normal).normalize();
                for d in [x, y] {
                    out.line(center.sub(d.scale(0.5)), center.add(d.scale(0.5)), AXES[0]);
                }
                out.line(
                    center,
                    center.add(normal.scale(0.5).scale(3.)),
                    Vec3([1., 1., 0.]),
                );
            }
        }
        if enabled(DrawFlags::ANCHORS) {
            for a in &self.anchors {
                let x = self.nodes[a.node].position;
                let target = rigids[a.body].snapshot().world.apply(a.local);
                vertex(out, x, 0.25, AXES[0]);
                vertex(out, target, 0.25, AXES[1]);
                out.line(x, target, Vec3([1.; 3]));
            }
            for n in &self.nodes {
                if n.inverse_mass <= 0. {
                    vertex(out, n.position, 0.25, AXES[0]);
                }
            }
        }
        if enabled(DrawFlags::FACES) {
            for f in &self.faces {
                let points = f.nodes.map(|i| self.nodes[i].position);
                let [a, b, c] = points;
                let center = a.add(b).add(c).scale(1. / 3.);
                out.triangle(
                    points.map(|x| x.sub(center).scale(0.8).add(center)),
                    Vec3([0., 0.7, 0.]),
                );
            }
        }
        if enabled(DrawFlags::CLUSTERS) {
            self.draw_clusters(out);
        }
        if enabled(DrawFlags::TETRAS) {
            for t in &self.tetras {
                let points = t.nodes.map(|i| self.nodes[i].position);
                let [a, b, c, d] = points;
                let center = a.add(b).add(c).add(d).scale(0.25);
                let [a, b, c, d] = points.map(|x| x.sub(center).scale(0.8).add(center));
                for triangle in [[a, b, c], [a, b, d], [b, c, d], [c, a, d]] {
                    out.triangle(triangle, Vec3([0.7; 3]));
                }
            }
        }
        if enabled(DrawFlags::NOTES) {
            for note in &self.notes {
                let position = note.weights.iter().fold(note.offset, |x, &(i, w)| {
                    x.add(self.nodes[i].position.scale(w))
                });
                out.text(position, &note.text);
            }
        }
    }
    fn draw_clusters(&self, out: &mut impl DebugDraw) {
        // MSVC rand() sequence, local to this draw call.
        let mut seed = 1806u32;
        let mut next = || {
            seed = seed.wrapping_mul(214013).wrapping_add(2531011);
            ((seed >> 16) & 32767) as f32 / 32767.
        };
        for cluster in &self.clusters {
            if cluster.collide {
                let [z, y, x] = [next(), next(), next()];
                let color = Vec3([x, y, z]).normalize().scale(0.75);
                let points: Vec<_> = cluster
                    .indices()
                    .iter()
                    .map(|&i| self.nodes[i].position)
                    .collect();
                if let Some(hull) = convex_hull(
                    &points,
                    HullOptions {
                        max_vertices: points.len(),
                        ..HullOptions::default()
                    },
                ) {
                    let center = hull
                        .vertices
                        .iter()
                        .copied()
                        .fold(Vec3::ZERO, Vec3::add)
                        .scale(1. / hull.vertices.len() as f32);
                    for t in hull.indices.chunks_exact(3) {
                        out.triangle(
                            std::array::from_fn(|i| hull.vertices[t[i]].sub(center).add(center)),
                            color,
                        );
                    }
                }
            }
            for axis in AXES {
                out.line(
                    cluster.frame.origin,
                    cluster.frame.apply(axis.scale(10.)),
                    axis,
                );
            }
        }
    }
}
