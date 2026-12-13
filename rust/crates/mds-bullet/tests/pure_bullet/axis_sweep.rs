use super::core::axis_sweep::{AxisSweep, AxisSweep16, AxisSweep32};
use super::core::dbvt::{Aabb, DbvtPolicy};
use super::core::math::Vec3;
use super::core::pair_cache::{AlgorithmKey, ProxyKey};
use std::fmt::Write;

#[test]
fn real_native_fixture() {
    let inputs = include_str!("../axis_sweep_data/inputs.tsv");
    let expected = include_str!("../axis_sweep_data/native.tsv");
    let mut sweep = AxisSweep32::new_mmd();
    let mut actual = String::new();
    for line in inputs.lines() {
        let f: Vec<_> = line.split_whitespace().collect();
        let n = |i: usize| f[i].parse::<i64>().unwrap();
        let vector = |i: usize| Vec3(std::array::from_fn(|j| f32::from_bits(n(i + j) as u32)));
        let key = |i: usize| ProxyKey(n(i) as u32);
        let mut events = String::new();
        let mut release = |k: AlgorithmKey| {
            write!(events, "d{},f{},", k.0, k.0).unwrap();
        };
        let mut result = "-".to_string();
        match f[0] {
            "n" => sweep = AxisSweep32::for_test(vector(2), vector(5), n(1) as u32),
            "a" => {
                result = sweep
                    .add(
                        vector(5),
                        vector(8),
                        n(1) as usize,
                        n(2) as i16,
                        n(3) as i16,
                        n(4) as usize,
                    )
                    .0
                    .to_string()
            }
            "u" => sweep.update(key(1), vector(2), vector(5), &mut release),
            "r" => sweep.remove(key(1), &mut release),
            "z" => sweep.reset_pool(),
            "p" => sweep.calculate_overlapping_pairs(),
            "q" => result = u8::from(sweep.test_overlap(key(1), key(2))).to_string(),
            "t" => {
                if sweep.pairs()[n(1) as usize].algorithm.is_none() {
                    sweep.set_pair_algorithm(n(1) as usize, AlgorithmKey(n(2) as u32));
                }
                sweep.set_pair_internal_info(n(1) as usize, n(3) as usize);
            }
            "b" => {
                for i in 0..sweep.pairs().len() {
                    if sweep.pairs()[i].algorithm.is_none() {
                        sweep.set_pair_algorithm(i, AlgorithmKey(n(1) as u32 + i as u32));
                    }
                    sweep.set_pair_internal_info(i, n(1) as usize + i + 100);
                }
            }
            "c" => sweep.clean_pair(n(1) as usize, &mut release),
            _ => panic!("unknown operation"),
        }
        write!(actual, "{result}|{}:{}", sweep.len(), sweep.first_free()).unwrap();
        for edges in sweep.edges() {
            actual.push('|');
            for (i, edge) in edges.iter().enumerate() {
                write!(actual, "{i}:{}:{},", edge.pos, edge.handle).unwrap();
            }
        }
        actual.push('|');
        for (id, state) in sweep.states().iter().enumerate() {
            if let Some(h) = sweep.handle(ProxyKey(id as u32)) {
                write!(
                    actual,
                    "{id}:{}:{}:{}:{}:{}:",
                    state.uid, state.group, state.mask, h.owner, h.multi_sap_parent
                )
                .unwrap();
                for axis in 0..3 {
                    write!(actual, "{}:{}:", h.min_edges[axis], h.max_edges[axis]).unwrap();
                }
                actual.push(',');
            }
        }
        actual.push('|');
        for p in sweep.pairs() {
            write!(
                actual,
                "{}:{}:{}:{},",
                p.proxies[0].0,
                p.proxies[1].0,
                p.algorithm.map(|k| k.0).unwrap_or(0),
                p.internal_info
            )
            .unwrap();
        }
        writeln!(actual, "|{events}").unwrap();
    }
    for (i, (a, b)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(
            a,
            b,
            "operation {}: {}",
            i + 1,
            inputs.lines().nth(i).unwrap()
        );
    }
    assert_eq!(actual.lines().count(), expected.lines().count());
}

#[test]
fn mmd_constructor_and_capacity() {
    let mut sweep = AxisSweep32::new_mmd();
    assert_eq!(sweep.capacity(), 1_500_000);
    assert!(sweep.is_empty());
    assert_eq!(sweep.first_free(), 1);
    assert_eq!(sweep.add(Vec3::ZERO, Vec3::ZERO, 0, 1, -1, 0), ProxyKey(1));
    assert_eq!(sweep.cache().pairs().len(), 0);
    sweep.remove(ProxyKey(1), |_| panic!("no algorithms"));
    sweep.reset_pool();
    assert!(sweep.is_empty());
}

#[test]
#[should_panic]
fn full_capacity_is_an_internal_precondition() {
    let mut sweep = AxisSweep32::for_test(Vec3([-1.0; 3]), Vec3([1.0; 3]), 2);
    for _ in 0..3 {
        sweep.add(Vec3::ZERO, Vec3::ZERO, 0, 1, -1, 0);
    }
}

#[test]
fn tied_edges_preserve_native_pair_history() {
    let mut sweep = AxisSweep32::new_mmd();
    for _ in 0..3 {
        sweep.add(Vec3::ZERO, Vec3::ZERO, 0, 1, -1, 0);
    }
    let pairs: Vec<_> = sweep
        .pairs()
        .iter()
        .map(|p| p.proxies.map(|k| k.0))
        .collect();
    assert_eq!(pairs, [[1, 2], [2, 3], [1, 3]]);
}

const WORLD: Aabb = Aabb {
    min: Vec3([-10.0; 3]),
    max: Vec3([10.0; 3]),
};

// 56cc6c79 の btAxisSweep3 と bt32BitAxisSweep3 で同じ操作を実行した値。
// 32 ビット版でも unQuantize の中で端点を 16 ビットに切り詰める。
#[test]
fn native_bounds_and_unquantized_edges() {
    fn edges<const BITS: u32>(mut sweep: AxisSweep<BITS>) -> [u32; 6] {
        let requested = Aabb {
            min: Vec3([2.0, -1.0, -1.0]),
            max: Vec3([3.0, 1.0, 1.0]),
        };
        let key = sweep.add(requested.min, requested.max, 10, 1, -1, 0);
        assert_eq!(sweep.bounds(), WORLD);
        assert_eq!(sweep.aabb(key), requested);
        let a = sweep.un_quantize(key);
        [
            a.min.0[0], a.min.0[1], a.min.0[2], a.max.0[0], a.max.0[1], a.max.0[2],
        ]
        .map(f32::to_bits)
    }
    assert_eq!(
        edges(AxisSweep16::new(WORLD, 64, None)),
        [0x3ffff600, 0xbf800780, 0xbf800780, 0x40400140, 0x3f801180, 0x3f801180]
    );
    assert_eq!(
        edges(AxisSweep32::new(WORLD, 64, None)),
        [0xc11ffe00, 0xc11ffe80, 0xc11ffe80, 0xc11fff7f, 0xc11fff00, 0xc11fff00]
    );
}

fn cast<const BITS: u32>(
    sweep: &AxisSweep<BITS>,
    origin: Vec3,
    inverse: Vec3,
    limit: f32,
    lower_y: f32,
) -> Vec<usize> {
    let mut owners = Vec::new();
    sweep.ray_test(
        origin,
        inverse,
        inverse.0.map(|x| usize::from(x < 0.0)),
        limit,
        Aabb {
            min: Vec3([0.0, lower_y, 0.0]),
            max: Vec3::ZERO,
        },
        |key| {
            owners.push(sweep.handle(key).unwrap().owner);
            false
        },
    );
    owners
}

fn native_ray_queries<const BITS: u32>(mut sweep: AxisSweep<BITS>, accelerated: bool) {
    let forward = Vec3([1.0, 1e30, 1e30]);
    let across = |sweep: &AxisSweep<BITS>, y| cast(sweep, Vec3([-8.0, y, 0.0]), forward, 16.0, 0.0);
    let origin = Vec3([-8.0, 0.0, 0.0]);
    assert!(across(&sweep, 0.0).is_empty());
    let mut add =
        |id, x, y, xx, yy| sweep.add(Vec3([x, y, -1.0]), Vec3([xx, yy, 1.0]), id, 1, -1, 0);
    let a = add(10, 2.0, -1.0, 3.0, 1.0);
    let b = add(20, -3.0, -1.0, -2.0, 1.0);
    let c = add(30, -0.5, 3.0, 0.5, 4.0);
    let d = add(40, 2.5, -1.0, 3.0, 1.0);
    sweep.calculate_overlapping_pairs();
    assert_eq!(sweep.pairs().len(), 1);
    let expect = |hits: &[usize]| {
        if accelerated {
            hits.to_vec()
        } else {
            vec![20, 30, 10, 40]
        }
    };
    assert_eq!(across(&sweep, 0.0), expect(&[20, 40, 10]));
    assert_eq!(
        cast(
            &sweep,
            Vec3([8.0, 0.0, 0.0]),
            Vec3([-1.0, 1e30, 1e30]),
            6.0,
            0.0
        ),
        expect(&[40, 10])
    );
    assert_eq!(cast(&sweep, origin, forward, 5.0, 0.0), expect(&[]));
    assert_eq!(
        cast(&sweep, origin, forward, 16.0, -3.0),
        expect(&[30, 20, 40, 10])
    );

    // 余白 0.05 は包含される更新では残り、離れた場所への移動で消える。
    for (lo, hi, y, hits) in [
        (2.0, 4.0, 1.98, &[30][..]),
        (3.0, 4.0, 1.98, &[30]),
        (-4.0, -2.0, -1.98, &[]),
    ] {
        let bounds = Aabb {
            min: Vec3([-0.5, lo, -1.0]),
            max: Vec3([0.5, hi, 1.0]),
        };
        sweep.update(c, bounds.min, bounds.max, |_| panic!());
        assert_eq!(sweep.aabb(c), bounds);
        assert_eq!(across(&sweep, y), expect(hits));
    }

    sweep.remove(a, |_| panic!());
    let e = sweep.add(
        Vec3([-12.0, -1.0, -1.0]),
        Vec3([12.0, 1.0, 1.0]),
        50,
        1,
        -1,
        0,
    );
    assert_eq!(e, a);
    sweep.calculate_overlapping_pairs();
    assert_eq!(sweep.pairs().len(), 2);
    assert_eq!(
        across(&sweep, 0.0),
        if accelerated {
            vec![50, 20, 40]
        } else {
            vec![20, 30, 40, 50]
        }
    );
    for key in [b, c, d, e] {
        sweep.remove(key, |_| panic!());
    }
    sweep.reset_pool();
    assert!(across(&sweep, 0.0).is_empty());
    assert_eq!(
        sweep.add(
            Vec3([0.125, 0.25, 0.5]),
            Vec3([0.5, 0.75, 1.0]),
            60,
            1,
            -1,
            0
        ),
        ProxyKey(1)
    );
    assert_eq!(
        cast(
            &sweep,
            Vec3([0.25, 4.0, 0.75]),
            Vec3([1e30, -1.0, 1e30]),
            8.0,
            0.
        ),
        [60]
    );
}

#[test]
fn native_ray_candidates_follow_tree_or_x_maxima() {
    for policy in [
        None,
        Some(DbvtPolicy::GenericReference),
        Some(DbvtPolicy::MmdWin64Sse),
    ] {
        native_ray_queries(AxisSweep16::new(WORLD, 64, policy), policy.is_some());
        native_ray_queries(AxisSweep32::new(WORLD, 64, policy), policy.is_some());
    }
}
