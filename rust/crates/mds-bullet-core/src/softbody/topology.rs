//! Altered Rust translation of btSoftBody.cpp and btSoftBodyInternals.h. See mod.rs.
use super::{helpers::lerp, SoftBody};
use crate::math::Vec3;
use std::collections::{BTreeMap, BTreeSet};

fn edge(a: usize, b: usize) -> [usize; 2] {
    [a.min(b), a.max(b)]
}

fn intersection(eval: &impl Fn(Vec3) -> f32, a: Vec3, b: Vec3, accuracy: f32) -> Option<f32> {
    let (mut lo, mut hi) = ((0., eval(a)), (1., eval(b)));
    if lo.1 > hi.1 {
        std::mem::swap(&mut lo, &mut hi);
    }
    if lo.1 > -accuracy || hi.1 < accuracy {
        return None;
    }
    for _ in 0..256 {
        let t = lo.0 + (hi.0 - lo.0) * (lo.1 / (lo.1 - hi.1));
        if t <= 0. || t >= 1. {
            break;
        }
        let v = eval(lerp(a, b, t));
        if v.abs() < accuracy {
            return Some(t);
        }
        if v < 0. {
            lo = (t, v);
        } else {
            hi = (t, v);
        }
    }
    None
}
impl SoftBody {
    pub fn has_link(&self, a: usize, b: usize) -> bool {
        self.links
            .iter()
            .any(|l| l.nodes == [a, b] || l.nodes == [b, a])
    }
    fn split_link(&mut self, index: usize, left: usize, right: usize) {
        let mut copy = self.links[index];
        self.links[index].nodes[1] = left;
        copy.nodes[0] = right;
        self.links.push(copy);
    }
    pub fn cut_link(&mut self, a: usize, b: usize, t: f32) -> bool {
        if a == b || !self.has_link(a, b) {
            return false;
        }
        let position = lerp(self.nodes[a].position, self.nodes[b].position, t);
        let velocity = lerp(self.nodes[a].velocity, self.nodes[b].velocity, t);
        let first = self.append_node(position, 1.);
        let second = self.append_node(position, 1.);
        self.nodes[first].velocity = velocity;
        self.nodes[second].velocity = velocity;
        let endpoints = |x, y| {
            if x == a && y == b {
                Some((first, second))
            } else if x == b && y == a {
                Some((second, first))
            } else {
                None
            }
        };
        for i in 0..self.links.len() {
            let [x, y] = self.links[i].nodes;
            if let Some((l, r)) = endpoints(x, y) {
                self.split_link(i, l, r);
            }
        }
        for i in 0..self.faces.len() {
            let mut face = self.faces[i];
            for k in 0..3 {
                let j = (k + 2) % 3;
                if let Some((l, r)) = endpoints(face.nodes[j], face.nodes[k]) {
                    self.faces[i].nodes[k] = l;
                    face.nodes[j] = r;
                    self.faces.push(face);
                    let other = face.nodes[(k + 1) % 3];
                    for n in [first, second] {
                        if !self.has_link(n, other) {
                            self.append_link([n, other], 1.);
                        }
                    }
                    break;
                }
            }
        }
        true
    }

    fn subdivide_edge(&mut self, a: usize, b: usize, t: f32) -> usize {
        let x = self.nodes[a];
        let y = self.nodes[b];
        let mass = match (x.inverse_mass > 0., y.inverse_mass > 0.) {
            (true, true) => {
                let (ma, mb) = (x.mass(), y.mass());
                let mc = ma + (mb - ma) * t;
                let factor = (ma + mb) / (ma + mb + mc);
                self.nodes[a].inverse_mass = 1. / (ma * factor);
                self.nodes[b].inverse_mass = 1. / (mb * factor);
                mc * factor
            }
            (true, false) => {
                self.nodes[a].inverse_mass *= 2.;
                self.nodes[a].mass()
            }
            (false, true) => {
                self.nodes[b].inverse_mass *= 2.;
                self.nodes[b].mass()
            }
            (false, false) => 0.,
        };
        let id = self.append_node(lerp(x.position, y.position, t), mass);
        self.nodes[id].velocity = lerp(x.velocity, y.velocity, t);
        id
    }
    /// Split links and faces crossing an implicit surface. With cut enabled,
    /// duplicate vertices along the intersection to separate the two sides.
    pub fn refine(&mut self, eval: impl Fn(Vec3) -> f32, accuracy: f32, cut: bool) {
        assert!(accuracy > 0.);
        let count = self.nodes.len();
        let mut edges = BTreeSet::new();
        let mut i = 0;
        while i < self.links.len() {
            let link = self.links[i];
            let [a, b] = link.nodes;
            if link.bending && eval(self.nodes[a].position) * eval(self.nodes[b].position) <= 0. {
                self.links.swap_remove(i);
            } else {
                edges.insert(edge(a, b));
                i += 1;
            }
        }
        for f in &self.faces {
            let [a, b, c] = f.nodes;
            edges.extend([edge(a, b), edge(b, c), edge(c, a)]);
        }
        let mut splits = BTreeMap::new();
        for [a, b] in edges {
            if let Some(t) = intersection(
                &eval,
                self.nodes[a].position,
                self.nodes[b].position,
                accuracy,
            ) {
                splits.insert([a, b], self.subdivide_edge(a, b, t));
            }
        }
        for i in 0..self.links.len() {
            let [a, b] = self.links[i].nodes;
            if let Some(&n) = splits.get(&edge(a, b)) {
                self.split_link(i, n, n);
            }
        }
        let mut i = 0;
        'faces: while i < self.faces.len() {
            let mut face = self.faces[i];
            for k in 0..3 {
                let a = face.nodes[(k + 2) % 3];
                let b = face.nodes[k];
                let c = face.nodes[(k + 1) % 3];
                if let Some(&n) = splits.get(&edge(a, b)) {
                    self.faces[i].nodes = [c, a, n];
                    face.nodes = [n, b, c];
                    self.faces.push(face);
                    self.append_link([n, c], 1.);
                    continue 'faces;
                }
            }
            i += 1;
        }
        if cut {
            self.detach(count, &eval, accuracy);
        }
        self.stale = true;
    }
    fn detach(&mut self, count: usize, eval: &impl Fn(Vec3) -> f32, accuracy: f32) {
        let mut copies = vec![None; self.nodes.len()];
        for (i, slot) in copies.iter_mut().enumerate() {
            let n = self.nodes[i];
            if i >= count || eval(n.position).abs() < accuracy {
                self.nodes[i].inverse_mass *= 2.;
                let copy = self.append_node(n.position, n.mass() * 0.5);
                self.nodes[copy].velocity = n.velocity;
                *slot = Some(copy);
            }
        }
        let inside = |i: usize| eval(self.nodes[i].position) < accuracy;
        let remap = |i: usize| copies[i].unwrap_or(i);
        for i in 0..self.links.len() {
            let mut link = self.links[i];
            if link.nodes.iter().all(|&n| copies[n].is_some()) {
                link.nodes = link.nodes.map(remap);
                self.links.push(link);
            } else if i != 0 && link.nodes.into_iter().all(inside) {
                // Legacy todetach uses index 0 as a sentinel.
                self.links[i].nodes = link.nodes.map(remap);
            }
        }
        for face in &mut self.faces {
            if face.nodes.into_iter().all(inside) {
                face.nodes = face.nodes.map(remap);
            }
        }
        let mut ranks = vec![0usize; self.nodes.len()];
        for i in self
            .links
            .iter()
            .flat_map(|l| l.nodes)
            .chain(self.faces.iter().flat_map(|f| f.nodes))
        {
            ranks[i] += 1;
        }
        let mut i = 0;
        while i < self.links.len() {
            let [a, b] = self.links[i].nodes;
            if ranks[a] == 1 || ranks[b] == 1 {
                ranks[a] -= 1;
                ranks[b] -= 1;
                self.links.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }
}
