//! Altered Rust translation of GImpact's gim_tri_collision.cpp,
//! gim_tri_collision.h and gim_basic_geometry_operations.h.
//! See gimpact.rs for the retained GImpact zlib notice.

use super::{clip_polygon, expand, Face, Patch, Plane};
use crate::dbvt::{Aabb, DbvtPolicy};
use crate::math::{Basis, Transform, Vec3};

const EPS: f32 = f32::EPSILON;
const DIR_EPS: f32 = 1e-7;

/// GIM_INV_SQRT は単精度でニュートン法を一度だけ行う。
pub fn inverse_sqrt(x: f32) -> f32 {
    if x <= 1e-7 {
        return f32::MAX;
    }
    let y = f32::from_bits(0x5f3759df_u32.wrapping_sub(x.to_bits() >> 1));
    y * (1.5 - (x * 0.5 * y * y))
}
fn normalized(v: Vec3) -> Vec3 {
    let inv = inverse_sqrt(v.length2());
    if inv < f32::MAX {
        v.scale(inv)
    } else {
        v
    }
}

/// GIM_SWAP_NUMBERS の途中の丸めを含む。
pub(super) fn swapped(x: f32, y: f32) -> (f32, f32) {
    let sum = x + y;
    let first = sum - y;
    (sum - first, first)
}

fn plane(p: Vec3, normal: Vec3) -> Plane {
    Plane {
        normal,
        constant: p.dot(normal),
        margin: 0.,
    }
}

fn edge_plane(a: Vec3, b: Vec3, n: Vec3) -> Plane {
    plane(a, normalized(b.sub(a).cross(n)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub point: Vec3,
    pub normal: Vec3,
    pub parameter: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    Back,
    Crossing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClippedSegment {
    pub side: Side,
    /// 同じ側なら近い端点、交差なら背面にある端点の添字。
    pub endpoint: usize,
    pub points: [Vec3; 2],
}

impl Plane {
    pub fn signed_distance(&self, point: Vec3) -> f32 {
        self.normal.dot(point) - self.constant
    }
    /// PROJECT_POINT_PLANE は単位法線を前提とする。
    pub fn project(&self, point: Vec3) -> Vec3 {
        self.normal.scale(-self.signed_distance(point)).add(point)
    }
    pub fn clip_segment(&self, [a, b]: [Vec3; 2]) -> ClippedSegment {
        let (x, y) = (self.signed_distance(a), self.signed_distance(b));
        let (side, index) = if x > -EPS && y > -EPS {
            (Side::Front, usize::from(x >= y))
        } else if x < EPS && y < EPS {
            (Side::Back, usize::from(x <= y))
        } else {
            let d = b.sub(a);
            let dot = d.dot(self.normal);
            let point = d.scale(-x / dot).add(a);
            let endpoint = usize::from(x >= dot);
            return ClippedSegment {
                side: Side::Crossing,
                endpoint,
                points: [point, [a, b][endpoint]],
            };
        };
        ClippedSegment {
            side,
            endpoint: index,
            points: if index == 0 { [a, b] } else { [b, a] },
        }
    }
    /// RAY_PLANE_COLLISION は正の内積だけを受け付け、負のパラメータも返す。
    pub fn ray_intersection(&self, origin: Vec3, dir: Vec3) -> Option<(Vec3, f32)> {
        let dot = self.normal.dot(dir);
        if dot < DIR_EPS {
            return None;
        }
        let t = -self.signed_distance(origin) / dot;
        Some((origin.add(dir.scale(t)), t))
    }
    pub fn line_intersection(
        &self,
        origin: Vec3,
        dir: Vec3,
        range: [f32; 2],
    ) -> Option<(Side, Vec3, f32)> {
        let dot = self.normal.dot(dir);
        if dot.abs() < DIR_EPS {
            return None;
        }
        let distance = self.signed_distance(origin);
        let t = -distance / dot;
        if t < range[0] || t > range[1] {
            return None;
        }
        Some((
            if distance < 0. {
                Side::Back
            } else {
                Side::Front
            },
            origin.add(dir.scale(t)),
            t,
        ))
    }
    /// 交線の原点および正規化前の方向。
    pub fn intersect_plane(&self, other: &Self) -> Option<(Vec3, Vec3)> {
        let d = self.normal.cross(other.normal);
        let denom = d.length2();
        if denom < EPS {
            return None;
        }
        let n = other
            .normal
            .scale(self.constant)
            .sub(self.normal.scale(other.constant));
        Some((Vec3(n.cross(d).0.map(|x| x / denom)), d))
    }
}

/// SORT_3_INDICES と同じ添字順を同値の場合にも保つ。
pub fn sort_three_indices<T: PartialOrd>(values: [T; 3]) -> [usize; 3] {
    let min = if values[0] < values[1] { 0 } else { 1 };
    let first = if values[min] < values[2] { min } else { 2 };
    let i = (first + 1) % 3;
    let j = (i + 1) % 3;
    if values[i] < values[j] {
        [first, i, j]
    } else {
        [first, j, i]
    }
}

pub fn point_in_hull(point: Vec3, planes: &[Plane]) -> bool {
    planes.iter().all(|p| p.signed_distance(point) <= 0.)
}

pub fn closest_point(point: Vec3, [a, b]: [Vec3; 2]) -> Vec3 {
    let d = b.sub(a);
    let length = d.length2();
    if length == 0. {
        return a;
    }
    let t = point.sub(a).dot(d) / length;
    if t < 0. {
        a
    } else if t > 1. {
        b
    } else {
        d.scale(t).add(a)
    }
}

pub fn line_parameters(origins: [Vec3; 2], directions: [Vec3; 2]) -> Option<[f32; 2]> {
    let [a, b] = directions;
    let (aa, ab, bb) = (a.length2(), a.dot(b), b.length2());
    let delta = origins[0].sub(origins[1]);
    let (p, q) = (delta.dot(a), delta.dot(b));
    let det = ab * ab - aa * bb;
    if det.abs() < EPS {
        return None;
    }
    Some([(ab * q - bb * p) / det, (aa * q - ab * p) / det])
}

pub fn segment_collision(a: [Vec3; 2], b: [Vec3; 2]) -> [Vec3; 2] {
    let ad = a[1].sub(a[0]);
    let bd = b[1].sub(b[0]);
    if ad.length2() == 0. {
        return [a[0], closest_point(a[0], b)];
    }
    if bd.length2() == 0. {
        return [closest_point(b[0], a), b[0]];
    }
    let n = ad.cross(bd);
    if n.length2() < EPS {
        let [left, right] = a.map(|p| p.dot(ad));
        let [u, v] = b.map(|p| p.dot(ad));
        let ((lo, hi), [first, last]) = if u > v {
            (swapped(u, v), [b[1], b[0]])
        } else {
            ((u, v), b)
        };
        if (lo + hi) * 0.5 < (left + right) * 0.5 {
            if hi < left {
                return [a[0], last];
            }
            if hi < right {
                return [closest_point(last, a), last];
            }
        } else {
            if right < lo {
                return [a[1], first];
            }
            if right >= hi {
                return [closest_point(last, a), last];
            }
        }
        return [a[1], closest_point(a[1], b)];
    }
    let normal = n.cross(bd);
    let dot = normal.dot(ad);
    let t = if dot.abs() < DIR_EPS {
        1.
    } else {
        (-plane(b[0], normal).signed_distance(a[0]) / dot).clamp(0., 1.)
    };
    let p = a[0].add(ad.scale(t));
    let s = (p.sub(b[0]).dot(bd) / bd.length2()).clamp(0., 1.);
    [p, bd.scale(s).add(b[0])]
}

pub fn box_interval(
    bounds: Aabb,
    origin: Vec3,
    dir: Vec3,
    [mut first, mut last]: [f32; 2],
) -> Option<[f32; 2]> {
    for i in 0..3 {
        let (lo, hi, p, d) = (bounds.min.0[i], bounds.max.0[i], origin.0[i], dir.0[i]);
        if d.abs() < EPS {
            if p < lo || p > hi {
                return None;
            }
            continue;
        }
        let (a, b) = ((lo - p) / d, (hi - p) / d);
        let (a, b) = if a > b { swapped(a, b) } else { (a, b) };
        if a >= first {
            first = a;
        }
        if b <= last {
            last = b;
        }
        if last < first {
            return None;
        }
    }
    Some([first, last])
}

impl Face {
    pub fn bounds(&self) -> Aabb {
        let [a, b, c] = self.points.map(|p| Aabb { min: p, max: p });
        expand(a.merge(b).merge(c), self.margin)
    }
    fn raw_normal(&self) -> Vec3 {
        let [a, b, c] = self.points;
        b.sub(a).cross(c.sub(a))
    }
    pub fn hard_plane(&self) -> Plane {
        plane(self.points[0], normalized(self.raw_normal()))
    }
    pub fn triangle_transform(&self) -> Transform {
        let [origin, b, _] = self.points;
        let z = self.hard_plane().normal;
        let x = normalized(b.sub(origin));
        Transform {
            origin,
            basis: Basis([x.0, z.cross(x).0, z.0]).transpose(),
        }
    }
    /// 面法線の最大成分を除いた二軸で、頂点 1, 2 の重みを求める。
    pub fn uv_parameters(&self, point: Vec3) -> Option<[f32; 2]> {
        let [a, b, c] = self.points;
        let (x, y, p) = (b.sub(a).0, c.sub(a).0, point.sub(a).0);
        let n = self.hard_plane().normal.0.map(f32::abs);
        let axis = (1..3).fold(0, |i, j| if n[i] < n[j] { j } else { i });
        let mut i = (axis + 1) % 3;
        let mut j = (i + 1) % 3;
        if y[j].abs() < EPS {
            std::mem::swap(&mut i, &mut j);
        }
        let u = (p[i] * y[j] - p[j] * y[i]) / (x[i] * y[j] - x[j] * y[i]);
        let v = (p[j] - u * x[j]) / y[j];
        let s = u + v;
        (u >= -EPS && v >= -EPS && s >= -EPS && s - 1. <= EPS).then_some([u, v])
    }
    fn contains_with_normal(&self, p: Vec3, normal: Vec3) -> bool {
        (0..3).all(|i| {
            edge_plane(self.points[i], self.points[(i + 1) % 3], normal).signed_distance(p)
                <= self.margin
        })
    }
    pub fn is_point_inside(&self, p: Vec3) -> bool {
        self.contains_with_normal(p, self.hard_plane().normal)
    }
    pub fn ray_collision(
        &self,
        origin: Vec3,
        dir: Vec3,
        max: f32,
        front_only: bool,
    ) -> Option<RayHit> {
        let normal = self.raw_normal();
        let (side, point, parameter) =
            plane(self.points[0], normal).line_intersection(origin, dir, [0., max])?;
        if (front_only && side == Side::Back) || !self.contains_with_normal(point, normal) {
            return None;
        }
        let normal = normalized(if side == Side::Back {
            normal.negate()
        } else {
            normal
        });
        Some(RayHit {
            point,
            normal,
            parameter,
        })
    }

    /// GIM_TRIANGLE::collide_triangle の AABB による早期棄却を含む入口。
    pub fn collide_triangle(&self, other: &Self) -> Option<Patch> {
        if !DbvtPolicy::GenericReference.intersects(self.bounds(), other.bounds()) {
            return None;
        }
        self.collide_triangle_hard_test(other)
    }

    /// 両面を判定し、分離距離が大きい方の面だけでクリップする。
    pub fn collide_triangle_hard_test(&self, other: &Self) -> Option<Patch> {
        let margin = self.margin + other.margin;
        let (mut u, mut v) = (*self, *other);
        let (v_plane, d0) = orient(&mut v, &u, margin)?;
        let (u_plane, d1) = orient(&mut u, &v, margin)?;
        let flip = d0 < d1;
        let (reference, subject, plane) = if flip {
            (u, v, u_plane)
        } else {
            (v, u, v_plane)
        };
        let mut clipped = subject.points.to_vec();
        for i in 0..3 {
            let edge = edge_plane(
                reference.points[i],
                reference.points[(i + 1) % 3],
                plane.normal,
            );
            clipped = clip_polygon(&clipped, edge.normal, edge.constant);
            if clipped.is_empty() {
                return None;
            }
        }
        let mut points = Vec::new();
        let mut depth = -1000.;
        for p in clipped {
            let d = -plane.signed_distance(p) + margin;
            if d >= 0. {
                if d > depth {
                    depth = d;
                    points.clear();
                }
                if d + EPS >= depth {
                    points.push(p);
                }
            }
        }
        let normal = if flip {
            plane.normal.negate()
        } else {
            plane.normal
        };
        (!points.is_empty()).then_some(Patch {
            normal,
            depth,
            points,
        })
    }
}

fn orient(face: &mut Face, other: &Face, margin: f32) -> Option<(Plane, f32)> {
    let mut plane = face.hard_plane();
    let [a, b, c] = other.points.map(|v| plane.signed_distance(v));
    let same = a * b > 0. && a * c > 0.;
    let reverse = if same { a < 0. } else { (a + b + c) / 3. < 0. };
    let distance = if reverse {
        -a.max(b.max(c))
    } else {
        a.min(b.min(c))
    };
    if same && distance > margin {
        return None;
    }
    if reverse {
        for i in 0..3 {
            (face.points[0].0[i], face.points[1].0[i]) =
                swapped(face.points[0].0[i], face.points[1].0[i]);
        }
        plane.normal = plane.normal.negate();
        plane.constant = -plane.constant;
    }
    Some((plane, distance))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrossLine {
    NoInterval,
    FirstFace,
    SecondFace,
    Edges {
        distance: f32,
        direction: Vec3,
        points: [Vec3; 2],
    },
}

#[derive(Clone, Copy)]
struct Endpoint {
    edge: usize,
    point: Vec3,
    projection: f32,
}

fn interval(points: [Vec3; 3], other: &Plane, axis: Vec3) -> Option<[Endpoint; 2]> {
    let d = points.map(|p| other.signed_distance(p));
    let [a, b, c] = d;
    if a * b > 0. && a * c > 0. {
        return None;
    }
    let indices = if a * b > 0. {
        [2, 1]
    } else if a * c > 0. {
        [0, 1]
    } else if b * c > 0. || a != 0. {
        [0, 2]
    } else {
        return None;
    };
    let mut ends = indices.map(|edge| {
        let next = (edge + 1) % 3;
        let t = -d[edge] / (d[next] - d[edge]);
        let point = points[edge].add(points[next].sub(points[edge]).scale(t));
        Endpoint {
            edge,
            point,
            projection: point.dot(axis),
        }
    });
    if ends[1].projection < ends[0].projection {
        let (lo, hi) = swapped(ends[0].projection, ends[1].projection);
        ends.swap(0, 1);
        ends[0].projection = lo;
        ends[1].projection = hi;
    }
    Some(ends)
}

impl Face {
    /// 交線上の区間検査。旧版の hard test では呼び出しが無効なため独立して提供する。
    pub fn cross_line_intersection(&self, other: &Face) -> CrossLine {
        let a = self.hard_plane();
        let b = other.hard_plane();
        let axis = a.normal.cross(b.normal);
        let length = 1. / inverse_sqrt(axis.length2());
        if length < 0.0001 {
            return CrossLine::NoInterval;
        }
        let mut direction = axis.scale(1. / length);
        let Some([u0, u1]) = interval(self.points, &b, direction) else {
            return CrossLine::NoInterval;
        };
        let Some([v0, v1]) = interval(other.points, &a, direction) else {
            return CrossLine::NoInterval;
        };
        let mid_u = (u0.projection + u1.projection) * 0.5;
        let mid_v = (v0.projection + v1.projection) * 0.5;
        let (u, v, left, right) = if mid_u < mid_v {
            if u1.projection >= v1.projection {
                return CrossLine::FirstFace;
            }
            if v0.projection <= u0.projection {
                return CrossLine::SecondFace;
            }
            (u1, v0, u1.projection, v0.projection)
        } else {
            if v1.projection >= u1.projection {
                return CrossLine::SecondFace;
            }
            if u0.projection <= v0.projection {
                return CrossLine::FirstFace;
            }
            (u0, v1, v1.projection, u0.projection)
        };
        let (points, distance) = if left + 0.00001 < right {
            let edge = |face: &Face, i: usize| [face.points[i], face.points[(i + 1) % 3]];
            let points = segment_collision(edge(self, u.edge), edge(other, v.edge));
            let delta = points[0].sub(points[1]);
            let distance = 1. / inverse_sqrt(delta.length2());
            direction = delta.scale(1. / distance);
            (points, distance)
        } else {
            ([u.point, v.point], right - left)
        };
        CrossLine::Edges {
            distance,
            direction,
            points,
        }
    }
}
