//! Altered Rust translation of btSoftBodyHelpers.cpp and btSoftBody.cpp. See mod.rs.
use super::SoftBody;
use crate::math::Vec3;
use std::collections::VecDeque;

pub(super) fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.add(b.sub(a).scale(t))
}

impl SoftBody {
    /// Bits 0 and 1 pin the start and end respectively.
    pub fn rope(from: Vec3, to: Vec3, interior: usize, fixed: u8) -> Self {
        let mut body = Self::default();
        let last = interior + 1;
        for i in 0..=last {
            let pinned = (i == 0 && fixed & 1 != 0) || (i == last && fixed & 2 != 0);
            body.append_node(
                lerp(from, to, i as f32 / last as f32),
                if pinned { 0. } else { 1. },
            );
            if i > 0 {
                body.append_link([i - 1, i], 1.);
            }
        }
        body
    }

    /// Corners and pin bits are ordered (0,0), (1,0), (0,1), (1,1).
    pub fn patch(corners: [Vec3; 4], size: [usize; 2], fixed: u8, diagonals: bool) -> Option<Self> {
        Self::patch_grid(corners, size, u16::from(fixed), diagonals, false)
    }
    /// Bits 4..8 pin the top, left, right, bottom midpoints and center.
    pub fn patch_uv(
        corners: [Vec3; 4],
        size: [usize; 2],
        fixed: u16,
        diagonals: bool,
    ) -> Option<(Self, Vec<[[f32; 2]; 3]>)> {
        let body = Self::patch_grid(corners, size, fixed, diagonals, true)?;
        let [w, h] = size;
        let du = 1. / (w - 1) as f32;
        let dv = 1. / (h - 1) as f32;
        let coords = body
            .faces
            .iter()
            .map(|f| {
                f.nodes
                    .map(|i| [du * (i % w) as f32, dv * (h - 1 - i / w) as f32])
            })
            .collect();
        Some((body, coords))
    }
    fn patch_grid(
        [a, b, c, d]: [Vec3; 4],
        [w, h]: [usize; 2],
        fixed: u16,
        diagonals: bool,
        uv: bool,
    ) -> Option<Self> {
        if w < 2 || h < 2 {
            return None;
        }
        let mut body = Self::default();
        body.nodes.try_reserve_exact(w.checked_mul(h)?).ok()?;
        for y in 0..h {
            let t = y as f32 / (h - 1) as f32;
            let left = lerp(a, c, t);
            let right = lerp(b, d, t);
            for x in 0..w {
                body.append_node(lerp(left, right, x as f32 / (w - 1) as f32), 1.);
            }
        }
        for (bit, i) in [0, w - 1, w * (h - 1), w * h - 1].into_iter().enumerate() {
            if fixed & (1 << bit) != 0 {
                body.set_mass(i, 0.);
            }
        }
        if uv {
            let mx = (w - 1) / 2;
            let my = (h - 1) / 2;
            for (bit, i) in [mx, my * w, my * w + w - 1, (h - 1) * w + mx, my * w + mx]
                .into_iter()
                .enumerate()
            {
                if fixed & (16 << bit) != 0 {
                    body.set_mass(i, 0.);
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if x + 1 < w {
                    body.append_link([i, i + 1], 1.);
                }
                if y + 1 < h {
                    body.append_link([i, i + w], 1.);
                }
                if x + 1 < w && y + 1 < h {
                    let (a, b, c, d) = (i, i + 1, i + w, i + w + 1);
                    let (first, second, diagonal) = if uv {
                        ([a, c, d], [d, b, a], [a, d])
                    } else if (x + y) % 2 == 1 {
                        ([a, b, d], [a, d, c], [a, d])
                    } else {
                        ([c, a, b], [c, b, d], [b, c])
                    };
                    body.append_face(first);
                    body.append_face(second);
                    if diagonals {
                        body.append_link(diagonal, 1.);
                    }
                }
            }
        }
        Some(body)
    }

    pub fn generate_bending_constraints(&mut self, distance: usize, stiffness: f32) -> usize {
        if distance < 2 || distance >= self.nodes.len() {
            return 0;
        }
        // Search only the original graph. Sorting each frontier preserves Bullet's
        // order of constraint application without its quadratic distance table.
        let mut neighbors = vec![Vec::new(); self.nodes.len()];
        let old = self.links.len();
        for l in &self.links {
            let [a, b] = l.nodes;
            neighbors[a].push(b);
            neighbors[b].push(a);
        }
        let mut seen = vec![usize::MAX; self.nodes.len()];
        let mut queue = VecDeque::new();
        let mut ends = Vec::new();
        for start in 0..self.nodes.len() {
            seen[start] = start;
            queue.push_back((start, 0));
            while let Some((current, depth)) = queue.pop_front() {
                for &next in &neighbors[current] {
                    if seen[next] == start {
                        continue;
                    }
                    seen[next] = start;
                    if depth + 1 < distance {
                        queue.push_back((next, depth + 1));
                    } else if next > start {
                        ends.push(next);
                    }
                }
            }
            ends.sort_unstable();
            for end in ends.drain(..) {
                self.append_link([end, start], stiffness);
                self.links.last_mut().unwrap().bending = true;
            }
        }
        self.links.len() - old
    }
    pub fn randomize_constraints(&mut self) {
        let mut seed = 243703u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as usize
        };
        let links = self.links.len();
        let faces = self.faces.len();
        for i in 0..links {
            self.links.swap(i, next() % links);
        }
        for i in 0..faces {
            self.faces.swap(i, next() % faces);
        }
    }
}

use std::collections::HashSet;
fn add_edges(body: &mut SoftBody, seen: &mut HashSet<[usize; 2]>, edges: &[[usize; 2]]) {
    for &[a, b] in edges {
        if seen.insert([a.min(b), a.max(b)]) {
            body.append_link([a, b], 1.);
        }
    }
}
impl SoftBody {
    pub fn from_tri_mesh(vertices: &[Vec3], triangles: &[[usize; 3]]) -> Option<Self> {
        let last = triangles.iter().flatten().copied().max().unwrap_or(0);
        let mut body = Self::default();
        for &x in vertices.get(..=last)? {
            body.append_node(x, 1.);
        }
        let mut seen = HashSet::new();
        for &[a, b, c] in triangles {
            add_edges(&mut body, &mut seen, &[[c, a], [a, b], [b, c]]);
            body.append_face([a, b, c]);
        }
        body.randomize_constraints();
        Some(body)
    }
    /// Bullet 2.75 reads zero-based TetGen node and element data. Its face
    /// import is disabled. Node attributes and boundary flags are skipped.
    pub fn from_tetgen(nodes: &str, elements: &str, tetra_links: bool) -> Option<Self> {
        fn rows(data: &str) -> impl Iterator<Item = std::str::SplitWhitespace<'_>> {
            data.lines().filter_map(|line| {
                let text = line.split('#').next()?.trim();
                (!text.is_empty()).then(|| text.split_whitespace())
            })
        }
        let mut lines = rows(nodes);
        let mut header = lines.next()?;
        let size = header.next()?.parse::<usize>().ok()?;
        if header.next()? != "3" || size > nodes.len() {
            return None;
        }
        let mut positions = vec![None; size];
        for _ in 0..size {
            let mut row = lines.next()?;
            let i = row.next()?.parse::<usize>().ok()?;
            let mut coord = [0f32; 3];
            for x in &mut coord {
                *x = row.next()?.parse().ok()?;
                if !x.is_finite() {
                    return None;
                }
            }
            if positions.get_mut(i)?.replace(Vec3(coord)).is_some() {
                return None;
            }
        }
        let mut body = Self::default();
        for x in positions {
            body.append_node(x?, 1.);
        }
        let mut lines = rows(elements);
        let Some(mut header) = lines.next() else {
            return Some(body);
        };
        let count = header.next()?.parse::<usize>().ok()?;
        if header.next()? != "4" {
            return None;
        }
        let mut seen = HashSet::new();
        for _ in 0..count {
            let mut row = lines.next()?;
            row.next()?.parse::<usize>().ok()?;
            let mut ids = [0; 4];
            for i in &mut ids {
                *i = row.next()?.parse().ok()?;
                if *i >= size {
                    return None;
                }
            }
            body.append_tetra(ids);
            if tetra_links {
                let [a, b, c, d] = ids;
                add_edges(
                    &mut body,
                    &mut seen,
                    &[[a, b], [b, c], [c, a], [a, d], [b, d], [c, d]],
                );
            }
        }
        Some(body)
    }
}

impl SoftBody {
    pub fn from_convex_hull(vertices: &[Vec3]) -> Option<Self> {
        use crate::geometry::{convex_hull, HullOptions};
        let hull = convex_hull(
            vertices,
            HullOptions {
                max_vertices: vertices.len(),
                ..HullOptions::default()
            },
        )?;
        let mut body = Self::default();
        for x in hull.vertices {
            body.append_node(x, 1.);
        }
        for face in hull.indices.chunks_exact(3) {
            let [a, b, c] = [face[0], face[1], face[2]];
            for [u, v] in [[a, b], [b, c], [c, a]] {
                if u < v {
                    body.append_link([u, v], 1.);
                }
            }
            body.append_face([a, b, c]);
        }
        body.randomize_constraints();
        Some(body)
    }
    /// Sample a Hammersley sequence, then triangulate the convex hull.
    pub fn ellipsoid(center: Vec3, radius: Vec3, resolution: usize) -> Option<Self> {
        let count = resolution.checked_add(3)?;
        let mut points = Vec::new();
        points.try_reserve_exact(count).ok()?;
        let pi = std::f32::consts::PI;
        for i in 0..count {
            let mut bits = i;
            let mut weight = 0.5f32;
            let mut t = 0.;
            while bits > 0 {
                if bits & 1 != 0 {
                    t += weight;
                }
                weight *= 0.5;
                bits >>= 1;
            }
            let w = 2. * t - 1.;
            let angle = (pi + 2. * i as f32 * pi) / count as f32;
            let s = (1. - w * w).sqrt();
            let [x, y, z] = radius.0;
            points.push(
                Vec3([
                    s * mds_crtmath::cosf(angle) * x,
                    s * mds_crtmath::sinf(angle) * y,
                    w * z,
                ])
                .add(center),
            );
        }
        Self::from_convex_hull(&points)
    }
}
