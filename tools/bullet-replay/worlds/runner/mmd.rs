//! MMD 固有の床を 0 番に持つ AxisSweep32 ワールドの記録。
use crate::core::mmd_collision_world::MmdCollisionWorld;
use crate::{
    activation, body, contacts, joint, number, observer, pose, scalar, transform, vec3, vector,
};
use std::io::{self, BufRead};

fn snapshot(w: Option<&MmdCollisionWorld>, row: usize, op: &str) {
    let Some(w) = w else {
        println!("O {row} {op} 0 0 0");
        return;
    };
    let sweep = w.fixture_sweep();
    println!(
        "O {row} {op} {} {} {}",
        w.objects().bodies().len(),
        sweep.pairs().len(),
        w.manifolds().len()
    );
    for (i, b) in w.objects().bodies().iter().enumerate() {
        let key = w.fixture_proxy(i);
        let state = sweep.states()[key.0 as usize];
        let data = &w.objects().data()[i];
        let handle = sweep.handle(key).unwrap();
        print!(
            "B {row} {i} {} {} {} {} {} {}",
            data.collision_flags,
            w.objects().objects()[i].activation.state as i32,
            state.uid,
            state.group,
            state.mask,
            handle.owner
        );
        let s = b.snapshot();
        transform(s.world);
        transform(s.interpolation_world);
        transform(data.motion.get_world_transform());
        scalar(s.inverse_mass);
        scalar(b.contact_body().friction);
        scalar(b.contact_body().restitution);
        for v in [
            s.linear_velocity,
            s.angular_velocity,
            s.interpolation_linear_velocity,
            s.interpolation_angular_velocity,
        ] {
            vector(v);
        }
        for edge in handle.min_edges.into_iter().chain(handle.max_edges) {
            print!(" {edge}");
        }
        println!();
    }
    for (axis, edges) in sweep.edges().iter().enumerate() {
        print!("S {row} {axis} {}", edges.len());
        for edge in edges {
            print!(" {} {}", edge.pos, edge.handle);
        }
        println!();
    }
    for (i, p) in sweep.pairs().iter().enumerate() {
        println!(
            "P {row} {i} {} {} {} {} {}",
            p.proxies[0].0,
            p.proxies[1].0,
            sweep.handle(p.proxies[0]).unwrap().owner,
            sweep.handle(p.proxies[1]).unwrap().owner,
            p.algorithm
                .map(|key| observer::algorithm(key.0))
                .unwrap_or(0)
        );
    }
    contacts(row, w.manifolds());
    for (i, j) in w.objects().joints().iter().enumerate() {
        let data = w.objects().joint_data()[i];
        print!(
            "J {row} {i} {} {} {}",
            data.mmd_uid.unwrap_or(i32::MIN),
            u8::from(data.use_linear_reference_frame_a),
            u8::from(data.disable_collisions)
        );
        for spring in j.state.springs {
            print!(" {}", u8::from(spring.enabled));
            scalar(spring.stiffness);
            scalar(spring.equilibrium);
        }
        println!();
    }
}
pub fn run() {
    let mut world = None;
    let mut handles = Vec::new();
    let mut row = 0;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut words = line.split_whitespace();
        let op = words.next().unwrap();
        observer::row(row);
        if op == "H" {
            assert!(world.is_none());
            let (_name, _scope) = (words.next().unwrap(), words.next().unwrap());
            world = Some(MmdCollisionWorld::new());
            handles.clear();
        } else if op == "X" {
            drop(world.take().unwrap());
            observer::empty();
        } else {
            let w = world.as_mut().unwrap();
            // ユーザー剛体のハンドル配列には 0 番の床を含めない。
            match op {
                "C" => {
                    let (desc, mode) = body(&mut words, true);
                    handles.push(w.create_body(desc, mode).unwrap());
                }
                "J" => {
                    let bodies = std::array::from_fn(|_| handles[number(&mut words) - 1]);
                    let uid = words.next().unwrap().parse().unwrap();
                    let spring = number(&mut words) != 0;
                    w.create_joint(joint(bodies, true, spring), uid).unwrap();
                }
                "D" => w.perform_discrete_collision_detection(),
                "U" => w.update_aabbs(),
                "F" => w.set_floor(number(&mut words) != 0).unwrap(),
                "S" => w
                    .update_single_aabb(handles[number(&mut words) - 1])
                    .unwrap(),
                "A" => w.fixture_activation(number(&mut words), activation(&mut words)),
                "K" => w
                    .set_kinematic(handles[number(&mut words) - 1], number(&mut words) != 0)
                    .unwrap(),
                "M" | "R" => {
                    let handle = handles[number(&mut words) - 1];
                    let t = pose(&mut words).transform();
                    if op == "M" {
                        w.set_motion_state(handle, t).unwrap();
                    } else {
                        w.reseat(handle, t).unwrap();
                    }
                }
                "O" => w
                    .stop_at(handles[number(&mut words) - 1], vec3(&mut words))
                    .unwrap(),
                "V" => w.fixture_velocities(number(&mut words), vec3(&mut words), vec3(&mut words)),
                "W" => w.fixture_warmstart(),
                _ => panic!("unknown command {op}"),
            }
        }
        assert!(words.next().is_none());
        snapshot(world.as_ref(), row, op);
        row += 1;
    }
    assert!(world.is_none());
    println!("Z {row}");
}
