//! Rust と固定版 C++ の両方に渡す操作列。出力は呼び出し順の little-endian f32。
pub const FIXED: f32 = 1.0 / 60.0;
pub const SIZE: [f32; 3] = [0.5, 0.75, 0.625];
pub const ROTATION: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub trait World {
    fn add_body(&mut self, shape: i32, origin: [f32; 3], mode: i32);
    fn add_joint(&mut self, a: usize, b: usize, uid: i32);
    fn kinematic(&mut self, body: usize, on: bool);
    fn motion(&mut self, body: usize, matrix: [f32; 16]);
    fn gravity(&mut self, acceleration: [f32; 3]);
    fn floor(&mut self, on: bool);
    fn reseat(&mut self, body: usize, matrix: [f32; 16]);
    fn step(&mut self, dt: f32);
    fn matrix(&self, body: usize) -> [f32; 16];
    fn pose(&self, body: usize) -> ([f32; 3], [f32; 4]);
}

#[derive(Clone, Copy)]
pub enum Case {
    Contacts,
    JointAndGround,
    KinematicFloor,
    SharedKinematic,
    BasisPose,
}

impl Case {
    pub fn filename(self) -> &'static str {
        match self {
            Self::Contacts => "contacts.bin",
            Self::JointAndGround => "joint-ground.bin",
            Self::KinematicFloor => "kinematic-floor.bin",
            Self::SharedKinematic => "shared-kinematic.bin",
            Self::BasisPose => "basis-pose.bin",
        }
    }

    pub fn capture(self, world: &mut impl World) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::Contacts => {
                world.add_body(0, [0.0, 4.0, 0.0], 1);
                world.add_body(1, [0.125, 2.0, 0.0], 2);
                world.add_body(2, [2.0, 3.0, 0.0], 1);
                for dt in [0.0, FIXED, -0.02, FIXED, 0.0, 0.5]
                    .into_iter()
                    .chain([FIXED; 120])
                {
                    sample(world, dt, 3, &mut out);
                }
            }
            Self::JointAndGround => {
                world.add_body(0, [0.0, 2.0, 0.0], 0);
                world.add_body(1, [0.25, 0.5, 0.0], 1);
                world.add_joint(0, 1, 0);
                for _ in 0..90 {
                    sample(world, FIXED, 2, &mut out);
                }
            }
            Self::KinematicFloor => {
                world.add_body(1, [0.0, 2.0, 0.0], 1);
                world.kinematic(0, true);
                world.motion(
                    0,
                    [
                        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.125, 2.5,
                        0.25, 1.0,
                    ],
                );
                sample(world, 0.0, 1, &mut out);
                world.kinematic(0, false);
                world.gravity([1.25, -30.0, 0.0]);
                for _ in 1..120 {
                    sample(world, FIXED, 1, &mut out);
                }
                world.floor(false);
                for _ in 120..240 {
                    sample(world, FIXED, 1, &mut out);
                }
                assert!(world.matrix(0)[13] < -10.0);
            }
            Self::SharedKinematic => {
                for origin in [[0.0, 4.0, 0.0], [-2.0, 3.0, 0.0], [2.0, 3.0, 0.0]] {
                    world.add_body(0, origin, 1);
                }
                world.kinematic(0, true);
                world.add_joint(1, 0, 0);
                world.add_joint(2, 0, 1);
                for _ in 0..90 {
                    sample(world, FIXED, 3, &mut out);
                }
                world.kinematic(0, false);
                for _ in 0..90 {
                    sample(world, FIXED, 3, &mut out);
                }
            }
            Self::BasisPose => {
                world.add_body(1, [0.0; 3], 1);
                for [x, y, z] in [
                    [1.0, 1.0, 1.0],
                    [1.0, -1.0, -1.0],
                    [-1.0, 1.0, -1.0],
                    [-1.0, -1.0, 1.0],
                ] {
                    world.reseat(
                        0,
                        [
                            x, 0.125, 0.25, 0.0, -0.25, y, 0.375, 0.0, 0.5, -0.625, z, 0.0, -0.0,
                            4.0, -5.0, 1.0,
                        ],
                    );
                    let (origin, rotation) = world.pose(0);
                    out.extend(
                        origin
                            .into_iter()
                            .chain(rotation)
                            .flat_map(f32::to_le_bytes),
                    );
                }
            }
        }
        out
    }
}

fn sample(world: &mut impl World, dt: f32, bodies: usize, out: &mut Vec<u8>) {
    world.step(dt);
    for i in 0..bodies {
        out.extend(world.matrix(i).into_iter().flat_map(f32::to_le_bytes));
    }
}
