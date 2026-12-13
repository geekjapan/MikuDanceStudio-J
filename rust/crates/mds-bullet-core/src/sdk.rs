//! Altered Rust translation of Bullet 2.75 Bullet-C-API.cpp. See core/mod.rs for license.
use crate::{
    activation::CollisionClassification,
    axis_sweep::AxisSweep,
    body::{BodyInit, RigidBody},
    contact::PairManifold,
    contact_solver::ContactManifold,
    convex::{Axis, Convex},
    dbvt::Aabb,
    gjk_pair::{self, Contact},
    islands::IslandObject,
    math::{Basis, Quat, Transform, Vec3},
    narrowphase::{minkowski_penetration, Collider as Leaf},
    shape::Shape,
    simplex::VoronoiSimplexSolver,
    solver::{GroupSelection, GroupSolver, SolverMode, SolverWorkspace},
    time::StepClock,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub fn euler(yaw: f32, pitch: f32, roll: f32) -> Quat {
    use mds_crtmath::{cosf, sinf};
    let [cy, cp, cr] = [yaw, pitch, roll].map(|a| cosf(a * 0.5));
    let [sy, sp, sr] = [yaw, pitch, roll].map(|a| sinf(a * 0.5));
    Quat([
        cr * sp * cy + sr * cp * sy,
        cr * cp * sy - sr * sp * cy,
        sr * cp * cy - cr * sp * sy,
        cr * cp * cy + sr * sp * sy,
    ])
}

pub fn matrix(t: Transform) -> [f32; 16] {
    let mut out = [0.; 16];
    for (col, v) in out
        .chunks_exact_mut(4)
        .zip(t.basis.transpose().0.into_iter().chain([t.origin.0]))
    {
        col[..3].copy_from_slice(&v);
    }
    out[15] = 1.;
    out
}
pub fn transform(m: [f32; 16]) -> Transform {
    let col = |i: usize| [m[4 * i], m[4 * i + 1], m[4 * i + 2]];
    Transform {
        basis: Basis([col(0), col(1), col(2)]).transpose(),
        origin: Vec3(col(3)),
    }
}

pub fn nearest(points: [[Vec3; 3]; 2]) -> Option<Contact> {
    gjk_pair::closest_points_with(
        points.map(|t| Leaf::Triangle(t, 1e-6)),
        [Transform::IDENTITY; 2],
        1e18,
        &mut VoronoiSimplexSolver::default(),
        minkowski_penetration,
    )
    .contact
}

pub type ShapeRef = Rc<RefCell<Geometry>>;
pub enum Kind {
    Sphere(f32),
    Box(Vec3),
    Capsule([(Vec3, f32); 2]),
    Cone(f32, f32),
    Cylinder(f32, f32),
    Hull(Vec<Vec3>),
    Compound(Vec<(Transform, ShapeRef)>),
}
pub struct Geometry {
    pub kind: Kind,
    pub scale: Vec3,
}
impl Geometry {
    pub fn new(kind: Kind) -> ShapeRef {
        Rc::new(RefCell::new(Self {
            kind,
            scale: Vec3([1.; 3]),
        }))
    }
    fn contains(&self, target: &ShapeRef) -> bool {
        matches!(&self.kind,Kind::Compound(v) if v.iter().any(|(_,s)|Rc::ptr_eq(s,target)||s.borrow().contains(target)))
    }
    pub fn add_child(parent: &ShapeRef, child: &ShapeRef, t: Transform) {
        if Rc::ptr_eq(parent, child) || child.borrow().contains(parent) {
            return;
        }
        if let Kind::Compound(v) = &mut parent.borrow_mut().kind {
            v.push((t, Rc::clone(child)));
        }
    }
    fn leaf(&self) -> Option<Leaf<'_>> {
        use Kind::*;
        let scale = Vec3(self.scale.0.map(f32::abs));
        let [x, y, z] = scale.0;
        let axis = Axis::Y;
        Some(match &self.kind {
            Sphere(r) => Leaf::Primitive(Shape::Sphere { radius: r * x }),
            Box(h) => Leaf::Primitive(Shape::box_shape(Vec3(std::array::from_fn(|i| {
                h.0[i] * scale.0[i]
            })))),
            Cylinder(r, h) => Leaf::Convex(Convex::Cylinder {
                half: Vec3([r * x, h * y, r * z]),
                axis,
            }),
            Cone(r, h) => Leaf::Convex(Convex::Cone {
                radius: r * (x + z) * 0.5,
                height: h * y,
                axis,
            }),
            Capsule(balls) => Leaf::Convex(Convex::MultiSphere { balls, scale }),
            Hull(points) => Leaf::Convex(Convex::Hull {
                points,
                scale: self.scale,
            }),
            Compound(_) => return None,
        })
    }
    fn walk(&self, t: Transform, f: &mut dyn FnMut(Leaf<'_>, Transform)) {
        if let Some(s) = self.leaf() {
            f(s, t)
        } else if let Kind::Compound(children) = &self.kind {
            for (local, s) in children {
                s.borrow().walk(t.multiply(*local), f);
            }
        }
    }
    fn bounds(&self, t: Transform) -> Aabb {
        let mut bounds: Option<Aabb> = None;
        self.walk(t, &mut |s, t| {
            let (min, max) = match s {
                Leaf::Primitive(s) => s.aabb(t),
                Leaf::Convex(c) => c.aabb(t),
                Leaf::Triangle(..) => unreachable!(),
            };
            let b = Aabb { min, max };
            bounds = Some(bounds.map_or(b, |a| a.merge(b)));
        });
        bounds.unwrap_or(Aabb {
            min: t.origin,
            max: t.origin,
        })
    }
    fn inertia(&self, mass: f32) -> Vec3 {
        match self.leaf() {
            Some(Leaf::Primitive(s)) => s.local_inertia(mass),
            Some(Leaf::Convex(c)) => c.inertia(mass),
            _ => {
                let b = self.bounds(Transform::IDENTITY);
                let [x, y, z] = b.max.sub(b.min).0.map(|a| a * a);
                Vec3([y + z, x + z, x + y]).scale(mass / 12.)
            }
        }
    }
}

pub type BodyRef = Rc<RefCell<Body>>;
pub struct Body {
    pub rigid: RigidBody,
    pub shape: ShapeRef,
    pub user_data: usize,
}
impl Body {
    pub fn new(shape: ShapeRef, mass: f32, user_data: usize) -> BodyRef {
        let local_inertia = if mass == 0. {
            Vec3::ZERO
        } else {
            shape.borrow().inertia(mass)
        };
        let mut rigid = RigidBody::new(BodyInit {
            mass,
            local_inertia,
            center_of_mass: Transform::IDENTITY,
            linear_damping: 0.,
            angular_damping: 0.,
        });
        rigid.set_gravity(Vec3([0., -10., 0.]));
        Rc::new(RefCell::new(Self {
            rigid,
            shape,
            user_data,
        }))
    }
    pub fn world(&self) -> Transform {
        self.rigid.snapshot().world
    }
}

#[derive(Default)]
pub struct World {
    bodies: Vec<BodyRef>,
    clock: StepClock,
    simplex: VoronoiSimplexSolver,
    workspace: SolverWorkspace,
    cache: HashMap<[usize; 2], PairManifold>,
    convex_cache: HashMap<[usize; 2], PairManifold<()>>,
}
impl World {
    pub fn add(&mut self, b: &BodyRef) {
        if self.bodies.len() < 16383 && !self.bodies.iter().any(|a| Rc::ptr_eq(a, b)) {
            self.bodies.push(Rc::clone(b));
        }
    }
    pub fn remove(&mut self, b: &BodyRef) {
        if let Some(i) = self.bodies.iter().position(|a| Rc::ptr_eq(a, b)) {
            self.bodies.swap_remove(i);
            self.cache.clear();
            self.convex_cache.clear();
        }
    }
    pub fn step(&mut self, dt: f32) {
        let Ok(step) = self.clock.advance(dt, 1, 1. / 60.) else {
            return;
        };
        if step.executed == 0 {
            return;
        }
        let dt = step.dt;
        let mut bodies: Vec<_> = self
            .bodies
            .iter()
            .map(|b| b.borrow().rigid.clone())
            .collect();
        let mut objects = Vec::new();
        let mut sweep = AxisSweep::<16>::new(
            Aabb {
                min: Vec3([-1000.; 3]),
                max: Vec3([1000.; 3]),
            },
            (bodies.len() as u32).max(2),
            None,
        );
        for (i, body) in bodies.iter_mut().enumerate() {
            let state = body.snapshot();
            let (classification, group, mask) = if state.is_static {
                (CollisionClassification::Static, 2, -3)
            } else {
                body.apply_gravity();
                body.integrate_velocities(dt);
                body.apply_damping(dt);
                (CollisionClassification::Dynamic, 1, -1)
            };
            objects.push(IslandObject {
                activation: Default::default(),
                classification,
                contact_response: true,
                island_tag: if state.is_static { -1 } else { 0 },
                companion_id: -1,
                hit_fraction: 1.,
            });
            let b = self.bodies[i].borrow().shape.borrow().bounds(state.world);
            let m = Vec3([0.02; 3]);
            sweep.add(b.min.sub(m), b.max.add(m), i, group, mask, 0);
        }
        let mut cached = HashMap::new();
        let mut extended = HashMap::new();
        let mut groups = Vec::new();
        for pair in sweep.pairs() {
            let ids = pair.proxies.map(|p| sweep.handle(p).unwrap().owner);
            let [i, j] = ids;
            let [left, right] = ids.map(|k| self.bodies[k].borrow());
            let a = left.shape.borrow();
            let b = right.shape.borrow();
            let [ta, tb] = [left.world(), right.world()];
            if let (Some(Leaf::Primitive(x)), Some(Leaf::Primitive(y))) = (a.leaf(), b.leaf()) {
                let Some(mut m) = self
                    .cache
                    .remove(&ids)
                    .filter(|m| m.shapes() == &[x, y])
                    .or_else(|| PairManifold::new(x, y))
                else {
                    continue;
                };
                m.process(
                    bodies[i].contact_body(),
                    bodies[j].contact_body(),
                    &mut self.simplex,
                );
                groups.push((ids, m.contacts().to_vec()));
                cached.insert(ids, m);
            } else {
                let threshold = |s: &Geometry| {
                    let b = s.bounds(Transform::IDENTITY);
                    (b.max.sub(b.min).length() * 0.5 + b.max.add(b.min).scale(0.5).length()) * 0.02
                };
                let mut m = self.convex_cache.remove(&ids).unwrap_or_else(|| {
                    PairManifold::for_contacts(threshold(&a).min(threshold(&b)))
                });
                let contacts = [bodies[i].contact_body(), bodies[j].contact_body()];
                a.walk(ta, &mut |s, t| {
                    b.walk(tb, &mut |r, u| {
                        use crate::narrowphase::{convex_contact, Solver};
                        if let Some(c) = convex_contact(
                            [s, r],
                            [t, u],
                            m.contact_breaking_threshold(),
                            Solver::Epa,
                            &mut self.simplex,
                        ) {
                            m.add_tagged(c.normal_on_b, c.point_on_b, c.distance, contacts, ());
                        }
                    })
                });
                m.refresh(ta, tb);
                groups.push((ids, m.contacts().to_vec()));
                extended.insert(ids, m);
            }
        }
        let mut manifolds: Vec<_> = groups
            .iter_mut()
            .map(|(ids, pts)| ContactManifold::new(*ids, pts))
            .collect();
        let ids: Vec<_> = (0..bodies.len())
            .filter(|&i| !bodies[i].snapshot().is_static)
            .collect();
        let indices: Vec<_> = (0..manifolds.len()).collect();
        let selection = GroupSelection {
            bodies: &ids,
            joints: &[],
            manifolds: &indices,
        };
        if !indices.is_empty() {
            let Ok(mut solver) = GroupSolver::setup(
                &mut self.workspace,
                &mut objects,
                &bodies,
                &mut [],
                &mut manifolds,
                selection,
                dt,
                // Bullet 2.75 enables BT_USE_SSE for single precision MSVC and 32-bit Intel Macs.
                if cfg!(any(
                    all(
                        target_os = "windows",
                        target_env = "msvc",
                        any(target_arch = "x86", target_arch = "x86_64")
                    ),
                    all(target_os = "macos", target_arch = "x86")
                )) {
                    SolverMode::Simd
                } else {
                    SolverMode::Scalar
                },
            ) else {
                return;
            };
            if solver.iterate(&bodies, &[], |_, _| {}).is_err() {
                return;
            }
            solver.writeback(&mut bodies, &mut manifolds);
        }
        for (ids, points) in groups {
            if let Some(m) = extended.get_mut(&ids) {
                m.contacts_mut().copy_from_slice(&points);
            } else if let Some(m) = cached.get_mut(&ids) {
                m.contacts_mut().copy_from_slice(&points);
            }
        }
        self.cache = cached;
        self.convex_cache = extended;
        for (b, mut body) in self.bodies.iter().zip(bodies) {
            if !body.snapshot().is_static {
                body.set_center_of_mass_transform(body.predict_transform(dt));
            }
            body.clear_forces();
            b.borrow_mut().rigid = body;
        }
    }
}
