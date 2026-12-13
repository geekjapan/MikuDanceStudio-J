//! Altered Rust translation of Bullet 2.75 BulletDynamics/Vehicle.
//! The chassis is borrowed from the existing solver for each update. The
//! caller supplies the world's closest-hit query and any interpolated pose.
/*
 * Copyright (c) 2005 Erwin Coumans http://continuousphysics.com/Bullet/
 *
 * Permission to use, copy, modify, distribute and sell this software
 * and its documentation for any purpose is hereby granted without fee,
 * provided that the above copyright notice appear in all copies.
 * Erwin Coumans makes no representations about the suitability
 * of this software for any purpose.
 * It is provided "as is" without express or implied warranty.
*/

use super::body::{BodySnapshot, RigidBody};
use super::math::{Basis, Quat, Transform, Vec3};
use super::world_objects::{BodyHandle, WorldObjects};
use super::InvalidArgument;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleTuning {
    pub suspension_stiffness: f32,
    pub suspension_compression: f32,
    pub suspension_damping: f32,
    pub max_suspension_travel_cm: f32,
    pub friction_slip: f32,
}

impl Default for VehicleTuning {
    fn default() -> Self {
        Self {
            suspension_stiffness: 5.88,
            suspension_compression: 0.83,
            suspension_damping: 0.88,
            max_suspension_travel_cm: 500.0,
            friction_slip: 10.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelConfig {
    pub connection: Vec3,
    pub direction: Vec3,
    pub axle: Vec3,
    pub rest_length: f32,
    pub radius: f32,
    pub tuning: VehicleTuning,
    pub front: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub point: Vec3,
    pub normal: Vec3,
    pub fraction: f32,
}

pub trait VehicleRaycaster {
    fn cast_ray(&mut self, from: Vec3, to: Vec3) -> Option<RayHit>;
}

impl<F: FnMut(Vec3, Vec3) -> Option<RayHit>> VehicleRaycaster for F {
    fn cast_ray(&mut self, from: Vec3, to: Vec3) -> Option<RayHit> {
        self(from, to)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ClosestHit {
    pub hit: RayHit,
    pub rigid_body: bool,
    pub contact_response: bool,
}

/// Filter *after* choosing the closest object, as btDefaultVehicleRaycaster does.
pub struct DefaultVehicleRaycaster<F>(pub F);

impl<F: FnMut(Vec3, Vec3) -> Option<ClosestHit>> VehicleRaycaster for DefaultVehicleRaycaster<F> {
    fn cast_ray(&mut self, from: Vec3, to: Vec3) -> Option<RayHit> {
        let closest = (self.0)(from, to)?;
        if !closest.rigid_body || !closest.contact_response {
            return None;
        }
        let mut hit = closest.hit;
        hit.normal = hit.normal.normalize();
        Some(hit)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaycastInfo {
    pub contact_normal: Vec3,
    pub contact_point: Vec3,
    pub suspension_length: f32,
    pub hard_point: Vec3,
    pub direction: Vec3,
    pub axle: Vec3,
    pub in_contact: bool,
    /// In 2.75 every ray hit uses s_fixedObject, even on a moving body.
    /// Updating a visual transform clears in_contact but keeps this object.
    pub fixed_ground: bool,
}

#[derive(Clone, Debug)]
pub struct WheelInfo {
    pub config: WheelConfig,
    pub raycast: RaycastInfo,
    pub world: Transform,
    pub steering: f32,
    pub rotation: f32,
    pub delta_rotation: f32,
    pub roll_influence: f32,
    pub engine_force: f32,
    pub brake: f32,
    pub client_info: Option<usize>,
    pub clipped_inv_contact_dot: f32,
    pub suspension_relative_velocity: f32,
    pub suspension_force: f32,
    pub skid_info: f32,
}

impl WheelInfo {
    pub fn new(config: WheelConfig, chassis: Transform) -> Self {
        let mut wheel = Self {
            config,
            raycast: RaycastInfo {
                contact_normal: Vec3::ZERO,
                contact_point: Vec3::ZERO,
                suspension_length: config.rest_length,
                hard_point: Vec3::ZERO,
                direction: Vec3::ZERO,
                axle: Vec3::ZERO,
                in_contact: false,
                fixed_ground: false,
            },
            world: Transform::IDENTITY,
            steering: 0.0,
            rotation: 0.0,
            delta_rotation: 0.0,
            roll_influence: 0.1,
            engine_force: 0.0,
            brake: 0.0,
            client_info: None,
            clipped_inv_contact_dot: 1.0,
            suspension_relative_velocity: 0.0,
            suspension_force: 0.0,
            skid_info: 1.0,
        };
        wheel.update_transform(chassis);
        wheel.reset_suspension();
        wheel
    }

    pub fn reset_suspension(&mut self) {
        self.raycast.suspension_length = self.config.rest_length;
        self.suspension_relative_velocity = 0.0;
        self.raycast.contact_normal = self.raycast.direction.negate();
        self.clipped_inv_contact_dot = 1.0;
    }

    pub fn update_raycast_transform(&mut self, chassis: Transform) {
        self.raycast.in_contact = false;
        self.raycast.hard_point = chassis.apply(self.config.connection);
        self.raycast.direction = chassis.basis.apply(self.config.direction);
        self.raycast.axle = chassis.basis.apply(self.config.axle);
    }

    /// For interpolated drawing, pass MotionState::get_world_transform().
    pub fn update_transform(&mut self, chassis: Transform) {
        self.update_raycast_transform(chassis);
        let up = self.raycast.direction.negate();
        let right = self.raycast.axle;
        let forward = up.cross(right).normalize();
        let steer = Basis::from_rotation(Quat::from_axis_angle(up, self.steering));
        let spin = Basis::from_rotation(Quat::from_axis_angle(right, -self.rotation));
        self.world = Transform {
            basis: steer
                .multiply(spin)
                .multiply(Basis([right.0, forward.0, up.0]).transpose()),
            origin: self
                .raycast
                .hard_point
                .add(self.raycast.direction.scale(self.raycast.suspension_length)),
        };
    }

    pub fn ray_cast(&mut self, chassis: &RigidBody, rays: &mut dyn VehicleRaycaster) -> f32 {
        self.update_raycast_transform(chassis.snapshot().world);
        let length = self.config.rest_length + self.config.radius;
        let from = self.raycast.hard_point;
        let to = from.add(self.raycast.direction.scale(length));
        let hit = rays.cast_ray(from, to);
        self.raycast.fixed_ground = hit.is_some();
        self.raycast.contact_point = to;
        let mut depth = -1.0;
        if let Some(hit) = hit {
            depth = length * hit.fraction;
            self.raycast.in_contact = true;
            self.raycast.contact_point = hit.point;
            self.raycast.contact_normal = hit.normal;
            let rest = self.config.rest_length;
            let travel = self.config.tuning.max_suspension_travel_cm * 0.01;
            self.raycast.suspension_length = (depth - self.config.radius)
                .max(rest - travel)
                .min(rest + travel);
        }
        self.update_wheel(chassis);
        depth
    }

    pub fn update_wheel(&mut self, chassis: &RigidBody) {
        if !self.raycast.in_contact {
            self.reset_suspension();
            return;
        }
        let normal = self.raycast.contact_normal;
        let projection = normal.dot(self.raycast.direction);
        if projection >= -0.1 {
            self.suspension_relative_velocity = 0.0;
            self.clipped_inv_contact_dot = 10.0;
        } else {
            let state = chassis.snapshot();
            let velocity = velocity_at(&state, self.raycast.contact_point.sub(state.world.origin));
            self.clipped_inv_contact_dot = -1.0 / projection;
            self.suspension_relative_velocity = normal.dot(velocity) * self.clipped_inv_contact_dot;
        }
    }

    fn suspension(&self, mass: f32) -> f32 {
        if !self.raycast.in_contact {
            return 0.0;
        }
        let tuning = self.config.tuning;
        let velocity = self.suspension_relative_velocity;
        let damping = if velocity < 0.0 {
            tuning.suspension_compression
        } else {
            tuning.suspension_damping
        };
        let force = tuning.suspension_stiffness
            * (self.config.rest_length - self.raycast.suspension_length)
            * self.clipped_inv_contact_dot;
        ((force - damping * velocity) * mass).max(0.0)
    }
}

fn velocity_at(state: &BodySnapshot, relative: Vec3) -> Vec3 {
    state
        .linear_velocity
        .add(state.angular_velocity.cross(relative))
}

fn product(a: Vec3, b: Vec3) -> Vec3 {
    Vec3(std::array::from_fn(|i| a.0[i] * b.0[i]))
}

fn apply_impulse(body: &mut RigidBody, impulse: Vec3, relative: Vec3) {
    let state = body.snapshot();
    if state.inverse_mass == 0.0 {
        return;
    }
    let linear = product(impulse, body.linear_factor());
    body.set_linear_velocity(state.linear_velocity.add(linear.scale(state.inverse_mass)));
    let torque = state.inverse_inertia_world.apply(relative.cross(linear));
    body.set_angular_velocity(
        state
            .angular_velocity
            .add(product(torque, body.angular_factor())),
    );
}

// resolveSingleBilateral against the fixed, zero-inertia ground body.
fn side_impulse(state: &BodySnapshot, relative: Vec3, axle: Vec3) -> f32 {
    if axle.length2() > 1.1 {
        return 0.0;
    }
    let angular = state.world.basis.transpose().apply(relative.cross(axle));
    let diagonal = state.inverse_mass + product(state.inverse_inertia_local, angular).dot(angular);
    -0.2 * axle.dot(velocity_at(state, relative)) * (1.0 / diagonal)
}

fn rolling_friction(state: &BodySnapshot, relative: Vec3, forward: Vec3, brake: f32) -> f32 {
    let torque = relative.cross(forward);
    let rotation = state.inverse_inertia_world.transpose().apply(torque);
    let denominator = state.inverse_mass + forward.dot(rotation.cross(relative));
    let relative_speed = forward.dot(velocity_at(state, relative));
    (-relative_speed * (1.0 / denominator))
        .min(brake)
        .max(-brake)
}

fn column(basis: Basis, axis: usize) -> Vec3 {
    Vec3(basis.0.map(|row| row[axis]))
}

#[derive(Debug)]
pub struct RaycastVehicle {
    pub wheels: Vec<WheelInfo>,
    pub pitch_control: f32,
    pub side_friction_stiffness: f32,
    speed_kmh: f32,
    axes: [usize; 3],
}

impl Default for RaycastVehicle {
    fn default() -> Self {
        Self {
            wheels: Vec::new(),
            pitch_control: 0.0,
            side_friction_stiffness: 1.0,
            speed_kmh: 0.0,
            axes: [0, 2, 1],
        }
    }
}

impl RaycastVehicle {
    pub fn add_wheel(&mut self, chassis: &RigidBody, config: WheelConfig) -> &mut WheelInfo {
        self.wheels
            .push(WheelInfo::new(config, chassis.snapshot().world));
        self.wheels.last_mut().unwrap()
    }

    /// Axis indices in right, up, forward order.
    pub fn coordinate_system(&self) -> [usize; 3] {
        self.axes
    }

    pub fn set_coordinate_system(&mut self, axes: [usize; 3]) -> Result<(), InvalidArgument> {
        if axes.iter().any(|&axis| axis >= 3) {
            return Err(InvalidArgument);
        }
        self.axes = axes;
        Ok(())
    }

    pub fn forward_vector(&self, chassis: &RigidBody) -> Vec3 {
        column(chassis.snapshot().world.basis, self.axes[2])
    }

    pub fn speed_kmh(&self) -> f32 {
        self.speed_kmh
    }

    pub fn reset_suspension(&mut self) {
        for wheel in &mut self.wheels {
            wheel.reset_suspension();
        }
    }

    pub fn update_suspension(&mut self, chassis: &RigidBody) {
        let mass = 1.0 / chassis.snapshot().inverse_mass;
        for wheel in &mut self.wheels {
            wheel.suspension_force = wheel.suspension(mass);
        }
    }

    pub fn update_friction(&mut self, chassis: &mut RigidBody, step: f32) {
        // All contact velocities use the same pre-friction state.
        let state = chassis.snapshot();
        for wheel in &mut self.wheels {
            wheel.skid_info = 1.0;
            if !wheel.raycast.fixed_ground {
                continue;
            }
            let relative = wheel.raycast.contact_point.sub(state.world.origin);
            let normal = wheel.raycast.contact_normal;
            let right = column(wheel.world.basis, self.axes[0]);
            let axle = right.sub(normal.scale(right.dot(normal))).normalize();
            let forward = normal.cross(axle).normalize();
            let mut side = side_impulse(&state, relative, axle) * self.side_friction_stiffness;
            let mut drive = if wheel.engine_force != 0.0 {
                wheel.engine_force * step
            } else {
                rolling_friction(&state, relative, forward, wheel.brake)
            };
            let limit = wheel.suspension_force * step * wheel.config.tuning.friction_slip;
            let x = drive * 0.5;
            let squared = x * x + side * side;
            if squared > limit * limit {
                wheel.skid_info = limit / squared.sqrt();
                // Bullet 2.75 leaves a purely longitudinal impulse unscaled.
                if side != 0.0 && wheel.skid_info < 1.0 {
                    drive *= wheel.skid_info;
                    side *= wheel.skid_info;
                }
            }
            if drive != 0.0 {
                apply_impulse(chassis, forward.scale(drive), relative);
            }
            if side != 0.0 {
                let mut arm = relative;
                arm.0[self.axes[1]] *= wheel.roll_influence;
                apply_impulse(chassis, axle.scale(side), arm);
            }
        }
    }

    pub fn update_vehicle(
        &mut self,
        chassis: &mut RigidBody,
        rays: &mut dyn VehicleRaycaster,
        step: f32,
    ) {
        let state = chassis.snapshot();
        let forward = self.forward_vector(chassis);
        self.speed_kmh = 3.6 * state.linear_velocity.length();
        if forward.dot(state.linear_velocity) < 0.0 {
            self.speed_kmh = -self.speed_kmh;
        }
        for wheel in &mut self.wheels {
            wheel.update_transform(state.world);
        }
        for wheel in &mut self.wheels {
            wheel.ray_cast(chassis, rays);
        }
        self.update_suspension(chassis);
        for wheel in &self.wheels {
            let impulse = wheel
                .raycast
                .contact_normal
                .scale(wheel.suspension_force.min(6000.0))
                .scale(step);
            apply_impulse(
                chassis,
                impulse,
                wheel.raycast.contact_point.sub(state.world.origin),
            );
        }
        self.update_friction(chassis, step);
        let result = chassis.snapshot();
        for wheel in &mut self.wheels {
            if wheel.raycast.in_contact {
                let normal = wheel.raycast.contact_normal;
                let tangent = forward.sub(normal.scale(forward.dot(normal)));
                let velocity =
                    velocity_at(&result, wheel.raycast.hard_point.sub(state.world.origin));
                wheel.delta_rotation = tangent.dot(velocity) * step / wheel.config.radius;
            }
            wheel.rotation += wheel.delta_rotation;
            wheel.delta_rotation *= 0.99;
        }
    }

    /// Update the solver's registered chassis, preserving handle validation.
    pub fn update_action(
        &mut self,
        objects: &mut WorldObjects,
        chassis: BodyHandle,
        rays: &mut dyn VehicleRaycaster,
        step: f32,
    ) -> Result<(), InvalidArgument> {
        let index = objects.index(chassis)?;
        self.update_vehicle(&mut objects.solver_parts().0[index], rays, step);
        Ok(())
    }

    pub fn debug_draw(&self, mut draw_line: impl FnMut(Vec3, Vec3, Vec3)) {
        for wheel in &self.wheels {
            let color = if wheel.raycast.in_contact {
                Vec3([0.0, 0.0, 255.0])
            } else {
                Vec3([255.0, 0.0, 255.0])
            };
            let position = wheel.world.origin;
            let axle = column(wheel.world.basis, self.axes[0]);
            draw_line(position, position.add(axle), color);
            draw_line(position, wheel.raycast.contact_point, color);
        }
    }
}
