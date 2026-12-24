//! Altered Rust translation of Bullet 2.75 narrowphase and persistent manifold.
//! Includes the vendored MMD local-coordinate patches. See mod.rs for zlib notice.

use super::box_box::box_box_contacts;
use super::math::{Basis, Quat, Transform, Vec3};
use super::shape::Shape;
use super::simplex::VoronoiSimplexSolver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairKind {
    SphereSphere,
    BoxBox,
    CapsuleCapsule,
    ConvexConvex,
    /// Manifold body A is the convex input and body B is the plane input.
    ConvexPlane {
        swapped: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct ContactBody {
    pub world: Transform,
    pub friction: f32,
    pub restitution: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactPoint {
    pub local_a: Vec3,
    pub local_b: Vec3,
    pub world_a: Vec3,
    pub world_b: Vec3,
    pub normal_on_b: Vec3,
    pub distance: f32,
    pub combined_friction: f32,
    pub combined_restitution: f32,
    pub applied_impulse: f32,
    pub lateral_impulses: [f32; 2],
    pub lifetime: i32,
    pub lateral_initialized: bool,
    pub lateral_directions: [Vec3; 2],
}

impl ContactPoint {
    pub const EMPTY: Self = Self {
        local_a: Vec3::ZERO,
        local_b: Vec3::ZERO,
        world_a: Vec3::ZERO,
        world_b: Vec3::ZERO,
        normal_on_b: Vec3::ZERO,
        distance: 0.0,
        combined_friction: 0.0,
        combined_restitution: 0.0,
        applied_impulse: 0.0,
        lateral_impulses: [0.0; 2],
        lifetime: 0,
        lateral_initialized: false,
        lateral_directions: [Vec3::ZERO; 2],
    };
}

/// 通常の形状対ではタグはゼロサイズ。メッシュでは接触点に三角形番号などを対応付ける。
#[derive(Clone)]
pub struct PairManifold<S = Shape, T = ()> {
    shapes: [S; 2],
    tags: [T; 4],
    kind: PairKind,
    threshold: f32,
    points: [ContactPoint; 4],
    count: usize,
}

impl PairManifold {
    pub fn new(shape0: Shape, shape1: Shape) -> Option<Self> {
        use Shape::*;
        let kind = match (shape0, shape1) {
            (Sphere { .. }, Sphere { .. }) => PairKind::SphereSphere,
            (Box { .. }, Box { .. }) => PairKind::BoxBox,
            (CapsuleY { .. }, CapsuleY { .. }) => PairKind::CapsuleCapsule,
            (Sphere { .. } | Box { .. } | CapsuleY { .. }, StaticPlane { .. }) => {
                PairKind::ConvexPlane { swapped: false }
            }
            (StaticPlane { .. }, Sphere { .. } | Box { .. } | CapsuleY { .. }) => {
                PairKind::ConvexPlane { swapped: true }
            }
            (
                Sphere { .. } | Box { .. } | CapsuleY { .. },
                Sphere { .. } | Box { .. } | CapsuleY { .. },
            ) => PairKind::ConvexConvex,
            _ => return None,
        };
        let a = shape0.angular_motion_disc() * 0.02;
        let b = shape1.angular_motion_disc() * 0.02;
        Some(Self {
            shapes: [shape0, shape1],
            tags: [(); 4],
            kind,
            threshold: if a < b { a } else { b },
            points: [ContactPoint::EMPTY; 4],
            count: 0,
        })
    }

    pub fn shapes(&self) -> &[Shape; 2] {
        &self.shapes
    }
    pub fn process(
        &mut self,
        body0: ContactBody,
        body1: ContactBody,
        simplex: &mut VoronoiSimplexSolver,
    ) {
        let bodies = [body0, body1];
        match self.kind {
            PairKind::ConvexConvex => {
                let sum = self.shapes[1].margin() as f64
                    + (self.threshold as f64 + self.shapes[0].margin() as f64);
                if let Some(point) = super::gjk_pair::closest_points(
                    self.shapes,
                    [body0.world, body1.world],
                    (sum * sum) as f32,
                    simplex,
                )
                .contact
                {
                    self.add_contact(point.normal_on_b, point.point_on_b, point.distance, bodies);
                }
                self.refresh(body0.world, body1.world);
            }
            PairKind::SphereSphere => {
                let Shape::Sphere { radius: a } = self.shapes[0] else {
                    unreachable!()
                };
                let Shape::Sphere { radius: b } = self.shapes[1] else {
                    unreachable!()
                };
                let diff = body0.world.origin.sub(body1.world.origin);
                let length = diff.length();
                if length.partial_cmp(&(a + b)) != Some(std::cmp::Ordering::Greater) {
                    let normal = if length > f32::EPSILON {
                        diff.scale(1.0 / length)
                    } else {
                        Vec3([1.0, 0.0, 0.0])
                    };
                    self.add_contact(
                        normal,
                        body1.world.origin.add(normal.scale(b)),
                        length - (a + b),
                        bodies,
                    );
                }
                self.refresh(body0.world, body1.world);
            }
            PairKind::CapsuleCapsule => {
                if let Some((normal, point, distance)) = capsule_capsule_contact(
                    self.shapes[0],
                    body0.world,
                    self.shapes[1],
                    body1.world,
                    self.threshold,
                ) {
                    if distance < self.threshold {
                        self.add_contact(normal, point, distance, bodies);
                    }
                }
                self.refresh(body0.world, body1.world);
            }
            PairKind::BoxBox => {
                for point in
                    box_box_contacts(self.shapes[0], body0.world, self.shapes[1], body1.world)
                        .unwrap()
                {
                    self.add_contact(point.normal_on_b, point.point_on_b, point.distance, bodies);
                }
                self.refresh(body0.world, body1.world);
            }
            PairKind::ConvexPlane { swapped } => {
                self.plane_contact(Quat::IDENTITY, bodies, swapped);
                let convex = usize::from(swapped);
                let plane = 1 - convex;
                if self.count < 1 {
                    let Shape::StaticPlane { normal, .. } = self.shapes[plane] else {
                        unreachable!()
                    };
                    let axis = plane_space(normal);
                    let mut angle = 0.02 / self.shapes[convex].angular_motion_disc();
                    let limit = 0.125 * std::f32::consts::PI;
                    if angle > limit {
                        angle = limit;
                    }
                    let perturb = Quat::from_axis_angle(axis, angle);
                    let rotation =
                        Quat::from_axis_angle(normal, 0.0 * (2.0 * std::f32::consts::PI));
                    self.plane_contact(
                        rotation.inverse().multiply(perturb).multiply(rotation),
                        bodies,
                        swapped,
                    );
                }
                if self.count != 0 {
                    self.refresh(bodies[convex].world, bodies[plane].world);
                }
            }
        }
    }

    fn plane_contact(&mut self, perturb: Quat, bodies: [ContactBody; 2], swapped: bool) {
        let convex = usize::from(swapped);
        let plane = 1 - convex;
        let Shape::StaticPlane { normal, constant } = self.shapes[plane] else {
            unreachable!()
        };
        let original = bodies[convex].world;
        let plane_world = bodies[plane].world;
        let convex_in_plane = plane_world.inverse().multiply(original);
        let perturbed = Transform {
            basis: original.basis.multiply(Basis::from_rotation(perturb)),
            ..original
        };
        let plane_in_convex = perturbed.inverse().multiply(plane_world);
        let support = self.shapes[convex]
            .supporting_vertex(plane_in_convex.basis.apply(normal.negate()))
            .unwrap();
        let vertex = convex_in_plane.apply(support);
        let distance = normal.dot(vertex) - constant;
        let projected = vertex.sub(normal.scale(distance));
        if distance < self.threshold {
            self.add_contact(
                plane_world.basis.apply(normal),
                plane_world.apply(projected),
                distance,
                bodies,
            );
        }
    }

    fn add_contact(
        &mut self,
        normal: Vec3,
        world_b: Vec3,
        distance: f32,
        bodies: [ContactBody; 2],
    ) {
        self.add_tagged(normal, world_b, distance, bodies, ());
    }
}

impl<T: Copy + Default> PairManifold<(), T> {
    /// 外部の衝突アルゴリズムが生成する接触を、標準と同じ四点制限で管理する。
    pub fn for_contacts(threshold: f32) -> Self {
        Self::for_kind(threshold, PairKind::ConvexConvex)
    }
    pub(crate) fn for_kind(threshold: f32, kind: PairKind) -> Self {
        Self {
            shapes: [(); 2],
            kind,
            threshold,
            points: [ContactPoint::EMPTY; 4],
            tags: [T::default(); 4],
            count: 0,
        }
    }
}

impl<S, T: Copy> PairManifold<S, T> {
    pub fn kind(&self) -> PairKind {
        self.kind
    }
    pub fn contact_breaking_threshold(&self) -> f32 {
        self.threshold
    }
    pub fn contacts(&self) -> &[ContactPoint] {
        &self.points[..self.count]
    }

    pub fn clear_contacts(&mut self) {
        self.count = 0;
    }

    pub fn contacts_mut(&mut self) -> &mut [ContactPoint] {
        &mut self.points[..self.count]
    }

    pub fn tags(&self) -> &[T] {
        &self.tags[..self.count]
    }

    pub fn add_tagged(
        &mut self,
        normal: Vec3,
        world_b: Vec3,
        distance: f32,
        bodies: [ContactBody; 2],
        tag: T,
    ) {
        self.add_tagged_with(normal, world_b, distance, bodies, tag, |_, _| {});
    }

    pub(crate) fn add_tagged_with(
        &mut self,
        normal: Vec3,
        world_b: Vec3,
        distance: f32,
        bodies: [ContactBody; 2],
        tag: T,
        on_added: impl FnOnce(&mut ContactPoint, T),
    ) {
        if distance > self.threshold {
            return;
        }
        let swapped = matches!(self.kind, PairKind::ConvexPlane { swapped: true });
        let world_a = world_b.add(normal.scale(distance));
        let (local_a, local_b) = if swapped {
            (
                local_point(bodies[1].world, world_a, [2, 1, 1]),
                local_point(bodies[0].world, world_b, [0, 0, 0]),
            )
        } else {
            (
                local_point(bodies[0].world, world_a, [0, 0, 0]),
                local_point(bodies[1].world, world_b, [1, 0, 0]),
            )
        };
        let friction = (bodies[0].friction * bodies[1].friction).clamp(-10.0, 10.0);
        let index = self.insert(ContactPoint {
            local_a,
            local_b,
            world_a,
            world_b,
            normal_on_b: normal,
            distance,
            combined_friction: friction,
            combined_restitution: bodies[0].restitution * bodies[1].restitution,
            ..ContactPoint::EMPTY
        });
        self.tags[index] = tag;
        on_added(&mut self.points[index], tag);
    }

    fn nearest(&self, point: ContactPoint) -> Option<usize> {
        let mut shortest = self.threshold * self.threshold;
        let mut nearest = None;
        for (i, old) in self.contacts().iter().enumerate() {
            let distance = old.local_a.sub(point.local_a).length2();
            if distance < shortest {
                shortest = distance;
                nearest = Some(i);
            }
        }
        nearest
    }

    fn replacement(&self, point: ContactPoint) -> usize {
        let mut deepest = None;
        let mut distance = point.distance;
        for (i, old) in self.points.iter().enumerate() {
            if old.distance < distance {
                distance = old.distance;
                deepest = Some(i);
            }
        }
        let mut area = [0.0; 4];
        for (i, (a, b, c)) in [(1, 3, 2), (0, 3, 2), (0, 3, 1), (0, 2, 1)]
            .into_iter()
            .enumerate()
        {
            if deepest != Some(i) {
                area[i] = point
                    .local_a
                    .sub(self.points[a].local_a)
                    .cross(self.points[b].local_a.sub(self.points[c].local_a))
                    .length2();
            }
        }
        let mut index = 0;
        let mut maximum = -1e18;
        for (i, value) in area.into_iter().enumerate() {
            if value.abs() > maximum {
                maximum = value.abs();
                index = i;
            }
        }
        index
    }

    fn insert(&mut self, mut point: ContactPoint) -> usize {
        let index = if let Some(index) = self.nearest(point) {
            let old = self.points[index];
            point.lifetime = old.lifetime;
            point.applied_impulse = old.applied_impulse;
            point.lateral_impulses = old.lateral_impulses;
            index
        } else if self.count == 4 {
            self.replacement(point)
        } else {
            self.count += 1;
            self.count - 1
        };
        self.points[index] = point;
        index
    }

    fn remove(&mut self, index: usize) {
        self.count -= 1;
        if index != self.count {
            self.points[index] = self.points[self.count];
            self.tags[index] = self.tags[self.count];
        }
    }

    pub fn refresh(&mut self, a: Transform, b: Transform) {
        for point in self.points[..self.count].iter_mut().rev() {
            point.world_a = a.apply(point.local_a);
            point.world_b = b.apply(point.local_b);
            point.distance = point.world_a.sub(point.world_b).dot(point.normal_on_b);
            point.lifetime += 1;
        }
        for i in (0..self.count).rev() {
            let point = self.points[i];
            if !matches!(
                point.distance.partial_cmp(&self.threshold),
                Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            ) {
                self.remove(i);
            } else {
                let projected = point.world_a.sub(point.normal_on_b.scale(point.distance));
                if point.world_b.sub(projected).length2() > self.threshold * self.threshold {
                    self.remove(i);
                }
            }
        }
    }
}

fn local_point(transform: Transform, point: Vec3, order: [u8; 3]) -> Vec3 {
    let value = point.sub(transform.origin).0;
    Vec3(std::array::from_fn(|i| {
        let [x, y, z] = std::array::from_fn(|j| transform.basis.0[j][i] * value[j]);
        match order[i] {
            1 => (x + z) + y,
            2 => (y + z) + x,
            _ => (z + y) + x,
        }
    }))
}

pub(crate) fn plane_space(n: Vec3) -> Vec3 {
    let [x, y, z] = n.0;
    if z.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        let k = 1.0 / (y * y + z * z).sqrt();
        Vec3([0.0, -z * k, y * k])
    } else {
        let k = 1.0 / (x * x + y * y).sqrt();
        Vec3([-y * k, x * k, 0.0])
    }
}

#[cfg(test)]
#[path = "../../tests/pure_bullet/contacts.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/pure_bullet/box_box.rs"]
mod box_box_tests;

fn capsule_capsule_contact(
    shape_a: Shape,
    a: Transform,
    shape_b: Shape,
    b: Transform,
    threshold: f32,
) -> Option<(Vec3, Vec3, f32)> {
    capsule_axes_contact([shape_a, shape_b], [a, b], [1, 1], threshold)
}

/// Y 軸固定の MMD 経路と任意の軸を指定する拡張形状で同じ演算順を使う。
pub(crate) fn capsule_axes_contact(
    [shape_a, shape_b]: [Shape; 2],
    [a, b]: [Transform; 2],
    axes: [usize; 2],
    threshold: f32,
) -> Option<(Vec3, Vec3, f32)> {
    let Shape::CapsuleY {
        radius: ra,
        half_height: ha,
    } = shape_a
    else {
        unreachable!()
    };
    let Shape::CapsuleY {
        radius: rb,
        half_height: hb,
    } = shape_b
    else {
        unreachable!()
    };
    let da = Vec3(std::array::from_fn(|i| a.basis.0[i][axes[0]]));
    let db = Vec3(std::array::from_fn(|i| b.basis.0[i][axes[1]]));
    let tr = b.origin.sub(a.origin);
    let [x, y, z] = da.0;
    let dot = (db.0[2] * z + db.0[0] * x) + db.0[1] * y;
    let at = (tr.0[2] * z + tr.0[0] * x) + tr.0[1] * y;
    let bt = (tr.0[2] * db.0[2] + tr.0[1] * db.0[1]) + tr.0[0] * db.0[0];
    let denom = 1.0 - dot * dot;
    // Native comparisons are lower-first even for inverted or NaN raw bounds.
    let clamp_a = |value| {
        if value < -ha {
            -ha
        } else if value > ha {
            ha
        } else {
            value
        }
    };
    let mut ta = if denom == 0.0 {
        0.0
    } else {
        clamp_a((at - bt * dot) / denom)
    };
    let mut tb = ta * dot - bt;
    if tb < -hb {
        tb = -hb;
        ta = clamp_a(tb * dot + at);
    } else if tb > hb {
        tb = hb;
        ta = clamp_a(tb * dot + at);
    }
    let offset_b = db.scale(tb);
    let pts = tr.sub(da.scale(ta)).add(offset_b);
    let [px, py, pz] = pts.0;
    let len2 = (pz * pz + py * py) + px * px;
    let distance = (len2.sqrt() - ra) - rb;
    if distance > threshold {
        return None;
    }
    let normal = if len2 <= f32::EPSILON * f32::EPSILON {
        if z.abs() > 0.70710677 {
            let inv = 1.0 / (z * z + y * y).sqrt();
            Vec3([0.0, -(z * inv), inv * y])
        } else {
            let inv = 1.0 / (x * x + y * y).sqrt();
            Vec3([-(y * inv), x * inv, 0.0])
        }
    } else {
        pts.scale(-(1.0 / len2.sqrt()))
    };
    Some((
        normal,
        b.origin.add(offset_b).add(normal.scale(rb)),
        distance,
    ))
}

#[cfg(test)]
#[path = "../../tests/pure_bullet/capsule_capsule.rs"]
mod capsule_capsule_tests;
