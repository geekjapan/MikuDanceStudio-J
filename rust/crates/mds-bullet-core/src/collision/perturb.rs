//! Altered Rust translation of btConvexSeparatingDistanceUtil and btPerturbedContactResult.
//! See mds-bullet/src/core/mod.rs for the retained zlib notice.
use super::{CollisionShape, Contacts};
use crate::{
    contact::plane_space,
    gjk_pair::Contact,
    math::{Basis, Quat, Transform, Vec3},
    narrowphase::{both_2d, convex_query, Collider, Solver},
    simplex::VoronoiSimplexSolver,
    util::quaternion_velocity,
};

/// 二物体の接近速度と回転が取り得る最大変位を分離距離から差し引く。
pub struct SeparatingDistance {
    radii: [f32; 2],
    axis: Vec3,
    distance: f32,
    positions: [Vec3; 2],
    orientations: [Quat; 2],
}

impl SeparatingDistance {
    pub fn new(radii: [f32; 2]) -> Self {
        Self {
            radii,
            axis: Vec3::ZERO,
            distance: 0.,
            positions: [Vec3::ZERO; 2],
            orientations: [Quat::IDENTITY; 2],
        }
    }
    pub fn distance(&self) -> f32 {
        self.distance
    }
    pub fn init(&mut self, axis: Vec3, distance: f32, world: [Transform; 2]) {
        self.distance = distance;
        if distance > 0. {
            self.axis = axis;
            self.positions = world.map(|t| t.origin);
            self.orientations = world.map(|t| t.basis.rotation());
        }
    }
    pub fn update(&mut self, world: [Transform; 2]) -> f32 {
        let positions = world.map(|t| t.origin);
        let orientations = world.map(|t| t.basis.rotation());
        if self.distance > 0. {
            let [(a, wa), (b, wb)] = [0usize, 1].map(|i| {
                quaternion_velocity(
                    [self.positions[i], positions[i]],
                    [self.orientations[i], orientations[i]],
                    1.,
                )
            });
            let angular = wa.length() * self.radii[0] + wb.length() * self.radii[1];
            let approach = b.sub(a).dot(self.axis).max(0.);
            self.distance -= angular + approach;
        }
        self.positions = positions;
        self.orientations = orientations;
        self.distance
    }
}

/// 旧版の既定は GJK 一回。大きさが極端に異なる組では距離の精度が下がるため
/// 分離距離の再利用は conservative_threshold に加算量を明示した場合だけ行う。
#[derive(Clone, Copy, Debug)]
pub struct ConvexContacts {
    /// 初回判定後、接触点数が minimum 未満の場合に追加する GJK の回数。
    /// 旧版で摂動軸が未初期化になる場合も、初回の有効な接触法線を使う。
    pub iterations: usize,
    pub minimum: usize,
    pub conservative_threshold: Option<f32>,
}
impl Default for ConvexContacts {
    fn default() -> Self {
        Self {
            iterations: 0,
            minimum: 3,
            conservative_threshold: None,
        }
    }
}

pub(super) struct ConvexState<'a> {
    pub config: ConvexContacts,
    pub solver: Solver,
    pub simplex: &'a mut VoronoiSimplexSolver,
    pub separation: &'a mut Option<Box<SeparatingDistance>>,
}

impl ConvexState<'_> {
    pub fn process(
        self,
        shapes: [Collider<'_>; 2],
        world: [Transform; 2],
        cache: &mut Contacts,
        mut add: impl FnMut(&mut Contacts, Contact),
    ) {
        let config = if both_2d(shapes) {
            ConvexContacts::default()
        } else {
            self.config
        };
        let radii = || shapes.map(|s| CollisionShape::Convex(s).angular_motion_disc());
        let limit = if config.conservative_threshold.is_some() {
            if self
                .separation
                .as_mut()
                .is_some_and(|s| s.update(world) > 0.)
            {
                return;
            }
            None
        } else {
            *self.separation = None;
            Some(cache.contact_breaking_threshold())
        };
        let mut query = |world| convex_query(shapes, world, limit, self.solver, self.simplex);
        let mut result = query(world);
        let Some(hit) = result.contact else {
            return;
        };
        add(cache, hit);
        let distance = result.cached_distance;
        if config.iterations > 0
            && cache.contacts().len() < config.minimum
            && result.cached_axis.length2() > f32::EPSILON * f32::EPSILON
        {
            // 非分離時は C++ の回転軸が未初期化なので GJK が返した有効な法線を使う。
            let normal = result.cached_axis.normalize();
            let r = radii();
            let index = usize::from(r[0] >= r[1]);
            let angle = (0.02 / r[index]).min(0.125 * std::f32::consts::PI);
            let perturb = Quat::from_axis_angle(plane_space(normal), angle);
            let step = std::f32::consts::TAU / config.iterations as f32;
            for i in 0..config.iterations {
                let rotation = Quat::from_axis_angle(normal, i as f32 * step);
                let change = rotation.inverse().multiply(perturb).multiply(rotation);
                let mut moved = world;
                moved[index].basis = Basis::from_rotation(change).multiply(world[index].basis);
                result = query(moved);
                if let Some(contact) = result.contact {
                    let restore = world[index].multiply(moved[index].inverse());
                    add(cache, project(contact, restore, index == 0));
                }
            }
        }
        if let Some(bias) = config.conservative_threshold {
            if distance > f32::EPSILON {
                self.separation
                    .get_or_insert_with(|| Box::new(SeparatingDistance::new(radii())))
                    .init(result.cached_axis, distance + bias, world);
            }
        }
    }
}

fn project(hit: Contact, restore: Transform, perturb_a: bool) -> Contact {
    let normal = hit.normal_on_b;
    let end = hit.point_on_b.add(normal.scale(hit.distance));
    let (point_on_b, distance) = if perturb_a {
        let end = restore.apply(end);
        let depth = end.sub(hit.point_on_b).dot(normal);
        (end.add(normal.scale(depth)), depth)
    } else {
        let start = restore.apply(hit.point_on_b);
        (start, end.sub(start).dot(normal))
    };
    Contact {
        normal_on_b: normal,
        point_on_b,
        distance,
    }
}
