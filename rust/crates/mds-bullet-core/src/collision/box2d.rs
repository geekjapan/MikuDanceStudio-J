/*
Bullet Continuous Collision Detection and Physics Library
* The b2CollidePolygons routines are Copyright (c) 2006-2007 Erin Catto http://www.gphysics.com

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
// Altered Rust translation of btBox2dBox2dCollisionAlgorithm.cpp.
use super::{Contact, Transform, Vec3};

const NORMALS: [Vec3; 4] = [
    Vec3([0., -1., 0.]),
    Vec3([1., 0., 0.]),
    Vec3([0., 1., 0.]),
    Vec3([-1., 0., 0.]),
];

struct Polygon {
    vertices: [Vec3; 4],
    world: Transform,
}

fn minimum(points: [Vec3; 4], dir: Vec3) -> usize {
    let mut best = 0;
    for i in 1..4 {
        if points[i].dot(dir) < points[best].dot(dir) {
            best = i;
        }
    }
    best
}

impl Polygon {
    fn new(half: Vec3, world: Transform) -> Self {
        let [x, y, _] = half.0;
        Self {
            vertices: [
                Vec3([-x, -y, 0.]),
                Vec3([x, -y, 0.]),
                Vec3([x, y, 0.]),
                Vec3([-x, y, 0.]),
            ],
            world,
        }
    }

    fn separation(&self, b: &Self, i: usize) -> f32 {
        let n = self.world.basis.apply(NORMALS[i]);
        let j = minimum(b.vertices, b.world.basis.transpose().apply(n));
        b.world
            .apply(b.vertices[j])
            .sub(self.world.apply(self.vertices[i]))
            .dot(n)
    }
    fn max_separation(&self, b: &Self) -> Option<(usize, f32)> {
        let dir = self
            .world
            .basis
            .transpose()
            .apply(b.world.origin.sub(self.world.origin));
        let edge = minimum(NORMALS, dir.negate());
        let prev = (edge + 3) % 4;
        let next = (edge + 1) % 4;
        let [s, p, n] = [edge, prev, next].map(|i| self.separation(b, i));
        if s > 0. || p > 0. || n > 0. {
            return None;
        }
        let (best, depth) = if p > s && p > n {
            (prev, p)
        } else if n > s {
            (next, n)
        } else {
            return Some((edge, s));
        };
        let opposite = (edge + 2) % 4;
        let d = self.separation(b, opposite);
        if d > 0. {
            None
        } else if d > depth {
            Some((opposite, d))
        } else {
            Some((best, depth))
        }
    }
}

fn clip([a, b]: [Vec3; 2], normal: Vec3, offset: f32) -> Option<[Vec3; 2]> {
    let x = normal.dot(a) - offset;
    let y = normal.dot(b) - offset;
    if x <= 0. && y <= 0. {
        return Some([a, b]);
    }
    if x * y >= 0. {
        return None;
    }
    let point = a.add(b.sub(a).scale(x / (x - y)));
    Some([if x <= 0. { a } else { b }, point])
}

/// 平面上の箱同士を分離軸で判定し、接触辺をクリップして最大 2 点を返す。
pub fn box2d_contacts(half: [Vec3; 2], world: [Transform; 2]) -> Vec<Contact> {
    let a = Polygon::new(half[0], world[0]);
    let b = Polygon::new(half[1], world[1]);
    let mut hits = Vec::new();
    let Some((ia, sa)) = a.max_separation(&b) else {
        return hits;
    };
    let Some((ib, sb)) = b.max_separation(&a) else {
        return hits;
    };
    let flip = sb > 0.98 * sa + 0.001;
    let (r, t, i) = if flip { (&b, &a, ib) } else { (&a, &b, ia) };
    let n = t
        .world
        .basis
        .transpose()
        .apply(r.world.basis.apply(NORMALS[i]));
    let j = minimum(NORMALS, n);
    let edge = [j, (j + 1) % 4].map(|k| t.world.apply(t.vertices[k]));
    let [u, v] = [r.vertices[i], r.vertices[(i + 1) % 4]];
    let side = r.world.basis.apply(v.sub(u));
    if side.length2() == 0. {
        return hits;
    }
    let side = side.normalize();
    let front = Vec3([side.0[1], -side.0[0], 0.]);
    let [u, v] = [u, v].map(|p| r.world.apply(p));
    let Some(edge) = clip(edge, side.negate(), -side.dot(u)) else {
        return hits;
    };
    let Some(edge) = clip(edge, side, side.dot(v)) else {
        return hits;
    };
    for point_on_b in edge {
        let distance = front.dot(point_on_b) - front.dot(u);
        if distance <= 0. {
            hits.push(Contact {
                normal_on_b: if flip { front } else { front.negate() },
                point_on_b,
                distance,
            });
        }
    }
    hits
}
