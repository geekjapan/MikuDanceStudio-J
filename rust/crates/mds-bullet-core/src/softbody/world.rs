//! Altered Rust translation of btSoftRigidDynamicsWorld and soft-body DBVT updates.
//! See mod.rs for the Bullet notice.
use super::{ClusterJoint, ContactTarget, SoftBody, SparseSdf, VertexFacePair};
use crate::{
    body::RigidBody,
    dbvt::{Aabb, Dbvt, DbvtPolicy},
    math::Vec3,
    narrowphase::Collider,
    pair_cache::ProxyKey,
    shape::Shape,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigidMode {
    Off,
    Sdf,
    Cluster,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoftMode {
    Off,
    VertexFace,
    Cluster,
}
#[derive(Clone, Copy, Debug)]
pub struct CollisionFilter {
    pub group: u16,
    pub mask: u16,
}
impl Default for CollisionFilter {
    fn default() -> Self {
        Self {
            group: 1,
            mask: u16::MAX,
        }
    }
}
impl CollisionFilter {
    fn accepts(self, other: Self) -> bool {
        self.group & other.mask != 0 && other.group & self.mask != 0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RigidProxy {
    pub body: usize,
    pub shape_id: u64,
    pub shape: Shape,
    pub filter: CollisionFilter,
}

fn key(i: usize) -> ProxyKey {
    ProxyKey(u32::try_from(i).expect("too many soft body features"))
}
fn expand(a: Aabb, margin: f32) -> Aabb {
    let d = Vec3([margin; 3]);
    Aabb {
        min: a.min.sub(d),
        max: a.max.add(d),
    }
}
fn bounds(body: &SoftBody, indices: &[usize]) -> Aabb {
    indices
        .iter()
        .map(|&i| {
            let x = body.nodes[i].position;
            Aabb { min: x, max: x }
        })
        .reduce(Aabb::merge)
        .unwrap()
}

struct Trees {
    nodes: Dbvt,
    faces: Dbvt,
    clusters: Dbvt,
}
impl Trees {
    fn new(body: &SoftBody, policy: DbvtPolicy) -> Self {
        let mut nodes = Dbvt::new(policy);
        let mut faces = Dbvt::new(policy);
        let mut clusters = Dbvt::new(policy);
        for (i, n) in body.nodes.iter().enumerate() {
            nodes.insert(
                key(i),
                expand(
                    Aabb {
                        min: n.position,
                        max: n.position,
                    },
                    body.config.margin,
                ),
            );
        }
        if body.config.soft_mode == SoftMode::VertexFace {
            for (i, f) in body.faces.iter().enumerate() {
                faces.insert(key(i), bounds(body, &f.nodes));
            }
        }
        for (i, c) in body.clusters.iter().enumerate() {
            if c.collide {
                clusters.insert(key(i), bounds(body, c.indices()));
            }
        }
        Self {
            nodes,
            faces,
            clusters,
        }
    }
    fn update(&mut self, b: &SoftBody) {
        let margin = b.config.margin;
        let velocity_scale = b.dt * 3.;
        for (i, n) in b.nodes.iter().enumerate() {
            let mut volume = expand(
                Aabb {
                    min: n.position,
                    max: n.position,
                },
                margin,
            );
            self.nodes.update_predicted(
                key(i),
                &mut volume,
                Some(n.velocity.scale(velocity_scale)),
                Some(margin * 0.25),
            );
        }
        if b.config.soft_mode == SoftMode::VertexFace {
            for (i, f) in b.faces.iter().enumerate() {
                let [a, c, d] = f.nodes.map(|n| b.nodes[n].velocity);
                let velocity = a.add(c).add(d).scale(1. / 3.);
                let mut volume = expand(bounds(b, &f.nodes), margin);
                self.faces.update_predicted(
                    key(i),
                    &mut volume,
                    Some(velocity.scale(velocity_scale)),
                    Some(margin * 0.25),
                );
            }
        }
        for (i, c) in b.clusters.iter().enumerate() {
            if c.collide {
                let mut volume = bounds(b, c.indices());
                self.clusters.update_predicted(
                    key(i),
                    &mut volume,
                    Some(c.linear_velocity.scale(b.dt).scale(3.)),
                    Some(margin),
                );
            }
        }
        self.nodes.optimize_incremental(1);
        self.faces.optimize_incremental(1);
        self.clusters.optimize_incremental(1);
    }
    fn vertex_faces(&self, other: &Self, i: usize, j: usize, out: &mut Vec<VertexFacePair>) {
        self.nodes.collide_tree(&other.faces, |a, b| {
            out.push(VertexFacePair {
                vertex_body: i,
                vertex: a.0 as usize,
                face_body: j,
                face: b.0 as usize,
            })
        });
    }
}

/// Soft-body phase of a dynamics world. Rigid transforms and velocities come
/// from the caller's rigid step. Stable shape ids identify cached SDF cells.
pub struct SoftWorld {
    policy: DbvtPolicy,
    bodies: Vec<SoftBody>,
    filters: Vec<CollisionFilter>,
    trees: Vec<Option<Trees>>,
    deferred: Vec<ClusterJoint>,
    pub sdf: SparseSdf,
}
impl SoftWorld {
    pub fn new(policy: DbvtPolicy) -> Self {
        Self {
            policy,
            bodies: Vec::new(),
            filters: Vec::new(),
            trees: Vec::new(),
            deferred: Vec::new(),
            sdf: SparseSdf::default(),
        }
    }
    pub fn bodies(&self) -> &[SoftBody] {
        &self.bodies
    }
    pub fn add(&mut self, b: SoftBody, filter: CollisionFilter) -> usize {
        let i = self.bodies.len();
        self.trees.push(Some(Trees::new(&b, self.policy)));
        self.filters.push(filter);
        self.bodies.push(b);
        i
    }
    /// Rebuild spatial indices after external topology or configuration changes.
    pub fn edit(&mut self, index: usize) -> &mut SoftBody {
        self.trees[index] = None;
        self.deferred.clear();
        &mut self.bodies[index]
    }
    /// The last body moves into the vacated index. Rebind external joints after removal.
    pub fn remove(&mut self, index: usize) -> SoftBody {
        self.deferred.clear();
        self.filters.swap_remove(index);
        self.trees.swap_remove(index);
        self.bodies.swap_remove(index)
    }
    pub fn predict(&mut self, dt: f32, gravity: Vec3) {
        for (body, trees) in self.bodies.iter_mut().zip(&mut self.trees) {
            let trees = trees.get_or_insert_with(|| Trees::new(body, self.policy));
            body.predict_motion(dt, gravity);
            trees.update(body);
        }
    }
    fn trees(&self, index: usize) -> &Trees {
        self.trees[index].as_ref().expect("predict after editing")
    }
    fn soft_pairs(
        &self,
        i: usize,
        j: usize,
        pairs: &mut Vec<VertexFacePair>,
        contacts: &mut Vec<ClusterJoint>,
    ) {
        let (a, b) = (&self.bodies[i], &self.bodies[j]);
        if a.config.soft_mode != b.config.soft_mode || !self.filters[i].accepts(self.filters[j]) {
            return;
        }
        let (ta, tb) = (self.trees(i), self.trees(j));
        match a.config.soft_mode {
            SoftMode::VertexFace if i != j => {
                ta.vertex_faces(tb, i, j, pairs);
                tb.vertex_faces(ta, j, i, pairs);
            }
            SoftMode::Cluster if i != j || a.config.self_collision => {
                ta.clusters.collide_tree(&tb.clusters, |x, y| {
                    if let Some(joint) = ClusterJoint::contact(
                        &self.bodies,
                        &[],
                        (i, x.0 as usize),
                        ContactTarget::Cluster(j, y.0 as usize),
                    ) {
                        contacts.push(joint);
                    }
                });
            }
            _ => {}
        }
    }
    fn rigid_pairs(
        &mut self,
        i: usize,
        rigids: &[RigidBody],
        proxy: RigidProxy,
        contacts: &mut Vec<ClusterJoint>,
    ) {
        if !self.filters[i].accepts(proxy.filter) || self.bodies[i].collision_disabled(proxy.body) {
            return;
        }
        let body = &self.bodies[i];
        let state = rigids[proxy.body].snapshot();
        let (min, max) = proxy.shape.aabb(state.interpolation_world);
        let volume = Aabb { min, max };
        match body.config.rigid_mode {
            RigidMode::Off => {}
            RigidMode::Sdf => {
                let mut nodes = Vec::new();
                self.trees(i)
                    .nodes
                    .collide_volume(expand(volume, body.config.margin), |n| {
                        nodes.push(n.0 as usize)
                    });
                self.bodies[i].collide_rigid(
                    proxy.body,
                    rigids,
                    proxy.shape_id,
                    proxy.shape,
                    &mut self.sdf,
                    nodes,
                );
            }
            RigidMode::Cluster => {
                if matches!(proxy.shape, Shape::StaticPlane { .. }) {
                    return;
                }
                let target = ContactTarget::Rigid(proxy.body, Collider::Primitive(proxy.shape));
                self.trees(i).clusters.collide_volume(
                    expand(volume, body.config.margin + proxy.shape.margin()),
                    |c| {
                        if let Some(j) =
                            ClusterJoint::contact(&self.bodies, rigids, (i, c.0 as usize), target)
                        {
                            contacts.push(j);
                        }
                    },
                );
            }
        }
    }
    /// Solve after prediction. Returns the number of temporary cluster joints.
    pub fn solve(
        &mut self,
        rigids: &mut [RigidBody],
        proxies: &[RigidProxy],
        joints: &[ClusterJoint],
    ) -> usize {
        let mut pairs = Vec::new();
        let mut active = joints.to_vec();
        active.append(&mut self.deferred);
        for i in 0..self.bodies.len() {
            for &proxy in proxies {
                self.rigid_pairs(i, rigids, proxy, &mut active);
            }
            for j in i + 1..self.bodies.len() {
                self.soft_pairs(i, j, &mut pairs, &mut active);
            }
        }
        ClusterJoint::solve(&active, &mut self.bodies, rigids);
        SoftBody::solve_all(&mut self.bodies, rigids, pairs);
        let mut deferred = Vec::new();
        for i in 0..self.bodies.len() {
            if self.bodies[i].config.self_collision {
                self.soft_pairs(i, i, &mut Vec::new(), &mut deferred);
            }
            self.bodies[i].update_normals();
        }
        self.deferred = deferred;
        active.len() - joints.len()
    }
}

impl SoftWorld {
    pub fn draw(
        &self,
        out: &mut impl crate::diagnostics::DebugDraw,
        rigids: &[RigidBody],
        joints: &[ClusterJoint],
        flags: u32,
    ) {
        for (index, b) in self.bodies.iter().enumerate() {
            b.draw(out, rigids, flags);
            if flags
                & (super::DrawFlags::NODE_TREE
                    | super::DrawFlags::FACE_TREE
                    | super::DrawFlags::CLUSTER_TREE)
                != 0
            {
                self.draw_trees(index, out, flags, 0, usize::MAX);
            }
        }
        if flags & super::DrawFlags::JOINTS != 0 {
            for j in joints {
                j.draw(out, &self.bodies, rigids);
            }
        }
    }
}

impl SoftWorld {
    pub fn draw_trees(
        &self,
        index: usize,
        out: &mut impl crate::diagnostics::DebugDraw,
        flags: u32,
        min_depth: usize,
        max_depth: usize,
    ) {
        use super::DrawFlags;
        let trees = self.trees(index);
        for (mask, tree, branch, leaf) in [
            (
                DrawFlags::NODE_TREE,
                &trees.nodes,
                Vec3([1., 0., 1.]),
                Vec3([1.; 3]),
            ),
            (
                DrawFlags::FACE_TREE,
                &trees.faces,
                Vec3([0., 1., 0.]),
                Vec3([1., 0., 0.]),
            ),
            (
                DrawFlags::CLUSTER_TREE,
                &trees.clusters,
                Vec3([0., 1., 1.]),
                Vec3([1., 0., 0.]),
            ),
        ] {
            if flags & mask == 0 {
                continue;
            }
            tree.visit_bounds(min_depth, max_depth, |aabb, is_leaf| {
                let center = aabb.min.add(aabb.max).scale(0.5);
                let extent = aabb.max.sub(aabb.min).scale(0.5);
                let min = center.sub(extent);
                let max = center.add(extent);
                let points = [0usize, 1, 3, 2, 4, 5, 7, 6].map(|bits| {
                    Vec3(std::array::from_fn(|i| {
                        if bits & (1 << i) == 0 {
                            min.0[i]
                        } else {
                            max.0[i]
                        }
                    }))
                });
                let color = if is_leaf { leaf } else { branch };
                for base in [0, 4] {
                    for i in 0..4 {
                        out.line(points[base + i], points[base + (i + 1) % 4], color);
                    }
                }
                for i in 0..4 {
                    out.line(points[i], points[i + 4], color);
                }
            });
        }
    }
}
