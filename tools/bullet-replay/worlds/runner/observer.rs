//! ディスパッチャーのキー再利用を、旧版と同じ生成ごとの連番で観測する。
//! DBVT 単体検査は別の世代管理を持ち、ここでの記録を開始しない。
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Default)]
struct Ledger {
    row: usize,
    next_algorithm: usize,
    next_manifold: usize,
    algorithms: BTreeMap<u32, usize>,
    manifolds: BTreeMap<u32, usize>,
    deferred: Vec<u32>,
}

thread_local! { static LOG: RefCell<Option<Ledger>> = const { RefCell::new(None) }; }

pub fn row(row: usize) {
    LOG.with_borrow_mut(|log| log.get_or_insert_with(Ledger::default).row = row);
}

fn record(f: impl FnOnce(&mut Ledger)) {
    LOG.with_borrow_mut(|log| {
        if let Some(ledger) = log {
            f(ledger);
        }
    });
}

pub fn algorithm_alloc(key: u32) {
    record(|s| {
        s.next_algorithm += 1;
        assert!(s.algorithms.insert(key, s.next_algorithm).is_none());
        println!("E {} A+ {}", s.row, s.next_algorithm);
    });
}

pub fn algorithm_free(key: u32) {
    record(|s| {
        let generation = s.algorithms.remove(&key).unwrap();
        assert!(!s.manifolds.contains_key(&key));
        println!("E {} A- {}", s.row, generation);
    });
}

pub fn manifold_alloc(key: u32, bodies: [usize; 2]) {
    record(|s| {
        s.next_manifold += 1;
        assert!(s.manifolds.insert(key, s.next_manifold).is_none());
        println!(
            "E {} M+ {} {} {}",
            s.row, s.next_manifold, bodies[0], bodies[1]
        );
    });
}

pub fn manifold_free(key: u32) {
    record(|s| {
        let generation = s.manifolds.remove(&key).unwrap();
        println!("E {} M- {}", s.row, generation);
    });
}

pub fn unregister(owner: usize) {
    record(|s| println!("E {} U {}", s.row, owner));
}

pub fn algorithm(key: u32) -> usize {
    LOG.with_borrow(|log| log.as_ref().unwrap().algorithms[&key])
}

pub fn manifold(key: u32) -> usize {
    LOG.with_borrow(|log| log.as_ref().unwrap().manifolds[&key])
}

pub fn empty() {
    record(|s| {
        assert!(s.algorithms.is_empty());
        assert!(s.manifolds.is_empty());
        assert!(s.deferred.is_empty());
    });
}

pub fn update(owner: usize, start: bool) {
    record(|s| println!("E {} {} {}", s.row, if start { "U+" } else { "U-" }, owner));
}

// 解放を遅延させる異常対照専用。通常の検査ではキューは空のまま。
pub fn defer(key: u32) {
    record(|s| s.deferred.push(key));
}

pub fn drain() -> Vec<u32> {
    LOG.with_borrow_mut(|log| std::mem::take(&mut log.as_mut().unwrap().deferred))
}
