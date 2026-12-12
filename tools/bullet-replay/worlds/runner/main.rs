//! 4 つの旧検査と同じ命令を現在の mds-bullet のコアに入力する。
#![forbid(unsafe_code)]
#![allow(dead_code)]

mod broadphase;
mod core;
mod mmd;
mod observer;
mod world;

use crate::core::activation::ActivationState;
use crate::core::dbvt::DbvtPolicy;
use crate::core::dispatcher::DispatcherManifold;
use crate::core::math::{Quat, Transform, Vec3};
use crate::core::world_objects::{BodyDesc, BodyHandle, JointDesc, Pose};
use std::str::SplitWhitespace;

fn scalar(value: f32) {
    print!(" {:08x}", value.to_bits());
}

fn vector(value: Vec3) {
    for v in value.0 {
        scalar(v);
    }
}

fn transform(value: Transform) {
    for row in value.basis.0 {
        vector(Vec3(row));
    }
    vector(value.origin);
}

// 単精度値は桁丸めを挟まず旧版の 8 桁のビット列から読み取る。
fn float(words: &mut SplitWhitespace<'_>) -> f32 {
    f32::from_bits(u32::from_str_radix(words.next().unwrap(), 16).unwrap())
}

fn number(words: &mut SplitWhitespace<'_>) -> usize {
    words.next().unwrap().parse().unwrap()
}

fn vec3(words: &mut SplitWhitespace<'_>) -> Vec3 {
    Vec3(std::array::from_fn(|_| float(words)))
}

fn pose(words: &mut SplitWhitespace<'_>) -> Pose {
    Pose {
        position: vec3(words),
        rotation: Quat(std::array::from_fn(|_| float(words))),
    }
}

fn activation(words: &mut SplitWhitespace<'_>) -> ActivationState {
    match number(words) {
        0 => ActivationState::Moving,
        1 => ActivationState::Active,
        2 => ActivationState::IslandSleeping,
        3 => ActivationState::WantsDeactivation,
        4 => ActivationState::DisableDeactivation,
        5 => ActivationState::DisableSimulation,
        _ => panic!("activation"),
    }
}

fn body(words: &mut SplitWhitespace<'_>, mmd: bool) -> (BodyDesc, i32) {
    let shape_kind = number(words) as i32;
    let mass = float(words);
    // 公開 API では kinematic の真偽、MMD では生成モードそのものを渡す。
    let mode = number(words) as i32;
    let filter = Some(std::array::from_fn(|_| {
        words.next().unwrap().parse().unwrap()
    }));
    let shape_params = std::array::from_fn(|_| float(words));
    let desc = BodyDesc {
        shape_kind,
        shape_params,
        mass,
        pose: pose(words),
        kinematic: !mmd && mode != 0,
        linear_damping: 0.0,
        angular_damping: 0.0,
        restitution: if mmd { 0.25 } else { 0.0 },
        friction: 0.5,
        filter,
    };
    (desc, mode)
}

fn joint(bodies: [BodyHandle; 2], disable_collisions: bool, spring: bool) -> JointDesc {
    let identity = Pose {
        position: Vec3::ZERO,
        rotation: Quat([0.0, 0.0, 0.0, 1.0]),
    };
    JointDesc {
        bodies,
        frames: [identity; 2],
        linear_lower: Vec3::ZERO,
        linear_upper: Vec3::ZERO,
        angular_lower: Vec3::ZERO,
        angular_upper: Vec3::ZERO,
        spring_enabled: [spring; 6],
        spring_stiffness: [if spring { 2.0 } else { 0.0 }; 6],
        use_linear_reference_frame_a: false,
        disable_collisions,
    }
}

fn contacts(row: usize, manifolds: &[DispatcherManifold]) {
    for (i, m) in manifolds.iter().enumerate() {
        print!(
            "M {row} {i} {} {} {} {}",
            observer::manifold(m.owner().0),
            observer::algorithm(m.owner().0),
            m.bodies[0],
            m.bodies[1]
        );
        scalar(m.processing_threshold);
        scalar(m.manifold.contact_breaking_threshold());
        println!(" {}", m.manifold.contacts().len());
        for (j, p) in m.manifold.contacts().iter().enumerate() {
            print!("Q {row} {i} {j}");
            for v in [p.local_a, p.local_b, p.world_a, p.world_b, p.normal_on_b] {
                vector(v);
            }
            for v in [
                p.distance,
                p.combined_friction,
                p.combined_restitution,
                p.applied_impulse,
                p.lateral_impulses[0],
                p.lateral_impulses[1],
            ] {
                scalar(v);
            }
            print!(" {} {}", p.lifetime, u8::from(p.lateral_initialized));
            if p.lateral_initialized {
                for v in p.lateral_directions {
                    vector(v);
                }
            }
            println!();
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let suite = args.next().unwrap();
    let policy = match args.next().as_deref() {
        Some("generic-reference") => DbvtPolicy::GenericReference,
        Some("mmd-win64-sse") => DbvtPolicy::MmdWin64Sse,
        _ => panic!("DBVT policy"),
    };
    assert!(args.next().is_none());
    match suite.as_str() {
        "dbvt-broadphase" => broadphase::run(policy),
        "discrete-world" => world::run(policy, false),
        "dynamics-world" => world::run(policy, true),
        "mmd-collision" => mmd::run(),
        _ => panic!("suite"),
    }
}
