/*
Stan Melax Convex Hull Computation
Copyright (c) 2003-2006 Stan Melax http://www.melax.com/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
//! Altered Rust translation of Bullet 2.75 btConvexHull and btGeometryUtil.
//! See mds-bullet/src/core/mod.rs for the additional Gino van den Bergen / Erwin Coumans notice.
use super::math::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub offset: f32,
}

impl Plane {
    pub fn distance(self, point: Vec3) -> f32 {
        self.normal.dot(point) + self.offset
    }
    pub fn behind(self, points: &[Vec3], margin: f32) -> bool {
        !points.iter().any(|&p| self.distance(p) - margin > 0.)
    }
    pub fn project(self, point: Vec3) -> Vec3 {
        point.sub(self.normal.scale(self.distance(point)))
    }
    pub fn intersect_line(self, start: Vec3, end: Vec3) -> Option<Vec3> {
        let d = end.sub(start);
        let q = self.normal.dot(d);
        (q != 0.).then(|| start.add(d.scale(-self.distance(start) / q)))
    }
}

pub fn inside(planes: &[Plane], point: Vec3, margin: f32) -> bool {
    !planes.iter().any(|p| p.distance(point) - margin > 0.)
}

fn triples<T: Copy>(values: &[T], mut visit: impl FnMut(T, T, T)) {
    for (i, &a) in values.iter().enumerate() {
        for (j, &b) in values.iter().enumerate().skip(i + 1) {
            for &c in &values[j + 1..] {
                visit(a, b, c);
            }
        }
    }
}

pub fn append_planes(vertices: &[Vec3], out: &mut Vec<Plane>) {
    triples(vertices, |a, b, c| {
        let n = b.sub(a).cross(c.sub(a));
        if n.length2() > 0.0001 {
            for normal in [n.normalize(), n.negate().normalize()] {
                if out.iter().any(|p| normal.dot(p.normal) > 0.999) {
                    continue;
                }
                let plane = Plane {
                    normal,
                    offset: -normal.dot(a),
                };
                if plane.behind(vertices, 0.01) {
                    out.push(plane);
                }
            }
        }
    });
}

pub fn three_plane_intersection(a: Plane, b: Plane, c: Plane) -> Option<Vec3> {
    let x = b.normal.cross(c.normal);
    let y = c.normal.cross(a.normal);
    let z = a.normal.cross(b.normal);
    let q = a.normal.dot(x);
    (q.abs() > 1e-6).then(|| {
        x.scale(a.offset)
            .add(y.scale(b.offset))
            .add(z.scale(c.offset))
            .scale(-1. / q)
    })
}

/// Returns the perpendicular distance and the closest point on each line.
pub fn distance_between_lines(a: Vec3, u: Vec3, b: Vec3, v: Vec3) -> Option<(f32, Vec3, Vec3)> {
    let cross = u.cross(v);
    if cross.length2() == 0. {
        return None;
    }
    let n = cross.normalize();
    let plane = |direction: Vec3, point: Vec3| {
        let normal = direction.cross(n).normalize();
        Plane {
            normal,
            offset: -normal.dot(point),
        }
    };
    Some((
        (n.dot(b) - n.dot(a)).abs(),
        plane(v, b).intersect_line(a, a.add(u))?,
        plane(u, a).intersect_line(b, b.add(v))?,
    ))
}

pub fn append_vertices(planes: &[Plane], out: &mut Vec<Vec3>) {
    triples(planes, |a, b, c| {
        let distinct = |a: Plane, b: Plane| a.normal.cross(b.normal).length2() > 0.0001;
        if distinct(a, b) && distinct(b, c) && distinct(c, a) {
            if let Some(p) = three_plane_intersection(a, b, c).filter(|&p| inside(planes, p, 0.01))
            {
                out.push(p);
            }
        }
    });
}

#[derive(Clone, Copy, Debug)]
pub struct HullOptions {
    pub normal_epsilon: f32,
    /// Zero removes the vertex cap.
    pub max_vertices: usize,
    pub reverse_order: bool,
    /// Prefix each triangle with its vertex count.
    pub polygons: bool,
}
impl Default for HullOptions {
    fn default() -> Self {
        Self {
            normal_epsilon: 0.001,
            max_vertices: 4096,
            reverse_order: false,
            polygons: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Hull {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<usize>,
    pub polygons: bool,
    /// Interior points have no output index.
    pub mapping: Vec<Option<usize>>,
}

fn bounds(points: &[Vec3]) -> (Vec3, Vec3) {
    let mut min = points[0];
    let mut max = min;
    for &p in &points[1..] {
        for i in 0..3 {
            min.0[i] = min.0[i].min(p.0[i]);
            max.0[i] = max.0[i].max(p.0[i]);
        }
    }
    let span = max.sub(min);
    (min.add(span.scale(0.5)), span)
}

fn fallback(center: Vec3, span: Vec3, normalized: bool) -> Vec<Vec3> {
    let len = span
        .0
        .into_iter()
        .filter(|&x| x > 1e-6 || (normalized && x == 1e-6))
        .fold(f32::MAX, f32::min);
    let extent = Vec3(span.0.map(|x| {
        if len == f32::MAX {
            0.01
        } else if x < 1e-6 {
            len * 0.05
        } else {
            x
        }
    }));
    let [x, y, z] = center.sub(extent).0;
    let [u, v, w] = center.add(extent).0;
    [
        [x, y, z],
        [u, y, z],
        [u, v, z],
        [x, v, z],
        [x, y, w],
        [u, y, w],
        [u, v, w],
        [x, v, w],
    ]
    .into_iter()
    .map(Vec3)
    .collect()
}
fn product(a: Vec3, b: Vec3) -> Vec3 {
    Vec3(std::array::from_fn(|i| a.0[i] * b.0[i]))
}

fn cleanup(input: &[Vec3], eps: f32) -> (Vec<Vec3>, Vec<usize>) {
    let (center, span) = bounds(input);
    if input.len() < 3 || span.0.iter().any(|&x| x < 1e-6) {
        return (fallback(center, span, false), vec![]);
    }
    let inv = Vec3(span.0.map(|x| 1. / x));
    let center = product(center, inv);
    let mut points = Vec::<Vec3>::new();
    let mut map = Vec::with_capacity(input.len());
    for &p in input {
        let v = product(p, inv);
        let j = points
            .iter()
            .position(|q| q.sub(v).0.iter().all(|x| x.abs() < eps));
        if let Some(j) = j {
            if v.sub(center).length2() > points[j].sub(center).length2() {
                points[j] = v;
            }
            map.push(j);
        } else {
            map.push(points.len());
            points.push(v);
        }
    }
    let (c, s) = bounds(&points);
    if points.len() < 3 || s.0.iter().any(|&x| x < 1e-6) {
        points = fallback(c, s, true);
        map.clear();
    }
    for p in &mut points {
        *p = product(*p, span);
    }
    (points, map)
}

fn longer(a: Vec3, b: Vec3) -> Vec3 {
    if a.length() > b.length() {
        a
    } else {
        b
    }
}
fn support(points: &[Vec3], allowed: &[u8], dir: Vec3) -> Option<usize> {
    let mut best = None;
    for (i, &p) in points.iter().enumerate() {
        if allowed[i] != 0 && best.is_none_or(|j: usize| p.dot(dir) > points[j].dot(dir)) {
            best = Some(i);
        }
    }
    best
}

fn extreme(points: &[Vec3], allowed: &mut [u8], dir: Vec3) -> Option<usize> {
    loop {
        let m = support(points, allowed, dir)?;
        if allowed[m] == 3 {
            return Some(m);
        }
        let u = longer(dir.cross(Vec3([0., 0., 1.])), dir.cross(Vec3([0., 1., 0.]))).normalize();
        let v = u.cross(dir);
        let at = |degree: i32| {
            let angle = (std::f32::consts::PI / 180.) * degree as f32;
            let delta = u
                .scale(mds_crtmath::sinf(angle))
                .add(v.scale(mds_crtmath::cosf(angle)));
            support(points, allowed, dir.add(delta.scale(0.025)))
        };
        let mut previous = None;
        for x in (0..=360).step_by(45) {
            let current = at(x)?;
            let mut stable = previous == Some(m) && current == m;
            if previous.is_some() && previous != Some(current) {
                let mut last = previous;
                for xx in (x - 40..=x).step_by(5) {
                    let next = at(xx)?;
                    if last == Some(m) && next == m {
                        stable = true;
                        break;
                    }
                    last = Some(next);
                }
            }
            if stable {
                allowed[m] = 3;
                return Some(m);
            }
            previous = Some(current);
        }
        allowed[m] = 0;
    }
}

fn simplex(p: &[Vec3], allow: &mut [u8]) -> Option<[usize; 4]> {
    let dir = Vec3([0.01, 0.02, 1.]);
    let a = extreme(p, allow, dir)?;
    let b = extreme(p, allow, dir.negate())?;
    let axis = p[a].sub(p[b]);
    if axis == Vec3::ZERO {
        return None;
    }
    let side = longer(
        Vec3([1., 0.02, 0.]).cross(axis),
        Vec3([-0.02, 1., 0.]).cross(axis),
    )
    .normalize();
    let mut other = |dir: Vec3, prior: &[usize]| {
        let i = extreme(p, allow, dir)?;
        if prior.contains(&i) {
            extreme(p, allow, dir.negate()).filter(|x| !prior.contains(x))
        } else {
            Some(i)
        }
    };
    let c = other(side, &[a, b])?;
    let n = p[c].sub(p[a]).cross(axis);
    if n.length2() == 0. {
        return None;
    }
    let d = other(n.normalize(), &[a, b, c])?;
    Some(
        if p[d].sub(p[a]).dot(p[b].sub(p[a]).cross(p[c].sub(p[a]))) < 0. {
            [a, b, d, c]
        } else {
            [a, b, c, d]
        },
    )
}

#[derive(Clone, Copy)]
struct Face {
    vertices: [usize; 3],
    normal: Vec3,
    rise: f32,
    far: Option<usize>,
}

impl Face {
    fn new(p: &[Vec3], vertices: [usize; 3]) -> Self {
        let [a, b, c] = vertices.map(|i| p[i]);
        let n = b.sub(a).cross(c.sub(b));
        let normal = if n.length() == 0. {
            Vec3([1., 0., 0.])
        } else {
            n.normalize()
        };
        Self {
            vertices,
            normal,
            rise: 0.,
            far: None,
        }
    }
    fn height(self, p: &[Vec3], v: Vec3) -> f32 {
        self.normal.dot(v.sub(p[self.vertices[0]]))
    }
    fn measure(&mut self, p: &[Vec3], allow: &mut [u8], used: Option<&[bool]>) -> Option<()> {
        let i = extreme(p, allow, self.normal)?;
        if !used.is_some_and(|u| u[i]) {
            self.far = Some(i);
            self.rise = self.height(p, p[i]);
        }
        Some(())
    }
}

fn extrude(
    faces: &mut [Option<Face>],
    index: usize,
    v: usize,
    rim: &mut Vec<Option<Face>>,
    edges: &mut std::collections::HashMap<(usize, usize), usize>,
    p: &[Vec3],
) -> Option<()> {
    let [a, b, c] = faces[index].take()?.vertices;
    for (i, j) in [(b, c), (c, a), (a, b)] {
        if let Some(k) = edges.remove(&(j, i)) {
            rim[k] = None;
        } else {
            if edges.insert((i, j), rim.len()).is_some() {
                return None;
            }
            rim.push(Some(Face::new(p, [v, i, j])));
        }
    }
    Some(())
}

fn build_faces(p: &[Vec3], limit: usize) -> Option<Vec<Face>> {
    let epsilon = bounds(p).1.length() * 0.001;
    let mut allow = vec![1; p.len()];
    let mut used = vec![false; p.len()];
    let [a, b, c, d] = simplex(p, &mut allow)?;
    let center = p[a].add(p[b]).add(p[c]).add(p[d]).scale(0.25);
    let mut faces = Vec::new();
    for i in [a, b, c, d] {
        used[i] = true;
    }
    for vertices in [[c, d, b], [d, c, a], [a, b, d], [b, a, c]] {
        let mut face = Face::new(p, vertices);
        face.measure(p, &mut allow, None)?;
        faces.push(face);
    }
    let cap = if limit == 0 {
        p.len()
    } else {
        limit.min(p.len())
    };
    for _ in 4..cap {
        let best = faces
            .iter()
            .reduce(|a, b| if b.rise > a.rise { b } else { a })?;
        if best.rise <= epsilon {
            break;
        }
        let v = best.far?;
        if used[v] {
            return None;
        }
        used[v] = true;
        let mut old: Vec<_> = faces.into_iter().map(Some).collect();
        let mut rim = Vec::new();
        let mut edges = std::collections::HashMap::new();
        for j in (0..old.len()).rev() {
            if old[j]?.height(p, p[v]) > epsilon * 0.01 {
                extrude(&mut old, j, v, &mut rim, &mut edges, p)?;
            }
        }
        // A narrow or inward-facing triangle must absorb its neighbor across the old edge.
        while let Some(t) = rim.iter().rev().flatten().find(|t| {
            let [a, b, c] = t.vertices.map(|i| p[i]);
            t.height(p, center) > epsilon * 0.01
                || b.sub(a).cross(c.sub(b)).length() < epsilon * epsilon * 0.1
        }) {
            let [_, i, j] = t.vertices;
            let k = old.iter().position(|t| {
                t.is_some_and(|t| t.vertices.contains(&i) && t.vertices.contains(&j))
            })?;
            extrude(&mut old, k, v, &mut rim, &mut edges, p)?;
        }
        faces = old.into_iter().flatten().collect();
        if edges.is_empty() {
            return None;
        }
        for t in rim.iter_mut().rev().flatten() {
            t.measure(p, &mut allow, Some(&used))?;
        }
        faces.extend(rim.into_iter().flatten());
    }
    Some(faces)
}

pub fn convex_hull(input: &[Vec3], options: HullOptions) -> Option<Hull> {
    if input.is_empty()
        || input.iter().any(|p| p.0.iter().any(|x| !x.is_finite()))
        || !options.normal_epsilon.is_finite()
        || options.normal_epsilon < 0.
    {
        return None;
    }
    let (p, map) = cleanup(input, options.normal_epsilon);
    let faces = build_faces(&p, options.max_vertices)?;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut remap = vec![None; p.len()];
    for f in faces {
        let mut tri = f.vertices.map(|i| {
            *remap[i].get_or_insert_with(|| {
                vertices.push(p[i]);
                vertices.len() - 1
            })
        });
        if options.polygons {
            indices.push(3);
        }
        if options.reverse_order {
            tri.reverse();
        }
        indices.extend(tri);
    }
    let mapping = map.into_iter().map(|i| remap[i]).collect();
    Some(Hull {
        vertices,
        indices,
        polygons: options.polygons,
        mapping,
    })
}

// btShapeHull was implemented by John McCutchan. Preserve the original sampling order.
pub(crate) const DIRECTIONS: [Vec3; 42] = [
    Vec3([0.000000, -0.000000, -1.000000]),
    Vec3([0.723608, -0.525725, -0.447219]),
    Vec3([-0.276388, -0.850649, -0.447219]),
    Vec3([-0.894426, -0.000000, -0.447216]),
    Vec3([-0.276388, 0.850649, -0.447220]),
    Vec3([0.723608, 0.525725, -0.447219]),
    Vec3([0.276388, -0.850649, 0.447220]),
    Vec3([-0.723608, -0.525725, 0.447219]),
    Vec3([-0.723608, 0.525725, 0.447219]),
    Vec3([0.276388, 0.850649, 0.447219]),
    Vec3([0.894426, 0.000000, 0.447216]),
    Vec3([-0.000000, 0.000000, 1.000000]),
    Vec3([0.425323, -0.309011, -0.850654]),
    Vec3([-0.162456, -0.499995, -0.850654]),
    Vec3([0.262869, -0.809012, -0.525738]),
    Vec3([0.425323, 0.309011, -0.850654]),
    Vec3([0.850648, -0.000000, -0.525736]),
    Vec3([-0.525730, -0.000000, -0.850652]),
    Vec3([-0.688190, -0.499997, -0.525736]),
    Vec3([-0.162456, 0.499995, -0.850654]),
    Vec3([-0.688190, 0.499997, -0.525736]),
    Vec3([0.262869, 0.809012, -0.525738]),
    Vec3([0.951058, 0.309013, 0.000000]),
    Vec3([0.951058, -0.309013, 0.000000]),
    Vec3([0.587786, -0.809017, 0.000000]),
    Vec3([0.000000, -1.000000, 0.000000]),
    Vec3([-0.587786, -0.809017, 0.000000]),
    Vec3([-0.951058, -0.309013, -0.000000]),
    Vec3([-0.951058, 0.309013, -0.000000]),
    Vec3([-0.587786, 0.809017, -0.000000]),
    Vec3([-0.000000, 1.000000, -0.000000]),
    Vec3([0.587786, 0.809017, -0.000000]),
    Vec3([0.688190, -0.499997, 0.525736]),
    Vec3([-0.262869, -0.809012, 0.525738]),
    Vec3([-0.850648, 0.000000, 0.525736]),
    Vec3([-0.262869, 0.809012, 0.525738]),
    Vec3([0.688190, 0.499997, 0.525736]),
    Vec3([0.525730, 0.000000, 0.850652]),
    Vec3([0.162456, -0.499995, 0.850654]),
    Vec3([-0.425323, -0.309011, 0.850654]),
    Vec3([-0.425323, 0.309011, 0.850654]),
    Vec3([0.162456, 0.499995, 0.850654]),
];

pub fn sampled_hull(
    preferred: &[Vec3],
    mut support: impl FnMut(Vec3) -> Option<Vec3>,
) -> Option<Hull> {
    let samples = DIRECTIONS
        .iter()
        .chain(preferred)
        .map(|&dir| support(dir))
        .collect::<Option<Vec<_>>>()?;
    convex_hull(&samples, HullOptions::default())
}

pub fn shape_hull(shape: super::shape::Shape) -> Option<Hull> {
    const BOX_AXES: [Vec3; 6] = [
        Vec3([1., 0., 0.]),
        Vec3([-1., 0., 0.]),
        Vec3([0., 1., 0.]),
        Vec3([0., -1., 0.]),
        Vec3([0., 0., 1.]),
        Vec3([0., 0., -1.]),
    ];
    let preferred: &[Vec3] = match shape {
        super::shape::Shape::Box { .. } => &BOX_AXES,
        _ => &[],
    };
    sampled_hull(preferred, |dir| shape.supporting_vertex(dir))
}
