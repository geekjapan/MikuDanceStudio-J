//! Altered Rust translation of Bullet 2.75 btGjkConvexCast,
//! btMinkowskiPenetrationDepthSolver and btConvex2dConvex2dAlgorithm.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.

use crate::continuous::{ConvexShape, Hit};
use crate::convex::{Axis, Convex};
use crate::geometry::DIRECTIONS;
use crate::gjk_epa::{PenDepth, Solution, SupportMap};
use crate::gjk_pair::{closest_points, closest_points_with, Contact};
use crate::math::{Transform, Vec3};
use crate::shape::Shape;
use crate::simplex::VoronoiSimplexSolver;

/// 初期姿勢を保つ二つの凸形状の GJK キャスト。移動先は各形状の原点で指定する。
pub fn gjk_convex_cast<S: SupportMap>(
    shapes: [S; 2],
    from: [Transform; 2],
    to: [Vec3; 2],
    allowed: f32,
) -> Option<Hit> {
    let mut simplex = VoronoiSimplexSolver::default();
    let mut query = |world| {
        closest_points_with(shapes, world, 1e18, &mut simplex, |_, _| PenDepth::Failed).contact
    };
    let mut contact = query(from)?;
    let relative = to[0].sub(from[0].origin).sub(to[1].sub(from[1].origin));
    let mut fraction = 0.;
    let mut remaining = 32;
    while contact.distance > 0.001 {
        if remaining == 0 {
            return None;
        }
        remaining -= 1;
        let step = contact.distance / relative.dot(contact.normal_on_b);
        let next = fraction - step;
        if !(next > fraction && next <= 1.) {
            return None;
        }
        fraction = next;
        let world = std::array::from_fn(|i| Transform {
            origin: from[i]
                .origin
                .scale(1. - fraction)
                .add(to[i].scale(fraction)),
            ..from[i]
        });
        // btPointCollector は反復間で初期化せず、より浅い距離だけ採用する。
        if let Some(hit) = query(world).filter(|hit| hit.distance < contact.distance) {
            contact = hit;
        }
        if contact.distance < 0. {
            break;
        }
    }
    if !(fraction > 0. && contact.distance < 0.) && contact.normal_on_b.dot(relative) >= -allowed {
        return None;
    }
    Some(Hit {
        fraction,
        point: contact.point_on_b,
        normal: contact.normal_on_b,
        triangle: None,
    })
}

/// 同じ組に通常形状と拡張凸形状を混在させる。平面は対象外。
#[derive(Clone, Copy, Debug)]
pub enum Collider<'a> {
    Primitive(Shape),
    Convex(Convex<'a>),
    Triangle([Vec3; 3], f32),
}

impl SupportMap for Collider<'_> {
    fn margin(self) -> f32 {
        match self {
            Self::Primitive(s) => s.margin(),
            Self::Convex(c) => c.margin(),
            Self::Triangle(_, m) => m,
        }
    }
    fn support(self, d: Vec3, with_margin: bool) -> Vec3 {
        match self {
            Self::Primitive(s) => s.support(d, with_margin),
            Self::Triangle(v, m) => ConvexShape::Triangle(v, m).support(d, with_margin),
            Self::Convex(c) if with_margin => {
                let [x, y, z] = d.0;
                let dir = if (y * y + z * z) + x * x < f32::EPSILON * f32::EPSILON {
                    Vec3([-1.; 3])
                } else {
                    d
                }
                .normalize();
                c.support_without_margin(dir).add(dir.scale(c.margin()))
            }
            Self::Convex(c) => c.support_without_margin(d),
        }
    }
}

impl Collider<'_> {
    pub fn aabb(self, world: Transform) -> (Vec3, Vec3) {
        match self {
            Self::Primitive(s) => s.aabb(world),
            Self::Convex(c) => c.aabb(world),
            Self::Triangle(v, m) => ConvexShape::Triangle(v, m).aabb(world),
        }
    }

    fn batch(self, dir: Vec3) -> Vec3 {
        match self {
            Self::Convex(c) => c.support(dir, true),
            Self::Primitive(Shape::CapsuleY {
                radius,
                half_height,
            }) => Convex::Capsule {
                radius,
                height: half_height * 2.,
                axis: Axis::Y,
            }
            .support(dir, true),
            _ => self.support(dir, false),
        }
    }

    /// 優先貫通方向の配列と有効な先頭要素数。
    pub fn preferred(self) -> ([Vec3; 6], usize) {
        let mut dirs = [Vec3::ZERO; 6];
        let n = match self {
            Self::Primitive(Shape::Box { .. }) | Self::Convex(Convex::Box2d { .. }) => {
                for i in 0..3 {
                    dirs[i * 2].0[i] = 1.;
                    dirs[i * 2 + 1].0[i] = -1.;
                }
                6
            }
            Self::Triangle([a, b, c], _) | Self::Convex(Convex::Triangle([a, b, c])) => {
                dirs[0] = b.sub(a).cross(c.sub(a)).normalize();
                dirs[1] = dirs[0].negate();
                2
            }
            Self::Convex(Convex::Flat(c) | Convex::Uniform(c, _)) => {
                return Self::Convex(*c).preferred()
            }
            _ => 0,
        };
        (dirs, n)
    }
}

/// 42 方向と各形状の優先軸を走査後、分離位置で GJK の距離を求めて補正する。
pub fn minkowski_penetration(shapes: [Collider<'_>; 2], world: [Transform; 2]) -> PenDepth {
    let planar = shapes
        .iter()
        .all(|s| matches!(s, Collider::Convex(Convex::Box2d { .. } | Convex::Flat(_))));
    let extra = (0..2).flat_map(|i| {
        let (dirs, count) = shapes[i].preferred();
        dirs.into_iter()
            .take(count)
            .map(move |n| world[i].basis.apply(n))
    });
    let mut projection = 1e18;
    let mut normal = Vec3::ZERO;
    for mut n in DIRECTIONS.into_iter().chain(extra) {
        let support = |i: usize, d: Vec3| {
            world[i].apply(shapes[i].batch(world[i].basis.transpose().apply(d)))
        };
        let mut p = support(0, n.negate());
        let mut q = support(1, n);
        if planar {
            n.0[2] = 0.;
            p.0[2] = 0.;
            q.0[2] = 0.;
        }
        if n.length2() > 0.01 {
            let depth = n.dot(q.sub(p));
            if depth < projection {
                projection = depth;
                normal = n;
            }
        }
    }
    if projection < 0. {
        return PenDepth::Failed;
    }
    projection += 0.5 + (shapes[0].margin() + shapes[1].margin());
    let mut displaced = world;
    displaced[0].origin = displaced[0].origin.add(normal.scale(projection));
    let result = closest_points_with(
        shapes,
        displaced,
        1e18,
        &mut VoronoiSimplexSolver::default(),
        |_, _| PenDepth::Failed,
    );
    let Some(hit) = result.contact else {
        return PenDepth::Failed;
    };
    let depth = projection - hit.distance;
    let p = hit.point_on_b.sub(normal.scale(depth));
    PenDepth::Penetrating(Solution {
        witnesses: [p, hit.point_on_b],
        normal,
        distance: -depth,
    })
}

#[derive(Clone, Copy, Debug)]
pub enum Solver {
    Epa,
    Minkowski,
}

/// btConvex2dConvex2dAlgorithm と汎用の凸形状対の接触候補。接触の採用しきい値は
/// 呼び出し側のマニフォールドで適用する。
pub fn convex_contact(
    shapes: [Collider<'_>; 2],
    world: [Transform; 2],
    threshold: f32,
    solver: Solver,
    simplex: &mut VoronoiSimplexSolver,
) -> Option<Contact> {
    convex_query(shapes, world, Some(threshold), solver, simplex).contact
}

pub(crate) fn both_2d(shapes: [Collider<'_>; 2]) -> bool {
    shapes
        .iter()
        .all(|s| matches!(s, Collider::Convex(Convex::Box2d { .. } | Convex::Flat(_))))
}

pub(crate) fn convex_query(
    shapes: [Collider<'_>; 2],
    world: [Transform; 2],
    threshold: Option<f32>,
    solver: Solver,
    simplex: &mut VoronoiSimplexSolver,
) -> crate::gjk_pair::Query {
    let limit2 = if let Some(threshold) = threshold {
        if both_2d(shapes) {
            let limit = shapes[0].margin() + shapes[1].margin() + threshold;
            limit * limit
        } else {
            let limit = shapes[1].margin() as f64 + (threshold as f64 + shapes[0].margin() as f64);
            (limit * limit) as f32
        }
    } else {
        1e18
    };
    match solver {
        Solver::Epa => closest_points(shapes, world, limit2, simplex),
        Solver::Minkowski => {
            closest_points_with(shapes, world, limit2, simplex, minkowski_penetration)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CcdMotion<'a> {
    pub shape: Collider<'a>,
    pub from: Transform,
    pub to: Vec3,
    pub radius: f32,
    pub squared_threshold: f32,
}

/// 双方の凸形状と相手の掃引球を入れ替えて検査し、早い方の時刻を採用する。
pub fn convex_time_of_impact(motions: [CcdMotion<'_>; 2], fractions: &mut [f32; 2]) -> f32 {
    let mut result = 1_f32;
    if motions
        .iter()
        .all(|m| m.to.sub(m.from.origin).length2() < m.squared_threshold)
    {
        return result;
    }
    for i in [1, 0] {
        let mut shapes = motions.map(|m| m.shape);
        shapes[i] = Collider::Primitive(Shape::Sphere {
            radius: motions[i].radius,
        });
        if let Some(hit) =
            gjk_convex_cast(shapes, motions.map(|m| m.from), motions.map(|m| m.to), 0.)
        {
            result = result.min(hit.fraction);
            for f in fractions.iter_mut() {
                *f = f.min(hit.fraction);
            }
        }
    }
    result
}
