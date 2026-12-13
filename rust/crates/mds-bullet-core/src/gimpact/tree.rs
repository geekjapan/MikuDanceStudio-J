//! Altered Rust translation of gim_box_set, gim_box_collision and gim_contact.
//! Copyright (c) 2006 Francisco Leon Najera. See gimpact.rs for the zlib notice.

use super::{
    center, containers::heap_sort, expand, extent, hard, merge_ordered, BoxSet, Contact, Face,
    ImpactMesh, Node, Patch, Plane, Relative,
};
use crate::{
    dbvt::Aabb,
    math::{Transform, Vec3},
    mesh::Triangle,
};

/// gim_contact_array と btContactArray はキーの比較、同値の順序、法線の丸めが異なる。
pub fn merge_contacts(contacts: &[Contact], average: bool) -> Vec<Contact> {
    let mut tokens: Vec<_> = contacts
        .iter()
        .enumerate()
        .map(|(i, c)| (c.key(), i))
        .collect();
    heap_sort(&mut tokens);
    merge_ordered(tokens.into_iter().map(|(_, i)| contacts[i]), average, |n| {
        n.scale(hard::inverse_sqrt(n.length2()))
    })
}

/// 旧版は複数点の場合、平均を計算するが出力配列に追加しない。
pub fn merge_contacts_unique(contacts: &[Contact]) -> Option<Contact> {
    match contacts {
        [only] => Some(*only),
        _ => None,
    }
}

impl Patch {
    pub fn contacts(&self, features: [usize; 2]) -> impl Iterator<Item = Contact> + '_ {
        self.points.iter().map(move |&point| Contact {
            point,
            normal: self.normal,
            depth: self.depth,
            features,
        })
    }
}

pub fn projection_interval(b: Aabb, direction: Vec3) -> [f32; 2] {
    let c = center(b).dot(direction);
    let r = extent(b).dot(Vec3(direction.0.map(f32::abs)));
    [c - r, c + r]
}

impl Plane {
    pub fn classify(&self, b: Aabb) -> hard::Side {
        let [lo, hi] = projection_interval(b, self.normal);
        if self.constant > hi + 1e-6 {
            hard::Side::Back
        } else if self.constant + 1e-6 >= lo {
            hard::Side::Crossing
        } else {
            hard::Side::Front
        }
    }
}

/// 交差しない軸は min > max の区間として返す。
pub fn intersection(a: Aabb, b: Aabb) -> Aabb {
    Aabb {
        min: Vec3(std::array::from_fn(|i| a.min.0[i].max(b.min.0[i]))),
        max: Vec3(std::array::from_fn(|i| a.max.0[i].min(b.max.0[i]))),
    }
}

pub fn transform_bounds(b: Aabb, t: Transform) -> Aabb {
    let c = t.apply(center(b));
    let e = extent(b);
    let world = Vec3(t.basis.0.map(|row| Vec3(row.map(f32::abs)).dot(e)));
    Aabb {
        min: c.sub(world),
        max: c.add(world),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeData {
    Leaf(usize),
    Branch { children: [usize; 2], escape: usize },
}

impl BoxSet {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
    /// escape は現在の添字から部分木の直後までの相対距離。
    pub fn node(&self, i: usize) -> Option<(Aabb, NodeData)> {
        let n = self.nodes.get(i)?;
        let data = if n.size == 1 {
            NodeData::Leaf(n.index)
        } else {
            NodeData::Branch {
                children: self.children(i),
                escape: n.size,
            }
        };
        Some((n.bounds, data))
    }
    fn children(&self, i: usize) -> [usize; 2] {
        [i + 1, i + 1 + self.nodes[i + 1].size]
    }

    /// GIM_BOX_TREE の分割点の丸めで非量子化ツリーを構築する。
    pub fn build_gim(boxes: &[Aabb]) -> Self {
        Self::build_tree::<true>(boxes, false)
    }
    pub fn query_transformed(&self, b: Aabb, t: Transform, visit: impl FnMut(usize)) {
        self.query(transform_bounds(b, t), visit)
    }
}

/// 平面と九つの外積軸を調べる。箱の三軸は直前の箱同士の判定で検査済み。
impl Face {
    pub fn overlaps_box_axes(&self, b: Aabb) -> bool {
        if !self.hard_plane().intersects(b) {
            return false;
        }
        let c = center(b);
        let e = extent(b).0;
        let v = self.points.map(|p| p.sub(c));
        for i in 0..3 {
            let edge = v[(i + 1) % 3].sub(v[i]).0;
            for j in 0..3 {
                let (m, n) = ((j + 1) % 3, (j + 2) % 3);
                let project = |p: Vec3| p.0[m] * (-edge[n]) + p.0[n] * edge[m];
                let (a, d) = (project(v[i]), project(v[(i + 2) % 3]));
                let (lo, hi) = if a > d { hard::swapped(a, d) } else { (a, d) };
                let radius = e[m] * edge[n].abs() + e[n] * edge[m].abs();
                if lo > radius || -radius > hi {
                    return false;
                }
            }
        }
        true
    }
}

impl ImpactMesh {
    pub fn new_gim(triangles: Vec<Triangle>, margin: f32) -> Self {
        let bounds: Vec<_> = triangles
            .iter()
            .map(|t| expand(t.bounds(), margin))
            .collect();
        Self {
            triangles,
            margin,
            boxes: BoxSet::build_gim(&bounds),
        }
    }
    /// GIM_TREE_TREE_COLLIDER と両面の詳細判定を順に適用する。特徴量は各ツリー内の添字。
    pub fn hard_contacts(
        &self,
        t: Transform,
        b: &Self,
        u: Transform,
        mut visit: impl FnMut(Contact),
    ) {
        Tree::mesh(self).pairs(t, Tree::mesh(b), u, |i, j| {
            let Some(left) = Face::transformed(self.triangles[i], t, self.margin) else {
                return;
            };
            let Some(right) = Face::transformed(b.triangles[j], u, b.margin) else {
                return;
            };
            if let Some(patch) = left.collide_triangle(&right) {
                patch.contacts([i, j]).for_each(&mut visit);
            }
        })
    }
}

/// 三角形による追加検査を行う側には mesh を、箱のみの側には boxes を指定する。
#[derive(Clone, Copy)]
pub struct Tree<'a> {
    boxes: &'a BoxSet,
    mesh: Option<&'a ImpactMesh>,
}

struct CachedNode {
    id: usize,
    node: Node,
    face: Option<Face>,
}
impl CachedNode {
    fn root(tree: Tree<'_>) -> Option<Self> {
        Some(Self {
            id: 0,
            node: *tree.boxes.nodes.first()?,
            face: None,
        })
    }
    fn load(&mut self, tree: Tree<'_>, i: usize) {
        if self.id != i {
            self.id = i;
            self.node = tree.boxes.nodes[i];
            self.face = None;
        }
    }
    fn against(&mut self, mesh: &ImpactMesh, t: Transform, other: &mut Self) -> bool {
        if self.face.is_none() {
            self.face = Face::transformed(mesh.triangles[self.node.index], t, mesh.margin);
        }
        let Some(face) = self.face else {
            return false;
        };
        // 同じノードが続くとき、旧版の余白の加減算に伴う丸めを保持する。
        let expanded = expand(other.node.bounds, mesh.margin);
        let hit = face.overlaps_box_axes(expanded);
        other.node.bounds = expand(expanded, -mesh.margin);
        hit
    }
}

impl<'a> Tree<'a> {
    pub fn boxes(boxes: &'a BoxSet) -> Self {
        Self { boxes, mesh: None }
    }
    pub fn mesh(mesh: &'a ImpactMesh) -> Self {
        Self {
            boxes: &mesh.boxes,
            mesh: Some(mesh),
        }
    }
    pub fn pairs(
        self,
        t: Transform,
        b: Tree<'_>,
        u: Transform,
        mut visit: impl FnMut(usize, usize),
    ) {
        let (Some(mut left), Some(mut right)) = (CachedNode::root(self), CachedNode::root(b))
        else {
            return;
        };
        let relative = Relative::new(t, u);
        let reverse = u.inverse().multiply(t);
        let mut stack = vec![(0, 0)];
        while let Some((i, j)) = stack.pop() {
            left.load(self, i);
            right.load(b, j);
            if !relative.overlaps(left.node.bounds, right.node.bounds, true) {
                continue;
            }
            let a_leaf = left.node.size == 1;
            let b_leaf = right.node.size == 1;
            // 両方が三角形なら左の三角形と右の箱だけを検査する。
            if let Some(mesh) = self.mesh.filter(|_| a_leaf) {
                if !left.against(mesh, reverse, &mut right) {
                    continue;
                }
            } else if let Some(mesh) = b.mesh.filter(|_| b_leaf) {
                if !right.against(mesh, relative.t, &mut left) {
                    continue;
                }
            }
            match (a_leaf, b_leaf) {
                (true, true) => visit(left.node.index, right.node.index),
                (true, false) => stack.extend(b.boxes.children(j).map(|k| (i, k))),
                (false, true) => stack.extend(self.boxes.children(i).map(|k| (k, j))),
                (false, false) => {
                    for child in self.boxes.children(i) {
                        stack.extend(b.boxes.children(j).map(|k| (child, k)));
                    }
                }
            }
        }
    }
}
