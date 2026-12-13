//! Altered Rust translation of Bullet 2.75 btOptimizedBvh and btQuantizedBvh.
//! See core/mod.rs for the retained Bullet zlib notice.

use crate::dbvt::{Aabb, DbvtPolicy};
use crate::math::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhLeaf {
    pub bounds: Aabb,
    pub part: i32,
    pub index: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Traversal {
    #[default]
    Stackless,
    CacheFriendly,
    Recursive,
}

#[derive(Clone, Copy, Debug)]
struct Grid {
    bounds: Aabb,
    scale: Vec3,
}

#[derive(Clone, Copy, Debug)]
struct Packed {
    min: [u16; 3],
    max: [u16; 3],
}

impl Packed {
    fn overlaps(self, rhs: Self) -> bool {
        (0..3).all(|i| self.min[i] <= rhs.max[i] && self.max[i] >= rhs.min[i])
    }
    fn merge(self, rhs: Self) -> Self {
        Self {
            min: std::array::from_fn(|i| self.min[i].min(rhs.min[i])),
            max: std::array::from_fn(|i| self.max[i].max(rhs.max[i])),
        }
    }
}

impl Grid {
    fn new(bounds: Aabb, margin: f32) -> Self {
        let margin = Vec3([margin; 3]);
        let min = bounds.min.sub(margin);
        let max = bounds.max.add(margin);
        let size = max.sub(min);
        Self {
            bounds: Aabb { min, max },
            scale: Vec3(size.0.map(|x| 65533.0 / x)),
        }
    }

    fn pack(self, bounds: Aabb) -> Packed {
        let coord = |x: f32, i: usize| {
            let lo = self.bounds.min.0[i];
            (x.max(lo).min(self.bounds.max.0[i]) - lo) * self.scale.0[i]
        };
        Packed {
            min: std::array::from_fn(|i| coord(bounds.min.0[i], i) as u16 & !1),
            max: std::array::from_fn(|i| (coord(bounds.max.0[i], i) + 1.0) as u16 | 1),
        }
    }

    fn unpack(self, bounds: Packed) -> Aabb {
        let point = |q: [u16; 3]| {
            Vec3(std::array::from_fn(|i| q[i] as f32 / self.scale.0[i])).add(self.bounds.min)
        };
        Aabb {
            min: point(bounds.min),
            max: point(bounds.max),
        }
    }
}

// 旧版と同じく量子化ノードは 16 バイト。負数は部分木全体のスキップ数を表す。
#[derive(Clone, Copy, Debug)]
struct QuantizedNode {
    bounds: Packed,
    code: i32,
}

#[derive(Clone, Copy, Debug)]
struct FloatNode {
    leaf: BvhLeaf,
    size: usize,
}

const SUBTREE_LIMIT: usize = 2048 / 16;
const INDEX_BITS: u32 = 21;

trait Node: Copy {
    fn size(self) -> usize;
    fn id(self) -> Option<(i32, i32)>;
}

impl Node for QuantizedNode {
    fn size(self) -> usize {
        if self.code < 0 {
            self.code.unsigned_abs() as usize
        } else {
            1
        }
    }
    fn id(self) -> Option<(i32, i32)> {
        (self.code >= 0).then_some((self.code >> INDEX_BITS, self.code & ((1 << INDEX_BITS) - 1)))
    }
}
impl Node for FloatNode {
    fn size(self) -> usize {
        self.size
    }
    fn id(self) -> Option<(i32, i32)> {
        (self.size == 1).then_some((self.leaf.part, self.leaf.index))
    }
}

#[derive(Clone, Debug)]
enum Nodes {
    Plain(Vec<FloatNode>),
    Quantized {
        grid: Grid,
        nodes: Vec<QuantizedNode>,
        roots: Vec<usize>,
    },
}

#[derive(Clone, Debug)]
pub struct OptimizedBvh {
    nodes: Nodes,
    traversal: Traversal,
}

#[derive(Clone, Copy)]
struct Entry {
    leaf: BvhLeaf,
    packed: Option<Packed>,
}

impl Entry {
    fn center(self) -> Vec3 {
        self.leaf.bounds.max.add(self.leaf.bounds.min).scale(0.5)
    }
}

// 分散最大の軸を選び、平均値より大きい中心を先頭へ寄せる。
// 片寄りが大きい場合も入れ替えた順序を維持して中央で分割する。
pub(crate) fn split<T>(entries: &mut [T], center: impl Fn(&T) -> Vec3) -> usize {
    split_by::<false, _>(entries, center)
}

pub(crate) fn split_by<const GIM: bool, T>(
    entries: &mut [T],
    center: impl Fn(&T) -> Vec3,
) -> usize {
    let n = entries.len();
    let sum = entries.iter().fold(Vec3::ZERO, |sum, e| sum.add(center(e)));
    let mean = sum.scale(1.0 / n as f32);
    let variance = entries
        .iter()
        .fold(Vec3::ZERO, |sum, e| {
            sum.add(Vec3(center(e).sub(mean).0.map(|x| x * x)))
        })
        .scale(1.0 / (n as f32 - 1.0));
    let axis = (1..3).fold(0, |a, b| if variance.0[a] < variance.0[b] { b } else { a });
    // gim_box_set.cpp の分割点だけは逆数の乗算ではなく除算を使う。
    let pivot = if GIM {
        sum.0[axis] / n as f32
    } else {
        mean.0[axis]
    };
    let mut mid = 0;
    for i in 0..n {
        if center(&entries[i]).0[axis] > pivot {
            entries.swap(i, mid);
            mid += 1;
        }
    }
    if mid <= n / 3 || mid >= n - 1 - n / 3 {
        n / 2
    } else {
        mid
    }
}

impl Nodes {
    fn build(&mut self, entries: &mut [Entry]) -> usize {
        let n = entries.len();
        let size = 2 * n - 1;
        let leaf = entries[0].leaf;
        let index = match self {
            Self::Plain(nodes) => {
                let bounds = entries[1..]
                    .iter()
                    .fold(leaf.bounds, |a, e| a.merge(e.leaf.bounds));
                nodes.push(FloatNode {
                    leaf: BvhLeaf { bounds, ..leaf },
                    size,
                });
                nodes.len() - 1
            }
            Self::Quantized { grid, nodes, .. } => {
                let (bounds, code) = if n == 1 {
                    assert!(
                        (0..1024).contains(&leaf.part)
                            && (0..1 << INDEX_BITS).contains(&leaf.index)
                    );
                    (
                        entries[0].packed.unwrap(),
                        (leaf.part << INDEX_BITS) | leaf.index,
                    )
                } else {
                    // 内部ノードは展開した葉の境界を再量子化して統合する。
                    let bounds = entries[1..]
                        .iter()
                        .fold(leaf.bounds, |a, e| a.merge(e.leaf.bounds));
                    (grid.pack(bounds), -(size as i32))
                };
                nodes.push(QuantizedNode { bounds, code });
                nodes.len() - 1
            }
        };
        if n > 1 {
            let mid = split(entries, |e| e.center());
            let (left, right) = entries.split_at_mut(mid);
            let children = [self.build(left), self.build(right)];
            if size > SUBTREE_LIMIT {
                if let Self::Quantized { nodes, roots, .. } = self {
                    roots.extend(
                        children
                            .into_iter()
                            .filter(|&i| nodes[i].size() <= SUBTREE_LIMIT),
                    );
                }
            }
        }
        index
    }
}

fn walk<N: Node>(nodes: &[N], test: impl Fn(N) -> bool, process: &mut impl FnMut(i32, i32)) {
    let mut i = 0;
    while i < nodes.len() {
        let node = nodes[i];
        if test(node) {
            if let Some((p, t)) = node.id() {
                process(p, t);
            }
            i += 1;
        } else {
            i += node.size();
        }
    }
}

fn recursive(nodes: &[QuantizedNode], query: Packed, process: &mut impl FnMut(i32, i32)) {
    let Some(&node) = nodes.first() else { return };
    if !node.bounds.overlaps(query) {
        return;
    }
    if let Some((p, t)) = node.id() {
        process(p, t);
    } else {
        let (left, right) = nodes[1..].split_at(nodes[1].size());
        recursive(left, query, process);
        recursive(right, query, process);
    }
}

impl OptimizedBvh {
    /// 三角形の境界を登録順に受け取る。量子化する場合、部品番号は 10 ビット、
    /// 三角形番号は 21 ビットに収まり、bounds は全三角形を含む必要がある。
    pub fn build(leaves: &[BvhLeaf], quantized: bool, bounds: Aabb) -> Self {
        Self::build_inner(leaves, quantized.then(|| Grid::new(bounds, 1.)), true)
    }

    /// btQuantizedBvh::buildInternal 相当。三角形向けの薄い軸の拡張を省く。
    pub fn build_internal(leaves: &[BvhLeaf], bounds: Aabb, margin: f32) -> Self {
        Self::build_inner(leaves, Some(Grid::new(bounds, margin)), false)
    }

    fn build_inner(leaves: &[BvhLeaf], grid: Option<Grid>, triangles: bool) -> Self {
        let count = leaves.len().saturating_mul(2).saturating_sub(1);
        assert!(i32::try_from(count).is_ok());
        let mut nodes = match grid {
            Some(grid) => Nodes::Quantized {
                grid,
                nodes: Vec::with_capacity(count),
                roots: Vec::new(),
            },
            None => Nodes::Plain(Vec::with_capacity(count)),
        };
        let mut entries: Vec<_> = leaves
            .iter()
            .map(|&leaf| {
                let mut leaf = leaf;
                let packed = grid.map(|grid| {
                    let Aabb { min, max } = &mut leaf.bounds;
                    if triangles {
                        for i in 0..3 {
                            if max.0[i] - min.0[i] < 0.002 {
                                min.0[i] -= 0.001;
                                max.0[i] += 0.001;
                            }
                        }
                    }
                    let packed = grid.pack(leaf.bounds);
                    leaf.bounds = grid.unpack(packed);
                    packed
                });
                Entry { leaf, packed }
            })
            .collect();
        if count != 0 {
            nodes.build(&mut entries);
            if let Nodes::Quantized { roots, .. } = &mut nodes {
                if roots.is_empty() {
                    roots.push(0);
                }
            }
        }
        Self {
            nodes,
            traversal: Traversal::default(),
        }
    }

    pub fn is_quantized(&self) -> bool {
        matches!(self.nodes, Nodes::Quantized { .. })
    }
    pub fn set_traversal(&mut self, mode: Traversal) {
        self.traversal = mode;
    }

    pub fn aabb_test(&self, bounds: Aabb, mut process: impl FnMut(i32, i32)) {
        match &self.nodes {
            Nodes::Plain(nodes) => walk(
                nodes,
                |n| DbvtPolicy::GenericReference.intersects(n.leaf.bounds, bounds),
                &mut process,
            ),
            Nodes::Quantized { nodes, grid, roots } => {
                let query = grid.pack(bounds);
                let test = |n: QuantizedNode| n.bounds.overlaps(query);
                match self.traversal {
                    Traversal::Stackless => walk(nodes, test, &mut process),
                    Traversal::Recursive => recursive(nodes, query, &mut process),
                    Traversal::CacheFriendly => {
                        for &i in roots {
                            walk(&nodes[i..i + nodes[i].size()], test, &mut process);
                        }
                    }
                }
            }
        }
    }

    pub fn ray_test(&self, from: Vec3, to: Vec3, process: impl FnMut(i32, i32)) {
        self.box_cast(
            from,
            to,
            Aabb {
                min: Vec3::ZERO,
                max: Vec3::ZERO,
            },
            process,
        );
    }

    pub fn box_cast(&self, from: Vec3, to: Vec3, extents: Aabb, mut process: impl FnMut(i32, i32)) {
        let delta = to.sub(from);
        if delta.length2() == 0. {
            return;
        }
        let direction = delta.normalize();
        let length = direction.dot(delta);
        let inverse = Vec3(direction.0.map(|x| if x == 0. { 1e18 } else { 1. / x }));
        let signs = inverse.0.map(|x| usize::from(x < 0.));
        let line = Aabb {
            min: from,
            max: from,
        }
        .merge(Aabb { min: to, max: to });
        let bounds = Aabb {
            min: line.min.add(extents.min),
            max: line.max.add(extents.max),
        };
        let test = |a: Aabb| a.ray_intersects(from, inverse, signs, length, extents);
        match &self.nodes {
            Nodes::Plain(nodes) => walk(
                nodes,
                |n| {
                    DbvtPolicy::GenericReference.intersects(n.leaf.bounds, bounds)
                        && test(n.leaf.bounds)
                },
                &mut process,
            ),
            Nodes::Quantized { nodes, grid, .. } => {
                let query = grid.pack(bounds);
                walk(
                    nodes,
                    |n| n.bounds.overlaps(query) && test(grid.unpack(n.bounds)),
                    &mut process,
                );
            }
        }
    }

    /// 三角形の順序を保って全体の量子化範囲を更新する。非量子化木は旧版と同じく変更しない。
    pub fn refit(&mut self, bounds: Aabb, mut get: impl FnMut(i32, i32) -> Aabb) {
        if let Nodes::Quantized { grid, nodes, .. } = &mut self.nodes {
            *grid = Grid::new(bounds, 1.);
            update(*grid, nodes, &mut get);
        }
    }

    /// 更新前後を含む領域と重なる部分木のみ再計算する。全体の量子化範囲は固定。
    pub fn refit_partial(&mut self, bounds: Aabb, mut get: impl FnMut(i32, i32) -> Aabb) {
        if let Nodes::Quantized { grid, nodes, roots } = &mut self.nodes {
            let query = grid.pack(bounds);
            for &i in roots.iter() {
                if nodes[i].bounds.overlaps(query) {
                    let end = i + nodes[i].size();
                    update(*grid, &mut nodes[i..end], &mut get);
                }
            }
        }
    }
}

fn update(grid: Grid, nodes: &mut [QuantizedNode], get: &mut impl FnMut(i32, i32) -> Aabb) {
    for i in (0..nodes.len()).rev() {
        nodes[i].bounds = if let Some((part, index)) = nodes[i].id() {
            grid.pack(get(part, index))
        } else {
            let left = nodes[i + 1];
            left.bounds.merge(nodes[i + 1 + left.size()].bounds)
        };
    }
}

mod binary;
pub use binary::BvhLayout;
