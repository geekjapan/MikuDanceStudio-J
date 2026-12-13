//! Altered Rust translation of btSparseSDF.h. See mod.rs for the Bullet notice.
use crate::{
    gjk_epa,
    math::{Transform, Vec3},
    shape::Shape,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdfSample {
    pub distance: f32,
    pub normal: Vec3,
}

#[derive(Clone, Copy)]
struct Axis {
    cell: i32,
    index: usize,
    fraction: f32,
}

fn decompose<const N: usize>(coordinate: f32) -> Axis {
    let value = coordinate / N as f32;
    let offset = if value < 0.0 {
        (-value + 1.0) as i32
    } else {
        0
    };
    let shifted = value + offset as f32;
    let whole = shifted as i32;
    let within = (shifted - whole as f32) * N as f32;
    let index = within as usize;
    Axis {
        cell: whole - offset,
        index,
        fraction: within - index as f32,
    }
}

struct Cell {
    coordinates: [i32; 3],
    shape_id: u64,
    last_used: i32,
    distances: Vec<f32>,
}

/// Paul Hsieh's modified hash over the x64 layout with deterministic padding.
fn hash([x, y, z]: [i32; 3], id: u64) -> u32 {
    let mut h = 24_u32;
    for word in [
        x as u32,
        y as u32,
        z as u32,
        0,
        id as u32,
        (id >> 32) as u32,
    ] {
        h = h.wrapping_add(word & 0xffff);
        h ^= (h << 16) ^ ((word >> 16) << 11);
        h = h.wrapping_add(h >> 11);
    }
    for (left, right) in [(3, 5), (4, 17), (25, 6)] {
        h ^= h << left;
        h = h.wrapping_add(h >> right);
    }
    h
}

/// The soft-body world uses three voxels along each cell axis.
pub struct SparseSdf<const N: usize = 3> {
    buckets: Vec<Vec<Cell>>,
    voxel_size: f32,
    generation: i32,
    /// The legacy counter includes cells removed by remove_references.
    pub cell_count: usize,
    pub probes: usize,
    pub queries: usize,
}

impl<const N: usize> Default for SparseSdf<N> {
    fn default() -> Self {
        Self::new(2383)
    }
}

impl<const N: usize> SparseSdf<N> {
    pub fn new(bucket_count: usize) -> Self {
        assert!(bucket_count > 0 && N > 0);
        Self {
            buckets: (0..bucket_count).map(|_| Vec::new()).collect(),
            voxel_size: 0.25,
            generation: 0,
            cell_count: 0,
            probes: 1,
            queries: 1,
        }
    }

    pub fn reset(&mut self) {
        for bucket in &mut self.buckets {
            bucket.clear();
        }
        self.voxel_size = 0.25;
        self.generation = 0;
        self.cell_count = 0;
        self.probes = 1;
        self.queries = 1;
    }

    pub(super) fn voxel_size(&self) -> f32 {
        self.voxel_size
    }

    pub fn set_voxel_size(&mut self, size: f32) {
        assert!(size.is_finite() && size > 0.0);
        self.reset();
        self.voxel_size = size;
    }

    pub fn garbage_collect(&mut self, lifetime: i32) {
        let cutoff = self.generation.saturating_sub(lifetime);
        for bucket in &mut self.buckets {
            let before = bucket.len();
            bucket.retain(|cell| cell.last_used >= cutoff);
            self.cell_count -= before - bucket.len();
        }
        self.probes = 1;
        self.queries = 1;
        self.generation = self.generation.saturating_add(1);
    }

    pub fn remove_references(&mut self, id: u64) -> usize {
        let mut removed = 0;
        for bucket in &mut self.buckets {
            let before = bucket.len();
            bucket.retain(|cell| cell.shape_id != id);
            removed += before - bucket.len();
        }
        removed
    }

    /// Invalidate the id before reusing it for a different shape.
    pub fn evaluate(&mut self, point: Vec3, id: u64, shape: Shape, margin: f32) -> SdfSample {
        self.evaluate_with(point, id, margin, |p| match shape {
            Shape::StaticPlane { .. } => 0.0,
            _ => gjk_epa::signed_distance_to_point(shape, Transform::IDENTITY, p, 0.0),
        })
    }

    pub fn evaluate_with(
        &mut self,
        point: Vec3,
        id: u64,
        margin: f32,
        mut distance: impl FnMut(Vec3) -> f32,
    ) -> SdfSample {
        let axes = point.scale(1.0 / self.voxel_size).0.map(decompose::<N>);
        let coordinates = axes.map(|a| a.cell);
        let key = hash(coordinates, id) as usize % self.buckets.len();
        let bucket = &mut self.buckets[key];
        self.queries += 1;
        let found = bucket
            .iter()
            .rposition(|c| c.coordinates == coordinates && c.shape_id == id);
        self.probes += found.map_or(bucket.len() + 1, |i| bucket.len() - i);
        let side = N + 1;
        let cell = if let Some(index) = found {
            &mut bucket[index]
        } else {
            let origin = Vec3(coordinates.map(|c| c as f32 * N as f32 * self.voxel_size));
            let mut distances = Vec::with_capacity(side.pow(3));
            for z in 0..side {
                for y in 0..side {
                    for x in 0..side {
                        let offset = Vec3([x, y, z].map(|i| i as f32 * self.voxel_size));
                        distances.push(distance(offset.add(origin)));
                    }
                }
            }
            self.cell_count += 1;
            bucket.push(Cell {
                coordinates,
                shape_id: id,
                last_used: self.generation,
                distances,
            });
            bucket.last_mut().unwrap()
        };
        cell.last_used = self.generation;
        let [x, y, z] = axes.map(|a| a.index);
        let [u, v, w] = axes.map(|a| a.fraction);
        let d = |i, j, k| cell.distances[(x + i) + side * ((y + j) + side * (z + k))];
        let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let dx = |j, k| d(1, j, k) - d(0, j, k);
        let dy = |i, k| d(i, 1, k) - d(i, 0, k);
        let dz = |i, j| d(i, j, 1) - d(i, j, 0);
        let plane = |k| {
            lerp(
                lerp(d(0, 0, k), d(1, 0, k), u),
                lerp(d(0, 1, k), d(1, 1, k), u),
                v,
            )
        };
        SdfSample {
            distance: lerp(plane(0), plane(1), w) - margin,
            normal: Vec3([
                lerp(lerp(dx(0, 0), dx(1, 0), v), lerp(dx(0, 1), dx(1, 1), v), w),
                lerp(lerp(dy(0, 0), dy(1, 0), u), lerp(dy(0, 1), dy(1, 1), u), w),
                lerp(lerp(dz(0, 0), dz(1, 0), u), lerp(dz(0, 1), dz(1, 1), u), v),
            ])
            .normalize(),
        }
    }
}
