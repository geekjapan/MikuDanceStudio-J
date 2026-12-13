use mds_bullet_core::{
    bvh::{BvhLeaf, OptimizedBvh, Traversal},
    dbvt::Aabb,
    math::Vec3,
};

fn bounds(radius: f32) -> Aabb {
    Aabb {
        min: Vec3([-radius; 3]),
        max: Vec3([radius; 3]),
    }
}

fn mesh() -> Vec<BvhLeaf> {
    (0..137)
        .map(|index| {
            let min = Vec3([
                (index % 13 - 6) as f32,
                (index % 3 - 1) as f32,
                (index / 13 - 5) as f32,
            ]);
            BvhLeaf {
                bounds: Aabb {
                    min,
                    max: min.add(Vec3([0.75, 0., 0.75])),
                },
                part: 0,
                index,
            }
        })
        .collect()
}

#[test]
fn native_query_order() {
    // 56cc6c79 の btOptimizedBvh。部分木の境界をまたぐ 137 枚の三角形。
    let expected = [
        [
            74, 87, 100, 99, 73, 86, 84, 98, 97, 71, 85, 72, 61, 47, 48, 60, 59, 58, 46, 45, 83,
            96, 81, 95, 82, 94, 44, 57, 70, 55, 56, 68, 69, 43, 42,
        ],
        [
            100, 74, 87, 99, 73, 86, 84, 98, 97, 71, 85, 72, 47, 61, 48, 60, 59, 45, 46, 58, 83,
            95, 81, 96, 94, 82, 44, 56, 68, 55, 70, 69, 43, 57, 42,
        ],
    ];
    let swept = [[87, 85, 72, 83, 70, 68], [87, 85, 72, 83, 68, 70]];
    for q in [false, true] {
        let mut bvh = OptimizedBvh::build(&mesh(), q, bounds(10.));
        for mode in [
            Traversal::Stackless,
            Traversal::CacheFriendly,
            Traversal::Recursive,
        ] {
            bvh.set_traversal(mode);
            let mut hits = vec![];
            bvh.aabb_test(
                Aabb {
                    min: Vec3([-3., -2., -2.]),
                    max: Vec3([3., 2., 2.]),
                },
                |part, index| {
                    assert_eq!(part, 0);
                    hits.push(index)
                },
            );
            assert_eq!(hits, expected[q as usize]);
            hits.clear();
            bvh.ray_test(Vec3([0.2, 4., 0.2]), Vec3([0.2, -4., 0.2]), |_, index| {
                hits.push(index)
            });
            assert_eq!(hits, [71]);
            hits.clear();
            bvh.box_cast(
                Vec3([-8., 4., 1.2]),
                Vec3([8., -4., 1.2]),
                Aabb {
                    min: Vec3([-0.2, -0.45, -0.7]),
                    max: Vec3([0.1, 0.4, 0.8]),
                },
                |_, index| hits.push(index),
            );
            assert_eq!(hits, swept[q as usize]);
        }
    }
}

#[test]
fn refit_and_packed_ids() {
    let leaf = BvhLeaf {
        bounds: bounds(1.),
        part: 1023,
        index: (1 << 21) - 1,
    };
    let mut bvh = OptimizedBvh::build_internal(&[leaf], bounds(10.), 1.);
    let origin = bounds(0.1);
    let moved = Aabb {
        min: Vec3([3.; 3]),
        max: Vec3([4.; 3]),
    };
    let hits = |b: &OptimizedBvh, query| {
        let mut hits = vec![];
        b.aabb_test(query, |p, t| hits.push((p, t)));
        hits
    };
    assert_eq!(hits(&bvh, origin), [(leaf.part, leaf.index)]);
    bvh.refit_partial(moved, |_, _| unreachable!());
    bvh.refit_partial(moved.merge(origin), |_, _| moved);
    assert!(hits(&bvh, origin).is_empty());
    assert_eq!(hits(&bvh, moved), [(leaf.part, leaf.index)]);
    bvh.refit(bounds(12.), |_, _| origin);
    assert_eq!(hits(&bvh, origin), [(leaf.part, leaf.index)]);
    for q in [false, true] {
        let b = OptimizedBvh::build(&[], q, bounds(1.));
        assert!(hits(&b, origin).is_empty());
    }
}
