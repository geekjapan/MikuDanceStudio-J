#![forbid(unsafe_code)]
#[path = "../../../rust/crates/mds-bullet/src/core/dbvt.rs"]
pub mod dbvt;
pub use dbvt_math as math;
#[path = "../../../rust/crates/mds-bullet/src/core/pair_cache.rs"]
pub mod pair_cache;

#[cfg(test)]
mod select;

fn policy() -> dbvt::DbvtPolicy {
    match std::env::var("DBVT_POLICY").unwrap().as_str() {
        "mmd-win64-sse" => dbvt::DbvtPolicy::MmdWin64Sse,
        "generic-reference" => dbvt::DbvtPolicy::GenericReference,
        _ => panic!("explicit DBVT_POLICY required"),
    }
}
#[test]
fn native_controlled_address_parity() {
    dbvt::tests::native_controlled_address_parity(policy());
}
#[test]
fn ordinary_native_and_production_allocator_query_sets() {
    dbvt::tests::ordinary_native_and_production_allocator_query_sets(policy());
}

mod core {
    pub use crate::{dbvt, math, pair_cache};
}

#[path = "../../../rust/crates/mds-bullet/tests/pure_bullet/dbvt.rs"]
mod windows;

#[test]
fn generic_intersection_differs_only_for_the_recorded_windows_cases() {
    let inputs = include_str!("../../../rust/crates/mds-bullet/tests/dbvt_data/inputs.tsv");
    let expected = include_str!("../../../rust/crates/mds-bullet/tests/dbvt_data/inline-aabb.tsv");
    let consumer: Vec<_> = include_str!("data/consumer-aabb.tsv").lines().collect();
    assert_eq!(consumer.len(), 51);
    let mut different = Vec::new();
    for (id, (row, result)) in inputs.lines().zip(expected.lines()).enumerate() {
        let mut values = row
            .split_whitespace()
            .map(|w| f32::from_bits(w.parse().unwrap()));
        let mut bounds = || dbvt::Aabb {
            min: math::Vec3(std::array::from_fn(|_| values.next().unwrap())),
            max: math::Vec3(std::array::from_fn(|_| values.next().unwrap())),
        };
        let (a, b) = (bounds(), bounds());
        let intersects = dbvt::DbvtPolicy::GenericReference.intersects(a, b);
        let mut words = vec![u32::from(intersects)];
        for merged in [a.merge(b), b.merge(a)] {
            words.extend(
                merged
                    .min
                    .0
                    .into_iter()
                    .chain(merged.max.0)
                    .map(f32::to_bits),
            );
        }
        let encoded = words
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let input = row.split_whitespace().collect::<Vec<_>>().join(",");
        assert_eq!(consumer[id], format!("{id}|{input}|{encoded}"));
        let actual = result.split(',').nth(1).unwrap().parse::<u32>().unwrap();
        if u32::from(intersects) != actual {
            different.push(id);
        }
    }
    assert_eq!(different, (27..51).collect::<Vec<_>>());
}

#[test]
fn the_only_leaf_moves_to_the_free_slot_and_back() {
    let mut tree = dbvt::Dbvt::new(policy());
    let point = dbvt::Aabb {
        min: math::Vec3([-0.0, 1.0, 2.0]),
        max: math::Vec3([0.0, 1.0, 2.0]),
    };
    for key in [pair_cache::ProxyKey(7), pair_cache::ProxyKey(9)] {
        tree.insert(key, point);
        tree.bind_native_address_ranks(&[(Some(key), point, 1)], None);
        assert_eq!(tree.test_counters(), (1, -1, 0));
        tree.remove(key);
        tree.bind_native_address_ranks(&[], Some(1));
        assert_eq!(tree.test_counters(), (0, -1, 0));
    }
}
