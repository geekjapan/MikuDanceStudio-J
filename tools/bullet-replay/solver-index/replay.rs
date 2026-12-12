#![forbid(unsafe_code)]

#[allow(dead_code)]
mod core;

use core::activation::ActivationState;
use core::dbvt::DbvtPolicy;
use core::discrete_collision_world::DiscreteCollisionWorld;
use core::discrete_dynamics_world::{DynamicsCollision, DynamicsState};
use core::math::{Quat, Vec3};
use core::time::StepClock;
use core::world_objects::{BodyDesc, Pose};
use std::cell::Cell;

const DT: f32 = 1.0 / 60.0;
const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

thread_local! {
    static IDS: Cell<[usize; 3]> = const { Cell::new([0, 1, 2]) };
    static GROUP: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

#[cfg(observe)]
mod observe;

fn words(v: Vec3) -> String {
    let [x, y, z] = v.0.map(f32::to_bits);
    format!("{x:08x},{y:08x},{z:08x}")
}

fn body(kind: usize, id: usize) -> BodyDesc {
    let platform = id == 0;
    let fixed = platform && kind == 1;
    let shape_params = if platform {
        [5.0, 0.5, 1.0, 0.0]
    } else {
        [0.5, 0.0, 0.0, 0.0]
    };
    BodyDesc {
        shape_kind: if platform { 1 } else { 0 },
        shape_params,
        mass: if fixed { 0.0 } else { 1.0 },
        pose: Pose {
            position: [Vec3::ZERO, Vec3([-2.0, 0.9, 0.0]), Vec3([2.0, 0.9, 0.0])][id],
            rotation: Quat([0.0, 0.0, 0.0, 1.0]),
        },
        kinematic: fixed,
        linear_damping: 0.0,
        angular_damping: 0.0,
        restitution: 0.0,
        friction: 0.0,
        filter: (platform && kind == 0).then_some([2, -3]),
    }
}

fn scene(kind: usize, order: [usize; 3], count: usize, policy: DbvtPolicy) {
    let mut world = DiscreteCollisionWorld::public(policy);
    let mut state = DynamicsState::default();
    let mut clock = StepClock::new();
    let mut indices = [0; 3];
    let mut ids = [0; 3];
    world
        .objects_mut()
        .set_gravity(Vec3([0.0, -10.0, 0.0]))
        .unwrap();
    for id in order.into_iter().filter(|id| *id <= count) {
        let handle = world.create_body(body(kind, id)).unwrap();
        let objects = world.objects_mut();
        let i = objects.index(handle).unwrap();
        indices[id] = i;
        ids[i] = id;
        // 公開 API の kinematic 指定は質量をゼロにする。旧検査の質量 1 の台は生成後に切り替える。
        if kind == 0 && id == 0 {
            objects.set_kinematic(handle, true).unwrap();
            objects.solver_parts().0[i].set_gravity(Vec3::ZERO);
        }
        objects.solver_parts().1[i]
            .activation
            .set_activation_state(ActivationState::DisableDeactivation);
    }
    IDS.set(ids);
    let [a, b, c] = order;
    let name = format!("k{kind}-o{a}{b}{c}-n{count}");
    println!("case {name}");
    #[cfg(observe)]
    eprintln!("case {name}");
    println!(
        "input kind={kind} order={a}{b}{c} count={count} steps=2 dt={:08x} scalar_bytes={}",
        DT.to_bits(),
        size_of::<f32>()
    );
    for (id, &i) in indices.iter().enumerate().take(count + 1) {
        let o = world.objects();
        let s = o.bodies()[i].snapshot();
        println!(
            "body_input id={id} mass={:08x} flags={} activation={} position={} invinertia={} friction={:08x}",
            body(kind, id).mass.to_bits(),
            o.data()[i].collision_flags,
            o.objects()[i].activation.state as i32,
            words(s.world.origin),
            words(s.inverse_inertia_local),
            o.bodies()[i].contact_body().friction.to_bits()
        );
    }
    for step in 0..2 {
        GROUP.set((step, 0));
        let tick = clock.advance(DT, 0, DT).unwrap();
        assert_eq!(state.step(&mut world, tick, |_| {}).unwrap(), 1);
        for (id, &i) in indices.iter().enumerate().take(count + 1) {
            let o = world.objects();
            let meta = &o.objects()[i];
            let s = o.bodies()[i].snapshot();
            print!(
                "state {step} {id} {} {}",
                meta.island_tag, meta.companion_id
            );
            for f in s.linear_velocity.0.into_iter().chain(s.angular_velocity.0) {
                print!(" {:08x}", f.to_bits());
            }
            println!();
        }
    }
}

fn main() {
    let policy = match std::env::args().nth(1).as_deref() {
        Some("sse") => DbvtPolicy::MmdWin64Sse,
        Some("generic") => DbvtPolicy::GenericReference,
        _ => panic!("sse または generic を指定してください"),
    };
    for kind in 0..3 {
        for order in ORDERS {
            for count in 1..=2 {
                scene(kind, order, count, policy);
            }
        }
    }
}
