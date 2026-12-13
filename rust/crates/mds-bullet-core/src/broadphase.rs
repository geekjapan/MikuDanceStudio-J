//! Altered Rust translation of Bullet 2.75 btSimpleBroadphase and btMultiSapBroadphase.
//! See core/mod.rs for the retained Bullet zlib notice.

use crate::axis_sweep::AxisSweep;
use crate::bvh::{BvhLeaf, OptimizedBvh};
use crate::dbvt::{Aabb, DbvtPolicy};
use crate::math::Vec3;
use crate::pair_cache::{AlgorithmKey, HashedPairCache, Pair, ProxyKey, ProxyState};
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Proxy {
    pub bounds: Aabb,
    pub owner: usize,
    pub filter: [i16; 2],
}

#[derive(Debug)]
struct Pool {
    capacity: u32,
    slots: Vec<Option<Proxy>>,
    states: Vec<ProxyState>,
    free: Vec<ProxyKey>,
}

impl Pool {
    fn new(capacity: u32) -> Self {
        assert!(capacity < i32::MAX as u32);
        Self {
            capacity,
            slots: Vec::new(),
            states: Vec::new(),
            free: Vec::new(),
        }
    }
    fn insert(&mut self, proxy: Proxy) -> Option<ProxyKey> {
        let [group, mask] = proxy.filter;
        let index = self
            .free
            .pop()
            .map_or(self.slots.len(), |key| key.0 as usize);
        if index >= self.capacity as usize {
            return None;
        }
        let state = ProxyState {
            uid: index as i32 + 2,
            group,
            mask,
        };
        if index == self.slots.len() {
            self.slots.push(Some(proxy));
            self.states.push(state);
        } else {
            self.slots[index] = Some(proxy);
            self.states[index] = state;
        }
        Some(ProxyKey(index as u32))
    }
    fn remove(&mut self, key: ProxyKey) {
        self.slots[key.0 as usize].take().expect("live proxy");
        self.free.push(key);
    }
    fn get(&self, key: ProxyKey) -> &Proxy {
        self.slots[key.0 as usize].as_ref().expect("live proxy")
    }
    fn update(&mut self, key: ProxyKey, bounds: Aabb) {
        self.slots[key.0 as usize]
            .as_mut()
            .expect("live proxy")
            .bounds = bounds;
    }
    fn overlaps(&self, a: ProxyKey, b: ProxyKey) -> bool {
        DbvtPolicy::GenericReference.intersects(self.get(a).bounds, self.get(b).bounds)
    }
    fn ray_test(&self, mut process: impl FnMut(ProxyKey) -> bool) {
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.is_some() {
                process(ProxyKey(i as u32));
            }
        }
    }
}

/// 旧版と同じ総当たりの検査。AABB の変更によるペア更新は calculate_overlapping_pairs で行う。
#[derive(Debug)]
pub struct SimpleBroadphase {
    pool: Pool,
    cache: HashedPairCache,
}

impl SimpleBroadphase {
    pub fn new(capacity: u32) -> Self {
        Self {
            pool: Pool::new(capacity),
            cache: HashedPairCache::new(),
        }
    }

    pub fn add(&mut self, proxy: Proxy) -> Option<ProxyKey> {
        self.pool.insert(proxy)
    }
    pub fn proxy(&self, key: ProxyKey) -> &Proxy {
        self.pool.get(key)
    }
    pub fn update(&mut self, key: ProxyKey, bounds: Aabb) {
        self.pool.update(key, bounds);
    }
    pub fn remove(&mut self, key: ProxyKey, release: impl FnMut(AlgorithmKey)) {
        self.cache.remove_proxy(key, &self.pool.states, release);
        self.pool.remove(key);
    }
    pub fn pairs(&self) -> &[Pair] {
        self.cache.pairs()
    }
    pub fn set_pair_algorithm(&mut self, index: usize, algorithm: AlgorithmKey) {
        self.cache.set_algorithm(index, algorithm);
    }
    pub fn test_overlap(&self, a: ProxyKey, b: ProxyKey) -> bool {
        self.pool.overlaps(a, b)
    }
    /// レイ候補をスロット順にすべて通知する。旧版はコールバックの戻り値を無視する。
    pub fn ray_test(&self, process: impl FnMut(ProxyKey) -> bool) {
        self.pool.ray_test(process);
    }

    pub fn calculate_overlapping_pairs(&mut self, mut release: impl FnMut(AlgorithmKey)) {
        let slots = &self.pool.slots;
        let end = slots.iter().rposition(Option::is_some).map_or(0, |i| i + 1);
        let slots = &slots[..end];
        for (i, first) in slots.iter().enumerate() {
            let Some(first) = first else { continue };
            for (j, other) in slots.iter().enumerate().skip(i + 1) {
                let Some(other) = other else { continue };
                let a = ProxyKey(i as u32);
                let b = ProxyKey(j as u32);
                if DbvtPolicy::GenericReference.intersects(first.bounds, other.bounds) {
                    self.cache.add(a, b, &self.pool.states);
                } else {
                    self.cache.remove(a, b, &self.pool.states, &mut release);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Bridge {
    region: usize,
    child: ProxyKey,
}

/// 各領域を覆う SAP と、領域の選択に使う量子化 BVH。キーは親プロキシ単位で扱う。
#[derive(Debug)]
pub struct MultiSapBroadphase<const BITS: u32 = 32> {
    pool: Pool,
    regions: Vec<AxisSweep<BITS>>,
    tree: OptimizedBvh,
    bridges: Vec<Vec<Bridge>>,
    pairs: Vec<Pair>,
    scratch: Vec<Pair>,
}

impl<const BITS: u32> MultiSapBroadphase<BITS> {
    /// 各領域の容量は親と同じ。bounds は regions のすべてを含むこと。
    pub fn new(bounds: Aabb, regions: &[Aabb], capacity: u32) -> Self {
        let leaves: Vec<_> = regions
            .iter()
            .enumerate()
            .map(|(i, &bounds)| BvhLeaf {
                bounds,
                part: 0,
                index: i as i32,
            })
            .collect();
        Self {
            pool: Pool::new(capacity),
            regions: regions
                .iter()
                .map(|&a| AxisSweep::new(a, capacity.max(2), None))
                .collect(),
            tree: OptimizedBvh::build_internal(&leaves, bounds, 1.0),
            bridges: Vec::new(),
            pairs: Vec::new(),
            scratch: Vec::new(),
        }
    }
    pub fn add(&mut self, proxy: Proxy) -> Option<ProxyKey> {
        let key = self.pool.insert(proxy)?;
        if key.0 as usize == self.bridges.len() {
            self.bridges.push(Vec::new());
        }
        self.update(key, proxy.bounds);
        Some(key)
    }
    pub fn proxy(&self, key: ProxyKey) -> &Proxy {
        self.pool.get(key)
    }
    pub fn regions(&self, key: ProxyKey) -> impl Iterator<Item = usize> + '_ {
        self.bridges[key.0 as usize].iter().map(|b| b.region)
    }
    pub fn update(&mut self, key: ProxyKey, bounds: Aabb) {
        self.pool.update(key, bounds);
        let parent = key.0 as usize;
        let proxy = self.pool.get(key);
        let bridges = &mut self.bridges[parent];
        let regions = &mut self.regions;
        self.tree.aabb_test(bounds, |_, index| {
            let region = index as usize;
            let sap = &mut regions[region];
            if !bridges.iter().any(|b| b.region == region)
                && DbvtPolicy::GenericReference.intersects(bounds, sap.bounds())
            {
                let [group, mask] = proxy.filter;
                let child = sap.add(bounds.min, bounds.max, proxy.owner, group, mask, parent);
                bridges.push(Bridge { region, child });
            }
        });
        // 旧版で削除と入れ替えが重なると次の要素が残るため、入れ替えた要素も検査する。
        let mut i = 0;
        while i < bridges.len() {
            let Bridge { region, child } = bridges[i];
            let sap = &mut regions[region];
            if DbvtPolicy::GenericReference.intersects(bounds, sap.bounds()) {
                sap.update(child, bounds.min, bounds.max, |_| unreachable!());
                i += 1;
            } else {
                sap.remove(child, |_| unreachable!());
                bridges.swap_remove(i);
            }
        }
    }
    /// 旧版の destroyProxy は未実装。子の参照と親のアルゴリズムを両方解放する。
    pub fn remove(&mut self, key: ProxyKey, mut release: impl FnMut(AlgorithmKey)) {
        for b in self.bridges[key.0 as usize].drain(..) {
            self.regions[b.region].remove(b.child, |_| unreachable!());
        }
        self.pairs.retain(|p| {
            if p.proxies.contains(&key) {
                if let Some(a) = p.algorithm {
                    release(a);
                }
                false
            } else {
                true
            }
        });
        self.pool.remove(key);
    }
    pub fn pairs(&self) -> &[Pair] {
        &self.pairs
    }
    pub fn set_pair_algorithm(&mut self, index: usize, algorithm: AlgorithmKey) {
        self.pairs[index].algorithm = Some(algorithm);
    }
    pub fn test_overlap(&self, a: ProxyKey, b: ProxyKey) -> bool {
        self.pool.overlaps(a, b)
    }
    /// 子領域の個数に関係なく各親を一度だけ通知する。
    pub fn ray_test(&self, process: impl FnMut(ProxyKey) -> bool) {
        self.pool.ray_test(process);
    }

    /// 子の量子化による余分な候補を親 AABB で絞る。ネイティブポインター順の代わりに
    /// 親スロットの降順を使い、複数領域にまたがるペアのアルゴリズムは一つだけ維持する。
    pub fn calculate_overlapping_pairs(&mut self, mut release: impl FnMut(AlgorithmKey)) {
        let pairs = &mut self.scratch;
        pairs.clear();
        for sap in &self.regions {
            for pair in sap.pairs() {
                let [a, b] = pair
                    .proxies
                    .map(|child| ProxyKey(sap.handle(child).unwrap().multi_sap_parent as u32));
                if self.pool.overlaps(a, b) {
                    pairs.push(Pair::new(a, b, &self.pool.states));
                }
            }
        }
        let order = |pair: &Pair| Reverse(pair.proxies.map(|k| k.0));
        pairs.sort_unstable_by_key(order);
        pairs.dedup_by_key(|pair| pair.proxies);
        let mut next = pairs.iter_mut().peekable();
        for old in &self.pairs {
            while next.peek().is_some_and(|p| order(p) < order(old)) {
                next.next();
            }
            if let Some(p) = next.next_if(|p| p.proxies == old.proxies) {
                *p = *old;
            } else if let Some(a) = old.algorithm {
                release(a);
            }
        }
        std::mem::swap(&mut self.pairs, pairs);
    }
}

/// btSimpleBroadphase と btMultiSapBroadphase の getBroadphaseAabb。
pub const GLOBAL_BOUNDS: Aabb = Aabb {
    min: Vec3([-1e18; 3]),
    max: Vec3([1e18; 3]),
};
