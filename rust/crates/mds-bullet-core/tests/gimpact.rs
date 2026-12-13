//! 56cc6c79 で三角形を平行移動・傾斜させ、交点と最深接触点を順序込みで照合。
use mds_bullet_core::{gimpact::*, math::Vec3};
#[test]
fn clip_and_contact() {
    let a = Face::new(
        [[-1., -1., 0.], [2., -1., 0.], [-1., 2., 0.]].map(Vec3),
        0.04,
    )
    .unwrap();
    let mut rows = include_str!("fixtures/gimpact.txt").lines();
    for i in -12..=12 {
        let mut hash = 2166136261u32;
        let mut word = |w: u32| hash = (hash ^ w).wrapping_mul(16777619);
        let mut hits = 0;
        for j in -12..=12 {
            for k in -4..=4 {
                for m in -2..=2 {
                    let x = i as f32 * 0.25;
                    let y = j as f32 * 0.25;
                    let z = k as f32 * 0.03125;
                    let w = m as f32 * 0.25;
                    let b = Face::new(
                        [[x, y, z], [x, y + 1., z + w], [x + 1., y, z - w]].map(Vec3),
                        0.03,
                    )
                    .unwrap();
                    word(a.overlaps(&b) as u32);
                    let pts = a.clip(&b);
                    word(pts.len() as u32);
                    for p in pts {
                        p.0.map(f32::to_bits).into_iter().for_each(&mut word);
                    }
                    let c = a.contact(&b);
                    word(c.is_some() as u32);
                    if let Some(c) = c {
                        hits += 1;
                        for p in [c.normal, Vec3([c.depth, 0., 0.])] {
                            p.0.map(f32::to_bits).into_iter().for_each(&mut word);
                        }
                        word(c.points.len() as u32);
                        for p in c.points {
                            p.0.map(f32::to_bits).into_iter().for_each(&mut word);
                        }
                    }
                }
            }
        }
        assert_eq!(format!("{hits} {hash:08x}"), rows.next().unwrap(), "{i}");
    }
}

use mds_bullet_core::{
    dbvt::Aabb,
    math::{Basis, Transform},
    mesh::Triangle,
};
#[test]
fn pairs_and_queries() {
    let triangles: Vec<_> = (0..63)
        .map(|i| {
            let x = (i % 9) as f32 - 4.;
            let y = (i / 9) as f32 - 3.;
            let z = (i % 3) as f32 * 0.25;
            Triangle {
                points: [[x, y, z], [x + 1., y, z], [x, y + 1., z]].map(Vec3),
                part: 0,
                index: i,
            }
        })
        .collect();
    let mut rows = include_str!("fixtures/gibox.txt").lines();
    for quantized in [false, true] {
        let mesh = ImpactMesh::new(triangles.clone(), 0.04, quantized);
        let a = mesh.boxes();
        for i in -12..=12 {
            let x = i as f32 * 0.3125;
            let mut hash = 2166136261u32;
            let mut word = |w: usize| hash = (hash ^ w as u32).wrapping_mul(16777619);
            let mut ids = vec![];
            a.query(
                Aabb {
                    min: Vec3([x, -2., -1.]),
                    max: Vec3([x + 1., 1., 0.5]),
                },
                |j| ids.push(j),
            );
            word(ids.len());
            ids.into_iter().for_each(&mut word);
            let mut ids = vec![];
            a.ray(Vec3([x, 1., 1.]), Vec3([0.5, 0.25, -1.]), |j| ids.push(j));
            word(ids.len());
            ids.into_iter().for_each(&mut word);
            let t = Transform {
                origin: Vec3([x, 0.125, 0.03125]),
                basis: Basis([[0.6, -0.8, 0.], [0.8, 0.6, 0.], [0., 0., 1.]]),
            };
            let mut pairs = vec![];
            a.pairs(Transform::IDENTITY, a, t, |j, k| pairs.push([j, k]));
            word(pairs.len());
            pairs.iter().flatten().copied().for_each(&mut word);
            assert_eq!(
                format!("{} {hash:08x}", pairs.len()),
                rows.next().unwrap(),
                "{quantized} {i}"
            );
            let mut hits = 0;
            mesh.contacts(Transform::IDENTITY, &mesh, t, |l, r, patch| {
                assert!(pairs.contains(&[l.index, r.index]));
                assert!(patch.depth >= 0.);
                hits += 1;
            });
            assert!(hits > 0);
        }
    }
}

#[test]
fn merge_normals_and_refit() {
    let x = Vec3([1., 0., 0.]);
    let y = Vec3([0., 1., 0.]);
    let c = Contact {
        point: Vec3::ZERO,
        normal: x,
        depth: 0.25,
        features: [0, 1],
    };
    let contacts = [
        c,
        Contact { normal: y, ..c },
        Contact { point: x, ..c },
        Contact { depth: 0.5, ..c },
    ];
    let merged = merge_contacts(&contacts, true);
    assert_eq!(merged.len(), 2);
    assert_eq!(merged[0].normal, x.add(y).normalize());
    assert_eq!(merged[1].point, x);
    let b = Aabb {
        min: Vec3::ZERO,
        max: x,
    };
    let mut tree = BoxSet::build(&[b, b], false);
    assert!(!tree.refit(&[b]));
    let moved = Aabb {
        min: y,
        max: y.add(x),
    };
    assert!(tree.refit(&[b, moved]));
    let mut ids = vec![];
    tree.query(moved, |i| ids.push(i));
    assert_eq!(ids, [1]);
}

#[test]
fn indexed_parts_and_plane() {
    use mds_bullet_core::mesh::{Mesh, MeshPart};
    let mut p = MeshPart::default();
    p.add_triangle([[0., -1., 0.], [1., 1., 0.], [-1., 1., 0.]].map(Vec3), None);
    let m = Mesh {
        parts: vec![p.clone(), p],
        scale: Vec3([2., 1., 1.]),
    };
    let shape = MeshShape::new(&m, 0.04, true).unwrap();
    assert_eq!(shape.inertia(6.), Vec3([6., 16., 22.]));
    let mut parts = vec![];
    shape.process(
        Aabb {
            min: Vec3([-5.; 3]),
            max: Vec3([5.; 3]),
        },
        |t| parts.push(t.part),
    );
    assert_eq!(parts, [1, 0]);
    let plane = Plane {
        normal: Vec3([0., 1., 0.]),
        constant: 0.,
        margin: 0.,
    };
    let mut hits = vec![];
    shape.plane_contacts(Transform::IDENTITY, &plane, true, |c| hits.push(c));
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].depth, -1.04);
    assert_eq!(hits[1].normal, plane.normal.negate());
}
