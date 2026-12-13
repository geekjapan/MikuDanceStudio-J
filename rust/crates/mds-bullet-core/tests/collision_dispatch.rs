//! 56cc6c79 の btCollisionDispatcher の接触点と gContactAddedCallback の呼び出し順を比較。
//! 各行は形状対番号・回転番号二つ・原点二つ | コール数・しきい値・接触点列。
//! 各点は両側のタグ、法線、B上の座標、深さ、両側の局所座標、摩擦、反発を順に記録する。
use mds_bullet_core::{
    collision::{CollisionPair, CollisionShape, PlaneContacts},
    contact::ContactBody,
    convex::{Axis, Convex},
    math::{Basis, Transform, Vec3},
    mesh::Compound,
    narrowphase::Collider,
    shape::Shape,
};
fn transform(origin: Vec3, r: i32) -> Transform {
    let basis = match r {
        1 => Basis([[0.8, -0.6, 0.], [0.6, 0.8, 0.], [0., 0., 1.]]),
        2 => Basis([[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]]),
        _ => Transform::IDENTITY.basis,
    };
    Transform { origin, basis }
}
fn query(input: &str) -> String {
    use std::fmt::Write;
    let mut fields = input.split_whitespace();
    let kind: i32 = fields.next().unwrap().parse().unwrap();
    let ra = fields.next().unwrap().parse().unwrap();
    let rb = fields.next().unwrap().parse().unwrap();
    let mut v = || {
        Vec3(std::array::from_fn(|_| {
            fields.next().unwrap().parse().unwrap()
        }))
    };
    let world = [transform(v(), ra), transform(v(), rb)];
    let bodies = world.map(|world| ContactBody {
        world,
        friction: 0.5,
        restitution: 0.,
    });
    let primitive = |s| CollisionShape::Convex(Collider::Primitive(s));
    let solid = |s| CollisionShape::Convex(Collider::Convex(s));
    let sphere = primitive(Shape::Sphere { radius: 0.85 });
    let box_shape = |half: Vec3| {
        primitive(Shape::Box {
            half_extents_without_margin: half.sub(Vec3([0.04; 3])),
        })
    };
    let box1 = box_shape(Vec3([1.5, 1., 0.75]));
    let plane = CollisionShape::plane(Vec3([0., 1., 0.]), 0.15);
    let tilted = CollisionShape::plane(Vec3([0.5, 1., -0.25]), 0.15);
    let x = solid(Convex::Capsule {
        radius: 0.4,
        height: 2.,
        axis: Axis::X,
    });
    let z = solid(Convex::Capsule {
        radius: 0.5,
        height: 1.5,
        axis: Axis::Z,
    });
    let cylinder = Convex::Cylinder {
        half: Vec3([1., 0.8, 1.]),
        axis: Axis::Y,
    };
    let mut compound = Compound::default();
    compound.add_child(transform(Vec3([1., 0., 0.]), 1), cylinder);
    let a = Vec3([1., 1., 0.]);
    let b = Vec3([-1., 1., 0.]);
    let c = Vec3([0., -1., 1.]);
    let points = [a, b, Vec3([0., -1., -1.]), c];
    let shapes = match kind {
        0 => [box1, box_shape(Vec3([1., 1.25, 0.875]))],
        1 => [x, z],
        2 => [
            z,
            primitive(Shape::CapsuleY {
                radius: 0.6,
                half_height: 0.625,
            }),
        ],
        3 => [sphere, plane],
        4 => [solid(cylinder), tilted],
        5 => [
            tilted,
            solid(Convex::Cone {
                radius: 0.8,
                height: 1.6,
                axis: Axis::Y,
            }),
        ],
        6 => [
            solid(Convex::Hull {
                points: &points,
                scale: Vec3([1.; 3]),
            }),
            tilted,
        ],
        7 => [x, plane],
        8 => [box1, plane],
        9 => [plane, box1],
        10 | 12 => [CollisionShape::Compound(&compound), plane],
        13 => [plane, CollisionShape::Compound(&compound)],
        11 => [solid(Convex::Triangle([a, b, c])), tilted],
        _ => unreachable!(),
    };
    let mut pair = CollisionPair::default();
    if matches!(kind, 8 | 9 | 12 | 13) {
        pair.plane_contacts = PlaneContacts {
            iterations: 4,
            minimum: 3,
        };
    }
    let mut calls = 0;
    pair.process_with(shapes, bodies, |pt, tag| {
        calls += 1;
        pt.combined_friction += calls as f32 * 0.125;
        pt.combined_restitution = (tag[0][1] + 1) as f32 * 0.5 + (tag[1][1] + 1) as f32 * 0.25;
    });
    let mut out = format!(" {calls}");
    for m in pair.manifolds() {
        write!(out, " {:x}", m.contact_breaking_threshold().to_bits()).unwrap();
        for (hit, tag) in m.contacts().iter().zip(m.tags()) {
            for i in tag.iter().flatten() {
                write!(out, " {i}").unwrap();
            }
            for value in hit
                .normal_on_b
                .0
                .into_iter()
                .chain(hit.world_b.0)
                .chain([hit.distance])
                .chain(hit.local_a.0)
                .chain(hit.local_b.0)
                .chain([hit.combined_friction, hit.combined_restitution])
            {
                write!(out, " {:x}", value.to_bits()).unwrap();
            }
        }
    }
    out
}

#[test]
fn legacy_manifolds_and_material_callbacks() {
    for (i, row) in include_str!("fixtures/collision-dispatch.txt")
        .lines()
        .enumerate()
    {
        let (input, expected) = row.split_once('|').unwrap();
        assert_eq!(query(input), expected, "line {}", i + 1);
    }
}

#[test]
fn plane_first_uses_convex_coordinates_and_replaces_material() {
    use mds_bullet_core::contact::PairKind;
    let plane = CollisionShape::Convex(Collider::Primitive(Shape::StaticPlane {
        normal: Vec3([0., 1., 0.]),
        constant: 0.,
    }));
    let sphere = CollisionShape::Convex(Collider::Convex(Convex::Sphere(1.)));
    let bodies =
        [Transform::IDENTITY, transform(Vec3([0., 0.75, 0.]), 0)].map(|world| ContactBody {
            world,
            friction: 0.5,
            restitution: 0.25,
        });
    let mut pair = CollisionPair::default();
    let mut calls = 0;
    for _ in 0..2 {
        pair.process_with([plane, sphere], bodies, |pt, tags| {
            calls += 1;
            assert_eq!(tags, [[-1, -1]; 2]);
            assert_eq!(pt.combined_friction, 0.25);
            assert_eq!(pt.combined_restitution, 0.0625);
            pt.combined_friction = calls as f32;
        });
    }
    assert_eq!(calls, 2);
    let contacts = pair.manifolds().next().unwrap();
    assert_eq!(contacts.kind(), PairKind::ConvexPlane { swapped: true });
    assert_eq!(contacts.contacts().len(), 1);
    let point = contacts.contacts()[0];
    assert_eq!(point.lifetime, 2);
    assert_eq!(point.combined_friction, 2.);
    assert_eq!(point.local_a, Vec3([0., -1., 0.]));
    assert_eq!(point.local_b, Vec3::ZERO);
    pair.clear();
    pair.process([plane, plane], bodies);
    assert_eq!(pair.manifolds().count(), 0);
}
