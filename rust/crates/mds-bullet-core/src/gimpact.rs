/*
This source file is part of GIMPACT Library.

For the latest info, see http://gimpact.sourceforge.net/

Copyright (c) 2007 Francisco Leon Najera. C.C. 80087371.
email: projectileman@yahoo.com


This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
//! Altered Rust translation of GImpact as bundled in Bullet 2.75.
use crate::{
    math::{Transform, Vec3},
    mesh::Triangle,
};

#[derive(Clone, Copy, Debug)]
pub struct Face {
    points: [Vec3; 3],
    normal: Vec3,
    offset: f32,
    margin: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub normal: Vec3,
    pub depth: f32,
    pub points: Vec<Vec3>,
}

/// GImpact keeps the first point both before and after the closing edge.
pub fn clip_polygon(points: &[Vec3], normal: Vec3, offset: f32) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(points.len() + 2);
    let Some(&first) = points.first() else {
        return out;
    };
    let mut a = first;
    let mut da = a.dot(normal) - offset;
    if da <= f32::EPSILON {
        out.push(a)
    }
    for &b in points[1..].iter().chain([&first]) {
        let db = b.dot(normal) - offset;
        if (da > f32::EPSILON) != (db > f32::EPSILON) {
            let t = -da / (db - da);
            out.push(a.scale(1. - t).add(b.scale(t)));
        }
        if db <= f32::EPSILON {
            out.push(b)
        }
        a = b;
        da = db;
    }
    out
}

impl Face {
    pub fn new(points: [Vec3; 3], margin: f32) -> Option<Self> {
        let [a, b, c] = points;
        let cross = b.sub(a).cross(c.sub(a));
        if cross.length2() == 0. || !cross.length2().is_finite() {
            return None;
        }
        let normal = cross.normalize();
        Some(Self {
            points,
            normal,
            offset: a.dot(normal),
            margin,
        })
    }
    pub fn transformed(t: Triangle, world: Transform, margin: f32) -> Option<Self> {
        Self::new(t.points.map(|p| world.apply(p)), margin)
    }
    fn distance(&self, p: Vec3) -> f32 {
        p.dot(self.normal) - self.offset
    }
    pub fn overlaps(&self, b: &Self) -> bool {
        let m = self.margin + b.margin;
        b.points.iter().any(|&p| self.distance(p) <= m)
            && self.points.iter().any(|&p| b.distance(p) <= m)
    }
    pub fn clip(&self, b: &Self) -> Vec<Vec3> {
        let mut pts = b.points.to_vec();
        for i in 0..3 {
            let end = self.points[(i + 1) % 3];
            let n = end.sub(self.points[i]).cross(self.normal).normalize();
            pts = clip_polygon(&pts, n, end.dot(n));
            if pts.is_empty() {
                break;
            }
        }
        pts
    }
    fn deepest(&self, b: &Self) -> Option<Patch> {
        let mut depth = -1000.;
        let mut points = Vec::new();
        for p in self.clip(b) {
            let d = -self.distance(p) + (self.margin + b.margin);
            if d >= 0. {
                if d > depth {
                    depth = d;
                    points.clear();
                }
                if d + f32::EPSILON >= depth {
                    points.push(p);
                }
            }
        }
        (!points.is_empty()).then_some(Patch {
            normal: self.normal,
            depth,
            points,
        })
    }
    pub fn contact(&self, b: &Self) -> Option<Patch> {
        let mut first = self.deepest(b)?;
        first.normal = first.normal.negate();
        let second = b.deepest(self)?;
        Some(if second.depth < first.depth {
            second
        } else {
            first
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub point: Vec3,
    pub normal: Vec3,
    pub depth: f32,
    pub features: [usize; 2],
}
impl Contact {
    pub fn key(&self) -> u32 {
        let [x, y, z] = self.point.0;
        let v = |f: f32| f as i32 as u32;
        v(x * 1000. + 1.)
            .wrapping_add(v(y * 1333.) << 4)
            .wrapping_add(v(z * 2133. + 3.) << 8)
    }
}

pub fn merge_contacts(contacts: &[Contact], average: bool) -> Vec<Contact> {
    const EPS: f32 = 0.00001;
    let mut sorted = contacts.to_vec();
    crate::islands::quick_sort(&mut sorted, |a, b| a.key() < b.key());
    let mut out: Vec<Contact> = Vec::new();
    let mut normals = Vec::with_capacity(8);
    for c in sorted {
        if let Some(last) = out.last_mut() {
            if last.key() == c.key() {
                if last.depth - EPS > c.depth {
                    *last = c;
                    normals.clear();
                } else if average && (last.depth - c.depth).abs() < EPS && normals.len() < 8 {
                    normals.push(c.normal);
                }
                continue;
            }
            // The original only interpolates at a key transition.
            if !normals.is_empty() {
                let sum = normals.drain(..).fold(last.normal, Vec3::add);
                if sum.length2() >= EPS {
                    last.normal = sum.normalize();
                }
            }
        }
        out.push(c);
    }
    out
}

use crate::{dbvt::Aabb, math::Basis};

fn center(b: Aabb) -> Vec3 {
    b.min.add(b.max).scale(0.5)
}
fn extent(b: Aabb) -> Vec3 {
    b.max.sub(center(b))
}
fn expand(b: Aabb, margin: f32) -> Aabb {
    let m = Vec3([margin; 3]);
    Aabb {
        min: b.min.sub(m),
        max: b.max.add(m),
    }
}

#[derive(Clone, Copy)]
struct Grid {
    origin: Vec3,
    scale: Vec3,
}
impl Grid {
    fn new(b: Aabb) -> Self {
        let b = expand(b, 1.);
        Self {
            origin: b.min,
            scale: Vec3(b.max.sub(b.min).0.map(|v| 65535. / v)),
        }
    }
    fn round(&self, b: Aabb) -> Aabb {
        let point = |v: Vec3| {
            Vec3(std::array::from_fn(|i| {
                let mul = self.scale.0[i];
                let origin = self.origin.0[i];
                let q = ((v.0[i] - origin) * mul + 0.5) as u16;
                q as f32 / mul + origin
            }))
        };
        Aabb {
            min: point(b.min),
            max: point(b.max),
        }
    }
}

#[derive(Clone, Copy)]
struct Node {
    bounds: Aabb,
    size: usize,
    index: usize,
}
impl Node {
    fn build(nodes: &mut Vec<Self>, items: &mut [(Aabb, usize)], grid: Option<Grid>) {
        let b = items.iter().map(|e| e.0).reduce(Aabb::merge).unwrap();
        nodes.push(Self {
            bounds: grid.map_or(b, |g| g.round(b)),
            size: 2 * items.len() - 1,
            index: items[0].1,
        });
        if items.len() > 1 {
            let mid = crate::bvh::split(items, |e| center(e.0));
            let (left, right) = items.split_at_mut(mid);
            Self::build(nodes, left, grid);
            Self::build(nodes, right, grid);
        }
    }
}
struct Relative {
    t: Transform,
    abs: Basis,
}
impl Relative {
    fn new(a: Transform, b: Transform) -> Self {
        let t = a.inverse().multiply(b);
        Self {
            abs: Basis(t.basis.0.map(|row| row.map(|x| x.abs() + 1e-6))),
            t,
        }
    }
    fn overlaps(&self, a: Aabb, b: Aabb, full: bool) -> bool {
        let ea = extent(a);
        let eb = extent(b);
        let d = self.t.apply(center(b)).sub(center(a));
        let r = self.t.basis;
        let local = r.transpose().apply(d);
        let a_limit = self.abs.apply(eb).add(ea);
        let b_limit = self.abs.transpose().apply(ea).add(eb);
        for i in 0..3 {
            if d.0[i].abs() > a_limit.0[i] || local.0[i].abs() > b_limit.0[i] {
                return false;
            }
        }
        if full {
            let abs = self.abs.0;
            for i in 0..3 {
                let (m, n) = ((i + 1) % 3, (i + 2) % 3);
                let (o, p) = (m.min(n), m.max(n));
                for j in 0..3 {
                    let (x, y) = ((j + 1) % 3, (j + 2) % 3);
                    let (u, v) = (x.min(y), x.max(y));
                    let dot = d.0[n] * r.0[m][j] - d.0[m] * r.0[n][j];
                    let limit = ea.0[o] * abs[p][j]
                        + ea.0[p] * abs[o][j]
                        + eb.0[u] * abs[i][v]
                        + eb.0[v] * abs[i][u];
                    if dot.abs() > limit {
                        return false;
                    }
                }
            }
        }
        true
    }
}

pub struct BoxSet {
    nodes: Vec<Node>,
    grid: Option<Grid>,
}
impl BoxSet {
    pub fn build(boxes: &[Aabb], quantized: bool) -> Self {
        let mut items: Vec<_> = boxes.iter().copied().zip(0..).collect();
        let mut nodes = Vec::new();
        let grid = boxes
            .iter()
            .copied()
            .reduce(Aabb::merge)
            .filter(|_| quantized)
            .map(Grid::new);
        if !items.is_empty() {
            Node::build(&mut nodes, &mut items, grid);
        }
        Self { nodes, grid }
    }
    pub fn refit(&mut self, boxes: &[Aabb]) -> bool {
        if boxes.len() != self.nodes.len().div_ceil(2) {
            return false;
        }
        for i in (0..self.nodes.len()).rev() {
            let node = self.nodes[i];
            let b = if node.size == 1 {
                boxes[node.index]
            } else {
                let l = self.nodes[i + 1];
                l.bounds.merge(self.nodes[i + 1 + l.size].bounds)
            };
            self.nodes[i].bounds = self.grid.map_or(b, |g| g.round(b));
        }
        true
    }
    pub fn bounds(&self) -> Option<Aabb> {
        self.nodes.first().map(|n| n.bounds)
    }
    fn search(&self, test: impl Fn(Aabb) -> bool, mut visit: impl FnMut(usize)) {
        let mut i = 0;
        while let Some(n) = self.nodes.get(i) {
            if test(n.bounds) {
                if n.size == 1 {
                    visit(n.index)
                }
                i += 1;
            } else {
                i += n.size;
            }
        }
    }
    pub fn query(&self, b: Aabb, visit: impl FnMut(usize)) {
        let b = self.grid.map_or(b, |g| g.round(b));
        self.search(
            |a| (0..3).all(|i| a.min.0[i] <= b.max.0[i] && a.max.0[i] >= b.min.0[i]),
            visit,
        )
    }
    pub fn ray(&self, origin: Vec3, dir: Vec3, visit: impl FnMut(usize)) {
        self.search(
            |a| {
                let e = extent(a).0;
                let d = origin.sub(center(a));
                let cross = dir.cross(d);
                (0..3).all(|i| {
                    let (m, n) = ((i + 1) % 3, (i + 2) % 3);
                    (d.0[i].abs() <= e[i] || d.0[i] * dir.0[i] < 0.)
                        && cross.0[i].abs() <= e[m] * dir.0[n].abs() + e[n] * dir.0[m].abs()
                })
            },
            visit,
        )
    }
    pub fn pairs(
        &self,
        t: Transform,
        other: &Self,
        u: Transform,
        mut visit: impl FnMut(usize, usize),
    ) {
        if self.nodes.is_empty() || other.nodes.is_empty() {
            return;
        }
        let rel = Relative::new(t, u);
        let mut stack = vec![(0, 0)];
        while let Some((i, j)) = stack.pop() {
            let a = self.nodes[i];
            let b = other.nodes[j];
            if !rel.overlaps(a.bounds, b.bounds, i == 0 && j == 0) {
                continue;
            }
            match (a.size == 1, b.size == 1) {
                (true, true) => visit(a.index, b.index),
                (true, false) => stack.extend([(i, j + 1 + other.nodes[j + 1].size), (i, j + 1)]),
                (false, true) => stack.extend([(i + 1 + self.nodes[i + 1].size, j), (i + 1, j)]),
                (false, false) => {
                    let r = i + 1 + self.nodes[i + 1].size;
                    let s = j + 1 + other.nodes[j + 1].size;
                    stack.extend([(r, s), (r, j + 1), (i + 1, s), (i + 1, j + 1)]);
                }
            }
        }
    }
}

pub struct ImpactMesh {
    triangles: Vec<Triangle>,
    boxes: BoxSet,
    margin: f32,
}
impl ImpactMesh {
    pub fn new(triangles: Vec<Triangle>, margin: f32, quantized: bool) -> Self {
        let bounds: Vec<_> = triangles
            .iter()
            .map(|t| expand(t.bounds(), margin))
            .collect();
        Self {
            triangles,
            margin,
            boxes: BoxSet::build(&bounds, quantized),
        }
    }
    pub fn boxes(&self) -> &BoxSet {
        &self.boxes
    }
    pub fn contacts(
        &self,
        t: Transform,
        b: &Self,
        u: Transform,
        mut visit: impl FnMut(Triangle, Triangle, Patch),
    ) {
        self.boxes.pairs(t, &b.boxes, u, |i, j| {
            let left = self.triangles[i];
            let right = b.triangles[j];
            let Some(a) = Face::transformed(left, t, self.margin) else {
                return;
            };
            let Some(b) = Face::transformed(right, u, b.margin) else {
                return;
            };
            if a.overlaps(&b) {
                if let Some(patch) = a.contact(&b) {
                    visit(left, right, patch)
                }
            }
        });
    }
}
