//! What `D3DXCreate{,Cube,Volume}TextureFromFileExA` creates for a texture file, from the
//! file metadata: size, mip count, and format (Format and Pool are D3DFMT_UNKNOWN and
//! MANAGED in the runtime's call, so they come from the file).
//!
//! Readers: PNG, JPEG, BMP, TGA, DDS, and Radiance HDR. The format rules are those D3DX9
//! applies when the device takes the file format, with 24-bit RGB promoted to X8R8G8B8.

use std::path::Path;

use crate::sas::{fmt, levels, TexKind, Texture};

const D3DXERR_INVALIDDATA: &str = "Invalid data [88760B6E]";

/// Size and format of the top image of a file.
struct Header {
    width: u32,
    height: u32,
    format: u32,
}

/// The texture D3DX loads from `path`. `width`, `height`, and `mips` are the raw request
/// (-1 = `D3DX_DEFAULT`). The error is the dxerr text and code the log line carries.
pub fn load(
    path: &Path,
    texture_type: i32,
    width: i32,
    height: i32,
    mips: i32,
) -> Result<Texture, String> {
    let bytes = std::fs::read(path).map_err(|_| D3DXERR_INVALIDDATA.to_string())?;
    let jpeg_or_hdr = bytes.starts_with(b"\xff\xd8") || bytes.starts_with(b"#?");
    let h = header(&bytes).ok_or(if jpeg_or_hdr {
        "n/a [88760B59]"
    } else {
        D3DXERR_INVALIDDATA
    })?;
    if texture_type == 9 && jpeg_or_hdr {
        return Err("An undetermined error occurred [80004005]".into());
    }
    // 0 and D3DX_DEFAULT take the file size rounded up to a power of two.
    let size = |req: i32, file: u32| {
        if req > 0 {
            req as u32
        } else {
            file.max(1).next_power_of_two()
        }
    };
    let kind = match texture_type {
        8 => TexKind::Volume,
        9 => TexKind::Cube,
        _ => TexKind::Plain,
    };
    let w = size(width, h.width);
    let ht = if kind == TexKind::Cube {
        w
    } else {
        size(height, h.height)
    };
    Ok(Texture {
        kind,
        width: w,
        height: ht,
        levels: levels(mips as u32, w, ht),
        format: h.format,
        pool: 1,
        usage: 0,
    })
}

fn u16le(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from(u16::from_le_bytes(
        b.get(i..i + 2)?.try_into().ok()?,
    )))
}

fn u32le(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn u32be(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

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

// ponytail: the formats below are the ones the corpus files use (checked against the
// oracle) plus their obvious neighbours; anything else is `Invalid data`, which shows up as a
// plan mismatch rather than a silent guess.
fn header(b: &[u8]) -> Option<Header> {
    let h = |width, height, format| {
        Some(Header {
            width,
            height,
            format,
        })
    };
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        let (w, ht) = (u32be(b, 16)?, u32be(b, 20)?);
        let (depth, color) = (*b.get(24)?, *b.get(25)?);
        let alpha = color == 4 || color == 6 || png_has_chunk(b, b"tRNS");
        let format = match (color, depth, alpha) {
            (_, 16, _) => return None,
            (0, _, false) => fmt::L8,
            (0 | 4, _, _) => fmt::A8L8,
            (_, _, false) => fmt::X8R8G8B8,
            _ => fmt::A8R8G8B8,
        };
        return h(w, ht, format);
    }
    if b.starts_with(b"\xff\xd8") {
        let mut i = 2;
        let mut frame = None;
        while i + 9 < b.len() {
            if b[i] != 0xff || b[i + 1] == 0xff {
                i += 1;
                continue;
            }
            let marker = b[i + 1];
            let end = i + 2 + usize::from(u16::from_be_bytes([b[i + 2], b[i + 3]]));
            if marker == 0xda {
                // image は終端が欠けても復号する。SOS 以降に EOI がある場合だけ受理する。
                let scan = b.get(end..)?;
                return scan
                    .windows(2)
                    .rev()
                    .any(|m| m == b"\xff\xd9")
                    .then_some(frame?);
            }
            if (0xc0..=0xcf).contains(&marker) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
                let ht = u32::from(u16::from_be_bytes([b[i + 5], b[i + 6]]));
                let w = u32::from(u16::from_be_bytes([b[i + 7], b[i + 8]]));
                let gray = b[i + 9] == 1;
                frame = h(w, ht, if gray { fmt::L8 } else { fmt::X8R8G8B8 });
            }
            i = end;
        }
        return None;
    }
    if b.starts_with(b"BM") {
        let w = u32le(b, 18)?;
        let ht = (u32le(b, 22)? as i32).unsigned_abs();
        let format = match u16le(b, 28)? {
            32 => fmt::A8R8G8B8,
            24 => fmt::X8R8G8B8,
            _ => return None,
        };
        return h(w, ht, format);
    }
    if b.starts_with(b"DDS ") {
        let (ht, w) = (u32le(b, 12)?, u32le(b, 16)?);
        let flags = u32le(b, 80)?;
        let format = if flags & 4 != 0 {
            u32le(b, 84)? // a FourCC or a D3DFORMAT number
        } else {
            match (u32le(b, 88)?, u32le(b, 104)?) {
                (32, 0xc0000000) if u32le(b, 96)? == 0x000ffc00 => {
                    match (u32le(b, 92)?, u32le(b, 100)?) {
                        (0x000003ff, 0x3ff00000) => 31,
                        (0x3ff00000, 0x000003ff) => 35,
                        _ => return None,
                    }
                }
                (32, 0) => fmt::X8R8G8B8,
                (32, _) => fmt::A8R8G8B8,
                _ => return None,
            }
        };
        return h(w, ht, format);
    }
    if b.starts_with(b"#?") {
        let hdr = Radiance::parse(b)?;
        return h(hdr.width, hdr.height, fmt::A32B32G32R32F);
    }
    // TGA has no signature: the image type and the pixel depth.
    let (w, ht) = (u16le(b, 12)?, u16le(b, 14)?);
    let format = match (*b.get(2)? & !8, *b.get(16)?) {
        (2, 32) => fmt::A8R8G8B8,
        (2, 24) => fmt::X8R8G8B8,
        (3, 8) => fmt::L8,
        _ => return None,
    };
    h(w, ht, format)
}

fn png_has_chunk(b: &[u8], name: &[u8; 4]) -> bool {
    let mut i = 8;
    while let (Some(len), Some(tag)) = (u32be(b, i), b.get(i + 4..i + 8)) {
        if tag == name {
            return true;
        }
        if tag == b"IDAT" {
            return false;
        }
        i += 12 + len as usize;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpeg_allows_marker_padding_but_needs_an_end_marker() {
        let mut jpeg =
            include_bytes!("../../mds-media/tests/fixtures/bgmovie/picture.jpg").to_vec();
        jpeg.splice(2..2, [0xff, 0xff]);
        let h = header(&jpeg).unwrap();
        assert_eq!((h.width, h.height, h.format), (32, 24, fmt::X8R8G8B8));
        jpeg.truncate(jpeg.len() - 2);
        assert!(header(&jpeg).is_none());
        // SOS より前のコメント内の FF D9 は画像の終端ではない。
        let sos = jpeg.windows(2).position(|m| m == b"\xff\xda").unwrap();
        jpeg.splice(sos..sos, [0xff, 0xfe, 0, 4, 0xff, 0xd9]);
        assert!(header(&jpeg).is_none());
    }

    #[test]
    fn radiance_requires_a_format_record_before_the_blank_line() {
        for attr in ["", "# FORMAT=32-bit_rle_rgbe\n", "format=32-bit_rle_rgbe\n"] {
            let hdr = format!("#?RADIANCE\n{attr}\n-Y 1 +X 8\n");
            assert!(header(hdr.as_bytes()).is_none(), "{attr:?}");
        }
        let comment = "a".repeat(5000);
        let hdr = format!("#?RADIANCE\n#{comment}\nFORMAT=32-bit_rle_rgbe\n\n+Y 2 -X 8\n");
        let h = header(hdr.as_bytes()).unwrap();
        assert_eq!((h.width, h.height, h.format), (8, 2, fmt::A32B32G32R32F));
    }

    #[test]
    fn a_jpeg_supplies_an_image_plane_but_no_cube_faces() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../mds-media/tests/fixtures/bgmovie/picture.jpg");
        for (texture_type, kind) in [(7, TexKind::Plain), (8, TexKind::Volume)] {
            let texture = load(&path, texture_type, 32, 24, 1).unwrap();
            assert_eq!(
                (texture.kind, texture.width, texture.height, texture.format),
                (kind, 32, 24, fmt::X8R8G8B8)
            );
        }
        assert_eq!(
            load(&path, 9, -1, -1, -1).unwrap_err(),
            "An undetermined error occurred [80004005]"
        );
    }
}
