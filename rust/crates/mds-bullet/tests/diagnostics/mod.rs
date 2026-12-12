use crate::core::body::RigidBody;
use crate::core::dbvt::DbvtPolicy;
use crate::core::discrete_collision_world::DiscreteCollisionWorld;
use crate::core::discrete_dynamics_world::DynamicsCollision;
use crate::core::islands::{IslandConstraint, SimulationIslands, SolverEvent};
use crate::core::joint_coordinates::calculate_coordinates;
use crate::core::joint_rows::{generate_rows, JointBodySnapshot, JointState, JointStep, Spring};
use crate::core::math::{Quat, Transform, Vec3};
use crate::core::solver::{
    GroupSelection, GroupSolver, Phase, RowKind, SolveEvent, SolverMode, SolverWorkspace,
};
use crate::core::world_objects::{BodyDesc, JointDesc, Pose};
use std::fmt::Write;

const DT: f32 = 1.0 / 60.0;
const ITERATIONS: u32 = 7;
// The fixture registers the ground, A, then B. Solver slot zero has no body.
const IDS: [i32; 3] = [3456789, 1234567, 2345678];
const FRAME: Pose = Pose {
    position: Vec3::ZERO,
    rotation: Quat([0.0, 0.0, 0.0, 1.0]),
};

fn scene() -> DiscreteCollisionWorld {
    let mut world = DiscreteCollisionWorld::public(DbvtPolicy::GenericReference);
    let sphere = BodyDesc {
        shape_kind: 0,
        shape_params: [0.75, 0.0, 0.0, 0.0],
        mass: 1.0,
        pose: FRAME,
        kinematic: false,
        linear_damping: 0.0,
        angular_damping: 0.0,
        restitution: 0.0,
        friction: 0.5,
        filter: None,
    };
    world
        .create_body(BodyDesc {
            shape_kind: 1,
            shape_params: [10.0, 0.5, 10.0, 0.0],
            mass: 0.0,
            pose: Pose {
                position: Vec3([0.0, -0.5, 0.0]),
                ..FRAME
            },
            ..sphere
        })
        .unwrap();
    let pair = [-0.6, 0.6].map(|x| {
        world
            .create_body(BodyDesc {
                pose: Pose {
                    position: Vec3([x, 0.7, 0.0]),
                    ..FRAME
                },
                ..sphere
            })
            .unwrap()
    });
    world
        .create_joint(JointDesc {
            bodies: pair,
            frames: [FRAME; 2],
            linear_lower: Vec3([-2.0; 3]),
            linear_upper: Vec3([2.0; 3]),
            angular_lower: Vec3([1.0; 3]),
            angular_upper: Vec3([-1.0; 3]),
            spring_enabled: [true; 6],
            spring_stiffness: std::array::from_fn(|i| 3.7 + i as f32),
            use_linear_reference_frame_a: true,
            disable_collisions: false,
        })
        .unwrap();
    let (bodies, _, joints) = world.objects_mut().solver_parts();
    bodies[1].set_linear_velocity(Vec3([-0.25, 0.5, -0.75]));
    bodies[1].set_angular_velocity(Vec3([0.125, -0.375, 0.625]));
    bodies[2].set_linear_velocity(Vec3([0.875, -1.125, 1.375]));
    bodies[2].set_angular_velocity(Vec3([-1.625, 1.875, -2.125]));
    let [a, b] = joints[0].bodies.map(|i| bodies[i].snapshot().world);
    let c = calculate_coordinates(a, b, Transform::IDENTITY, Transform::IDENTITY).coordinates;
    for (spring, equilibrium) in joints[0]
        .state
        .springs
        .iter_mut()
        .zip(c.linear_diff.0.into_iter().chain(c.angular_diff.0))
    {
        spring.equilibrium = equilibrium;
        spring.damping = 0.4;
    }
    world
}

fn vector(out: &mut String, v: Vec3) {
    let [x, y, z] = v.0.map(f32::to_bits);
    write!(out, "{x:08X} {y:08X} {z:08X}").unwrap();
}

fn velocities(out: &mut String, uid: i32, pair: [usize; 2], bodies: &[RigidBody]) {
    let [a, b] = pair.map(|i| bodies[i].snapshot());
    write!(out, "vel uid={uid} ba={} bb={}", IDS[pair[0]], IDS[pair[1]]).unwrap();
    for (label, v) in [
        ("Al", a.linear_velocity),
        ("Aa", a.angular_velocity),
        ("Bl", b.linear_velocity),
        ("Bb", b.angular_velocity),
    ] {
        write!(out, " {label}=").unwrap();
        vector(out, v);
    }
    out.push('\n');
}

fn motors(out: &mut String, state: &JointState) {
    for (i, m) in state
        .linear
        .into_iter()
        .chain(state.angular.map(|a| a.motor))
        .enumerate()
    {
        writeln!(
            out,
            "motor {i} {:08X} {:08X}",
            m.target_velocity.to_bits(),
            m.max_motor_force.to_bits()
        )
        .unwrap();
    }
}

fn probe(world: &DiscreteCollisionWorld, out: &mut Output, spring: bool) {
    let objects = world.objects();
    let joint = &objects.joints()[0];
    let mut state = joint.state;
    let equilibrium = [0.13, -0.27, 0.73, -0.37, 0.63, -0.87];
    let stiffness = [2.3, 4.7, 8.9, 16.1, 32.3, 64.7];
    let damping = [0.51, 0.23, 0.77, 0.61, 0.39, 0.83];
    state.springs = std::array::from_fn(|i| Spring {
        enabled: true,
        equilibrium: equilibrium[i],
        stiffness: stiffness[i],
        damping: damping[i],
    });
    let mut c = calculate_coordinates(
        Transform::IDENTITY,
        Transform::IDENTITY,
        Transform::IDENTITY,
        Transform::IDENTITY,
    )
    .coordinates;
    c.linear_diff = Vec3([0.7, -1.3, 2.1]);
    c.angular_diff = Vec3([-0.6, 0.9, -1.7]);
    let snapshots = joint.bodies.map(|i| {
        let b = objects.bodies()[i].snapshot();
        JointBodySnapshot {
            origin: Vec3::ZERO,
            linear_velocity: b.linear_velocity,
            angular_velocity: b.angular_velocity,
        }
    });
    generate_rows(
        c,
        snapshots,
        JointStep {
            fps: 59.94,
            erp: 0.2,
            iterations: ITERATIONS,
        },
        &mut state,
    );
    out.state.push_str("expected_vel ");
    velocities(&mut out.state, 4321, joint.bodies, objects.bodies());
    motors(&mut out.state, &state);
    if spring {
        motors(&mut out.spring, &state);
        velocities(&mut out.spring, 4321, joint.bodies, objects.bodies());
    }
}

#[derive(Default)]
struct Output {
    state: String,
    spring: String,
    solver: String,
}

fn run(spring: bool, solver: bool) -> Output {
    let mut out = Output::default();
    let mut world = scene();
    probe(&world, &mut out, spring);
    let mut islands = SimulationIslands::default();
    let mut workspace = SolverWorkspace::default();
    for frame in 0..32 {
        world.objects_mut().apply_gravity();
        world.objects_mut().predict_unconstraint_motion(DT);
        world.perform_discrete_collision_detection();
        let (bodies, objects, joints, pairs, manifolds) = world.dynamics_parts();
        let constraints = [IslandConstraint {
            bodies: joints[0].bodies,
        }];
        islands.calculate(objects, pairs, &constraints);
        let views: Vec<_> = manifolds.iter().map(|m| m.island_view()).collect();
        let mut contacts: Vec<_> = manifolds.iter_mut().map(|m| m.contact_view()).collect();
        islands.solve_constraints(objects, &views, &constraints, true, |objects, event| {
            let SolverEvent::SolveGroup {
                island,
                constraints,
            } = event
            else {
                return;
            };
            let selection = GroupSelection {
                bodies: island.bodies,
                joints: constraints,
                manifolds: island.manifolds,
            };
            let mut group = GroupSolver::setup_with_iterations(
                &mut workspace,
                objects,
                bodies,
                joints,
                &mut contacts,
                selection,
                DT,
                SolverMode::Simd,
                ITERATIONS,
            )
            .unwrap();
            if spring {
                let joint = &joints[constraints[0]];
                motors(&mut out.spring, &joint.state);
                velocities(&mut out.spring, 4322, joint.bodies, bodies);
            }
            group
                .iterate(bodies, joints, |g, e| {
                    if !solver {
                        return;
                    }
                    let (kind, iteration, index, ids) = match e {
                        SolveEvent::Obsolete {
                            phase: Phase::Before,
                            iteration,
                            joint,
                            bodies,
                        } => ("joint", iteration, joint, bodies.map(Option::unwrap)),
                        SolveEvent::Row {
                            phase: Phase::Before,
                            kind: RowKind::Normal,
                            iteration,
                            index,
                        } => ("contact", iteration, index, g.normals[index].numeric.bodies),
                        _ => return,
                    };
                    let [a, b] = ids
                        .map(|slot| g.bodies.slot(slot).unwrap().original.map_or(-1, |i| IDS[i]));
                    writeln!(out.solver, "{kind} {iteration} {index} {a} {b}").unwrap();
                })
                .unwrap();
            group.writeback(bodies, &mut contacts);
        });
        let objects = world.objects_mut();
        objects.integrate_transforms(DT);
        objects.update_activation_state(DT, Default::default());
        objects.clear_forces();
        write!(out.state, "state {frame}").unwrap();
        for i in [1, 2, 0] {
            let b = objects.bodies()[i].snapshot();
            for v in b.world.basis.0.map(Vec3).into_iter().chain([
                b.world.origin,
                b.linear_velocity,
                b.angular_velocity,
                b.total_force,
                b.total_torque,
            ]) {
                out.state.push(' ');
                vector(&mut out.state, v);
            }
        }
        out.state.push('\n');
    }
    out
}

fn check_lines(actual: &str, expected: &str) {
    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual.lines().count(), expected.lines().count());
    for (i, (a, b)) in actual
        .split_inclusive('\n')
        .zip(expected.split_inclusive('\n'))
        .enumerate()
    {
        assert_eq!(a, b, "line {}", i + 1);
    }
}

#[test]
fn tracing_preserves_motors_and_all_32_frames() {
    let baseline = run(false, false);
    check_lines(&baseline.state, include_str!("state.txt"));
    assert!(baseline.spring.is_empty() && baseline.solver.is_empty());
    for (spring, solver) in [(true, false), (false, true), (true, true)] {
        let traced = run(spring, solver);
        check_lines(&traced.state, &baseline.state);
        check_lines(
            &traced.spring,
            if spring {
                include_str!("spring.txt")
            } else {
                ""
            },
        );
        check_lines(
            &traced.solver,
            if solver {
                include_str!("solver.txt")
            } else {
                ""
            },
        );
    }
}
