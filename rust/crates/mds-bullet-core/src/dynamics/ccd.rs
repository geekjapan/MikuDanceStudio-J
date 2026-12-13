//! Altered Rust translation of btContinuousDynamicsWorld and btGjkConvexCast.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.
use super::*;
use crate::{
    continuous::Hit, dispatcher::needs_collision, gjk_pair::query_points, math::Transform,
    shape::Shape, simplex::VoronoiSimplexSolver,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Ccd {
    pub motion_threshold: f32,
    pub swept_sphere_radius: f32,
}

/// Linear CCD leaves rotations unchanged. Unlike btContinuousConvexCollision
/// it uses the GJK pair detector without a penetration depth solver.
pub fn gjk_convex_cast(
    shapes: [Shape; 2],
    from: [Transform; 2],
    to: [Transform; 2],
    allowed: f32,
) -> Option<Hit> {
    if shapes
        .iter()
        .any(|s| matches!(s, Shape::StaticPlane { .. }))
    {
        return None;
    }
    let mut simplex = VoronoiSimplexSolver::default();
    let mut query =
        |transforms| query_points(shapes, transforms, 1e18, &mut simplex, false).contact;
    let mut point = query(from)?;
    let rel = to[0]
        .origin
        .sub(from[0].origin)
        .sub(to[1].origin.sub(from[1].origin));
    let mut fraction = 0.;
    let mut iterations = 0;
    while point.distance > 0.001 {
        if iterations >= 32 {
            return None;
        }
        iterations += 1;
        let next = fraction - point.distance / rel.dot(point.normal_on_b);
        if next > 1. || next <= fraction || !next.is_finite() {
            return None;
        }
        fraction = next;
        let transforms = std::array::from_fn(|i| Transform {
            origin: from[i]
                .origin
                .scale(1. - fraction)
                .add(to[i].origin.scale(fraction)),
            ..from[i]
        });
        // btPointCollector retains the closest witness over all iterations.
        if let Some(p) = query(transforms) {
            if p.distance < point.distance {
                point = p;
            }
        }
        if point.distance < 0. {
            break;
        }
    }
    if !(fraction > 0. && point.distance < 0.) && point.normal_on_b.dot(rel) >= -allowed {
        return None;
    }
    Some(Hit {
        point: point.point_on_b,
        normal: point.normal_on_b,
        fraction,
        triangle: None,
    })
}

pub(super) fn calculate_time_of_impacts(
    world: &mut DiscreteCollisionWorld,
    dt: f32,
    ccd: &[Ccd],
) -> f32 {
    let broad = &mut world.broadphase;
    for (i, data) in world.objects.data().iter().enumerate() {
        let state = world.objects.bodies()[i].snapshot();
        let (mut min, mut max) = data.shape.aabb(state.world);
        // The 2.75 continuous world expands by translation only.
        let motion = state.linear_velocity.scale(dt);
        for (axis, v) in motion.0.into_iter().enumerate() {
            if v > 0. {
                max.0[axis] += v;
            } else {
                min.0[axis] += v;
            }
        }
        broad.set_aabb(world.proxy_by_body[i], Aabb { min, max });
    }
    broad.calculate_overlapping_pairs(|key| world.dispatcher.release(key));
    let views = world.objects.dispatch_objects();
    let mut fractions = vec![1f32; views.len()];
    let mut earliest = 1f32;
    for pair in broad.pairs() {
        let ids = pair.proxies.map(|k| broad.owner(k));
        if !needs_collision(ids, &views) {
            continue;
        }
        let shapes = ids.map(|i| views[i].shape);
        // Dedicated sphere/sphere, box/box and plane algorithms return 1.
        if matches!(
            shapes,
            [Shape::Sphere { .. }, Shape::Sphere { .. }]
                | [Shape::Box { .. }, Shape::Box { .. }]
                | [Shape::StaticPlane { .. }, _]
                | [_, Shape::StaticPlane { .. }]
        ) {
            continue;
        }
        let from = ids.map(|i| views[i].contact.world);
        let to = ids.map(|i| world.objects.bodies()[i].snapshot().interpolation_world);
        if (0..2).all(|j| {
            let threshold = ccd[ids[j]].motion_threshold;
            to[j].origin.sub(from[j].origin).length2() < threshold * threshold
        }) {
            continue;
        }
        for j in [1, 0] {
            let mut cast = shapes;
            cast[j] = Shape::Sphere {
                radius: ccd[ids[j]].swept_sphere_radius,
            };
            if let Some(hit) = gjk_convex_cast(cast, from, to, 0.) {
                earliest = earliest.min(hit.fraction);
                for i in ids {
                    fractions[i] = fractions[i].min(hit.fraction);
                }
            }
        }
    }
    for (o, f) in world.objects.solver_parts().1.iter_mut().zip(fractions) {
        o.hit_fraction = o.hit_fraction.min(f);
    }
    earliest
}

/// Apply the per-body swept-sphere clamp after the optional global TOI pass.
pub(super) fn integrate(world: &mut DiscreteCollisionWorld, dt: f32, ccd: &[Ccd]) {
    if ccd.iter().all(|c| c.motion_threshold == 0.) {
        world.objects.integrate_transforms(dt);
        return;
    }
    for n in 0..world.objects.non_static().len() {
        let i = world.objects.non_static()[n];
        world.objects.solver_parts().1[i].hit_fraction = 1.;
        if !world.objects.objects()[i].activation.is_active()
            || world.objects.data()[i].collision_flags & 3 != 0
        {
            continue;
        }
        let from = world.objects.bodies()[i].snapshot().world;
        let mut predicted = world.objects.bodies()[i].predict_transform(dt);
        let delta = predicted.origin.sub(from.origin);
        let threshold = ccd[i].motion_threshold;
        if threshold > 0. && delta.length2() > threshold * threshold {
            let fraction = sweep_sphere(world, i, ccd[i].swept_sphere_radius, from, predicted);
            if fraction < 1. {
                predicted = world.objects.bodies()[i].predict_transform(dt * fraction);
                world.objects.solver_parts().1[i].hit_fraction = 0.;
            }
        }
        world.objects.solver_parts().0[i].set_center_of_mass_transform(predicted);
    }
}

fn sweep_sphere(
    world: &DiscreteCollisionWorld,
    i: usize,
    radius: f32,
    from: Transform,
    to: Transform,
) -> f32 {
    use crate::continuous::{ConvexShape, Sweep, Target};
    let sweep = Sweep {
        shape: ConvexShape::Primitive(Shape::Sphere { radius }),
        from,
        to,
    };
    let delta = to.origin.sub(from.origin);
    let [group, mask] = world.objects.data()[i].filter;
    let mut fraction = 1.;
    for (j, data) in world.objects.data().iter().enumerate() {
        if i == j
            || group & data.filter[1] == 0
            || mask & data.filter[0] == 0
            || !world.objects.objects()[j].contact_response
        {
            continue;
        }
        if world.objects.objects()[i].contact_response
            && world.manifolds().iter().any(|m| {
                (m.bodies == [i, j] || m.bodies == [j, i]) && !m.manifold.contacts().is_empty()
            })
        {
            continue;
        }
        let t = world.objects.bodies()[j].snapshot().world;
        if let Some(hit) = sweep.object_query_single(Target::Primitive(data.shape), t, 0., fraction)
        {
            if hit.normal.dot(delta) < 0. {
                fraction = hit.fraction;
            }
        }
    }
    fraction
}
