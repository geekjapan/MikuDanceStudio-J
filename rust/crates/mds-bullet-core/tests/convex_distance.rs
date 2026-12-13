//! 56cc6c79 の btConvexSeparatingDistanceUtil と凸形状判定から採取。
//! 0 は回転・並進後の分離距離。Linux の acosf のみ mds-crtmath で UCRT 相当にそろえた。
//! 1, 2 は球と箱の 4 フレームの接触、3, 4 は微小な隙間での多点探索。偶数は箱が先。
use mds_bullet_core::{
    collision::{CollisionPair, CollisionShape, ConvexContacts, SeparatingDistance},
    contact::ContactBody,
    math::{Basis, Transform, Vec3},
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
    let [p, q] = [v(), v()];
    let mut out = String::new();
    if kind == 0 {
        let mut d = SeparatingDistance::new([1.25, 0.75]);
        let axis = q.sub(p).normalize();
        d.init(axis, 8., [transform(p, ra), transform(q, rb)]);
        let a = d.update([
            transform(p.add(Vec3([0.25, 0.5, 0.75])), rb),
            transform(q.sub(Vec3([0.75, 0.5, 0.25])), ra),
        ]);
        let b = d.update([transform(p.add(axis), 0), transform(q.sub(axis), 1)]);
        write!(out, " {:x} {:x}", a.to_bits(), b.to_bits()).unwrap();
    } else {
        let solid = |s| CollisionShape::Convex(Collider::Primitive(s));
        let sphere = solid(Shape::Sphere { radius: 0.85 });
        let box1 = solid(Shape::Box {
            half_extents_without_margin: Vec3([1.5, 1., 0.75]).sub(Vec3([0.04; 3])),
        });
        let shapes = if kind % 2 == 0 {
            [box1, sphere]
        } else {
            [sphere, box1]
        };
        let mut pair = CollisionPair::default();
        pair.convex_contacts = ConvexContacts {
            iterations: if kind >= 3 { 4 } else { 0 },
            minimum: 3,
            conservative_threshold: Some(if kind >= 3 { 0. } else { 0.005 }),
        };
        for (step, &shift) in [0., 0.125, 0.875, 1.125]
            .iter()
            .take(if kind >= 3 { 1 } else { 4 })
            .enumerate()
        {
            let bodies = [
                transform(
                    if step == 0 {
                        p
                    } else {
                        p.add(q.sub(p).scale(shift))
                    },
                    ra,
                ),
                transform(q, rb),
            ]
            .map(|world| ContactBody {
                world,
                friction: 0.5,
                restitution: 0.,
            });
            let mut calls = 0;
            pair.process_with(shapes, bodies, |_, _| calls += 1);
            write!(out, " {calls}").unwrap();
            for m in pair.manifolds() {
                write!(out, " {}", m.contacts().len()).unwrap();
                for hit in m.contacts() {
                    for x in hit
                        .normal_on_b
                        .0
                        .into_iter()
                        .chain(hit.world_b.0)
                        .chain([hit.distance])
                    {
                        write!(out, " {:x}", x.to_bits()).unwrap();
                    }
                }
            }
        }
    }
    out
}

#[test]
fn native_cache_and_perturbation_words() {
    for (index, row) in include_str!("fixtures/convex-distance.txt")
        .lines()
        .enumerate()
    {
        let (input, expected) = row.split_once('|').unwrap();
        assert_eq!(query(input), expected, "line {}", index + 1);
    }
}

#[test]
fn cached_distance_defers_queries_until_approach() {
    let sphere = CollisionShape::Convex(Collider::Primitive(Shape::Sphere { radius: 0.85 }));
    let box_shape = CollisionShape::Convex(Collider::Primitive(Shape::Box {
        half_extents_without_margin: Vec3([1.46, 0.96, 0.71]),
    }));
    let mut pair = CollisionPair::default();
    pair.convex_contacts.conservative_threshold = Some(0.);
    let mut step = |x: f32| {
        let bodies =
            [transform(Vec3([x, 0., 0.]), 0), Transform::IDENTITY].map(|world| ContactBody {
                world,
                friction: 1.,
                restitution: 0.,
            });
        let mut calls = 0;
        pair.process_with([sphere, box_shape], bodies, |_, _| calls += 1);
        (calls, pair.manifolds().next().unwrap().contacts().len())
    };
    assert_eq!(step(2.36), (1, 1));
    assert_eq!(step(2.36), (0, 1));
    assert_eq!(step(2.359), (0, 1));
    assert_eq!(step(2.34), (1, 1));
}

#[test]
fn penetrating_pair_uses_a_finite_perturbation_axis() {
    let sphere = CollisionShape::Convex(Collider::Primitive(Shape::Sphere { radius: 0.85 }));
    let box_shape = CollisionShape::Convex(Collider::Primitive(Shape::Box {
        half_extents_without_margin: Vec3([1.46, 0.96, 0.71]),
    }));
    let mut pair = CollisionPair::default();
    pair.convex_contacts.iterations = 4;
    let bodies =
        [transform(Vec3([2.3, 0., 0.]), 0), Transform::IDENTITY].map(|world| ContactBody {
            world,
            friction: 1.,
            restitution: 0.,
        });
    let mut calls = 0;
    pair.process_with([sphere, box_shape], bodies, |p, _| {
        calls += 1;
        assert!(p.distance.is_finite());
        assert!(p.normal_on_b.0.into_iter().all(f32::is_finite));
    });
    assert_eq!(calls, 5);
}
