//! Altered Rust translation of Bullet 2.75 btGhostObject and btKinematicCharacterController.
/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2008 Erwin Coumans  http://bulletphysics.com

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
use crate::{
    continuous::{ConvexShape, Hit, Sweep, Target},
    dispatcher::{CollisionDispatcher, DispatchObject},
    math::{Transform, Vec3},
    pair_cache::{HashedPairCache, ProxyKey, ProxyState},
};

/// Parallel arrays indexed by proxy. Persistent pair algorithms belong to
/// this dispatcher until the broadphase reports removal of the overlap.
pub struct CharacterWorld<'a, 'b> {
    pub objects: &'a mut [DispatchObject<'b>],
    pub states: &'a [ProxyState],
    pub dispatcher: &'a mut CollisionDispatcher,
    pub allowed_penetration: f32,
}

pub struct GhostObject {
    proxy: ProxyKey,
    overlaps: Vec<ProxyKey>,
    cache: Option<HashedPairCache>,
}

impl GhostObject {
    pub fn new(proxy: ProxyKey) -> Self {
        Self {
            proxy,
            overlaps: Vec::new(),
            cache: None,
        }
    }
    pub fn pair_caching(proxy: ProxyKey) -> Self {
        Self {
            cache: Some(HashedPairCache::new()),
            ..Self::new(proxy)
        }
    }
    pub fn proxy(&self) -> ProxyKey {
        self.proxy
    }
    pub fn overlaps(&self) -> &[ProxyKey] {
        &self.overlaps
    }
    pub fn pair_cache(&self) -> Option<&HashedPairCache> {
        self.cache.as_ref()
    }
    pub fn add_overlap(&mut self, other: ProxyKey, states: &[ProxyState]) {
        if other != self.proxy && !self.overlaps.contains(&other) {
            self.overlaps.push(other);
            if let Some(cache) = &mut self.cache {
                cache.add(self.proxy, other, states);
            }
        }
    }
    pub fn remove_overlap(
        &mut self,
        other: ProxyKey,
        states: &[ProxyState],
        dispatcher: &mut CollisionDispatcher,
    ) {
        if let Some(index) = self.overlaps.iter().position(|&key| key == other) {
            self.overlaps.swap_remove(index);
            if let Some(cache) = &mut self.cache {
                cache.remove(self.proxy, other, states, |key| dispatcher.release(key));
            }
        }
    }

    /// Forward both ends of a broadphase event, including ghost/ghost pairs.
    pub fn pair_callback(
        ghosts: &mut [Option<Self>],
        [a, b]: [ProxyKey; 2],
        added: bool,
        states: &[ProxyState],
        dispatcher: &mut CollisionDispatcher,
    ) {
        for (key, other) in [(a, b), (b, a)] {
            if let Some(ghost) = &mut ghosts[key.0 as usize] {
                if added {
                    ghost.add_overlap(other, states)
                } else {
                    ghost.remove_overlap(other, states, dispatcher)
                }
            }
        }
    }

    /// The visitor performs rayTestSingle and tracks the closest fraction.
    pub fn ray_test(
        &self,
        states: &[ProxyState],
        filter: [i16; 2],
        from: Vec3,
        to: Vec3,
        mut single: impl FnMut(ProxyKey, Vec3, Vec3),
    ) {
        for &key in &self.overlaps {
            if matches_filter(states[key.0 as usize], filter) {
                single(key, from, to);
            }
        }
    }

    pub fn convex_sweep_test(
        &self,
        world: &CharacterWorld<'_, '_>,
        filter: [i16; 2],
        sweep: Sweep<'_>,
        allowed: f32,
    ) -> Option<(ProxyKey, Hit)> {
        let (min, max) = sweep.temporal_aabb();
        let candidates = self.overlaps.iter().copied().filter(|key| {
            let object = &world.objects[key.0 as usize];
            let (lo, hi) = object.shape.aabb(object.contact.world);
            ray_aabb(sweep.from.origin, sweep.to.origin, lo.add(min), hi.add(max))
        });
        world.closest(candidates, filter, sweep, allowed)
    }
}

fn matches_filter(state: ProxyState, [group, mask]: [i16; 2]) -> bool {
    state.group & mask != 0 && group & state.mask != 0
}

fn ray_aabb(from: Vec3, to: Vec3, min: Vec3, max: Vec3) -> bool {
    let center = min.add(max).scale(0.5);
    let half = max.sub(min).scale(0.5);
    let start = from.sub(center);
    let end = to.sub(center);
    let mut enter = 0f32;
    let mut exit = 1f32;
    for sign in [1., -1.] {
        for i in 0..3 {
            let a = start.0[i];
            let b = end.0[i];
            let h = half.0[i];
            if sign * a < -h {
                if sign * b < -h {
                    return false;
                }
                enter = enter.max((-a - h * sign) / (b - a));
            } else if sign * b < -h {
                exit = exit.min((-a - h * sign) / (b - a));
            }
        }
    }
    enter <= exit
}

impl CharacterWorld<'_, '_> {
    fn closest(
        &self,
        candidates: impl Iterator<Item = ProxyKey>,
        filter: [i16; 2],
        sweep: Sweep<'_>,
        allowed: f32,
    ) -> Option<(ProxyKey, Hit)> {
        let mut result = None;
        let mut limit = 1.;
        for key in candidates {
            let i = key.0 as usize;
            if !matches_filter(self.states[i], filter) {
                continue;
            }
            let obj = &self.objects[i];
            if let Some(hit) = sweep.object_query_single(
                Target::Primitive(obj.shape),
                obj.contact.world,
                allowed,
                limit,
            ) {
                limit = hit.fraction;
                result = Some((key, hit));
            }
        }
        result
    }
}

const ADDED_MARGIN: f32 = 0.02;

pub struct KinematicCharacterController {
    ghost: GhostObject,
    up: Vec3,
    pub step_height: f32,
    pub use_ghost_sweep: bool,
    pub fall_speed: f32,
    pub jump_speed: f32,
    pub max_jump_height: f32,
    walk: Vec3,
    direction: Vec3,
    interval: Option<f32>,
    touching: Option<Vec3>,
    current: Vec3,
    target: Vec3,
}

impl KinematicCharacterController {
    pub fn new(proxy: ProxyKey, step_height: f32) -> Self {
        Self {
            ghost: GhostObject::pair_caching(proxy),
            up: Vec3([0., 1., 0.]),
            step_height,
            use_ghost_sweep: true,
            fall_speed: 0.,
            jump_speed: 0.,
            max_jump_height: 0.,
            walk: Vec3::ZERO,
            direction: Vec3::ZERO,
            interval: None,
            touching: None,
            current: Vec3::ZERO,
            target: Vec3::ZERO,
        }
    }
    pub fn ghost(&self) -> &GhostObject {
        &self.ghost
    }
    pub fn ghost_mut(&mut self) -> &mut GhostObject {
        &mut self.ghost
    }
    fn index(&self) -> usize {
        self.ghost.proxy.0 as usize
    }
    pub fn set_up_axis(&mut self, axis: i32) {
        self.up = Vec3::ZERO;
        self.up.0[axis.clamp(0, 2) as usize] = 1.;
    }
    pub fn set_walk_direction(&mut self, displacement: Vec3) {
        self.walk = displacement;
        self.direction = if displacement.length2() == 0. {
            Vec3::ZERO
        } else {
            displacement.normalize()
        };
        self.interval = None;
    }
    pub fn set_velocity_for_time_interval(&mut self, velocity: Vec3, interval: f32) {
        self.set_walk_direction(velocity);
        self.interval = Some(interval);
    }
    pub fn warp(&mut self, world: &mut CharacterWorld<'_, '_>, origin: Vec3) {
        world.objects[self.index()].contact.world = Transform {
            origin,
            ..Transform::IDENTITY
        };
    }
    // 2.75 has no jump simulation. Its onGround method unconditionally returns true.
    pub fn on_ground(&self) -> bool {
        true
    }
    pub fn can_jump(&self) -> bool {
        self.on_ground()
    }
    pub fn jump(&mut self) {}
    pub fn reset(&mut self) {}
    pub fn debug_draw(&self) {}

    pub fn update_action(&mut self, world: &mut CharacterWorld<'_, '_>, dt: f32) {
        self.pre_step(world);
        self.player_step(world, dt);
    }

    pub fn pre_step(&mut self, world: &mut CharacterWorld<'_, '_>) {
        let i = self.index();
        self.touching = None;
        self.current = world.objects[i].contact.world.origin;
        let cache = self.ghost.cache.as_mut().expect("pair caching ghost");
        for _ in 0..5 {
            cache.for_each_algorithm(|keys, algorithm| {
                world
                    .dispatcher
                    .near_pair(algorithm, keys.map(|k| k.0 as usize), world.objects);
            });
            let mut deepest = 0.;
            for pair in cache.pairs() {
                let Some(owner) = pair.algorithm else {
                    continue;
                };
                for manifold in world
                    .dispatcher
                    .manifolds()
                    .iter()
                    .filter(|m| m.owner() == owner)
                {
                    let sign = if manifold.bodies[0] == i { -1. } else { 1. };
                    for p in manifold.manifold.contacts() {
                        if p.distance < 0. {
                            let n = p.normal_on_b.scale(sign);
                            if p.distance < deepest {
                                deepest = p.distance;
                                self.touching = Some(n);
                            }
                            self.current = self.current.add(n.scale(p.distance).scale(0.2));
                        }
                    }
                }
            }
            if deepest == 0. {
                break;
            }
            world.objects[i].contact.world.origin = self.current;
        }
        self.target = self.current;
    }

    fn cast(
        &self,
        world: &CharacterWorld<'_, '_>,
        start: Vec3,
        forward: bool,
        step_up: bool,
    ) -> Option<Hit> {
        let i = self.index();
        let state = world.states[i];
        let filter = [state.group, state.mask];
        let shape = world.objects[i].shape;
        let shape = if forward {
            ConvexShape::WithMargin(shape, shape.margin() + ADDED_MARGIN)
        } else {
            ConvexShape::Primitive(shape)
        };
        let sweep = Sweep {
            shape,
            from: Transform {
                origin: start,
                ..Transform::IDENTITY
            },
            to: Transform {
                origin: self.target,
                ..Transform::IDENTITY
            },
        };
        let allowed = world.allowed_penetration;
        let result = if self.use_ghost_sweep {
            self.ghost.convex_sweep_test(world, filter, sweep, allowed)
        } else {
            let candidates = (0..world.objects.len())
                .filter(|&j| j != i)
                .map(|j| ProxyKey(j as u32));
            world.closest(
                candidates,
                filter,
                sweep,
                if step_up { 0. } else { allowed },
            )
        };
        result.map(|(_, hit)| hit)
    }

    fn advance(&mut self, fraction: f32) {
        self.current = self
            .current
            .scale(1. - fraction)
            .add(self.target.scale(fraction));
    }
    fn slide(&mut self, normal: Vec3) {
        let movement = self.target.sub(self.current);
        let length = movement.length();
        if length > f32::EPSILON {
            let d = movement.normalize();
            let reflected = d.sub(normal.scale(2. * d.dot(normal))).normalize();
            let perpendicular = reflected.sub(normal.scale(reflected.dot(normal)));
            self.target = self.current.add(perpendicular.scale(length));
        }
    }

    fn step_forward(&mut self, world: &CharacterWorld<'_, '_>, movement: Vec3) {
        self.target = self.current.add(movement);
        if let Some(n) = self.touching {
            if self.direction.dot(n) > 0. {
                self.slide(n);
            }
        }
        let mut fraction = 1.;
        for _ in 0..10 {
            if fraction <= 0.01 {
                break;
            }
            let Some(hit) = self.cast(world, self.current, true, false) else {
                self.current = self.target;
                break;
            };
            fraction -= hit.fraction;
            if hit.point.sub(self.current).length() > ADDED_MARGIN {
                self.advance(hit.fraction);
            }
            self.slide(hit.normal);
            let d = self.target.sub(self.current);
            if d.length2() <= f32::EPSILON || d.normalize().dot(self.direction) <= 0. {
                break;
            }
        }
    }

    pub fn player_step(&mut self, world: &mut CharacterWorld<'_, '_>, dt: f32) {
        let movement = match &mut self.interval {
            Some(interval) if *interval <= 0. => return,
            Some(interval) => {
                let travel = dt.min(*interval);
                *interval -= dt;
                self.walk.scale(travel)
            }
            None => self.walk,
        };
        let step = self.up.scale(self.step_height);
        self.target = self.current.add(step);
        let offset = if let Some(hit) =
            self.cast(world, self.current.add(self.up.scale(0.1)), false, true)
        {
            self.advance(hit.fraction);
            self.step_height * hit.fraction
        } else {
            self.current = self.target;
            self.step_height
        };
        self.step_forward(world, movement);
        // 2.75 drops from the attempted target, even after an interrupted slide.
        self.target = self.target.sub(self.up.scale(offset).add(step));
        if let Some(hit) = self.cast(world, self.current, false, false) {
            self.advance(hit.fraction);
        } else {
            self.current = self.target;
        }
        world.objects[self.index()].contact.world.origin = self.current;
    }
}
