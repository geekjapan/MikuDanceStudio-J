//! 56cc6c79 の GImpact の clang++ 単精度ビルドから採取した結果と比較する。
//! 旧 gim_bitset::resize はループを抜けないので、比較元の語配列を先に確保した。
//! 860 件以上は二重解放のあるラッパーを介さず gim_radix_sort_rtokens を直接呼んだ。
use mds_bullet_core::{
    gimpact::{
        containers::{next_prime, sort_hash_nodes, BitSet, Table},
        tree::{merge_contacts, merge_contacts_unique, Tree},
        Contact, ImpactMesh,
    },
    math::{Basis, Transform, Vec3},
    mesh::Triangle,
    util::Pool,
};
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0
    }
    fn point(&mut self) -> Vec3 {
        Vec3(std::array::from_fn(|_| {
            ((self.next() % 4001) as i32 - 2000) as f32 / 1024.
        }))
    }
    fn triangles(&mut self, n: usize) -> Vec<Triangle> {
        (0..n)
            .map(|index| Triangle {
                points: std::array::from_fn(|_| self.point()),
                index,
                part: 0,
            })
            .collect()
    }
}
fn emit(words: &mut Vec<u32>, c: &Contact) {
    words.extend(c.point.0.map(f32::to_bits));
    words.extend(c.normal.0.map(f32::to_bits));
    words.push(c.depth.to_bits());
    words.extend(c.features.map(|i| i as u32));
}
// 0–3 は左右の三角形検査の組合せ、4–5 は法線平均なし・あり。
// 6 はソート、7 はハッシュ表、8 はビット集合・素数・再確保、9 は再フィットと箱演算。
fn run(kind: u32, seed: u32, n: usize) -> Vec<u32> {
    let mut rng = Rng(seed);
    let mut words = Vec::new();
    match kind {
        0..=3 => {
            let a = ImpactMesh::new_gim(rng.triangles(n), 0.04);
            let tris = rng.triangles(n + 1);
            let bound = mds_bullet_core::gimpact::Face::new(tris[0].points, 0.07)
                .unwrap()
                .bounds();
            let b = ImpactMesh::new_gim(tris, 0.07);
            let t = Transform {
                basis: Basis([[0.8, -0.6, 0.], [0.6, 0.8, 0.], [0., 0., 1.]]),
                origin: rng.point(),
            };
            let u = Transform {
                basis: Basis([[0., 0., 1.], [0., 1., 0.], [-1., 0., 0.]]),
                origin: rng.point(),
            };
            fn tree(mesh: &ImpactMesh, flag: u32) -> Tree<'_> {
                if flag != 0 {
                    Tree::mesh(mesh)
                } else {
                    Tree::boxes(mesh.boxes())
                }
            }
            words.push(0);
            tree(&a, kind & 1).pairs(t, tree(&b, kind & 2), u, |i, j| {
                words[0] += 1;
                words.extend([i as u32, j as u32]);
            });
            let count_offset = words.len();
            words.push(0);
            if kind == 3 {
                a.hard_contacts(t, &b, u, |c| {
                    words[count_offset] += 1;
                    emit(&mut words, &c);
                });
            }
            let count_offset = words.len();
            words.push(0);
            a.boxes().query_transformed(bound, u, |i| {
                words[count_offset] += 1;
                words.push(i as u32);
            });
        }
        4 | 5 => {
            let mut point = rng.point();
            let mut input = Vec::new();
            for i in 0..n {
                let d = rng.next() % 5;
                if d == 1 {
                    point = rng.point();
                }
                let normal = rng.point();
                let depth = (rng.next() % 3) as f32 * 0.000003 + (rng.next() % 2) as f32 * 0.03;
                input.push(Contact {
                    point,
                    normal,
                    depth,
                    features: [i, d as usize],
                });
            }
            for c in merge_contacts(&input, kind == 5) {
                emit(&mut words, &c);
            }
            words.push(merge_contacts_unique(&input).is_some() as u32);
        }
        6 => {
            let mut arr: Vec<_> = (0..n)
                .map(|i| (rng.next() & 0xf00ffff0, i as u32))
                .collect();
            sort_hash_nodes(&mut arr);
            words.extend(arr.into_iter().map(|v| v.1));
        }
        7 => {
            let mut table = Table::array(12);
            let pos = |i: Option<usize>| i.map_or(u32::MAX, |j| j as u32);
            for i in 0..n {
                let key = rng.next() % 37;
                let op = rng.next() >> 29;
                match op {
                    0 => words.push(pos(table.insert_override(key, i))),
                    1 => words.push(pos(table.insert_unsorted(key, i))),
                    2 => words.push(table.remove(key).is_some() as u32),
                    3 => table.sort(),
                    4 => table.use_hash(),
                    5 => table.use_sorted_array(),
                    _ => words.push(pos(table.insert(key, i))),
                }
                words.extend([
                    table.entries().len() as u32,
                    table.is_hashed() as u32,
                    table.is_sorted() as u32,
                    pos(table.find(key)),
                ]);
            }
            for &(key, i) in table.entries() {
                words.extend([key, i as u32]);
            }
        }
        9 => {
            use mds_bullet_core::gimpact::{
                hard::Side,
                tree::{intersection, projection_interval, NodeData},
                BoxSet, Face, Relative,
            };
            let tris = rng.triangles(n);
            let bounds = |t: Transform| {
                tris.iter()
                    .map(|tri| Face::transformed(*tri, t, 0.05).unwrap().bounds())
                    .collect::<Vec<_>>()
            };
            let mut a = BoxSet::build_gim(&bounds(Transform::IDENTITY));
            let t = Transform {
                basis: Basis([[1.5, -0.6, 0.], [0.6, 0.8, 0.], [0., 0., 2.]]),
                origin: rng.point(),
            };
            let u = Transform {
                basis: Basis([[0., 0., 1.], [0., 1., 0.], [-1., 0., 0.]]),
                origin: rng.point(),
            };
            let cache = Relative::full_inverse(t, u);
            let origin = rng.point();
            let dir = rng.point();
            words.extend(cache.transform().apply(origin).0.map(f32::to_bits));
            assert!(a.refit(&bounds(u)));
            let face = Face::transformed(tris[0], u, 0.05).unwrap();
            let first = face.bounds();
            let plane = face.hard_plane();
            for i in 0..a.node_count() {
                let (b, data) = a.node(i).unwrap();
                words.extend(b.min.0.map(f32::to_bits));
                words.extend(b.max.0.map(f32::to_bits));
                match data {
                    NodeData::Leaf(index) => words.extend([0, index as u32]),
                    NodeData::Branch { children, escape } => {
                        words.push(escape as u32);
                        words.extend(children.map(|j| j as u32));
                    }
                }
                words.push(cache.overlaps(b, first, true) as u32);
                words.push(match plane.classify(b) {
                    Side::Back => 0,
                    Side::Crossing => 1,
                    Side::Front => 2,
                });
                let overlap = intersection(b, first);
                words.extend(overlap.min.0.map(f32::to_bits));
                words.extend(overlap.max.0.map(f32::to_bits));
                words.extend(projection_interval(b, dir).map(f32::to_bits));
            }
            a.ray(origin, dir, |i| words.push(i as u32));
        }
        8 => {
            let mut bits = BitSet::default();
            bits.resize(n);
            bits.fill(false);
            words.push(bits.capacity() as u32);
            for _ in 0..n {
                let j = rng.next() as usize % n;
                bits.set(j);
                words.push(bits.legacy_mask(j) as u32);
                bits.clear(rng.next() as usize % n);
            }
            for i in 0..bits.capacity() / 32 {
                words.push((0..32).fold(0, |a, j| a | ((bits.get(i * 32 + j) as u32) << j)));
            }
            bits.fill(true);
            words.push((0..32).fold(0, |a, j| a | ((bits.get(j) as u32) << j)));
            words.extend([next_prime(rng.next()), next_prime(rng.next() % 100000)]);
            let mut pool = Pool::new(vec![0u8; 2 * n + 8]);
            let a = pool.allocate(n).unwrap();
            for i in pool.get_mut(a).unwrap() {
                *i = rng.next() as u8;
            }
            let b = pool.reallocate(a, n + 8).unwrap();
            let c = pool.reallocate(b, n).unwrap();
            words.extend(pool.get_mut(c).unwrap().iter().map(|&i| i as u32));
            assert!(pool.free(c));
        }
        _ => unreachable!(),
    }
    words
}
#[test]
fn matches_native_word_order() {
    // 判定番号、乱数初期値、要素数、出力語数、32 ビット語ごとのハッシュ。
    for line in include_str!("fixtures/gimpact-util.txt").lines() {
        let mut fields = line.split_whitespace();
        let mut number = || fields.next().unwrap().parse::<u32>().unwrap();
        let words = run(number(), number(), number() as usize);
        assert_eq!(words.len(), number() as usize, "{line}");
        let expected = u64::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let actual = words.into_iter().fold(0xcbf29ce484222325u64, |hash, x| {
            (hash ^ u64::from(x)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(actual, expected, "{line}");
    }
}

#[test]
fn failed_reallocation_preserves_contents_and_generation() {
    let mut pool = Pool::new(vec![0u8; 8]);
    let b = pool.allocate(4).unwrap();
    pool.get_mut(b).unwrap().copy_from_slice(&[1, 2, 3, 4]);
    assert_eq!(pool.reallocate(b, 5), None);
    assert_eq!(pool.get_mut(b).unwrap(), [1, 2, 3, 4]);
    let c = pool.reallocate(b, 2).unwrap();
    assert!(!pool.free(b));
    assert_eq!(pool.get_mut(c).unwrap(), [1, 2]);
}

#[test]
fn bitset_growth_zeroes_new_words_and_preserves_high_bits() {
    let mut bits = BitSet::default();
    bits.set(31);
    bits.set(64);
    assert_eq!(bits.capacity(), 96);
    assert!(bits.get(31));
    assert_eq!(bits.legacy_mask(31), 0);
    assert!(!bits.get(63));
    bits.resize(31);
    assert!(!bits.get(64));
    bits.fill(true);
    bits.resize(32);
    assert!(bits.get(31));
    assert!(!bits.get(32));
}

#[test]
fn hash_rebuild_preserves_duplicates_as_unindexed_entries() {
    let mut t = Table::array(3);
    t.insert_unsorted(42, "first");
    t.insert_unsorted(42, "second");
    t.insert_unsorted(31, "third");
    assert!(t.check_threshold());
    assert_eq!(
        t.entries(),
        [(42, "first"), (u32::MAX, "second"), (31, "third")]
    );
    assert_eq!(t.find(u32::MAX), None);
    assert_eq!(t.remove(42), Some("first"));
    assert_eq!(t.find(31), Some(0));
    assert_eq!(t.insert_override(31, "last"), Some(0));
    assert_eq!(t.get_mut(31).copied(), Some("last"));
    assert_eq!(t.erase(1, true), Some("second"));
    t.clear();
    assert!(t.is_hashed());
    assert_eq!(t.find(31), None);
}

#[test]
fn radix_sort_keeps_equal_keys_stable_without_cloning_values() {
    let mut entries: Vec<_> = (0..1024).map(|i| ((i % 3) as u32, Box::new(i))).collect();
    sort_hash_nodes(&mut entries);
    for pair in entries.windows(2) {
        assert!(pair[0] < pair[1]);
    }
}
