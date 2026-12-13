//! Altered Rust translation of Bullet 2.75 dynamics-world action scheduling.
//! See mds-bullet/src/core/mod.rs for the retained Bullet zlib notice.
use super::extended::Extensions;
use super::*;
use crate::collision::{CollisionShape, Contacts};
use crate::raycast::RayHit as WorldHit;
use crate::{
    activation::DeactivationSettings,
    character::{CharacterWorld, GhostObject, KinematicCharacterController},
    constraints::Constraint,
    discrete_dynamics_world::{DynamicsEvent, DynamicsState},
    dispatcher::CollisionDispatcher,
    islands::IslandConstraint,
    solver::TypedConstraint,
    time::StepClock,
    vehicle::{ClosestHit, DefaultVehicleRaycaster, RayHit, RaycastVehicle},
    world_objects::Pose,
};

/// Both variants share the legacy fixed-step clock, island builder and solver.
pub type DynamicsWorld<'a> = ActionWorld<'a, false>;
pub type ContinuousDynamicsWorld<'a> = ActionWorld<'a, true>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionId(u64);

/// 各サブステップの積分後に、登録済み剛体の状態を変更できる。
pub struct ActionContext<'w, 's> {
    world: &'w mut DiscreteCollisionWorld,
    shapes: &'w Extensions<'s>,
}
impl ActionContext<'_, '_> {
    pub fn body_mut(&mut self, handle: BodyHandle) -> Result<&mut RigidBody, InvalidArgument> {
        let i = self.world.objects.index(handle)?;
        Ok(&mut self.world.objects.solver_parts().0[i])
    }
    pub fn ray_test(&self, from: Vec3, to: Vec3, filter: [i16; 2]) -> Option<WorldHit> {
        self.shapes.ray(self.world, from, to, filter)
    }
    pub fn convex_sweep_test(
        &self,
        sweep: crate::continuous::Sweep<'_>,
        filter: [i16; 2],
        allowed: f32,
    ) -> Option<WorldHit> {
        self.shapes.sweep(self.world, sweep, filter, allowed)
    }
    pub fn objects(&self) -> &crate::world_objects::WorldObjects {
        &self.world.objects
    }
}

type Callback<'a> = Box<dyn FnMut(&mut ActionContext<'_, '_>, f32) + 'a>;
enum Attachment<'a> {
    Custom(ActionId, Callback<'a>),
    Sensor(GhostObject),
    Character(Box<KinematicCharacterController>),
    Vehicle(RaycastVehicle),
}
impl Attachment<'_> {
    fn ghost(&self) -> Option<&GhostObject> {
        match self {
            Self::Sensor(g) => Some(g),
            Self::Character(c) => Some(c.ghost()),
            Self::Vehicle(_) | Self::Custom(..) => None,
        }
    }
    fn ghost_mut(&mut self) -> Option<&mut GhostObject> {
        match self {
            Self::Sensor(g) => Some(g),
            Self::Character(c) => Some(c.ghost_mut()),
            Self::Vehicle(_) | Self::Custom(..) => None,
        }
    }
}

struct RegisteredAction<'a> {
    handle: Option<BodyHandle>,
    action: Attachment<'a>,
    prior_activation: Option<ActivationState>,
}

/// Use the default Constraint enum for mixed built-in joints, or provide a
/// custom TypedConstraint type with stable body indices for its lifetime.
pub struct ActionWorld<'a, const CONTINUOUS: bool, C = Constraint> {
    collision: DiscreteCollisionWorld,
    state: DynamicsState,
    clock: StepClock,
    constraints: Vec<C>,
    suppressed: Vec<bool>,
    actions: Vec<RegisteredAction<'a>>,
    next_action: u64,
    extensions: Extensions<'a>,
    ghost_dispatcher: CollisionDispatcher,
    ccd: Vec<Ccd>,
    pub allowed_penetration: f32,
    toi: f32,
}
impl<'a, const CONTINUOUS: bool, C: TypedConstraint> ActionWorld<'a, CONTINUOUS, C> {
    pub fn new(policy: DbvtPolicy) -> Self {
        Self {
            collision: DiscreteCollisionWorld::public(policy),
            state: DynamicsState::default(),
            clock: StepClock::new(),
            constraints: Vec::new(),
            suppressed: Vec::new(),
            actions: Vec::new(),
            next_action: 0,
            extensions: Extensions::default(),
            ghost_dispatcher: CollisionDispatcher::new(),
            ccd: Vec::new(),
            allowed_penetration: 0.04,
            toi: 1.,
        }
    }
    /// 基本形状のワールド。拡張形状の照会には shape、ray_test、convex_sweep_test、extended_manifolds を使う。
    pub fn collision(&self) -> &DiscreteCollisionWorld {
        &self.collision
    }
    pub fn time_of_impact(&self) -> f32 {
        self.toi
    }
    pub fn set_ccd(&mut self, body: BodyHandle, ccd: Ccd) -> Result<(), InvalidArgument> {
        if ![ccd.swept_sphere_radius, ccd.motion_threshold]
            .into_iter()
            .all(|v| v >= 0. && v.is_finite())
        {
            return Err(InvalidArgument);
        }
        self.ccd[self.collision.objects.index(body)?] = ccd;
        Ok(())
    }
    pub fn create_body(&mut self, desc: BodyDesc) -> Result<BodyHandle, InvalidArgument> {
        let body = self.collision.create_body(desc)?;
        self.ccd.push(Ccd::default());
        self.sync_overlaps();
        Ok(body)
    }
    /// desc の shape_kind と shape_params は shape で置き換える。
    pub fn create_shaped_body(
        &mut self,
        desc: BodyDesc,
        shape: CollisionShape<'a>,
    ) -> Result<BodyHandle, InvalidArgument> {
        let body = self.extensions.create(&mut self.collision, desc, shape)?;
        self.ccd.push(Ccd::default());
        self.sync_overlaps();
        Ok(body)
    }
    pub fn shape(&self, body: BodyHandle) -> Result<CollisionShape<'a>, InvalidArgument> {
        Ok(self
            .extensions
            .shape(&self.collision, self.collision.objects.index(body)?))
    }
    pub fn extended_manifolds(&self) -> impl Iterator<Item = ([BodyHandle; 2], &Contacts)> {
        self.extensions.manifolds(&self.collision)
    }
    pub fn ray_test(&self, from: Vec3, to: Vec3, filter: [i16; 2]) -> Option<WorldHit> {
        self.extensions.ray(&self.collision, from, to, filter)
    }
    /// 拡張形状を含む全剛体から最初の交点を検索する。
    pub fn convex_sweep_test(
        &self,
        sweep: crate::continuous::Sweep<'_>,
        filter: [i16; 2],
        allowed: f32,
    ) -> Option<WorldHit> {
        self.extensions
            .sweep(&self.collision, sweep, filter, allowed)
    }
    /// メッシュの各面や複合形状の子ごとに交点を報告する。返り値 1 で全件、0 で終了し、交点の割合を返すと探索範囲を縮める。
    pub fn convex_sweep_test_with(
        &self,
        sweep: crate::continuous::Sweep<'_>,
        filter: [i16; 2],
        allowed: f32,
        report: impl FnMut(WorldHit) -> f32,
    ) {
        sweep.trace(
            self.collision.objects(),
            self.collision.broadphase(),
            filter,
            allowed,
            |i| self.extensions.shape(&self.collision, i),
            report,
        )
    }
    pub fn body_mut(&mut self, body: BodyHandle) -> Result<&mut RigidBody, InvalidArgument> {
        let i = self.collision.objects.index(body)?;
        Ok(&mut self.collision.objects.solver_parts().0[i])
    }
    pub fn set_gravity(&mut self, gravity: Vec3) -> Result<(), InvalidArgument> {
        self.collision.objects.set_gravity(gravity)
    }
    pub fn set_public_transform(
        &mut self,
        handle: BodyHandle,
        pose: Pose,
    ) -> Result<(), InvalidArgument> {
        self.collision.set_public_transform(handle, pose)
    }
    /// Body handles are resolved in this world. Constraint indices follow
    /// Bullet's swap-removal order and are valid until removal.
    pub fn add_constraint(
        &mut self,
        handles: [BodyHandle; 2],
        disable_collisions: bool,
        make: impl FnOnce([usize; 2]) -> C,
    ) -> Result<usize, InvalidArgument> {
        let [a, b] = handles.map(|h| self.collision.objects.index(h));
        let bodies = [a?, b?];
        if bodies[0] == bodies[1] {
            return Err(InvalidArgument);
        }
        let c = make(bodies);
        if c.bodies() != bodies {
            return Err(InvalidArgument);
        }
        if disable_collisions {
            for i in bodies {
                self.collision.objects.data[i]
                    .disabled_collision_refs
                    .push(IslandConstraint { bodies });
            }
        }
        let index = self.constraints.len();
        self.constraints.push(c);
        self.suppressed.push(disable_collisions);
        Ok(index)
    }
    pub fn constraints(&self) -> &[C] {
        &self.constraints
    }
    pub fn remove_constraint(&mut self, index: usize) -> Option<C> {
        if index >= self.constraints.len() {
            return None;
        }
        let c = self.constraints.swap_remove(index);
        if self.suppressed.swap_remove(index) {
            let bodies = c.bodies();
            for i in bodies {
                let refs = &mut self.collision.objects.data[i].disabled_collision_refs;
                if let Some(pos) = refs.iter().position(|r| r.bodies == bodies) {
                    refs.swap_remove(pos);
                }
            }
        }
        Some(c)
    }
    fn attachment(&self, body: BodyHandle) -> Option<&Attachment<'a>> {
        self.actions
            .iter()
            .find(|entry| entry.handle == Some(body))
            .map(|entry| &entry.action)
    }
    fn attachment_mut(&mut self, body: BodyHandle) -> Option<&mut Attachment<'a>> {
        self.actions
            .iter_mut()
            .find(|entry| entry.handle == Some(body))
            .map(|entry| &mut entry.action)
    }
    /// 車両・キャラクターと同じ登録順で毎サブステップ実行する。
    pub fn add_action(
        &mut self,
        action: impl FnMut(&mut ActionContext<'_, '_>, f32) + 'a,
    ) -> ActionId {
        let id = ActionId(self.next_action);
        self.next_action += 1;
        self.actions.push(RegisteredAction {
            handle: None,
            action: Attachment::Custom(id, Box::new(action)),
            prior_activation: None,
        });
        id
    }
    pub fn remove_custom_action(&mut self, id: ActionId) -> bool {
        let Some(i) = self
            .actions
            .iter()
            .position(|entry| matches!(entry.action,Attachment::Custom(k,_) if k==id))
        else {
            return false;
        };
        self.actions.swap_remove(i);
        true
    }
    pub fn add_vehicle(
        &mut self,
        chassis: BodyHandle,
        vehicle: RaycastVehicle,
    ) -> Result<(), InvalidArgument> {
        self.collision.objects.index(chassis)?;
        if self.attachment(chassis).is_some() {
            return Err(InvalidArgument);
        }
        self.actions.push(RegisteredAction {
            handle: Some(chassis),
            action: Attachment::Vehicle(vehicle),
            prior_activation: None,
        });
        Ok(())
    }
    pub fn vehicle_mut(&mut self, chassis: BodyHandle) -> Option<&mut RaycastVehicle> {
        match self.attachment_mut(chassis)? {
            Attachment::Vehicle(v) => Some(v),
            _ => None,
        }
    }
    pub fn add_sensor(&mut self, body: BodyHandle, cache: bool) -> Result<(), InvalidArgument> {
        let i = self.collision.objects.index(body)?;
        let key = self.collision.proxy_by_body[i];
        self.register_ghost(
            body,
            Attachment::Sensor(if cache {
                GhostObject::pair_caching(key)
            } else {
                GhostObject::new(key)
            }),
        )
    }
    pub fn add_character(
        &mut self,
        body: BodyHandle,
        step_height: f32,
    ) -> Result<(), InvalidArgument> {
        let i = self.collision.objects.index(body)?;
        if !matches!(self.shape(body)?, CollisionShape::Convex(_)) {
            return Err(InvalidArgument);
        }
        let key = self.collision.proxy_by_body[i];
        self.register_ghost(
            body,
            Attachment::Character(Box::new(KinematicCharacterController::new(
                key,
                step_height,
            ))),
        )
    }
    fn register_ghost(
        &mut self,
        body: BodyHandle,
        action: Attachment<'a>,
    ) -> Result<(), InvalidArgument> {
        let i = self.collision.objects.index(body)?;
        if self.attachment(body).is_some() {
            return Err(InvalidArgument);
        }
        let obj = &mut self.collision.objects.solver_parts().1[i];
        let prior_activation = Some(obj.activation.state);
        obj.contact_response = false;
        obj.activation
            .force_activation_state(ActivationState::DisableDeactivation);
        self.actions.push(RegisteredAction {
            handle: Some(body),
            action,
            prior_activation,
        });
        self.sync_overlaps();
        Ok(())
    }
    pub fn character_mut(&mut self, body: BodyHandle) -> Option<&mut KinematicCharacterController> {
        match self.attachment_mut(body)? {
            Attachment::Character(c) => Some(c),
            _ => None,
        }
    }
    pub fn ghost(&self, body: BodyHandle) -> Option<&GhostObject> {
        self.attachment(body)?.ghost()
    }
    pub fn overlaps(&self, body: BodyHandle) -> Option<Vec<BodyHandle>> {
        Some(
            self.ghost(body)?
                .overlaps()
                .iter()
                .map(|&key| {
                    self.collision
                        .objects
                        .body_handle(self.collision.broadphase.owner(key))
                })
                .collect(),
        )
    }
    /// Ray queries over the sensor's broadphase candidates only.
    pub fn ghost_ray_test(
        &self,
        body: BodyHandle,
        from: Vec3,
        to: Vec3,
        filter: [i16; 2],
    ) -> Option<crate::raycast::RayHit> {
        use crate::raycast::Ray;
        let world = &self.collision;
        let mut closest = None;
        let mut limit = 1.;
        self.ghost(body)?
            .ray_test(world.broadphase.states(), filter, from, to, |key, a, b| {
                let i = world.broadphase.owner(key);
                let shape = self.extensions.shape(world, i);
                let t = world.objects.bodies()[i].snapshot().world;
                if let Some(hit) = extended::cast_ray(Ray::new(a, b), shape, t) {
                    if hit.fraction < limit {
                        limit = hit.fraction;
                        closest = Some(crate::raycast::RayHit {
                            body: world.objects.body_handle(i),
                            point: hit.point,
                            normal: hit.normal,
                            fraction: limit,
                            triangle: hit.triangle,
                        });
                    }
                }
            });
        closest
    }

    pub fn remove_action(&mut self, body: BodyHandle) -> bool {
        let Some(i) = self
            .actions
            .iter()
            .position(|entry| entry.handle == Some(body))
        else {
            return false;
        };
        let RegisteredAction {
            mut action,
            prior_activation,
            ..
        } = self.actions.swap_remove(i);
        if let Some(ghost) = action.ghost_mut() {
            while let Some(&key) = ghost.overlaps().last() {
                ghost.remove_overlap(
                    key,
                    self.collision.broadphase.states(),
                    &mut self.ghost_dispatcher,
                );
            }
            let idx = self.collision.broadphase.owner(ghost.proxy());
            let obj = &mut self.collision.objects.solver_parts().1[idx];
            obj.contact_response = true;
            obj.activation
                .force_activation_state(prior_activation.expect("sensor activation"));
        }
        true
    }

    fn sync_overlaps(&mut self) {
        let broad = &self.collision.broadphase;
        for RegisteredAction { action, .. } in &mut self.actions {
            let Some(ghost) = action.ghost_mut() else {
                continue;
            };
            let proxy = ghost.proxy();
            let mut active = Vec::new();
            for pair in broad.pairs() {
                let [a, b] = pair.proxies;
                if a == proxy {
                    active.push(b);
                } else if b == proxy {
                    active.push(a);
                }
            }
            for key in ghost.overlaps().to_vec() {
                if !active.contains(&key) {
                    ghost.remove_overlap(key, broad.states(), &mut self.ghost_dispatcher);
                }
            }
            for key in active {
                ghost.add_overlap(key, broad.states());
            }
        }
    }
    pub fn detect(&mut self) {
        self.extensions.detect(&mut self.collision);
        self.sync_overlaps();
    }

    fn update_actions(&mut self, dt: f32) {
        for RegisteredAction {
            handle: body,
            action,
            ..
        } in &mut self.actions
        {
            let world = &mut self.collision;
            let index = || {
                world
                    .objects
                    .index(body.expect("attached body"))
                    .expect("registered action")
            };
            match action {
                Attachment::Custom(_, callback) => callback(
                    &mut ActionContext {
                        world,
                        shapes: &self.extensions,
                    },
                    dt,
                ),
                Attachment::Sensor(_) => {}
                Attachment::Character(controller) => {
                    let i = index();
                    let mut objects = world.objects.dispatch_objects();
                    controller.update_with_shapes(
                        &mut CharacterWorld {
                            objects: &mut objects,
                            states: world.broadphase.states(),
                            dispatcher: &mut self.ghost_dispatcher,
                            allowed_penetration: self.allowed_penetration,
                        },
                        dt,
                        &self.extensions.shapes,
                    );
                    let t = objects[i].contact.world;
                    world.objects.solver_parts().0[i].set_world_transform(t);
                    world.objects.data[i].motion.set_world_transform(t);
                }
                Attachment::Vehicle(vehicle) => {
                    update_vehicle(vehicle, world, &self.extensions, index(), dt)
                }
            }
        }
    }
    pub fn step_simulation(
        &mut self,
        dt: f32,
        max_substeps: i32,
        fixed: f32,
        mut observe: impl FnMut(DynamicsEvent<'_>),
    ) -> Result<i32, StepError> {
        let step = self
            .clock
            .advance(dt, max_substeps, fixed)
            .map_err(|_| StepError::InvalidArgument)?;
        observe(DynamicsEvent::Clock(step));
        if step.requested != 0 {
            self.collision.objects.save_kinematic_state(step.dt);
            self.collision.objects.apply_gravity();
        }
        for _ in 0..step.executed {
            if CONTINUOUS {
                self.extensions.update_aabbs(&mut self.collision);
            }
            self.collision.objects.predict_unconstraint_motion(step.dt);
            self.detect();
            let (bodies, objects, _, pairs, manifolds) = self.collision.dynamics_parts();
            self.state.solve_registered(
                (bodies, objects, &mut self.constraints, pairs, manifolds),
                self.extensions.contacts(),
                step.dt,
                &mut observe,
            )?;
            if CONTINUOUS {
                self.toi = ccd::calculate_time_of_impacts(
                    &mut self.collision,
                    step.dt,
                    &self.ccd,
                    &self.extensions,
                );
                self.sync_overlaps();
            }
            ccd::integrate(
                &mut self.collision,
                step.dt * self.toi,
                &self.ccd,
                &self.extensions,
            );
            self.update_actions(step.dt);
            self.collision
                .objects
                .update_activation_state(step.dt, DeactivationSettings::default());
            self.collision
                .objects
                .synchronize_motion_states(step.remainder, false);
        }
        if step.executed == 0 {
            self.collision
                .objects
                .synchronize_motion_states(step.remainder, false);
        }
        self.collision.objects.clear_forces();
        Ok(step.requested)
    }
}

fn update_vehicle(
    vehicle: &mut RaycastVehicle,
    world: &mut DiscreteCollisionWorld,
    extensions: &Extensions<'_>,
    i: usize,
    dt: f32,
) {
    let transform = world.objects.bodies()[i].snapshot().world;
    // RaycastVehicle casts exactly once per wheel before applying impulses.
    // Collect those hits while the chassis can still be read by the ray query.
    let hits: Vec<_> = vehicle
        .wheels
        .iter()
        .map(|wheel| {
            let c = wheel.config;
            let from = transform.apply(c.connection);
            let to = from.add(
                transform
                    .basis
                    .apply(c.direction)
                    .scale(c.rest_length + c.radius),
            );
            let hit = extensions.ray(world, from, to, [1, -1])?;
            let target = world.objects.index(hit.body).ok()?;
            Some(ClosestHit {
                hit: RayHit {
                    point: hit.point,
                    normal: hit.normal,
                    fraction: hit.fraction,
                },
                rigid_body: true,
                contact_response: world.objects.objects()[target].contact_response,
            })
        })
        .collect();
    let mut hits = hits.into_iter();
    let mut rays = DefaultVehicleRaycaster(|_: Vec3, _: Vec3| hits.next().flatten());
    vehicle.update_vehicle(&mut world.objects.solver_parts().0[i], &mut rays, dt);
}
