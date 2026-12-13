//! 56cc6c79 の gim_tri_collision.cpp と関連するインライン関数から採取。
//! 各行は判定番号・余白二つ・三角形二つ | 戻り値（単精度はビット列の十六進表記）。
use mds_bullet_core::{
    dbvt::Aabb,
    gimpact::{hard::*, Face},
    math::Vec3,
};
use std::fmt::Write;
struct Output(String);
impl Output {
    fn scalar(&mut self, v: f32) {
        write!(&mut self.0, " {:x}", v.to_bits()).unwrap();
    }
    fn int(&mut self, v: usize) {
        write!(&mut self.0, " {v}").unwrap();
    }
    fn emit(&mut self, v: Vec3) {
        for x in v.0 {
            self.scalar(x);
        }
    }
}
fn check(input: &str) -> String {
    let mut it = input.split_whitespace();
    let kind: u32 = it.next().unwrap().parse().unwrap();
    let mut read = || it.next().unwrap().parse().unwrap();
    let margin_a = read();
    let margin_b = read();
    let mut tri = || std::array::from_fn(|_| Vec3(std::array::from_fn(|_| read())));
    let u = tri();
    let v = tri();
    let a = Face::new(u, margin_a).unwrap();
    let b = Face::new(v, margin_b).unwrap();
    let plane_a = a.hard_plane();
    let plane_b = b.hard_plane();
    let mut output = Output(String::new());
    match kind {
        0 | 1 => {
            if let Some(c) = if kind == 0 {
                a.collide_triangle_hard_test(&b)
            } else {
                a.collide_triangle(&b)
            } {
                output.emit(c.normal);
                output.scalar(c.depth);
                for p in c.points {
                    output.emit(p);
                }
            }
        }
        2 => {
            let t = a.triangle_transform();
            for r in t.basis.0 {
                output.emit(Vec3(r));
            }
            output.emit(t.origin);
            if let Some([x, y]) = a.uv_parameters(v[0]) {
                output.scalar(x);
                output.scalar(y);
            }
            output.int(a.is_point_inside(v[0]) as usize);
        }
        3 | 4 => {
            if let Some(hit) = a.ray_collision(v[0], v[1], 2., kind == 4) {
                output.emit(hit.point);
                output.emit(hit.normal);
                output.scalar(hit.parameter);
            }
        }
        5 => {
            for p in segment_collision([u[0], u[1]], [v[0], v[1]]) {
                output.emit(p);
            }
            output.emit(closest_point(u[2], [v[0], v[1]]));
            if let Some([x, y]) = line_parameters([u[1], v[1]], [u[0], v[0]]) {
                output.scalar(x);
                output.scalar(y);
            }
        }
        6 => {
            let clip = plane_a.clip_segment([v[0], v[1]]);
            output.int(clip.side as usize * 2 + clip.endpoint);
            for p in clip.points {
                output.emit(p);
            }
            if let Some((p, q)) = plane_a.intersect_plane(&plane_b) {
                output.emit(p);
                output.emit(q);
            }
            if let Some((p, t)) = plane_a.ray_intersection(v[0], v[1]) {
                output.emit(p);
                output.scalar(t);
            }
            output.emit(plane_a.project(v[0]));
        }
        7 => match a.cross_line_intersection(&b) {
            CrossLine::NoInterval => output.int(0),
            CrossLine::FirstFace => output.int(1),
            CrossLine::SecondFace => output.int(2),
            CrossLine::Edges {
                distance,
                direction,
                points,
            } => {
                output.int(3);
                output.scalar(distance);
                output.emit(direction);
                for p in points {
                    output.emit(p);
                }
            }
        },
        8 => {
            if let Some([x, y]) = box_interval(
                Aabb {
                    min: Vec3([-2.; 3]),
                    max: Vec3([2.; 3]),
                },
                v[0],
                v[1],
                [0., 1e18],
            ) {
                output.scalar(x);
                output.scalar(y);
            }
        }
        _ => unreachable!(),
    }
    output.0
}

#[test]
fn matches_legacy_gimpact_geometry() {
    for (index, row) in include_str!("fixtures/gimpact-hard.txt")
        .lines()
        .enumerate()
    {
        let (input, expected) = row.split_once('|').unwrap();
        assert_eq!(check(input), expected, "line {}", index + 1);
    }
}

#[test]
fn parallel_and_degenerate_geometry() {
    let origin = Vec3([0.; 3]);
    let x = Vec3([1., 0., 0.]);
    let y = Vec3([0., 1., 0.]);
    let z = Vec3([0., 0., 1.]);
    assert_eq!(inverse_sqrt(0.), f32::MAX);
    assert!(Face::new([origin, x, x], 0.).is_none());
    assert_eq!(
        segment_collision([origin; 2], [y, z]),
        [origin, Vec3([0., 0.5, 0.5])]
    );
    assert_eq!(segment_collision([x, y], [z; 2]), [Vec3([0.5, 0.5, 0.]), z]);
    assert_eq!(line_parameters([origin, y], [x, x]), None);
    let face = Face::new([origin, x, y], 0.).unwrap();
    let plane = face.hard_plane();
    assert_eq!(plane.intersect_plane(&plane), None);
    assert_eq!(face.cross_line_intersection(&face), CrossLine::NoInterval);
    let outside = Face::new([z, z.add(x), z.scale(2.)], 0.).unwrap();
    assert_eq!(
        face.cross_line_intersection(&outside),
        CrossLine::NoInterval
    );
    assert_eq!(face.collide_triangle(&outside), None);
    assert!(point_in_hull(y, std::slice::from_ref(&plane)));
    assert!(!point_in_hull(z, std::slice::from_ref(&plane)));
    assert_eq!(sort_three_indices([2, 2, 2]), [2, 1, 0]);
    assert_eq!(sort_three_indices([2, 0, 1]), [1, 2, 0]);
}
