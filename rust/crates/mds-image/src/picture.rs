use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Unsupported,
}

/// JPEG と PNG は呼び出し元のデコーダーに渡す。TGA には識別子がないので最後に調べる。
pub fn decode(file: &[u8]) -> Result<RgbaImage, Error> {
    let picture = if file.starts_with(b"BM") {
        bitmap(file, 14)
    } else if file.starts_with(b"DDS ") {
        crate::dds::decode(file)
    } else if file.starts_with(b"#?") {
        let hdr = crate::decode_hdr(file).map_err(|_| Error::Invalid)?;
        Some(DynamicImage::ImageRgba32F(hdr).into_rgba8())
    } else if file.starts_with(b"PF") || file.starts_with(b"Pf") {
        pfm(file)
    } else if matches!(le32(file, 0), Some(12 | 40 | 52 | 56 | 108 | 124))
        || le32(file, 0).is_some_and(|size| {
            (40..=file.len()).contains(&(size as usize)) && le16(file, 12) == Some(1)
        })
    {
        bitmap(file, 0)
    } else if matches!(file.get(2), Some(1..=3 | 9..=11)) {
        tga(file)
    } else {
        return Err(Error::Unsupported);
    };
    picture.ok_or(Error::Invalid)
}

pub(super) fn le16(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

pub(super) fn le32(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

pub(super) fn pixel_count(w: u32, h: u32) -> Option<usize> {
    if w == 0 || h == 0 {
        return None;
    }
    image::Limits::default()
        .reserve_buffer(w, h, image::ColorType::Rgba8)
        .ok()?;
    (w as usize).checked_mul(h as usize)
}

fn bitmap(file: &[u8], offset: usize) -> Option<RgbaImage> {
    if offset != 0 && le32(file, 2)? as usize > file.len() {
        return None;
    }
    let dib = file.get(offset..)?;
    let size = le32(dib, 0)? as usize;
    let (w, h, bits, used, entry) = match size {
        12 if le16(dib, 8)? == 1 => (
            u32::from(le16(dib, 4)?),
            i32::from(le16(dib, 6)?),
            le16(dib, 10)?,
            0,
            3,
        ),
        40.. if le16(dib, 12)? == 1 && le32(dib, 16)? == 0 => (
            le32(dib, 4)?,
            le32(dib, 8)? as i32,
            le16(dib, 14)?,
            le32(dib, 32)? as usize,
            4,
        ),
        _ => return None,
    };
    if !matches!(bits, 1 | 4 | 8 | 16 | 24 | 32) {
        return None;
    }
    let height = h.unsigned_abs();
    pixel_count(w, height)?;
    // D3DX9 は BMP の bfOffBits を使わず、DIB ヘッダーと色表の直後を読む。
    let colors = if used == 0 && bits <= 8 {
        1 << bits
    } else {
        used
    };
    let (palette, pixels) = dib
        .get(size..)?
        .split_at_checked(colors.checked_mul(entry)?)?;
    let stride = (w as usize)
        .checked_mul(bits as usize)?
        .div_ceil(32)
        .checked_mul(4)?;
    let data = pixels.get(..stride.checked_mul(height as usize)?)?;
    let opaque = bits == 32 && data.chunks_exact(4).all(|p| p[3] == 0);
    Some(RgbaImage::from_fn(w, height, |x, y| {
        let row = if h > 0 { height - 1 - y } else { y };
        let line = &data[row as usize * stride..];
        let x = x as usize;
        let rgb = |p: &[u8]| Rgba([p[2], p[1], p[0], 255]);
        match bits {
            1 | 4 | 8 => {
                let bit = x * bits as usize;
                let index = (line[bit / 8] << (bit % 8)) >> (8 - bits);
                let start = usize::from(index) * entry;
                palette
                    .get(start..start + entry)
                    .map(rgb)
                    .unwrap_or(Rgba([255; 4]))
            }
            16 => {
                let value = u16::from_le_bytes([line[2 * x], line[2 * x + 1]]);
                let c = |n: u32| ((((value >> n) & 31) * 255 + 15) / 31) as u8;
                Rgba([c(10), c(5), c(0), 255])
            }
            24 => rgb(&line[3 * x..]),
            32 => {
                let p = &line[4 * x..];
                Rgba([p[2], p[1], p[0], if opaque { 255 } else { p[3] }])
            }
            _ => unreachable!(),
        }
    }))
}

fn tga(file: &[u8]) -> Option<RgbaImage> {
    let w = u32::from(le16(file, 12)?);
    let h = u32::from(le16(file, 14)?);
    let count = pixel_count(w, h)?;
    let kind = *file.get(2)?;
    let desc = *file.get(17)?;
    if kind >= 9 {
        // D3DX9 は行末をまたぐ RLE パケットを受け付けない。
        let palette = usize::from(le16(file, 5)?) * usize::from(file[7]).div_ceil(8);
        let mut data = file.get(18 + usize::from(file[0]) + palette..)?;
        let bpp = usize::from(file[16]).div_ceil(8);
        for _ in 0..h {
            let mut left = w as usize;
            while left != 0 {
                let (tag, rest) = data.split_first()?;
                let n = usize::from(tag & 127) + 1;
                left = left.checked_sub(n)?;
                let len = if tag & 128 != 0 { bpp } else { n * bpp };
                data = rest.get(len..)?;
            }
        }
    }
    if matches!(kind, 2 | 10) && file[16] == 16 && file[1] == 0 {
        // TGA の 16 ビットカラーは上位 1 ビットがアルファになる。
        let mut data = file.get(18 + usize::from(file[0])..)?;
        let mut out = Vec::new();
        while out.len() < count * 4 {
            let (run, repeats) = if kind == 10 {
                let (tag, rest) = data.split_first()?;
                data = rest;
                (usize::from(tag & 127) + 1, tag & 128 != 0)
            } else {
                (count, false)
            };
            if out.len() / 4 + run > count {
                return None;
            }
            for i in 0..run {
                let v = le16(data, if repeats { 0 } else { i * 2 })?;
                let channel = |n: u16| ((n * 255 + 15) / 31) as u8;
                out.extend_from_slice(&[
                    channel(v >> 10 & 31),
                    channel(v >> 5 & 31),
                    channel(v & 31),
                    if v & 0x8000 == 0 { 0 } else { 255 },
                ]);
            }
            data = data.get(if repeats { 2 } else { run * 2 }..)?;
        }
        let mut image = RgbaImage::from_raw(w, h, out)?;
        if desc & 0x20 == 0 {
            image::imageops::flip_vertical_in_place(&mut image);
        }
        if desc & 0x10 != 0 {
            image::imageops::flip_horizontal_in_place(&mut image);
        }
        return Some(image);
    }
    let image = image::load_from_memory_with_format(file, ImageFormat::Tga).ok()?;
    Some(image.into_rgba8())
}

/// D3DX9 はスケールの符号でバイト順を決める。輝度の倍率には使わない。
fn pfm(file: &[u8]) -> Option<RgbaImage> {
    let mut parts = file.splitn(4, |b| *b == b'\n');
    let channels = match parts.next()? {
        b"PF" => 3,
        b"Pf" => 1,
        _ => return None,
    };
    let mut size = std::str::from_utf8(parts.next()?)
        .ok()?
        .split_ascii_whitespace();
    let w = size.next()?.parse::<u32>().ok()?;
    let h = size.next()?.parse::<u32>().ok()?;
    if size.next().is_some() {
        return None;
    }
    let count = pixel_count(w, h)?;
    let scale = std::str::from_utf8(parts.next()?)
        .ok()?
        .trim()
        .parse::<f32>()
        .ok()?;
    if !scale.is_finite() {
        return None;
    }
    let pixel_bytes = 4 * channels;
    let data = parts.next()?.get(..count.checked_mul(pixel_bytes)?)?;
    let read = if scale < 0.0 {
        f32::from_le_bytes
    } else {
        f32::from_be_bytes
    };
    let mut out = Vec::with_capacity(count * 4);
    for row in data.rchunks_exact(w as usize * pixel_bytes) {
        for pixel in row.chunks_exact(pixel_bytes) {
            let mut values = [255u8; 4];
            for (channel, bytes) in values.iter_mut().zip(pixel.chunks_exact(4)) {
                *channel = byte(read(bytes.try_into().ok()?));
            }
            if channels == 1 {
                values[1] = values[0];
                values[2] = values[0];
            }
            out.extend_from_slice(&values);
        }
    }
    RgbaImage::from_raw(w, h, out)
}

pub(super) fn byte(f: f32) -> u8 {
    (f * 255.0).round() as u8
}
