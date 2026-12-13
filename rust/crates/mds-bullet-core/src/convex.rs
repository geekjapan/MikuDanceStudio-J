//! Altered Rust translation of Bullet 2.75 convex shapes.
//! See mds-bullet/src/core/mod.rs for the Bullet zlib notice.
use crate::{
    geometry::{sampled_hull, Hull},
    math::{Transform, Vec3},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}
impl Axis {
    fn indices(self) -> [usize; 3] {
        match self {
            Self::X => [1, 0, 2],
            Self::Y => [0, 1, 2],
            Self::Z => [0, 2, 1],
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Convex<'a> {
    Box2d {
        half: Vec3,
    },
    Cylinder {
        half: Vec3,
        axis: Axis,
    },
    Cone {
        radius: f32,
        height: f32,
        axis: Axis,
    },
    Capsule {
        radius: f32,
        height: f32,
        axis: Axis,
    },
    Sphere(f32),
    MultiSphere {
        balls: &'a [(Vec3, f32)],
        scale: Vec3,
    },
    Hull {
        points: &'a [Vec3],
        scale: Vec3,
    },
    PointCloud {
        points: &'a [Vec3],
        scale: Vec3,
    },
    Triangle([Vec3; 3]),
    Simplex(&'a [Vec3]),
    Uniform(&'a Self, f32),
    Flat(&'a Self),
    Minkowski {
        a: &'a Self,
        ta: Transform,
        b: &'a Self,
        tb: Transform,
    },
}

const MARGIN: f32 = 0.04;
const X: Vec3 = Vec3([1., 0., 0.]);
fn along(i: usize, length: f32) -> Vec3 {
    let mut v = Vec3::ZERO;
    v.0[i] = length;
    v
}
fn mul(a: Vec3, b: Vec3) -> Vec3 {
    Vec3(std::array::from_fn(|i| a.0[i] * b.0[i]))
}
fn best(dir: Vec3, vs: impl Iterator<Item = Vec3>) -> Vec3 {
    let mut value = Vec3::ZERO;
    let mut score = -1e18;
    for p in vs {
        let d = dir.dot(p);
        if d > score {
            value = p;
            score = d;
        }
    }
    value
}
fn unit(d: Vec3, limit: f32) -> Vec3 {
    if d.length2() < limit {
        X
    } else {
        d.normalize()
    }
}
fn extents(t: Transform, half: Vec3) -> Vec3 {
    Vec3(t.basis.0.map(|row| Vec3(row.map(f32::abs)).dot(half)))
}
fn signs(half: Vec3, d: Vec3) -> Vec3 {
    Vec3(std::array::from_fn(|i| {
        if d.0[i] < 0. {
            -half.0[i]
        } else {
            half.0[i]
        }
    }))
}
fn radial(dir: Vec3, axis: Axis, radius: f32, hh: f32, cone: bool) -> Vec3 {
    let [x, y, z] = axis.indices();
    let v = dir.0;
    let mut p = Vec3::ZERO;
    if cone && v[y] > dir.length() * (radius / (radius * radius + (2. * hh) * (2. * hh)).sqrt()) {
        return along(y, hh);
    }
    p.0[y] = if cone || v[y] < 0. { -hh } else { hh };
    let s = (v[x] * v[x] + v[z] * v[z]).sqrt();
    if s > if cone { f32::EPSILON } else { 0. } {
        let scale = radius / s;
        p.0[x] = v[x] * scale;
        p.0[z] = v[z] * scale;
    } else if !cone {
        p.0[x] = radius;
    }
    p
}

impl Convex<'_> {
    pub fn margin(&self) -> f32 {
        match *self {
            Self::Sphere(r) => r,
            Self::Flat(s) => s.margin(),
            Self::Uniform(s, k) => s.margin() * k,
            Self::Minkowski { a, b, .. } => a.margin() + b.margin(),
            _ => MARGIN,
        }
    }
    pub fn support_without_margin(&self, dir: Vec3) -> Vec3 {
        self.support(dir, false)
    }
    pub fn batch_support(&self, directions: &[Vec3]) -> Vec<Vec3> {
        directions.iter().map(|&d| self.support(d, true)).collect()
    }
    pub(crate) fn support(&self, dir: Vec3, batch: bool) -> Vec3 {
        let direction = |limit| if batch { dir } else { unit(dir, limit) };
        match *self {
            Self::Box2d { half } => signs(half.sub(Vec3([MARGIN; 3])), dir),
            Self::Cylinder { half, axis } => {
                let [x, y, _] = axis.indices();
                radial(dir, axis, half.0[x] - MARGIN, half.0[y] - MARGIN, false)
            }
            Self::Cone {
                radius,
                height,
                axis,
            } => radial(dir, axis, radius, height * 0.5, true),
            Self::Sphere(_) => Vec3::ZERO,
            Self::Capsule {
                radius,
                height,
                axis,
            } => {
                let v = direction(0.0001);
                let end = along(axis.indices()[1], 0.5 * height);
                best(
                    v,
                    [end, end.negate()]
                        .into_iter()
                        .map(|p| p.add(v.scale(radius)).sub(v.scale(MARGIN))),
                )
            }
            Self::MultiSphere { balls, scale } => {
                let v = direction(f32::EPSILON * f32::EPSILON);
                best(
                    v,
                    balls
                        .iter()
                        .map(|&(p, r)| p.add(mul(v, scale).scale(r)).sub(v.scale(MARGIN))),
                )
            }
            Self::Hull { points, scale } | Self::PointCloud { points, scale } => {
                best(direction(0.0001), points.iter().map(|&p| mul(p, scale)))
            }
            Self::Triangle(t) => best(dir, t.into_iter()),
            Self::Simplex(v) => best(direction(0.0001), v.iter().copied()),
            Self::Flat(child) => child.support(dir, batch),
            Self::Uniform(child, scale) => child.support(dir, batch).scale(scale),
            Self::Minkowski { a, ta, b, tb } => {
                let sa = ta.apply(a.support_without_margin(ta.basis.transpose().apply(dir)));
                let sb =
                    tb.apply(b.support_without_margin(tb.basis.transpose().apply(dir.negate())));
                sa.sub(sb)
            }
        }
    }
    pub fn supporting_vertex(&self, dir: Vec3) -> Vec3 {
        match *self {
            Self::Box2d { half } => signs(half.sub(Vec3([MARGIN; 3])).add(Vec3([MARGIN; 3])), dir),
            Self::Flat(child) => child.supporting_vertex(dir),
            Self::Uniform(child, k) => child.supporting_vertex(dir).scale(k),
            _ => {
                let v = if dir.length2() < f32::EPSILON * f32::EPSILON {
                    Vec3([-1.; 3])
                } else {
                    dir
                };
                self.support_without_margin(dir)
                    .add(v.normalize().scale(self.margin()))
            }
        }
    }
    fn cached(&self) -> (Vec3, Vec3) {
        let side = |s: f32| {
            Vec3(std::array::from_fn(|i| {
                self.support(along(i, s), true).0[i] + s * self.margin()
            }))
        };
        (side(-1.), side(1.))
    }
    pub fn aabb(&self, t: Transform) -> (Vec3, Vec3) {
        let margin = Vec3([self.margin(); 3]);
        let mut center = t.origin;
        let half = match *self {
            Self::Flat(child) => return child.aabb(t),
            Self::Uniform(child, k) => {
                let (lo, hi) = child.aabb(t);
                center = hi.add(lo).scale(0.5);
                hi.sub(lo).scale(0.5).scale(k)
            }
            Self::Sphere(r) => Vec3([r; 3]),
            Self::Capsule {
                radius,
                height,
                axis,
            } => extents(
                t,
                Vec3([radius; 3])
                    .add(along(axis.indices()[1], height * 0.5))
                    .add(margin),
            ),
            Self::Cylinder { half, .. } | Self::Box2d { half } => {
                extents(t, half.sub(margin).add(margin))
            }
            Self::Hull { .. }
            | Self::PointCloud { .. }
            | Self::Simplex(_)
            | Self::MultiSphere { .. } => {
                let (lo, hi) = self.cached();
                center = t.apply(hi.add(lo).scale(0.5));
                extents(t, hi.sub(lo).scale(0.5).add(margin))
            }
            _ => {
                let side = |s: f32| {
                    Vec3(std::array::from_fn(|i| {
                        t.apply(self.supporting_vertex(t.basis.transpose().apply(along(i, s))))
                            .0[i]
                            + s * self.margin()
                    }))
                };
                return (side(-1.), side(1.));
            }
        };
        (center.sub(half), center.add(half))
    }
    pub fn inertia(&self, mass: f32) -> Vec3 {
        let mut k = mass * 0.08333333;
        let half = match *self {
            Self::Flat(child) => return child.inertia(mass),
            Self::Uniform(child, scale) => return child.inertia(mass).scale(scale),
            Self::Minkowski { .. } | Self::Triangle(_) => return Vec3::ZERO,
            Self::Sphere(r) => return Vec3([0.4 * mass * r * r; 3]),
            Self::Cylinder { half, .. } | Self::Box2d { half } => {
                k = mass / 12.;
                half.sub(Vec3([MARGIN; 3])).add(Vec3([MARGIN; 3]))
            }
            Self::MultiSphere { .. } => {
                k = mass / 12.;
                let (lo, hi) = self.cached();
                hi.sub(lo).scale(0.5)
            }
            Self::Capsule { .. } => {
                let (lo, hi) = self.aabb(Transform::IDENTITY);
                hi.sub(lo).scale(0.5)
            }
            _ => {
                let (lo, hi) = self.aabb(Transform::IDENTITY);
                hi.sub(lo).scale(0.5).add(Vec3([self.margin(); 3]))
            }
        };
        let [x, y, z] = half.scale(2.).0.map(|a| a * a);
        Vec3([k * (y + z), k * (x + z), k * (x + y)])
    }
    pub fn hull(&self) -> Option<Hull> {
        let (directions, count) = crate::narrowphase::Collider::Convex(*self).preferred();
        sampled_hull(&directions[..count], |d| Some(self.supporting_vertex(d)))
    }
}

/// btBoxShape と btBox2dShape のマージンを除いた多面体。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxFeatures {
    pub half: Vec3,
}

impl crate::shape::Shape {
    pub fn box_features(self) -> Option<BoxFeatures> {
        match self {
            Self::Box {
                half_extents_without_margin: half,
            } => Some(BoxFeatures { half }),
            _ => None,
        }
    }
}

impl BoxFeatures {
    fn from_2d(half: Vec3) -> Self {
        Self {
            half: half.sub(Vec3([MARGIN; 3])),
        }
    }

    pub fn vertex(self, i: usize) -> Option<Vec3> {
        (i < 8).then(|| {
            Vec3(std::array::from_fn(|axis| {
                let h = self.half.0[axis];
                let bit = ((i >> axis) & 1) as f32;
                h * (1. - bit) - h * bit
            }))
        })
    }

    pub fn edge(self, i: usize) -> Option<[Vec3; 2]> {
        let &[a, b] = [
            [0, 1],
            [0, 2],
            [1, 3],
            [2, 3],
            [0, 4],
            [1, 5],
            [2, 6],
            [3, 7],
            [4, 5],
            [4, 6],
            [5, 7],
            [6, 7],
        ]
        .get(i)?;
        Some([self.vertex(a)?, self.vertex(b)?])
    }

    pub fn plane(self, i: usize) -> Option<crate::geometry::Plane> {
        (i < 6).then(|| crate::geometry::Plane {
            normal: along(i / 2, if i.is_multiple_of(2) { 1. } else { -1. }),
            offset: -self.half.0[i / 2],
        })
    }

    pub fn inside(self, p: Vec3, tolerance: f32) -> bool {
        (0..3).all(|i| p.0[i].abs() <= self.half.0[i] + tolerance)
    }
}

impl Convex<'_> {
    pub fn vertex(&self, i: usize) -> Option<Vec3> {
        match *self {
            Self::Box2d { half } => BoxFeatures::from_2d(half).vertex(i),
            Self::Triangle(v) => v.get(i).copied(),
            Self::Simplex(v) => v.get(i).copied(),
            Self::Hull { points, scale } | Self::PointCloud { points, scale } => {
                points.get(i).map(|&v| mul(v, scale))
            }
            _ => None,
        }
    }
    pub fn edge(&self, i: usize) -> Option<[Vec3; 2]> {
        let [a, b] = match *self {
            Self::Box2d { half } => return BoxFeatures::from_2d(half).edge(i),
            Self::Simplex(v) if v.len() <= 4 => {
                *[[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]].get(i)?
            }
            Self::Hull { points, .. } if i < points.len() => [i, (i + 1) % points.len()],
            Self::Triangle(_) if i < 3 => [i, (i + 1) % 3],
            _ => return None,
        };
        Some([self.vertex(a)?, self.vertex(b)?])
    }
    pub fn plane(&self, i: usize) -> Option<crate::geometry::Plane> {
        let (normal, offset) = match *self {
            Self::Box2d { half } => return BoxFeatures::from_2d(half).plane(i),
            Self::Triangle([a, b, c]) if i == 0 => {
                let normal = b.sub(a).cross(c.sub(a)).normalize();
                (normal, -normal.dot(a))
            }
            _ => return None,
        };
        Some(crate::geometry::Plane { normal, offset })
    }
    pub fn inside(&self, p: Vec3, tolerance: f32) -> bool {
        match *self {
            Self::Box2d { half } => BoxFeatures::from_2d(half).inside(p, tolerance),
            Self::Triangle(_) => {
                let plane = self.plane(0).unwrap();
                plane.distance(p).abs() <= tolerance
                    && (0..3).all(|i| {
                        let [a, b] = self.edge(i).unwrap();
                        let n = b.sub(a).cross(plane.normal).normalize();
                        p.dot(n) - a.dot(n) >= -tolerance
                    })
            }
            _ => false,
        }
    }
}
