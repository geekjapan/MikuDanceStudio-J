//! 背景に使う DDS の先頭面のレベル 0 を RGBA8 に変換する。

use crate::picture::{byte, le16, le32, pixel_count};
use image::RgbaImage;

pub fn decode(file: &[u8]) -> Option<RgbaImage> {
    // ファイル先頭の dwSize によらず DDS_PIXELFORMAT は固定位置にある。
    if le32(file, 76)? != 32 {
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
        let (stride, masks) = layout(file, flags)?;
        let bytes = bytes.get(..count.checked_mul(stride)?)?;
        let channels = masks.map(|mask| {
            if mask == 0 {
                (0, 0)
            } else {
                let shift = mask.trailing_zeros();
                (shift, mask >> shift)
            }
        });
        let mut out = Vec::with_capacity(count * 4);
        for pixel in bytes.chunks_exact(stride) {
            let mut padded = [0; 4];
            padded[..stride].copy_from_slice(pixel);
            let v = u32::from_le_bytes(padded);
            for (i, (shift, max)) in channels.iter().copied().enumerate() {
                let c = ((v >> shift & max) * 255 + max / 2)
                    .checked_div(max)
                    .unwrap_or(if i == 3 || flags != 2 { 255 } else { 0 });
                out.push(c as u8);
            }
        }
        out
    };
    RgbaImage::from_raw(w, h, data)
}

// D3DX9 は RGB の全マスクを既知の形式と照合する。輝度形式の幅は
// マスクから決まり、RGBBitCount は使わない。未使用のマスクは無視する。
fn layout(file: &[u8], flags: u32) -> Option<(usize, [u32; 4])> {
    let bits = le32(file, 88)?;
    let r = le32(file, 92)?;
    let g = le32(file, 96)?;
    let b = le32(file, 100)?;
    let a = le32(file, 104)?;
    match flags {
        2 if bits == 8 && a == 0xff => Some((1, [0, 0, 0, a])),
        0x20000 if matches!(r, 0xff | 0xffff) => {
            Some((if r == 0xff { 1 } else { 2 }, [r, r, r, 0]))
        }
        0x20001 if matches!((r, a), (0xf, 0xf0) | (0xff, 0xff00)) => {
            Some((if r == 0xf { 1 } else { 2 }, [r, r, r, a]))
        }
        0x40 | 0x41 => {
            let alpha = if flags == 0x40 {
                0
            } else if a != 0 {
                a
            } else {
                return None;
            };
            let masks = match (bits, r, g, b, alpha) {
                (8, 0xe0, 0x1c, 3, 0)
                | (16, 0xe0, 0x1c, 3, 0xff00)
                | (16, 0xf800, 0x7e0, 0x1f, 0)
                | (16, 0x7c00, 0x3e0, 0x1f, 0 | 0x8000)
                | (16, 0xf00, 0xf0, 0xf, 0 | 0xf000)
                | (24, 0xff0000, 0xff00, 0xff, 0)
                | (32, 0xff0000, 0xff00, 0xff, 0 | 0xff000000)
                | (32, 0xff, 0xff00, 0xff0000, 0 | 0xff000000)
                | (32, 0xffff, 0xffff0000, 0, 0) => [r, g, b, alpha],
                // 10:10:10:2 のマスクは D3DX9 が赤と青を逆に解釈する。
                (32, 0x3ff, 0xffc00, 0x3ff00000, 0xc0000000)
                | (32, 0x3ff00000, 0xffc00, 0x3ff, 0xc0000000) => [b, g, r, alpha],
                _ => return None,
            };
            Some(((bits / 8) as usize, masks))
        }
        _ => None,
    }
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
