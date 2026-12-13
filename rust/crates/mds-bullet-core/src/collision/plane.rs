//! Altered Rust translation of btConvexPlaneCollisionAlgorithm.
//! See mds-bullet/src/core/mod.rs for the retained zlib notice.
use super::{Contact, Contacts};
use crate::{
    contact::plane_space,
    gjk_epa::SupportMap,
    math::{Basis, Quat, Transform, Vec3},
    narrowphase::Collider,
};

/// 最初の接触候補を追加した後、点数が minimum 未満なら法線周りを等分して追加検査する。
#[derive(Clone, Copy, Debug)]
pub struct PlaneContacts {
    pub iterations: usize,
    pub minimum: usize,
}
impl Default for PlaneContacts {
    fn default() -> Self {
        Self {
            iterations: 1,
            minimum: 1,
        }
    }
}

pub(super) fn plane_pair(
    config: PlaneContacts,
    shape: Collider<'_>,
    (normal, constant): (Vec3, f32),
    [original, plane]: [Transform; 2],
    cache: &mut Contacts,
    mut report: impl FnMut(&mut Contacts, Contact),
) {
    let convex_in_plane = plane.inverse().multiply(original);
    let mut test = |perturb: Quat, cache: &mut Contacts| {
        let perturbed = Transform {
            basis: original.basis.multiply(Basis::from_rotation(perturb)),
            ..original
        };
        let dir = perturbed
            .inverse()
            .multiply(plane)
            .basis
            .apply(normal.negate());
        let vertex = match shape {
            Collider::Primitive(s) => s.supporting_vertex(dir).unwrap(),
            Collider::Convex(c) => c.supporting_vertex(dir),
            Collider::Triangle(..) => shape.support(dir, true),
        };
        let point = convex_in_plane.apply(vertex);
        let depth = normal.dot(point) - constant;
        if depth < cache.contact_breaking_threshold() {
            let projected = point.sub(normal.scale(depth));
            report(
                cache,
                Contact {
                    normal_on_b: plane.basis.apply(normal),
                    point_on_b: plane.apply(projected),
                    distance: depth,
                },
            );
        }
    };
    test(Quat::IDENTITY, cache);
    if config.iterations == 0 || cache.contacts().len() >= config.minimum {
        return;
    }
    let radius = super::CollisionShape::Convex(shape).angular_motion_disc();
    let angle = (0.02 / radius).min(0.125 * std::f32::consts::PI);
    let perturb = Quat::from_axis_angle(plane_space(normal), angle);
    let step = std::f32::consts::TAU / config.iterations as f32;
    for i in 0..config.iterations {
        let rot = Quat::from_axis_angle(normal, (i as f32) * step);
        test(rot.inverse().multiply(perturb).multiply(rot), cache);
    }
}
