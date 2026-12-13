//! Altered Rust translation of gim_bitset, gim_hash_table and gim_radixsort.
//! Copyright (c) 2006 Francisco Leon Najera. See gimpact.rs for the zlib notice.

use crate::util::DenseMap;

#[derive(Default)]
pub struct BitSet {
    words: Vec<u32>,
}

impl BitSet {
    /// 旧版は要求したビット番号を含む最後の 32 ビット語まで確保する。
    pub fn resize(&mut self, bit: usize) {
        // 旧版の初期化ループには添字の更新が抜けている。
        self.words.resize(bit / 32 + 1, 0);
    }
    pub fn capacity(&self) -> usize {
        self.words.len() * 32
    }
    pub fn fill(&mut self, set: bool) {
        self.words.fill(if set { u32::MAX } else { 0 });
    }
    pub fn set(&mut self, bit: usize) {
        if bit >= self.capacity() {
            self.resize(bit);
        }
        self.words[bit / 32] |= 1 << (bit % 32);
    }
    pub fn clear(&mut self, bit: usize) {
        if let Some(word) = self.words.get_mut(bit / 32) {
            *word &= !(1 << (bit % 32));
        }
    }
    pub fn get(&self, bit: usize) -> bool {
        self.words
            .get(bit / 32)
            .is_some_and(|word| word & (1 << (bit % 32)) != 0)
    }
    /// gim_bitset::get はマスクを char に切り詰める。上位ビットも検査する場合は get を使う。
    pub fn legacy_mask(&self, bit: usize) -> i8 {
        if self.get(bit) {
            (1u32 << (bit % 32)) as i8
        } else {
            0
        }
    }
}

fn delta(a: u32, b: u32) -> i32 {
    a.wrapping_sub(b) as i32
}

/// キー差の符号と同値のときの左優先を保存する。比較は全順序にならない場合がある。
pub fn heap_sort<T>(items: &mut [(u32, T)]) {
    fn sift<T>(items: &mut [(u32, T)], mut i: usize) {
        while i < items.len() / 2 {
            let mut child = 2 * i + 1;
            if child + 1 < items.len() && delta(items[child].0, items[child + 1].0) < 0 {
                child += 1;
            }
            if delta(items[i].0, items[child].0) >= 0 {
                break;
            }
            items.swap(i, child);
            i = child;
        }
    }
    for i in (0..items.len() / 2).rev() {
        sift(items, i);
    }
    for n in (1..items.len()).rev() {
        items.swap(0, n);
        sift(&mut items[..n], 0);
    }
}

/// 11, 11, 10 ビットの順で添字を安定に並べ替える。
pub fn radix_order(keys: &[u32]) -> Vec<usize> {
    let mut order: Vec<_> = (0..keys.len()).collect();
    let mut scratch = vec![0; keys.len()];
    for shift in [0, 11, 22] {
        let mut starts = [0usize; 2048];
        let digit = |key: u32| ((key >> shift) & 2047u32) as usize;
        for &key in keys {
            starts[digit(key)] += 1;
        }
        let mut sum = 0;
        for slot in &mut starts {
            let count = *slot;
            *slot = sum;
            sum += count;
        }
        for &i in &order {
            let dst = &mut starts[digit(keys[i])];
            scratch[*dst] = i;
            *dst += 1;
        }
        std::mem::swap(&mut order, &mut scratch);
    }
    order
}

pub fn sort_hash_nodes<T>(items: &mut [(u32, T)]) {
    if items.len() < 860 {
        heap_sort(items);
        return;
    }
    let keys: Vec<_> = items.iter().map(|v| v.0).collect();
    let mut dest = vec![0; items.len()];
    for (i, j) in radix_order(&keys).into_iter().enumerate() {
        dest[j] = i;
    }
    for i in 0..items.len() {
        while dest[i] != i {
            let j = dest[i];
            items.swap(i, j);
            dest.swap(i, j);
        }
    }
}

/// バケット数の旧版の選択表。実際の索引のメモリ管理は DenseMap に任せる。
pub fn next_prime(size: u32) -> u32 {
    const PRIMES: [u32; 28] = [
        53, 97, 193, 389, 769, 1543, 3079, 6151, 12289, 24593, 49157, 98317, 196613, 393241,
        786433, 1572869, 3145739, 6291469, 12582917, 25165843, 50331653, 100663319, 201326611,
        402653189, 805306457, 1610612741, 3221225473, 4294967291,
    ];
    PRIMES[PRIMES[..27].partition_point(|&p| p < size)]
}

/// gim_hash_table の配列順、索引切替、重複キー処理を保存する。
/// u32::MAX は配列には残すがハッシュ索引に登録しない。
pub struct Table<T> {
    entries: Vec<(u32, T)>,
    index: Option<DenseMap<u32, usize>>,
    sorted: bool,
    threshold: usize,
}
impl<T> Default for Table<T> {
    fn default() -> Self {
        Self {
            index: Some(DenseMap::default()),
            ..Self::array(usize::MAX)
        }
    }
}

impl<T> Table<T> {
    pub fn array(threshold: usize) -> Self {
        Self {
            entries: vec![],
            index: None,
            sorted: false,
            threshold,
        }
    }
    pub fn entries(&self) -> &[(u32, T)] {
        &self.entries
    }
    pub fn is_hashed(&self) -> bool {
        self.index.is_some()
    }
    pub fn is_sorted(&self) -> bool {
        self.sorted || self.entries.len() < 2
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        if self.is_hashed() {
            self.sorted = false;
            self.index = Some(DenseMap::default());
        }
    }
    fn rehash(&mut self) {
        let mut index = DenseMap::default();
        for (i, (key, _)) in self.entries.iter_mut().enumerate() {
            if *key == u32::MAX {
                continue;
            }
            if index.get(key).is_some() {
                *key = u32::MAX;
            } else {
                index.insert(*key, i);
            }
        }
        self.index = Some(index);
    }
    pub fn use_hash(&mut self) {
        if !self.is_hashed() {
            self.rehash();
        }
    }
    pub fn check_threshold(&mut self) -> bool {
        if self.entries.len() >= self.threshold {
            self.use_hash();
        }
        self.is_hashed()
    }
    pub fn sort(&mut self) {
        if self.is_sorted() {
            return;
        }
        sort_hash_nodes(&mut self.entries);
        self.sorted = true;
        if self.is_hashed() {
            self.rehash();
        }
    }
    /// ハッシュを解除するときだけ整列する。配列モードでの再整列には sort を使う。
    pub fn use_sorted_array(&mut self) {
        if self.index.take().is_some() {
            self.sort();
        }
    }
    fn search(&self, key: u32) -> Result<usize, usize> {
        let (mut lo, mut hi) = (0, self.entries.len());
        while lo < hi {
            let mid = lo + (hi - lo - 1) / 2;
            match delta(self.entries[mid].0, key).cmp(&0) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Ok(mid),
            }
        }
        Err(lo)
    }
    pub fn find(&self, key: u32) -> Option<usize> {
        if let Some(index) = &self.index {
            return index.get(&key).copied();
        }
        if self.is_sorted() {
            self.search(key).ok()
        } else {
            None
        }
    }
    pub fn get_mut(&mut self, key: u32) -> Option<&mut T> {
        let i = self.find(key)?;
        Some(&mut self.entries[i].1)
    }
    pub fn insert(&mut self, key: u32, value: T) -> Option<usize> {
        self.add(key, value, false, false)
    }
    /// 旧版の戻り値はハッシュ時には置換位置、整列時には挿入または置換位置、
    /// 未整列時には追加後の要素数。GIM_INVALID_HASH は None とする。
    pub fn insert_override(&mut self, key: u32, value: T) -> Option<usize> {
        self.add(key, value, true, false)
    }
    pub fn insert_unsorted(&mut self, key: u32, value: T) -> Option<usize> {
        self.add(key, value, false, true)
    }
    fn add(&mut self, key: u32, value: T, replace: bool, append: bool) -> Option<usize> {
        let n = self.entries.len();
        if let Some(index) = &mut self.index {
            if key != u32::MAX {
                if let Some(&i) = index.get(&key) {
                    if replace {
                        self.entries[i].1 = value;
                    }
                    return Some(i);
                }
                index.insert(key, n);
            }
        } else if append || !self.is_sorted() {
            self.entries.push((key, value));
            self.sorted = false;
            return replace.then_some(n + 1);
        } else if key != u32::MAX && n != 0 {
            match self.search(key) {
                Ok(i) => {
                    if replace {
                        self.entries[i].1 = value;
                    }
                    return Some(i);
                }
                Err(i) => {
                    self.entries.insert(i, (key, value));
                    self.check_threshold();
                    return replace.then_some(i);
                }
            }
        } else {
            self.entries.push((key, value));
            return None;
        }
        self.entries.push((key, value));
        self.sorted = false;
        None
    }
    pub fn remove(&mut self, key: u32) -> Option<T> {
        self.erase(self.find(key)?, false)
    }
    pub fn erase(&mut self, i: usize, unordered: bool) -> Option<T> {
        let key = self.entries.get(i)?.0;
        if !unordered && !self.is_hashed() && self.is_sorted() {
            let (_, v) = self.entries.remove(i);
            if self.entries.len() < 2 {
                self.sorted = false;
            }
            return Some(v);
        }
        self.sorted = false;
        let (_, v) = self.entries.swap_remove(i);
        if let Some(index) = &mut self.index {
            index.remove(&key);
            if let Some(&(next, _)) = self.entries.get(i) {
                if next != u32::MAX {
                    index.insert(next, i);
                }
            }
        }
        Some(v)
    }
}
