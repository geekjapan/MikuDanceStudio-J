//! Read-back diagnostics of the renderer used by the headless application.
mod msaa;
pub use mds_skin::EdgeProbe;
pub use msaa::sample_masks;

use crate::view::{d3dx_multiply, Mat, IDENTITY};
use crate::{Light, SelfShadow, View};
use mds_math::{d3dx9, Mat4, Vec3};

/// Camera-space shadow parameters and the matrices consumed by the shader.
pub struct ShadowProbe {
    pub direction: [f32; 3],
    pub target: [f32; 3],
    pub eye: [f32; 3],
    pub slope: f32,
    pub scale: f32,
    pub depth_scale: f32,
    pub positive: f32,
    pub negative: f32,
    pub light_view: Mat,
    pub projection: Mat,
}

fn light_view(eye: [f32; 3], target: [f32; 3], normalize: impl Fn([f32; 3]) -> [f32; 3]) -> Mat {
    let z = normalize(std::array::from_fn(|i| target[i] - eye[i]));
    let x = normalize(crate::view::cross([0.0, 0.0, 1.0], z));
    let y = crate::view::cross(z, x);
    let shift = |v| -crate::view::dot(v, eye);
    [
        [x[0], y[0], z[0], 0.0],
        [x[1], y[1], z[1], 0.0],
        [x[2], y[2], z[2], 0.0],
        [shift(x), shift(y), shift(z), 1.0],
    ]
}

fn win64_multiply(a: &Mat, b: &Mat) -> Mat {
    let matrix = d3dx9::multiply(
        &Mat4(*a.as_flattened().first_chunk().unwrap()),
        &Mat4(*b.as_flattened().first_chunk().unwrap()),
    );
    *matrix.0.as_chunks::<4>().0.first_chunk().unwrap()
}

/// The transition to a light parallel to the viewing axis. The two modes
/// differ in scale and in the positive orientation term (RenderShadowMap).
fn projection_terms(slope: f32, mode: u8, base: f32) -> (f32, f32, f32) {
    let t = slope.abs();
    if t > 0.9 {
        (base, 1.0 - t, t - 1.0)
    } else if t > 0.8 {
        let negative = 9.0 * t - 8.2;
        if mode == 1 {
            (
                (10.0 - (t + 0.1) * 10.0) * base + base,
                3.7 - 4.0 * t,
                negative,
            )
        } else {
            ((19.0 - t * 20.0) * base, -negative, negative)
        }
    } else if mode == 1 {
        (base + base, 0.5, -1.0)
    } else {
        (base * 3.0, 1.0, -1.0)
    }
}

impl ShadowProbe {
    pub(crate) fn new(
        world: &Mat,
        target: [f32; 3],
        direction: [f32; 3],
        shadow: SelfShadow,
    ) -> Self {
        Self::with_math(
            world,
            target,
            direction,
            shadow,
            |v| Vec3(v).normalize().0,
            d3dx_multiply,
        )
    }

    fn with_math(
        world: &Mat,
        target: [f32; 3],
        direction: [f32; 3],
        shadow: SelfShadow,
        normalize: impl Fn([f32; 3]) -> [f32; 3],
        multiply: impl Fn(&Mat, &Mat) -> Mat,
    ) -> Self {
        let eye = std::array::from_fn(|i| target[i] - 50.0 * direction[i]);
        let light_view = light_view(eye, target, &normalize);
        let slope = -normalize(direction)[2];
        let (scale, positive, negative) = projection_terms(slope, shadow.mode, shadow.distance);
        let depth_scale = shadow.distance * 0.15;
        let mut scale_matrix = IDENTITY;
        scale_matrix[0][0] = scale;
        scale_matrix[1][1] = scale;
        scale_matrix[2][2] = depth_scale;
        let mut orientation = IDENTITY;
        orientation[1][3] = positive;
        orientation[3][1] = negative;

        // Retain each single-precision multiply, including conversion to and
        // from the [-1,1] depth range around the projective orientation.
        let mut projection = multiply(&multiply(world, &light_view), &scale_matrix);
        let depth = |scale, shift| {
            let mut m = IDENTITY;
            m[2][2] = scale;
            m[3][2] = shift;
            m
        };
        for m in [
            depth(2.0, 0.0),
            depth(1.0, -1.0),
            orientation,
            depth(1.0, 1.0),
            depth(0.5, 0.0),
        ] {
            projection = multiply(&projection, &m);
        }
        Self {
            direction,
            target,
            eye,
            slope,
            scale,
            depth_scale,
            positive,
            negative,
            light_view,
            projection,
        }
    }
}

impl View {
    pub fn shadow_probe(&self, light: &Light, shadow: SelfShadow) -> ShadowProbe {
        ShadowProbe::new(
            &self.edge_world,
            [self.offset[0], self.offset[1], self.distance],
            self.shadow_direction(light),
            shadow,
        )
    }

    /// The Win64 MME host uses the D3DX9 evaluation order for its shadow matrix.
    pub fn mme_shadow_probe(&self, light: &Light, shadow: SelfShadow) -> ShadowProbe {
        ShadowProbe::with_math(
            &self.edge_world,
            [self.offset[0], self.offset[1], self.distance],
            self.shadow_direction(light),
            shadow,
            d3dx9::normalize,
            win64_multiply,
        )
    }

    fn shadow_direction(&self, light: &Light) -> [f32; 3] {
        let w = &self.edge_world;
        let [x, y, z] = light.direction;
        std::array::from_fn(|c| x * w[0][c] + y * w[1][c] + z * w[2][c])
    }

    /// In model mode the view may follow a bone, but PmdEdgeDistance reads
    /// CameraPosition even when the view's translation is based on that bone.
    pub fn with_edge_origin(mut self, origin: [f32; 3]) -> Self {
        self.edge_origin = origin;
        self
    }

    pub fn world(&self) -> Mat {
        self.edge_world
    }
}

pub fn ground_plane([x, y, z]: [f32; 3]) -> Mat {
    let mut plane = IDENTITY;
    plane[1] = [-x / y, 0.0, -z / y, 0.0];
    plane[3][1] = 0.1;
    plane
}

pub fn ground_world(view: &View, light: &Light) -> Mat {
    d3dx_multiply(&ground_plane(light.direction), &view.edge_world)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_slope_transitions_follow_the_native_shadow_pass() {
        for sign in [-1.0, 1.0] {
            assert_eq!(projection_terms(sign * 0.8, 1, 3.0), (6.0, 0.5, -1.0));
            assert_eq!(projection_terms(sign * 0.8, 2, 3.0), (9.0, 1.0, -1.0));
            assert_eq!(
                projection_terms(sign * 0.9375, 2, 3.0),
                (3.0, 0.0625, -0.0625)
            );
            let (s, p, n) = projection_terms(sign * 0.880_239_8, 1, 0.01125);
            assert!((s - 0.013_473_026).abs() < 1e-8);
            assert!((p - 0.179_040_91).abs() < 1e-6);
            assert!((n + 0.277_841_57).abs() < 1e-6);
            let (s2, p2, n2) = projection_terms(sign * 0.85, 2, 0.025);
            assert!((s2 - 0.05).abs() < 1e-7);
            assert!((p2 - 0.55).abs() < 1e-6);
            assert_eq!(p2, -n2);
        }
    }
}

/// Information observed when a draw is encoded, before multisample resolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Edge,
    Body,
    Other,
}

#[derive(Debug, Clone)]
pub struct Draw {
    /// Index into the input frame's model list. Grid and accessory draws have no model.
    pub model: Option<usize>,
    pub kind: Kind,
    pub world: Mat,
    pub start: u32,
    pub primitives: u32,
}

pub(crate) fn accessory_world(world: &[f32; 16], frame: &View) -> Mat {
    d3dx_multiply(
        world.as_chunks::<4>().0.first_chunk().unwrap(),
        &frame.edge_world,
    )
}

/// Encode a frame once: all eight sample shifts would submit the same draws.
pub fn observe(
    gpu: &crate::Gpu,
    frame: &crate::Frame,
    stage: &crate::Stage,
) -> Result<Vec<Draw>, String> {
    gpu.renderer().observe(frame, stage)
}
