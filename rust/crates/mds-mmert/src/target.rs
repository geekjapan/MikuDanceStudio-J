//! D3D9 の色成分の補完と D3DUSAGE_AUTOGENMIPMAP。
use crate::Gpu;
use mds_mme::sas::fmt;
use wgpu::TextureFormat as T;

pub(crate) struct SamplePasses {
    pub(crate) converted: Option<wgpu::Texture>,
    pipeline: wgpu::RenderPipeline,
    levels: Vec<(wgpu::BindGroup, wgpu::TextureView)>,
}

const FILTER: &str = r#"
struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}
@vertex fn vs(@builtin(vertex_index) i: u32) -> Vertex {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Vertex(vec4f(uv * vec2f(2, -2) + vec2f(-1, 1), 0, 1), uv);
}
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
fn read(v: Vertex) -> vec4f {
    return textureSampleLevel(source, linear, v.uv, 0);
}
@fragment fn rgba(v: Vertex) -> @location(0) vec4f { return read(v); }
@fragment fn rgb(v: Vertex) -> @location(0) vec4f { return vec4f(read(v).rgb, 1); }
@fragment fn rgb555(v: Vertex) -> @location(0) vec4f {
    return vec4f(round(read(v).rgb * 31.0) / 31.0, 1);
}
@fragment fn alpha(v: Vertex) -> @location(0) vec4f { return vec4f(0, 0, 0, read(v).a); }
@fragment fn luminance(v: Vertex) -> @location(0) vec4f { return vec4f(read(v).rrr, 1); }
@fragment fn red(v: Vertex) -> @location(0) vec4f { return vec4f(read(v).r, 1, 1, 1); }
@fragment fn rg(v: Vertex) -> @location(0) vec4f { return vec4f(read(v).rg, 1, 1); }
fn quantize_unsigned(v: Vertex) -> vec4f { return round(saturate(read(v)) * 65535.) / 65535.; }
fn quantize_signed(v: Vertex, scale: f32) -> vec4f {
    return round(clamp(read(v), vec4f(-1), vec4f(1)) * scale) / scale;
}
@fragment fn unorm_rg(v: Vertex) -> @location(0) vec4f { return vec4f(quantize_unsigned(v).rg, 1, 1); }
@fragment fn unorm_rgba(v: Vertex) -> @location(0) vec4f { return quantize_unsigned(v); }
@fragment fn snorm8_rg(v: Vertex) -> @location(0) vec4f { return vec4f(quantize_signed(v, 127.).rg, 1, 1); }
@fragment fn snorm8_rgba(v: Vertex) -> @location(0) vec4f { return quantize_signed(v, 127.); }
@fragment fn snorm16_rg(v: Vertex) -> @location(0) vec4f { return vec4f(quantize_signed(v, 32767.).rg, 1, 1); }
@fragment fn snorm16_rgba(v: Vertex) -> @location(0) vec4f { return quantize_signed(v, 32767.); }
"#;

impl SamplePasses {
    pub(crate) fn new(gpu: &Gpu, texture: &wgpu::Texture, d3d: u32, auto: bool) -> Option<Self> {
        let device = &gpu.device;
        let float = if matches!(
            texture.format(),
            T::R32Float | T::Rg32Float | T::Rgba32Float
        ) || (matches!(texture.format(), T::Rg16Snorm | T::Rg16Unorm)
            && gpu.features.contains(wgpu::Features::FLOAT32_FILTERABLE))
        {
            T::Rgba32Float
        } else {
            T::Rgba16Float
        };
        let (entry, format) = match d3d {
            fmt::X8R8G8B8 | 23 => ("rgb", T::Rgba8Unorm),
            24 => ("rgb555", T::Rgba8Unorm),
            28 => ("alpha", T::Rgba8Unorm),
            34 => ("unorm_rg", float),
            36 if texture.format() != T::Rgba16Unorm => ("unorm_rgba", float),
            60 => ("snorm8_rg", float),
            63 if texture.format() != T::Rgba8Snorm => ("snorm8_rgba", float),
            64 => ("snorm16_rg", float),
            110 if texture.format() != T::Rgba16Snorm => ("snorm16_rgba", float),
            fmt::L8 => ("luminance", T::Rgba8Unorm),
            111 | 114 => ("red", float),
            112 | 115 => ("rg", float),
            _ if auto && texture.mip_level_count() > 1 => ("rgba", texture.format()),
            _ => return None,
        };
        let converted = (entry != "rgba").then(|| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("MME sampled color"),
                size: texture.size(),
                mip_level_count: texture.mip_level_count(),
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        });
        let output = converted.as_ref().unwrap_or(texture);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("MME mipmap"),
            source: wgpu::ShaderSource::Wgsl(FILTER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("MME mipmap"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let layout = pipeline.get_bind_group_layout(0);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let view = |t: &wgpu::Texture, level| {
            t.create_view(&wgpu::TextureViewDescriptor {
                base_mip_level: level,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let first = u32::from(converted.is_none());
        let levels = (first..output.mip_level_count())
            .map(|level| {
                let src = if auto && level > 0 {
                    view(output, level - 1)
                } else {
                    view(texture, level)
                };
                let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("MME mipmap"),
                    layout: &layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&src),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&sampler),
                        },
                    ],
                });
                (group, view(output, level))
            })
            .collect();
        Some(Self {
            pipeline,
            levels,
            converted,
        })
    }

    pub(crate) fn generate(&self, encoder: &mut wgpu::CommandEncoder) {
        for (group, view) in &self.levels {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("MME mipmap"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
