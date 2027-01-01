//! Deterministic resolve for translucent outlines in the software 8-sample path.

mod history;

use crate::mesh::{EdgeView, FLAG_DOUBLE_SIDED, FLAG_EDGE};
use crate::{Frame, Stage, PIXEL_OFFSET_D3D9, SAMPLES_8X};

type Rgba = [u8; 4];

#[derive(Clone, Copy)]
struct Vertex {
    xy: [f64; 2],
    z: f64,
    w: f64,
    color: [f64; 4],
}

fn vertex(frame: &Frame<'_>, position: [f32; 3], color: u32) -> Option<Vertex> {
    let [x, y, z, w] = frame.view.clip(position);
    if !(w > 0.0 && z >= 0.0 && z <= w) {
        return None;
    }
    let [x, y] = [
        (1.0 + x / w) * (frame.width as f32 * 0.5),
        (1.0 - y / w) * (frame.height as f32 * 0.5),
    ];
    let snap = |value: f32| f64::from((value * 256.0).round_ties_even()) / 256.0;
    Some(Vertex {
        xy: if frame.view.view_proj[..3]
            .iter()
            .any(|column| column[3] != 0.0)
        {
            [snap(x), snap(y)]
        } else {
            [f64::from(x), f64::from(y)]
        },
        z: f64::from(z) / f64::from(w),
        w: f64::from(w),
        color: [16, 8, 0, 24].map(|shift| f64::from((color >> shift) & 255)),
    })
}

struct Face {
    vertices: [Vertex; 3],
    material: usize,
    two_sided: bool,
}

pub(super) struct OutlineResolve {
    body: Vec<Face>,
    outline: Vec<Face>,
}

impl OutlineResolve {
    pub(super) fn new(frame: &Frame<'_>, stage: &Stage<'_>) -> Option<Self> {
        if frame.samples != SAMPLES_8X
            || stage.shadow_map_display.is_some()
            || frame.pixel_offset != PIXEL_OFFSET_D3D9
            || stage.wireframe
            || stage.transparent_models
            || stage.hide_models
            || stage.suppress_outlines
            || stage.self_shadow.is_some()
            || stage
                .ground_shadow
                .is_some_and(|_| super::casts_ground_shadow(frame))
            || stage
                .accessories
                .iter()
                .any(|accessory| accessory.state.visible)
            || stage.additive_models.iter().any(|additive| *additive)
        {
            return None;
        }

        let view = EdgeView {
            world: frame.view.edge_world.concat().try_into().ok()?,
            camera_position: frame.view.edge_origin,
            fov: frame.view.edge_fov,
            self_shadow: false,
        };
        let mut body = Vec::new();
        let mut outline = Vec::new();
        let mut translucent_outline = false;
        let mut material = 0;
        for &(mesh, pose) in frame.models {
            let skin = mesh.skinned(pose, &view);
            let stride = skin.stride();
            for (range, values) in mesh.materials.iter().zip(&skin.materials) {
                material += 1;
                if range.count == 0 || values.diffuse[3] <= 0.0 {
                    continue;
                }
                // Texture alpha can discard body fragments. This experiment only
                // knows the geometry of body passes with nonzero alpha everywhere.
                if range
                    .textures
                    .texture
                    .as_ref()
                    .is_some_and(|image| image.rgba.chunks_exact(4).any(|pixel| pixel[3] == 0))
                {
                    return None;
                }
                let edge =
                    range.flags & FLAG_EDGE != 0 && (!skin.is_pmx() || values.edge_color[3] > 0.0);
                let two_sided = range.flags & FLAG_DOUBLE_SIDED != 0;
                translucent_outline |= edge && values.diffuse[3] < 1.0;
                for indices in mesh.indices
                    [range.start as usize..(range.start + range.count) as usize]
                    .chunks_exact(3)
                {
                    let ids = [indices[0], indices[1], indices[2]].map(|id| id as usize);
                    let main = |id: usize| {
                        let i = id * stride;
                        vertex(frame, skin.main[i..i + 3].try_into().ok()?, 0)
                    };
                    body.push(Face {
                        vertices: [main(ids[0])?, main(ids[1])?, main(ids[2])?],
                        material,
                        two_sided,
                    });
                    if edge {
                        let edge = |index: usize| {
                            let v = skin.edge[index];
                            vertex(frame, v.position, v.diffuse)
                        };
                        outline.push(Face {
                            vertices: [edge(ids[0])?, edge(ids[1])?, edge(ids[2])?],
                            material,
                            two_sided: false,
                        });
                    }
                }
            }
        }
        translucent_outline.then_some(Self { body, outline })
    }

    pub(super) fn composite(&self, frame: &Frame<'_>, colors: &mut [Vec<Rgba>]) {
        let pixels = frame.width as usize * frame.height as usize;
        let mut depth = vec![[1.0f32; 8]; pixels];
        let mut latest = vec![[0usize; 8]; pixels];
        let mut previous = vec![[0usize; 8]; pixels];
        let mut history = history::History::new(frame.width, frame.height);

        for (index, face) in self.body.iter().enumerate() {
            let writer = index + 1;
            face.covered(frame, false, |pixel, sample, z, _| {
                if z <= depth[pixel][sample] {
                    depth[pixel][sample] = z;
                    previous[pixel][sample] = latest[pixel][sample];
                    latest[pixel][sample] = writer;
                    history.record(pixel, sample);
                }
            });
            history.finish_primitive(face.material);
        }

        // Only complete blocks with a non-overlapping common write suffix can
        // share the already blended color. Depth remains per sample.
        let width = frame.width as usize;
        for (x, y) in history.complete_blocks() {
            let block = (y..y + 4).flat_map(|row| (x..x + 2).map(move |col| row * width + col));
            let first = block.clone().flat_map(|pixel| latest[pixel]).min().unwrap();
            let last_prior = block
                .clone()
                .flat_map(|pixel| previous[pixel])
                .max()
                .unwrap();
            if first <= last_prior {
                continue;
            }
            for pixel in block {
                let average = std::array::from_fn(|component| {
                    let sum: u16 = colors.iter().map(|s| u16::from(s[pixel][component])).sum();
                    (f32::from(sum) / 8.0).round_ties_even() as u8
                });
                for sample in &mut *colors {
                    sample[pixel] = average;
                }
            }
        }

        for face in &self.outline {
            face.covered(frame, true, |pixel, sample, z, weights| {
                if z >= depth[pixel][sample] {
                    return;
                }
                let factors: [f64; 3] =
                    std::array::from_fn(|corner| weights[corner] / face.vertices[corner].w);
                let denominator = factors.iter().sum::<f64>();
                let channels: [f64; 4] = std::array::from_fn(|channel| {
                    factors
                        .iter()
                        .zip(face.vertices)
                        .map(|(factor, vertex)| factor * vertex.color[channel])
                        .sum::<f64>()
                        / denominator
                });
                let alpha = channels[3] / 255.0;
                let dst = &mut colors[sample][pixel];
                for (i, d) in dst.iter_mut().enumerate() {
                    let source = if i == 3 {
                        channels[i]
                    } else {
                        channels[i] * alpha
                    };
                    *d = (source + f64::from(*d) * (1.0 - alpha))
                        .round_ties_even()
                        .clamp(0.0, 255.0) as u8;
                }
                depth[pixel][sample] = z;
            });
        }
    }
}

fn cross(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    (a[0] - p[0]) * (b[1] - p[1]) - (a[1] - p[1]) * (b[0] - p[0])
}

impl Face {
    fn covered(
        &self,
        frame: &Frame<'_>,
        outline: bool,
        mut write: impl FnMut(usize, usize, f32, [f64; 3]),
    ) {
        let points = self.vertices.map(|v| v.xy);
        let [a, b, c] = points;
        let area = cross(a, b, c);
        if area == 0.0 || (outline && area > 0.0) || (!outline && !self.two_sided && area < 0.0) {
            return;
        }
        let bounds = |axis: usize, limit: u32| {
            let coordinates = points.map(|point| point[axis]);
            let lo = (coordinates.into_iter().fold(f64::INFINITY, f64::min) - 0.5).floor();
            let hi = (coordinates.into_iter().fold(f64::NEG_INFINITY, f64::max) + 0.5).ceil();
            lo.max(0.0) as u32..(hi as u32).min(limit)
        };
        for y in bounds(1, frame.height) {
            for x in bounds(0, frame.width) {
                let index = (y * frame.width + x) as usize;
                for (sample, offset) in frame.samples.iter().enumerate() {
                    let p = [
                        f64::from(x) + f64::from(offset[0]),
                        f64::from(y) + f64::from(offset[1]),
                    ];
                    let edges = [(b, c), (c, a), (a, b)];
                    let weights = edges.map(|(from, to)| cross(from, to, p) / area);
                    if !weights.iter().zip(edges).all(|(&weight, (from, to))| {
                        let (from, to) = if area > 0.0 { (from, to) } else { (to, from) };
                        weight > 0.0
                            || (weight == 0.0
                                && (from[1] > to[1] || (from[1] == to[1] && from[0] < to[0])))
                    }) {
                        continue;
                    }
                    let precise = weights
                        .iter()
                        .zip(self.vertices)
                        .map(|(factor, vertex)| factor * vertex.z)
                        .sum::<f64>();
                    let nearest = precise as f32;
                    let z = if f64::from(nearest) > precise {
                        nearest.next_down()
                    } else {
                        nearest
                    };
                    if (0.0..=1.0).contains(&z) {
                        write(index, sample, z, weights);
                    }
                }
            }
        }
    }
}
