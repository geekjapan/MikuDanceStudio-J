//! D3DXFillTextureTX と同じく、読み込み時に各面、各ミップを一度だけ生成する。
use crate::{Gpu, LoadError};
use mds_mme::sas::Resource;
use mds_shader::{
    backend, spirv_fix,
    vkd3d::{Target, Vkd3d},
};

pub fn compile(vk: &Vkd3d, fx: &mds_fx::Effect, r: &Resource) -> Result<String, LoadError> {
    let fail = |e: String| {
        LoadError::Rejected(format!(
            "Error: failed to fill texture (parameter: '{}'): {e}\n",
            r.name
        ))
    };
    let f = fx
        .ast
        .functions
        .iter()
        .find(|f| f.has_body && f.name == r.function_name)
        .ok_or_else(|| fail("entrypoint not found".into()))?;
    let mut args = Vec::new();
    for p in &f.params {
        let semantic = p.split_once(':').map_or("", |(_, s)| s.trim());
        args.push(match semantic.to_ascii_uppercase().as_str() {
            "POSITION" | "POSITION0" => "p",
            "PSIZE" | "PSIZE0" => "s",
            _ => return Err(fail(format!("unsupported texture shader parameter {p}"))),
        });
    }
    // D3DX の 8 ビット変換は 4×4 の順序ディザを使う。各段の閾値は (rank + 0.5) / 16。
    // ボリュームは行の偶奇に応じて Z の分だけ位相を左右にずらす。
    let quantize = if matches!(r.format, 21 | 22 | 32 | 33) {
        r#"
        float2 xy = floor(pixel.xy);
        xy.x += (5.0 - 2.0*fmod(xy.y,2.0))*pixel.z;
        float2 a = fmod(xy, 2.0);
        float2 b = fmod(floor(xy * 0.5), 2.0);
        float rank = 8*a.x + 4*a.y + 2*fmod(b.x+a.y+b.y,2.0) + b.y;
        color = floor(saturate(color)*255 + (15.5-rank)/16) / 255;
        "#
    } else {
        ""
    };
    let source = format!(
        "{}\nfloat4 mds_fill(float3 p:TEXCOORD0,float3 s:TEXCOORD1,float3 pixel:TEXCOORD2):COLOR0 {{float4 color = {}({}); {quantize} return color;}}",
        mds_shader::fix_sampler2d(fx.shader_source()),
        f.name,
        args.join(",")
    );
    let bytes = vk
        .compile_hlsl(&source, &r.name, "ps_3_0", "mds_fill", Target::SpirvBinary)
        .map_err(|e| fail(e.summary()))?;
    let words = spirv_fix::words(&bytes).map_err(&fail)?;
    let deep = words.len();
    let module = backend::deep(deep, || backend::parse_spirv(&words, false));
    let mut module = module.flatten().map_err(&fail)?;
    // POSITION を使わない関数では、PSIZE が v0 に詰められる。
    let scan = vk
        .scan_hlsl(&source, &r.name, "ps_3_0", "mds_fill")
        .map_err(|e| fail(e.summary()))?;
    let entry = module
        .entry_points
        .first_mut()
        .ok_or_else(|| fail("entrypoint not found".into()))?;
    for arg in &mut entry.function.arguments {
        if let Some(naga::Binding::Location { location, .. }) = &mut arg.binding {
            let input = scan
                .inputs
                .iter()
                .find(|v| v.register == *location)
                .ok_or_else(|| fail("missing texture shader input".into()))?;
            *location = input.index;
        }
    }
    if module
        .global_variables
        .iter()
        .any(|(_, g)| g.binding.is_some())
    {
        return Err(fail("texture shader requires external bindings".into()));
    }
    let wgsl = backend::deep(deep, || backend::translate(module).wgsl);
    wgsl.flatten().map_err(fail)
}

pub fn fill(gpu: &Gpu, tex: &wgpu::Texture, shader: &str) -> Result<(), LoadError> {
    let volume = tex.dimension() == wgpu::TextureDimension::D3;
    let cube = !volume && tex.depth_or_array_layers() == 6;
    // インスタンス番号の上位 16 ビットがミップ、下位がキューブ面または Z 断面。
    let vertex = format!(
        r#"
struct Out {{
    @builtin(position) clip:vec4f,
    @location(0) pos:vec3f,
    @location(1) size:vec3f,
    @location(2) pixel:vec3f,
}}
@vertex fn vs(@builtin(vertex_index) v:u32,@builtin(instance_index) instance:u32)->Out {{
    let mip=instance>>16u;
    let layer=instance&65535u;
    let uv=vec2f(f32((v<<1u)&2u),f32(v&2u));
    let dim=max(vec3u({}u,{}u,{}u)>>vec3u(mip),vec3u(1u));
    let size=1.0/vec3f(dim);
    var o:Out;
    o.clip=vec4f(uv*vec2f(2,-2)+vec2f(-1,1),0,1);
    o.pos=vec3f(uv,0);
    o.pixel=vec3f(uv*vec2f(dim.xy),0);
    o.size=vec3f(size.xy,0);
    if {volume} {{
        o.pixel.z=f32(layer);
        o.pos.z=(f32(layer)+0.5)*size.z;
        o.size=size;
    }}
    if {cube} {{
        let x=uv.x*2-1;
        let y=uv.y*2-1;
        switch layer {{
            case 0u: {{o.pos=vec3f(1,-y,-x);}}
            case 1u: {{o.pos=vec3f(-1,-y,x);}}
            case 2u: {{o.pos=vec3f(x,1,y);}}
            case 3u: {{o.pos=vec3f(x,-1,-y);}}
            case 4u: {{o.pos=vec3f(x,-y,1);}}
            default: {{o.pos=vec3f(-x,-y,-1);}}
        }}
        o.size=vec3f(2*size.x);
        o.size[layer/2u]=0;
    }}
    return o;
}}"#,
        tex.width(),
        tex.height(),
        tex.depth_or_array_layers()
    );
    let (_, errors) = gpu.scoped(|| {
        let module = |src: &str| {
            gpu.device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("tx_1_0"),
                    source: wgpu::ShaderSource::Wgsl(src.into()),
                })
        };
        let pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("tx_1_0"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &module(&vertex),
                    entry_point: None,
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module(shader),
                    entry_point: None,
                    compilation_options: Default::default(),
                    targets: &[Some(tex.format().into())],
                }),
                multiview_mask: None,
                cache: None,
            });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for mip in 0..tex.mip_level_count() {
            let layers = if volume {
                (tex.depth_or_array_layers() >> mip).max(1)
            } else {
                tex.depth_or_array_layers()
            };
            for layer in 0..layers {
                let view = tex.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(if volume {
                        wgpu::TextureViewDimension::D3
                    } else {
                        wgpu::TextureViewDimension::D2
                    }),
                    base_mip_level: mip,
                    mip_level_count: Some(1),
                    base_array_layer: if volume { 0 } else { layer },
                    array_layer_count: (!volume).then_some(1),
                    ..Default::default()
                });
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: volume.then_some(layer),
                        resolve_target: None,
                        ops: Default::default(),
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(&pipeline);
                let instance = (mip << 16) | layer;
                pass.draw(0..3, instance..instance + 1);
            }
        }
        gpu.queue.submit([enc.finish()]);
    });
    if errors.is_empty() {
        Ok(())
    } else {
        Err(LoadError::Resource(errors.join("\n")))
    }
}
