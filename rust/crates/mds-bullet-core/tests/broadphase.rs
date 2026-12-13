use mds_bullet_core::{
    broadphase::{MultiSapBroadphase, Proxy, SimpleBroadphase},
    dbvt::Aabb,
    math::Vec3,
    pair_cache::{AlgorithmKey, Pair},
};

fn span(lo: f32, hi: f32) -> Aabb {
    Aabb {
        min: Vec3([lo, -10., -10.]),
        max: Vec3([hi, 10., 10.]),
    }
}

fn proxy(owner: usize, lo: f32, hi: f32) -> Proxy {
    Proxy {
        owner,
        bounds: span(lo, hi),
        filter: [1, -1],
    }
}

#[test]
fn simple_pair_order_filter_release_and_free_list() {
    let mut bp = SimpleBroadphase::new(4);
    let a = bp.add(proxy(1, 0., 1.)).unwrap();
    let b = bp.add(proxy(2, 1., 3.)).unwrap();
    let c = bp.add(proxy(3, 0., 3.)).unwrap();
    let d = bp
        .add(Proxy {
            filter: [2, 2],
            ..proxy(4, 0., 3.)
        })
        .unwrap();
    assert!(bp.add(proxy(5, 1., 2.)).is_none());
    assert!(bp.pairs().is_empty());
    bp.calculate_overlapping_pairs(|_| unreachable!());
    let pairs = |b: &SimpleBroadphase| b.pairs().iter().map(|p| p.proxies).collect::<Vec<_>>();
    assert_eq!(pairs(&bp), [[a, b], [a, c], [b, c]]);
    bp.set_pair_algorithm(0, AlgorithmKey(42));
    bp.update(b, span(1.5, 3.));
    let mut released = vec![];
    bp.calculate_overlapping_pairs(|a| released.push(a));
    assert_eq!(released, [AlgorithmKey(42)]);
    assert_eq!(pairs(&bp), [[b, c], [a, c]]);
    bp.remove(c, |_| unreachable!());
    bp.remove(a, |_| unreachable!());
    assert!(bp.pairs().is_empty());
    assert_eq!(bp.add(proxy(7, 0., 3.)), Some(a));
    let mut hits = vec![];
    bp.ray_test(|k| {
        hits.push(k);
        false
    });
    assert_eq!(hits, [a, b, d]);
}

#[test]
fn child_reuse_does_not_lose_a_live_parent_pair() {
    // 56cc6c79 は 34 の右領域の子が 62 に再利用された際、残る左領域の
    // 34 と 50 の重なりを失う。親のアルゴリズムは重なりが終わるまで保持する。
    let mut bp = MultiSapBroadphase::<32>::new(span(0., 10.), &[span(0., 5.), span(5., 10.)], 8);
    let a = bp.add(proxy(34, 3.25, 5.75)).unwrap();
    let b = bp.add(proxy(50, 3.5, 5.5)).unwrap();
    let c = bp.add(proxy(62, 0., 1.)).unwrap();
    bp.calculate_overlapping_pairs(|_| unreachable!());
    assert_eq!(bp.pairs().len(), 1);
    bp.set_pair_algorithm(0, AlgorithmKey(7));
    bp.update(a, span(3., 4.5));
    bp.calculate_overlapping_pairs(|_| unreachable!());
    bp.update(c, span(6., 10.));
    bp.calculate_overlapping_pairs(|_| unreachable!());
    assert_eq!(
        bp.pairs(),
        [Pair {
            proxies: [a, b],
            algorithm: Some(AlgorithmKey(7)),
            internal_info: 0
        }]
    );
    assert_eq!(bp.regions(b).count(), 2);
    assert_eq!(bp.regions(a).collect::<Vec<_>>(), [0]);
    assert_eq!(bp.regions(c).collect::<Vec<_>>(), [1]);
    let mut released = vec![];
    bp.remove(b, |k| released.push(k));
    assert_eq!(released, [AlgorithmKey(7)]);
    assert!(bp.pairs().is_empty());
    let mut hits = vec![];
    bp.ray_test(|k| {
        hits.push(k);
        false
    });
    assert_eq!(hits, [a, c]);
}

#[test]
fn region_crossings_match_brute_force_with_both_sap_widths() {
    fn run<const BITS: u32>() {
        let regions = [span(-10., -5.), span(-5., 0.), span(0., 5.), span(5., 10.)];
        let mut bp = MultiSapBroadphase::<BITS>::new(span(-10., 10.), &regions, 32);
        let mut reference = SimpleBroadphase::new(32);
        let mut seed = 813_u32;
        let mut next = |n| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) % n
        };
        let mut keys = vec![];
        for i in 0..24 {
            let p = Proxy {
                filter: [1 << next(4), next(15) as i16 + 1],
                ..proxy(i, -10., 10.)
            };
            let key = bp.add(p).unwrap();
            assert_eq!(reference.add(p), Some(key));
            keys.push(key);
        }
        let ordered = |pairs: &[Pair]| {
            let mut ids: Vec<_> = pairs.iter().map(|p| p.proxies.map(|k| k.0)).collect();
            ids.sort_unstable();
            ids
        };
        for _ in 0..512 {
            let key = keys[next(24) as usize];
            let x = next(65) as f32 / 4. - 8.;
            let h = next(9) as f32 / 4.;
            let bounds = span(x - h, x + h);
            reference.update(key, bounds);
            bp.update(key, bounds);
            reference.calculate_overlapping_pairs(|_| unreachable!());
            bp.calculate_overlapping_pairs(|_| unreachable!());
            assert_eq!(ordered(bp.pairs()), ordered(reference.pairs()));
        }
    }
    run::<16>();
    run::<32>();
}
