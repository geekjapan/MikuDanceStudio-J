//! Altered Rust translation of Bullet 2.75 btQuantizedBvh (de)serialization.
//! See core/mod.rs for the retained Bullet zlib notice.
//!
//! C++ のポインターと未初期化領域は参照せず、データだけを所有する Rust の木に戻す。

use super::{
    BvhLeaf, FloatNode, Grid, Node, Nodes, OptimizedBvh, Packed, QuantizedNode, Traversal,
};
use crate::{dbvt::Aabb, math::Vec3};

/// 旧版の単精度 ABI。btVector3 の 16 バイト整列とポインター幅でオフセットが変わる。
#[derive(Clone, Copy, Debug)]
pub enum BvhLayout {
    Generic32,
    Generic64,
    Aligned32,
    Aligned64,
}

struct Header {
    bytes: usize,
    vectors: usize,
    mode: usize,
    roots: usize,
    owner: [usize; 4],
}

impl BvhLayout {
    fn header(self) -> Header {
        match self {
            Self::Generic32 => Header {
                bytes: 172,
                vectors: 4,
                mode: 144,
                roots: 168,
                owner: [80, 100, 120, 140],
            },
            Self::Generic64 => Header {
                bytes: 248,
                vectors: 8,
                mode: 200,
                roots: 240,
                owner: [96, 128, 160, 192],
            },
            Self::Aligned32 => Header {
                bytes: 192,
                vectors: 16,
                mode: 156,
                roots: 180,
                owner: [92, 112, 132, 152],
            },
            Self::Aligned64 => Header {
                bytes: 256,
                vectors: 16,
                mode: 208,
                roots: 248,
                owner: [104, 136, 168, 200],
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Endian(bool);

impl Endian {
    fn put(self, buf: &mut [u8], i: usize, x: i32) {
        buf[i..i + 4].copy_from_slice(&if self.0 {
            x.to_be_bytes()
        } else {
            x.to_le_bytes()
        });
    }
    fn get(self, buf: &[u8], i: usize) -> i32 {
        let bytes = buf[i..i + 4].try_into().unwrap();
        if self.0 {
            i32::from_be_bytes(bytes)
        } else {
            i32::from_le_bytes(bytes)
        }
    }
    fn put_vec(self, buf: &mut [u8], i: usize, v: Vec3) {
        for (j, x) in v.0.into_iter().enumerate() {
            self.put(buf, i + 4 * j, x.to_bits() as i32);
        }
    }
    fn vec(self, buf: &[u8], i: usize) -> Vec3 {
        Vec3(std::array::from_fn(|j| {
            f32::from_bits(self.get(buf, i + 4 * j) as u32)
        }))
    }
    fn put_bounds(self, buf: &mut [u8], b: Packed) {
        for (target, v) in buf.chunks_exact_mut(2).zip(b.min.into_iter().chain(b.max)) {
            target.copy_from_slice(&if self.0 {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            });
        }
    }
    fn bounds(self, buf: &[u8]) -> Packed {
        let get = |i: usize| {
            let bytes = buf[2 * i..2 * i + 2].try_into().unwrap();
            if self.0 {
                u16::from_be_bytes(bytes)
            } else {
                u16::from_le_bytes(bytes)
            }
        };
        Packed {
            min: std::array::from_fn(get),
            max: std::array::from_fn(|i| get(i + 3)),
        }
    }
}

impl OptimizedBvh {
    /// 旧版のバッファ形式で出力する。big_endian は旧版のリトルエンディアン環境での swap 指定。
    pub fn serialize(&self, layout: BvhLayout, big_endian: bool) -> Vec<u8> {
        let h = layout.header();
        let e = Endian(big_endian);
        let (count, stride, roots) = match &self.nodes {
            Nodes::Plain(nodes) => (nodes.len(), 64, 0),
            Nodes::Quantized { nodes, roots, .. } => (nodes.len(), 16, roots.len()),
        };
        let mut buf = vec![0; h.bytes + count * stride + roots * 32];
        // 旧版ではコンストラクタで初期化されたバージョン番号だけは交換されない。
        buf[h.vectors + 48..h.vectors + 52].copy_from_slice(&275_i32.to_le_bytes());
        e.put(&mut buf, h.vectors + 52, count as i32);
        buf[h.vectors + 56] = u8::from(self.is_quantized());
        e.put(&mut buf, h.mode, self.traversal as i32);
        e.put(&mut buf, h.roots, roots as i32);
        let [plain_leaves, plain_nodes, packed_leaves, packed_nodes] = h.owner;
        buf[plain_leaves] = 1;
        buf[packed_leaves] = 1;
        buf[if self.is_quantized() {
            plain_nodes
        } else {
            packed_nodes
        }] = 1;
        match &self.nodes {
            Nodes::Plain(nodes) => {
                e.put_vec(&mut buf, h.vectors, Vec3([f32::MIN; 3]));
                e.put_vec(&mut buf, h.vectors + 16, Vec3([f32::MAX; 3]));
                for (node, out) in nodes.iter().zip(buf[h.bytes..].chunks_exact_mut(64)) {
                    e.put_vec(out, 0, node.leaf.bounds.min);
                    e.put_vec(out, 16, node.leaf.bounds.max);
                    if let Some((p, t)) = node.id() {
                        e.put(out, 32, -1);
                        e.put(out, 36, p);
                        e.put(out, 40, t);
                    } else {
                        e.put(out, 32, node.size as i32);
                    }
                }
            }
            Nodes::Quantized { grid, nodes, roots } => {
                e.put_vec(&mut buf, h.vectors, grid.bounds.min);
                e.put_vec(&mut buf, h.vectors + 16, grid.bounds.max);
                e.put_vec(&mut buf, h.vectors + 32, grid.scale);
                let (data, headers) = buf[h.bytes..].split_at_mut(16 * count);
                for (n, out) in nodes.iter().zip(data.chunks_exact_mut(16)) {
                    e.put_bounds(out, n.bounds);
                    e.put(out, 12, n.code);
                }
                for (&i, out) in roots.iter().zip(headers.chunks_exact_mut(32)) {
                    e.put_bounds(out, nodes[i].bounds);
                    e.put(out, 12, i as i32);
                    e.put(out, 16, nodes[i].size() as i32);
                }
            }
        }
        buf
    }

    /// 旧版の保存データを検証し、元のバッファに依存しない木として取り込む。
    pub fn deserialize(buf: &[u8], layout: BvhLayout, big_endian: bool) -> Option<Self> {
        let h = layout.header();
        let e = Endian(big_endian);
        let header = buf.get(..h.bytes)?;
        let count = usize::try_from(e.get(header, h.vectors + 52)).ok()?;
        let num_roots = usize::try_from(e.get(header, h.roots)).ok()?;
        let stride = match header[h.vectors + 56] {
            1 => 16,
            0 if num_roots == 0 => 64,
            _ => return None,
        };
        let traversal = match e.get(header, h.mode) {
            0 => Traversal::Stackless,
            1 => Traversal::CacheFriendly,
            2 => Traversal::Recursive,
            _ => return None,
        };
        let end = h.bytes.checked_add(count.checked_mul(stride)?)?;
        let data = buf.get(h.bytes..end)?.chunks_exact(stride);
        let headers = buf
            .get(end..end.checked_add(num_roots.checked_mul(32)?)?)?
            .chunks_exact(32);
        let nodes = if stride == 16 {
            let grid = Grid {
                bounds: Aabb {
                    min: e.vec(header, h.vectors),
                    max: e.vec(header, h.vectors + 16),
                },
                scale: e.vec(header, h.vectors + 32),
            };
            if !grid.scale.0.iter().all(|&x| x.is_finite() && x > 0.) {
                return None;
            }
            let mut nodes = Vec::with_capacity(count);
            for item in data {
                let code = e.get(item, 12);
                if code == -1 {
                    return None;
                }
                nodes.push(QuantizedNode {
                    bounds: e.bounds(item),
                    code,
                });
            }
            validate(&nodes)?;
            let mut roots = Vec::with_capacity(num_roots);
            for item in headers {
                let i = usize::try_from(e.get(item, 12)).ok()?;
                if nodes.get(i)?.size() != e.get(item, 16) as usize {
                    return None;
                }
                roots.push(i);
            }
            // ヘッダーの格納順は深さ優先とは限らない。重複や範囲外を拒む。
            let mut ordered = roots.clone();
            ordered.sort_unstable();
            let mut end = 0;
            for i in ordered {
                if i < end {
                    return None;
                }
                end = i + nodes[i].size();
            }
            Nodes::Quantized { nodes, grid, roots }
        } else {
            let mut nodes = Vec::with_capacity(count);
            for item in data {
                let size = match e.get(item, 32) {
                    -1 => 1,
                    n if n >= 3 => n as usize,
                    _ => return None,
                };
                let bounds = Aabb {
                    min: e.vec(item, 0),
                    max: e.vec(item, 16),
                };
                let leaf = BvhLeaf {
                    bounds,
                    part: e.get(item, 36),
                    index: e.get(item, 40),
                };
                nodes.push(FloatNode { leaf, size });
            }
            validate(&nodes)?;
            Nodes::Plain(nodes)
        };
        Some(Self { nodes, traversal })
    }
}

// 全内部ノードが過不足なく二つの部分木を含むことを確認する。
// 旧版の 1/3 分割に従う i32 個以下の木は深さ 64 未満に収まる。
fn validate(nodes: &[impl Node]) -> Option<()> {
    if nodes.is_empty() {
        return Some(());
    }
    let mut pending = vec![(0, nodes.len(), 0)];
    while let Some((start, end, depth)) = pending.pop() {
        let n = nodes.get(start)?;
        if start >= end || n.size() != end - start || depth >= 64 {
            return None;
        }
        if n.id().is_none() {
            let left = start + 1;
            let right = left.checked_add(nodes.get(left)?.size())?;
            if right >= end {
                return None;
            }
            pending.push((right, end, depth + 1));
            pending.push((left, right, depth + 1));
        }
    }
    Some(())
}
