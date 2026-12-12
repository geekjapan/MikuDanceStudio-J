//! 背景に使う DDS の先頭面のレベル 0 を RGBA8 に変換する。

use crate::picture::{byte, le16, le32, pixel_count};
use image::RgbaImage;

pub fn decode(file: &[u8]) -> Option<RgbaImage> {
    if le32(file, 4)? != 124 || le32(file, 76)? != 32 {
        return None;
    }
    let w = le32(file, 16)?;
    let h = le32(file, 12)?;
    let count = pixel_count(w, h)?;
    let flags = le32(file, 80)?;
    let bytes = file.get(128..)?;
    let data = if flags & 4 != 0 {
        let code = file.get(84..88)?;
        match code {
            [b'D', b'X', b'T', kind @ b'1'..=b'5'] => dxt(bytes, w, h, *kind - b'0')?,
            _ => floats(bytes, count, le32(file, 84)?)?,
        }
    } else {
        let bits = le32(file, 88)?;
        if !matches!(bits, 8 | 16 | 24 | 32) {
            return None;
        }
        let stride = (bits / 8) as usize;
        let bytes = bytes.get(..count.checked_mul(stride)?)?;
        let r = le32(file, 92)?;
        let a = if flags & 3 != 0 { le32(file, 104)? } else { 0 };
        let masks = if flags & 0x40 != 0 {
            let (g, b) = (le32(file, 96)?, le32(file, 100)?);
            // 10:10:10:2 のマスクは D3DX9 が赤と青を逆に解釈する。
            if a == 0xc0000000
                && g == 0xffc00
                && matches!((r, b), (0x3ff, 0x3ff00000) | (0x3ff00000, 0x3ff))
            {
                [b, g, r, a]
            } else {
                [r, g, b, a]
            }
        } else if flags & 0x20000 != 0 {
            [r, r, r, a]
        } else if flags & 2 != 0 && a != 0 {
            [0, 0, 0, a]
        } else {
            return None;
        };
        let mut channels = [(0, 0); 4];
        for (m, channel) in masks.into_iter().zip(&mut channels) {
            if m != 0 {
                let shift = m.trailing_zeros();
                let max = m >> shift;
                if m.leading_zeros() < 32 - bits || max.count_ones() > 16 || max & (max + 1) != 0 {
                    return None;
                }
                *channel = (shift, max);
            }
        }
        let mut out = Vec::with_capacity(count * 4);
        for pixel in bytes.chunks_exact(stride) {
            let mut padded = [0; 4];
            padded[..stride].copy_from_slice(pixel);
            let v = u32::from_le_bytes(padded);
            for (i, (shift, max)) in channels.iter().copied().enumerate() {
                let c = ((v >> shift & max) * 255 + max / 2)
                    .checked_div(max)
                    .unwrap_or(if i == 3 { 255 } else { 0 });
                out.push(c as u8);
            }
        }
        out
    };
    RgbaImage::from_raw(w, h, data)
}

fn floats(bytes: &[u8], count: usize, format: u32) -> Option<Vec<u8>> {
    let channels = match format {
        111 | 114 => 1,
        112 | 115 => 2,
        113 | 116 => 4,
        _ => return None,
    };
    let size = if format >= 114 { 4 } else { 2 };
    let stride = channels * size;
    let bytes = bytes.get(..count.checked_mul(stride)?)?;
    let mut out = Vec::with_capacity(count * 4);
    for pixel in bytes.chunks_exact(stride) {
        let mut values = [255u8; 4];
        for (channel, bytes) in values.iter_mut().zip(pixel.chunks_exact(size)) {
            let v = if size == 2 {
                half::f16::from_le_bytes(bytes.try_into().ok()?).to_f32()
            } else {
                f32::from_le_bytes(bytes.try_into().ok()?)
            };
            *channel = byte(v);
        }
        out.extend_from_slice(&values);
    }
    Some(out)
}

fn rgb565(v: u16) -> [f32; 3] {
    [
        f32::from(v >> 11) * (1.0 / 31.0),
        f32::from(v >> 5 & 63) * (1.0 / 63.0),
        f32::from(v & 31) * (1.0 / 31.0),
    ]
}

fn interpolated_alpha(a: u8, b: u8) -> [f32; 8] {
    let steps = if a > b { 7 } else { 5 };
    let (a, b) = (f32::from(a) * (1.0 / 255.0), f32::from(b) * (1.0 / 255.0));
    let mut table = [a, b, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    for i in 1..steps {
        table[i + 1] = a + (b - a) * (i as f32 / steps as f32);
    }
    table
}

// D3DX9 では DXT2～5 も端点の順で 3 色と 4 色を選ぶ。
// 色の補間とアルファ除算は浮動小数点で行い、出力時だけ丸める。
fn colors(lo: u16, hi: u16) -> [[f32; 3]; 4] {
    let (p, q) = (rgb565(lo), rgb565(hi));
    let lerp = |t: f32| std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t);
    if lo <= hi {
        [p, q, lerp(0.5), [0.0; 3]]
    } else {
        [p, q, lerp(1.0 / 3.0), lerp(2.0 / 3.0)]
    }
}

fn dxt(bytes: &[u8], w: u32, h: u32, kind: u8) -> Option<Vec<u8>> {
    let (w, h) = (w as usize, h as usize);
    let size = if kind == 1 { 8 } else { 16 };
    let columns = w.div_ceil(4);
    let n = columns.checked_mul(h.div_ceil(4))?.checked_mul(size)?;
    let blocks = bytes.get(..n)?.chunks_exact(size);
    let mut out = vec![0; w * h * 4];
    for (number, block) in blocks.enumerate() {
        let color = &block[size - 8..];
        let (lo, hi) = (le16(color, 0)?, le16(color, 2)?);
        let indices = le32(color, 4)?;
        let palette = colors(lo, hi);
        let alpha = u64::from_le_bytes(block[..8].try_into().ok()?);
        let levels = interpolated_alpha(block[0], block[1]);
        let x = number % columns * 4;
        let y = number / columns * 4;
        for row in 0..(h - y).min(4) {
            for col in 0..(w - x).min(4) {
                let i = row * 4 + col;
                let index = (indices >> (2 * i) & 3) as usize;
                let a = match kind {
                    1 if lo <= hi && index == 3 => 0.0,
                    1 => 1.0,
                    2 | 3 => ((alpha >> (4 * i)) & 15) as f32 * (1.0 / 15.0),
                    _ => levels[(alpha >> (16 + 3 * i) & 7) as usize],
                };
                let rgb = if matches!(kind, 2 | 4) {
                    if a == 0.0 {
                        [0; 3]
                    } else {
                        palette[index].map(|v| byte(v * a.recip()))
                    }
                } else {
                    palette[index].map(byte)
                };
                let start = ((y + row) * w + x + col) * 4;
                out[start..start + 3].copy_from_slice(&rgb);
                out[start + 3] = byte(a);
            }
        }
    }
    Some(out)
}
