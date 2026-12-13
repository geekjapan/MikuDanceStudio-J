//! Altered Rust translation of btSoftBodyHelpers.cpp and btSoftBody.cpp. See mod.rs.
use super::SoftBody;
use crate::math::Vec3;
use std::collections::VecDeque;

fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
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
    pub fn patch(
        [a, b, c, d]: [Vec3; 4],
        [w, h]: [usize; 2],
        fixed: u8,
        diagonals: bool,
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
                    let (first, second, diagonal) = if (x + y) % 2 == 1 {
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
