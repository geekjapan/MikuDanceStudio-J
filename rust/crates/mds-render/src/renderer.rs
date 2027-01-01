//! [`Renderer`]: the pipelines, the default textures and the per-model buffers, kept between frames
//! on a device the caller owns.

mod capture;
mod outline_resolve;
use crate::mesh::{
    EdgeView, FLAG_DOUBLE_SIDED, FLAG_EDGE, FLAG_GROUND_SHADOW, FLAG_SHADOW_CAST,
    FLAG_SHADOW_RECEIVE,
};
use crate::probe::{self, Draw, Kind};
use crate::Image;
use crate::{
    linear_to_srgb, srgb_to_linear_table, view, Frame, Mesh, Stage, COLOR_FORMAT, DEPTH_FORMAT,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Bytes per vertex of the body buffer (position, normal, uv) and of the edge buffer (position,
/// `A8R8G8B8` color).
const BODY_STRIDE: u64 = 32;
const EDGE_STRIDE: u64 = 16;
/// Bytes of a material's uniform block: diffuse, ambient, specular, a parameter vector, and the
/// emissive color of an accessory.
const MATERIAL_BYTES: u64 = 80;

/// A model of a frame: the mesh and how many models of the same mesh came before it in the frame
/// (one mesh can be drawn twice with two poses).
type Key = (u64, u32);

/// 効果に置き換えられず、標準描画に残った材質ごとのパス。
#[derive(Clone, Copy, Debug, Default)]
pub struct MaterialPasses {
    pub body: bool,
    pub edge: bool,
}

/// MME が割り当てごとに選んだ標準描画。並びは Frame.models と Stage.accessories に対応する。
/// 影マップは zplot の出力を深度に写したもの。指定のないときは通常の描画と同じ。
#[derive(Clone, Copy, Default)]
pub struct StandardDraw<'a> {
    pub models: &'a [&'a [MaterialPasses]],
    pub accessories: &'a [&'a [MaterialPasses]],
    pub shadow_map: Option<&'a wgpu::TextureView>,
}

/// モデル読込中に作成・転送できなかったリソース。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelResource {
    Vertices,
    EdgeVertices,
    Indices,
    IndexData,
    Materials,
}

#[derive(Debug)]
pub struct ModelUploadError {
    pub resource: ModelResource,
    pub cause: wgpu::Error,
}

impl std::fmt::Display for ModelUploadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "wgpu: model {:?}: {}", self.resource, self.cause)
    }
}

impl std::error::Error for ModelUploadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.cause)
    }
}

struct Pipelines {
    body: wgpu::RenderPipeline,
    body_two_sided: wgpu::RenderPipeline,
    additive: wgpu::RenderPipeline,
    additive_rear: wgpu::RenderPipeline,
    additive_two_sided: wgpu::RenderPipeline,
    accessory_additive: wgpu::RenderPipeline,
    edge_fixed: wgpu::RenderPipeline,
    edge_effect: wgpu::RenderPipeline,
    /// The ground shadow of the edge hull.
    ground_shadow_edge: wgpu::RenderPipeline,
    accessory: wgpu::RenderPipeline,
    picture: wgpu::RenderPipeline,
    /// The ground grid and the axes.
    line: wgpu::RenderPipeline,
    /// The self-shadow map display.
    display: wgpu::RenderPipeline,
    /// Depth from the light, both sides of every face (golden2 `selfshadow-*.png`: 0.9977 and
    /// 0.9973 within 4, against 0.994 culling back faces and 0.984 culling front faces).
    shadow: wgpu::RenderPipeline,
}

/// Render pipelines in one [`Pipelines`] set.
const PIPELINES_PER_SET: usize = 14;

const SHADOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

fn depth_state(write: bool, stencil: wgpu::StencilState) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(write),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil,
        bias: Default::default(),
    }
}

/// The GPU side of one model. The index buffer is written once; the vertex buffers and material
/// uniforms are rewritten for every frame, because the pose and the material morphs change them.
struct Prepared {
    screen: Option<wgpu::TextureView>,
    wire_vertices: Option<wgpu::Buffer>,
    vertices: wgpu::Buffer,
    edge_vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    /// Per material: its uniform buffer and the bind group over it.
    materials: Vec<(wgpu::Buffer, [wgpu::BindGroup; 2])>,
    /// Whether each material draws its edge: the flag, and for PMX a visible edge color.
    edge_drawn: Vec<bool>,
    /// The diffuse alpha of each material after the material morphs.
    alpha: Vec<f32>,
    /// Accessories: the first index and index count of each material's faces.
    ranges: Vec<(u32, u32)>,
}

/// Depth, and the multisampled color when `samples > 1`, for one target size.
struct Targets {
    size: (u32, u32),
    samples: u32,
    depth: wgpu::TextureView,
    color: Option<wgpu::TextureView>,
}

/// Draws [`Frame`]s on a wgpu device that the caller owns, keeping what does not change between
/// frames: the shader and pipelines (one set per sample count), the default textures, the scene
/// uniform, the depth and multisample targets, and the buffers of every model in the last frame.
///
/// [`render_into`](Renderer::render_into) draws into a color texture of the caller's, so a window
/// shows the picture without a read back; [`render_frame`](Renderer::render_frame) returns pixels.
///
/// A model is identified by its [`Mesh`]; a mesh that a frame does not list loses its buffers.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    shader: wgpu::ShaderModule,
    material_layout: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
    scene_buf: wgpu::Buffer,
    scene_layout: wgpu::BindGroupLayout,
    /// Over the scene uniform and `shadow_map`.
    scene_group: wgpu::BindGroup,
    /// The scene uniform alone, for the pass that draws the shadow map.
    light_layout: wgpu::PipelineLayout,
    light_group: wgpu::BindGroup,
    shadow_map: wgpu::TextureView,
    /// The size `shadow_map` was made at.
    shadow_map_size: crate::ShadowMapSize,
    white: wgpu::TextureView,
    toon: wgpu::TextureView,
    toon01: wgpu::TextureView,
    /// Bilinear; the texture slot repeats (Direct3D's default wrap address mode) and blends its
    /// mip levels, the sphere and toon slots clamp and read level 0. The mip blend is chosen by
    /// golden2 `accessory-30.png`, whose cube shows one face edge on: 37 pixels beyond the
    /// tolerance with it, 50 without. Anisotropic filtering (a clamp of 4, 8 or 16 gives the same
    /// image, 2 does not) passes that image. The background picture keeps `picture_sampler`, the
    /// same without anisotropy: `fs_picture` filters anisotropically itself.
    repeat: wgpu::Sampler,
    base_level: wgpu::Sampler,
    picture_sampler: wgpu::Sampler,
    sampler: wgpu::Sampler,
    /// The segments of the ground grid and the axes ([`grid_vertices`]).
    grid: wgpu::Buffer,
    pipelines: HashMap<(u32, wgpu::TextureFormat), Pipelines>,
    pipelines_created: usize,
    models: HashMap<Key, Prepared>,
    /// The last background picture: the image it was made from, its uniform and bind group.
    picture: Option<(Arc<Image>, wgpu::Buffer, wgpu::BindGroup)>,
    movie: Option<MovieLayer>,
    capture: Option<capture::Capture>,
    targets: Option<Targets>,
}

struct MovieLayer {
    frame: Arc<Image>,
    source: wgpu::TextureView,
    display: wgpu::TextureView,
    blitter: wgpu::util::TextureBlitter,
    rect: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Renderer {
    /// A renderer on `device` and `queue`. Both are handles to the caller's objects (cloned, not
    /// new devices). `render_into` accepts [`Rgba8Unorm`](wgpu::TextureFormat::Rgba8Unorm) targets.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Renderer, String> {
        let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mds-render"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let light_scene_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[uniform_entry(0, both)],
            });
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform_entry(0, both),
                entry(
                    1,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    wgpu::ShaderStages::FRAGMENT,
                ),
            ],
        });
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform_entry(0, both),
                texture_entry(1),
                texture_entry(2),
                texture_entry(3),
                entry(
                    4,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    wgpu::ShaderStages::FRAGMENT,
                ),
                entry(
                    5,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    wgpu::ShaderStages::FRAGMENT,
                ),
                texture_entry(6),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&scene_layout), Some(&material_layout)],
            immediate_size: 0,
        });
        let scene_buf = empty_buffer(device, wgpu::BufferUsages::UNIFORM, SCENE_BYTES);
        let shadow_map_size = crate::ShadowMapSize::default();
        let (shadow_map, scene_group) =
            shadow_map(device, &scene_layout, &scene_buf, shadow_map_size);
        let light_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &light_scene_layout,
            entries: &[bind_entry(0, scene_buf.as_entire_binding())],
        });
        let light_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&light_scene_layout)],
            immediate_size: 0,
        });
        let repeat = wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        };
        let renderer = Renderer {
            white: texture(device, queue, &[Image::new(1, 1, vec![255; 4])]),
            toon: texture(device, queue, &[Image::new(1, 32, toon_ramp())]),
            toon01: texture(
                device,
                queue,
                &[Image::decode(include_bytes!(
                    "../../../../res/assets/toon01.png"
                ))?],
            ),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            repeat: device.create_sampler(&wgpu::SamplerDescriptor {
                anisotropy_clamp: 16,
                ..repeat.clone()
            }),
            base_level: device.create_sampler(&wgpu::SamplerDescriptor {
                lod_max_clamp: 0.0,
                ..repeat.clone()
            }),
            picture_sampler: device.create_sampler(&repeat),
            grid: {
                let data = bytes(&grid_vertices());
                let buf = empty_buffer(device, wgpu::BufferUsages::VERTEX, data.len() as u64);
                queue.write_buffer(&buf, 0, &data);
                buf
            },
            device: device.clone(),
            queue: queue.clone(),
            shader,
            material_layout,
            layout,
            scene_buf,
            scene_layout,
            scene_group,
            light_layout,
            light_group,
            shadow_map,
            shadow_map_size,
            pipelines: HashMap::new(),
            pipelines_created: 0,
            models: HashMap::new(),
            picture: None,
            movie: None,
            capture: None,
            targets: None,
        };
        match pollster::block_on(error_scope.pop()) {
            Some(e) => Err(format!("wgpu: {e}")),
            None => Ok(renderer),
        }
    }

    /// How many render pipelines this renderer has built. A frame at a sample count seen before
    /// builds none.
    pub fn pipelines_created(&self) -> usize {
        self.pipelines_created
    }

    /// Draws `frame` into `target`, a view of a `frame.width` x `frame.height`
    /// [`Rgba8Unorm`](wgpu::TextureView) texture with `RENDER_ATTACHMENT` usage, and submits the
    /// work. The queue orders it before whatever the caller submits next, so the caller can sample
    /// or present the texture right after.
    ///
    /// `sample_count` (1, 2, 4 or 8, as the device supports) is hardware multisampling, resolved
    /// into `target`; `frame.samples` is not used. `frame.background` clears the target and
    /// `frame.pixel_offset` shifts the picture as in [`render_frame`](Renderer::render_frame).
    pub fn render_into(
        &mut self,
        target: &wgpu::TextureView,
        frame: &Frame,
        sample_count: u32,
    ) -> Result<(), String> {
        self.render_into_with(target, frame, &Stage::legacy(frame), sample_count)
    }

    /// [`render_into`](Renderer::render_into) with the passes of `stage`.
    pub fn render_into_with(
        &mut self,
        target: &wgpu::TextureView,
        frame: &Frame,
        stage: &Stage,
        sample_count: u32,
    ) -> Result<(), String> {
        self.render_selected(target, frame, stage, sample_count, StandardDraw::default())
    }

    /// MME が材質ごとに本体と輪郭を別々に描画する場合の標準パス。
    pub fn render_selected(
        &mut self,
        target: &wgpu::TextureView,
        frame: &Frame,
        stage: &Stage,
        sample_count: u32,
        draw: StandardDraw<'_>,
    ) -> Result<(), String> {
        check(frame)?;
        if !matches!(sample_count, 1 | 2 | 4 | 8) {
            return Err(format!("unsupported sample count {sample_count}"));
        }
        let error_scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.upload(frame, stage).map_err(|e| e.to_string())?;
        let intermediate = self.capture_target(target, stage.capture_mode);
        let output = intermediate.as_ref().unwrap_or(target);
        let mut encoder = self.encode(
            (output, None),
            frame,
            stage,
            (None, sample_count, false),
            draw,
            None,
        );
        if matches!(stage.capture_mode, 1 | 2) {
            self.capture(stage.capture_mode, output, &mut encoder);
            if intermediate.is_some() {
                wgpu::util::TextureBlitter::new(&self.device, COLOR_FORMAT).copy(
                    &self.device,
                    &mut encoder,
                    output,
                    target,
                );
            }
        }
        self.queue.submit([encoder.finish()]);
        finish(error_scope)
    }

    /// Draws the standard layer with the existing color and depth attachments.
    pub fn render_selected_loaded(
        &mut self,
        color: &wgpu::Texture,
        depth: &wgpu::Texture,
        frame: &Frame,
        stage: &Stage,
        draw: StandardDraw<'_>,
    ) -> Result<(), String> {
        check(frame)?;
        self.upload(frame, stage)
            .map_err(|error| error.to_string())?;
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let color_view = color.create_view(&Default::default());
        let depth_view = depth.create_view(&Default::default());
        let encoder = self.encode(
            (&color_view, Some((&depth_view, color.format()))),
            frame,
            stage,
            (None, color.sample_count(), false),
            draw,
            None,
        );
        self.queue.submit([encoder.finish()]);
        finish(scope)
    }

    /// Draws `frame` and returns `width * height * 4` RGBA8 bytes, top row first: one render per
    /// entry of `frame.samples` (no multisampling), averaged in linear light.
    pub fn render_frame(&mut self, frame: &Frame) -> Result<Vec<u8>, String> {
        self.render_frame_with(frame, &Stage::legacy(frame))
    }

    /// [`render_frame`](Renderer::render_frame) with the passes of `stage`.
    pub fn render_frame_with(&mut self, frame: &Frame, stage: &Stage) -> Result<Vec<u8>, String> {
        self.render_samples(frame, stage, true)
    }

    /// Resolve a grid layer in render target values, including coverage alpha.
    pub fn render_grid_layer(&mut self, frame: &Frame, stage: &Stage) -> Result<Vec<u8>, String> {
        self.render_samples(frame, stage, false)
    }

    fn render_samples(
        &mut self,
        frame: &Frame,
        stage: &Stage,
        linear: bool,
    ) -> Result<Vec<u8>, String> {
        check(frame)?;
        if frame.samples.is_empty() {
            return Err("empty frame".into());
        }
        let (width, height) = (frame.width, frame.height);
        let error_scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.upload(frame, stage).map_err(|e| e.to_string())?;

        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("target"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let row_bytes = width * 4;
        let padded_row = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let read_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(padded_row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let target_view = target.create_view(&Default::default());
        let outline = linear
            .then(|| outline_resolve::OutlineResolve::new(frame, stage))
            .flatten();
        let mut body_samples = Vec::new();
        let body_stage = Stage {
            suppress_outlines: true,
            ..*stage
        };
        let draw_stage = if outline.is_some() {
            &body_stage
        } else {
            stage
        };

        let to_linear = srgb_to_linear_table();
        let mut sum = vec![0f32; (width * height * 4) as usize];
        for sample in frame.samples {
            let shift = sample_shift(frame.pixel_offset, *sample);
            let mut encoder = self.encode(
                (&target_view, None),
                frame,
                draw_stage,
                (Some(shift), 1, outline.is_some()),
                StandardDraw::default(),
                None,
            );
            encoder.copy_texture_to_buffer(
                target.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &read_buf,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(padded_row),
                        rows_per_image: Some(height),
                    },
                },
                size,
            );
            self.queue.submit([encoder.finish()]);

            let slice = read_buf.slice(..);
            let (tx, rx) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            self.device
                .poll(wgpu::PollType::wait_indefinitely())
                .map_err(|e| format!("poll: {e}"))?;
            rx.recv()
                .map_err(|e| e.to_string())?
                .map_err(|e| format!("map readback buffer: {e}"))?;
            {
                let mapped = slice
                    .get_mapped_range()
                    .map_err(|e| format!("read readback buffer: {e}"))?;
                let mut body_sample = Vec::new();
                for (y, row) in mapped
                    .chunks(padded_row as usize)
                    .take(height as usize)
                    .enumerate()
                {
                    if outline.is_some() {
                        body_sample.extend(
                            row[..row_bytes as usize]
                                .chunks_exact(4)
                                .map(|rgba| <[u8; 4]>::try_from(rgba).unwrap()),
                        );
                        continue;
                    }
                    let out = &mut sum[y * row_bytes as usize..][..row_bytes as usize];
                    for (k, (s, &p)) in out.iter_mut().zip(row).enumerate() {
                        // Alpha is averaged as it is; the colors in linear light.
                        *s += if !linear || k % 4 == 3 {
                            f32::from(p) / 255.0
                        } else {
                            to_linear[usize::from(p)]
                        };
                    }
                }
                if outline.is_some() {
                    body_samples.push(body_sample);
                }
            }
            read_buf.unmap();
        }
        if let Some(outline) = outline {
            outline.composite(frame, &mut body_samples);
            for sample in body_samples {
                for (k, (total, value)) in
                    sum.iter_mut().zip(sample.into_iter().flatten()).enumerate()
                {
                    *total += if k % 4 == 3 {
                        f32::from(value) / 255.0
                    } else {
                        to_linear[usize::from(value)]
                    };
                }
            }
        }
        let n = frame.samples.len() as f32;
        let pixels: Vec<u8> = sum
            .iter()
            .enumerate()
            .map(|(k, &s)| {
                let v = s / n;
                let v = if !linear || k % 4 == 3 {
                    v
                } else {
                    linear_to_srgb(v)
                };
                (v * 255.0).round().clamp(0.0, 255.0) as u8
            })
            .collect();
        if matches!(stage.capture_mode, 1 | 2) {
            if frame.samples.len() > 1 {
                self.queue.write_texture(
                    target.as_image_copy(),
                    &pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row_bytes),
                        rows_per_image: Some(height),
                    },
                    size,
                );
            }
            let mut encoder = self.device.create_command_encoder(&Default::default());
            self.capture(stage.capture_mode, &target_view, &mut encoder);
            self.queue.submit([encoder.finish()]);
        }
        finish(error_scope)?;
        Ok(pixels)
    }

    pub(crate) fn observe(&mut self, frame: &Frame, stage: &Stage) -> Result<Vec<Draw>, String> {
        check(frame)?;
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        self.upload(frame, stage).map_err(|e| e.to_string())?;
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("draw observer"),
            size: wgpu::Extent3d {
                width: frame.width,
                height: frame.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let mut draws = Vec::new();
        let encoder = self.encode(
            (&view, None),
            frame,
            stage,
            (None, 1, false),
            StandardDraw::default(),
            Some(&mut draws),
        );
        self.queue.submit([encoder.finish()]);
        finish(scope)?;
        Ok(draws)
    }

    fn next_key(seen: &mut HashMap<u64, u32>, id: u64) -> Key {
        let n = seen.entry(id).or_default();
        let key = (id, *n);
        *n += 1;
        key
    }

    /// The keys of the models of `frame`, in order.
    fn keys(frame: &Frame) -> Vec<Key> {
        let mut seen = HashMap::new();
        frame
            .models
            .iter()
            .map(|(mesh, _)| Self::next_key(&mut seen, mesh.id))
            .collect()
    }

    /// Creates the buffers of the models that are new, writes this frame's vertices and material
    /// values into all of them, and drops the models the frame does not list.
    fn upload(&mut self, frame: &Frame, stage: &Stage) -> Result<(), ModelUploadError> {
        let keys = Self::keys(frame);
        let edge_view = EdgeView {
            world: frame.view.edge_world.concat().try_into().expect("4 x 4"),
            camera_position: frame.view.edge_origin,
            fov: frame.view.edge_fov,
            self_shadow: stage.self_shadow.is_some_and(|s| s.shades()),
        };
        for (&(mesh, pose), key) in frame.models.iter().zip(&keys) {
            if !self.models.contains_key(key) {
                let prepared = self.prepare(mesh)?;
                self.models.insert(*key, prepared);
            }
            let skin = mesh.skinned(pose, &edge_view);
            let stride = skin.stride();
            let body: Vec<f32> = skin
                .main
                .chunks(stride)
                .flat_map(|v| v[..8].iter().copied())
                .collect();
            let edge_data: Vec<u8> = skin
                .edge
                .iter()
                .flat_map(|e| {
                    let color = e.diffuse.to_le_bytes();
                    let p = e.position.map(f32::to_ne_bytes);
                    [p[0], p[1], p[2], color].concat()
                })
                .collect();
            // The morphed rgb is in diffuse_mirror, the morphed alpha in diffuse.
            let diffuse = |m: &mds_skin::Material| {
                [
                    m.diffuse_mirror[0],
                    m.diffuse_mirror[1],
                    m.diffuse_mirror[2],
                    if stage.transparent_models {
                        0.5
                    } else {
                        m.diffuse[3]
                    },
                ]
            };
            // 同じ頂点が複数の面で異なる角を占めるため、ワイヤー表示時だけ面順に展開する。
            if stage.wireframe && self.models[key].wire_vertices.is_none() {
                let wire = self.model_resource(ModelResource::Vertices, || {
                    empty_buffer(
                        &self.device,
                        wgpu::BufferUsages::VERTEX,
                        mesh.indices.len() as u64 * BODY_STRIDE,
                    )
                })?;
                self.models.get_mut(key).unwrap().wire_vertices = Some(wire);
            }
            let p = self.models.get_mut(key).expect("inserted above");
            if !stage.wireframe {
                p.wire_vertices = None;
            }
            if let Some(buffer) = &p.wire_vertices {
                let mut data = Vec::with_capacity(mesh.indices.len() * BODY_STRIDE as usize);
                for &index in &mesh.indices {
                    let start = index as usize * 8;
                    let vertex = body.get(start..start + 8).unwrap_or(&[0.0; 8]);
                    for x in vertex {
                        data.extend_from_slice(&x.to_ne_bytes());
                    }
                }
                self.queue.write_buffer(buffer, 0, &data);
            }
            self.queue.write_buffer(&p.vertices, 0, &bytes(&body));
            self.queue.write_buffer(&p.edge_vertices, 0, &edge_data);
            for (k, (m, (buf, _))) in skin.materials.iter().zip(&p.materials).enumerate() {
                let material = &mesh.materials[k];
                let t = &material.textures;
                let shared_toon01 = t.toon.is_none()
                    && material
                        .names
                        .toon
                        .as_deref()
                        .is_some_and(|name| name.eq_ignore_ascii_case("toon01.bmp"));
                let params = [
                    f32::from(u8::from(t.texture.is_some())),
                    t.sphere
                        .as_ref()
                        .map_or(0.0, |(_, mode)| *mode as u8 as f32),
                    f32::from(u8::from(mesh.materials[k].flags & FLAG_SHADOW_RECEIVE != 0)),
                    f32::from(u8::from(stage.wireframe)),
                ];
                let u = [
                    diffuse(m).as_slice(),
                    &[m.ambient[0], m.ambient[1], m.ambient[2], 1.0],
                    &[
                        m.specular[0],
                        m.specular[1],
                        m.specular[2],
                        m.specular_power,
                    ],
                    &params,
                    &[0.0, 0.0, 0.0, f32::from(shared_toon01)],
                ]
                .concat();
                self.queue.write_buffer(buf, 0, &bytes(&u));
            }
            p.edge_drawn = mesh
                .materials
                .iter()
                .zip(&skin.materials)
                .map(|(m, sm)| {
                    m.flags & FLAG_EDGE != 0 && (!skin.is_pmx() || sm.edge_color[3] > 0.0)
                })
                .collect();
            p.alpha = skin.materials.iter().map(|m| diffuse(m)[3]).collect();
        }
        if let Some(pic) = &stage.picture {
            if !self
                .picture
                .as_ref()
                .is_some_and(|(img, _, _)| Arc::ptr_eq(img, pic.image))
            {
                let (w, h) = PICTURE_TEXTURE;
                let view = texture(
                    &self.device,
                    &self.queue,
                    &pic.image.resized(w, h).mip_chain(),
                );
                let (buf, [group]) = self
                    .material_groups(
                        vec![[view, self.white.clone(), self.toon.clone()]],
                        [&self.picture_sampler],
                    )
                    .pop()
                    .expect("one group");
                self.picture = Some((pic.image.clone(), buf, group));
            }
            let (_, buf, _) = self.picture.as_ref().expect("set above");
            self.queue.write_buffer(buf, 0, &bytes(&pic.rect));
        }
        if let Some(movie) = &stage.movie {
            self.upload_movie(movie);
        } else {
            self.movie = None;
        }
        let accessory_keys = Self::accessory_keys(stage);
        for (a, key) in stage.accessories.iter().zip(&accessory_keys) {
            let screen = if !a
                .mesh
                .accessory
                .materials
                .iter()
                .any(|m| m.texture.kind == mds_accessory::TextureKind::Screen)
            {
                None
            } else if stage.capture_mode == 3 {
                self.movie.as_ref().map(|m| &m.display)
            } else {
                self.capture.as_ref().map(|c| &c.display)
            };
            if self
                .models
                .get(key)
                .is_none_or(|p| p.screen.as_ref() != screen)
            {
                let prepared = self.prepare_accessory(a.mesh, screen);
                self.models.insert(*key, prepared);
            }
            let w = a.world;
            let shadow_normal = a.state.shadow_enabled && accessory_effect_lighting(stage);
            let body: Vec<f32> = a
                .mesh
                .accessory
                .vertices
                .iter()
                .flat_map(|v| {
                    let [x, y, z] = v.position;
                    let p: [f32; 3] =
                        std::array::from_fn(|c| x * w[c] + y * w[4 + c] + z * w[8 + c] + w[12 + c]);
                    let [x, y, z] = v.normal;
                    let n = view::normalize(std::array::from_fn(|c| {
                        let linear = x * w[c] + y * w[4 + c] + z * w[8 + c];
                        // The legacy shadow shader reads a FLOAT3 normal as float4 (w = 1).
                        if shadow_normal {
                            linear + w[12 + c]
                        } else {
                            linear
                        }
                    }));
                    [
                        p[0],
                        p[1],
                        p[2],
                        n[0],
                        n[1],
                        n[2],
                        v.texcoord[0],
                        v.texcoord[1],
                    ]
                })
                .collect();
            let p = self.models.get_mut(key).expect("inserted above");
            self.queue.write_buffer(&p.vertices, 0, &bytes(&body));
            p.alpha.clear();
            for ((m, (buf, _)), t) in a
                .mesh
                .accessory
                .materials
                .iter()
                .zip(&p.materials)
                .zip(&a.mesh.textures)
            {
                let use_screen =
                    screen.is_some() && m.texture.kind == mds_accessory::TextureKind::Screen;
                let alpha = mds_accessory::transform::drawn_alpha(m, a.state.opacity);
                p.alpha.push(alpha);
                let params = [
                    f32::from(u8::from(t.texture.is_some() || use_screen)),
                    t.sphere
                        .as_ref()
                        .map_or(0.0, |(_, mode)| *mode as u8 as f32),
                    f32::from(u8::from(a.state.shadow_enabled)),
                    stage.ground_shadow.map_or(1.0, |g| g.ambient),
                ];
                let [dr, dg, db, _] = m.diffuse;
                let [sr, sg, sb, _] = m.specular;
                let u = [
                    [dr, dg, db, alpha],
                    m.ambient,
                    [sr, sg, sb, m.power],
                    params,
                    m.emissive,
                ]
                .concat();
                self.queue.write_buffer(buf, 0, &bytes(&u));
            }
        }
        self.models
            .retain(|k, _| keys.contains(k) || accessory_keys.contains(k));
        Ok(())
    }

    // AviBgOverlayRefresh の StretchRect。デコードしたフレームだけを転送し、
    // 線形補間で 1024 四方の表示面に写す。同じサンプルでは位置だけを更新する。
    fn upload_movie(&mut self, movie: &crate::Picture<'_>) {
        let frame = movie.image;
        if let Some(layer) = self
            .movie
            .as_ref()
            .filter(|layer| Arc::ptr_eq(&layer.frame, frame))
        {
            self.queue.write_buffer(&layer.rect, 0, &bytes(&movie.rect));
            return;
        }
        let limit = self.device.limits().max_texture_dimension_2d;
        let reduced;
        let pixels = if frame.width > limit || frame.height > limit {
            reduced = frame.resized(PICTURE_TEXTURE.0, PICTURE_TEXTURE.1);
            &reduced
        } else {
            frame.as_ref()
        };
        if let Some(layer) = self.movie.as_mut().filter(|layer| {
            layer.source.texture().width() == pixels.width
                && layer.source.texture().height() == pixels.height
        }) {
            upload_image(&self.queue, layer.source.texture(), 0, pixels);
            layer.frame = frame.clone();
        } else {
            let source = texture(&self.device, &self.queue, std::slice::from_ref(pixels));
            let display = self
                .device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("AVI background"),
                    size: wgpu::Extent3d {
                        width: PICTURE_TEXTURE.0,
                        height: PICTURE_TEXTURE.1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: COLOR_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default());
            let (rect, [group]) = self
                .material_groups(
                    vec![[display.clone(), self.white.clone(), self.toon.clone()]],
                    [&self.picture_sampler],
                )
                .pop()
                .expect("one group");
            let blitter = wgpu::util::TextureBlitterBuilder::new(&self.device, COLOR_FORMAT)
                .sample_type(wgpu::FilterMode::Linear)
                .build();
            self.movie = Some(MovieLayer {
                frame: frame.clone(),
                source,
                display,
                blitter,
                rect,
                group,
            });
        }
        let layer = self.movie.as_ref().expect("movie surface created");
        let mut encoder = self.device.create_command_encoder(&Default::default());
        layer
            .blitter
            .copy(&self.device, &mut encoder, &layer.source, &layer.display);
        self.queue.submit([encoder.finish()]);
        self.queue.write_buffer(&layer.rect, 0, &bytes(&movie.rect));
    }

    /// The keys of the accessories of `stage`, in order.
    fn accessory_keys(stage: &Stage) -> Vec<Key> {
        let mut seen: HashMap<u64, u32> = HashMap::new();
        stage
            .accessories
            .iter()
            .map(|a| {
                let n = seen.entry(a.mesh.id).or_default();
                *n += 1;
                (a.mesh.id, *n - 1)
            })
            .collect()
    }

    /// Buffers for an accessory: its faces ordered by material, as `DrawSubset` draws them.
    fn prepare_accessory(
        &self,
        mesh: &crate::AccessoryMesh,
        screen: Option<&wgpu::TextureView>,
    ) -> Prepared {
        let device = &self.device;
        let acc = &mesh.accessory;
        let mut indices = Vec::with_capacity(acc.indices.len());
        let ranges = (0..acc.materials.len())
            .map(|k| {
                let start = indices.len() as u32;
                for f in acc.subset_faces(k) {
                    indices.extend_from_slice(&acc.indices[3 * f..3 * f + 3]);
                }
                (start, indices.len() as u32 - start)
            })
            .collect();
        let index_data: Vec<u8> = indices.iter().flat_map(|i| i.to_ne_bytes()).collect();
        let index_buf = empty_buffer(device, wgpu::BufferUsages::INDEX, index_data.len() as u64);
        self.queue.write_buffer(&index_buf, 0, &index_data);
        let mut uploaded = HashMap::new();
        let views = mesh
            .textures
            .iter()
            .zip(&acc.materials)
            .map(|(t, m)| {
                let fallback = if m.texture.kind == mds_accessory::TextureKind::Screen {
                    screen.unwrap_or(&self.white)
                } else {
                    &self.white
                };
                let sphere = t.sphere.as_ref().map(|(img, _)| img.clone());
                [
                    self.view_of(&mut uploaded, &t.texture, fallback),
                    self.view_of(&mut uploaded, &sphere, &self.white),
                    self.toon.clone(),
                ]
            })
            .collect();
        Prepared {
            screen: screen.cloned(),
            wire_vertices: None,
            vertices: empty_buffer(
                device,
                wgpu::BufferUsages::VERTEX,
                acc.vertices.len() as u64 * BODY_STRIDE,
            ),
            edge_vertices: empty_buffer(device, wgpu::BufferUsages::VERTEX, 4),
            indices: index_buf,
            materials: self.material_groups(views, [&self.repeat, &self.base_level]),
            edge_drawn: Vec::new(),
            alpha: Vec::new(),
            ranges,
        }
    }

    /// The GPU texture of `img` (made once per image), or `default`.
    fn view_of(
        &self,
        uploaded: &mut HashMap<*const Image, wgpu::TextureView>,
        img: &Option<Arc<Image>>,
        default: &wgpu::TextureView,
    ) -> wgpu::TextureView {
        img.as_ref().map_or(default.clone(), |img| {
            uploaded
                .entry(Arc::as_ptr(img))
                .or_insert_with(|| texture(&self.device, &self.queue, &img.mip_chain()))
                .clone()
        })
    }

    /// A uniform buffer and a bind group per material, over its texture, sphere and toon views.
    fn material_groups<const N: usize>(
        &self,
        views: Vec<[wgpu::TextureView; 3]>,
        samplers: [&wgpu::Sampler; N],
    ) -> Vec<(wgpu::Buffer, [wgpu::BindGroup; N])> {
        views
            .iter()
            .map(|[tex, sphere, toon]| {
                let buf = empty_buffer(&self.device, wgpu::BufferUsages::UNIFORM, MATERIAL_BYTES);
                let group = samplers.map(|texture_sampler| {
                    self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: None,
                        layout: &self.material_layout,
                        entries: &[
                            bind_entry(0, buf.as_entire_binding()),
                            bind_entry(1, wgpu::BindingResource::TextureView(tex)),
                            bind_entry(2, wgpu::BindingResource::TextureView(sphere)),
                            bind_entry(3, wgpu::BindingResource::TextureView(toon)),
                            bind_entry(4, wgpu::BindingResource::Sampler(texture_sampler)),
                            bind_entry(5, wgpu::BindingResource::Sampler(&self.sampler)),
                            bind_entry(6, wgpu::BindingResource::TextureView(&self.toon01)),
                        ],
                    })
                });
                (buf, group)
            })
            .collect()
    }

    /// The bytes of the largest buffer and the side of the largest texture that `mesh` takes.
    pub fn needs(mesh: &Mesh) -> (u64, u32) {
        let vertices = mesh.vertex_count() as u64 * BODY_STRIDE.max(EDGE_STRIDE);
        let pictures = mesh.materials.iter().flat_map(|m| {
            let t = &m.textures;
            let sphere = t.sphere.as_ref().map(|(image, _)| image);
            [t.texture.as_ref(), sphere, t.toon.as_ref()]
        });
        let sides = pictures
            .flatten()
            .map(|image| image.width.max(image.height));
        (
            vertices.max(mesh.indices.len() as u64 * 4),
            sides.max().unwrap_or(0),
        )
    }

    /// 読み込んだメッシュを最初の描画と同じバッファで準備する。
    /// 途中で失敗した場合は、それまでのシーンのバッファを保持する。
    pub fn prepare_models<'a>(
        &mut self,
        meshes: impl IntoIterator<Item = &'a Mesh>,
    ) -> Result<(), ModelUploadError> {
        let mut ready = Vec::new();
        let mut seen = HashMap::new();
        for mesh in meshes {
            let key = Self::next_key(&mut seen, mesh.id);
            if !self.models.contains_key(&key) {
                ready.push((key, self.prepare(mesh)?));
            }
        }
        self.models
            .retain(|(id, n), _| seen.get(id).is_some_and(|count| n < count));
        self.models.extend(ready);
        Ok(())
    }

    // wgpu は確保に失敗してもハンドルを返す。書き込みやキャッシュへの登録の前に確認する。
    fn model_resource<T>(
        &self,
        resource: ModelResource,
        create: impl FnOnce() -> T,
    ) -> Result<T, ModelUploadError> {
        let memory = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let internal = self.device.push_error_scope(wgpu::ErrorFilter::Internal);
        let validation = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let value = create();
        let validation = pollster::block_on(validation.pop());
        let internal = pollster::block_on(internal.pop());
        let memory = pollster::block_on(memory.pop());
        match memory.or(internal).or(validation) {
            Some(cause) => Err(ModelUploadError { resource, cause }),
            None => Ok(value),
        }
    }

    fn prepare(&self, mesh: &Mesh) -> Result<Prepared, ModelUploadError> {
        let count = mesh.vertex_count() as u64;
        let vertices = self.model_resource(ModelResource::Vertices, || {
            empty_buffer(
                &self.device,
                wgpu::BufferUsages::VERTEX,
                count * BODY_STRIDE,
            )
        })?;
        let edge_vertices = self.model_resource(ModelResource::EdgeVertices, || {
            empty_buffer(
                &self.device,
                wgpu::BufferUsages::VERTEX,
                count * EDGE_STRIDE,
            )
        })?;
        let indices = self.model_resource(ModelResource::Indices, || {
            empty_buffer(
                &self.device,
                wgpu::BufferUsages::INDEX,
                mesh.indices.len() as u64 * 4,
            )
        })?;
        self.model_resource(ModelResource::IndexData, || {
            let data: Vec<u8> = mesh.indices.iter().flat_map(|i| i.to_ne_bytes()).collect();
            self.queue.write_buffer(&indices, 0, &data);
        })?;
        let materials = self.model_resource(ModelResource::Materials, || {
            let mut uploaded = HashMap::new();
            let views = mesh
                .materials
                .iter()
                .map(|m| {
                    let t = &m.textures;
                    let sphere = t.sphere.as_ref().map(|(img, _)| img.clone());
                    [
                        self.view_of(&mut uploaded, &t.texture, &self.white),
                        self.view_of(&mut uploaded, &sphere, &self.white),
                        self.view_of(&mut uploaded, &t.toon, &self.toon),
                    ]
                })
                .collect();
            self.material_groups(views, [&self.repeat, &self.base_level])
        })?;
        Ok(Prepared {
            screen: None,
            wire_vertices: None,
            vertices,
            edge_vertices,
            indices,
            materials,
            edge_drawn: Vec::new(),
            alpha: Vec::new(),
            ranges: Vec::new(),
        })
    }

    /// The pipelines for `samples` and the depth and multisample targets for `size`, built if the
    /// last call did not have them.
    fn ensure(&mut self, size: (u32, u32), samples: u32, format: wgpu::TextureFormat) {
        let key = (samples, format);
        if !self.pipelines.contains_key(&key) {
            let pipelines = self.build_pipelines(samples, format);
            self.pipelines.insert(key, pipelines);
            self.pipelines_created += PIPELINES_PER_SET;
        }
        if self
            .targets
            .as_ref()
            .is_none_or(|t| t.size != size || t.samples != samples)
        {
            let make = |label, format, usage| {
                self.device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some(label),
                        size: wgpu::Extent3d {
                            width: size.0,
                            height: size.1,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: samples,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
            };
            self.targets = Some(Targets {
                size,
                samples,
                depth: make(
                    "depth",
                    DEPTH_FORMAT,
                    wgpu::TextureUsages::RENDER_ATTACHMENT,
                ),
                color: (samples > 1).then(|| {
                    make(
                        "multisample color",
                        COLOR_FORMAT,
                        wgpu::TextureUsages::RENDER_ATTACHMENT,
                    )
                }),
            });
        }
    }

    fn build_pipelines(&self, samples: u32, format: wgpu::TextureFormat) -> Pipelines {
        let body_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
        let edge_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4Bgra];
        let pipeline_in = |layout: &wgpu::PipelineLayout,
                           vs: &str,
                           fs: &str,
                           (stride, attrs): (u64, &[wgpu::VertexAttribute]),
                           cull: Option<wgpu::Face>,
                           blend: Option<wgpu::BlendState>,
                           depth: wgpu::DepthStencilState| {
            self.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(vs),
                    layout: Some(layout),
                    vertex: wgpu::VertexState {
                        module: &self.shader,
                        entry_point: Some(vs),
                        compilation_options: Default::default(),
                        // A stride of 0: no vertex buffer (the picture quad).
                        buffers: &[(stride > 0).then_some(wgpu::VertexBufferLayout {
                            array_stride: stride,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: attrs,
                        })][..usize::from(stride > 0)],
                    },
                    // PMX front faces are clockwise.
                    primitive: wgpu::PrimitiveState {
                        front_face: wgpu::FrontFace::Cw,
                        cull_mode: cull,
                        ..Default::default()
                    },
                    depth_stencil: Some(depth),
                    multisample: wgpu::MultisampleState {
                        count: samples,
                        ..Default::default()
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &self.shader,
                        entry_point: Some(fs),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        };
        let pipeline = |vs: &str,
                        fs: &str,
                        vertices: (u64, &[wgpu::VertexAttribute]),
                        cull: Option<wgpu::Face>,
                        blend: Option<wgpu::BlendState>,
                        depth: wgpu::DepthStencilState| {
            pipeline_in(&self.layout, vs, fs, vertices, cull, blend, depth)
        };
        // The grid and the display read the scene group only.
        let scene_only = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&self.scene_layout)],
                immediate_size: 0,
            });
        let alpha = Some(wgpu::BlendState::ALPHA_BLENDING);
        // 加算分は背景を隠さない。MME がこの面を合成するときも元の被覆率を使う。
        let additive = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let body_layout = (BODY_STRIDE, &body_attrs[..]);
        let opaque = || depth_state(true, Default::default());
        let surface = |fs, cull, blend| pipeline("vs_main", fs, body_layout, cull, blend, opaque());
        let edge = |compare| {
            pipeline(
                "vs_edge",
                "fs_edge",
                (EDGE_STRIDE, &edge_attrs[..]),
                Some(wgpu::Face::Front),
                alpha,
                wgpu::DepthStencilState {
                    depth_compare: Some(compare),
                    ..opaque()
                },
            )
        };
        // A ground shadow pixel is blended once however many triangles cover it: the first
        // marks the stencil and the rest fail the test. The shadow writes depth, so the bottom of
        // a model behind its plane is hidden (golden2 `groundshadow-*.png`: the models' last two
        // rows show the shadow over white).
        let once = wgpu::StencilFaceState {
            compare: wgpu::CompareFunction::Equal,
            fail_op: wgpu::StencilOperation::Keep,
            depth_fail_op: wgpu::StencilOperation::Keep,
            pass_op: wgpu::StencilOperation::IncrementClamp,
        };
        let shadow_stencil = wgpu::StencilState {
            front: once,
            back: once,
            read_mask: 0xff,
            write_mask: 0xff,
        };
        let shadow = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("vs_shadow"),
                layout: Some(&self.light_layout),
                vertex: wgpu::VertexState {
                    module: &self.shader,
                    entry_point: Some("vs_shadow"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: BODY_STRIDE,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &body_attrs,
                    })],
                },
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: SHADOW_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: None,
                multiview_mask: None,
                cache: None,
            });
        let line_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4, 3 => Float32x2];
        Pipelines {
            shadow,
            line: pipeline_in(
                &scene_only,
                "vs_line",
                "fs_edge",
                (LINE_STRIDE, &line_attrs[..]),
                None,
                None,
                opaque(),
            ),
            display: pipeline_in(
                &scene_only,
                "vs_display",
                "fs_display",
                (0, &[]),
                None,
                None,
                depth_state(false, Default::default()),
            ),
            body: surface("fs_main", Some(wgpu::Face::Back), alpha),
            body_two_sided: surface("fs_main", None, alpha),
            additive: surface("fs_main", Some(wgpu::Face::Back), additive),
            additive_rear: surface("fs_main", Some(wgpu::Face::Front), additive),
            additive_two_sided: surface("fs_main", None, additive),
            // RenderModelsFixed は輪郭を描く直前だけ LESS に変更する。
            // RenderModelsEffect は本体の LESSEQUAL を保つ。
            edge_fixed: edge(wgpu::CompareFunction::Less),
            edge_effect: edge(wgpu::CompareFunction::LessEqual),
            ground_shadow_edge: pipeline(
                "vs_ground_shadow_edge",
                "fs_ground_shadow",
                (EDGE_STRIDE, &edge_attrs[..]),
                None,
                alpha,
                depth_state(true, shadow_stencil),
            ),
            accessory: surface("fs_accessory", Some(wgpu::Face::Back), alpha),
            accessory_additive: surface("fs_accessory", Some(wgpu::Face::Back), additive),
            picture: pipeline(
                "vs_picture",
                "fs_picture",
                (0, &[]),
                None,
                None,
                depth_state(false, Default::default()),
            ),
        }
    }

    /// アップロード済みのモデルを描く。個別に描画するサンプルのシフトを
    /// 指定しなければ、ハードウェアのサンプル配置とフレームのオフセットを使う。
    fn encode(
        &mut self,
        (target, shared): (
            &wgpu::TextureView,
            Option<(&wgpu::TextureView, wgpu::TextureFormat)>,
        ),
        frame: &Frame,
        stage: &Stage,
        (sample_shift, samples, outline_compat): (Option<[f32; 2]>, u32, bool),
        draw: StandardDraw<'_>,
        mut observer: Option<&mut Vec<Draw>>,
    ) -> wgpu::CommandEncoder {
        let world = frame.view.edge_world;
        let mut note = |model, kind, start, primitives, matrix: &dyn Fn() -> view::Mat| {
            if let Some(draws) = observer.as_deref_mut() {
                draws.push(Draw {
                    model,
                    kind,
                    world: matrix(),
                    start,
                    primitives,
                });
            }
        };
        let (width, height) = (frame.width, frame.height);
        let format = shared.map_or(COLOR_FORMAT, |(_, format)| format);
        self.ensure((width, height), samples, format);
        if stage.shadow_map != self.shadow_map_size {
            (self.shadow_map, self.scene_group) = shadow_map(
                &self.device,
                &self.scene_layout,
                &self.scene_buf,
                stage.shadow_map,
            );
            self.shadow_map_size = stage.shadow_map;
        }
        let shift = sample_shift.unwrap_or(frame.pixel_offset);
        let separate_samples = sample_shift.is_some() && frame.samples.len() > 1;
        self.queue.write_buffer(
            &self.scene_buf,
            0,
            &scene_data(frame, stage, shift, separate_samples, outline_compat),
        );
        let pipelines = &self.pipelines[&(samples, format)];
        let targets = self.targets.as_ref().expect("ensured above");
        let [r, g, b, a] = frame.background.map(|c| f64::from(c) / 255.0);
        let (view, resolve_target, store) = match (&targets.color, shared) {
            (Some(color), None) => (color, Some(target), wgpu::StoreOp::Discard),
            _ => (target, None, wgpu::StoreOp::Store),
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let projected = draw
            .shadow_map
            .map(|map| scene_group(&self.device, &self.scene_layout, &self.scene_buf, map));
        if projected.is_none() && self_shadow_map(stage).is_some() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("self-shadow map"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_map,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipelines.shadow);
            pass.set_bind_group(0, &self.light_group, &[]);
            // 旧 MME は対象オブジェクトが未設定のアクセサリを保留する。
            // 影マップへの実描画はモデルだけ（tools/renderer-replay）。
            for (index, (&(mesh, _), key)) in frame.models.iter().zip(Self::keys(frame)).enumerate()
            {
                let res = &self.models[&key];
                pass.set_index_buffer(res.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_vertex_buffer(0, res.vertices.slice(..));
                for (m, &alpha) in mesh.materials.iter().zip(&res.alpha) {
                    if m.count > 0 && alpha > 0.0 && m.flags & FLAG_SHADOW_CAST != 0 {
                        pass.draw_indexed(m.start..m.start + m.count, 0, 0..1);
                        note(Some(index), Kind::Body, m.start, m.count / 3, &|| world);
                    }
                }
            }
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mds-render"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target,
                    ops: wgpu::Operations {
                        load: shared
                            .map_or(wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }), |_| {
                                wgpu::LoadOp::Load
                            }),
                        store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: shared.map_or(&targets.depth, |(depth, _)| depth),
                    depth_ops: Some(wgpu::Operations {
                        load: shared.map_or(wgpu::LoadOp::Clear(1.0), |_| wgpu::LoadOp::Load),
                        store: shared.map_or(wgpu::StoreOp::Discard, |_| wgpu::StoreOp::Store),
                    }),
                    stencil_ops: Some(wgpu::Operations {
                        load: shared.map_or(wgpu::LoadOp::Clear(0), |_| wgpu::LoadOp::Load),
                        store: shared.map_or(wgpu::StoreOp::Discard, |_| wgpu::StoreOp::Store),
                    }),
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, projected.as_ref().unwrap_or(&self.scene_group), &[]);
            if let (Some(_), Some((_, _, group))) = (&stage.picture, &self.picture) {
                pass.set_pipeline(&pipelines.picture);
                pass.set_bind_group(1, group, &[]);
                pass.draw(0..6, 0..1);
            }
            if let (Some(_), Some(movie)) = (&stage.movie, &self.movie) {
                pass.set_pipeline(&pipelines.picture);
                pass.set_bind_group(1, &movie.group, &[]);
                pass.draw(0..6, 0..1);
            }
            // The grid first, as the app draws it (winprobe2's draw list of `groundshadow.pmm`).
            if stage.grid {
                pass.set_pipeline(&pipelines.line);
                pass.set_vertex_buffer(0, self.grid.slice(..));
                let vertices = grid_vertex_count();
                pass.draw(0..vertices, 0..1);
                // Each native line primitive is expanded to a six-vertex quad.
                note(None, Kind::Other, 0, vertices / 6, &|| world);
            }
            // The ground shadow first: the models then cover it where they stand in front of it.
            if !stage.transparent_models
                && stage.ground_shadow.is_some()
                && casts_ground_shadow(frame)
            {
                pass.set_stencil_reference(0);
                for (index, (&(mesh, _), key)) in
                    frame.models.iter().zip(Self::keys(frame)).enumerate()
                {
                    let res = &self.models[&key];
                    pass.set_index_buffer(res.indices.slice(..), wgpu::IndexFormat::Uint32);
                    // The edge buffer alone, the body not (winprobe2: `BeginProjectedGroundShadow`
                    // draws the hull of every model and no body), whatever the edge flag.
                    pass.set_pipeline(&pipelines.ground_shadow_edge);
                    pass.set_vertex_buffer(0, res.edge_vertices.slice(..));
                    for ((m, (_, group)), &alpha) in
                        mesh.materials.iter().zip(&res.materials).zip(&res.alpha)
                    {
                        if m.count > 0 && alpha > 0.0 && m.flags & FLAG_GROUND_SHADOW != 0 {
                            pass.set_bind_group(1, &group[usize::from(stage.disable_mipmaps)], &[]);
                            pass.draw_indexed(m.start..m.start + m.count, 0, 0..1);
                            note(Some(index), Kind::Edge, m.start, m.count / 3, &|| {
                                probe::ground_world(&frame.view, &frame.light)
                            });
                        }
                    }
                }
            }
            // Native draw order: all bodies precede the edge pass, including
            // when two different models overlap in the same frame.
            for kind in [Kind::Body, Kind::Edge] {
                if stage.hide_models
                    || (kind == Kind::Edge
                        && (stage.wireframe || stage.suppress_outlines || stage.transparent_models))
                {
                    continue;
                }
                for (index, (&(mesh, _), key)) in
                    frame.models.iter().zip(Self::keys(frame)).enumerate()
                {
                    let res = &self.models[&key];
                    pass.set_index_buffer(res.indices.slice(..), wgpu::IndexFormat::Uint32);
                    let additive = stage.additive_models.get(index).copied().unwrap_or(false);
                    if additive && kind == Kind::Edge {
                        continue;
                    }
                    let vertices = if kind == Kind::Body {
                        res.wire_vertices.as_ref().unwrap_or(&res.vertices)
                    } else {
                        &res.edge_vertices
                    };
                    pass.set_vertex_buffer(0, vertices.slice(..));
                    for (subset, ((m, (_, group)), (&alpha, &has_edge))) in mesh
                        .materials
                        .iter()
                        .zip(&res.materials)
                        .zip(res.alpha.iter().zip(&res.edge_drawn))
                        .enumerate()
                    {
                        let enabled = draw.models.get(index).is_none_or(|row| {
                            row.get(subset).is_some_and(|pass| {
                                if kind == Kind::Body {
                                    pass.body
                                } else {
                                    pass.edge
                                }
                            })
                        });
                        if m.count == 0 || !enabled {
                            continue;
                        }
                        let fixed = stage.self_shadow.is_none();
                        let pipeline = match kind {
                            Kind::Body if additive && alpha > 0.0 => {
                                if !fixed && m.effect_two_sided {
                                    &pipelines.additive_two_sided
                                } else {
                                    &pipelines.additive
                                }
                            }
                            Kind::Body if alpha > 0.0 && m.flags & FLAG_DOUBLE_SIDED != 0 => {
                                &pipelines.body_two_sided
                            }
                            Kind::Body if alpha > 0.0 => &pipelines.body,
                            Kind::Edge if has_edge && stage.self_shadow.is_none() => {
                                &pipelines.edge_fixed
                            }
                            Kind::Edge if has_edge => &pipelines.edge_effect,
                            _ => continue,
                        };
                        // 固定機能で半透明の加算を行う材質は裏面、表面の順に描く。
                        let rear =
                            (additive && fixed && alpha < 1.0).then_some(&pipelines.additive_rear);
                        for pipe in rear.into_iter().chain([pipeline]) {
                            pass.set_pipeline(pipe);
                            pass.set_bind_group(1, &group[usize::from(stage.disable_mipmaps)], &[]);
                            if stage.wireframe {
                                pass.draw(m.start..m.start + m.count, 0..1);
                            } else {
                                pass.draw_indexed(m.start..m.start + m.count, 0, 0..1);
                            }
                            note(Some(index), kind, m.start, m.count / 3, &|| world);
                        }
                    }
                }
            }
            for (index, (a, key)) in stage
                .accessories
                .iter()
                .zip(Self::accessory_keys(stage))
                .enumerate()
            {
                if !a.state.visible {
                    continue;
                }
                let res = &self.models[&key];
                pass.set_pipeline(if a.state.additive_blend {
                    &pipelines.accessory_additive
                } else {
                    &pipelines.accessory
                });
                pass.set_index_buffer(res.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_vertex_buffer(0, res.vertices.slice(..));
                for (subset, ((&(start, count), (_, group)), &alpha)) in res
                    .ranges
                    .iter()
                    .zip(&res.materials)
                    .zip(&res.alpha)
                    .enumerate()
                {
                    let enabled = draw
                        .accessories
                        .get(index)
                        .is_none_or(|row| row.get(subset).is_some_and(|pass| pass.body));
                    if enabled && count > 0 && alpha > 0.0 {
                        pass.set_bind_group(1, &group[usize::from(stage.disable_mipmaps)], &[]);
                        pass.draw_indexed(start..start + count, 0, 0..1);
                        note(None, Kind::Other, start, count / 3, &|| {
                            probe::accessory_world(&a.world, &frame.view)
                        });
                    }
                }
            }
            if stage.shadow_map_display.is_some() && self_shadow_map(stage).is_some() {
                pass.set_pipeline(&pipelines.display);
                pass.draw(0..6, 0..1);
            }
        }
        encoder
    }
}

fn check(frame: &Frame) -> Result<(), String> {
    if frame.width == 0 || frame.height == 0 {
        return Err("empty frame".into());
    }
    Ok(())
}

pub(crate) fn sample_shift(offset: [f32; 2], sample: [f32; 2]) -> [f32; 2] {
    [offset[0] - sample[0], offset[1] - sample[1]]
}

pub(crate) fn finish(error_scope: wgpu::ErrorScopeGuard) -> Result<(), String> {
    match pollster::block_on(error_scope.pop()) {
        Some(e) => Err(format!("wgpu: {e}")),
        None => Ok(()),
    }
}

/// The app stretches a background picture to this size when it loads it (golden2 README, "Notes
/// for render2"); `background-0.png` shows the picture filtered from that texture.
const PICTURE_TEXTURE: (u32, u32) = (1024, 1024);

/// Bytes of the scene uniform: three matrices and ten vectors.
const SCENE_BYTES: u64 = 3 * 64 + 10 * 16;

/// Bytes per vertex of the grid: the segment's two ends, the color and the corner.
const LINE_STRIDE: u64 = 48;

/// The ground grid: lines 5 units apart from -50 to 50 along x and z (golden2 `perspective-0.png`:
/// the farthest line is z = -50), drawn 0.1 above the ground (the lines of the orthographic
/// scenes sit 3.7 px above y = 0, at the models' feet), in gray 180 (the full-coverage pixels of
/// the golden2 images). The axes run from the origin along +x, +y and -z, past the grid, in red,
/// green and blue, 65 units long (the z axis ends at z = -65 in `perspective-30.png` and
/// `skin-*.png`; the other two leave the picture).
const GRID_STEP: f32 = 5.0;
const GRID_HALF: f32 = 50.0;
const GRID_Y: f32 = 0.1;
const AXIS: f32 = 65.0;
const GRID_GRAY: f32 = 180.0 / 255.0;

fn grid_segments() -> Vec<([f32; 3], [f32; 3], [f32; 4])> {
    let gray = [GRID_GRAY, GRID_GRAY, GRID_GRAY, 1.0];
    let lines = (2.0 * GRID_HALF / GRID_STEP) as i32;
    let mut segments = Vec::new();
    for k in 0..=lines {
        let c = -GRID_HALF + k as f32 * GRID_STEP;
        // The lines through the origin stop there, where the +x and -z axes take over: a sample
        // of the gray line beside the axis would show (golden2 `perspective-0.png`: the x axis
        // is red over white).
        let (z0, x1) = if k == lines / 2 {
            (0.0, 0.0)
        } else {
            (-GRID_HALF, GRID_HALF)
        };
        segments.push(([c, GRID_Y, z0], [c, GRID_Y, GRID_HALF], gray));
        segments.push(([-GRID_HALF, GRID_Y, c], [x1, GRID_Y, c], gray));
    }
    let o = [0.0, GRID_Y, 0.0];
    segments.push((o, [AXIS, GRID_Y, 0.0], [1.0, 0.0, 0.0, 1.0]));
    segments.push((o, [0.0, AXIS, 0.0], [0.0, 1.0, 0.0, 1.0]));
    segments.push((o, [0.0, GRID_Y, -AXIS], [0.0, 0.0, 1.0, 1.0]));
    segments
}

fn grid_vertex_count() -> u32 {
    grid_segments().len() as u32 * 6
}

/// Six vertices (two triangles) per segment of [`grid_segments`], for `vs_line`.
fn grid_vertices() -> Vec<f32> {
    let corners = [
        [0.0, -1.0],
        [1.0, -1.0],
        [0.0, 1.0],
        [0.0, 1.0],
        [1.0, -1.0],
        [1.0, 1.0],
    ];
    grid_segments()
        .iter()
        .flat_map(|(a, b, color)| {
            corners
                .iter()
                .flat_map(move |c| [a.as_slice(), b, color, c].concat())
        })
        .collect()
}

fn accessory_effect_lighting(stage: &Stage) -> bool {
    stage.self_shadow.is_some_and(|shadow| shadow.mode > 0)
}

/// The self-shadow that draws a map: mode 1 or 2 with the shading on and a distance above 0
/// ([`Stage::legacy`] has distance 0 and draws none).
fn self_shadow_map(stage: &Stage) -> Option<crate::SelfShadow> {
    stage.self_shadow.filter(|s| s.draws_map())
}

/// The depth difference factor of the self-shadow comparison (`SKII1` and `SKII2` of the golden2
/// README) and whether mode 2 scales it by the map's v (`parthf`).
fn shadow_factor(mode: u8) -> (f32, bool) {
    if mode > 1 {
        (8000.0, true)
    } else {
        (1500.0, false)
    }
}

/// The ground shadow projects along the light onto y = 0, so a light that does not go down casts
/// none.
fn casts_ground_shadow(frame: &Frame) -> bool {
    view::normalize(frame.light.direction)[1] < -1e-6
}

/// The ground shadow, from the `ground` lines of golden2 `groundshadow.edge.txt`: the plane matrix
/// flattens a point along the light onto y = 0 and lifts it to [`GROUND_SHADOW_HEIGHT`], and the
/// material is ambient = the shadow ambient with diffuse alpha [`SHADOW_ALPHA`] (both 0.5 there,
/// translucent). The color is `ambient * SHADOW_LIGHT`, the light fitted to that scene's 141 over
/// white; another ambient, or an opaque shadow (taken as alpha 1), is extrapolated.
const SHADOW_LIGHT: f32 = 0.2118;
const GROUND_SHADOW_HEIGHT: f32 = 0.1;
const SHADOW_ALPHA: f32 = 0.5;

fn scene_data(
    frame: &Frame,
    stage: &Stage,
    shift: [f32; 2],
    separate_samples: bool,
    outline_compat: bool,
) -> Vec<u8> {
    let view = &frame.view;
    let light = view::normalize(frame.light.direction);
    let mut scene = Vec::new();
    scene.extend(view.view_proj.iter().flatten());
    scene.extend(view.view.iter().flatten());
    scene.extend([
        view.eye[0],
        view.eye[1],
        view.eye[2],
        f32::from(outline_compat),
    ]);
    scene.extend([
        light[0],
        light[1],
        light[2],
        match (frame.toon, stage.self_shadow.map(|s| s.shades())) {
            (true, None) => 1.0,
            (true, Some(true)) => 2.0,
            // Self-shadow on with a shadow range of zero or less draws no toon at all.
            (false, _) | (true, Some(false)) => 0.0,
        },
    ]);
    scene.extend([
        frame.light.color[0],
        frame.light.color[1],
        frame.light.color[2],
        // Positive self-shadow modes select the effect lighting even without a usable depth map.
        f32::from(accessory_effect_lighting(stage)),
    ]);
    // The shift in clip space: x right, y up.
    scene.extend([
        frame.width as f32,
        frame.height as f32,
        2.0 * shift[0] / frame.width as f32,
        -2.0 * shift[1] / frame.height as f32,
    ]);
    let shadow = stage.ground_shadow.map_or([0.0; 4], |g| {
        let c = g.ambient * SHADOW_LIGHT;
        [c, c, c, if g.translucent { SHADOW_ALPHA } else { 1.0 }]
    });
    scene.extend(shadow);
    // The sample this render stands for, in pixels from the pixel center (y down).
    let sample = [
        frame.pixel_offset[0] - shift[0],
        frame.pixel_offset[1] - shift[1],
    ];
    // 固定機能の透視投影を複数回に分けて描く場合だけ、投影後の頂点位置を
    // 全サンプルでそろえる。平行投影ではクリップ座標の w は一定。
    let snap = separate_samples
        && stage.self_shadow.is_none()
        && view.view_proj[..3].iter().any(|column| column[3] != 0.0);
    scene.extend([
        GROUND_SHADOW_HEIGHT,
        sample[0],
        sample[1],
        f32::from(u8::from(snap)),
    ]);
    let map_size = stage.shadow_map.texels() as f32;
    match self_shadow_map(stage) {
        Some(s) => {
            let m = view.self_shadow_view_proj(&frame.light, s.mode, s.distance);
            scene.extend(m.iter().flatten());
            let (k, by_v) = shadow_factor(s.mode);
            scene.extend([1.0, k, f32::from(u8::from(by_v)), map_size]);
        }
        None => {
            scene.extend(view::IDENTITY.iter().flatten());
            scene.extend([0.0, 0.0, 0.0, map_size]);
        }
    }
    scene.extend(stage.shadow_map_display.unwrap_or_default());
    bytes(&scene)
}

fn bytes(f: &[f32]) -> Vec<u8> {
    f.iter().flat_map(|x| x.to_ne_bytes()).collect()
}

/// A texture of `levels`: the picture, then its mip levels, each half the size of the last.
fn texture(device: &wgpu::Device, queue: &wgpu::Queue, levels: &[Image]) -> wgpu::TextureView {
    let size = |l: &Image| wgpu::Extent3d {
        width: l.width,
        height: l.height,
        depth_or_array_layers: 1,
    };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texture"),
        size: size(&levels[0]),
        mip_level_count: levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: COLOR_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (k, l) in levels.iter().enumerate() {
        upload_image(queue, &tex, k as u32, l);
    }
    tex.create_view(&Default::default())
}

fn upload_image(queue: &wgpu::Queue, tex: &wgpu::Texture, mip_level: u32, image: &Image) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            mip_level,
            ..tex.as_image_copy()
        },
        &image.rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(image.width * 4),
            rows_per_image: Some(image.height),
        },
        wgpu::Extent3d {
            width: image.width,
            height: image.height,
            depth_or_array_layers: 1,
        },
    );
}

/// The self-shadow map at `size`, and the scene bind group over `scene_buf` and the map.
fn shadow_map(
    device: &wgpu::Device,
    scene_layout: &wgpu::BindGroupLayout,
    scene_buf: &wgpu::Buffer,
    size: crate::ShadowMapSize,
) -> (wgpu::TextureView, wgpu::BindGroup) {
    let map = device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("self-shadow map"),
            size: wgpu::Extent3d {
                width: size.texels(),
                height: size.texels(),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SHADOW_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default());
    let group = scene_group(device, scene_layout, scene_buf, &map);
    (map, group)
}

fn scene_group(
    device: &wgpu::Device,
    scene_layout: &wgpu::BindGroupLayout,
    scene_buf: &wgpu::Buffer,
    map: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: scene_layout,
        entries: &[
            bind_entry(0, scene_buf.as_entire_binding()),
            bind_entry(1, wgpu::BindingResource::TextureView(map)),
        ],
    })
}

fn empty_buffer(device: &wgpu::Device, usage: wgpu::BufferUsages, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: size.next_multiple_of(4).max(4),
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The built-in toon texture, lit end first (v = 0.5 - 0.5 * N.L), 32 texels: full light for texels 0
/// to 15 and 0.8 (204) from texel 16 on, so the step falls where N.L crosses 0. Fitted to the
/// curled model of golden2 `groundshadow-0.png` (self-shadow off); its bottom texel is the shadow
/// color of the self-shadow blend.
fn toon_ramp() -> Vec<u8> {
    (0..32)
        .flat_map(|y| {
            let b = if y < 16 { 255 } else { 204 };
            [b, b, b, 255]
        })
        .collect()
}

fn entry(
    binding: u32,
    ty: wgpu::BindingType,
    visibility: wgpu::ShaderStages,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty,
        count: None,
    }
}

fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        visibility,
    )
}

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        wgpu::ShaderStages::FRAGMENT,
    )
}

fn bind_entry(binding: u32, resource: wgpu::BindingResource) -> wgpu::BindGroupEntry {
    wgpu::BindGroupEntry { binding, resource }
}
