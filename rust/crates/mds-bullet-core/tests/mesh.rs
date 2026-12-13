//! 56cc6c79 の地形走査順・座標と、四面体および複合形状の主軸・慣性。
use mds_bullet_core::{
    convex::{Axis, Convex},
    dbvt::Aabb,
    math::{Transform, Vec3},
    mesh::*,
};
const GOLDEN: &str = include_str!("fixtures/mesh.txt");
#[test]
fn terrain() {
    let bytes: [u8; 35] = std::array::from_fn(|i| (i % 11) as u8);
    let shorts = bytes.map(|v| v as i16 - 5);
    let floats: [f32; 35] = std::array::from_fn(|i| i as f32 * 0.125);
    let mut rows = GOLDEN.lines();
    for h in [
        Heights::Unsigned(&bytes, 0.75),
        Heights::Short(&shorts, 0.75),
        Heights::Float(&floats),
    ] {
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            let mut s = Terrain::new(h, [7, 5], [-4., 8.], axis).unwrap();
            s.scaling = Vec3([2., 1., 1.5]);
            for mode in 0..3 {
                s.flip = mode == 1;
                s.diamond = mode == 2;
                for x in [-3., 0., 2.5] {
                    let mut hash = 2166136261u32;
                    let mut word = |w: u32| hash = (hash ^ w).wrapping_mul(16777619);
                    let b = s.bounds(Transform::IDENTITY);
                    for p in [b.min, b.max] {
                        p.0.map(f32::to_bits).into_iter().for_each(&mut word);
                    }
                    let mut n = 0;
                    s.process(
                        Aabb {
                            min: Vec3([x, -2., -1.5]),
                            max: Vec3([x + 1., 1., 0.5]),
                        },
                        |t| {
                            n += 1;
                            word(t.part as u32);
                            word(t.index as u32);
                            for p in t.points {
                                p.0.map(f32::to_bits).into_iter().for_each(&mut word);
                            }
                        },
                    );
                    assert_eq!(
                        format!("{n} {hash:08x}"),
                        rows.next().unwrap(),
                        "{axis:?} {mode} {x}"
                    );
                }
            }
        }
    }
}
fn check(t: Transform, i: Vec3, v: Option<f32>, line: usize) {
    let mut data = vec![t.origin.0];
    data.extend(t.basis.0);
    data.push(i.0);
    if let Some(x) = v {
        data.push([x, 0., 0.]);
    }
    let actual = data
        .into_iter()
        .flatten()
        .map(|x| format!("{:08x}", x.to_bits()))
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        GOLDEN
            .lines()
            .nth(line)
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
    );
}
#[test]
fn tetrahedron() {
    let [a, b, c, d] = [[1., 2., 3.], [-1., 0., 3.], [0., 1., 7.], [4., 1., 0.]].map(Vec3);
    let mut p = MeshPart::default();
    for tri in [[a, b, c], [a, b, d], [c, a, d], [c, b, d]] {
        p.add_triangle(tri, Some(0.));
    }
    assert_eq!(p.vertices.len(), 4);
    let mesh = Mesh {
        parts: vec![p],
        ..Mesh::default()
    };
    let (t, i, v) = mesh.principal_axes().unwrap();
    check(t, i, Some(v), 81);
}
#[test]
fn compound() {
    let mut s = Compound::default();
    let id = Transform::IDENTITY;
    s.add_child(
        id,
        Convex::Cylinder {
            half: Vec3([1., 2., 3.]),
            axis: Axis::Y,
        },
    );
    s.add_child(
        Transform {
            origin: Vec3([3., -2., 1.]),
            ..id
        },
        Convex::Cone {
            radius: 1.,
            height: 4.,
            axis: Axis::Y,
        },
    );
    let (t, i) = s.principal_axes(&[1.5, 3.]).unwrap();
    check(t, i, None, 82);
    assert!(s.principal_axes(&[0., 0.]).is_none());
    let b = s.bounds(id);
    s.update_child(1, id).unwrap();
    assert_ne!(b, s.bounds(id));
    s.remove_child(0).unwrap();
    assert!(matches!(s.children()[0].1, Convex::Cone { .. }));
}
#[test]
fn strided() {
    let v = VertexBuffer::Double(&[1., 0., 0., 99., 0., 1., 0., 99., 0., 0., 1.]);
    let indices = IndexBuffer::Short(&[2, 1, 0]);
    assert!(MeshPart::from_strided(v, 2, indices, 3).is_none());
    assert!(MeshPart::from_strided(v, 4, IndexBuffer::Int(&[3, 2, 1]), 3).is_none());
    let mut p = MeshPart::from_strided(v, 4, indices, 3).unwrap();
    let m = Material {
        friction: 0.5,
        restitution: 1.,
    };
    p.materials.push(m);
    p.material_indices.push(0);
    assert_eq!(p.material(0), Some(m));
    let mesh = Mesh {
        parts: vec![p],
        scale: Vec3([-2., 3., 1.]),
    };
    assert_eq!(mesh.bounds().unwrap().min, Vec3([-2., 0., 0.]));
    assert!(mesh.principal_axes().is_none());
}
