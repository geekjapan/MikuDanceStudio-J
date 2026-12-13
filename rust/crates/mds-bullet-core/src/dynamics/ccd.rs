//! Altered Rust translation of btContinuousDynamicsWorld.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.
use super::*;
use crate::{
    dispatcher::needs_collision,
    math::Transform,
    narrowphase::{convex_time_of_impact, CcdMotion, Collider},
    shape::Shape,
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Ccd {
    pub motion_threshold: f32,
    pub swept_sphere_radius: f32,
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
        let motions = ids.map(|i| CcdMotion {
            shape: Collider::Primitive(views[i].shape),
            from: views[i].contact.world,
            to: world.objects.bodies()[i]
                .snapshot()
                .interpolation_world
                .origin,
            radius: ccd[i].swept_sphere_radius,
            squared_threshold: ccd[i].motion_threshold * ccd[i].motion_threshold,
        });
        let mut pair_fractions = ids.map(|i| fractions[i]);
        earliest = earliest.min(convex_time_of_impact(motions, &mut pair_fractions));
        for (i, value) in ids.into_iter().zip(pair_fractions) {
            fractions[i] = value;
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
