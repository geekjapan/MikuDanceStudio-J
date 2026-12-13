//! Altered Rust translation of Bullet 2.75 mesh, terrain and compound shapes.
//! See mds-bullet/src/core/mod.rs for the Bullet zlib notice.
use crate::{
    convex::{Axis, Convex},
    dbvt::{Aabb, Dbvt, DbvtPolicy},
    math::{Basis, Transform, Vec3},
    pair_cache::ProxyKey,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    pub points: [Vec3; 3],
    pub part: usize,
    pub index: usize,
}
impl Triangle {
    pub fn bounds(&self) -> Aabb {
        let [a, b, c] = self.points;
        Aabb { min: a, max: a }
            .merge(Aabb { min: b, max: b })
            .merge(Aabb { min: c, max: c })
    }
}
fn scaled(p: Vec3, s: Vec3) -> Vec3 {
    Vec3(std::array::from_fn(|i| p.0[i] * s.0[i]))
}
fn transform_bounds(center: Vec3, half: Vec3, t: Transform, margin: f32) -> Aabb {
    let c = t.apply(center);
    let e = Vec3(
        t.basis
            .0
            .map(|row| Vec3(row.map(f32::abs)).dot(half) + margin),
    );
    Aabb {
        min: c.sub(e),
        max: c.add(e),
    }
}
fn overlaps(a: Aabb, b: Aabb) -> bool {
    (0..3).all(|i| a.min.0[i] <= b.max.0[i] && a.max.0[i] >= b.min.0[i])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub friction: f32,
    pub restitution: f32,
}

#[derive(Clone, Debug, Default)]
pub struct MeshPart {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<[usize; 3]>,
    pub materials: Vec<Material>,
    pub material_indices: Vec<usize>,
}
impl MeshPart {
    pub fn add_triangle(&mut self, points: [Vec3; 3], weld_distance_squared: Option<f32>) {
        let ids = points.map(|p| {
            if let Some(d) = weld_distance_squared {
                if let Some(i) = self.vertices.iter().position(|v| v.sub(p).length2() <= d) {
                    return i;
                }
            }
            let id = self.vertices.len();
            self.vertices.push(p);
            id
        });
        self.indices.push(ids);
    }
    pub fn material(&self, index: usize) -> Option<Material> {
        self.materials
            .get(*self.material_indices.get(index)?)
            .copied()
    }
}

#[derive(Clone, Copy)]
pub enum VertexBuffer<'a> {
    Float(&'a [f32]),
    Double(&'a [f64]),
}
#[derive(Clone, Copy)]
pub enum IndexBuffer<'a> {
    Short(&'a [u16]),
    Int(&'a [u32]),
}
impl MeshPart {
    /// Strides are in scalar elements. The final record may omit its padding.
    pub fn from_strided(
        vertices: VertexBuffer<'_>,
        vertex_stride: usize,
        indices: IndexBuffer<'_>,
        index_stride: usize,
    ) -> Option<Self> {
        if vertex_stride < 3 || index_stride < 3 {
            return None;
        }
        let mut mesh = Self::default();
        macro_rules! unpack {
            ($v:expr,$stride:expr,$out:expr,$cast:expr) => {{
                for row in $v.chunks($stride) {
                    let [a, b, c, ..] = row else { return None };
                    $out.push($cast([*a, *b, *c]));
                }
            }};
        }
        match vertices {
            VertexBuffer::Float(v) => unpack!(v, vertex_stride, mesh.vertices, Vec3),
            VertexBuffer::Double(v) => {
                unpack!(v, vertex_stride, mesh.vertices, |p: [f64; 3]| Vec3(
                    p.map(|x| x as f32)
                ))
            }
        }
        match indices {
            IndexBuffer::Short(v) => unpack!(v, index_stride, mesh.indices, |p: [u16; 3]| p
                .map(usize::from)),
            IndexBuffer::Int(v) => unpack!(v, index_stride, mesh.indices, |p: [u32; 3]| p
                .map(|x| x as usize)),
        }
        mesh.indices
            .iter()
            .flatten()
            .all(|&i| i < mesh.vertices.len())
            .then_some(mesh)
    }
}

#[derive(Clone, Debug)]
pub struct Mesh {
    pub parts: Vec<MeshPart>,
    pub scale: Vec3,
}
impl Default for Mesh {
    fn default() -> Self {
        Self {
            parts: Vec::new(),
            scale: Vec3([1.; 3]),
        }
    }
}
impl Mesh {
    pub fn triangle(&self, part: usize, index: usize) -> Option<Triangle> {
        let p = self.parts.get(part)?;
        let ids = p.indices.get(index)?;
        let mut points = [Vec3::ZERO; 3];
        for (v, &i) in points.iter_mut().zip(ids) {
            *v = scaled(*p.vertices.get(i)?, self.scale);
        }
        Some(Triangle {
            points,
            part,
            index,
        })
    }
    pub fn triangles(&self) -> impl Iterator<Item = Triangle> + '_ {
        self.parts.iter().enumerate().flat_map(move |(part, p)| {
            (0..p.indices.len()).filter_map(move |i| self.triangle(part, i))
        })
    }
    pub fn bounds(&self) -> Option<Aabb> {
        self.triangles().map(|tri| tri.bounds()).reduce(Aabb::merge)
    }
    pub fn process(&self, bounds: Aabb, mut visit: impl FnMut(Triangle)) {
        for t in self.triangles() {
            if overlaps(t.bounds(), bounds) {
                visit(t);
            }
        }
    }
    pub fn supporting_vertex(&self, dir: Vec3) -> Option<Vec3> {
        let d = if dir.length2() < 0.0001 {
            Vec3([1., 0., 0.])
        } else {
            dir.normalize()
        };
        self.triangles()
            .flat_map(|t| t.points)
            .reduce(|a, b| if d.dot(b) > d.dot(a) { b } else { a })
    }
    pub fn principal_axes(&self) -> Option<(Transform, Vec3, f32)> {
        let mut triangles = self.triangles();
        let origin = triangles.next()?.points[0];
        let mut volume = 0.;
        let mut sum = Vec3::ZERO;
        for t in triangles {
            let [a, b, c] = t.points;
            let v = a.sub(origin).dot(b.sub(origin).cross(c.sub(origin))).abs();
            sum = sum.add(a.add(b).add(c).add(origin).scale(0.25 * v));
            volume += v;
        }
        if volume <= 0. {
            return None;
        }
        let center = sum.scale(1. / volume);
        volume *= 1. / 6.;
        let mut tensor = [[0.; 3]; 3];
        for tri in self.triangles() {
            let [a, b, c] = tri.points.map(|p| p.sub(center));
            let w = -a.dot(b.cross(c)).abs() * (1. / 6.);
            let [a, b, c] = [a.0, b.0, c.0];
            let mut t = [[0.; 3]; 3];
            for j in 0..3 {
                for k in 0..=j {
                    t[j][k] = w
                        * (0.1 * (a[j] * a[k] + b[j] * b[k] + c[j] * c[k])
                            + 0.05
                                * (a[j] * b[k]
                                    + a[k] * b[j]
                                    + a[j] * c[k]
                                    + a[k] * c[j]
                                    + b[j] * c[k]
                                    + b[k] * c[j]));
                    t[k][j] = t[j][k];
                }
            }
            let diag = [-t[0][0], -t[1][1], -t[2][2]];
            for j in 0..3 {
                t[j][j] = diag[(j + 1) % 3] + diag[(j + 2) % 3];
                tensor[j] = Vec3(tensor[j]).add(Vec3(t[j])).0;
            }
        }
        let (basis, values) = diagonalize(tensor, 0.00001, 20);
        Some((
            Transform {
                origin: center,
                basis,
            },
            values.scale(1. / volume),
            volume,
        ))
    }
}

pub fn diagonalize(mut m: [[f32; 3]; 3], threshold: f32, steps: usize) -> (Basis, Vec3) {
    let mut rot = Basis::IDENTITY;
    for _ in 0..steps {
        let mut p = 0;
        let mut q = 1;
        let mut r = 2;
        if m[0][2].abs() > m[p][q].abs() {
            q = 2;
            r = 1;
        }
        if m[1][2].abs() > m[p][q].abs() {
            p = 1;
            q = 2;
            r = 0;
        }
        let v = m[p][q];
        let cutoff = threshold * (m[0][0].abs() + m[1][1].abs() + m[2][2].abs());
        if v.abs() <= f32::EPSILON * cutoff {
            break;
        }
        let theta = (m[q][q] - m[p][p]) / (2. * v);
        let sq = theta * theta;
        let (t, c) = if sq * sq < 10. / f32::EPSILON {
            let root = (1. + sq).sqrt();
            let t = 1.
                / if theta >= 0. {
                    theta + root
                } else {
                    theta - root
                };
            (t, 1. / (1. + t * t).sqrt())
        } else {
            let t = 1. / (theta * (2. + 0.5 / sq));
            (t, 1. - 0.5 * t * t)
        };
        let s = c * t;
        m[p][q] = 0.;
        m[q][p] = 0.;
        m[p][p] -= t * v;
        m[q][q] += t * v;
        let rotate = |row: &mut [f32; 3]| {
            let (a, b) = (row[p], row[q]);
            row[p] = c * a - s * b;
            row[q] = c * b + s * a;
        };
        rotate(&mut m[r]);
        m[p][r] = m[r][p];
        m[q][r] = m[r][q];
        for row in &mut rot.0 {
            rotate(row);
        }
        if v.abs() <= cutoff {
            break;
        }
    }
    (rot, Vec3([m[0][0], m[1][1], m[2][2]]))
}

#[derive(Clone, Copy, Debug)]
pub enum Heights<'a> {
    Float(&'a [f32]),
    Unsigned(&'a [u8], f32),
    Short(&'a [i16], f32),
}
pub struct Terrain<'a> {
    samples: Heights<'a>,
    size: [usize; 2],
    origin: Vec3,
    span: Vec3,
    axes: [usize; 3],
    pub flip: bool,
    pub diamond: bool,
    pub scaling: Vec3,
    pub margin: f32,
}
impl<'a> Terrain<'a> {
    pub fn new(
        samples: Heights<'a>,
        size: [usize; 2],
        height_range: [f32; 2],
        up: Axis,
    ) -> Option<Self> {
        let n = match samples {
            Heights::Float(v) => v.len(),
            Heights::Unsigned(v, _) => v.len(),
            Heights::Short(v, _) => v.len(),
        };
        let [w, h] = size;
        let [lo, hi] = height_range;
        if w < 2 || h < 2 || w.checked_mul(h)? != n || lo > hi {
            return None;
        }
        let axes = match up {
            Axis::X => [1, 2, 0],
            Axis::Y => [0, 2, 1],
            Axis::Z => [0, 1, 2],
        };
        let [x, y, z] = axes;
        let mut span = Vec3::ZERO;
        span.0[x] = (w - 1) as f32;
        span.0[y] = (h - 1) as f32;
        span.0[z] = hi - lo;
        let mut origin = span.scale(0.5);
        origin.0[z] = (hi + lo) * 0.5;
        Some(Self {
            samples,
            size,
            origin,
            span,
            axes,
            flip: false,
            diamond: false,
            scaling: Vec3([1.; 3]),
            margin: 0.,
        })
    }
    pub fn vertex(&self, i: usize, j: usize) -> Option<Vec3> {
        if i >= self.size[0] || j >= self.size[1] {
            return None;
        }
        let k = j * self.size[0] + i;
        let value = match self.samples {
            Heights::Float(v) => v[k],
            Heights::Unsigned(v, s) => v[k] as f32 * s,
            Heights::Short(v, s) => v[k] as f32 * s,
        };
        let [x, y, z] = self.axes;
        let mut p = Vec3::ZERO;
        p.0[x] = i as f32;
        p.0[y] = j as f32;
        p.0[z] = value;
        Some(scaled(p.sub(self.origin), self.scaling))
    }
    pub fn bounds(&self, t: Transform) -> Aabb {
        transform_bounds(
            Vec3::ZERO,
            scaled(self.span, self.scaling).scale(0.5),
            t,
            self.margin,
        )
    }
    pub fn process(&self, bounds: Aabb, mut visit: impl FnMut(Triangle)) {
        let range = |axis: usize, limit: usize| {
            let inv = 1. / self.scaling.0[axis];
            let to_index = |p: Vec3| {
                ((p.0[axis] * inv + self.origin.0[axis]).clamp(0., self.span.0[axis]) + 0.5)
                    as usize
            };
            to_index(bounds.min).saturating_sub(1)..(to_index(bounds.max) + 1).min(limit - 1)
        };
        for j in range(self.axes[1], self.size[1]) {
            for i in range(self.axes[0], self.size[0]) {
                let [a, b, c, d] = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)]
                    .map(|(x, y)| self.vertex(x, y).unwrap());
                let pair = if self.flip || (self.diamond && (i + j).is_multiple_of(2)) {
                    [[a, b, d], [a, d, c]]
                } else {
                    [[a, c, b], [b, c, d]]
                };
                for points in pair {
                    visit(Triangle {
                        points,
                        part: i,
                        index: j,
                    });
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum CompoundChild<'a> {
    Convex(Convex<'a>),
    Compound(&'a Compound<'a>),
}
impl CompoundChild<'_> {
    fn bounds(self, t: Transform) -> Aabb {
        match self {
            Self::Convex(c) => {
                let (min, max) = c.aabb(t);
                Aabb { min, max }
            }
            Self::Compound(c) => c.bounds(t),
        }
    }
    pub(crate) fn inertia(self, mass: f32) -> Vec3 {
        match self {
            Self::Convex(c) => c.inertia(mass),
            Self::Compound(c) => c.inertia(mass),
        }
    }
}

pub struct Compound<'a> {
    members: Vec<(Transform, CompoundChild<'a>)>,
    first_leaf: Vec<usize>,
    tree: Option<Dbvt>,
    revision: u64,
    children: Vec<(Transform, Convex<'a>)>,
    pub margin: f32,
}
impl Default for Compound<'_> {
    fn default() -> Self {
        Self::new(Some(DbvtPolicy::GenericReference))
    }
}

impl<'a> Compound<'a> {
    pub fn new(policy: Option<DbvtPolicy>) -> Self {
        Self {
            tree: policy.map(Dbvt::new),
            members: Vec::new(),
            first_leaf: Vec::new(),
            revision: 0,
            children: Vec::new(),
            margin: 0.,
        }
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// 末端形状の通し番号を返す。DBVT のキーは直下の子の番号。
    pub fn process(&self, bounds: Aabb, mut visit: impl FnMut(usize)) {
        if let Some(tree) = &self.tree {
            tree.collide_volume(bounds, |key| {
                let i = key.0 as usize;
                let end = self
                    .first_leaf
                    .get(i + 1)
                    .copied()
                    .unwrap_or(self.children.len());
                for leaf in self.first_leaf[i]..end {
                    visit(leaf);
                }
            });
        } else {
            for i in 0..self.children.len() {
                visit(i);
            }
        }
    }

    /// 衝突判定用にルート座標に展開した末端形状。
    pub fn children(&self) -> &[(Transform, Convex<'a>)] {
        &self.children
    }

    /// 直下の子。更新・削除・主慣性軸計算にはこの順序を使う。
    pub fn members(&self) -> &[(Transform, CompoundChild<'a>)] {
        &self.members
    }

    pub fn add_child(&mut self, t: Transform, shape: Convex<'a>) -> usize {
        self.add_member(t, CompoundChild::Convex(shape))
    }
    pub fn add_compound(&mut self, t: Transform, child: &'a Compound<'a>) -> usize {
        self.add_member(t, CompoundChild::Compound(child))
    }

    fn append_leaves(&mut self, t: Transform, child: CompoundChild<'a>) {
        self.first_leaf.push(self.children.len());
        match child {
            CompoundChild::Convex(c) => self.children.push((t, c)),
            CompoundChild::Compound(c) => self.children.extend(
                c.children()
                    .iter()
                    .map(|&(local, s)| (t.multiply(local), s)),
            ),
        }
    }
    fn rebuild_leaves(&mut self) {
        self.children.clear();
        self.first_leaf.clear();
        for i in 0..self.members.len() {
            let (t, s) = self.members[i];
            self.append_leaves(t, s);
        }
    }
    fn add_member(&mut self, t: Transform, child: CompoundChild<'a>) -> usize {
        let i = self.members.len();
        if let Some(tree) = &mut self.tree {
            tree.insert(ProxyKey(i as u32), child.bounds(t));
        }
        self.revision += 1;
        self.members.push((t, child));
        self.append_leaves(t, child);
        i
    }
    pub fn update_child(&mut self, i: usize, t: Transform) -> Option<()> {
        let child = self.members.get_mut(i)?;
        child.0 = t;
        if let Some(tree) = &mut self.tree {
            tree.update(ProxyKey(i as u32), child.1.bounds(t));
        }
        self.rebuild_leaves();
        Some(())
    }
    pub fn remove_child(&mut self, i: usize) -> Option<(Transform, CompoundChild<'a>)> {
        self.members.get(i)?;
        let old = self.members.swap_remove(i);
        if let Some(tree) = &mut self.tree {
            tree.remove(ProxyKey(i as u32));
            if let Some(&(t, shape)) = self.members.get(i) {
                tree.remove(ProxyKey(self.members.len() as u32));
                tree.insert(ProxyKey(i as u32), shape.bounds(t));
            }
        }
        self.rebuild_leaves();
        self.revision += 1;
        Some(old)
    }
    pub fn bounds(&self, t: Transform) -> Aabb {
        let local = self
            .members
            .iter()
            .map(|(t, s)| s.bounds(*t))
            .reduce(Aabb::merge);
        let Some(Aabb { min, max }) = local else {
            return transform_bounds(Vec3::ZERO, Vec3::ZERO, t, self.margin);
        };
        transform_bounds(
            min.add(max).scale(0.5),
            max.sub(min).scale(0.5),
            t,
            self.margin,
        )
    }
    pub fn inertia(&self, mass: f32) -> Vec3 {
        let b = self.bounds(Transform::IDENTITY);
        let [x, y, z] = b.max.sub(b.min).0.map(|x| x * x);
        Vec3([y + z, x + z, x + y]).scale(mass / 12.)
    }
    pub fn principal_axes(&self, masses: &[f32]) -> Option<(Transform, Vec3)> {
        let total = masses.iter().sum::<f32>();
        if masses.len() != self.members.len() || total <= 0. || !total.is_finite() {
            return None;
        }
        let pairs = self.members.iter().zip(masses);
        let origin = pairs
            .clone()
            .fold(Vec3::ZERO, |sum, ((t, _), &m)| sum.add(t.origin.scale(m)))
            .scale(1. / total);
        let mut tensor = [[0.; 3]; 3];
        for ((t, s), &mass) in pairs {
            let offset = t.origin.sub(origin);
            let inertia = s.inertia(mass);
            let mut j = t.basis.transpose();
            for (row, k) in j.0.iter_mut().zip(inertia.0) {
                *row = Vec3(*row).scale(k).0;
            }
            let rotated = t.basis.multiply(j);
            for (i, row) in tensor.iter_mut().enumerate() {
                let mut point = Vec3::ZERO;
                point.0[i] = offset.length2();
                point = point.add(offset.scale(-offset.0[i]));
                *row = Vec3(*row).add(Vec3(rotated.0[i])).add(point.scale(mass)).0;
            }
        }
        let (basis, i) = diagonalize(tensor, 0.00001, 20);
        Some((Transform { basis, origin }, i))
    }
}

/// Own the topology so a leaf cannot become stale through an external mutation.
pub struct BvhMesh {
    mesh: Mesh,
    tree: crate::bvh::OptimizedBvh,
    local: Aabb,
    pub margin: f32,
}
fn scale_bounds(b: Aabb, s: Vec3) -> Aabb {
    let a = scaled(b.min, s);
    let z = scaled(b.max, s);
    Aabb { min: a, max: a }.merge(Aabb { min: z, max: z })
}
impl BvhMesh {
    pub fn build(mesh: Mesh, quantized: bool) -> Option<Self> {
        let (tree, local) = Self::build_tree(&mesh, quantized)?;
        Some(Self {
            mesh,
            tree,
            local,
            margin: 0.,
        })
    }
    fn build_tree(mesh: &Mesh, quantized: bool) -> Option<(crate::bvh::OptimizedBvh, Aabb)> {
        use crate::bvh::{BvhLeaf, OptimizedBvh};
        let mut leaves = Vec::new();
        for (part, p) in mesh.parts.iter().enumerate() {
            for index in 0..p.indices.len() {
                if quantized && (part >= 1024 || index >= 1 << 21) {
                    return None;
                }
                let bounds = mesh.triangle(part, index)?.bounds();
                leaves.push(BvhLeaf {
                    bounds,
                    part: i32::try_from(part).ok()?,
                    index: i32::try_from(index).ok()?,
                });
            }
        }
        let local = leaves.iter().map(|l| l.bounds).reduce(Aabb::merge)?;
        let tree = OptimizedBvh::build(&leaves, quantized, local);
        Some((tree, local))
    }
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }
    pub fn tree(&self) -> &crate::bvh::OptimizedBvh {
        &self.tree
    }
    pub fn update_vertices(&mut self, part: usize, vertices: &[Vec3]) -> Option<()> {
        let p = self.mesh.parts.get_mut(part)?;
        if vertices.len() != p.vertices.len() {
            return None;
        }
        p.vertices.copy_from_slice(vertices);
        if self.tree.is_quantized() {
            self.local = self.mesh.bounds()?;
            let mesh = &self.mesh;
            self.tree.refit(self.local, |p, i| {
                mesh.triangle(p as usize, i as usize)
                    .expect("validated leaf")
                    .bounds()
            });
        } else {
            (self.tree, self.local) = Self::build_tree(&self.mesh, false)?;
        }
        Some(())
    }
    fn triangle(&self, p: i32, i: i32) -> Triangle {
        self.mesh
            .triangle(p as usize, i as usize)
            .expect("validated leaf")
    }
    pub fn bounds(&self, scale: Vec3, t: Transform) -> Aabb {
        let Aabb { min, max } = scale_bounds(self.local, scale);
        transform_bounds(
            max.add(min).scale(0.5),
            max.sub(min).scale(0.5).add(Vec3([self.margin; 3])),
            t,
            0.,
        )
    }
    pub fn process(&self, bounds: Aabb, scale: Vec3, mut visit: impl FnMut(Triangle)) {
        if scale.0.contains(&0.) {
            return;
        }
        let query = scale_bounds(bounds, Vec3(scale.0.map(f32::recip)));
        self.tree.aabb_test(query, |p, i| {
            let mut tri = self.triangle(p, i);
            tri.points = tri.points.map(|v| scaled(v, scale));
            visit(tri)
        });
    }
    pub fn ray_test(&self, from: Vec3, to: Vec3, mut visit: impl FnMut(Triangle)) {
        self.tree
            .ray_test(from, to, |p, i| visit(self.triangle(p, i)));
    }
    pub fn box_cast(&self, from: Vec3, to: Vec3, extents: Aabb, mut visit: impl FnMut(Triangle)) {
        self.tree
            .box_cast(from, to, extents, |p, i| visit(self.triangle(p, i)));
    }
}
