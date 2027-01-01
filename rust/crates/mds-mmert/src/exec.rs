//! The technique walk of `sas_exec.cpp` (`SasCreateRunState`, `SasRunTechniqueWalk`,
//! `SasApplyCommandImpl`, `SasRunPassCommands`) on wgpu, and the host draws of
//! `pass_planner.cpp` (`SasHostRunPass`: the recorded subset for `Draw=Geometry`,
//! `SasDefaultDrawBufferPass` for `Draw=Buffer`).
//!
//! The device model is the one `mds_mme::run` checks against the oracle: four color targets,
//! a depth stencil, and a viewport, with the same names, so [`Device::bindings`] and the draw
//! lines read like the plan's `runs` section. Each clear and each draw is its own render pass.
//!
//! Where wgpu is stricter than D3D9:
//!
//! - A depth surface of another size than color target 0 is replaced, for that draw, by a
//!   scratch depth surface of the target's size (D3D9 uses the corner of the larger one).
//! - A texture bound as a target is not sampled in the same draw: its sampler reads the
//!   placeholder (D3D9 reads undefined texels).
//! - Blending is turned off on formats wgpu cannot blend (32-bit float).

mod affine_buffer;
mod fixed;
mod snapshot;
pub(crate) use snapshot::SnapshotCache;

use std::collections::HashMap;

use mds_mme::run::S_OK;
use mds_mme::sas::*;

use crate::anime::Anime;
use crate::bind::{self, Draw};
use crate::control::Controls;
use crate::gpu::Gpu;
use crate::model::{self, Model};
use crate::resource::{self, Created};
use crate::shader::{self, Shader, Slot, Stage};
use crate::state::{self, PassStates};

const INVALIDCALL: u32 = 0x8876_086C;
/// The runtime's synthetic failure code.
const CODE_1: u32 = 1;

pub const MAIN_COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
pub const MAIN_DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

/// The device's own back buffer and depth stencil.
#[derive(Clone)]
pub struct Target {
    pub color: wgpu::Texture,
    pub depth: wgpu::Texture,
}

#[derive(Clone, Copy)]
pub(crate) struct SceneTarget<'a> {
    pub base: &'a Target,
    pub external: Option<&'a Device>,
    pub shared_geometry: bool,
}

impl<'a> From<&'a Target> for SceneTarget<'a> {
    fn from(base: &'a Target) -> Self {
        Self {
            base,
            external: None,
            shared_geometry: false,
        }
    }
}

impl SceneTarget<'_> {
    pub(crate) fn size(&self) -> (u32, u32) {
        self.external.map_or_else(
            || (self.base.color.width(), self.base.color.height()),
            |d| (d.vp.width, d.vp.height),
        )
    }
}

impl Target {
    pub fn new(gpu: &Gpu, size: (u32, u32)) -> Target {
        Self::with_formats(gpu, size, MAIN_COLOR, MAIN_DEPTH, 1)
    }

    pub(crate) fn zplot(gpu: &Gpu, size: u32) -> Target {
        Self::with_formats(
            gpu,
            (size, size),
            wgpu::TextureFormat::R32Float,
            wgpu::TextureFormat::Depth32Float,
            1,
        )
    }

    pub(crate) fn multisampled(gpu: &Gpu, tex: &wgpu::Texture) -> Option<Target> {
        let flags = gpu.format_features(tex.format()).flags;
        if !flags.sample_count_supported(4)
            || !flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
        {
            return None;
        }
        Some(Self::with_formats(
            gpu,
            (tex.width(), tex.height()),
            tex.format(),
            MAIN_DEPTH,
            4,
        ))
    }

    pub(crate) fn with_formats(
        gpu: &Gpu,
        (w, h): (u32, u32),
        color: wgpu::TextureFormat,
        depth: wgpu::TextureFormat,
        sample_count: u32,
    ) -> Target {
        let t = |label, format, usage| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        Target {
            color: t(
                "main",
                color,
                if sample_count > 1 {
                    wgpu::TextureUsages::RENDER_ATTACHMENT
                } else {
                    resource::COLOR_USAGE
                },
            ),
            depth: t(
                "main.depth",
                depth,
                if color == wgpu::TextureFormat::R32Float {
                    wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
                } else {
                    wgpu::TextureUsages::RENDER_ATTACHMENT
                },
            ),
        }
    }
}

impl Target {
    /// The back buffer as RGBA8, top row first.
    pub fn read(&self, gpu: &Gpu) -> Result<Vec<u8>, String> {
        let mut out = resource::read_pixels(gpu, &self.color, usize::MAX)?;
        for pixel in out.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        Ok(out)
    }

    /// The frame-head clear of an offscreen turn (`pass_planner.cpp:MmeApplyPassRecord`): Z
    /// always, to `depth`; the color only with a `ClearColor`; the stencil only with a
    /// `ClearDepth`.
    pub fn clear_turn(&self, gpu: &Gpu, color: Option<u32>, depth: f32, stencil: bool) {
        let (color_view, depth_view) = (
            single_view(&self.color, 0),
            self.depth.create_view(&Default::default()),
        );
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("offscreen turn clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: color.map_or(wgpu::LoadOp::Load, |c| wgpu::LoadOp::Clear(d3d_color(c))),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(depth.clamp(0.0, 1.0)),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: self
                    .depth
                    .format()
                    .has_stencil_aspect()
                    .then_some(wgpu::Operations {
                        load: if stencil {
                            wgpu::LoadOp::Clear(0)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    }),
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        gpu.queue.submit([enc.finish()]);
    }
}

/// A D3D9 ARGB color.
fn d3d_color(color: u32) -> wgpu::Color {
    let c = |shift: u32| f64::from((color >> shift) & 0xFF) / 255.0;
    wgpu::Color {
        r: c(16),
        g: c(8),
        b: c(0),
        a: c(24),
    }
}

/// The two shaders of a pass and what the pipeline needs from them.
pub struct Program {
    affine_buffer: bool,
    half_store: Option<wgpu::ShaderModule>,
    vs: std::sync::Arc<Shader>,
    ps: std::sync::Arc<Shader>,
    vs_module: wgpu::ShaderModule,
    ps_module: wgpu::ShaderModule,
    layouts: [wgpu::BindGroupLayout; 2],
    layout: wgpu::PipelineLayout,
    attributes: Vec<wgpu::VertexAttribute>,
    states: PassStates,
    fixed: Option<Box<fixed::Pass>>,
}

fn half_store_fragment(wgsl: &str) -> Option<String> {
    let (prefix, entry) = wgsl.split_once("@fragment")?;
    let (signature, _) = entry.split_once('{')?;
    if !signature.trim_end().ends_with("-> @location(0) vec4<f32>") {
        return None;
    }
    // Naga and the affine wrapper put only the function's closing brace at
    // column zero. The Q37 helper functions may follow that brace.
    let (entry, suffix) = entry.split_once("\n}")?;
    let (body, result) = entry.rsplit_once("\n    return ")?;
    let value = result.trim_end().strip_suffix(';')?;
    let quantize = if wgsl.contains("fn mds_quantize_binary16(") {
        ""
    } else {
        include_str!("shader/float16_quantize.wgsl")
    };
    let store = include_str!("shader/half_store.wgsl");
    Some(format!(
        "{prefix}\n{quantize}\n{store}\n@fragment{body}\n    return mds_round_half_output({value});\n}}{suffix}"
    ))
}

impl Program {
    /// Shifting raster coverage does not move any interpolated material input
    /// when the pixel shader uses only uniforms and owns no depth output.
    pub(crate) fn coverage_independent_color(&self) -> bool {
        self.fixed.is_none()
            && self.ps.inputs.is_empty()
            && !self.ps.writes_depth
            && self
                .ps
                .slots
                .iter()
                .all(|slot| matches!(slot, Slot::Uniform { .. }))
            && !self.ps.wgsl.contains("@builtin(position)")
    }
}

struct PassSources {
    vertex: Option<mds_fx::Entry>,
    pixel: Option<mds_fx::Entry>,
    fixed: Option<Box<fixed::Pass>>,
}

impl PassSources {
    /// D3DX の NULL はシェーダーの解除。数値の 0 など別の型はコンパイルエラー。
    fn read(fx: &mds_mme::fx::Fx, pass: &mds_fx::ast::Pass) -> Result<Self, String> {
        use mds_fx::ast::{StateValue, Value};
        let entry = |state: &str| match pass.state(state) {
            None => Ok(None),
            Some(StateValue::Value(Value::Ident(n))) if n.eq_ignore_ascii_case("null") => Ok(None),
            Some(StateValue::Compile(c)) => Ok(Some(mds_fx::Entry {
                profile: c.profile.clone(),
                function: c.function.clone(),
                args: c.args.clone(),
                args_text: c.args_text.clone(),
            })),
            Some(_) => Err(format!(
                "invalid {state} assignment in pass at line {}",
                pass.line
            )),
        };
        let vertex = entry("VertexShader")?;
        let pixel = entry("PixelShader")?;
        let fixed = if vertex.is_none() || pixel.is_none() {
            Some(Box::new(fixed::Pass::read(
                fx,
                &pass.states,
                vertex.is_none(),
                pixel.is_none(),
            )?))
        } else {
            None
        };
        Ok(Self {
            vertex,
            pixel,
            fixed,
        })
    }
}

/// A loaded effect: the plan of `mds-mme`, the wgpu objects of its resources, the programs of
/// its passes, and the parameter values.
pub struct Effect {
    pub sas: Sas,
    fx: mds_fx::Effect,
    /// By resource index; `None` for resources that create no texture.
    pub created: Vec<Option<Created>>,
    /// By technique record, then pass record.
    pub programs: Vec<Vec<Result<Program, String>>>,
    pub(crate) hlsl_error: Option<String>,
    pub values: Vec<Vec<f32>>,
    row_major: Vec<bool>,
    /// The animated textures (`ANIMATEDTEXTURE`) that decoded.
    pub animes: Vec<AnimeTexture>,
    /// As [`Host::animes_from_start`](crate::host::Host::animes_from_start).
    pub(crate) animes_from_start: bool,
    pub(crate) snapshots: SnapshotCache,
    pipelines: HashMap<PipelineKey, wgpu::RenderPipeline>,
    samplers: HashMap<(usize, bool, bool), wgpu::Sampler>,
    placeholders: HashMap<wgpu::TextureViewDimension, wgpu::TextureView>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct PipelineKey {
    tech: usize,
    pass: usize,
    buffer: bool,
    hull: bool,
    clip_geometry: bool,
    projected: bool,
    blend: Option<wgpu::BlendState>,
    cull: u32,
    z_func: wgpu::CompareFunction,
    colors: [Option<wgpu::TextureFormat>; 4],
    samples: u32,
    depth: Option<wgpu::TextureFormat>,
}

/// Why an effect did not load.
#[derive(Debug)]
pub enum LoadError {
    /// mds-fx could not parse the file.
    Parse(String),
    /// The SAS parse rejected it (the plan's `load rejected`).
    Rejected(String),
    /// 非対話の読み込み検査で、描画可能でもダイアログが発生した。
    Dialog(String),
    /// A resource has no wgpu equivalent.
    Resource(String),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Parse(e) => write!(f, "parse: {e}"),
            LoadError::Rejected(e) => write!(f, "rejected: {}", e.lines().next().unwrap_or("")),
            LoadError::Dialog(e) => f.write_str(e),
            LoadError::Resource(e) => write!(f, "resource: {e}"),
        }
    }
}

type ShaderCache = HashMap<
    (mds_fx::Entry, Stage, bool, bool, Option<state::AlphaTest>),
    Result<std::sync::Arc<Shader>, String>,
>;

/// The shaders of the effects that a host has loaded, for the next one that loads them. They are
/// kept under the text of the effect with its includes, so a file that changed is compiled anew,
/// and belong to no device. What does not compile is not in it.
#[derive(Clone, Default)]
pub struct Shaders(std::sync::Arc<std::sync::Mutex<Known>>);

#[derive(Default)]
struct Known {
    effects: HashMap<String, Compiled>,
    added: usize,
}

struct Compiled {
    shaders: ShaderCache,
    /// Since the last [`Shaders::sweep`].
    used: bool,
}

impl Shaders {
    /// Forgets the effects that nobody has loaded since the last sweep.
    pub fn sweep(&self) {
        let mut known = self.0.lock().unwrap();
        let effects = &mut known.effects;
        effects.retain(|_, one| std::mem::take(&mut one.used));
    }

    /// How often an effect was loaded that was not known.
    pub fn added(&self) -> usize {
        self.0.lock().unwrap().added
    }

    fn of(&self, text: &str) -> ShaderCache {
        let mut known = self.0.lock().unwrap();
        let one = known.effects.get_mut(text);
        one.map_or_else(ShaderCache::new, |one| {
            one.used = true;
            one.shaders.clone()
        })
    }

    fn keep(&self, text: &str, mut shaders: ShaderCache) {
        shaders.retain(|_, shader| shader.is_ok());
        let one = Compiled {
            shaders,
            used: true,
        };
        let mut known = self.0.lock().unwrap();
        if known.effects.insert(text.to_owned(), one).is_none() {
            known.added += 1;
        }
    }
}

/// One `ANIMATEDTEXTURE` (`MmeAnimeRegisterParsed`): the decoded file and its texture.
pub struct AnimeTexture {
    pub param: usize,
    /// The `SeekVariable` parameter, or `None` for the host frame clock.
    pub seek: Option<usize>,
    pub offset: f64,
    pub speed: f64,
    pub anime: Anime,
    pub texture: wgpu::Texture,
    /// The frame the texture holds.
    pub shown: Option<usize>,
}

impl Effect {
    /// The `sub_18000F3A0` case 45 constructors: a file that does not decode logs the
    /// constructor's message and binds nothing.
    fn load_animes(&mut self, gpu: &Gpu) {
        for r in &self.sas.resources {
            let (SEM_ANIMATED, Some(file)) = (r.semantic, &r.resource_file) else {
                continue;
            };
            let anime = match Anime::open(file) {
                Ok(a) => a,
                Err(e) => {
                    self.sas.has_errors = true;
                    self.sas.log.push_str(&e);
                    continue;
                }
            };
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(&r.name),
                size: wgpu::Extent3d {
                    width: anime.width,
                    height: anime.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST
                    | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            self.animes.push(AnimeTexture {
                param: r.param,
                seek: self.sas.fx.param_by_name(&r.seek_variable),
                offset: f64::from(r.offset),
                speed: f64::from(r.speed),
                anime,
                texture,
                shown: None,
            });
        }
    }

    /// `MmeAnimeTick`: each animated texture shows the frame of its `SeekVariable` or of the
    /// host frame clock `frame_time` (`GetCurrentFrameTime`, seconds). The host calls it after
    /// the frame's draws, as `OnEndScene` does, so a frame draws what the previous tick chose.
    pub fn tick_animes(&mut self, gpu: &Gpu, frame_time: f32) {
        // MmeAnimeTick はアニメを次の画面に進める前に TEXTUREVALUE を読み出す。
        for r in &self.sas.resources {
            if r.semantic != SEM_TEXTURE_VALUE || r.texture_value_elements <= 0 {
                continue;
            }
            let Some(param) = self.sas.fx.param_by_name(&r.texture_value_name) else {
                continue;
            };
            let source = self.sas.bound[param]
                .and_then(|i| self.created[i].as_ref())
                .and_then(|c| Some((c.texture.as_ref()?, c.format)))
                .or_else(|| {
                    self.animes
                        .iter()
                        .find(|a| a.param == param)
                        .map(|a| (&a.texture, 32))
                });
            let values = &mut self.values[r.param];
            values.fill(0.0);
            if let Some((texture, format)) = source {
                resource::texture_values(gpu, texture, format, values);
            }
        }
        self.show_animes(gpu, frame_time, |_| true);
    }

    /// The first frame of an animated texture before the first draw that may sample it, once the
    /// parameters are bound.
    pub(crate) fn start_animes(&mut self, gpu: &Gpu, frame_time: f32) {
        if self.animes_from_start {
            self.show_animes(gpu, frame_time, |a| a.shown.is_none());
        }
    }

    fn show_animes(&mut self, gpu: &Gpu, frame_time: f32, which: impl Fn(&AnimeTexture) -> bool) {
        for a in self.animes.iter_mut().filter(|a| which(a)) {
            let time = a
                .seek
                .and_then(|p| self.values[p].first())
                .copied()
                .unwrap_or(frame_time);
            let frame = a.anime.timeline.frame(f64::from(time), a.offset, a.speed);
            if a.shown == Some(frame) {
                continue;
            }
            a.shown = Some(frame);
            let (w, h) = (a.anime.width, a.anime.height);
            gpu.queue.write_texture(
                a.texture.as_image_copy(),
                a.anime.pixels(frame),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
                a.texture.size(),
            );
        }
    }
}

impl Effect {
    pub(crate) fn source(
        path: &std::path::Path,
        root: &std::path::Path,
        backbuffer: (u32, u32),
        notify: &mut dyn FnMut(String),
    ) -> Result<(mds_fx::Effect, Sas), LoadError> {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let dir = rel.rsplit_once('/').map_or("", |(d, _)| d).to_string();
        let fx = mds_fx::Effect::parse_file(path).map_err(|e| match e.refused {
            true => LoadError::Rejected(e.to_string()),
            false => LoadError::Parse(e.to_string()),
        })?;
        if fx.ast.techniques.is_empty() {
            return Err(LoadError::Rejected("ID3DXEffectCompiler: There were no techniques\nID3DXEffectCompiler: Compilation failed\n".into()));
        }
        let loc = Location {
            root,
            dir,
            backbuffer: (backbuffer.0 as i32, backbuffer.1 as i32),
        };
        let sas = parse_reporting(
            mds_mme::fx::Fx::new(&fx),
            &format!("<root>/{rel}"),
            &loc,
            notify,
        )
        .map_err(LoadError::Rejected)?;
        Ok((fx, sas))
    }

    /// エフェクトの単体検査。実行時に表示する警告はコンパイルの成否に含めない。
    pub fn validate_file(
        path: &std::path::Path,
        backbuffer: (u32, u32),
        vk: &mds_shader::vkd3d::Vkd3d,
    ) -> Result<(), LoadError> {
        Self::inspect_file(path, backbuffer, vk).map(drop)
    }

    /// GPU を作らずにエフェクトを検査し、描画前のパラメーターを返す。
    pub fn inspect_file(
        path: &std::path::Path,
        backbuffer: (u32, u32),
        vk: &mds_shader::vkd3d::Vkd3d,
    ) -> Result<Sas, LoadError> {
        Self::inspect(path, backbuffer, vk, false)
    }

    /// 旧形式の非対話出力では、PMM 復元中にダイアログが出たときも中止する。
    pub fn inspect_for_output(
        path: &std::path::Path,
        backbuffer: (u32, u32),
        vk: &mds_shader::vkd3d::Vkd3d,
    ) -> Result<Sas, LoadError> {
        Self::inspect(path, backbuffer, vk, true)
    }

    fn inspect(
        path: &std::path::Path,
        backbuffer: (u32, u32),
        vk: &mds_shader::vkd3d::Vkd3d,
        stop_on_dialog: bool,
    ) -> Result<Sas, LoadError> {
        let root = path.ancestors().last().unwrap_or(std::path::Path::new("/"));
        let mut dialog = None;
        let parsed = Self::source(path, root, backbuffer, &mut |line| {
            dialog.get_or_insert(line);
        });
        if let Some(line) = dialog.filter(|_| stop_on_dialog) {
            return Err(LoadError::Dialog(format!("{}\n\n{line}", path.display())));
        }
        let (fx, sas) = parsed?;
        if sas.has_errors {
            return Err(LoadError::Rejected(sas.log));
        }
        for pass in fx.ast.techniques.iter().flat_map(|t| &t.passes) {
            PassSources::read(&sas.fx, pass).map_err(LoadError::Rejected)?;
        }
        for r in &sas.resources {
            if r.uses_texture_shader() {
                crate::texture_shader::compile(vk, &fx, r)?;
            }
            if let (SEM_ANIMATED, Some(file)) = (r.semantic, &r.resource_file) {
                Anime::open(file).map_err(LoadError::Resource)?;
            }
        }
        for entry in fx.entries() {
            let name = format!("{}_{}", entry.profile, entry.function);
            let compiled = mds_shader::compile_with(
                vk,
                &fx,
                &entry,
                &name,
                &mds_shader::Options {
                    flip_y: false,
                    ..Default::default()
                },
            );
            if compiled.status == mds_shader::Status::Fail {
                return Err(LoadError::Rejected(compiled.error.unwrap_or(name)));
            }
        }
        Ok(sas)
    }

    /// `MmeEngineLoadEffectFile` for `path`, with paths resolved below `root` as
    /// [`mds_mme::plan`] does, then the resources and pass programs on `gpu`. `ViewportRatio`
    /// targets are sized against `backbuffer` (width, height).
    pub fn load(
        gpu: &Gpu,
        vk: &mds_shader::vkd3d::Vkd3d,
        path: &std::path::Path,
        root: &std::path::Path,
        backbuffer: (u32, u32),
    ) -> Result<Effect, LoadError> {
        Self::load_reporting(gpu, vk, path, root, backbuffer, None, &mut |_| {})
    }

    pub(crate) fn load_reporting(
        gpu: &Gpu,
        vk: &mds_shader::vkd3d::Vkd3d,
        path: &std::path::Path,
        root: &std::path::Path,
        backbuffer: (u32, u32),
        known: Option<&Shaders>,
        notify: &mut dyn FnMut(String),
    ) -> Result<Effect, LoadError> {
        let (fx, sas) = Self::source(path, root, backbuffer, notify)?;
        let created = sas
            .resources
            .iter()
            .map(|r| resource::create(gpu, r))
            .collect::<Result<Vec<_>, _>>()
            .map_err(LoadError::Resource)?;
        for (r, c) in sas.resources.iter().zip(&created) {
            if r.uses_texture_shader() {
                let shader = crate::texture_shader::compile(vk, &fx, r)?;
                let tex = c
                    .as_ref()
                    .and_then(|c| c.texture.as_ref())
                    .ok_or_else(|| LoadError::Resource(r.name.clone()))?;
                crate::texture_shader::fill(gpu, tex, &shader)?;
            }
        }
        let values = sas.fx.params.iter().map(bind::initial).collect();
        let row_major = fx
            .ast
            .globals
            .iter()
            .filter(|g| !g.modifiers.iter().any(|m| m == "static"))
            .map(|g| g.modifiers.iter().any(|m| m == "row_major"))
            .collect();
        let mut e = Effect {
            sas,
            fx,
            created,
            programs: Vec::new(),
            hlsl_error: None,
            values,
            row_major,
            animes: Vec::new(),
            animes_from_start: false,
            snapshots: SnapshotCache::default(),
            pipelines: HashMap::new(),
            samplers: HashMap::new(),
            placeholders: HashMap::new(),
        };
        e.load_animes(gpu);
        let mut cache = known.map_or_else(ShaderCache::new, |known| {
            known.of(&e.fx.preprocessed().text)
        });
        let mut hlsl_error = None;
        for t in 0..e.sas.techniques.len() {
            let passes = (0..e.sas.techniques[t].passes.len())
                .map(|p| e.program(gpu, vk, t, p, &mut cache, &mut hlsl_error))
                .collect();
            e.programs.push(passes);
        }
        e.hlsl_error = hlsl_error;
        if let Some(known) = known {
            known.keep(&e.fx.preprocessed().text, cache);
        }
        Ok(e)
    }

    fn program(
        &self,
        gpu: &Gpu,
        vk: &mds_shader::vkd3d::Vkd3d,
        tech: usize,
        pass: usize,
        cache: &mut ShaderCache,
        hlsl_error: &mut Option<String>,
    ) -> Result<Program, String> {
        let t = &self.sas.techniques[tech];
        if !t.passes[pass].shader_mix_ok {
            return Err("shader models mixed (the original refuses the pass)".into());
        }
        let ast_pass = &self.fx.ast.techniques[t.fx].passes[t.passes[pass].fx];
        let PassSources {
            vertex,
            pixel,
            mut fixed,
        } = PassSources::read(&self.sas.fx, ast_pass).inspect_err(|err| {
            hlsl_error.get_or_insert_with(|| err.clone());
        })?;
        let pass_rec = &t.passes[pass];
        let buffer_only = pass_rec.script.is_some()
            && pass_rec.cmds.iter().any(|cmd| cmd.id == CMD_DRAW_BUFFER)
            && pass_rec.cmds.iter().all(|cmd| cmd.id != CMD_DRAW_GEOMETRY);
        let sm3_pixel = pixel
            .as_ref()
            .is_some_and(|entry| entry.profile.eq_ignore_ascii_case("ps_3_0"));
        let legacy_buffer = buffer_only && sm3_pixel && fixed.is_none();
        let mut get = |entry: mds_fx::Entry, stage: Stage, alpha: Option<state::AlphaTest>| {
            let buffer = stage == Stage::Vertex;
            let legacy_dot = legacy_buffer && stage == Stage::Fragment;
            cache
                .entry((entry.clone(), stage, buffer, legacy_dot, alpha))
                .or_insert_with(|| {
                    shader::compile_for_effect(
                        vk,
                        &self.fx,
                        &entry,
                        stage,
                        (buffer, legacy_dot),
                        alpha,
                        hlsl_error,
                    )
                    .map(std::sync::Arc::new)
                    .map_err(|e| format!("{} {}: {e}", entry.profile, entry.function))
                })
                .clone()
        };
        let vs = match vertex {
            Some(e) => get(e, Stage::Vertex, None)?,
            None => std::sync::Arc::new(fixed::vertex()),
        };
        let ps = match pixel {
            Some(e) => get(e, Stage::Fragment, fixed.as_ref().map(|p| p.alpha))?,
            None => {
                let pass = fixed.as_mut().unwrap();
                pass.create_samplers(gpu, &ast_pass.states);
                std::sync::Arc::new(fixed::fragment(&vs, pass.samplers.len()))
            }
        };
        let provided: Vec<u32> = vs.outputs.iter().map(|l| l.location).collect();
        if let Some(l) = ps.inputs.iter().find(|l| !provided.contains(&l.location)) {
            return Err(format!(
                "the pixel shader reads location {} that the vertex shader does not write",
                l.location
            ));
        }
        let fragment = if buffer_only {
            self.half_filter(&ps)
        } else {
            ps.wgsl.clone()
        };
        let shader_module = |label: &str, source: &str| {
            gpu.device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(label),
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                })
        };
        let pair = (legacy_buffer && affine_buffer::compound_fragment(&ps.wgsl))
            .then(|| affine_buffer::pair(&vs, &ps, &fragment))
            .flatten();
        // For varying signatures outside the proven rectangle shape the
        // original interpolation remains available.
        let affine = pair.and_then(|(vertex, fragment)| {
            let ((v, p), errors) = gpu.scoped(|| {
                (
                    shader_module(&vs.entry, &vertex),
                    shader_module(&ps.entry, &fragment),
                )
            });
            errors.is_empty().then_some((v, p, fragment))
        });
        let affine_buffer = affine.is_some();
        let ((vs_module, ps_module, fragment), errors) = match affine {
            Some(modules) => (modules, Vec::new()),
            None => gpu.scoped(|| {
                (
                    shader_module(&vs.entry, &vs.wgsl),
                    shader_module(&ps.entry, &fragment),
                    fragment,
                )
            }),
        };
        let half_store = legacy_buffer
            .then(|| half_store_fragment(&fragment))
            .flatten()
            .and_then(|source| {
                let (module, errors) = gpu.scoped(|| shader_module(&ps.entry, &source));
                errors.is_empty().then_some(module)
            });
        if let Some(e) = errors.first() {
            return Err(format!("shader module: {e}"));
        }
        let layout_of = |s: &Shader, vis: wgpu::ShaderStages| {
            let entries: Vec<_> = s
                .slots
                .iter()
                .map(|slot| wgpu::BindGroupLayoutEntry {
                    binding: slot.binding(),
                    visibility: vis,
                    ty: match slot {
                        Slot::ClipOffset | Slot::Uniform { .. } => wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        Slot::Sampler { comparison, .. } => {
                            wgpu::BindingType::Sampler(if *comparison {
                                wgpu::SamplerBindingType::Comparison
                            } else {
                                wgpu::SamplerBindingType::Filtering
                            })
                        }
                        Slot::Texture { dim, kind, .. } => wgpu::BindingType::Texture {
                            sample_type: match kind {
                                naga::ScalarKind::Sint => wgpu::TextureSampleType::Sint,
                                naga::ScalarKind::Uint => wgpu::TextureSampleType::Uint,
                                _ => wgpu::TextureSampleType::Float { filterable: true },
                            },
                            view_dimension: *dim,
                            multisampled: false,
                        },
                    },
                    count: None,
                })
                .collect();
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: None,
                    entries: &entries,
                })
        };
        let layouts = [
            layout_of(&vs, wgpu::ShaderStages::VERTEX),
            layout_of(&ps, wgpu::ShaderStages::FRAGMENT),
        ];
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&layouts[0]), Some(&layouts[1])],
                immediate_size: 0,
            });
        let zero_offset = model::STRIDE - 16;
        let attributes = vs
            .inputs
            .iter()
            .map(|l| {
                let (offset, format) = vs
                    .input_semantics
                    .get(&l.location)
                    .and_then(|(u, i)| model::element(u, *i))
                    // Elements the stream lacks read the zero tail of the last additional UV.
                    .unwrap_or((zero_offset, wgpu::VertexFormat::Float32x4));
                wgpu::VertexAttribute {
                    format,
                    offset,
                    shader_location: l.location,
                }
            })
            .collect();
        Ok(Program {
            affine_buffer,
            half_store,
            states: PassStates::read(&ast_pass.states),
            fixed,
            vs,
            ps,
            vs_module,
            ps_module,
            layouts,
            layout,
            attributes,
        })
    }

    fn pipeline(&mut self, gpu: &Gpu, key: &PipelineKey) -> Option<&wgpu::RenderPipeline> {
        if !self.pipelines.contains_key(key) {
            let p = self.programs[key.tech][key.pass].as_ref().ok()?;
            let st = &p.states;
            let targets: Vec<Option<wgpu::ColorTargetState>> = key
                .colors
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    f.map(|format| {
                        let written = p.ps.outputs.iter().any(|l| l.location == i as u32);
                        let blendable = gpu
                            .format_features(format)
                            .flags
                            .contains(wgpu::TextureFormatFeatureFlags::BLENDABLE);
                        wgpu::ColorTargetState {
                            format,
                            blend: key.blend.filter(|_| blendable),
                            write_mask: if written {
                                st.write_mask[i]
                            } else {
                                wgpu::ColorWrites::empty()
                            },
                        }
                    })
                })
                .collect();
            // Trailing empty slots are not attachments.
            let n = targets
                .iter()
                .rposition(Option::is_some)
                .map_or(0, |i| i + 1);
            let z = st.z_enable && !key.buffer;
            let depth_stencil = key.depth.map(|format| wgpu::DepthStencilState {
                format,
                depth_write_enabled: Some(z && st.z_write),
                depth_compare: Some(if z {
                    key.z_func
                } else {
                    wgpu::CompareFunction::Always
                }),
                stencil: if key.projected && format.has_stencil_aspect() {
                    projected_stencil()
                } else {
                    Default::default()
                },
                bias: Default::default(),
            });
            let edge_attributes: Vec<_>;
            let (array_stride, attributes) = if key.hull {
                edge_attributes =
                    p.vs.inputs
                        .iter()
                        .map(|input| {
                            let (offset, format) =
                                p.vs.input_semantics.get(&input.location).map_or(
                                    (16, wgpu::VertexFormat::Float32x4),
                                    |(usage, index)| model::edge_element(usage, *index),
                                );
                            wgpu::VertexAttribute {
                                format,
                                offset,
                                shader_location: input.location,
                            }
                        })
                        .collect();
                (model::EDGE_STRIDE, &edge_attributes)
            } else {
                (model::STRIDE, &p.attributes)
            };
            let buffers = [Some(wgpu::VertexBufferLayout {
                array_stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })];
            let pipe = gpu
                .device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(&p.ps.entry),
                    layout: Some(&p.layout),
                    vertex: wgpu::VertexState {
                        module: &p.vs_module,
                        // naga は UV1 など末尾が数字の関数名を変更する。各モジュールの唯一のエントリーを使う。
                        entry_point: None,
                        compilation_options: Default::default(),
                        buffers: &buffers,
                    },
                    primitive: wgpu::PrimitiveState {
                        front_face: wgpu::FrontFace::Cw,
                        cull_mode: match key.cull {
                            2 => Some(wgpu::Face::Front),
                            3 => Some(wgpu::Face::Back),
                            _ => None,
                        },
                        ..Default::default()
                    },
                    depth_stencil,
                    multisample: wgpu::MultisampleState {
                        count: key.samples,
                        ..Default::default()
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: if key.colors[0] == Some(wgpu::TextureFormat::Rgba16Float)
                            && key.colors[1..].iter().all(Option::is_none)
                            && key
                                .blend
                                .is_none_or(|blend| blend == wgpu::BlendState::REPLACE)
                        {
                            p.half_store.as_ref().unwrap_or(&p.ps_module)
                        } else {
                            &p.ps_module
                        },
                        entry_point: None,
                        compilation_options: Default::default(),
                        targets: &targets[..n],
                    }),
                    multiview_mask: None,
                    cache: None,
                });
            self.pipelines.insert(key.clone(), pipe);
        }
        self.pipelines.get(key)
    }

    fn placeholder(&mut self, gpu: &Gpu, dim: wgpu::TextureViewDimension) -> wgpu::TextureView {
        self.placeholders
            .entry(dim)
            .or_insert_with(|| {
                let (layers, d) = match dim {
                    wgpu::TextureViewDimension::Cube => (6, wgpu::TextureDimension::D2),
                    wgpu::TextureViewDimension::D3 => (1, wgpu::TextureDimension::D3),
                    _ => (1, wgpu::TextureDimension::D2),
                };
                let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("placeholder"),
                    size: wgpu::Extent3d {
                        width: 1,
                        height: 1,
                        depth_or_array_layers: layers,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: d,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                for z in 0..layers {
                    gpu.queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &t,
                            mip_level: 0,
                            origin: wgpu::Origin3d { x: 0, y: 0, z },
                            aspect: wgpu::TextureAspect::All,
                        },
                        &[0, 0, 0, 255],
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(4),
                            rows_per_image: Some(1),
                        },
                        wgpu::Extent3d {
                            width: 1,
                            height: 1,
                            depth_or_array_layers: 1,
                        },
                    );
                }
                t.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(dim),
                    ..Default::default()
                })
            })
            .clone()
    }

    /// The sampler parameter on register `reg` of `shader`, and its `sampler_state`.
    fn sampler_param(&self, shader: &Shader, reg: u32) -> Option<usize> {
        let c = shader.constants.iter().find(|c| {
            c.set == mds_shader::ctab::RegisterSet::Sampler
                && (u32::from(c.index)..u32::from(c.index) + u32::from(c.count)).contains(&reg)
        })?;
        self.fx.ast.globals.iter().position(|g| g.name == c.name)
    }

    fn sampler_state(&self, global: usize) -> &[mds_fx::ast::StateAssignment] {
        match &self.fx.ast.globals[global].initializer {
            Some(mds_fx::ast::Initializer::Sampler(s)) => &s.states,
            _ => &[],
        }
    }

    // Preserve fixed-point FP16 linear sampling on single-level, clamped
    // 2D targets, using the effect's declared texture and sampler states.
    fn half_filter(&self, shader: &Shader) -> String {
        let mut wgsl = shader.wgsl.clone();
        if shader.stage != Stage::Fragment {
            return wgsl;
        }
        let mut changed = false;
        for slot in &shader.slots {
            let Slot::Texture {
                reg,
                dim: wgpu::TextureViewDimension::D2,
                ..
            } = slot
            else {
                continue;
            };
            let Some(global) = self.sampler_param(shader, *reg) else {
                continue;
            };
            let (texture, desc) = state::sampler(self.sampler_state(global), true, false);
            let Some(texture) = texture else { continue };
            let Some(p) = self.sas.fx.param_by_name(&texture) else {
                continue;
            };
            let Some(resource) = self.sas.bound[p].map(|r| &self.sas.resources[r]) else {
                continue;
            };
            let Some(t) = resource.texture else { continue };
            if resource::wgpu_format(t.format, wgpu::Features::empty())
                != Some(wgpu::TextureFormat::Rgba16Float)
                || t.levels != 1
                || !t.is_render_target()
                || desc.min_filter != wgpu::FilterMode::Linear
                || desc.mag_filter != wgpu::FilterMode::Linear
                || desc.anisotropy_clamp != 1
                || desc.address_mode_u != wgpu::AddressMode::ClampToEdge
                || desc.address_mode_v != wgpu::AddressMode::ClampToEdge
            {
                continue;
            }
            for (original, adjusted) in [
                ("textureSampleLevel", "mds_half_sample_level"),
                ("textureSample", "mds_half_sample"),
            ] {
                let old = format!("{original}(t{reg}_, s{reg}_,");
                if wgsl.contains(&old) {
                    let new = format!("{adjusted}(t{reg}_, s{reg}_,");
                    wgsl = wgsl.replace(&old, &new);
                    changed = true;
                }
            }
        }
        if changed {
            wgsl.push_str(concat!(
                include_str!("shader/float16_quantize.wgsl"),
                include_str!("shader/half_filter.wgsl")
            ));
        }
        wgsl
    }

    /// The bind group of one stage for a draw.
    fn bind_group(
        &mut self,
        gpu: &Gpu,
        key: &PipelineKey,
        stage: Stage,
        dev: &mut Device,
        draw: &Draw,
        fixed: Option<&fixed::Values>,
    ) -> wgpu::BindGroup {
        let material = draw.material;
        let draw_type = draw.draw_type;
        enum Res {
            Buffer(wgpu::Buffer),
            View(wgpu::TextureView),
            Sampler(wgpu::Sampler),
        }
        let program = (key.tech, key.pass);
        let mut resources = Vec::new();
        let slots = {
            let p = self.programs[program.0][program.1].as_ref().unwrap();
            let s = if stage == Stage::Vertex { &p.vs } else { &p.ps };
            s.slots.clone()
        };
        for slot in &slots {
            let res = match slot {
                Slot::ClipOffset => {
                    let snapshot = dev.scene_snapshot && dev.rt[0] == Some(MAIN);
                    let pass = self.programs[program.0][program.1].as_ref().unwrap();
                    let offset = if pass.affine_buffer {
                        [
                            1. / dev.vp.width as f32,
                            -1. / dev.vp.height as f32,
                            dev.vp.x as f32,
                            dev.vp.y as f32,
                        ]
                    } else if key.buffer || key.clip_geometry || snapshot {
                        [1. / dev.vp.width as f32, -1. / dev.vp.height as f32, 0., 0.]
                    } else {
                        [0.; 4]
                    };
                    let bytes = offset
                        .into_iter()
                        .flat_map(f32::to_le_bytes)
                        .collect::<Vec<_>>();
                    Res::Buffer(model::buffer(
                        &gpu.device,
                        wgpu::BufferUsages::UNIFORM,
                        &bytes,
                    ))
                }
                Slot::Uniform { .. } if let Some(bytes) = fixed.and_then(|f| f.uniform(stage)) => {
                    Res::Buffer(model::buffer(
                        &gpu.device,
                        wgpu::BufferUsages::UNIFORM,
                        bytes,
                    ))
                }
                Slot::Uniform { cb, rows } => {
                    let p = self.programs[program.0][program.1].as_ref().unwrap();
                    let s = if stage == Stage::Vertex { &p.vs } else { &p.ps };
                    let mut data = vec![[0f32; 4]; *rows as usize];
                    let set = match cb {
                        0 => mds_shader::ctab::RegisterSet::Float4,
                        1 => mds_shader::ctab::RegisterSet::Int4,
                        _ => mds_shader::ctab::RegisterSet::Bool,
                    };
                    for c in s.constants.iter().filter(|c| c.set == set) {
                        let Some(i) = self.sas.fx.param_by_name(&c.name) else {
                            continue;
                        };
                        let regs = bind::registers(
                            &self.sas.fx.params[i].desc,
                            self.row_major.get(i).copied().unwrap_or(false),
                            &self.values[i],
                            c.count as usize,
                        );
                        for (k, r) in regs.into_iter().enumerate() {
                            if let Some(d) = data.get_mut(c.index as usize + k) {
                                *d = r;
                            }
                        }
                    }
                    let bytes: Vec<u8> = data
                        .iter()
                        .flatten()
                        .flat_map(|f| {
                            if *cb == 0 {
                                f.to_le_bytes()
                            } else {
                                (*f as i32).to_le_bytes()
                            }
                        })
                        .collect();
                    Res::Buffer(model::buffer(
                        &gpu.device,
                        wgpu::BufferUsages::UNIFORM,
                        &bytes,
                    ))
                }
                Slot::Sampler { reg, .. }
                    if stage == Stage::Fragment && fixed.is_some_and(|f| f.pixel.is_some()) =>
                {
                    let p = self.programs[program.0][program.1].as_ref().unwrap();
                    Res::Sampler(p.fixed.as_ref().unwrap().samplers[*reg as usize].clone())
                }
                Slot::Sampler { reg, comparison } => {
                    let p = self.programs[program.0][program.1].as_ref().unwrap();
                    let s = if stage == Stage::Vertex { &p.vs } else { &p.ps };
                    let global = self.sampler_param(s, *reg);
                    let states = global.map_or(&[][..], |g| self.sampler_state(g));
                    let border = gpu
                        .features
                        .contains(wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER);
                    let (texture, mut desc) = state::sampler(states, border, *comparison);
                    let inherited = *reg < 3
                        && draw.scene.mipmap
                        && !comparison
                        && stage == Stage::Fragment
                        && texture
                            .as_deref()
                            .and_then(|name| self.sas.fx.param_by_name(name))
                            .and_then(|param| self.sas.bound[param])
                            .and_then(|resource| dev.resources.tex_surfaces.get(resource))
                            .is_some_and(|surfaces| {
                                surfaces
                                    .iter()
                                    .any(|&index| dev.surfaces[index].resolved_snapshot)
                            });
                    let key = (global.unwrap_or(usize::MAX), *comparison, inherited);
                    if inherited {
                        state::inherit_snapshot_sampler(states, &mut desc);
                    }
                    let sampler = self
                        .samplers
                        .entry(key)
                        .or_insert_with(|| gpu.device.create_sampler(&desc));
                    Res::Sampler(sampler.clone())
                }
                Slot::Texture { reg, dim, .. } => {
                    let p = self.programs[program.0][program.1].as_ref().unwrap();
                    let s = if stage == Stage::Vertex { &p.vs } else { &p.ps };
                    let (param, semantic) = if let Some(f) =
                        fixed.filter(|f| stage == Stage::Fragment && f.pixel.is_some())
                    {
                        match f.textures[*reg as usize] {
                            fixed::Texture::Material(n) => (None, Some(n)),
                            fixed::Texture::Parameter(n) => (Some(n), None),
                            fixed::Texture::None => (None, None),
                        }
                    } else {
                        let param = self
                            .sampler_param(s, *reg)
                            .and_then(|g| state::sampler(self.sampler_state(g), false, false).0)
                            .and_then(|name| self.sas.fx.param_by_name(&name));
                        let semantic = param
                            .and_then(|p| material_texture_slot(&self.sas.fx.params[p].semantic));
                        (param, semantic)
                    };
                    if let Some(material_slot) = semantic {
                        let texture = material.and_then(|m| match material_slot {
                            0 if draw_type <= bind::DRAW_OBJECT => m.textures.texture.as_ref(),
                            1 if draw_type <= bind::DRAW_OBJECT => m.textures.sphere.as_ref(),
                            2 => m.textures.toon.as_ref(),
                            _ => None,
                        });
                        let view = texture
                            .filter(|_| *dim == wgpu::TextureViewDimension::D2)
                            .map(model::MaterialTexture::view)
                            .unwrap_or_else(|| self.placeholder(gpu, *dim));
                        resources.push((slot.binding(), Res::View(view)));
                        continue;
                    }
                    let animated = param
                        .and_then(|param| self.animes.iter().find(|a| a.param == param))
                        .filter(|_| *dim == wgpu::TextureViewDimension::D2)
                        .map(|a| a.texture.create_view(&Default::default()));
                    let view = param
                        .and_then(|param| self.sas.bound[param])
                        .filter(|&r| {
                            !dev.colors().iter().flatten().any(|&i| {
                                dev.surfaces[i].resource == Some(r)
                                    && dev.resources.tex_surfaces[r].contains(&i)
                            })
                        })
                        .and_then(|r| {
                            let c = self.created[r].as_ref()?;
                            let want = match c.kind {
                                TexKind::Plain => wgpu::TextureViewDimension::D2,
                                TexKind::Cube => wgpu::TextureViewDimension::Cube,
                                TexKind::Volume => wgpu::TextureViewDimension::D3,
                            };
                            let tex = c.sampled(&mut dev.encoder)?;
                            let float_ok = tex.format().sample_type(None, Some(gpu.features))
                                == Some(wgpu::TextureSampleType::Float { filterable: true });
                            (want == *dim && float_ok).then(|| {
                                tex.create_view(&wgpu::TextureViewDescriptor {
                                    dimension: Some(want),
                                    ..Default::default()
                                })
                            })
                        });
                    Res::View(match view.or(animated) {
                        Some(v) => v,
                        None => self.placeholder(gpu, *dim),
                    })
                }
            };
            resources.push((slot.binding(), res));
        }
        let p = self.programs[program.0][program.1].as_ref().unwrap();
        let entries: Vec<_> = resources
            .iter()
            .map(|(b, r)| wgpu::BindGroupEntry {
                binding: *b,
                resource: match r {
                    Res::Buffer(b) => b.as_entire_binding(),
                    Res::View(v) => wgpu::BindingResource::TextureView(v),
                    Res::Sampler(s) => wgpu::BindingResource::Sampler(s),
                },
            })
            .collect();
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &p.layouts[stage.group() as usize],
            entries: &entries,
        })
    }
}

fn material_texture_slot(semantic: &str) -> Option<u8> {
    [
        "MaterialTexture",
        "MaterialSphereMap",
        "MaterialToonTexture",
    ]
    .iter()
    .position(|s| semantic.eq_ignore_ascii_case(s))
    .map(|i| i as u8)
}

pub struct Surface {
    pub name: String,
    pub width: u32,
    pub height: u32,
    render_target: bool,
    d3d_format: u32,
    view: wgpu::TextureView,
    format: wgpu::TextureFormat,
    /// The resource whose texture this is, for the sample-while-bound check.
    resource: Option<usize>,
    texture: wgpu::Texture,
    layer: u32,
    staged_color: Option<u32>,
    staged_depth: Option<f32>,
    resolved_snapshot: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Viewport {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

const MAIN: usize = 0;
const MAIN_DEPTH_SURFACE: usize = 1;
const SCRATCH: usize = 2;

#[derive(Default)]
pub(crate) struct Resources {
    tex_surfaces: Vec<Vec<usize>>,
    depth_of: Vec<Option<usize>>,
}

/// The bound targets and the surfaces they can name.
pub struct Device {
    pub surfaces: Vec<Surface>,
    rt: [Option<usize>; 4],
    ds: Option<usize>,
    vp: Viewport,
    scene_snapshot: bool,
    pub(crate) shared_geometry: bool,
    pub(crate) resources: Resources,
    scratch_depth: HashMap<(u32, u32, u32), wgpu::TextureView>,
    pub encoder: wgpu::CommandEncoder,
}

pub(crate) fn single_view(t: &wgpu::Texture, layer: u32) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_mip_level: 0,
        mip_level_count: Some(1),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

impl Surface {
    fn new(
        name: &str,
        t: &wgpu::Texture,
        layer: u32,
        render_target: bool,
        d3d_format: u32,
        resource: Option<usize>,
    ) -> Surface {
        Surface {
            name: name.to_string(),
            width: t.width(),
            height: t.height(),
            render_target,
            d3d_format,
            view: single_view(t, layer),
            format: t.format(),
            resource,
            texture: t.clone(),
            layer,
            staged_color: None,
            staged_depth: None,
            resolved_snapshot: false,
        }
    }
}

impl Device {
    /// `main`, `main.depth`, `scratch`, and every surface of the effect's resources, named as
    /// `mds_mme::run::Device` names them.
    pub fn new(gpu: &Gpu, effect: &Effect, target: &Target) -> Device {
        let mut dev = Self::main(gpu, target);
        dev.resources = dev.register(effect);
        dev
    }

    pub(crate) fn inherit(&mut self, parent: &Device) {
        self.vp = parent.vp;
        self.scene_snapshot = self.surfaces[MAIN].texture.sample_count() > 1
            && parent.rt[0].is_some_and(|index| parent.surfaces[index].name == "snapshot");
        for slot in 1..4 {
            if let Some(i) = parent.rt[slot] {
                let s = &parent.surfaces[i];
                self.rt[slot] = Some(self.surfaces.len());
                self.surfaces.push(Surface::new(
                    &s.name,
                    &s.texture,
                    s.layer,
                    true,
                    s.d3d_format,
                    None,
                ));
            }
        }
    }

    pub(crate) fn main(gpu: &Gpu, target: &Target) -> Device {
        let scratch = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scratch"),
            size: wgpu::Extent3d {
                width: 16,
                height: 16,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: MAIN_COLOR,
            usage: resource::COLOR_USAGE,
            view_formats: &[],
        });
        let surfaces = vec![
            Surface::new("main", &target.color, 0, true, fmt::A8R8G8B8, None),
            Surface::new("main.depth", &target.depth, 0, false, fmt::D24S8, None),
            Surface::new("scratch", &scratch, 0, true, fmt::A8R8G8B8, None),
        ];
        let (w, h) = (target.color.width(), target.color.height());
        Device {
            surfaces,
            rt: [Some(MAIN), None, None, None],
            ds: Some(MAIN_DEPTH_SURFACE),
            vp: Viewport {
                x: 0,
                y: 0,
                width: w,
                height: h,
            },
            resources: Resources::default(),
            scene_snapshot: false,
            shared_geometry: false,
            scratch_depth: HashMap::new(),
            encoder: gpu.device.create_command_encoder(&Default::default()),
        }
    }

    pub(crate) fn register(&mut self, effect: &Effect) -> Resources {
        let surfaces = &mut self.surfaces;
        let mut tex_surfaces = vec![Vec::new(); effect.created.len()];
        let mut depth_of = vec![None; effect.created.len()];
        for (i, r) in effect.sas.resources.iter().enumerate() {
            let Some(c) = &effect.created[i] else {
                continue;
            };
            if let Some(d) = &c.depth {
                let name = if r.semantic == SEM_RENDER_DEPTH {
                    depth_of[i] = Some(surfaces.len());
                    r.name.clone()
                } else {
                    format!("{}.depth", r.name)
                };
                surfaces.push(Surface::new(&name, d, 0, false, c.depth_format, None));
            }
            let (Some(t), Some(tex)) = (r.texture, &c.texture) else {
                continue;
            };
            let mut bind = |name: &str, layer| {
                tex_surfaces[i].push(surfaces.len());
                surfaces.push(Surface::new(
                    name,
                    tex,
                    layer,
                    t.is_render_target(),
                    c.format,
                    Some(i),
                ));
            };
            match t.kind {
                TexKind::Plain => bind(&r.name, 0),
                TexKind::Cube => {
                    for face in 0..6 {
                        bind(&format!("{}[{face}]", r.name), face);
                    }
                }
                TexKind::Volume => {}
            }
        }
        Resources {
            tex_surfaces,
            depth_of,
        }
    }

    /// The bound color 0 and depth stencil as a [`Target`] the host's scene draws into at
    /// `ScriptExternal`, after the commands recorded so far are submitted; why not, otherwise.
    pub fn external_target(&mut self, gpu: &Gpu) -> Result<Target, String> {
        let enc = std::mem::replace(
            &mut self.encoder,
            gpu.device.create_command_encoder(&Default::default()),
        );
        gpu.queue.submit([enc.finish()]);
        let (Some(rt), Some(ds)) = (self.rt[0], self.ds) else {
            return Err("ScriptExternal: no depth stencil bound".into());
        };
        let (rt, ds) = (&self.surfaces[rt], &self.surfaces[ds]);
        // ponytail: a Target is a whole texture; a cube face needs a layer in Target.
        if rt.layer != 0 || rt.texture.depth_or_array_layers() != 1 {
            return Err(format!("ScriptExternal: {} is a cube face", rt.name));
        }
        Ok(Target {
            color: rt.texture.clone(),
            depth: ds.texture.clone(),
        })
    }

    /// `rt0=.. rt1=.. rt2=.. rt3=.. ds=.. viewport=WxH+X+Y`.
    pub fn bindings(&self) -> String {
        let name = |s: Option<usize>| s.map_or("none", |i| self.surfaces[i].name.as_str());
        format!(
            "rt0={} rt1={} rt2={} rt3={} ds={} viewport={}x{}+{}+{}",
            name(self.rt[0]),
            name(self.rt[1]),
            name(self.rt[2]),
            name(self.rt[3]),
            name(self.ds),
            self.vp.width,
            self.vp.height,
            self.vp.x,
            self.vp.y
        )
    }

    fn set_render_target(&mut self, slot: usize, s: Option<usize>) -> u32 {
        if slot >= 4
            || (slot == 0 && s.is_none())
            || s.is_some_and(|i| !self.surfaces[i].render_target)
        {
            return INVALIDCALL;
        }
        self.rt[slot] = s;
        if let (0, Some(i)) = (slot, s) {
            self.vp = self.full(i);
        }
        S_OK
    }

    fn full(&self, i: usize) -> Viewport {
        Viewport {
            x: 0,
            y: 0,
            width: self.surfaces[i].width,
            height: self.surfaces[i].height,
        }
    }

    fn set_depth(&mut self, s: Option<usize>) -> u32 {
        if s.is_some_and(|i| !self.surfaces[i].format.is_depth_stencil_format()) {
            return INVALIDCALL;
        }
        self.ds = s;
        S_OK
    }

    fn set_viewport(&mut self, vp: Viewport) {
        let rt0 = &self.surfaces[self.rt[0].unwrap_or(MAIN)];
        if vp.x + vp.width <= rt0.width && vp.y + vp.height <= rt0.height {
            self.vp = vp;
        }
    }

    /// The depth view a pass with the current targets uses.
    fn depth_view(&mut self, gpu: &Gpu) -> Option<(wgpu::TextureView, wgpu::TextureFormat)> {
        let ds = self.ds?;
        let rt0 = &self.surfaces[self.rt[0]?];
        let d = &self.surfaces[ds];
        let samples = rt0.texture.sample_count();
        if (d.width, d.height, d.texture.sample_count()) == (rt0.width, rt0.height, samples) {
            return Some((d.view.clone(), d.format));
        }
        let (w, h, format) = (rt0.width, rt0.height, d.format);
        let view = self
            .scratch_depth
            .entry((w, h, samples))
            .or_insert_with(|| {
                gpu.device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("scratch depth"),
                        size: wgpu::Extent3d {
                            width: w,
                            height: h,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: samples,
                        dimension: wgpu::TextureDimension::D2,
                        format: MAIN_DEPTH,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
            })
            .clone();
        Some((
            view,
            if format == MAIN_DEPTH {
                format
            } else {
                MAIN_DEPTH
            },
        ))
    }

    /// The color attachments of the bound targets that have color 0's size.
    fn colors(&self) -> [Option<usize>; 4] {
        let Some(rt0) = self.rt[0] else {
            return [None; 4];
        };
        let size = |i: usize| {
            let s = &self.surfaces[i];
            (s.width, s.height, s.texture.sample_count())
        };
        self.rt.map(|s| s.filter(|&i| size(i) == size(rt0)))
    }

    pub fn clear_main(&mut self, color: u32) {
        self.clear_backbuffer(color, 1.0);
    }

    fn clear_backbuffer(&mut self, color: u32, depth: f32) {
        let (rt, ds) = (self.rt, self.ds);
        self.rt = [Some(MAIN), None, None, None];
        self.ds = Some(MAIN_DEPTH_SURFACE);
        self.clear(7, color, depth);
        (self.rt, self.ds) = (rt, ds);
    }

    /// `IDirect3DDevice9::Clear` of the bound targets (`D3DCLEAR_TARGET`) or the depth stencil
    /// (`D3DCLEAR_ZBUFFER | D3DCLEAR_STENCIL`).
    fn clear(&mut self, flags: i32, color: u32, depth: f32) {
        if flags & 1 != 0 {
            let value = d3d_color(color);
            for s in self.rt.into_iter().flatten() {
                self.surfaces[s].staged_color = Some(color);
                self.surfaces[s].resolved_snapshot = false;
                let view = self.surfaces[s].view.clone();
                self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Clear=Color"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(value),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            }
        }
        if flags & 6 != 0 {
            if let Some(ds) = self.ds {
                self.surfaces[ds].staged_depth = Some(depth);
                let view = self.surfaces[ds].view.clone();
                let stencil = self.surfaces[ds].format.has_stencil_aspect();
                self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Clear=Depth"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(depth.clamp(0.0, 1.0)),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: stencil.then_some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(0),
                            store: wgpu::StoreOp::Store,
                        }),
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            }
        }
    }
}

/// `SasRunState`.
pub struct RunState {
    command: usize,
    pub(crate) mask: u32,
    saved_color: [Option<usize>; 4],
    saved_depth: Option<usize>,
    saved_vp: Viewport,
    current_vp: Viewport,
    loops: Vec<(usize, i32, i32)>,
    clear_color: u32,
    clear_depth: f32,
}

impl RunState {
    pub fn new(d: &Device, background: u32) -> RunState {
        RunState {
            command: 0,
            mask: 0,
            saved_color: d.rt,
            saved_depth: d.ds,
            saved_vp: d.vp,
            current_vp: d.vp,
            loops: Vec::new(),
            clear_color: background,
            clear_depth: 1.0,
        }
    }
}

// SetProjectedStencil は参照値 2 を書き込み、同じ画素への重ね描きを防ぐ。
pub(crate) fn projected_stencil() -> wgpu::StencilState {
    let once = wgpu::StencilFaceState {
        compare: wgpu::CompareFunction::Greater,
        pass_op: wgpu::StencilOperation::Replace,
        ..Default::default()
    };
    wgpu::StencilState {
        front: once,
        back: once,
        read_mask: 0xff,
        write_mask: 0xff,
    }
}

/// What a draw puts on screen.
pub struct DrawInput<'a> {
    pub scene: &'a bind::Scene,
    /// The model and the material subset `Draw=Geometry` draws.
    pub geometry: Option<(&'a Model, usize)>,
    pub draw_type: u8,
    /// The scene's objects for `CONTROLOBJECT`. `None` leaves those parameters as they are, as
    /// the plan oracle does.
    pub controls: Option<&'a Controls>,
    /// The object the effect is assigned to, an index into `controls`.
    pub owner: Option<usize>,
    /// Inside an offscreen turn, the object that carries the offscreen target.
    pub offscreen_owner: Option<usize>,
}

/// One technique run: the effect, the device, and the lines the draws write.
pub struct Run<'a> {
    pub gpu: &'a Gpu,
    pub effect: &'a mut Effect,
    pub dev: &'a mut Device,
    pub input: &'a DrawInput<'a>,
    pub tech: usize,
    pub draws: u32,
    /// Draws that reached the GPU.
    pub drawn: u32,
    pub out: String,
    /// Why draws were left out, by reason.
    pub skipped: Vec<String>,
}

impl<'a> Run<'a> {
    pub(crate) fn new(
        gpu: &'a Gpu,
        effect: &'a mut Effect,
        dev: &'a mut Device,
        input: &'a DrawInput<'a>,
        tech: usize,
    ) -> Self {
        Self {
            gpu,
            effect,
            dev,
            input,
            tech,
            draws: 0,
            drawn: 0,
            out: String::new(),
            skipped: Vec::new(),
        }
    }

    fn restore(&mut self, st: &mut RunState) {
        if st.mask == 0 {
            return;
        }
        for i in 0..4 {
            if st.mask & (1 << (i + 1)) != 0 && (i != 0 || st.saved_color[0].is_some()) {
                self.dev.set_render_target(i, st.saved_color[i]);
            }
        }
        if st.mask & 1 != 0 {
            self.dev.set_depth(st.saved_depth);
        }
        self.dev.set_viewport(st.saved_vp);
        st.mask = 0;
    }

    fn draw(&mut self, kind: u8, pass: usize) -> u32 {
        self.draws += 1;
        for s in self.dev.rt.into_iter().flatten() {
            self.dev.surfaces[s].staged_color = None;
            self.dev.surfaces[s].resolved_snapshot = false;
        }
        let t = &self.effect.sas.techniques[self.tech];
        let p = &t.passes[pass];
        let line = format!(
            "    draw {} pass={} {} {}\n",
            if kind == 0 { "geometry" } else { "buffer" },
            p.index,
            mds_mme::plan::q(&p.name),
            self.dev.bindings()
        );
        self.out.push_str(&line);
        if let Err(why) = self.gpu_draw(kind == 1, pass) {
            self.skipped.push(why);
        } else {
            self.drawn += 1;
        }
        S_OK
    }

    fn gpu_draw(&mut self, buffer: bool, pass: usize) -> Result<(), String> {
        let tech = self.tech;
        let program = self.effect.programs[tech][pass]
            .as_ref()
            .map_err(Clone::clone)?;
        let geometry = if buffer {
            None
        } else {
            Some(self.input.geometry.ok_or("Draw=Geometry with no model")?)
        };
        let material = self.input.geometry.and_then(|(m, s)| m.materials.get(s));
        if geometry.is_some() && material.is_none_or(|m| m.count == 0) {
            return Err("empty subset".into());
        }
        let fixed_scene = program
            .fixed
            .as_ref()
            .and_then(|_| fixed::affine_scene(self.input.scene));
        let draw = Draw {
            scene: fixed_scene.as_ref().unwrap_or(self.input.scene),
            material,
            draw_type: self.input.draw_type,
            subsets: self.input.geometry.map_or(0, |(m, _)| m.materials.len()),
        };
        bind::bind_semantics(&self.effect.sas.fx.params, &mut self.effect.values, &draw);

        let colors = self.dev.colors();
        let depth = self.dev.depth_view(self.gpu);
        let edge = self.input.draw_type == bind::DRAW_EDGE;
        let projected = self.input.draw_type == bind::DRAW_SHADOW;
        let zplot = self.input.draw_type == bind::DRAW_ZPLOT;
        let hull = (edge || projected) && geometry.is_some_and(|(m, _)| m.edge_vertices.is_some());
        let fixed = program
            .fixed
            .as_ref()
            .map(|f| f.values(&self.effect.values, &draw, buffer, self.dev.vp, &program.ps));
        let fixed_vertex = program.fixed.as_ref().is_some_and(|f| f.vertex);
        // 旧版の zplot の両面判定は輪郭ビットで、通常の両面描画ビットとは別。
        let cull = if buffer && !fixed_vertex {
            1
        } else {
            program.states.cull.unwrap_or(
                if projected
                    || (zplot && material.is_some_and(|m| m.edge))
                    || (fixed.is_some()
                        && !buffer
                        && !edge
                        && !zplot
                        && material.is_some_and(|m| m.double_sided))
                {
                    1
                } else if edge {
                    2
                } else {
                    3
                },
            )
        };
        let z_func = program.states.z_func.unwrap_or(if edge || projected {
            wgpu::CompareFunction::Less
        } else {
            wgpu::CompareFunction::LessEqual
        });
        let shared_geometry = self.dev.shared_geometry
            && !buffer
            && geometry.is_some()
            && colors[0] == Some(MAIN)
            && self.dev.ds == Some(MAIN_DEPTH_SURFACE);
        // Shared programmable draws use the same clip-space shift as the standard renderer.
        let clip_geometry = shared_geometry && !fixed_vertex;
        let key = PipelineKey {
            tech,
            pass,
            buffer,
            hull,
            clip_geometry,
            projected,
            blend: program.states.blend_for(
                !zplot
                    && (!projected || self.input.scene.ground_shadow.is_none_or(|g| g.translucent)),
                self.input.scene.additive_blend,
            ),
            cull,
            z_func,
            colors: colors.map(|s| s.map(|i| self.dev.surfaces[i].format)),
            samples: colors[0].map_or(1, |i| self.dev.surfaces[i].texture.sample_count()),
            depth: depth.as_ref().map(|d| d.1),
        };
        let groups = [Stage::Vertex, Stage::Fragment].map(|stage| {
            self.effect
                .bind_group(self.gpu, &key, stage, self.dev, &draw, fixed.as_ref())
        });
        let vp = self.dev.vp;
        let quad;
        let (vertices, indices, range) = match geometry {
            Some((m, s)) => {
                let mat = &m.materials[s];
                (
                    if hull {
                        m.edge_vertices.as_ref().unwrap()
                    } else {
                        &m.vertices
                    },
                    Some(&m.indices),
                    mat.start..mat.start + mat.count,
                )
            }
            None => {
                quad = model::buffer(
                    &self.gpu.device,
                    wgpu::BufferUsages::VERTEX,
                    &model::quad(vp.width, vp.height),
                );
                (&quad, None, 0..6)
            }
        };
        let views: Vec<Option<wgpu::TextureView>> = colors
            .iter()
            .map(|s| s.map(|i| self.dev.surfaces[i].view.clone()))
            .collect();
        let n = views.iter().rposition(Option::is_some).map_or(0, |i| i + 1);
        let attachments: Vec<_> = views[..n]
            .iter()
            .map(|v| {
                v.as_ref().map(|view| wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })
            })
            .collect();
        let pipeline = self
            .effect
            .pipeline(self.gpu, &key)
            .ok_or("no pipeline")?
            .clone();
        let stencil = depth.as_ref().is_some_and(|d| d.1.has_stencil_aspect());
        let mut rp = self
            .dev
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pass"),
                color_attachments: &attachments,
                depth_stencil_attachment: depth.as_ref().map(|(view, _)| {
                    wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: stencil.then_some(wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        }),
                    }
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        rp.set_pipeline(&pipeline);
        if projected && stencil {
            rp.set_stencil_reference(2);
        }
        rp.set_bind_group(0, &groups[0], &[]);
        rp.set_bind_group(1, &groups[1], &[]);
        // Draw=Buffer のプログラマブル頂点シェーダーはクリップ座標で補正済み。
        // Geometry which shares the main depth uses the host pixel center.
        let [dx, dy] = if !clip_geometry
            && (!buffer || fixed_vertex)
            && (fixed.is_some()
                || projected
                || edge
                || zplot
                || self.input.offscreen_owner.is_some()
                || shared_geometry)
        {
            mds_render::PIXEL_OFFSET_D3D9
        } else {
            [0.0; 2]
        };
        rp.set_viewport(
            vp.x as f32 + dx,
            vp.y as f32 + dy,
            vp.width as f32,
            vp.height as f32,
            0.0,
            1.0,
        );
        // SasDefaultDrawBufferPass はホストの深度テストを無効にするが、
        // シザー矩形の外は描かない。小さい中間ターゲットでは描画面の範囲で切る。
        if let Some([left, top, right, bottom]) = self.input.scene.scissor {
            let right = right.min(vp.x + vp.width);
            let bottom = bottom.min(vp.y + vp.height);
            if left >= right || top >= bottom {
                return Ok(());
            }
            rp.set_scissor_rect(left, top, right - left, bottom - top);
        }
        rp.set_vertex_buffer(0, vertices.slice(..));
        match indices {
            Some(ib) => {
                rp.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(range, 0, 0..1);
            }
            None => rp.draw(range, 0..1),
        }
        Ok(())
    }

    fn report_target(&mut self, param: Option<usize>, slot: Option<usize>, hr: u32) {
        let sas = &mut self.effect.sas;
        let pname = param
            .map_or("", |p| sas.fx.params[p].name.as_str())
            .to_string();
        let tname = sas.techniques[self.tech].name.clone();
        let code = if hr == CODE_1 {
            String::new()
        } else {
            format!(" [{hr:08X}]")
        };
        let target = match slot {
            Some(s) => format!("RenderColorTarget{s}"),
            None => "RenderDepthStencilTarget".to_string(),
        };
        let path = sas.path.clone();
        sas.log.push_str(&format!(
            "{path}:\nError: invalid render target: {target}={pname}{code}  (technique: {tname})\n"
        ));
    }

    /// `SasApplyCommandImpl`.
    fn apply(&mut self, cmd: &Cmd, st: &mut RunState, pass: Option<usize>) -> u32 {
        match cmd.id {
            CMD_RT0..=4 => {
                let slot = usize::from(cmd.id - CMD_RT0);
                let bit = 1 << (slot + 1);
                let Some(param) = cmd.param else {
                    if slot != 0 || st.saved_color[0].is_some() {
                        let hr = self.dev.set_render_target(slot, st.saved_color[slot]);
                        if hr != S_OK {
                            self.report_target(None, Some(slot), hr);
                            return hr;
                        }
                        st.mask &= !bit;
                        if slot == 0 {
                            st.current_vp = st.saved_vp;
                        }
                        self.dev.set_viewport(st.current_vp);
                        return hr;
                    }
                    self.report_target(None, Some(slot), CODE_1);
                    return CODE_1;
                };
                let surf = match self.effect.sas.bound[param] {
                    None if slot == 0 => Some(SCRATCH),
                    None => None,
                    Some(r) => {
                        let tex = self.effect.sas.resources[r].texture.map(|t| t.kind);
                        let faces = &self.dev.resources.tex_surfaces[r];
                        let pick = match (cmd.value, tex) {
                            (e, Some(TexKind::Cube)) if e >= 0 => faces.get(e as usize).copied(),
                            (e, Some(TexKind::Plain)) if e < 0 => faces.first().copied(),
                            _ => None,
                        };
                        match pick {
                            Some(s) => Some(s),
                            None => {
                                self.report_target(Some(param), Some(slot), CODE_1);
                                return CODE_1;
                            }
                        }
                    }
                };
                let hr = self.dev.set_render_target(slot, surf);
                if hr != S_OK {
                    self.report_target(Some(param), Some(slot), hr);
                    return hr;
                }
                if let Some(c) =
                    self.effect.sas.bound[param].and_then(|r| self.effect.created[r].as_ref())
                {
                    c.mark_written();
                }
                st.mask |= bit;
                if let (0, Some(s)) = (slot, surf) {
                    st.current_vp = self.dev.full(s);
                }
                self.dev.set_viewport(st.current_vp);
                hr
            }
            CMD_DEPTH => {
                let Some(param) = cmd.param else {
                    let hr = self.dev.set_depth(st.saved_depth);
                    if hr != S_OK {
                        self.report_target(None, None, hr);
                        return hr;
                    }
                    st.mask &= !1;
                    self.dev.set_viewport(st.current_vp);
                    return hr;
                };
                let surf = match self.effect.sas.bound[param] {
                    None => None,
                    Some(r) => match self.dev.resources.depth_of[r] {
                        Some(s) => Some(s),
                        None => {
                            self.report_target(Some(param), None, CODE_1);
                            return CODE_1;
                        }
                    },
                };
                let hr = self.dev.set_depth(surf);
                if hr != S_OK {
                    self.report_target(Some(param), None, hr);
                    return hr;
                }
                st.mask |= 1;
                self.dev.set_viewport(st.current_vp);
                hr
            }
            CMD_CLEAR_SET_COLOR => {
                let mut f = [1.0f32; 4];
                if let Some(p) = cmd.param {
                    for (d, s) in f.iter_mut().zip(&self.effect.values[p]) {
                        *d = *s;
                    }
                }
                let c = f.map(|v| {
                    let v = if v > 0.0 { v.min(1.0) } else { 0.0 };
                    (v * 255.0) as i32 as u32
                });
                st.clear_color = (c[3] << 24) | (c[0] << 16) | (c[1] << 8) | c[2];
                S_OK
            }
            CMD_CLEAR_SET_DEPTH => {
                if let Some(v) = cmd.param.and_then(|p| self.effect.values[p].first()) {
                    st.clear_depth = *v;
                }
                S_OK
            }
            CMD_CLEAR => {
                self.dev.clear(cmd.value, st.clear_color, st.clear_depth);
                S_OK
            }
            CMD_DRAW_GEOMETRY | CMD_DRAW_BUFFER => match pass {
                Some(p) => self.draw(cmd.id - CMD_DRAW_GEOMETRY, p),
                None => S_OK,
            },
            _ => S_OK,
        }
    }

    fn report_error(&mut self, pass: usize, hr: u32) {
        let sas = &mut self.effect.sas;
        let t = &sas.techniques[self.tech];
        let line = format!(
            "technique: {}, pass: {}:\nDirectX Error: Unknown [{hr:08X}]\nFailed to run the effect script:\n",
            t.name, t.passes[pass].name
        );
        sas.log.push_str(&line);
    }

    /// `SasRunPassCommands`.
    fn run_pass(&mut self, pass: usize, st: &mut RunState) -> u32 {
        let p = &self.effect.sas.techniques[self.tech].passes[pass];
        if p.script.is_none() {
            let hr = self.draw(0, pass);
            if hr != S_OK {
                self.report_error(pass, hr);
            }
            return hr;
        }
        let cmds = p.cmds.clone();
        for c in &cmds {
            let hr = self.apply(c, st, Some(pass));
            if hr != S_OK {
                if c.id == CMD_DRAW_GEOMETRY || c.id == CMD_DRAW_BUFFER {
                    self.report_error(pass, hr);
                }
                return hr;
            }
        }
        S_OK
    }

    /// SasNoteRunFailureFirstCause は再読み込みまで最初の失敗だけを記録する。
    fn run_failure(&mut self, command: Option<(usize, u8)>, hr: u32) {
        let sas = &mut self.effect.sas;
        if sas.run_failed {
            return;
        }
        let (location, index, name) = match command {
            Some((index, id)) => (
                if id == CMD_PASS {
                    "Pass command loop"
                } else {
                    "script command"
                },
                index as i32,
                CMD_NAMES[usize::from(id)],
            ),
            None => ("technique pass loop", -1, "PassCommands"),
        };
        sas.log.push_str(&format!(
            "Error: script run failed, effect disabled (runFailed latch): {location}, command {index} ({name}), hr=0x{hr:08X}  {}\n",
            sas.path
        ));
        sas.run_failed = true;
    }

    /// `SasRunTechniqueWalk`: the result, and whether the walk suspended at `ScriptExternal`.
    pub fn walk(&mut self, st: &mut RunState, step: bool) -> (u32, bool) {
        let t = &self.effect.sas.techniques[self.tech];
        if t.script.is_none() {
            if step {
                return (S_OK, false);
            }
            let mut hr = S_OK;
            for p in 0..t.passes.len() {
                hr = self.run_pass(p, st);
                if hr != S_OK {
                    break;
                }
            }
            self.restore(st);
            if hr != S_OK {
                self.run_failure(None, hr);
            }
            return (hr, false);
        }
        let cmds = t.cmds.clone();
        while st.command < cmds.len() {
            let cmd = &cmds[st.command];
            let mut advance = true;
            match cmd.id {
                CMD_PASS => {
                    let pass = self.effect.sas.techniques[self.tech]
                        .passes
                        .iter()
                        .position(|p| p.index == cmd.value);
                    if let Some(p) = pass {
                        let hr = self.run_pass(p, st);
                        if hr != S_OK {
                            self.run_failure(Some((st.command, cmd.id)), hr);
                            self.restore(st);
                            return (hr, false);
                        }
                    }
                }
                CMD_SCRIPT_EXTERNAL if step => return (S_OK, true),
                CMD_LOOP_BY_COUNT => {
                    let count = cmd
                        .param
                        .and_then(|p| self.effect.values[p].first().map(|v| *v as i32))
                        .unwrap_or(0);
                    if count <= 0 {
                        st.command = skip_loop(&cmds, st.command);
                        advance = false;
                    } else {
                        st.loops.push((st.command, 0, count));
                    }
                }
                CMD_LOOP_GET_INDEX => {
                    let i = st.loops.last().map_or(0, |l| l.1);
                    if let Some(v) = cmd.param.and_then(|p| self.effect.values[p].first_mut()) {
                        *v = i as f32;
                    }
                }
                CMD_LOOP_END => {
                    if let Some(top) = st.loops.last_mut() {
                        top.1 += 1;
                        if top.1 >= top.2 {
                            st.loops.pop();
                        } else {
                            st.command = top.0;
                        }
                    }
                }
                CMD_RT0..=9 => {
                    let hr = self.apply(cmd, st, None);
                    if hr != S_OK {
                        self.run_failure(Some((st.command, cmd.id)), hr);
                        self.restore(st);
                        return (hr, false);
                    }
                }
                _ => {}
            }
            if advance {
                st.command += 1;
            }
        }
        self.restore(st);
        (S_OK, false)
    }
}

fn skip_loop(cmds: &[Cmd], at: usize) -> usize {
    let mut depth = 1;
    for (i, c) in cmds.iter().enumerate().skip(at + 1) {
        if c.id == CMD_LOOP_BY_COUNT {
            depth += 1;
        } else if c.id == CMD_LOOP_END {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
    }
    cmds.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn an_effect_that_is_known_is_not_compiled_again() {
        let (Some(gpu), Ok(vk)) = (Gpu::new().unwrap(), mds_shader::vkd3d::Vkd3d::load()) else {
            eprintln!("SKIP: no wgpu adapter or no vkd3d-shader (a skip is not a pass)");
            return;
        };
        let dir = std::env::temp_dir().join(format!("mds-mmert-known-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (file, tint) = (dir.join("a.fx"), dir.join("tint.fxsub"));
        let source = include_str!("../tests/data/draw.fx").replace("float4(1, 0, 0, 1)", "TINT");
        std::fs::write(&file, format!("#include \"tint.fxsub\"\n{source}")).unwrap();
        std::fs::write(&tint, "#define TINT float4(1, 0, 0, 1)\n").unwrap();

        let known = Shaders::default();
        let load = |known| {
            let e = Effect::load_reporting(&gpu, &vk, &file, &dir, (64, 64), known, &mut |_| {});
            let e = e.unwrap();
            let program = e.programs[0][0].as_ref().unwrap();
            [&program.vs, &program.ps].map(Arc::clone)
        };
        let first = load(Some(&known));
        let same = |other: &[Arc<Shader>; 2]| {
            let pairs = first.iter().zip(other);
            pairs.map(|(a, b)| Arc::ptr_eq(a, b)).collect::<Vec<_>>()
        };
        assert_eq!(same(&load(Some(&known))), [true, true]);
        assert_eq!(same(&load(None)), [false, false]);
        assert_eq!(known.added(), 1);
        // One sweep keeps what was loaded before it.
        known.sweep();
        assert_eq!(same(&load(Some(&known))), [true, true]);

        std::fs::write(&tint, "#define TINT float4(0, 0, 1, 1)\n").unwrap();
        let changed = load(Some(&known));
        assert_eq!(same(&changed), [false, false]);
        assert_ne!(changed[1].wgsl, first[1].wgsl);
        assert_eq!(known.added(), 2);
        std::fs::write(&tint, "#define TINT float4(1, 0, 0, 1)\n").unwrap();
        for _ in 0..2 {
            known.sweep();
        }
        assert_eq!(same(&load(Some(&known))), [false, false]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
