//! Altered Rust translation of Bullet 2.75 btCollisionWorld ray queries,
//! btTriangleRaycastCallback and btSubsimplexConvexCast. See core/mod.rs for the zlib notice.

use crate::axis_sweep::AxisSweep32;
use crate::dbvt::Aabb;
use crate::dbvt_broadphase::DbvtBroadphase;
use crate::discrete_collision_world::DiscreteCollisionWorld;
use crate::math::{Transform, Vec3};
use crate::shape::Shape;
use crate::simplex::VoronoiSimplexSolver;
use crate::world_objects::{BodyHandle, WorldObjects};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit<B = BodyHandle> {
    pub body: B,
    pub point: Vec3,
    pub normal: Vec3,
    pub fraction: f32,
    /// メッシュの部品番号と三角形番号。平面も旧版と同様に 2 三角形で検査する。
    pub triangle: Option<[i32; 2]>,
}

pub type ShapeHit = RayHit<()>;

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub vertices: [Vec3; 3],
    pub part: i32,
    pub index: i32,
}

#[derive(Clone, Copy)]
pub enum RayShape<'a> {
    Primitive(Shape),
    /// 局所座標でマージンを含めた支持点を返す。
    Convex(&'a dyn Fn(Vec3) -> Vec3),
    BvhMesh(&'a crate::mesh::BvhMesh),
    Triangles(&'a [Triangle]),
    Compound(&'a [(Transform, RayShape<'a>)]),
}

#[derive(Clone, Copy)]
pub struct ConvexMotion<'a> {
    pub support: &'a dyn Fn(Vec3) -> Vec3,
    pub from: Transform,
    /// 直線運動中の姿勢は開始時のまま固定する。
    pub to: Vec3,
}

fn interpolate(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    from.scale(1.0 - t).add(to.scale(t))
}

impl ConvexMotion<'_> {
    fn vertex(self, at: Vec3, direction: Vec3) -> Vec3 {
        let basis = self.from.basis;
        basis
            .apply((self.support)(basis.transpose().apply(direction)))
            .add(at)
    }
}

/// 初期位置で重ならない二つの凸形状を直線移動する。point は形状 B 上の接触点。
pub fn subsimplex_convex_cast(
    a: ConvexMotion<'_>,
    b: ConvexMotion<'_>,
    allowed_penetration: f32,
) -> Option<ShapeHit> {
    let mut solver = VoronoiSimplexSolver::default();
    let (mut x, mut y) = (a.from.origin, b.from.origin);
    let relative = a.to.sub(x).sub(b.to.sub(y));
    let mut v = a.vertex(x, relative.negate()).sub(b.vertex(y, relative));
    let mut fraction = 0.0;
    let mut normal = Vec3::ZERO;
    const EPS2: f32 = f32::EPSILON * f32::EPSILON;
    for _ in 0..32 {
        if v.length2() <= 0.0001 || solver.full_simplex() {
            break;
        }
        if fraction > 1.0 {
            return None;
        }
        let p = a.vertex(x, v.negate());
        let q = b.vertex(y, v);
        let w = p.sub(q);
        let gap = v.dot(w);
        if gap > 0.0 {
            let speed = v.dot(relative);
            if speed >= -EPS2 {
                return None;
            }
            fraction -= gap / speed;
            x = interpolate(a.from.origin, a.to, fraction);
            y = interpolate(b.from.origin, b.to, fraction);
            normal = v;
        }
        // 旧版は移動前の支持点を追加し、次の反復から新しい位置を使う。
        solver.add_vertex(w, p, q);
        if !solver.closest(&mut v) {
            break;
        }
    }
    let normal = if normal.length2() >= EPS2 {
        normal.normalize()
    } else {
        Vec3::ZERO
    };
    if normal.dot(relative) >= -allowed_penetration {
        return None;
    }
    Some(ShapeHit {
        body: (),
        normal,
        fraction,
        point: solver.compute_points().1,
        triangle: None,
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub from: Vec3,
    pub to: Vec3,
    pub filter_backfaces: bool,
    pub keep_unflipped_normal: bool,
}

impl Ray {
    pub fn new(from: Vec3, to: Vec3) -> Self {
        Self {
            from,
            to,
            filter_backfaces: false,
            keep_unflipped_normal: false,
        }
    }

    fn point(self, fraction: f32) -> Vec3 {
        interpolate(self.from, self.to, fraction)
    }

    /// btTriangleRaycastCallback。端点が面上にあるときは交差に含めない。
    fn triangle(self, triangle: Triangle, limit: f32) -> Option<ShapeHit> {
        let [a, b, c] = triangle.vertices;
        let n = b.sub(a).cross(c.sub(a));
        let d = a.dot(n);
        let from = n.dot(self.from) - d;
        let to = n.dot(self.to) - d;
        if from * to >= 0.0 || (self.filter_backfaces && from > 0.0) {
            return None;
        }
        let fraction = from / (from - to);
        if !fraction.is_finite() || fraction >= limit {
            return None;
        }
        let tolerance = n.length2() * -0.0001;
        let point = self.point(fraction);
        let [u, v, w] = triangle.vertices.map(|p| p.sub(point));
        if [u.cross(v), v.cross(w), w.cross(u)]
            .iter()
            .any(|edge| edge.dot(n) < tolerance)
        {
            return None;
        }
        let normal = n.normalize();
        let normal = if self.keep_unflipped_normal || from <= 0.0 {
            normal.negate()
        } else {
            normal
        };
        Some(ShapeHit {
            body: (),
            normal,
            fraction,
            point,
            triangle: Some([triangle.part, triangle.index]),
        })
    }

    fn convex(
        self,
        support: &dyn Fn(Vec3) -> Vec3,
        world: Transform,
        limit: f32,
    ) -> Option<ShapeHit> {
        let point = ConvexMotion {
            support: &|_| Vec3::ZERO,
            from: Transform {
                origin: self.from,
                ..Transform::IDENTITY
            },
            to: self.to,
        };
        let shape = ConvexMotion {
            support,
            from: world,
            to: world.origin,
        };
        let mut hit = subsimplex_convex_cast(point, shape, 0.0)?;
        if hit.normal.length2() <= 0.0001 || hit.fraction >= limit {
            return None;
        }
        hit.normal = hit.normal.normalize();
        hit.point = self.point(hit.fraction);
        Some(hit)
    }

    /// 形状だけを検査する。合成形状では子を登録順にたどる。
    pub fn ray_test_single(self, shape: RayShape<'_>, world: Transform) -> Option<ShapeHit> {
        let mut closest = None;
        self.ray_test_single_with(shape, world, |hit| {
            closest = Some(hit);
            hit.fraction
        });
        closest
    }

    /// 各交点を登録順に通知し、返された上限で後続の判定を絞り込む。
    pub fn ray_test_single_with(
        self,
        shape: RayShape<'_>,
        world: Transform,
        mut report: impl FnMut(ShapeHit) -> f32,
    ) {
        self.visit(shape, world, &mut 1.0, &mut report);
    }

    fn visit(
        self,
        shape: RayShape<'_>,
        world: Transform,
        limit: &mut f32,
        report: &mut dyn FnMut(ShapeHit) -> f32,
    ) {
        if *limit == 0.0 {
            return;
        }
        let hit = match shape {
            RayShape::Primitive(Shape::StaticPlane { normal, constant }) => {
                let local = self.local(world);
                let triangles = local.plane_triangles(normal, constant);
                local.mesh(self, world, &triangles, limit, report);
                return;
            }
            RayShape::Primitive(shape) => self.convex(
                &|dir| shape.supporting_vertex(dir).expect("convex shape"),
                world,
                *limit,
            ),
            RayShape::Convex(support) => self.convex(support, world, *limit),
            RayShape::BvhMesh(mesh) => {
                let local = self.local(world);
                mesh.ray_test(local.from, local.to, |t| {
                    let triangle = Triangle {
                        vertices: t.points,
                        part: t.part as i32,
                        index: t.index as i32,
                    };
                    local.mesh(self, world, &[triangle], limit, report);
                });
                return;
            }
            RayShape::Triangles(triangles) => {
                self.local(world)
                    .mesh(self, world, triangles, limit, report);
                return;
            }
            RayShape::Compound(children) => {
                for &(transform, child) in children {
                    self.visit(child, world.multiply(transform), limit, report);
                }
                return;
            }
        };
        if let Some(hit) = hit {
            *limit = report(hit);
        }
    }

    fn local(self, world: Transform) -> Self {
        let inverse = world.inverse();
        Self {
            from: inverse.apply(self.from),
            to: inverse.apply(self.to),
            ..self
        }
    }

    fn mesh(
        self,
        ray: Ray,
        world: Transform,
        triangles: &[Triangle],
        limit: &mut f32,
        report: &mut dyn FnMut(ShapeHit) -> f32,
    ) {
        for &triangle in triangles {
            if *limit == 0.0 {
                break;
            }
            if let Some(mut hit) = self.triangle(triangle, *limit) {
                hit.normal = world.basis.apply(hit.normal);
                hit.point = ray.point(hit.fraction);
                *limit = report(hit);
            }
        }
    }

    fn plane_triangles(self, normal: Vec3, constant: f32) -> [Triangle; 2] {
        let radius = self.to.sub(self.from).scale(0.5).length();
        let center = self.to.add(self.from).scale(0.5);
        let center = center.sub(normal.scale(normal.dot(center) - constant));
        let [x, y, z] = normal.0;
        let p = crate::contact::plane_space(normal);
        // btPlaneSpace1 の第 2 軸は外積に展開せず、旧版の積和順を保つ。
        let q = if z.abs() > std::f32::consts::FRAC_1_SQRT_2 {
            let a = y * y + z * z;
            Vec3([a * (1.0 / a.sqrt()), -x * p.0[2], x * p.0[1]])
        } else {
            let a = x * x + y * y;
            Vec3([-z * p.0[1], z * p.0[0], a * (1.0 / a.sqrt())])
        };
        let (u, v) = (p.scale(radius), q.scale(radius));
        let a = center.add(u).add(v);
        let c = center.sub(u).sub(v);
        [
            Triangle {
                vertices: [a, center.add(u).sub(v), c],
                part: 0,
                index: 0,
            },
            Triangle {
                vertices: [c, center.sub(u).add(v), a],
                part: 0,
                index: 1,
            },
        ]
    }
}

pub(crate) trait RayBroadphase {
    fn candidates(&self, from: Vec3, to: Vec3, bounds: Aabb, process: impl FnMut(usize) -> bool) {
        let delta = to.sub(from);
        if !delta.length2().is_finite() {
            return;
        }
        if delta.length2() == 0. {
            // 旧版 DBVT は長さゼロの候補を棄却する。高速化なしの SAP は
            // レイの長さによらず全件列挙するので、回転だけの掃引も判定できる。
            if bounds != POINT {
                self.traverse(from, Vec3::ZERO, [0; 3], 0., bounds, process);
            }
            return;
        }
        let direction = delta.normalize();
        let inverse = Vec3(direction.0.map(|x| if x == 0. { 1e18 } else { 1. / x }));
        let signs = inverse.0.map(|x| usize::from(x < 0.));
        self.traverse(from, inverse, signs, direction.dot(delta), bounds, process)
    }
    fn traverse(
        &self,
        from: Vec3,
        inverse: Vec3,
        signs: [usize; 3],
        length: f32,
        bounds: Aabb,
        process: impl FnMut(usize) -> bool,
    );
}

pub(crate) const POINT: Aabb = Aabb {
    min: Vec3::ZERO,
    max: Vec3::ZERO,
};

impl RayBroadphase for DbvtBroadphase {
    fn traverse(
        &self,
        from: Vec3,
        inverse: Vec3,
        signs: [usize; 3],
        length: f32,
        bounds: Aabb,
        mut process: impl FnMut(usize) -> bool,
    ) {
        self.ray_test(from, inverse, signs, length, bounds, |key| {
            process(self.owner(key))
        });
    }
}

impl RayBroadphase for AxisSweep32 {
    fn traverse(
        &self,
        from: Vec3,
        inverse: Vec3,
        signs: [usize; 3],
        length: f32,
        bounds: Aabb,
        mut process: impl FnMut(usize) -> bool,
    ) {
        self.ray_test(from, inverse, signs, length, bounds, |key| {
            process(self.handle(key).expect("live SAP proxy").owner)
        });
    }
}

impl Ray {
    pub(crate) fn closest(
        self,
        objects: &WorldObjects,
        broadphase: &impl RayBroadphase,
        filter: [i16; 2],
    ) -> Option<RayHit> {
        let mut closest = None;
        self.trace(objects, broadphase, filter, |hit| {
            closest = Some(hit);
            hit.fraction
        });
        closest
    }

    fn trace(
        self,
        objects: &WorldObjects,
        broadphase: &impl RayBroadphase,
        filter: [i16; 2],
        mut report: impl FnMut(RayHit) -> f32,
    ) {
        let mut limit = 1.0;
        broadphase.candidates(self.from, self.to, POINT, |index| {
            if limit == 0.0 {
                return false;
            }
            let data = &objects.data()[index];
            if data.filter[0] & filter[1] != 0 && data.filter[1] & filter[0] != 0 {
                let world = objects.bodies()[index].snapshot().world;
                self.visit(
                    RayShape::Primitive(data.shape),
                    world,
                    &mut limit,
                    &mut |hit| {
                        report(RayHit {
                            body: objects.body_handle(index),
                            point: hit.point,
                            normal: hit.normal,
                            fraction: hit.fraction,
                            triangle: hit.triangle,
                        })
                    },
                );
            }
            true
        });
    }
}

impl DiscreteCollisionWorld {
    /// filter は順にグループとマスク。旧版の既定は [1, -1]。
    pub fn ray_test(&self, from: Vec3, to: Vec3, filter: [i16; 2]) -> Option<RayHit> {
        Ray::new(from, to).closest(self.objects(), self.broadphase(), filter)
    }

    /// 戻り値を次の交差判定の上限にする。1 なら全件、0 なら打ち切り。
    pub fn ray_test_with(&self, ray: Ray, filter: [i16; 2], report: impl FnMut(RayHit) -> f32) {
        ray.trace(self.objects(), self.broadphase(), filter, report);
    }
}
