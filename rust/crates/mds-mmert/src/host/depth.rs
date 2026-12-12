//! 標準描画と効果が共有する深度。地面影と影マップでは、手法のない材質の色も書き込む。
use crate::bind::mul;
use crate::model::{EDGE_STRIDE, STRIDE};
use crate::{Gpu, Model, Scene, Target};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Pass {
    Body,
    Edge,
    Ground,
    Zplot,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    pass: Pass,
    samples: u32,
    depth: wgpu::TextureFormat,
    color: Option<wgpu::TextureFormat>,
    hull: bool,
    translucent: bool,
    cull: Option<wgpu::Face>,
}

pub(super) struct Depth {
    shader: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipelines: HashMap<Key, wgpu::RenderPipeline>,
}

const SHADER: &str = "
struct Draw {
    wvp: mat4x4<f32>,
    color: vec4<f32>,
}
@group(0) @binding(0) var<uniform> draw: Draw;
@vertex fn vs(@location(0) p: vec3<f32>) -> @builtin(position) vec4<f32> {
    return draw.wvp * vec4<f32>(p, 1.0);
}
struct Projected {
    @builtin(position) position: vec4<f32>,
    @location(0) alpha: f32,
}
@vertex fn hull(@location(0) p: vec3<f32>, @location(1) diffuse: vec4<f32>) -> Projected {
    return Projected(draw.wvp * vec4<f32>(p, 1.0), diffuse.a);
}
@fragment fn shadow() -> @location(0) vec4<f32> {
    return draw.color;
}
@fragment fn silhouette(v: Projected) -> @location(0) vec4<f32> {
    return vec4<f32>(draw.color.rgb, draw.color.a * v.alpha);
}
@fragment fn zplot(@builtin(position) p: vec4<f32>) -> @location(0) f32 {
    return p.z;
}
";

impl Depth {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("host depth"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("host depth"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("host depth"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        Self {
            shader,
            layout,
            pipeline_layout,
            pipelines: HashMap::new(),
        }
    }

    fn pipeline(&mut self, gpu: &Gpu, key: Key) -> &wgpu::RenderPipeline {
        let (shader, layout) = (&self.shader, &self.pipeline_layout);
        self.pipelines.entry(key).or_insert_with(|| {
            let ground = key.pass == Pass::Ground;
            let use_alpha = ground && key.hull && key.translucent;
            let attributes = wgpu::vertex_attr_array![0=>Float32x3, 1=>Unorm8x4];
            let stencil = if !key.depth.has_stencil_aspect() || key.pass == Pass::Zplot {
                Default::default()
            } else if ground {
                crate::exec::projected_stencil()
            } else {
                let body = wgpu::StencilFaceState {
                    pass_op: wgpu::StencilOperation::Replace,
                    ..Default::default()
                };
                wgpu::StencilState {
                    front: body,
                    back: body,
                    read_mask: 0xff,
                    write_mask: 0xff,
                }
            };
            let colors = [key.color.map(|format| {
                let blendable = gpu
                    .format_features(format)
                    .flags
                    .contains(wgpu::TextureFormatFeatureFlags::BLENDABLE);
                wgpu::ColorTargetState {
                    format,
                    blend: (ground && blendable).then_some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                }
            })];
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("host depth"),
                    layout: Some(layout),
                    vertex: wgpu::VertexState {
                        module: shader,
                        entry_point: Some(if use_alpha { "hull" } else { "vs" }),
                        compilation_options: Default::default(),
                        buffers: &[Some(wgpu::VertexBufferLayout {
                            array_stride: if key.hull { EDGE_STRIDE } else { STRIDE },
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: if use_alpha {
                                &attributes
                            } else {
                                &attributes[..1]
                            },
                        })],
                    },
                    primitive: wgpu::PrimitiveState {
                        front_face: wgpu::FrontFace::Cw,
                        cull_mode: key.cull,
                        ..Default::default()
                    },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: key.depth,
                        depth_write_enabled: Some(true),
                        depth_compare: Some(if matches!(key.pass, Pass::Edge | Pass::Ground) {
                            wgpu::CompareFunction::Less
                        } else {
                            wgpu::CompareFunction::LessEqual
                        }),
                        stencil,
                        bias: Default::default(),
                    }),
                    multisample: wgpu::MultisampleState {
                        count: key.samples,
                        ..Default::default()
                    },
                    fragment: key.color.map(|_| wgpu::FragmentState {
                        module: shader,
                        entry_point: Some(if use_alpha {
                            "silhouette"
                        } else if ground {
                            "shadow"
                        } else {
                            "zplot"
                        }),
                        compilation_options: Default::default(),
                        targets: &colors,
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        })
    }

    pub(super) fn draw(
        &mut self,
        gpu: &Gpu,
        target: &Target,
        model: &Model,
        scene: &Scene,
        pass: Pass,
        subsets: impl Iterator<Item = usize>,
    ) {
        let mut subsets = subsets.peekable();
        if subsets.peek().is_none() {
            return;
        }
        let wvp = if pass == Pass::Zplot {
            scene.light_wvp()
        } else {
            mul(&scene.world, &mul(&scene.view, &scene.projection))
        };
        let mut color = scene.ground_color(model.edge_vertices.is_none());
        if scene.ground_shadow.is_some_and(|g| !g.translucent) {
            color[3] = 1.0;
        }
        let bytes: Vec<_> = wvp
            .into_iter()
            .chain(color)
            .flat_map(f32::to_ne_bytes)
            .collect();
        let uniform = crate::model::buffer(&gpu.device, wgpu::BufferUsages::UNIFORM, &bytes);
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("host depth"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let depth = target.depth.create_view(&Default::default());
        let output = matches!(pass, Pass::Ground | Pass::Zplot)
            .then(|| crate::exec::single_view(&target.color, 0));
        let attachments = [output.as_ref().map(|view| wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })];
        let hull = model
            .edge_vertices
            .as_ref()
            .filter(|_| matches!(pass, Pass::Edge | Pass::Ground));
        let depth_format = target.depth.format();
        let stencil = depth_format.has_stencil_aspect();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("host depth"),
                color_attachments: if output.is_some() { &attachments } else { &[] },
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: stencil.then_some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if stencil {
                rp.set_stencil_reference(if pass == Pass::Ground { 2 } else { 1 });
            }
            let [x, y] = mds_render::PIXEL_OFFSET_D3D9;
            rp.set_viewport(
                x,
                y,
                target.color.width() as f32,
                target.color.height() as f32,
                0.0,
                1.0,
            );
            rp.set_bind_group(0, &group, &[]);
            rp.set_vertex_buffer(0, hull.unwrap_or(&model.vertices).slice(..));
            rp.set_index_buffer(model.indices.slice(..), wgpu::IndexFormat::Uint32);
            for s in subsets {
                let m = &model.materials[s];
                let cull = match pass {
                    Pass::Ground => None,
                    Pass::Edge => Some(wgpu::Face::Front),
                    Pass::Zplot => (!m.edge).then_some(wgpu::Face::Back),
                    Pass::Body => (!m.double_sided).then_some(wgpu::Face::Back),
                };
                rp.set_pipeline(self.pipeline(
                    gpu,
                    Key {
                        pass,
                        samples: target.depth.sample_count(),
                        depth: depth_format,
                        color: output.as_ref().map(|_| target.color.format()),
                        hull: hull.is_some(),
                        translucent: pass == Pass::Ground
                            && scene.ground_shadow.is_some_and(|g| g.translucent),
                        cull,
                    },
                ));
                rp.draw_indexed(m.start..m.start + m.count, 0, 0..1);
            }
        }
        gpu.queue.submit([encoder.finish()]);
    }
}
