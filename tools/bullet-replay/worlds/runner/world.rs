//! DBVT を用いる公開衝突 API と動力学 API の共通コーパス。
use crate::core::dbvt::{Aabb, DbvtPolicy};
use crate::core::discrete_collision_world::DiscreteCollisionWorld;
use crate::core::discrete_dynamics_world::{DiscreteDynamicsWorld, DynamicsEvent};
use crate::core::islands::SolverEvent;
use crate::core::math::Vec3;
use crate::{
    activation, body, contacts, float, joint, number, observer, pose, scalar, transform, vec3,
    vector,
};
use std::io::{self, BufRead};
use std::str::SplitWhitespace;

enum World {
    Collision(DiscreteCollisionWorld),
    Dynamics(DiscreteDynamicsWorld),
}

impl World {
    fn collision(&mut self) -> &mut DiscreteCollisionWorld {
        match self {
            World::Collision(c) => c,
            World::Dynamics(d) => d.fixture_collision(),
        }
    }

    fn dynamics(&mut self) -> &mut DiscreteDynamicsWorld {
        let World::Dynamics(world) = self else {
            panic!("dynamics operation in discrete world");
        };
        world
    }
}

fn bind(w: &mut DiscreteCollisionWorld, words: &mut SplitWhitespace<'_>) {
    let mut ranks = [Vec::new(), Vec::new()];
    let mut frees = [None; 2];
    for t in 0..2 {
        for _ in 0..number(words) {
            let owner: i64 = words.next().unwrap().parse().unwrap();
            let rank = number(words);
            let volume = Aabb {
                min: vec3(words),
                max: vec3(words),
            };
            ranks[t].push((usize::try_from(owner).ok(), volume, rank));
        }
        let free = number(words);
        frees[t] = (free != 0).then_some(free);
    }
    w.fixture_bind([(&ranks[0], frees[0]), (&ranks[1], frees[1])]);
}

fn event(row: usize, event: DynamicsEvent<'_>) {
    match event {
        DynamicsEvent::Clock(s) => {
            print!("K {row} {} {}", s.requested, s.executed);
            scalar(s.dt);
            scalar(s.remainder);
            println!();
        }
        DynamicsEvent::Solver(SolverEvent::Prepare {
            num_bodies,
            num_manifolds,
        }) => {
            println!("Y {row} P {num_bodies} {num_manifolds}");
        }
        DynamicsEvent::Solver(SolverEvent::AllSolved) => println!("Y {row} A"),
        DynamicsEvent::Solver(SolverEvent::SolveGroup {
            island,
            constraints,
        }) => {
            print!("Y {row} G {}", island.island_id);
            for ids in [island.bodies, island.manifolds, constraints] {
                print!(" {}", ids.len());
                for i in ids {
                    print!(" {i}");
                }
            }
            println!();
        }
        DynamicsEvent::Workspace { live, capacity } => println!("V {row} {live} {capacity}"),
    }
}

fn snapshot(world: Option<&World>, row: usize, op: &str, returned: i32) {
    let (w, state_hash) = match world {
        None => {
            println!("O {row} {op} 0 0 0 1");
            return;
        }
        Some(World::Collision(c)) => (c, None),
        Some(World::Dynamics(d)) => (d.collision(), Some(d.state_hash())),
    };
    let bp = w.broadphase();
    println!(
        "O {row} {op} {} {} {} {}",
        w.objects().bodies().len(),
        bp.pairs().len(),
        w.manifolds().len(),
        u8::from(w.fixture_force_all())
    );
    if let Some(hash) = state_hash {
        println!("R {row} {returned} {hash}");
    }
    let leaves = bp.observation().leaves;
    for (i, b) in w.objects().bodies().iter().enumerate() {
        let key = w.fixture_proxy(i);
        let state = bp.states()[key.0 as usize];
        let data = &w.objects().data()[i];
        let object = &w.objects().objects()[i];
        print!(
            "B {row} {i} {} {} {} {} {} {}",
            data.collision_flags,
            object.activation.state as i32,
            state.uid,
            state.group,
            state.mask,
            bp.owner(key)
        );
        let s = b.snapshot();
        transform(s.world);
        transform(s.interpolation_world);
        transform(data.motion.get_world_transform());
        let leaf = leaves.iter().find(|leaf| leaf.0 == key).unwrap().2;
        for a in [bp.aabb(key), leaf] {
            vector(a.min);
            vector(a.max);
        }
        println!();
        if state_hash.is_some() {
            print!("W {row} {i} {} {}", object.island_tag, object.companion_id);
            scalar(s.inverse_mass);
            vector(s.inverse_inertia_local);
            for v in s.inverse_inertia_world.0 {
                vector(Vec3(v));
            }
            for v in [
                s.linear_velocity,
                s.angular_velocity,
                s.interpolation_linear_velocity,
                s.interpolation_angular_velocity,
                s.gravity_acceleration,
                s.total_force,
                s.total_torque,
            ] {
                vector(v);
            }
            scalar(object.activation.deactivation_time);
            scalar(object.hit_fraction);
            println!();
        }
    }
    for (i, p) in bp.pairs().iter().enumerate() {
        println!(
            "P {row} {i} {} {} {}",
            bp.owner(p.proxies[0]),
            bp.owner(p.proxies[1]),
            p.algorithm
                .map(|key| observer::algorithm(key.0))
                .unwrap_or(0)
        );
    }
    contacts(row, w.manifolds());
}

pub fn run(policy: DbvtPolicy, dynamics: bool) {
    let mut world: Option<World> = None;
    let mut handles = Vec::new();
    let mut row = 0;
    let mut returned = -1;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut words = line.split_whitespace();
        let op = words.next().unwrap();
        if op == "BIND" {
            bind(world.as_mut().unwrap().collision(), &mut words);
            assert!(words.next().is_none());
            continue;
        }
        observer::row(row);
        if op == "H" {
            assert!(world.is_none());
            let (_name, _scope) = (words.next().unwrap(), words.next().unwrap());
            world = Some(if dynamics {
                World::Dynamics(DiscreteDynamicsWorld::public(policy))
            } else {
                World::Collision(DiscreteCollisionWorld::public(policy))
            });
            handles.clear();
            returned = -1;
        } else if op == "X" {
            drop(world.take().unwrap());
            observer::empty();
        } else {
            let w = world.as_mut().unwrap();
            // C、T、J は各 API が公開した入口を通す。衝突側への直接入力は旧検査と同じ範囲。
            match op {
                "C" => {
                    let (desc, _) = body(&mut words, false);
                    handles.push(
                        match w {
                            World::Collision(c) => c.create_body(desc),
                            World::Dynamics(d) => d.create_body(desc),
                        }
                        .unwrap(),
                    );
                }
                "J" => {
                    let bodies = std::array::from_fn(|_| handles[number(&mut words)]);
                    let desc = joint(bodies, number(&mut words) != 0, false);
                    match w {
                        World::Collision(c) => c.create_joint(desc),
                        World::Dynamics(d) => d.create_joint(desc),
                    }
                    .unwrap();
                }
                "T" => {
                    let handle = handles[number(&mut words)];
                    let pose = pose(&mut words);
                    match w {
                        World::Collision(c) => c.set_public_transform(handle, pose),
                        World::Dynamics(d) => d.set_public_transform(handle, pose),
                    }
                    .unwrap();
                }
                "N" => {
                    let dt = float(&mut words);
                    let maximum = number(&mut words) as i32;
                    let fixed = float(&mut words);
                    returned = w
                        .dynamics()
                        .step_simulation(dt, maximum, fixed, |e| event(row, e))
                        .unwrap();
                }
                "G" => w.dynamics().set_gravity(vec3(&mut words)).unwrap(),
                "L" | "FRC" => {
                    let i = number(&mut words);
                    let (bodies, ..) = w.dynamics().fixture_collision().dynamics_parts();
                    if op == "L" {
                        bodies[i].set_linear_velocity(vec3(&mut words));
                        bodies[i].set_angular_velocity(vec3(&mut words));
                    } else {
                        bodies[i].add_force(vec3(&mut words));
                        bodies[i].add_torque(vec3(&mut words));
                    }
                }
                "D" => w.collision().perform_discrete_collision_detection(),
                "U" => w.collision().update_aabbs(),
                "F" => w
                    .collision()
                    .set_force_update_all_aabbs(number(&mut words) != 0),
                "S" => w
                    .collision()
                    .update_single_aabb(handles[number(&mut words)])
                    .unwrap(),
                "A" => w
                    .collision()
                    .fixture_activation(number(&mut words), activation(&mut words)),
                "I" => w
                    .collision()
                    .fixture_flags(number(&mut words), words.next().unwrap().parse().unwrap()),
                "V" => w.collision().fixture_transform(
                    number(&mut words),
                    words.next().unwrap(),
                    pose(&mut words).transform(),
                ),
                _ => panic!("unknown command {op}"),
            }
        }
        assert!(words.next().is_none());
        snapshot(world.as_ref(), row, op, returned);
        row += 1;
    }
    assert!(world.is_none());
    println!("Z {row}");
}
