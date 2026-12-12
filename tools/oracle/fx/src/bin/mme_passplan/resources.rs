mod animation;
mod create;
pub use create::surface;
mod formats;

use super::parameters::annotation;
use super::{argb, float, resolve_resource, Log, Report, Runtime};
use fx_oracles::{texture::Kind, Effect, Handle, Parameter};
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D9::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Semantic {
    Color,
    Depth,
    Texture,
    Animated,
    Offscreen,
    Value,
}

impl Semantic {
    fn name(self) -> &'static str {
        match self {
            Self::Color => "RenderColorTarget",
            Self::Depth => "RenderDepthStencilTarget",
            Self::Texture => "Texture",
            Self::Animated => "AnimatedTexture",
            Self::Offscreen => "OffScreenRenderTarget",
            Self::Value => "TextureValue",
        }
    }

    fn target(self) -> bool {
        matches!(self, Self::Color | Self::Depth | Self::Offscreen)
    }
}

enum Extra {
    None,
    Offscreen {
        color: Option<u32>,
        depth: Option<f32>,
        antialias: bool,
        rows: Vec<(String, String)>,
    },
    Animated {
        offset: f32,
        speed: f32,
        seek: String,
    },
    Value {
        texture: String,
        elements: u32,
    },
}

pub struct Resource<'a> {
    pub name: String,
    pub semantic: Semantic,
    handle: Handle<'a>,
    ty: u32,
    requested: [i32; 3],
    raw: [i32; 3],
    mips: i32,
    format: D3DFORMAT,
    file: String,
    function: String,
    target: String,
    extra: Extra,
    pub texture: Option<IDirect3DBaseTexture9>,
    pub depth: Option<IDirect3DSurface9>,
}

pub fn describe(surface: &IDirect3DSurface9) -> Option<D3DSURFACE_DESC> {
    let mut desc = D3DSURFACE_DESC::default();
    unsafe {
        surface.GetDesc(&mut desc).ok()?;
    }
    Some(desc)
}

fn size(device: &IDirect3DDevice9) -> [i32; 2] {
    unsafe { device.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO) }
        .ok()
        .and_then(|s| describe(&s))
        .filter(|d| d.Width > 0 && d.Height > 0)
        .map_or([64, 64], |d| [d.Width as i32, d.Height as i32])
}

fn file(path: &str, name: &str) -> Result<String, String> {
    resolve_resource(path).ok_or_else(|| format!("failed to open file: {path} (parameter: {name})"))
}

fn offscreen(p: &Parameter<'_>, log: &mut Log) -> Result<Extra, String> {
    let name = &p.name;
    annotation(p, "Description", false, log);
    let mut rows = vec![];
    if let Some(default) = annotation(p, "DefaultEffect", false, log) {
        let trim = [' ', '\t', '\x0b', '\r', '\n'];
        for token in default
            .split(';')
            .filter(|s| !s.trim_matches(trim).is_empty())
        {
            let Some((key, value)) = token
                .split_once('=')
                .map(|(k, v)| (k.trim_matches(trim), v.trim_matches(trim)))
                .filter(|(k, _)| !k.is_empty())
            else {
                return Err(format!(
                    "'DefaultEffect' syntax error: {token}  (parameter: {name})"
                ));
            };
            let effect = match value.to_ascii_lowercase().as_str() {
                "" | "none" => "none".into(),
                "hide" => "hide".into(),
                "main_default" => "main_default".into(),
                _ => file(value, name)?,
            };
            rows.push((key.to_string(), effect));
        }
    }
    log.parse
        .push(format!("Info: new OffScreen RenderTarget: {name}"));
    let invalid = |field: &str| format!("annotation '{field}' is invalid. (parameter: {name})");
    let color = p
        .annotation("ClearColor")
        .map(|a| {
            a.handle
                .vector()
                .map(argb)
                .ok_or_else(|| invalid("ClearColor"))
        })
        .transpose()?;
    let depth = p
        .annotation("ClearDepth")
        .map(|a| a.handle.float().ok_or_else(|| invalid("ClearDepth")))
        .transpose()?;
    let antialias = p
        .annotation("AntiAlias")
        .map(|a| a.handle.boolean().ok_or_else(|| invalid("ClearColor")))
        .transpose()?
        .unwrap_or(false);
    Ok(Extra::Offscreen {
        color,
        depth,
        antialias,
        rows,
    })
}

impl<'a> Resource<'a> {
    fn kind(&self) -> Kind {
        match self.ty {
            8 => Kind::Volume,
            9 => Kind::Cube,
            _ => Kind::Image,
        }
    }

    pub fn parse(
        rt: &Runtime<'_>,
        fx: &Effect,
        p: &Parameter<'a>,
        semantic: Semantic,
        log: &mut Log,
    ) -> Result<Option<Self>, String> {
        let mut res = Self {
            name: p.name.clone(),
            semantic,
            handle: p.handle,
            ty: p.ty,
            requested: [0; 3],
            raw: [-1; 3],
            mips: -1,
            format: D3DFMT_UNKNOWN,
            file: String::new(),
            function: String::new(),
            target: String::new(),
            extra: Extra::None,
            texture: None,
            depth: None,
        };
        let name = &p.name;
        let shared = p.flags & 1 != 0;
        let failed = |field: &str| format!("failed to get '{field}' (parameter: '{name}')");
        if semantic == Semantic::Animated {
            let Some(path) = annotation(p, "ResourceName", !shared, log) else {
                return Ok(None);
            };
            res.file = file(&path, name)?;
            let ext = path.to_ascii_lowercase();
            if !ext.ends_with(".gif") && !ext.ends_with(".png") {
                return Err(format!(
                    "unsupported file type: {path} (parameter: '{name}')"
                ));
            }
            log.parse
                .push(format!("Loading texture file: {}", res.file));
            if let Err(msg) = animation::open(rt.device, &res.file, ext.ends_with(".gif")) {
                log.parse.push(msg);
                log.failed = true;
                return Ok(None);
            }
            let offset = p
                .annotation("Offset")
                .map(|a| a.handle.float().ok_or_else(|| failed("Offset")))
                .transpose()?
                .unwrap_or(0.);
            let speed = p
                .annotation("Speed")
                .map(|a| a.handle.float().ok_or_else(|| failed("Speed")))
                .transpose()?
                .unwrap_or(1.);
            let seek = annotation(p, "SeekVariable", false, log);
            if let Some(s) = &seek {
                let Some(param) = fx.named(s) else {
                    return Err(format!("unknown parameter name: {s} (parameter: '{name}')"));
                };
                if !(1..=3).contains(&param.ty) {
                    return Err(format!(
                        "type of SeekVariable must be 'float': {s} (parameter: '{name}')"
                    ));
                }
            }
            res.extra = Extra::Animated {
                offset,
                speed,
                seek: seek.unwrap_or_default(),
            };
            return Ok(Some(res));
        }
        if semantic == Semantic::Value {
            let Some(texture) = annotation(p, "TextureName", !shared, log) else {
                return Ok(None);
            };
            let Some(tex) = fx.named(&texture) else {
                return Err(format!(
                    "unknown texture name: {texture} (parameter: '{name}')"
                ));
            };
            if !matches!(tex.ty, 5 | 7) {
                return Err(format!(
                    "invalid texture type: {texture} (parameter: '{name}')"
                ));
            }
            res.extra = Extra::Value {
                texture,
                elements: p.elements,
            };
            return Ok(Some(res));
        }
        if let Some(value) = annotation(p, "ResourceType", false, log) {
            let ty = match value.to_ascii_lowercase().as_str() {
                "2d" => 7,
                "3d" => 8,
                "cube" => 9,
                _ => {
                    return Err(format!(
                    "value of annotation 'ResourceType' is invalid: {value}  (parameter: {name})"
                ))
                }
            };
            if p.ty != 5 && p.ty != ty {
                return Err(format!("annotation 'ResourceType' conflicts with type of parameter.  (parameter: {name})"));
            }
            res.ty = ty;
        }
        if matches!(
            (semantic, res.kind()),
            (Semantic::Color, Kind::Volume)
                | (
                    Semantic::Depth | Semantic::Offscreen,
                    Kind::Volume | Kind::Cube
                )
        ) {
            return Err(format!("invalid texture type.  (parameter: {name})"));
        }
        res.dimensions(p, size(rt.device))?;
        res.mips = match p.annotation("Miplevels").or_else(|| p.annotation("Levels")) {
            Some(a) => a.handle.int().ok_or_else(|| failed("Miplevels"))?.max(-1),
            None if semantic.target() => 1,
            None => -1,
        };
        res.format = match annotation(p, "Format", false, log) {
            Some(text) => formats::parse(&text).map_err(|value| {
                format!("unknown texture format: {value}  (parameter: '{name}')")
            })?,
            None if semantic == Semantic::Depth => unsafe { rt.device.GetDepthStencilSurface() }
                .ok()
                .and_then(|d| describe(&d))
                .map_or(D3DFMT_D24S8, |d| d.Format),
            None => D3DFMT_A8R8G8B8,
        };
        if semantic == Semantic::Offscreen {
            res.extra = offscreen(p, log)?;
        }
        if let Some(path) = annotation(p, "ResourceName", false, log) {
            res.file = file(&path, name)?;
        }
        res.function = annotation(p, "Function", false, log).unwrap_or_default();
        res.target = annotation(p, "Target", false, log).unwrap_or_else(|| "tx_1_0".into());
        if semantic == Semantic::Texture && res.file.is_empty() && res.function.is_empty() {
            if !shared {
                log.parse
                    .push(format!("Warning: texture '{name}' is not available."));
            }
            return Ok(None);
        }
        Ok(Some(res))
    }

    fn dimensions(&mut self, p: &Parameter<'_>, screen: [i32; 2]) -> Result<(), String> {
        let name = &p.name;
        let failed = |field: &str| format!("failed to get '{field}' (parameter: '{name}')");
        let ratio = p.annotation("ViewportRatio");
        let dim = p.annotation("Dimensions");
        let axes = ["Width", "Height", "Depth"];
        let values = axes.map(|field| p.annotation(field));
        let explicit = values.iter().any(Option::is_some);
        if [ratio.is_some(), dim.is_some(), explicit]
            .into_iter()
            .filter(|v| *v)
            .count()
            > 1
        {
            return Err(format!("annotations 'ViewportRatio', 'Dimensions' and ('Width','Height','Depth') are mutually exclusive.  (parameter: '{name}')"));
        }
        if let Some(dim) = dim {
            if !(1..=3).contains(&dim.columns) {
                return Err(failed("Dimensions"));
            }
            self.raw = dim
                .handle
                .dimensions()
                .ok_or_else(|| failed("Dimensions"))?
                .map(|v| v.max(-1));
        } else {
            for (i, value) in values.into_iter().enumerate() {
                if let Some(v) = value {
                    self.raw[i] = v.handle.int().ok_or_else(|| failed(axes[i]))?.max(-1);
                }
            }
        }
        let mut scale = ratio
            .map(|a| a.handle.vector().ok_or_else(|| failed("ViewportRatio")))
            .transpose()?;
        if self.semantic.target() && self.raw[0] == -1 && scale.is_none() {
            if self.ty == 9 {
                self.raw[0] = 256;
            } else if self.raw[1] == -1 {
                scale = Some([1.; 4]);
            }
        }
        for i in 0..2 {
            let value = if let Some(scale) = scale {
                let pixels = (screen[i] as f32 * scale[i]) as i32;
                if dim.is_none() && !explicit {
                    self.raw[i] = if scale[i] < 0. { -1 } else { pixels };
                }
                pixels
            } else {
                self.raw[i]
            };
            self.requested[i] = if value <= 0 { screen[i] } else { value };
        }
        self.requested[2] = if scale.is_some() {
            1
        } else {
            self.raw[2].max(1)
        };
        Ok(())
    }

    pub fn dump(&self, out: &mut Report) {
        out.line(format!(
            "resource {} semantic={} texture={}",
            out.q(&self.name),
            self.semantic.name(),
            self.ty
        ));
        let [w, h, d] = self.requested;
        let [rw, rh, _] = self.raw;
        let mips = if self.mips < 0 { 1 } else { self.mips };
        out.line(format!("  request {w}x{h}x{d} mips={mips} rawsize={rw}x{rh} rawmips={} format={} defaultpool={}",self.mips,formats::name(self.format),u8::from(self.semantic.target())));
        if let Extra::Offscreen {
            color,
            depth,
            antialias,
            rows,
        } = &self.extra
        {
            let color = color.map_or_else(|| "-".into(), |v| format!("0x{v:08x}"));
            let depth = depth.map_or_else(|| "-".into(), |v| float(v, 9));
            out.line(format!(
                "  clear color={color} depth={depth} antialias={}",
                u8::from(*antialias)
            ));
            for (k, v) in rows {
                out.line(format!("  defaulteffect_row {} {}", out.q(k), out.q(v)));
            }
        }
        if !self.file.is_empty() {
            out.line(format!("  resourcename {}", out.q(&self.file)));
        }
        if !self.function.is_empty() {
            out.line(format!(
                "  function {} target {}",
                out.q(&self.function),
                out.q(&self.target)
            ));
        }
        match &self.extra {
            Extra::Animated {
                offset,
                speed,
                seek,
            } => out.line(format!(
                "  animated offset={} speed={} seekvariable={}",
                float(*offset, 9),
                float(*speed, 9),
                out.q(seek)
            )),
            Extra::Value { texture, elements } => out.line(format!(
                "  texturevalue texture={} elements={elements}",
                out.q(texture)
            )),
            _ => (),
        }
        if let Some(texture) = &self.texture {
            let kind = unsafe { texture.GetType() };
            if let Some(desc) = level_desc(texture) {
                let label = if kind == D3DRTYPE_CUBETEXTURE {
                    "cube"
                } else {
                    "texture"
                };
                out.line(format!(
                    "  created {label} {}x{} levels={} format={} pool={} usage=0x{:x}",
                    desc.Width,
                    desc.Height,
                    unsafe { texture.GetLevelCount() },
                    formats::name(desc.Format),
                    desc.Pool.0,
                    desc.Usage
                ));
            } else {
                out.line(format!("  created type={}", kind.0));
            }
        }
        if let Some(desc) = self.depth.as_ref().and_then(describe) {
            let label = if self.semantic == Semantic::Depth {
                "created depthsurface"
            } else {
                "offscreendepth"
            };
            out.line(format!(
                "  {label} {}x{} format={}",
                desc.Width,
                desc.Height,
                formats::name(desc.Format)
            ));
        }
        if self.texture.is_none() && self.depth.is_none() {
            out.line("  created none");
        }
        if self.semantic == Semantic::Offscreen && self.depth.is_none() {
            out.line("  offscreendepth none");
        }
    }
}

fn level_desc(texture: &IDirect3DBaseTexture9) -> Option<D3DSURFACE_DESC> {
    let mut desc = D3DSURFACE_DESC::default();
    unsafe {
        match texture.GetType() {
            D3DRTYPE_CUBETEXTURE => texture
                .cast::<IDirect3DCubeTexture9>()
                .ok()?
                .GetLevelDesc(0, &mut desc)
                .ok()?,
            D3DRTYPE_TEXTURE => texture
                .cast::<IDirect3DTexture9>()
                .ok()?
                .GetLevelDesc(0, &mut desc)
                .ok()?,
            _ => return None,
        }
    }
    Some(desc)
}
