//! Altered Rust translation of Bullet 2.75 LinearMath and GImpact support utilities.
//! See core/mod.rs and gimpact.rs for the original license notices.
use crate::math::{Quat, Transform, Vec3};
use std::collections::HashMap;

/// The Win32 build sign-extends char and shifts a signed int.
pub fn string_hash(name: &[u8]) -> u32 {
    name.iter()
        .take_while(|&&b| b != 0)
        .fold(2166136261u32, |hash, &b| {
            (hash ^ b as i8 as u32).wrapping_mul(16777619)
        })
}
pub fn key_hash(mut key: i32) -> u32 {
    key = key.wrapping_add(!(key << 15));
    key ^= key >> 10;
    key = key.wrapping_add(key << 3);
    key ^= key >> 6;
    key = key.wrapping_add(!(key << 11));
    (key ^ (key >> 16)) as u32
}

/// Preserve btHashMap's dense iteration order and swap-with-last removal.
pub struct DenseMap<K, V> {
    index: HashMap<K, usize>,
    items: Vec<(K, V)>,
}
impl<K, V> Default for DenseMap<K, V> {
    fn default() -> Self {
        Self {
            index: HashMap::new(),
            items: vec![],
        }
    }
}
impl<K: Eq + std::hash::Hash + Clone, V> DenseMap<K, V> {
    pub fn entries(&self) -> &[(K, V)] {
        &self.items
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        Some(&self.items[*self.index.get(key)?].1)
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(&i) = self.index.get(&key) {
            return Some(std::mem::replace(&mut self.items[i].1, value));
        }
        self.index.insert(key.clone(), self.items.len());
        self.items.push((key, value));
        None
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = self.index.remove(key)?;
        let (_, v) = self.items.swap_remove(i);
        if let Some((k, _)) = self.items.get(i) {
            *self.index.get_mut(k).unwrap() = i;
        }
        Some(v)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    start: usize,
    generation: u64,
}
impl Block {
    pub fn index(self) -> usize {
        self.start
    }
}

/// Contiguous, typed storage for the fixed-size Bullet pool and GImpact's multi-element blocks.
/// The element type determines alignment. Only live generations can be released.
pub struct Pool<T> {
    data: Vec<T>,
    sizes: Vec<(usize, u64)>,
    holes: Vec<(usize, usize)>,
    next: usize,
    generation: u64,
}
impl<T> Pool<T> {
    pub fn new(data: Vec<T>) -> Self {
        Self {
            sizes: vec![(0, 0); data.len()],
            data,
            holes: vec![],
            next: 0,
            generation: 0,
        }
    }
    pub fn allocate(&mut self, count: usize) -> Option<Block> {
        if count == 0 {
            return None;
        }
        let generation = self.generation.checked_add(1)?;
        let start = if let Some(i) = self.holes.iter().rposition(|&(_, n)| n >= count) {
            let (offset, n) = self.holes[i];
            if n == count {
                self.holes.swap_remove(i);
            } else {
                self.holes[i] = (offset + count, n - count);
            }
            offset
        } else {
            let i = self.next;
            if count > self.data.len() - i {
                return None;
            }
            self.next += count;
            i
        };
        self.generation = generation;
        self.sizes[start] = (count, generation);
        Some(Block { start, generation })
    }
    pub fn allocate_bytes(&mut self, bytes: usize) -> Option<Block> {
        let size = std::mem::size_of::<T>();
        if size == 0 {
            return None;
        }
        self.allocate(bytes.div_ceil(size))
    }
    fn size(&self, b: Block) -> Option<usize> {
        let &(n, g) = self.sizes.get(b.start)?;
        (g == b.generation && n > 0).then_some(n)
    }
    pub fn get_mut(&mut self, b: Block) -> Option<&mut [T]> {
        let n = self.size(b)?;
        Some(&mut self.data[b.start..b.start + n])
    }
    /// gim_realloc の確保、短い方の長さだけコピー、解放という順序を保つ。
    /// 新しい領域を確保できない場合、元のブロックは引き続き有効。
    pub fn reallocate(&mut self, b: Block, count: usize) -> Option<Block>
    where
        T: Copy,
    {
        let copy = self.size(b)?.min(count);
        let new = self.allocate(count)?;
        self.data.copy_within(b.start..b.start + copy, new.start);
        self.free(b);
        Some(new)
    }

    pub fn free(&mut self, b: Block) -> bool {
        let Some(n) = self.size(b) else { return false };
        self.sizes[b.start] = (0, 0);
        self.holes.push((b.start, n));
        true
    }
    pub fn available(&self) -> usize {
        self.data.len() - self.next + self.holes.iter().map(|e| e.1).sum::<usize>()
    }
}

pub struct Stack {
    data: Vec<u8>,
    used: usize,
    levels: Vec<Block>,
    generation: u64,
}
impl Stack {
    pub fn new(bytes: usize) -> Self {
        Self {
            data: vec![0; bytes],
            used: 0,
            levels: vec![],
            generation: 0,
        }
    }
    pub fn available(&self) -> usize {
        self.data.len() - self.used
    }
    pub fn allocate(&mut self, n: usize) -> Option<&mut [u8]> {
        let start = self.used;
        if n >= self.available() {
            return None;
        }
        self.used += n;
        Some(&mut self.data[start..self.used])
    }
    pub fn begin(&mut self) -> Option<Block> {
        let b = Block {
            start: self.used,
            generation: self.generation.checked_add(1)?,
        };
        self.allocate(2 * std::mem::size_of::<usize>())?;
        self.generation = b.generation;
        self.levels.push(b);
        Some(b)
    }
    pub fn end(&mut self, b: Block) -> bool {
        if self.levels.last() != Some(&b) {
            return false;
        }
        self.levels.pop();
        self.used = b.start;
        true
    }
}

pub struct MotionState {
    pub graphics: Transform,
    pub offset: Transform,
    pub start: Transform,
}
impl MotionState {
    pub fn new(start: Transform, offset: Transform) -> Self {
        Self {
            graphics: start,
            offset,
            start,
        }
    }
    pub fn center_of_mass(&self) -> Transform {
        self.offset.inverse().multiply(self.graphics)
    }
    pub fn update(&mut self, center: Transform) {
        self.graphics = center.multiply(self.offset);
    }
}
pub fn quaternion_velocity([p, q]: [Vec3; 2], [a, b]: [Quat; 2], dt: f32) -> (Vec3, Vec3) {
    let linear = q.sub(p).scale(1. / dt);
    if a == b {
        return (linear, Vec3::ZERO);
    }
    let diff = Quat(std::array::from_fn(|i| a.0[i] - b.0[i]));
    let sum = Quat(std::array::from_fn(|i| a.0[i] + b.0[i]));
    let nearest = if diff.length2() < sum.length2() {
        b
    } else {
        Quat(b.0.map(|v| -v))
    };
    let [x, y, z, w] = nearest.multiply(a.inverse()).normalize().0;
    let axis = Vec3([x, y, z]);
    let axis = if axis.length2() < f32::EPSILON * f32::EPSILON {
        Vec3([1., 0., 0.])
    } else {
        axis.normalize()
    };
    let angle = 2. * mds_crtmath::acosf(w.clamp(-1., 1.));
    (linear, axis.scale(angle).scale(1. / dt))
}
