/// D3DX9 が使用する Radiance ヘッダーと直後の走査線。計画とデコードで共有する。
pub struct Radiance<'a> {
    pub width: u32,
    pub height: u32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub exposure: f32,
    pub scanlines: &'a [u8],
}

impl<'a> Radiance<'a> {
    pub fn parse(mut bytes: &'a [u8]) -> Option<Self> {
        let mut line = || {
            let end = bytes.iter().position(|&b| b == b'\n')?;
            let text = &bytes[..end];
            bytes = &bytes[end + 1..];
            Some(text)
        };
        if !line()?.starts_with(b"#?RADIANCE") {
            return None;
        }
        let mut format = false;
        let mut exposure = 1.0;
        loop {
            let attr = line()?;
            if attr.is_empty() {
                break;
            }
            if let Some(value) = attr.strip_prefix(b"FORMAT=") {
                // D3DX9 は XYZE も RGBE と同じ 3 成分として読む。
                if !matches!(
                    value.trim_ascii_start(),
                    b"32-bit_rle_rgbe" | b"32-bit_rle_xyze"
                ) {
                    return None;
                }
                format = true;
            } else if let Some(value) = attr.strip_prefix(b"EXPOSURE=") {
                let value = std::str::from_utf8(value)
                    .ok()?
                    .trim_ascii()
                    .parse::<f32>()
                    .ok()?;
                if !value.is_finite() {
                    return None;
                }
                exposure *= value;
            }
        }
        if !format {
            return None;
        }
        let dimensions = std::str::from_utf8(line()?).ok()?;
        let (y, rest) = dimensions.split_at_checked(2)?;
        let (height, rest) = rest.split_at(rest.find(['+', '-'])?);
        let (x, width) = rest.split_at_checked(2)?;
        if !matches!(y, "-Y" | "+Y") || !matches!(x, "+X" | "-X") {
            return None;
        }
        let width = width.split_ascii_whitespace().next()?.parse::<u32>().ok()?;
        let height = height.trim_ascii().parse::<u32>().ok()?;
        if width == 0 || height == 0 || width.max(height).checked_next_power_of_two().is_none() {
            return None;
        }
        Some(Self {
            width,
            height,
            flip_x: x == "-X",
            flip_y: y == "+Y",
            exposure,
            scanlines: bytes,
        })
    }
}

#[cfg(feature = "pixels")]
pub fn decode_hdr(bytes: &[u8]) -> Result<image::Rgba32FImage, String> {
    let meta = Radiance::parse(bytes).ok_or("invalid Radiance header")?;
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
