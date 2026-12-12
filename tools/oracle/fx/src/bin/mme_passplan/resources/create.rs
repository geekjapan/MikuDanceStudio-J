use super::{describe, formats, level_desc, Log, Resource, Runtime, Semantic};
use fx_oracles::texture::{self, Kind, Shader};
use std::ptr::null_mut;
use windows::core::{Interface, HRESULT};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Graphics::Direct3D9::*;

fn dx(hr: u32) -> String {
    let desc = match hr {
        0x8876086c => "Invalid call",
        0x8876086a => "Not available",
        0x8876086b => "Out of video memory",
        0x88760b6e => "Invalid data",
        0x8007000e => "Ran out of memory",
        0x80004005 => "An undetermined error occurred",
        _ => "n/a",
    };
    format!("{desc} [{hr:08X}]")
}

fn depth(
    device: &IDirect3DDevice9,
    desc: &D3DSURFACE_DESC,
    format: D3DFORMAT,
) -> Result<IDirect3DSurface9, HRESULT> {
    let mut result = None;
    unsafe {
        device
            .CreateDepthStencilSurface(
                desc.Width,
                desc.Height,
                format,
                desc.MultiSampleType,
                desc.MultiSampleQuality,
                false,
                &mut result,
                null_mut(),
            )
            .map_err(|e| e.code())?;
    }
    result.ok_or(E_FAIL)
}

impl Resource<'_> {
    fn render_target(
        &mut self,
        rt: &Runtime<'_>,
        log: &mut Log,
    ) -> Result<IDirect3DBaseTexture9, HRESULT> {
        let device = rt.device;
        let [w, h, _] = self.requested;
        let width = (w as u32).min(rt.caps.MaxTextureWidth);
        let height = (h as u32).min(rt.caps.MaxTextureHeight);
        let size = [width, height, 1];
        let mips = self.mips as u32;
        let usage = D3DUSAGE_RENDERTARGET as u32;
        let (texture, actual) = if self.semantic == Semantic::Depth {
            let probe = texture::create(
                device,
                Kind::Image,
                size,
                mips,
                usage,
                D3DFMT_A8R8G8B8,
                D3DPOOL_DEFAULT,
            )?;
            let desc = level_desc(&probe).ok_or(E_FAIL)?;
            drop(probe);
            let surface = depth(device, &desc, self.format)?;
            let actual = describe(&surface).ok_or(E_FAIL)?;
            self.depth = Some(surface);
            let placeholder = texture::create(
                device,
                Kind::Image,
                [1; 3],
                1,
                0,
                D3DFMT_A8R8G8B8,
                D3DPOOL_MANAGED,
            )?;
            (placeholder, actual)
        } else {
            if self.kind() == Kind::Cube {
                return texture::create(
                    device,
                    Kind::Cube,
                    size,
                    mips,
                    usage,
                    self.format,
                    D3DPOOL_DEFAULT,
                );
            }
            let texture = if self.mips <= 0 {
                let mut result = None;
                let levels = if self.semantic == Semantic::Color {
                    mips
                } else {
                    0
                };
                unsafe {
                    device
                        .CreateTexture(
                            width,
                            height,
                            levels,
                            usage | D3DUSAGE_AUTOGENMIPMAP as u32,
                            self.format,
                            D3DPOOL_DEFAULT,
                            &mut result,
                            null_mut(),
                        )
                        .map_err(|e| e.code())?;
                }
                result.ok_or(E_FAIL)?.into()
            } else {
                texture::create(
                    device,
                    Kind::Image,
                    size,
                    mips,
                    usage,
                    self.format,
                    D3DPOOL_DEFAULT,
                )?
            };
            let desc = level_desc(&texture).ok_or(E_FAIL)?;
            if self.semantic == Semantic::Offscreen {
                self.depth = Some(depth(device, &desc, D3DFMT_D24S8)?);
            }
            (texture, desc)
        };
        if actual.Width != w as u32 || actual.Height != h as u32 || actual.Format != self.format {
            log.parse.push(format!("Warning: texture format of '{}' was automatically adjusted: {w}x{h}({}) -> {}x{}({})",
                self.name,formats::display(self.format),actual.Width,actual.Height,formats::display(actual.Format)));
        }
        Ok(texture)
    }

    pub fn create(&mut self, rt: &Runtime<'_>, log: &mut Log) -> Result<(), String> {
        if matches!(self.semantic, Semantic::Animated | Semantic::Value) {
            return Ok(());
        }
        let failure = |name: &str, hr: HRESULT| {
            let message = if hr.0 as u32 == 0x8876086a {
                "unsupported parameter".into()
            } else {
                dx(hr.0 as u32)
            };
            format!("failed to create texture (parameter: '{name}'): {message}")
        };
        let texture = if self.semantic.target() {
            self.render_target(rt, log)
                .map_err(|hr| failure(&self.name, hr))?
        } else if !self.file.is_empty() {
            log.parse
                .push(format!("Loading texture file: {}", self.file));
            texture::from_file(
                rt.device,
                self.kind(),
                &self.file,
                self.raw.map(|n| n as u32),
                self.mips as u32,
            )
            .map_err(|hr| failure(&self.name, hr))?
        } else {
            let fill_error = |message: String| {
                format!(
                    "failed to fill texture (parameter: '{}'): {message}",
                    self.name
                )
            };
            let shader = Shader::compile(rt.path, &self.function, &self.target)
                .map_err(|e| fill_error(e.message.unwrap_or_else(|| dx(e.hr))))?;
            let size = self.raw.map(|n| u32::try_from(n).unwrap_or(64));
            let texture = texture::create(
                rt.device,
                self.kind(),
                size,
                self.mips as u32,
                0,
                self.format,
                D3DPOOL_MANAGED,
            )
            .map_err(|hr| failure(&self.name, hr))?;
            shader
                .fill(&texture)
                .map_err(|hr| fill_error(dx(hr.0 as u32)))?;
            texture
        };
        self.handle.set_texture(&texture);
        self.texture = Some(texture);
        Ok(())
    }
}

pub fn surface(texture: &IDirect3DBaseTexture9, face: i32) -> Result<IDirect3DSurface9, HRESULT> {
    unsafe {
        if face >= 0 {
            let cube = texture
                .cast::<IDirect3DCubeTexture9>()
                .map_err(|_| HRESULT(1))?;
            cube.GetCubeMapSurface(D3DCUBEMAP_FACES(face), 0)
                .map_err(|e| e.code())
        } else {
            let image = texture
                .cast::<IDirect3DTexture9>()
                .map_err(|_| HRESULT(1))?;
            image.GetSurfaceLevel(0).map_err(|e| e.code())
        }
    }
}
