//! Altered Rust translation of Bullet 2.75 CollisionDispatch algorithms.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.

use crate::gjk_pair::Contact;
use crate::math::{Transform, Vec3};

mod box2d;
pub use box2d::box2d_contacts;

fn swapped(hit: Contact) -> Contact {
    Contact {
        normal_on_b: hit.normal_on_b.negate(),
        point_on_b: hit.point_on_b.add(hit.normal_on_b.scale(hit.distance)),
        distance: hit.distance,
    }
}

fn segment_distance(a: Vec3, b: Vec3, p: Vec3) -> (f32, Vec3) {
    let v = b.sub(a);
    let mut diff = p.sub(a);
    let mut t = v.dot(diff);
    if t > 0. {
        let vv = v.dot(v);
        if t < vv {
            t /= vv;
            diff = diff.sub(v.scale(t));
        } else {
            t = 1.;
            diff = diff.sub(v);
        }
    } else {
        t = 0.;
    }
    (diff.length2(), a.add(v.scale(t)))
}

/// SphereTriangleDetector。球の中心はワールド座標、三角形の頂点は局所座標。
pub fn sphere_triangle(
    center: Vec3,
    radius: f32,
    vertices: [Vec3; 3],
    world: Transform,
    threshold: f32,
    swap: bool,
) -> Option<Contact> {
    let c = world.inverse_apply(center);
    let [a, b, d] = vertices;
    let mut normal = b.sub(a).cross(d.sub(a));
    if normal.length2() == 0. {
        return None;
    }
    normal = normal.normalize();
    let mut dist = c.sub(a).dot(normal);
    if dist < 0. {
        normal = normal.negate();
        dist = -dist;
    }
    let shell = radius + threshold;
    if dist >= radius || dist >= shell {
        return None;
    }
    let edges = [(a, b), (b, d), (d, a)];
    let side = edges.map(|(p, q)| q.sub(p).cross(normal).dot(c.sub(p)));
    let point = if side.iter().all(|&s| s > 0.) || side.iter().all(|&s| s <= 0.) {
        c.sub(normal.scale(dist))
    } else {
        // 旧版は最短辺ではなく、許容距離内で最後に調べた辺を選ぶ。
        edges.into_iter().rev().find_map(|(p, q)| {
            let (distance, point) = segment_distance(p, q, c);
            (distance < shell * shell).then_some(point)
        })?
    };
    let v = c.sub(point);
    if v.length2() >= radius * radius {
        return None;
    }
    // 中心が面上のときはゼロ除算を避け、面法線を使う。
    let hit = Contact {
        normal_on_b: world.basis.apply(if v.length2() == 0. {
            normal
        } else {
            v.normalize()
        }),
        point_on_b: world.apply(point),
        distance: -(radius - v.length()),
    };
    Some(if swap { swapped(hit) } else { hit })
}

const FACES: [Vec3; 6] = [
    Vec3([-1., 0., 0.]),
    Vec3([0., -1., 0.]),
    Vec3([0., 0., -1.]),
    Vec3([1., 0., 0.]),
    Vec3([0., 1., 0.]),
    Vec3([0., 0., 1.]),
];

/// USE_BUGGY_SPHERE_BOX_ALGORITHM 有効時の専用判定。標準の GJK 経路には適用しない。
pub fn sphere_box(
    center: Vec3,
    radius: f32,
    half_without_margin: Vec3,
    margin: f32,
    world: Transform,
) -> Option<Contact> {
    let local = world.inverse_apply(center);
    let padding = Vec3([margin; 3]);
    let bounds = [
        half_without_margin.negate().add(padding),
        half_without_margin.sub(padding),
    ];
    let mut nearest = local;
    let mut exterior = false;
    let mut sep = -1e7;
    let mut normal = Vec3::ZERO;
    let mut corner = Vec3::ZERO;
    for (i, n) in FACES.into_iter().enumerate() {
        let plane = bounds[i / 3];
        let gap = nearest.sub(plane).dot(n);
        if gap > 0. {
            nearest = nearest.sub(n.scale(gap));
            exterior = true;
        }
        let depth = local.sub(plane).dot(n) - radius;
        if depth > sep {
            normal = n;
            corner = plane;
            sep = depth;
        }
    }
    let (p, q, distance) = if exterior {
        let n = local.sub(nearest).normalize();
        let p = nearest.add(n.scale(margin));
        let q = local.sub(n.scale(radius));
        if q.sub(p).dot(n) > 0. {
            return None;
        }
        let p = world.apply(p);
        let q = world.apply(q);
        let d2 = p.sub(q).length2();
        if d2 <= f32::EPSILON {
            return None;
        }
        (p, q, -d2.sqrt())
    } else {
        if sep > 0. {
            return None;
        }
        let p = local.sub(normal.scale(normal.dot(local.sub(corner))));
        (
            world.apply(p),
            world.apply(p.add(normal.scale(sep))),
            sep - margin,
        )
    };
    Some(Contact {
        point_on_b: p,
        normal_on_b: p.sub(q).normalize(),
        distance,
    })
}

mod perturb;
pub use perturb::{ConvexContacts, SeparatingDistance};
mod plane;
pub use plane::PlaneContacts;
mod dispatch;
pub use dispatch::{
    surface_time_of_impact, time_of_impact, CollisionMotion, CollisionPair, CollisionShape,
    Contacts, Surface,
};

pub(crate) use dispatch::{sweep_hit, sweep_hits};
