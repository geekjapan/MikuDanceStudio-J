//! Altered translation of Bullet 2.75 btIDebugDraw and btQuickprof.
//! Profiling code by Greg Hjelstrom & Byon Garrabrant. See core/mod.rs for zlib notice.
use crate::{
    dbvt::Aabb,
    math::{Transform, Vec3},
};
use mds_crtmath::{cosf, sinf};
use std::{
    f32::consts::{FRAC_PI_2, PI},
    time::{Duration, Instant},
};

pub struct ArcFrame {
    pub center: Vec3,
    pub up: Vec3,
    pub axis: Vec3,
    pub step_degrees: f32,
    pub color: Vec3,
}

pub trait DebugDraw {
    fn text(&mut self, _position: Vec3, _text: &str) {}
    fn line(&mut self, a: Vec3, b: Vec3, color: Vec3);
    fn contact(&mut self, point: Vec3, normal: Vec3, distance: f32, _lifetime: i32, color: Vec3) {
        self.line(point, point.add(normal.scale(distance)), color);
    }
    fn triangle(&mut self, [a, b, c]: [Vec3; 3], color: Vec3) {
        self.line(a, b, color);
        self.line(b, c, color);
        self.line(c, a, color);
    }
    fn aabb(&mut self, b: Aabb, color: Vec3) {
        let half = b.max.sub(b.min).scale(0.5);
        let center = b.max.add(b.min).scale(0.5);
        let point = |s: [f32; 3]| Vec3(std::array::from_fn(|i| s[i] * half.0[i])).add(center);
        let mut sign = [1.; 3];
        for i in 0..4 {
            for j in 0..3 {
                let a = point(sign);
                sign[j] *= -1.;
                self.line(a, point(sign), color);
            }
            sign = [-1.; 3];
            if let Some(v) = sign.get_mut(i) {
                *v = 1.;
            }
        }
    }
    fn oriented_box(&mut self, b: Aabb, t: Transform, color: Vec3) {
        let point = |bits: usize| {
            t.apply(Vec3(std::array::from_fn(|i| {
                if bits & (1 << i) == 0 {
                    b.min.0[i]
                } else {
                    b.max.0[i]
                }
            })))
        };
        let ring = [0, 1, 3, 2];
        for k in 0..3 {
            for i in 0..4 {
                let j = ring[i];
                let next = ring[(i + 1) % 4];
                let (a, b) = match k {
                    0 => (j, next),
                    1 => (j, j + 4),
                    _ => (j + 4, next + 4),
                };
                self.line(point(a), point(b), color);
            }
        }
    }
    fn axes(&mut self, t: Transform, length: f32) {
        for i in 0..3 {
            let mut d = Vec3::ZERO;
            d.0[i] = length;
            let mut c = Vec3::ZERO;
            c.0[i] = 0.7;
            self.line(t.origin, t.apply(d), c);
        }
    }
    fn arc(&mut self, frame: &ArcFrame, [rx, ry]: [f32; 2], [a, b]: [f32; 2], sector: bool) {
        let ArcFrame {
            center,
            up,
            axis,
            step_degrees,
            color,
        } = *frame;
        let step = step_degrees * (PI / 180.);
        if !step.is_finite() || step <= 0. {
            return;
        }
        let x = axis.scale(rx);
        let y = up.cross(axis).scale(ry);
        let point = |angle| center.add(x.scale(cosf(angle))).add(y.scale(sinf(angle)));
        let mut prev = point(a);
        let count = ((b - a) / step) as i32;
        let count = if count == 0 { 1 } else { count };
        if sector {
            self.line(center, prev, color);
        }
        for i in 1..=count {
            let next = point(a + (b - a) * i as f32 / count as f32);
            self.line(prev, next, color);
            prev = next;
        }
        if sector {
            self.line(center, prev, color);
        }
    }
    fn sphere_patch(
        &mut self,
        frame: &ArcFrame,
        radius: f32,
        [mut a, mut b]: [f32; 2],
        [mut c, mut d]: [f32; 2],
    ) {
        let ArcFrame {
            center,
            up,
            axis,
            step_degrees,
            color,
        } = *frame;
        let step = step_degrees * (PI / 180.);
        if !step.is_finite() || step <= 0. {
            return;
        }
        let mut north = a <= -FRAC_PI_2;
        let mut south = b >= FRAC_PI_2;
        if north {
            a = -FRAC_PI_2 + step
        }
        if south {
            b = FRAC_PI_2 - step
        }
        if a > b {
            a = -FRAC_PI_2 + step;
            b = FRAC_PI_2 - step;
            north = true;
            south = true;
        }
        let closed = c > d || d - c >= 2. * PI;
        if c > d {
            c = -PI + step;
            d = PI;
        }
        let (rows, cols) = (((b - a) / step) as usize, ((d - c) / step) as usize);
        let (rows, cols) = (rows.max(1), cols.max(1));
        let dh = (b - a) / rows as f32;
        let dv = (d - c) / cols as f32;
        let y = up.cross(axis);
        let mut prev = Vec::new();
        if cols == usize::MAX || prev.try_reserve_exact(cols + 1).is_err() {
            return;
        }
        for i in 0..=rows {
            let th = a + i as f32 * dh;
            let r = radius * cosf(th);
            let z = up.scale(radius * sinf(th));
            let mut start = Vec3::ZERO;
            let mut last = start;
            for j in 0..=cols {
                let angle = c + j as f32 * dv;
                let p = center
                    .add(axis.scale(r * cosf(angle)))
                    .add(y.scale(r * sinf(angle)))
                    .add(z);
                if i == 0 {
                    prev.push(p);
                    if south {
                        self.line(center.sub(up.scale(radius)), p, color);
                    }
                } else {
                    self.line(prev[j], p, color);
                    prev[j] = p;
                }
                if j == 0 {
                    start = p
                } else {
                    self.line(last, p, color);
                }
                last = p;
                if i == rows && north {
                    self.line(center.add(up.scale(radius)), p, color);
                }
                if closed {
                    if j == cols {
                        self.line(start, p, color);
                    }
                } else if (i == 0 || i == rows) && (j == 0 || j == cols) {
                    self.line(center, p, color);
                }
            }
        }
    }
}

pub struct ProfileNode {
    pub name: &'static str,
    pub calls: u64,
    pub elapsed: Duration,
    parent: usize,
    children: Vec<usize>,
    depth: usize,
    start: Instant,
}
impl ProfileNode {
    fn new(name: &'static str, parent: usize, now: Instant) -> Self {
        Self {
            name,
            parent,
            children: vec![],
            calls: 0,
            elapsed: Duration::ZERO,
            depth: 0,
            start: now,
        }
    }
}
pub struct Profiler {
    nodes: Vec<ProfileNode>,
    current: usize,
    pub frames: u64,
}
impl Default for Profiler {
    fn default() -> Self {
        let mut root = ProfileNode::new("Root", 0, Instant::now());
        root.calls = 1;
        root.depth = 1;
        Self {
            nodes: vec![root],
            current: 0,
            frames: 0,
        }
    }
}
impl Profiler {
    pub fn reset(&mut self) {
        let now = Instant::now();
        self.current = 0;
        self.frames = 0;
        for node in &mut self.nodes {
            node.start = now;
            node.calls = 0;
            node.depth = 0;
            node.elapsed = Duration::ZERO;
        }
        self.nodes[0].calls = 1;
        self.nodes[0].depth = 1;
    }
    pub fn elapsed(&self) -> Duration {
        self.nodes[0].start.elapsed()
    }
    pub fn children(&self, parent: usize) -> impl Iterator<Item = (usize, &ProfileNode)> {
        self.nodes
            .get(parent)
            .into_iter()
            .flat_map(|n| n.children.iter().rev())
            .map(|&i| (i, &self.nodes[i]))
    }
    pub fn start(&mut self, name: &'static str) {
        let now = Instant::now();
        let parent = self.current;
        let same = |n: &ProfileNode| std::ptr::eq(n.name, name);
        if !same(&self.nodes[parent]) {
            let found = self.nodes[parent]
                .children
                .iter()
                .copied()
                .find(|&i| same(&self.nodes[i]));
            self.current = found.unwrap_or_else(|| {
                let i = self.nodes.len();
                self.nodes.push(ProfileNode::new(name, parent, now));
                self.nodes[parent].children.push(i);
                i
            });
        }
        let n = &mut self.nodes[self.current];
        n.calls += 1;
        if n.depth == 0 {
            n.start = now;
        }
        n.depth += 1;
    }
    pub fn stop(&mut self) -> bool {
        let n = &mut self.nodes[self.current];
        if self.current == 0 && n.depth == 1 {
            return false;
        }
        n.depth -= 1;
        if n.depth == 0 {
            n.elapsed += n.start.elapsed();
            self.current = n.parent;
        }
        true
    }
}
