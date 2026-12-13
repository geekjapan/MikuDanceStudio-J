//! Altered Rust translation of Bullet 2.75 btContinuousConvexCollision,
//! btTriangleConvexcastCallback and btCollisionWorld::objectQuerySingle.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.
use crate::{
    contact::plane_space,
    gjk_epa::SupportMap,
    gjk_pair::closest_points,
    math::{Basis, Transform, Vec3},
    shape::Shape,
    simplex::VoronoiSimplexSolver,
};

/// A borrowed support map permits casts against additional convex shapes.
#[derive(Clone, Copy)]
pub enum ConvexShape<'a> {
    Primitive(Shape),
    WithMargin(Shape, f32),
    Triangle([Vec3; 3], f32),
    Custom {
        support: &'a dyn Fn(Vec3, bool) -> Vec3,
        margin: f32,
        aabb: &'a dyn Fn(Transform) -> (Vec3, Vec3),
    },
}

impl SupportMap for ConvexShape<'_> {
    fn margin(self) -> f32 {
        match self {
            Self::Primitive(s) | Self::WithMargin(s @ Shape::Sphere { .. }, _) => s.margin(),
            Self::WithMargin(_, m) | Self::Triangle(_, m) | Self::Custom { margin: m, .. } => m,
        }
    }
    fn support(self, d: Vec3, with_margin: bool) -> Vec3 {
        match self {
            Self::Primitive(s) | Self::WithMargin(s @ Shape::Sphere { .. }, _) => {
                return s.support(d, with_margin)
            }
            Self::Custom { support, .. } => return support(d, with_margin),
            _ => {}
        }
        let dir = if !with_margin {
            d
        } else if d.length2() < f32::EPSILON * f32::EPSILON {
            Vec3([-1.; 3]).normalize()
        } else {
            d.normalize()
        };
        let p = match self {
            Self::WithMargin(s, m) => {
                let s = if let Shape::Box {
                    half_extents_without_margin: h,
                } = s
                {
                    Shape::Box {
                        half_extents_without_margin: Vec3(h.0.map(|x| x + s.margin() - m)),
                    }
                } else {
                    s
                };
                s.support_core(dir, m).expect("convex shape")
            }
            Self::Triangle([a, b, c], _) => {
                let [x, y, z] = [a, b, c].map(|p| dir.dot(p));
                if x >= y && x >= z {
                    a
                } else if y >= z {
                    b
                } else {
                    c
                }
            }
            _ => unreachable!(),
        };
        if with_margin {
            p.add(dir.scale(self.margin()))
        } else {
            p
        }
    }
}

impl ConvexShape<'_> {
    pub fn aabb(self, t: Transform) -> (Vec3, Vec3) {
        match self {
            Self::Primitive(s) => s.aabb(t),
            Self::WithMargin(s @ Shape::CapsuleY { .. }, m) => s.aabb_with_margin(t, m),
            Self::WithMargin(s, _) => s.aabb(t),
            Self::Triangle(_, m) => {
                let bound = |sign: f32| {
                    Vec3(std::array::from_fn(|i| {
                        let v = self.support(Vec3(t.basis.0[i]).scale(sign), true);
                        t.apply(v).0[i] + sign * m
                    }))
                };
                (bound(-1.), bound(1.))
            }
            Self::Custom { aabb, .. } => aabb(t),
        }
    }
    fn disc(self) -> f32 {
        let (min, max) = self.aabb(Transform::IDENTITY);
        max.sub(min).length() * 0.5 + min.add(max).scale(0.5).length()
    }
}

#[derive(Clone, Copy)]
pub struct Sweep<'a> {
    pub shape: ConvexShape<'a>,
    pub from: Transform,
    pub to: Transform,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub point: Vec3,
    pub normal: Vec3,
    pub fraction: f32,
    pub triangle: Option<[i32; 2]>,
}

#[derive(Clone, Copy)]
pub enum Target<'a> {
    Primitive(Shape),
    Convex(ConvexShape<'a>),
    Triangles {
        triangles: &'a [([Vec3; 3], [i32; 2])],
        margin: f32,
    },
    Compound(&'a [(Transform, Target<'a>)]),
}

impl Sweep<'_> {
    /// Conservative advancement. As in 2.75, a negative distance after an
    /// advance bypasses the final allowed-penetration check.
    pub fn time_of_impact(self, other: Sweep<'_>, allowed: f32) -> Option<Hit> {
        let motions = [self, other];
        let shapes = motions.map(|s| s.shape);
        if shapes.iter().any(|s| {
            matches!(
                s,
                ConvexShape::Primitive(Shape::StaticPlane { .. })
                    | ConvexShape::WithMargin(Shape::StaticPlane { .. }, _)
            )
        }) {
            return None;
        }
        let mut transforms = motions.map(|s| s.from);
        let [(va, wa), (vb, wb)] = motions.map(|s| s.from.calculate_velocity(s.to, 1.));
        let angular = wa.length() * self.shape.disc() + wb.length() * other.shape.disc();
        let rel = vb.sub(va);
        if rel.length() + angular == 0. {
            return None;
        }
        let mut simplex = VoronoiSimplexSolver::default();
        let mut distance = |t| closest_points(shapes, t, 1e18, &mut simplex).contact;
        let mut point = distance(transforms)?;
        let mut fraction = 0.;
        let mut projected = rel.dot(point.normal_on_b);
        let mut remaining = 64;
        while point.distance > 0.001 {
            projected = rel.dot(point.normal_on_b);
            if remaining == 0 || projected + angular <= f32::EPSILON {
                return None;
            }
            remaining -= 1;
            let next = fraction + point.distance / (projected + angular);
            if next > 1. || next <= fraction {
                return None;
            }
            fraction = next;
            transforms = [
                self.from.integrate(va, wa, fraction),
                other.from.integrate(vb, wb, fraction),
            ];
            point = distance(transforms)?;
            if point.distance < 0. {
                break;
            }
        }
        if !(fraction > 0. && point.distance < 0.) && projected + angular <= allowed {
            return None;
        }
        Some(Hit {
            point: point.point_on_b,
            normal: point.normal_on_b,
            fraction,
            triangle: None,
        })
    }

    pub fn object_query_single(
        self,
        target: Target<'_>,
        world: Transform,
        allowed: f32,
        limit: f32,
    ) -> Option<Hit> {
        let cast = |shape, allowed, limit| {
            let mut hit = self.time_of_impact(
                Sweep {
                    shape,
                    from: world,
                    to: world,
                },
                allowed,
            )?;
            if hit.fraction >= limit || hit.normal.length2() <= 0.0001 {
                return None;
            }
            hit.normal = hit.normal.normalize();
            Some(hit)
        };
        match target {
            Target::Primitive(Shape::StaticPlane { normal, constant }) => {
                let inv = world.inverse();
                let a = inv.apply(self.from.origin);
                let b = inv.apply(self.to.origin);
                let (min, max) = self.shape.aabb(Transform {
                    origin: Vec3::ZERO,
                    basis: inv.basis.multiply(self.to.basis),
                });
                let lo = min.add(Vec3(std::array::from_fn(|i| a.0[i].min(b.0[i]))));
                let hi = max.add(Vec3(std::array::from_fn(|i| a.0[i].max(b.0[i]))));
                let r = hi.sub(lo).scale(0.5).length();
                let center = hi.add(lo).scale(0.5);
                let p = center.sub(normal.scale(normal.dot(center) - constant));
                let u = plane_space(normal);
                let v = normal.cross(u).scale(r);
                let u = u.scale(r);
                let a = p.add(u).add(v);
                let c = p.sub(u).sub(v);
                let triangles = [
                    ([a, p.add(u).sub(v), c], [0, 0]),
                    ([c, p.sub(u).add(v), a], [0, 1]),
                ];
                let mut hit = self.object_query_single(
                    Target::Triangles {
                        triangles: &triangles,
                        margin: 0.,
                    },
                    world,
                    allowed,
                    limit,
                )?;
                // The non-BVH bridge reports normalInWorldSpace=false.
                hit.normal = world.basis.apply(hit.normal);
                Some(hit)
            }
            Target::Primitive(s) => cast(ConvexShape::Primitive(s), allowed, limit),
            Target::Convex(s) => cast(s, allowed, limit),
            Target::Triangles { triangles, margin } => {
                let mut result = None;
                let mut closest = limit;
                for &(vertices, id) in triangles {
                    if let Some(mut hit) = cast(ConvexShape::Triangle(vertices, margin), 0., limit)
                    {
                        if hit.fraction <= closest {
                            closest = hit.fraction;
                            hit.triangle = Some(id);
                            result = Some(hit);
                        }
                    }
                }
                result
            }
            Target::Compound(children) => {
                let mut result = None;
                let mut closest = limit;
                for &(t, child) in children {
                    if let Some(hit) =
                        self.object_query_single(child, world.multiply(t), allowed, closest)
                    {
                        closest = hit.fraction;
                        result = Some(hit);
                    }
                }
                result
            }
        }
    }

    pub fn temporal_aabb(self) -> (Vec3, Vec3) {
        let (linear, angular) = self.from.calculate_velocity(self.to, 1.);
        let (min, max) = self.shape.aabb(Transform {
            basis: Basis::from_rotation(self.from.basis.rotation()),
            origin: Vec3::ZERO,
        });
        let extra = Vec3([angular.length() * self.shape.disc(); 3]);
        (
            min.add(Vec3(linear.0.map(|v| v.min(0.)))).sub(extra),
            max.add(Vec3(linear.0.map(|v| v.max(0.)))).add(extra),
        )
    }
}
