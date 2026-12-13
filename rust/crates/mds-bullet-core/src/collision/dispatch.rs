//! Altered Rust translation of btConvexConcaveCollisionAlgorithm and
//! btCompoundCollisionAlgorithm. See mds-bullet/src/core/mod.rs for the zlib notice.

use super::perturb::{ConvexContacts, ConvexState, SeparatingDistance};
use super::plane::{plane_pair, PlaneContacts};
use super::{box2d_contacts, sphere_triangle, swapped, Contact, Transform, Vec3};
use crate::box_box::box_box_contacts;
use crate::contact::{capsule_axes_contact, ContactBody, ContactPoint, PairKind, PairManifold};
use crate::convex::Convex;
use crate::dbvt::{Aabb, DbvtPolicy};
use crate::mesh::{BvhMesh, Compound, Mesh, Terrain, Triangle};
use crate::narrowphase::{convex_time_of_impact, CcdMotion, Collider, Solver};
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
    Plane { normal: Vec3, constant: f32 },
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
    /// btStaticPlaneShape と同様、法線だけを正規化する。
    pub fn plane(normal: Vec3, constant: f32) -> Self {
        Self::Plane {
            normal: normal.normalize(),
            constant,
        }
    }
    fn canonical(self) -> Self {
        match self {
            Self::Convex(Collider::Primitive(Shape::StaticPlane { normal, constant })) => {
                Self::Plane { normal, constant }
            }
            _ => self,
        }
    }
    pub fn angular_motion_disc(self) -> f32 {
        let Aabb { min, max } = self.bounds(Transform::IDENTITY);
        max.sub(min).length() * 0.5 + min.add(max).scale(0.5).length()
    }
    pub fn bounds(self, t: Transform) -> Aabb {
        match self {
            Self::Convex(c) => expand(c.aabb(t), 0.),
            Self::Plane { .. } => Aabb {
                min: Vec3([-1e18; 3]),
                max: Vec3([1e18; 3]),
            },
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

fn capsule(c: Collider<'_>) -> Option<(Shape, usize)> {
    use crate::convex::Axis;
    match c {
        Collider::Primitive(s @ Shape::CapsuleY { .. }) => Some((s, 1)),
        Collider::Convex(Convex::Capsule {
            radius,
            height,
            axis,
        }) => Some((
            Shape::capsule_y(radius, height),
            match axis {
                Axis::X => 0,
                Axis::Y => 1,
                Axis::Z => 2,
            },
        )),
        _ => None,
    }
}

fn pair_kind(a: CollisionShape<'_>, b: CollisionShape<'_>) -> Option<PairKind> {
    use CollisionShape::{Concave, Convex as Solid, Plane};
    Some(match (a, b) {
        (Solid(_), Plane { .. }) => PairKind::ConvexPlane { swapped: false },
        (Plane { .. }, Solid(_)) => PairKind::ConvexPlane { swapped: true },
        (
            Solid(Collider::Primitive(Shape::Box { .. })),
            Solid(Collider::Primitive(Shape::Box { .. })),
        ) => PairKind::BoxBox,
        (Solid(x), Solid(y)) if capsule(x).is_some() && capsule(y).is_some() => {
            PairKind::CapsuleCapsule
        }
        (Solid(x), Solid(y)) if radius(x).is_some() && radius(y).is_some() => {
            PairKind::SphereSphere
        }
        (Solid(_), Solid(_)) | (Solid(_), Concave(_)) | (Concave(_), Solid(_)) => {
            PairKind::ConvexConvex
        }
        _ => return None,
    })
}

fn convex_pair(
    shapes: [Collider<'_>; 2],
    world: [Transform; 2],
    state: ConvexState<'_>,
    cache: &mut Contacts,
    mut add: impl FnMut(&mut Contacts, Contact),
) {
    let threshold = cache.contact_breaking_threshold();
    let mut report = |hit| add(cache, hit);
    let [a, b] = shapes;
    if let [Collider::Primitive(x @ Shape::Box { .. }), Collider::Primitive(y @ Shape::Box { .. })] =
        shapes
    {
        for p in box_box_contacts(x, world[0], y, world[1]).unwrap() {
            report(Contact {
                normal_on_b: p.normal_on_b,
                point_on_b: p.point_on_b,
                distance: p.distance,
            });
        }
        return;
    }
    if let [Some((x, i)), Some((y, j))] = shapes.map(capsule) {
        if let Some((normal_on_b, point_on_b, distance)) =
            capsule_axes_contact([x, y], world, [i, j], threshold)
        {
            if distance < threshold {
                report(Contact {
                    normal_on_b,
                    point_on_b,
                    distance,
                });
            }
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
    state.process(shapes, world, cache, add);
}

/// 各タグは物体 A/B の [部品番号, 三角形または子の番号]。該当しない値は -1。
pub type Contacts = PairManifold<(), [[i32; 2]; 2]>;

struct CachedPair {
    cache: Contacts,
    visited: bool,
    separation: Option<Box<SeparatingDistance>>,
}

/// 同じ二物体の接触をフレーム間で保持する。形状自体を差し替える場合は clear する。
pub struct CollisionPair {
    threshold: Option<f32>,
    pub plane_contacts: PlaneContacts,
    pub convex_contacts: ConvexContacts,
    pub solver: Solver,
    simplex: VoronoiSimplexSolver,
    revisions: [Option<u64>; 2],
    caches: BTreeMap<[i32; 2], CachedPair>,
}
/// 既定では各子の組について、小さい方の角運動半径の 2% をしきい値にする。
impl Default for CollisionPair {
    fn default() -> Self {
        Self {
            threshold: None,
            plane_contacts: PlaneContacts::default(),
            convex_contacts: ConvexContacts::default(),
            solver: Solver::Epa,
            simplex: VoronoiSimplexSolver::default(),
            revisions: [None; 2],
            caches: BTreeMap::new(),
        }
    }
}
impl CollisionPair {
    pub fn new(threshold: f32) -> Self {
        Self {
            threshold: Some(threshold),
            ..Self::default()
        }
    }
    pub fn clear(&mut self) {
        self.caches.clear();
    }
    /// 平面との接触は常に凸形状が A、平面が B。入力の反転は kind() で判別できる。
    pub fn manifolds(&self) -> impl Iterator<Item = &Contacts> {
        self.caches.values().map(|pair| &pair.cache)
    }
    pub fn manifolds_mut(&mut self) -> impl Iterator<Item = &mut Contacts> {
        self.caches.values_mut().map(|pair| &mut pair.cache)
    }

    pub fn process(&mut self, shapes: [CollisionShape<'_>; 2], bodies: [ContactBody; 2]) {
        self.process_with(shapes, bodies, |_, _| {});
    }
    /// gContactAddedCallback 相当。カスタム材質を指定した組ではこちらを呼ぶ。
    /// 接触点を新規追加または置換した直後、座標の更新前に摩擦や反発係数を調整できる。
    pub fn process_with(
        &mut self,
        shapes: [CollisionShape<'_>; 2],
        bodies: [ContactBody; 2],
        mut on_added: impl FnMut(&mut ContactPoint, [[i32; 2]; 2]),
    ) {
        let revisions = shapes.map(CollisionShape::revision);
        if revisions != self.revisions {
            self.clear();
            self.revisions = revisions;
        }
        let [a, b] = shapes.map(CollisionShape::canonical);
        let [wa, wb] = bodies.map(|body| body.world);
        // 子の局所座標ではなく親の座標でキャッシュを維持する。
        for pair in self.caches.values_mut() {
            pair.visited = false;
        }
        a.visit(wa, b, wb, |a, ta, i| {
            b.visit(wb, a, ta, |b, tb, j| {
                let Some(kind) = pair_kind(a, b) else {
                    return;
                };
                let key = [i, j];
                let CachedPair {
                    cache,
                    visited,
                    separation,
                } = self.caches.entry(key).or_insert_with(|| {
                    let threshold = self.threshold.unwrap_or_else(|| {
                        a.angular_motion_disc().min(b.angular_motion_disc()) * 0.02
                    });
                    CachedPair {
                        cache: Contacts::for_kind(threshold, kind),
                        visited: false,
                        separation: None,
                    }
                });
                let reverse = matches!(kind, PairKind::ConvexPlane { swapped: true });
                let [root_a, root_b] = if reverse { [wb, wa] } else { [wa, wb] };
                if i >= 0 || j >= 0 {
                    cache.refresh(root_a, root_b);
                }
                let mut tags = [[-1, i], [-1, j]];
                if reverse {
                    tags.swap(0, 1);
                }
                let mut add = |cache: &mut Contacts, hit: Contact, tags| {
                    cache.add_tagged_with(
                        hit.normal_on_b,
                        hit.point_on_b,
                        hit.distance,
                        bodies,
                        tags,
                        &mut on_added,
                    )
                };
                match (a, b) {
                    (CollisionShape::Convex(x), CollisionShape::Plane { normal, constant })
                    | (CollisionShape::Plane { normal, constant }, CollisionShape::Convex(x)) => {
                        let world = if reverse { [tb, ta] } else { [ta, tb] };
                        plane_pair(
                            self.plane_contacts,
                            x,
                            (normal, constant),
                            world,
                            cache,
                            |cache, hit| add(cache, hit, tags),
                        );
                    }
                    (CollisionShape::Convex(x), CollisionShape::Convex(y)) => {
                        convex_pair(
                            [x, y],
                            [ta, tb],
                            ConvexState {
                                config: self.convex_contacts,
                                solver: self.solver,
                                simplex: &mut self.simplex,
                                separation,
                            },
                            cache,
                            |cache, hit| add(cache, hit, tags),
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
                                // 旧版は各三角形の判定ごとに一時アルゴリズムを作る。
                                ConvexState {
                                    config: self.convex_contacts,
                                    solver: self.solver,
                                    simplex: &mut self.simplex,
                                    separation: &mut None,
                                },
                                cache,
                                |cache, hit| {
                                    add(cache, if swap { swapped(hit) } else { hit }, tags)
                                },
                            );
                        });
                    }
                    _ => return,
                }
                cache.refresh(root_a, root_b);
                *visited = true;
            });
        });
        self.caches.retain(|_, pair| pair.visited);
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
    match (a.shape.canonical(), b.shape.canonical()) {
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
    let mut result = None;
    sweep_hits(sweep, shape, t, allowed, limit, &mut |hit| {
        result = Some(hit);
        hit.fraction
    });
    result
}

pub(crate) fn sweep_hits(
    sweep: crate::continuous::Sweep<'_>,
    shape: CollisionShape<'_>,
    t: Transform,
    allowed: f32,
    mut limit: f32,
    report: &mut dyn FnMut(crate::continuous::Hit) -> f32,
) -> f32 {
    use crate::{
        continuous::{ConvexShape, Target},
        gjk_epa::SupportMap,
    };
    let hit = match shape {
        CollisionShape::Plane { normal, constant } => sweep.object_query_single(
            Target::Primitive(Shape::StaticPlane { normal, constant }),
            t,
            allowed,
            limit,
        ),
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
        CollisionShape::Compound(c) => {
            for &(local, child) in c.children() {
                if limit == 0. {
                    break;
                }
                limit = sweep_hits(
                    sweep,
                    CollisionShape::Convex(Collider::Convex(child)),
                    t.multiply(local),
                    allowed,
                    limit,
                    report,
                );
            }
            return limit;
        }
        CollisionShape::Concave(s) => {
            let local = crate::continuous::Sweep {
                from: t.inverse().multiply(sweep.from),
                to: t.inverse().multiply(sweep.to),
                ..sweep
            };
            let (min, max) = local.temporal_aabb();
            let min = min.add(local.from.origin);
            let max = max.add(local.from.origin);
            s.process(Aabb { min, max }, |tri| {
                if limit == 0. {
                    return;
                }
                let vertices = [(tri.points, [tri.part as i32, tri.index as i32])];
                if let Some(hit) = sweep.object_query_single(
                    Target::Triangles {
                        triangles: &vertices,
                        margin: s.margin(),
                    },
                    t,
                    allowed,
                    limit,
                ) {
                    limit = report(hit);
                }
            });
            return limit;
        }
    };
    hit.map_or(limit, report)
}
