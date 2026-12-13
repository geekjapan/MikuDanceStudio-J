//! Altered Rust translation of btConvexConcaveCollisionAlgorithm and
//! btCompoundCollisionAlgorithm. See mds-bullet/src/core/mod.rs for the zlib notice.

use super::{box2d_contacts, sphere_triangle, swapped, Contact, Transform, Vec3};
use crate::contact::{ContactBody, PairManifold};
use crate::convex::Convex;
use crate::dbvt::{Aabb, DbvtPolicy};
use crate::mesh::{BvhMesh, Compound, Mesh, Terrain, Triangle};
use crate::narrowphase::{convex_contact, convex_time_of_impact, CcdMotion, Collider, Solver};
use crate::raycast::{subsimplex_convex_cast, ConvexMotion};
use crate::shape::Shape;
use crate::simplex::VoronoiSimplexSolver;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub enum Surface<'a> {
    /// btEmptyShape はスケールを保持するが境界にはマージンだけを使う。
    Empty {
        margin: f32,
        scale: Vec3,
    },
    Mesh(&'a Mesh, f32),
    Bvh(&'a BvhMesh, Vec3),
    Terrain(&'a Terrain<'a>),
}
impl Surface<'_> {
    pub(crate) fn margin(self) -> f32 {
        match self {
            Self::Empty { margin, .. } | Self::Mesh(_, margin) => margin,
            Self::Bvh(b, _) => b.margin,
            Self::Terrain(t) => t.margin,
        }
    }
    pub fn process(self, bounds: Aabb, visit: impl FnMut(Triangle)) {
        match self {
            Self::Empty { .. } => {}
            Self::Mesh(m, _) => m.process(bounds, visit),
            Self::Bvh(b, scale) => b.process(bounds, scale, visit),
            Self::Terrain(t) => t.process(bounds, visit),
        }
    }
}

#[derive(Clone, Copy)]
pub enum CollisionShape<'a> {
    Convex(Collider<'a>),
    Concave(Surface<'a>),
    Compound(&'a Compound<'a>),
}

fn expand((min, max): (Vec3, Vec3), margin: f32) -> Aabb {
    let d = Vec3([margin; 3]);
    Aabb {
        min: min.sub(d),
        max: max.add(d),
    }
}

impl<'a> CollisionShape<'a> {
    pub fn bounds(self, t: Transform) -> Aabb {
        match self {
            Self::Convex(c) => expand(c.aabb(t), 0.),
            Self::Compound(c) => c.bounds(t),
            Self::Concave(Surface::Empty { margin, .. }) => expand((t.origin, t.origin), margin),
            Self::Concave(Surface::Bvh(b, s)) => b.bounds(s, t),
            Self::Concave(Surface::Terrain(h)) => h.bounds(t),
            Self::Concave(Surface::Mesh(m, margin)) => {
                let b = m.bounds().unwrap_or(Aabb {
                    min: Vec3::ZERO,
                    max: Vec3::ZERO,
                });
                let center = t.apply(b.max.add(b.min).scale(0.5));
                let half = b.max.sub(b.min).scale(0.5);
                let extent = Vec3(t.basis.0.map(|row| Vec3(row.map(f32::abs)).dot(half)));
                expand((center.sub(extent), center.add(extent)), margin)
            }
        }
    }
    pub(crate) fn contact_threshold(self) -> f32 {
        let b = self.bounds(Transform::IDENTITY);
        (b.max.sub(b.min).length() * 0.5 + b.max.add(b.min).scale(0.5).length()) * 0.02
    }
    fn revision(self) -> Option<u64> {
        match self {
            Self::Compound(c) => Some(c.revision()),
            _ => None,
        }
    }
    fn visit(
        self,
        t: Transform,
        other: Self,
        other_world: Transform,
        mut visit: impl FnMut(Self, Transform, i32),
    ) {
        let Self::Compound(c) = self else {
            visit(self, t, -1);
            return;
        };
        let query = other.bounds(t.inverse().multiply(other_world));
        let bounds = other.bounds(other_world);
        c.process(query, |i| {
            let (local, shape) = c.children()[i];
            let world = t.multiply(local);
            let child = Self::Convex(Collider::Convex(shape));
            if DbvtPolicy::GenericReference.intersects(bounds, child.bounds(world)) {
                visit(child, world, i as i32);
            }
        });
    }
}

fn radius(c: Collider<'_>) -> Option<f32> {
    match c {
        Collider::Convex(Convex::Sphere(r)) | Collider::Primitive(Shape::Sphere { radius: r }) => {
            Some(r)
        }
        _ => None,
    }
}
fn triangle(c: Collider<'_>) -> Option<[Vec3; 3]> {
    match c {
        Collider::Convex(Convex::Triangle(v)) | Collider::Triangle(v, _) => Some(v),
        _ => None,
    }
}

fn convex_pair(
    shapes: [Collider<'_>; 2],
    world: [Transform; 2],
    threshold: f32,
    solver: Solver,
    simplex: &mut VoronoiSimplexSolver,
    mut report: impl FnMut(Contact),
) {
    let [a, b] = shapes;
    for plane in 0..2 {
        let Collider::Primitive(Shape::StaticPlane { normal, constant }) = shapes[plane] else {
            continue;
        };
        let (c, t, p) = (shapes[1 - plane], world[1 - plane], world[plane]);
        let dir = t.inverse().multiply(p).basis.apply(normal.negate());
        let vertex = match c {
            Collider::Primitive(s) => {
                let Some(v) = s.supporting_vertex(dir) else {
                    return;
                };
                v
            }
            Collider::Convex(s) => s.supporting_vertex(dir),
            Collider::Triangle(v, m) => Convex::Triangle(v)
                .support_without_margin(dir)
                .add(dir.normalize().scale(m)),
        };
        let local = p.inverse().multiply(t).apply(vertex);
        let distance = normal.dot(local) - constant;
        if distance < threshold {
            let hit = Contact {
                normal_on_b: p.basis.apply(normal),
                point_on_b: p.apply(local.sub(normal.scale(distance))),
                distance,
            };
            report(if plane == 0 { swapped(hit) } else { hit });
        }
        return;
    }
    if let [Some(ra), Some(rb)] = shapes.map(radius) {
        let d = world[0].origin.sub(world[1].origin);
        let length = d.length();
        if length <= ra + rb {
            let normal = if length > f32::EPSILON {
                d.scale(1. / length)
            } else {
                Vec3([1., 0., 0.])
            };
            report(Contact {
                normal_on_b: normal,
                point_on_b: world[1].origin.add(normal.scale(rb)),
                distance: length - (ra + rb),
            });
        }
        return;
    }
    for i in 0..2 {
        if let (Some(r), Some(v)) = (radius(shapes[i]), triangle(shapes[1 - i])) {
            if let Some(hit) =
                sphere_triangle(world[i].origin, r, v, world[1 - i], threshold, i != 0)
            {
                report(hit);
            }
            return;
        }
    }
    if let (
        Collider::Convex(Convex::Box2d { half: x }),
        Collider::Convex(Convex::Box2d { half: y }),
    ) = (a, b)
    {
        for hit in box2d_contacts([x, y], world) {
            report(hit);
        }
        return;
    }
    if let Some(hit) = convex_contact(shapes, world, threshold, solver, simplex) {
        report(hit);
    }
}

/// 各タグは物体 A/B の [部品番号, 三角形または子の番号]。該当しない値は -1。
pub type Contacts = PairManifold<(), [[i32; 2]; 2]>;

/// 同じ二物体の接触をフレーム間で保持する。形状自体を差し替える場合は clear する。
pub struct CollisionPair {
    threshold: f32,
    pub solver: Solver,
    simplex: VoronoiSimplexSolver,
    revisions: [Option<u64>; 2],
    caches: BTreeMap<[i32; 2], (Contacts, bool)>,
}
impl CollisionPair {
    pub fn new(threshold: f32) -> Self {
        Self {
            threshold,
            solver: Solver::Epa,
            simplex: VoronoiSimplexSolver::default(),
            revisions: [None; 2],
            caches: BTreeMap::new(),
        }
    }
    pub fn clear(&mut self) {
        self.caches.clear();
    }
    pub fn manifolds(&self) -> impl Iterator<Item = &Contacts> {
        self.caches.values().map(|(cache, _)| cache)
    }
    pub fn manifolds_mut(&mut self) -> impl Iterator<Item = &mut Contacts> {
        self.caches.values_mut().map(|(cache, _)| cache)
    }

    pub fn process(&mut self, shapes: [CollisionShape<'_>; 2], bodies: [ContactBody; 2]) {
        let revisions = shapes.map(CollisionShape::revision);
        if revisions != self.revisions {
            self.clear();
            self.revisions = revisions;
        }
        let [a, b] = shapes;
        let [wa, wb] = bodies.map(|body| body.world);
        // 子の局所座標ではなく親の座標でキャッシュを維持する。
        for (_, visited) in self.caches.values_mut() {
            *visited = false;
        }
        a.visit(wa, b, wb, |a, ta, i| {
            b.visit(wb, a, ta, |b, tb, j| {
                let key = [i, j];
                let (cache, visited) = self
                    .caches
                    .entry(key)
                    .or_insert_with(|| (Contacts::for_contacts(self.threshold), false));
                if i >= 0 || j >= 0 {
                    cache.refresh(wa, wb);
                }
                let mut tags = [[-1, i], [-1, j]];
                let mut add = |hit: Contact, tags| {
                    cache.add_tagged(hit.normal_on_b, hit.point_on_b, hit.distance, bodies, tags)
                };
                match (a, b) {
                    (CollisionShape::Convex(x), CollisionShape::Convex(y)) => {
                        convex_pair(
                            [x, y],
                            [ta, tb],
                            self.threshold,
                            self.solver,
                            &mut self.simplex,
                            |hit| add(hit, tags),
                        );
                    }
                    (CollisionShape::Convex(x), CollisionShape::Concave(m))
                    | (CollisionShape::Concave(m), CollisionShape::Convex(x)) => {
                        let swap = matches!(a, CollisionShape::Concave(_));
                        let (tx, tm) = if swap { (tb, ta) } else { (ta, tb) };
                        let bounds = expand(x.aabb(tm.inverse().multiply(tx)), m.margin());
                        m.process(bounds, |tri| {
                            tags[usize::from(!swap)] = [tri.part as i32, tri.index as i32];
                            let y = Collider::Triangle(tri.points, m.margin());
                            convex_pair(
                                [x, y],
                                [tx, tm],
                                self.threshold,
                                self.solver,
                                &mut self.simplex,
                                |hit| add(if swap { swapped(hit) } else { hit }, tags),
                            );
                        });
                    }
                    _ => return,
                }
                cache.refresh(wa, wb);
                *visited = true;
            });
        });
        self.caches.retain(|_, (_, visited)| *visited);
    }
}

/// 凸形状の掃引球をメッシュ座標に移し、候補三角形との最初の衝突を返す。
pub fn surface_time_of_impact(
    motion: CcdMotion<'_>,
    surface: Surface<'_>,
    world: Transform,
    hit_fraction: &mut f32,
) -> f32 {
    if motion.to.sub(motion.from.origin).length2() < motion.squared_threshold {
        return 1.;
    }
    let inv = world.inverse();
    let from = inv.multiply(motion.from);
    let to = inv.apply(motion.to);
    let segment = Aabb {
        min: from.origin,
        max: from.origin,
    }
    .merge(Aabb { min: to, max: to });
    let bounds = expand((segment.min, segment.max), motion.radius);
    let sphere = Convex::Sphere(motion.radius);
    let a = ConvexMotion {
        from,
        to,
        support: &|d| sphere.supporting_vertex(d),
    };
    let mut earliest = *hit_fraction;
    surface.process(bounds, |tri| {
        let triangle = Convex::Triangle(tri.points);
        let b = ConvexMotion {
            from: Transform::IDENTITY,
            to: Vec3::ZERO,
            support: &|d| triangle.supporting_vertex(d),
        };
        if let Some(hit) = subsimplex_convex_cast(a, b, 0.) {
            earliest = earliest.min(hit.fraction);
        }
    });
    if earliest < *hit_fraction {
        *hit_fraction = earliest;
        earliest
    } else {
        1.
    }
}

/// 複合形状は各子を開始姿勢に変換し、旧版と同じく親の補間先を用いる。
#[derive(Clone, Copy)]
pub struct CollisionMotion<'a> {
    pub shape: CollisionShape<'a>,
    pub from: Transform,
    pub to: Vec3,
    pub radius: f32,
    pub squared_threshold: f32,
}

impl<'a> CollisionMotion<'a> {
    fn convex(self, shape: Collider<'a>) -> CcdMotion<'a> {
        CcdMotion {
            shape,
            from: self.from,
            to: self.to,
            radius: self.radius,
            squared_threshold: self.squared_threshold,
        }
    }
}

/// 複合形状の子を含めた最小衝突時刻を求め、両物体の既存の上限を更新する。
pub fn time_of_impact(motions: [CollisionMotion<'_>; 2], fractions: &mut [f32; 2]) -> f32 {
    for i in 0..2 {
        if let CollisionShape::Compound(compound) = motions[i].shape {
            let mut earliest = 1_f32;
            for &(local, shape) in compound.children() {
                let mut children = motions;
                children[i].shape = CollisionShape::Convex(Collider::Convex(shape));
                children[i].from = motions[i].from.multiply(local);
                earliest = earliest.min(time_of_impact(children, fractions));
            }
            return earliest;
        }
    }
    let [a, b] = motions;
    match (a.shape, b.shape) {
        (CollisionShape::Convex(x), CollisionShape::Concave(s)) => {
            surface_time_of_impact(a.convex(x), s, b.from, &mut fractions[0])
        }
        (CollisionShape::Concave(s), CollisionShape::Convex(y)) => {
            surface_time_of_impact(b.convex(y), s, a.from, &mut fractions[1])
        }
        (CollisionShape::Convex(x), CollisionShape::Convex(y)) => {
            if [x, y]
                .iter()
                .any(|c| matches!(c, Collider::Primitive(Shape::StaticPlane { .. })))
                || radius(x).is_some() && (radius(y).is_some() || triangle(y).is_some())
                || radius(y).is_some() && triangle(x).is_some()
                || matches!(
                    (x, y),
                    (
                        Collider::Primitive(Shape::Box { .. }),
                        Collider::Primitive(Shape::Box { .. })
                    ) | (
                        Collider::Convex(Convex::Box2d { .. }),
                        Collider::Convex(Convex::Box2d { .. })
                    )
                )
            {
                return 1.;
            }
            convex_time_of_impact([a.convex(x), b.convex(y)], fractions)
        }
        _ => 1.,
    }
}

pub(crate) fn sweep_hit(
    sweep: crate::continuous::Sweep<'_>,
    shape: CollisionShape<'_>,
    t: Transform,
    allowed: f32,
    limit: f32,
) -> Option<crate::continuous::Hit> {
    use crate::{
        continuous::{ConvexShape, Target},
        gjk_epa::SupportMap,
    };
    match shape {
        CollisionShape::Convex(Collider::Primitive(s)) => {
            sweep.object_query_single(Target::Primitive(s), t, allowed, limit)
        }
        CollisionShape::Convex(c) => sweep.object_query_single(
            Target::Convex(ConvexShape::Custom {
                support: &|d, m| c.support(d, m),
                margin: c.margin(),
                aabb: &|t| c.aabb(t),
            }),
            t,
            allowed,
            limit,
        ),
        CollisionShape::Compound(c) => c
            .children()
            .iter()
            .filter_map(|&(local, s)| {
                sweep_hit(
                    sweep,
                    CollisionShape::Convex(Collider::Convex(s)),
                    t.multiply(local),
                    allowed,
                    limit,
                )
            })
            .min_by(|a, b| a.fraction.total_cmp(&b.fraction)),
        CollisionShape::Concave(s) => {
            let mut triangles = Vec::new();
            let local = crate::continuous::Sweep {
                from: t.inverse().multiply(sweep.from),
                to: t.inverse().multiply(sweep.to),
                ..sweep
            };
            let (min, max) = local.temporal_aabb();
            let min = min.add(local.from.origin);
            let max = max.add(local.from.origin);
            s.process(Aabb { min, max }, |tri| {
                triangles.push((tri.points, [tri.part as i32, tri.index as i32]))
            });
            sweep.object_query_single(
                Target::Triangles {
                    triangles: &triangles,
                    margin: s.margin(),
                },
                t,
                allowed,
                limit,
            )
        }
    }
}
