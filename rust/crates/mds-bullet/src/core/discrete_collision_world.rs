//! Altered translation of Bullet 2.75's default-DBVT collision-world ownership.
//! Solver stepping and the public FFI remain external. See mod.rs for the zlib notice.

use std::collections::BTreeMap;

use super::activation::ActivationState;
use super::body::RigidBody;
use super::dbvt::{Aabb, DbvtPolicy};
use super::dbvt_broadphase::DbvtBroadphase;
use super::discrete_dynamics_world::DynamicsCollision;
use super::dispatcher::{CollisionDispatcher, DispatcherManifold};
use super::islands::IslandObject;
use super::math::{Transform, Vec3};
use super::pair_cache::ProxyKey;
use super::solver::Joint;
use super::world_objects::{BodyDesc, BodyHandle, JointDesc, Pose, WorldObjects};
use super::InvalidArgument;

pub(crate) type DynamicsParts<'a, P, C = Joint> = (
    &'a mut [RigidBody],
    &'a mut [IslandObject],
    &'a mut [C],
    P,
    &'a mut [DispatcherManifold],
);

pub struct DiscreteCollisionWorld {
    pub(crate) objects: WorldObjects,
    pub(crate) broadphase: DbvtBroadphase,
    pub(crate) proxy_by_body: Vec<ProxyKey>,
    pub(crate) dispatcher: CollisionDispatcher,
    force_update_all_aabbs: bool,
}

impl DiscreteCollisionWorld {
    pub fn public(policy: DbvtPolicy) -> Self {
        Self {
            objects: WorldObjects::public(),
            broadphase: DbvtBroadphase::new(policy),
            proxy_by_body: Vec::new(),
            dispatcher: CollisionDispatcher::new(),
            force_update_all_aabbs: true,
        }
    }

    pub fn objects(&self) -> &WorldObjects {
        &self.objects
    }

    pub fn broadphase(&self) -> &DbvtBroadphase {
        &self.broadphase
    }

    pub fn manifolds(&self) -> &[DispatcherManifold] {
        self.dispatcher.manifolds()
    }

    pub(crate) fn dynamics_parts(
        &mut self,
    ) -> DynamicsParts<'_, impl Iterator<Item = [usize; 2]> + '_> {
        let (bodies, objects, joints) = self.objects.solver_parts();
        let broadphase = &self.broadphase;
        (
            bodies,
            objects,
            joints,
            broadphase
                .pairs()
                .iter()
                .map(move |pair| pair.proxies.map(|key| broadphase.owner(key))),
            self.dispatcher.manifolds_mut(),
        )
    }

    pub fn create_body(&mut self, desc: BodyDesc) -> Result<BodyHandle, InvalidArgument> {
        let handle = self.objects.create_public_body(desc)?;
        let i = self.objects.index(handle)?;
        let (min, max) = self.objects.data()[i]
            .shape
            .aabb(self.objects.bodies()[i].snapshot().world);
        let [group, mask] = self.objects.data()[i].filter;
        self.proxy_by_body.push(
            self.broadphase
                .create_proxy(Aabb { min, max }, i, group, mask),
        );
        Ok(handle)
    }

    pub fn create_joint(&mut self, desc: JointDesc) -> Result<usize, InvalidArgument> {
        self.objects.create_joint(desc, None)
    }

    pub fn public_transform(&self, body: BodyHandle) -> Result<Transform, InvalidArgument> {
        self.objects.public_transform(body)
    }

    pub fn set_public_transform(
        &mut self,
        body: BodyHandle,
        pose: Pose,
    ) -> Result<(), InvalidArgument> {
        self.objects.set_public_transform(body, pose)
    }

    pub fn set_force_update_all_aabbs(&mut self, force: bool) {
        self.force_update_all_aabbs = force;
    }

    pub fn update_single_aabb(&mut self, body: BodyHandle) -> Result<(), InvalidArgument> {
        let i = self.objects.index(body)?;
        self.update_aabb_at(i);
        Ok(())
    }

    fn update_aabb_at(&mut self, i: usize) {
        let (min, max) = self.objects.data()[i]
            .shape
            .aabb(self.objects.bodies()[i].snapshot().world);
        let threshold = Vec3([0.02; 3]);
        let min = min.sub(threshold);
        let max = max.add(threshold);
        if self.objects.data()[i].collision_flags & 1 != 0 || max.sub(min).length2() < 1e12 {
            self.broadphase
                .set_aabb(self.proxy_by_body[i], Aabb { min, max });
        } else {
            self.objects.solver_parts().1[i]
                .activation
                .set_activation_state(ActivationState::DisableSimulation);
        }
    }

    pub fn update_aabbs(&mut self) {
        for i in 0..self.proxy_by_body.len() {
            if self.force_update_all_aabbs || self.objects.objects()[i].activation.is_active() {
                self.update_aabb_at(i);
            }
        }
    }

    pub fn perform_discrete_collision_detection(&mut self) {
        self.update_aabbs();
        self.dispatch_pairs();
    }

    pub(crate) fn dispatch_pairs(&mut self) {
        let Self {
            objects,
            broadphase,
            dispatcher,
            ..
        } = self;
        broadphase.calculate_overlapping_pairs(|key| dispatcher.release(key));
        let owners: BTreeMap<_, _> = broadphase
            .pairs()
            .iter()
            .flat_map(|pair| pair.proxies)
            .map(|key| (key.0, broadphase.owner(key)))
            .collect();
        let views = objects.dispatch_objects();
        broadphase.for_each_algorithm(|keys, algorithm| {
            dispatcher.near_pair(algorithm, keys.map(|key| owners[&key.0]), &views);
        });
    }

    pub(crate) fn unregister_proxy(&mut self, i: usize) {
        let key = self.proxy_by_body.swap_remove(i);
        {
            // Native cleanProxyFromPairs releases in cache order before swap-removal.
            self.broadphase.for_each_algorithm(|keys, algorithm| {
                if keys.contains(&key) {
                    if let Some(live) = *algorithm {
                        self.dispatcher.release(live);
                        *algorithm = None;
                    }
                }
            });
            self.broadphase
                .destroy_proxy(key, |live| self.dispatcher.release(live));
        }
        if let Some(&moved) = self.proxy_by_body.get(i) {
            self.broadphase.set_owner(moved, i);
            self.dispatcher.move_body(self.proxy_by_body.len(), i);
        }
    }
}

impl DynamicsCollision for DiscreteCollisionWorld {
    fn objects_mut(&mut self) -> &mut WorldObjects {
        &mut self.objects
    }

    fn detect(&mut self) {
        self.perform_discrete_collision_detection();
    }

    fn dynamics_parts(&mut self) -> DynamicsParts<'_, impl Iterator<Item = [usize; 2]> + '_> {
        self.dynamics_parts()
    }
}

impl Drop for DiscreteCollisionWorld {
    fn drop(&mut self) {
        while !self.proxy_by_body.is_empty() {
            self.unregister_proxy(self.proxy_by_body.len() - 1);
        }
    }
}
