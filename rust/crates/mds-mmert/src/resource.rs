//! The wgpu objects of an effect's resources: what `SasEnsureResourceTexture`
//! (`sas_interpreter.cpp`) creates, with the sizes, mip counts, and D3D formats that `mds-mme`
//! resolved, and the texels of texture files.
//!
//! Formats map to the nearest wgpu format ([`wgpu_format`]); the D3D format is kept beside the
//! texture. PNG, JPEG, BMP (24 and 32 bit), uncompressed TGA and Radiance HDR files fill each
//! requested mip level. DDS files supply level 0 (uncompressed, float, or DXT1 to DXT5 on BC
//! adapters). Decoded luminance images replicate luminance across RGB. A8 files sample as red.
//! HDR files use RGBA16Float on devices that cannot filter RGBA32Float.

use image::EncodableLayout;
use mds_mme::sas::{
    fmt, Resource, TexKind, Texture, SEM_OFFSCREEN, SEM_RENDER_COLOR, SEM_RENDER_DEPTH, SEM_TEXTURE,
};

use crate::gpu::Gpu;
use crate::target::SamplePasses;
use crate::Target;

const fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

/// The wgpu format a D3D format is stored in, or `None` when there is none.
pub fn wgpu_format(d3d: u32, features: wgpu::Features) -> Option<wgpu::TextureFormat> {
    use wgpu::TextureFormat as T;
    let bc = features.contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
    let norm16 = features.contains(wgpu::Features::TEXTURE_FORMAT_16BIT_NORM);
    Some(match d3d {
        fmt::A8R8G8B8 | fmt::X8R8G8B8 | 20 => T::Bgra8Unorm,
        32 | 33 => T::Rgba8Unorm,   // A8B8G8R8, X8B8G8R8
        31 | 35 => T::Rgb10a2Unorm, // A2B10G10R10, A2R10G10B10
        28 | fmt::L8 => T::R8Unorm, // A8, L8
        fmt::A8L8 => T::Rg8Unorm,
        34 if norm16 => T::Rg16Unorm,   // G16R16
        36 if norm16 => T::Rgba16Unorm, // A16B16G16R16
        81 if norm16 => T::R16Unorm,    // L16
        111 => T::R16Float,
        112 => T::Rg16Float,
        113 => T::Rgba16Float,
        114 => T::R32Float,
        115 => T::Rg32Float,
        fmt::A32B32G32R32F => T::Rgba32Float,
        60 => T::Rg8Snorm,               // V8U8
        63 => T::Rgba8Snorm,             // Q8W8V8U8
        64 if norm16 => T::Rg16Snorm,    // V16U16
        110 if norm16 => T::Rgba16Snorm, // Q16W16V16U16
        70 | 80 => T::Depth16Unorm,
        fmt::D24S8 | 79 => T::Depth24PlusStencil8,
        77 => T::Depth24Plus,
        71 | 82 | 83 => T::Depth32Float,
        f if bc && f == fourcc(b"DXT1") => T::Bc1RgbaUnorm,
        f if bc && (f == fourcc(b"DXT2") || f == fourcc(b"DXT3")) => T::Bc2RgbaUnorm,
        f if bc && (f == fourcc(b"DXT4") || f == fourcc(b"DXT5")) => T::Bc3RgbaUnorm,
        _ => return None,
    })
}

pub use mds_mme::sas::texture_format_name as format_name;

/// What the runtime created for one resource.
pub struct Created {
    pub kind: TexKind,
    /// The color texture (for a depth target its 1x1 placeholder).
    pub texture: Option<wgpu::Texture>,
    pub format: u32,
    /// The depth surface of a depth target, or of an offscreen target.
    pub depth: Option<wgpu::Texture>,
    pub depth_format: u32,
    samples: Option<SamplePasses>,
    multisampled: Option<Target>,
    pending: std::cell::Cell<Pending>,
}

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    Clean,
    Written,
    Multisampled,
}

impl Created {
    pub(crate) fn mark_written(&self) {
        self.pending.set(Pending::Written);
    }

    pub(crate) fn begin_turn(&self) -> Option<Target> {
        if let Some(target) = &self.multisampled {
            self.pending.set(Pending::Multisampled);
            Some(target.clone())
        } else {
            self.mark_written();
            Some(Target {
                color: self.texture.clone()?,
                depth: self.depth.clone()?,
            })
        }
    }

    pub(crate) fn resolve_turn(&self, gpu: &Gpu) {
        if self.pending.get() == Pending::Multisampled {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            self.resolve(&mut encoder);
            gpu.queue.submit([encoder.finish()]);
        }
    }

    fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
        if let (Pending::Multisampled, Some(target), Some(texture)) =
            (self.pending.get(), &self.multisampled, &self.texture)
        {
            resolve(encoder, &target.color, texture);
            self.mark_written();
        }
    }

    pub(crate) fn sampled(&self, encoder: &mut wgpu::CommandEncoder) -> Option<&wgpu::Texture> {
        self.resolve(encoder);
        if let Some(samples) = &self.samples {
            if self.pending.replace(Pending::Clean) == Pending::Written {
                samples.generate(encoder);
            }
            if let Some(texture) = &samples.converted {
                return Some(texture);
            }
        }
        self.texture.as_ref()
    }

    /// The `created`/`offscreendepth` lines of the plan, from the wgpu objects.
    pub fn plan_lines(&self, r: &Resource) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(t) = &self.texture {
            let kind = if self.kind == TexKind::Cube {
                "cube"
            } else {
                "texture"
            };
            out.push(format!(
                "created {kind} {}x{} levels={} format={}",
                t.width(),
                t.height(),
                if r.texture.as_ref().is_some_and(Texture::auto_mips) {
                    1
                } else {
                    t.mip_level_count()
                },
                format_name(self.format)
            ));
        }
        let depth = |t: &wgpu::Texture| {
            format!(
                "{}x{} format={}",
                t.width(),
                t.height(),
                format_name(self.depth_format)
            )
        };
        if r.semantic == SEM_RENDER_DEPTH {
            if let Some(d) = &self.depth {
                out.push(format!("created depthsurface {}", depth(d)));
            }
        }
        if r.semantic == SEM_OFFSCREEN {
            out.push(match &self.depth {
                Some(d) => format!("offscreendepth {}", depth(d)),
                None => "offscreendepth none".into(),
            });
        }
        out
    }
}

pub const COLOR_USAGE: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT
    .union(wgpu::TextureUsages::TEXTURE_BINDING)
    .union(wgpu::TextureUsages::COPY_SRC)
    .union(wgpu::TextureUsages::COPY_DST);

fn texture(
    gpu: &Gpu,
    label: &str,
    (w, h, layers): (u32, u32, u32),
    levels: u32,
    dim: wgpu::TextureDimension,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: layers,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: dim,
        format,
        usage,
        view_formats: &[],
    })
}

/// Creates the objects of `r` as `mds-mme` modelled them. `Ok(None)` for a resource that
/// creates no texture (animated and value textures).
pub fn create(gpu: &Gpu, r: &Resource) -> Result<Option<Created>, String> {
    let Some(t) = r.texture else {
        return Ok(None);
    };
    let fmt_of = |d3d| {
        wgpu_format(d3d, gpu.features)
            .ok_or_else(|| format!("{}: format {} has no wgpu format", r.name, format_name(d3d)))
    };
    let render = matches!(r.semantic, SEM_RENDER_COLOR | SEM_OFFSCREEN);
    let usage = if render || r.uses_texture_shader() {
        COLOR_USAGE
    } else {
        wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
    };
    let pixels = match r
        .resource_file
        .as_ref()
        .filter(|_| r.semantic == SEM_TEXTURE)
    {
        Some(file) => read_texels(file, t)?,
        None => None,
    };
    let format = match &pixels {
        Some(Texels::Rgba8(..)) if matches!(t.format, fmt::L8 | fmt::A8L8) => {
            wgpu::TextureFormat::Rgba8Unorm
        }
        Some(Texels::Hdr(_)) if !gpu.features.contains(wgpu::Features::FLOAT32_FILTERABLE) => {
            wgpu::TextureFormat::Rgba16Float
        }
        _ if render => {
            use wgpu::TextureFormat as T;
            let filter32 = gpu.features.contains(wgpu::Features::FLOAT32_FILTERABLE);
            match t.format {
                23 | 24 | 28 => T::Rgba8Unorm,
                f @ (34 | 36 | 60 | 63 | 64 | 110) => wgpu_format(f, gpu.features)
                    .filter(|&fmt| gpu.format_features(fmt).allowed_usages.contains(usage))
                    .unwrap_or(match (matches!(f, 34 | 60 | 64), filter32) {
                        (true, true) => T::Rg32Float,
                        (true, false) => T::Rg16Float,
                        (false, true) => T::Rgba32Float,
                        (false, false) => T::Rgba16Float,
                    }),
                114 if !filter32 => T::R16Float,
                115 if !filter32 => T::Rg16Float,
                116 if !filter32 => T::Rgba16Float,
                f => fmt_of(f)?,
            }
        }
        _ => fmt_of(t.format)?,
    };
    if usage.contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
        && (format.is_depth_stencil_format()
            || !gpu.format_features(format).allowed_usages.contains(usage))
    {
        return Err(format!(
            "{}: invalid color target {}",
            r.name,
            format_name(t.format)
        ));
    }
    let (size, dim) = match t.kind {
        TexKind::Plain => ((t.width, t.height, 1), wgpu::TextureDimension::D2),
        TexKind::Cube => ((t.width, t.width, 6), wgpu::TextureDimension::D2),
        TexKind::Volume => (
            (t.width, t.height, r.volume_depth()),
            wgpu::TextureDimension::D3,
        ),
    };
    if r.uses_texture_shader() {
        let limits = gpu.device.limits();
        let max = if dim == wgpu::TextureDimension::D3 {
            limits.max_texture_dimension_3d
        } else {
            limits.max_texture_dimension_2d
        };
        if size.0.max(size.1).max(size.2) > max || format.is_depth_stencil_format() {
            return Err(format!(
                "Error: failed to create texture (parameter: '{}'): Invalid call [8876086C]",
                r.name
            ));
        }
    }
    // GetLevelCount は AUTOGENMIPMAP の下位段を含めない。
    let auto = t.auto_mips();
    let levels = if auto {
        mds_mme::sas::levels(0, t.width, t.height)
    } else {
        t.levels
    };
    let tex = texture(gpu, &r.name, size, levels, dim, format, usage);
    let samples = if render && t.kind == TexKind::Plain {
        SamplePasses::new(gpu, &tex, t.format, auto)
    } else {
        None
    };
    if let Some(pixels) = pixels {
        upload_file(gpu, &tex, pixels);
    }
    let surface = r.surface.or(r.offscreen_depth);
    let depth = match surface {
        Some((w, h, f)) => Some((
            texture(
                gpu,
                &format!("{}.depth", r.name),
                (w, h, 1),
                1,
                wgpu::TextureDimension::D2,
                fmt_of(f)?,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            ),
            f,
        )),
        None => None,
    };
    Ok(Some(Created {
        samples,
        multisampled: if r.semantic == SEM_OFFSCREEN && r.anti_alias {
            Target::multisampled(gpu, &tex)
        } else {
            None
        },
        pending: std::cell::Cell::new(Pending::Written),
        kind: t.kind,
        texture: Some(tex),
        format: t.format,
        depth_format: depth.as_ref().map_or(0, |d| d.1),
        depth: depth.map(|d| d.0),
    }))
}

pub(crate) fn resolve(
    encoder: &mut wgpu::CommandEncoder,
    src: &wgpu::Texture,
    dst: &wgpu::Texture,
) {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("MME resolve"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &crate::exec::single_view(src, 0),
            depth_slice: None,
            resolve_target: Some(&crate::exec::single_view(dst, 0)),
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
}

/// レベル 0 の先頭から count 画素分を読み取り、行末のパディングを除く。
pub(crate) fn read_pixels(
    gpu: &Gpu,
    texture: &wgpu::Texture,
    count: usize,
) -> Result<Vec<u8>, String> {
    let fmt = texture.format();
    if texture.dimension() != wgpu::TextureDimension::D2
        || texture.depth_or_array_layers() != 1
        || fmt.is_compressed()
        || fmt.is_depth_stencil_format()
    {
        return Err(format!("not a 2D color texture: {fmt:?}"));
    }
    let bytes = fmt
        .block_copy_size(None)
        .ok_or_else(|| format!("texture format: {fmt:?}"))?;
    let count = count.min(texture.width() as usize * texture.height() as usize);
    if count == 0 {
        return Ok(Vec::new());
    }
    let w = texture.width().min(count as u32);
    let h = (count as u32).div_ceil(w);
    let row = w * bytes;
    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(padded) * u64::from(h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    let resolved;
    let texture = if texture.sample_count() > 1 {
        resolved = self::texture(
            gpu,
            "resolved",
            (texture.width(), texture.height(), 1),
            1,
            wgpu::TextureDimension::D2,
            fmt,
            COLOR_USAGE,
        );
        resolve(&mut enc, texture, &resolved);
        &resolved
    } else {
        texture
    };
    enc.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([enc.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    gpu.wait()?;
    rx.recv()
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let mapped = buf
        .slice(..)
        .get_mapped_range()
        .map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(count * bytes as usize);
    for pixels in mapped.chunks_exact(padded as usize) {
        out.extend_from_slice(&pixels[..row as usize]);
    }
    out.truncate(count * bytes as usize);
    Ok(out)
}

/// ConsumeTextureValue。読み出せない形式、配列の余りはゼロのままにする。
pub(crate) fn texture_values(gpu: &Gpu, texture: &wgpu::Texture, d3d: u32, values: &mut [f32]) {
    let size = match (d3d, texture.format()) {
        (20..=22, wgpu::TextureFormat::Bgra8Unorm)
        | (32, wgpu::TextureFormat::Rgba8Unorm)
        | (31 | 35, wgpu::TextureFormat::Rgb10a2Unorm) => 4,
        (28, wgpu::TextureFormat::R8Unorm) => 1,
        (28, wgpu::TextureFormat::Rgba8Unorm) => 4,
        (113 | 116, wgpu::TextureFormat::Rgba16Float) => 8,
        (116, wgpu::TextureFormat::Rgba32Float) => 16,
        _ => return,
    };
    let Ok(data) = read_pixels(gpu, texture, values.len() / 4) else {
        return;
    };
    for (src, dst) in data.chunks_exact(size).zip(values.chunks_exact_mut(4)) {
        let pixel = match size {
            1 => [0.0, 0.0, 0.0, f32::from(src[0]) / 255.0],
            4 if d3d == 28 => [0.0, 0.0, 0.0, f32::from(src[3]) / 255.0],
            4 if matches!(d3d, 31 | 35) => rgb10a2(u32::from_le_bytes(src.try_into().unwrap())),
            4 => {
                let mut rgba: [u8; 4] = src.try_into().unwrap();
                if d3d != 32 {
                    rgba.swap(0, 2);
                    if d3d != fmt::A8R8G8B8 {
                        rgba[3] = 0;
                    }
                }
                rgba.map(|x| f32::from(x) / 255.0)
            }
            8 => std::array::from_fn(|i| {
                half::f16::from_le_bytes(src[2 * i..][..2].try_into().unwrap()).to_f32()
            }),
            _ => std::array::from_fn(|i| f32::from_le_bytes(src[4 * i..][..4].try_into().unwrap())),
        };
        dst.copy_from_slice(&pixel);
    }
}

// wgpu の Rgb10a2Unorm は常に赤が下位。A2R10G10B10 の DDS だけ転送前に入れ替える。
fn rgb10a2(pixel: u32) -> [f32; 4] {
    let component = |shift: u32| ((pixel >> shift) & 1023) as f32 / 1023.0;
    [
        component(0),
        component(10),
        component(20),
        (pixel >> 30) as f32 / 3.0,
    ]
}

enum Texels {
    Rgba8(u32, u32, Vec<u8>),
    Hdr(image::Rgba32FImage),
    Raw(u32, u32, Vec<u8>),
}

fn read_texels(file: &std::path::Path, texture: Texture) -> Result<Option<Texels>, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    if bytes.starts_with(b"#?") {
        return decode_hdr(&bytes)
            .map(|image| Some(Texels::Hdr(image)))
            .map_err(|e| format!("{}: {e}", file.display()));
    }
    if !bytes.starts_with(b"\xff\xd8") {
        return Ok(decode(&bytes, texture.format));
    }
    let rgba = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg)
        .map_err(|e| format!("{}: {e}", file.display()))?
        .into_rgba8();
    if rgba.width() == 0 || rgba.height() == 0 {
        return Err(format!("{}: empty texture", file.display()));
    }
    let size = (texture.width, texture.height);
    let pixels = if rgba.dimensions() == size {
        rgba.into_raw()
    } else {
        stretch_rgba(rgba.as_raw(), rgba.dimensions(), size, |v| v.round() as u8)
    };
    Ok(Some(Texels::Rgba8(size.0, size.1, pixels)))
}

fn decode_hdr(bytes: &[u8]) -> Result<image::Rgba32FImage, String> {
    let meta = mds_mme::Radiance::parse(bytes).ok_or("invalid Radiance header")?;
    let bytes = meta.scanlines;
    image::Limits::default()
        .reserve_buffer(meta.width, meta.height, image::ColorType::Rgba32F)
        .map_err(|e| e.to_string())?;
    let mut image = image::Rgba32FImage::new(meta.width, meta.height);
    // D3DX9 reconstructs the middle of each mantissa bin, including when E=0.
    let inv_exposure = f64::from(meta.exposure.recip());
    let scales: [f64; 256] = std::array::from_fn(|e| 2.0_f64.powi(e as i32 - 136) * inv_exposure);
    let mut pos = 0;
    let mut previous = None;
    let width = meta.width as usize;
    let marker = [2, 2, (width >> 8) as u8, width as u8];
    for row in image.rows_mut() {
        let planar = (8..32768).contains(&width) && bytes[pos..].starts_with(&marker);
        let mut channels = oxideav_hdr::rle::decode_scanline(bytes, &mut pos, width, &mut previous)
            .map_err(|e| e.to_string())?;
        // D3DX9 consumes the first RGBE tuple while probing for planar RLE.
        // On the flat and old-RLE paths it starts writing at the next tuple.
        // Use zero RGBE for the unwritten last pixel of each scanline.
        if !planar {
            for lane in &mut channels {
                lane.copy_within(1.., 0);
                lane[width - 1] = 0;
            }
        }
        let [r, g, b, e] = channels;
        for (x, pixel) in row.enumerate() {
            let x = if meta.flip_x { width - 1 - x } else { x };
            let scale = scales[usize::from(e[x])];
            let [r, g, b] = [r[x], g[x], b[x]].map(|v| ((f64::from(v) + 0.5) * scale) as f32);
            *pixel = image::Rgba([r, g, b, 1.0]);
        }
    }
    if meta.flip_y {
        image::imageops::flip_vertical_in_place(&mut image);
    }
    Ok(image)
}

fn u16le(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from(u16::from_le_bytes(
        b.get(i..i + 2)?.try_into().ok()?,
    )))
}

fn u32le(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn decode_png(b: &[u8]) -> Option<Texels> {
    let (w, h, rgba) = decode_png_rgba(b, false)?;
    Some(Texels::Rgba8(w, h, rgba))
}

/// A PNG as width, height, and RGBA8; `ignore_crc` skips the chunk checksums.
pub(crate) fn decode_png_rgba(b: &[u8], ignore_crc: bool) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(b));
    dec.ignore_checksums(ignore_crc);
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => px
            .chunks(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some((info.width, info.height, rgba))
}

/// Bottom-up rows of `bpp`-byte BGR(A) pixels to top-down RGBA.
fn bgr_rows(px: &[u8], w: u32, h: u32, bpp: usize, row: usize, bottom_up: bool) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize {
        let src = if bottom_up { h as usize - 1 - y } else { y };
        let line = px.get(src * row..src * row + w as usize * bpp)?;
        for c in line.chunks(bpp) {
            out.extend([c[2], c[1], c[0], if bpp == 4 { c[3] } else { 255 }]);
        }
    }
    Some(out)
}

fn decode(b: &[u8], d3d: u32) -> Option<Texels> {
    if b.starts_with(b"\x89PNG") {
        return decode_png(b);
    }
    if b.starts_with(b"BM") {
        let (off, w) = (u32le(b, 10)? as usize, u32le(b, 18)?);
        let h_raw = u32le(b, 22)? as i32;
        let bpp = usize::from(u16::try_from(u16le(b, 28)?).ok()? / 8);
        if bpp != 3 && bpp != 4 {
            return None;
        }
        let h = h_raw.unsigned_abs();
        let row = (w as usize * bpp).next_multiple_of(4);
        return bgr_rows(b.get(off..)?, w, h, bpp, row, h_raw > 0).map(|p| Texels::Rgba8(w, h, p));
    }
    if b.starts_with(b"DDS ") {
        let (h, w) = (u32le(b, 12)?, u32le(b, 16)?);
        let data = b.get(128..)?;
        let flags = u32le(b, 80)?;
        if flags & 4 == 0 {
            let bits = u32le(b, 88)?;
            if bits != 32 {
                return None;
            }
            // A8R8G8B8 in memory is B, G, R, A: the Bgra8Unorm layout.
            let n = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
            let mut bytes = data.get(..n)?.to_vec();
            if d3d == 35 {
                for pixel in bytes.chunks_exact_mut(4) {
                    let p = u32::from_le_bytes(pixel.try_into().unwrap());
                    let swapped = (p & 0xc00ffc00) | ((p & 1023) << 20) | ((p >> 20) & 1023);
                    pixel.copy_from_slice(&swapped.to_le_bytes());
                }
            }
            return Some(Texels::Raw(w, h, bytes));
        }
        let block = |bytes: u32| ((w.div_ceil(4)) * (h.div_ceil(4)) * bytes) as usize;
        let n = match d3d {
            f if f == fourcc(b"DXT1") => block(8),
            f if f == fourcc(b"DXT2")
                || f == fourcc(b"DXT3")
                || f == fourcc(b"DXT4")
                || f == fourcc(b"DXT5") =>
            {
                block(16)
            }
            113 => (w * h * 8) as usize,
            116 => (w * h * 16) as usize,
            111 => (w * h * 2) as usize,
            114 | 112 => (w * h * 4) as usize,
            115 => (w * h * 8) as usize,
            _ => return None,
        };
        return Some(Texels::Raw(w, h, data.get(..n)?.to_vec()));
    }
    // TGA: uncompressed true color (2) or gray (3), origin bit 5 of the descriptor.
    let (kind, depth, desc) = (*b.get(2)?, *b.get(16)?, *b.get(17)?);
    let (w, h) = (u16le(b, 12)?, u16le(b, 14)?);
    let px = b.get(18 + usize::from(*b.first()?)..)?;
    let bottom_up = desc & 0x20 == 0;
    match (kind, depth) {
        (2, 24 | 32) => {
            let bpp = usize::from(depth / 8);
            bgr_rows(px, w, h, bpp, w as usize * bpp, bottom_up).map(|p| Texels::Rgba8(w, h, p))
        }
        (3, 8) => {
            let rgb: Vec<u8> = px
                .get(..(w * h) as usize)?
                .iter()
                .flat_map(|&g| [g, g, g])
                .collect();
            bgr_rows(&rgb, w, h, 3, w as usize * 3, bottom_up).map(|p| Texels::Rgba8(w, h, p))
        }
        _ => None,
    }
}

/// Nearest-texel resample of RGBA8 to `w` x `h` (D3DX filters; the file sizes the corpus uses
/// are mostly powers of two already).
fn resample(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let sy = (u64::from(y) * u64::from(sh) / u64::from(h)) as usize;
        for x in 0..w {
            let sx = (u64::from(x) * u64::from(sw) / u64::from(w)) as usize;
            let i = (sy * sw as usize + sx) * 4;
            out.extend_from_slice(&src[i..i + 4]);
        }
    }
    out
}

/// RGBA8 to the texel bytes of `format` (BGRA swaps, one- and two-channel formats keep the
/// luminance and alpha D3D would).
fn pack(rgba: &[u8], format: wgpu::TextureFormat) -> Option<Vec<u8>> {
    use wgpu::TextureFormat as T;
    Some(match format {
        T::Rgba8Unorm => rgba.to_vec(),
        T::Bgra8Unorm => rgba
            .chunks(4)
            .flat_map(|c| [c[2], c[1], c[0], c[3]])
            .collect(),
        T::R8Unorm => rgba.chunks(4).map(|c| c[0]).collect(),
        T::Rg8Unorm => rgba.chunks(4).flat_map(|c| [c[0], c[3]]).collect(),
        _ => return None,
    })
}

pub(crate) fn write_level(
    gpu: &Gpu,
    tex: &wgpu::Texture,
    level: u32,
    extent: wgpu::Extent3d,
    data: &[u8],
) {
    let (w, h) = (extent.width, extent.height);
    let format = tex.format();
    let (bw, bh) = format.block_dimensions();
    let block_bytes = format.block_copy_size(None).unwrap_or(4);
    let per_layer = (w.div_ceil(bw) * h.div_ceil(bh) * block_bytes) as usize;
    if data.len() < per_layer {
        return;
    }
    for layer in 0..extent.depth_or_array_layers {
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: level,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &data[..per_layer],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w.div_ceil(bw) * block_bytes),
                rows_per_image: Some(h.div_ceil(bh)),
            },
            wgpu::Extent3d {
                width: w.div_ceil(bw) * bw,
                height: h.div_ceil(bh) * bh,
                depth_or_array_layers: 1,
            },
        );
    }
}

fn upload_file(gpu: &Gpu, tex: &wgpu::Texture, pixels: Texels) {
    let (w, h) = (tex.width(), tex.height());
    let write_plane = |mip: u32, pixels: &[u8]| {
        let extent = tex.size().mip_level_size(mip, tex.dimension());
        write_level(gpu, tex, mip, extent, pixels);
    };
    match pixels {
        Texels::Rgba8(sw, sh, px) => {
            let mut level = if (sw, sh) == (w, h) {
                px
            } else {
                resample(&px, sw, sh, w, h)
            };
            let (mut lw, mut lh) = (w, h);
            for l in 0..tex.mip_level_count() {
                let Some(packed) = pack(&level, tex.format()) else {
                    return;
                };
                write_plane(l, &packed);
                let (nw, nh) = ((lw / 2).max(1), (lh / 2).max(1));
                level = box_down(&level, lw, lh, nw, nh);
                (lw, lh) = (nw, nh);
            }
        }
        Texels::Hdr(level) => {
            let mut level = if level.dimensions() == (w, h) {
                level
            } else {
                let pixels = stretch_rgba(level.as_raw(), level.dimensions(), (w, h), |v| v);
                image::Rgba32FImage::from_raw(w, h, pixels).expect("one RGBA texel per pixel")
            };
            for mip in 0..tex.mip_level_count() {
                if tex.format() == wgpu::TextureFormat::Rgba16Float {
                    let packed: Vec<_> = level
                        .as_raw()
                        .iter()
                        .map(|&c| half::f16::from_f32(c).to_bits())
                        .collect();
                    write_plane(mip, packed.as_bytes());
                } else {
                    write_plane(mip, level.as_raw().as_bytes());
                }
                if mip + 1 < tex.mip_level_count() {
                    level = hdr_mip(&level);
                }
            }
        }
        Texels::Raw(sw, sh, data) if (sw, sh) == (w, h) => {
            let mut extent = tex.size();
            if tex.dimension() == wgpu::TextureDimension::D3 {
                extent.depth_or_array_layers = 1;
            }
            write_level(gpu, tex, 0, extent, &data);
        }
        _ => {}
    }
}

// D3DX9 は左上から 2×2 ずつ加算してから 4 で割る。奇数サイズの端は切り捨てる。
// 幅か高さが 1 なら同じ画素を使い、EXPOSURE=0 の無限大に重み 0 を掛けない。
fn hdr_mip(src: &image::Rgba32FImage) -> image::Rgba32FImage {
    let (w, h) = src.dimensions();
    image::Rgba32FImage::from_fn((w / 2).max(1), (h / 2).max(1), |x, y| {
        let (x, y) = (2 * x, 2 * y);
        let (right, bottom) = ((x + 1).min(w - 1), (y + 1).min(h - 1));
        let [a, b, c, d] = [(x, y), (right, y), (x, bottom), (right, bottom)].map(|p| src[p]);
        image::Rgba(std::array::from_fn(|i| (a[i] + b[i] + c[i] + d[i]) * 0.25))
    })
}

// D3DX_DEFAULT stretches a file texture with the wrap-addressed triangle filter.
// Each weight is the integral of one source texel's linear tent over the destination texel.
fn triangle_weights(source: u32, target: u32) -> Vec<Vec<(u32, f32)>> {
    let integral = |t: f64| {
        if t < 0.0 {
            0.5 * (1.0 + t).max(0.0).powi(2)
        } else {
            1.0 - 0.5 * (1.0 - t).max(0.0).powi(2)
        }
    };
    let scale = f64::from(source) / f64::from(target);
    (0..target)
        .map(|i| {
            let start = f64::from(i) * scale - 0.5;
            let end = start + scale;
            (start.floor() as i64..=end.ceil() as i64)
                .map(|j| {
                    let index = j.rem_euclid(i64::from(source)) as u32;
                    let weight = (integral(end - j as f64) - integral(start - j as f64)) / scale;
                    (index, weight as f32)
                })
                .collect()
        })
        .collect()
}

fn stretch_rgba<T: Copy + Into<f32>>(
    src: &[T],
    (sw, sh): (u32, u32),
    (w, h): (u32, u32),
    channel: impl Fn(f32) -> T,
) -> Vec<T> {
    let xs = triangle_weights(sw, w);
    let ys = triangle_weights(sh, h);
    let mut out = Vec::with_capacity(w as usize * h as usize * 4);
    for row in &ys {
        for column in &xs {
            let mut pixel = [0.0; 4];
            for &(sy, wy) in row {
                for &(sx, wx) in column {
                    let i = (sy as usize * sw as usize + sx as usize) * 4;
                    for c in 0..4 {
                        pixel[c] += wx * wy * src[i + c].into();
                    }
                }
            }
            out.extend(pixel.map(&channel));
        }
    }
    out
}

fn box_down(src: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0u32; 4];
            let mut n = 0;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (sx, sy) = ((x * 2 + dx).min(sw - 1), (y * 2 + dy).min(sh - 1));
                let i = ((sy * sw + sx) * 4) as usize;
                for c in 0..4 {
                    acc[c] += u32::from(src[i + c]);
                }
                n += 1;
            }
            out.extend(acc.map(|a| ((a + n / 2) / n) as u8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radiance_float_texels_match_d3dx9() {
        let bytes = include_bytes!("../tests/data/rgbe-centers.hdr");
        let pixels = decode_hdr(bytes).unwrap();
        // Microsoft D3DX9 9.29.952.3111 の D3DXCreateTextureFromFileExA に同じファイルを渡し、
        // A32B32G32R32F のミップ 0 を LockRect で読み取った RGBA ビット列。
        let expected = [
            [0x3d000000, 0x3dc00000, 0x3e200000, 0x3f800000],
            [0x3dc00000, 0x3e200000, 0x3e600000, 0x3f800000],
            [0x3b800000, 0x3b800000, 0x3b800000, 0x3f800000],
            [0x40008000, 0x3f810000, 0x3f020000, 0x3f800000],
            [0x00001000, 0x00001000, 0x00001000, 0x3f800000],
            [0x00006000, 0x0000a000, 0x0000e000, 0x3f800000],
            [0x7a800000, 0x7e7f0000, 0x7eff8000, 0x3f800000],
            [0x3d180000, 0x3c900000, 0x3b000000, 0x3f800000],
        ];
        assert_eq!(pixels.dimensions(), (8, 1));
        for (i, (pixel, rgba)) in pixels.pixels().zip(expected).enumerate() {
            assert_eq!(pixel.0.map(f32::to_bits), rgba, "pixel {i}");
        }
        assert!(decode_hdr(&bytes[..bytes.len() - 1]).is_err());
    }

    #[test]
    fn radiance_uses_the_file_orientation_and_cumulative_exposure() {
        // D3DX9 で同じ 2 行の向きと露出を変えて LockRect した値。
        let rows = [
            2, 2, 0, 8, 8, 30, 45, 60, 75, 90, 105, 120, 135, 136, 65, 136, 88, 136, 130, 2, 2, 0,
            8, 136, 110, 136, 55, 136, 200, 136, 129,
        ];
        let decode = |header: &str| decode_hdr(&[header.as_bytes(), &rows].concat());
        assert!(decode("#?RADIANCE\n\n-Y 2 +X 8\n").is_err());
        let flipped = decode("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n+Y 2 -X 8\n").unwrap();
        assert_eq!(flipped[(0, 0)][0], 0.86328125);
        assert_eq!(flipped[(0, 1)][0], 2.1171875);
        assert_eq!(flipped[(7, 1)][0], 0.4765625);
        let exposed =
            decode("#?RADIANCE\nEXPOSURE=2\nEXPOSURE=3\nFORMAT=32-bit_rle_rgbe\n\n-Y 2 +X 8\n")
                .unwrap();
        assert_eq!(
            exposed[(0, 0)].0,
            [0.079427086, 0.17057292, 0.23046875, 1.0]
        );
        let dim =
            decode("#?RADIANCE\nEXPOSURE=1.5E+1\nFORMAT=32-bit_rle_rgbe\n\n-Y 2 +X 8\n").unwrap();
        assert_eq!(dim[(0, 0)][0], 0.031770837);
        let xyze = decode("#?RADIANCE\nFORMAT=32-bit_rle_xyze\n\n-Y 2 +X 8\n").unwrap();
        assert_eq!(xyze[(0, 0)].0, [0.4765625, 1.0234375, 1.3828125, 1.0]);
    }

    #[test]
    fn radiance_mips_preserve_infinite_channels() {
        // D3DX9 の LockRect では 4 画素の和が f32 の範囲を超える赤と緑だけが無限大になる。
        let mut hdr = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n".to_vec();
        hdr.extend([2, 2, 0, 8, 136, 255, 136, 200, 136, 127, 136, 255]);
        let mut level = decode_hdr(&hdr).unwrap();
        for width in [4, 2, 1] {
            level = hdr_mip(&level);
            assert_eq!(level.dimensions(), (width, 1));
            assert_eq!(
                level[(0, 0)].0,
                [
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::from_bits(0x7e7f0000),
                    1.0
                ]
            );
        }
    }

    #[test]
    fn legacy_rgbe_consumes_a_probe_pixel_per_row() {
        // 先頭画素、旧形式の連長符号、次の行の境界を別々に確認する。
        let mut hdr = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 2 +X 4\n".to_vec();
        hdr.extend([10, 0, 0, 136, 20, 0, 0, 136, 30, 0, 0, 136, 40, 0, 0, 136]);
        hdr.extend([50, 0, 0, 136, 60, 0, 0, 136, 1, 1, 1, 2]);
        let image = decode_hdr(&hdr).unwrap();
        let red = image.pixels().map(|p| p[0]).collect::<Vec<_>>();
        let tail = f32::from_bits(0x1000);
        assert_eq!(red, [20.5, 30.5, 40.5, tail, 60.5, 60.5, 60.5, tail]);
        assert!(decode_hdr(&hdr[..hdr.len() - 1]).is_err());
        let mut single = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 1\n".to_vec();
        single.extend([128, 64, 32, 130]);
        assert_eq!(
            decode_hdr(&single).unwrap()[(0, 0)].0,
            [tail, tail, tail, 1.0]
        );
    }

    #[test]
    fn tga_and_bmp_decode_to_top_down_rgba() {
        // 2x1 TGA, bottom-up, BGR.
        let mut tga = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 24, 0];
        tga.extend([1, 2, 3, 4, 5, 6]);
        let Some(Texels::Rgba8(2, 1, px)) = decode(&tga, fmt::X8R8G8B8) else {
            panic!("tga")
        };
        assert_eq!(px, [3, 2, 1, 255, 6, 5, 4, 255]);
        assert_eq!(resample(&px, 2, 1, 4, 1)[4..8], [3, 2, 1, 255]);
        assert_eq!(box_down(&px, 2, 1, 1, 1), [5, 4, 3, 255]);
        assert_eq!(
            pack(&px, wgpu::TextureFormat::Bgra8Unorm).unwrap()[..4],
            [1, 2, 3, 255]
        );
        assert_eq!(format_name(fmt::A32B32G32R32F), "A32B32G32R32F");
        assert_eq!(
            wgpu_format(fmt::D24S8, wgpu::Features::empty()),
            Some(wgpu::TextureFormat::Depth24PlusStencil8)
        );
    }
}
