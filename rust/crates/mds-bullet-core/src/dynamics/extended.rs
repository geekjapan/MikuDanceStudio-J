//! Altered Rust translation of Bullet 2.75 shape registration and dispatch.
//! See mds-bullet/src/core/mod.rs for the retained zlib notice.
use super::*;
use crate::{
    collision::{CollisionPair, CollisionShape, Contacts},
    contact_solver::ContactManifold,
    dispatcher::needs_collision,
    gjk_epa::SupportMap,
    math::Transform,
    narrowphase::Collider,
    raycast::{Ray, RayBroadphase, RayHit, RayShape, ShapeHit, Triangle},
    shape::Shape,
};
use std::collections::BTreeMap;

fn manifold_order<T>(mut ids: [T; 2], m: &Contacts) -> [T; 2] {
    if matches!(
        m.kind(),
        crate::contact::PairKind::ConvexPlane { swapped: true }
    ) {
        ids.swap(0, 1);
    }
    ids
}

struct ExtendedPair {
    collision: CollisionPair,
    threshold: f32,
}

#[derive(Default)]
pub(super) struct Extensions<'a> {
    pub(super) shapes: BTreeMap<usize, CollisionShape<'a>>,
    pairs: Vec<([usize; 2], ExtendedPair)>,
}
impl<'a> Extensions<'a> {
    pub(super) fn shape(&self, world: &DiscreteCollisionWorld, i: usize) -> CollisionShape<'a> {
        self.shapes.get(&i).copied().unwrap_or_else(|| {
            CollisionShape::Convex(Collider::Primitive(world.objects.data()[i].shape))
        })
    }
    pub(super) fn create(
        &mut self,
        world: &mut DiscreteCollisionWorld,
        mut desc: BodyDesc,
        shape: CollisionShape<'a>,
    ) -> Result<BodyHandle, InvalidArgument> {
        use CollisionShape::*;
        if let Plane {
            normal: Vec3([x, y, z]),
            constant,
        } = shape
        {
            desc.shape_kind = 3;
            desc.shape_params = [x, y, z, constant];
            return world.create_body(desc);
        }
        if let Convex(Collider::Primitive(s)) = shape {
            (desc.shape_kind, desc.shape_params) = match s {
                Shape::Sphere { radius } => (0, [radius, 0., 0., 0.]),
                Shape::CapsuleY {
                    radius,
                    half_height,
                } => (2, [radius, half_height * 2., 0., 0.]),
                Shape::Box {
                    half_extents_without_margin: h,
                } => {
                    let [x, y, z] = h.add(Vec3([s.margin(); 3])).0;
                    (1, [x, y, z, 0.])
                }
                Shape::StaticPlane {
                    normal: Vec3([x, y, z]),
                    constant,
                } => (3, [x, y, z, constant]),
            };
            return world.create_body(desc);
        }
        let mass = if desc.kinematic { 0. } else { desc.mass };
        let inertia = match shape {
            _ if mass == 0. => Vec3::ZERO,
            Convex(Collider::Convex(c)) => c.inertia(mass),
            Compound(c) => c.inertia(mass),
            _ => return Err(InvalidArgument),
        };
        let bounds = shape.bounds(desc.pose.transform());
        let local = shape.bounds(Transform::IDENTITY);
        if !inertia.0.iter().all(|&x| x.is_finite() && x >= 0.)
            || ![bounds, local].iter().all(|b| {
                (0..3).all(|i| {
                    b.min.0[i].is_finite() && b.max.0[i].is_finite() && b.min.0[i] <= b.max.0[i]
                })
            })
        {
            return Err(InvalidArgument);
        }
        // 基本形状専用の BodyData には原点を中心とする局所包囲箱を格納する。
        // DBVT と接触・レイ判定には常に本来の形状を使う。
        desc.shape_kind = 1;
        desc.shape_params = [0.; 4];
        for i in 0..3 {
            desc.shape_params[i] = local.min.0[i]
                .abs()
                .max(local.max.0[i].abs())
                .max(f32::EPSILON);
        }
        let handle = world.objects.create_public_body(desc)?;
        let i = world.objects.index(handle)?;
        if mass != 0. {
            let body = &mut world.objects.solver_parts().0[i];
            body.set_mass_properties(mass, inertia);
            body.update_inertia_tensor();
        }
        let [group, mask] = world.objects.data()[i].filter;
        world
            .proxy_by_body
            .push(world.broadphase.create_proxy(bounds, i, group, mask));
        self.shapes.insert(i, shape);
        Ok(handle)
    }

    pub(super) fn manifolds<'w>(
        &'w self,
        world: &'w DiscreteCollisionWorld,
    ) -> impl Iterator<Item = ([BodyHandle; 2], &'w Contacts)> + 'w {
        self.pairs.iter().flat_map(move |(key, p)| {
            let handles = key.map(|i| world.objects.body_handle(i));
            p.collision
                .manifolds()
                .map(move |m| (manifold_order(handles, m), m))
        })
    }

    pub(super) fn touching(&self, i: usize, j: usize) -> bool {
        self.pairs.iter().any(|&(ids, ref p)| {
            (ids == [i, j] || ids == [j, i])
                && p.collision.manifolds().any(|m| !m.contacts().is_empty())
        })
    }
    pub(super) fn contacts(&mut self) -> impl Iterator<Item = ContactManifold<'_>> {
        // 同じキャッシュを直接解くので前フレームの力積を再利用できる。
        self.pairs.iter_mut().flat_map(|(ids, p)| {
            let bodies = *ids;
            let threshold = p.threshold;
            p.collision.manifolds_mut().map(move |m| ContactManifold {
                bodies: manifold_order(bodies, m),
                points: m.contacts_mut(),
                processing_threshold: threshold,
            })
        })
    }

    pub(super) fn update_aabbs(&self, world: &mut DiscreteCollisionWorld) {
        if self.shapes.is_empty() {
            world.update_aabbs();
            return;
        }
        for i in 0..world.objects.data().len() {
            if let Some(shape) = self.shapes.get(&i) {
                let b = shape.bounds(world.objects.bodies()[i].snapshot().world);
                let pad = Vec3([0.02; 3]);
                let (min, max) = (b.min.sub(pad), b.max.add(pad));
                if world.objects.data()[i].collision_flags & 1 != 0 || max.sub(min).length2() < 1e12
                {
                    world
                        .broadphase
                        .set_aabb(world.proxy_by_body[i], Aabb { min, max });
                } else {
                    world.objects.solver_parts().1[i]
                        .activation
                        .set_activation_state(ActivationState::DisableSimulation);
                }
            } else {
                world
                    .update_single_aabb(world.objects.body_handle(i))
                    .expect("live body");
            }
        }
    }

    pub(super) fn detect(&mut self, world: &mut DiscreteCollisionWorld) {
        if self.shapes.is_empty() {
            world.perform_discrete_collision_detection();
            return;
        }
        self.update_aabbs(world);
        let broad = &mut world.broadphase;
        broad.calculate_overlapping_pairs(|key| world.dispatcher.release(key));
        let views = world.objects.dispatch_objects();
        let mut old: BTreeMap<_, _> = self.pairs.drain(..).collect();
        let owners: BTreeMap<_, _> = world
            .proxy_by_body
            .iter()
            .enumerate()
            .map(|(i, k)| (k.0, i))
            .collect();
        broad.for_each_algorithm(|keys, algorithm| {
            let ids = keys.map(|key| owners[&key.0]);
            if ids.iter().all(|i| !self.shapes.contains_key(i)) {
                world.dispatcher.near_pair(algorithm, ids, &views);
                return;
            }
            let active = needs_collision(ids, &views);
            let previous = old.remove(&ids);
            if !active && previous.is_none() {
                return;
            }
            let shapes = ids.map(|i| {
                self.shapes
                    .get(&i)
                    .copied()
                    .unwrap_or(CollisionShape::Convex(Collider::Primitive(views[i].shape)))
            });
            let mut pair = previous.unwrap_or_else(|| {
                let [a, b] = shapes.map(CollisionShape::contact_threshold);
                ExtendedPair {
                    collision: CollisionPair::new(a.min(b)),
                    threshold: views[ids[0]]
                        .processing_threshold
                        .min(views[ids[1]].processing_threshold),
                }
            });
            if active {
                pair.collision
                    .process(shapes, ids.map(|i| views[i].contact));
            }
            self.pairs.push((ids, pair));
        });
    }

    pub(super) fn sweep(
        &self,
        world: &DiscreteCollisionWorld,
        sweep: crate::continuous::Sweep<'_>,
        filter: [i16; 2],
        allowed: f32,
    ) -> Option<RayHit> {
        sweep.closest(&world.objects, &world.broadphase, filter, allowed, |i| {
            self.shape(world, i)
        })
    }

    pub(super) fn ray(
        &self,
        world: &DiscreteCollisionWorld,
        from: Vec3,
        to: Vec3,
        filter: [i16; 2],
    ) -> Option<RayHit> {
        if self.shapes.is_empty() {
            return world.ray_test(from, to, filter);
        }
        let mut closest = None;
        let mut limit = 1.;
        world
            .broadphase
            .candidates(from, to, crate::raycast::POINT, |i| {
                let [group, mask] = world.objects.data()[i].filter;
                if group & filter[1] != 0 && mask & filter[0] != 0 {
                    let t = world.objects.bodies()[i].snapshot().world;
                    if let Some(h) = cast_ray(Ray::new(from, to), self.shape(world, i), t) {
                        if h.fraction < limit {
                            limit = h.fraction;
                            closest = Some(RayHit {
                                body: world.objects.body_handle(i),
                                normal: h.normal,
                                point: h.point,
                                triangle: h.triangle,
                                fraction: limit,
                            });
                        }
                    }
                }
                limit != 0.
            });
        closest
    }
}

pub(super) fn cast_ray(ray: Ray, shape: CollisionShape<'_>, world: Transform) -> Option<ShapeHit> {
    match shape {
        CollisionShape::Plane { normal, constant } => ray.ray_test_single(
            RayShape::Primitive(Shape::StaticPlane { normal, constant }),
            world,
        ),
        CollisionShape::Convex(Collider::Primitive(s)) => {
            ray.ray_test_single(RayShape::Primitive(s), world)
        }
        CollisionShape::Convex(c) => ray.ray_test_single(
            RayShape::Convex(&|d| match c {
                Collider::Convex(s) => s.supporting_vertex(d),
                _ => c.support(d, true),
            }),
            world,
        ),
        CollisionShape::Compound(c) => c
            .children()
            .iter()
            .filter_map(|&(local, s)| {
                cast_ray(
                    ray,
                    CollisionShape::Convex(Collider::Convex(s)),
                    world.multiply(local),
                )
            })
            .min_by(|a, b| a.fraction.total_cmp(&b.fraction)),
        CollisionShape::Concave(s) => {
            let a = world.inverse_apply(ray.from);
            let b = world.inverse_apply(ray.to);
            let bounds = Aabb { min: a, max: a }.merge(Aabb { min: b, max: b });
            let mut triangles = Vec::new();
            s.process(bounds, |t| {
                triangles.push(Triangle {
                    vertices: t.points,
                    part: t.part as i32,
                    index: t.index as i32,
                })
            });
            ray.ray_test_single(RayShape::Triangles(&triangles), world)
        }
    }
}
