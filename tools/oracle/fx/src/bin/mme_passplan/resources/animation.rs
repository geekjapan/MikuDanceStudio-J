use fx_oracles::texture::{self, Kind};
use std::path::Path;
use std::ptr::null_mut;
use windows::core::{GUID, HSTRING};
use windows::Win32::Graphics::Direct3D9::*;
use windows::Win32::Graphics::GdiPlus as gdip;
use windows::Win32::System::Com::{StructuredStorage::CreateStreamOnHGlobal, STREAM_SEEK_SET};

fn metadata(path: &Path, is_gif: bool) -> Option<(u32, u32, u32)> {
    let mut token = 0;
    let input = gdip::GdiplusStartupInput {
        GdiplusVersion: 1,
        ..Default::default()
    };
    unsafe {
        if gdip::GdiplusStartup(&mut token, &input, null_mut()) != gdip::Ok {
            return None;
        }
        let result = if is_gif { gif(path) } else { apng(path) };
        gdip::GdiplusShutdown(token);
        result
    }
}

fn gif(path: &Path) -> Option<(u32, u32, u32)> {
    let mut image = null_mut();
    let mut result = None;
    unsafe {
        if gdip::GdipLoadImageFromFile(&HSTRING::from(path.as_os_str()), &mut image) == gdip::Ok
            && !image.is_null()
        {
            let mut dimension = GUID::default();
            let (mut width, mut height, mut frames) = (0, 0, 0);
            if gdip::GdipImageGetFrameDimensionsList(image, &mut dimension, 1) == gdip::Ok {
                gdip::GdipImageGetFrameCount(image, &dimension, &mut frames);
                gdip::GdipGetImageWidth(image, &mut width);
                gdip::GdipGetImageHeight(image, &mut height);
                result = Some((width, height, frames));
            }
            gdip::GdipDisposeImage(image);
        }
    }
    result
}

struct Frame<'a> {
    dimensions: &'a [u8],
    data: Vec<&'a [u8]>,
}

fn decode(header: &[u8], frame: Frame<'_>) -> Option<()> {
    let mut tile = header.to_vec();
    tile.get_mut(16..24)?.copy_from_slice(frame.dimensions);
    for data in frame.data {
        tile.extend_from_slice(&u32::try_from(data.len() - 4).ok()?.to_be_bytes());
        tile.extend_from_slice(b"IDAT");
        tile.extend_from_slice(data);
    }
    tile.extend_from_slice(b"\0\0\0\0INED");
    unsafe {
        let stream = CreateStreamOnHGlobal(Default::default(), true).ok()?;
        let len = u32::try_from(tile.len()).ok()?;
        if stream.Write(tile.as_ptr().cast(), len, None).is_err() {
            return None;
        }
        stream.Seek(0, STREAM_SEEK_SET, None).ok()?;
        let mut image = null_mut();
        if gdip::GdipLoadImageFromStreamICM(&stream, &mut image) != gdip::Ok || image.is_null() {
            return None;
        }
        let mut width = 0;
        gdip::GdipGetImageWidth(image, &mut width);
        gdip::GdipDisposeImage(image);
        (width > 0).then_some(())
    }
}

fn be32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes[..4].try_into().unwrap())
}

fn apng(path: &Path) -> Option<(u32, u32, u32)> {
    let bytes = std::fs::read(path).ok()?;
    let mut rest = bytes.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let mut header = bytes[..8].to_vec();
    let mut frames: Vec<Frame<'_>> = vec![];
    let (mut width, mut height, mut count) = (0, 0, 0);
    loop {
        let kind = rest.get(4..8)?;
        // The legacy AnimePng compares against 0x494E4544, including the transposed letters.
        if kind == b"INED" {
            break;
        }
        let len = be32(rest) as usize;
        let (chunk, tail) = rest.split_at_checked(len.checked_add(12)?)?;
        rest = tail;
        let body = &chunk[8..];
        match kind {
            b"acTL" if len >= 8 => count = be32(body),
            b"fcTL" if len >= 26 => frames.push(Frame {
                dimensions: &body[4..12],
                data: vec![],
            }),
            b"IDAT" | b"fdAT" => {
                if let Some(frame) = frames.last_mut() {
                    if kind == b"IDAT" {
                        frame.data.push(body);
                    } else if len >= 4 {
                        frame.data.push(&body[4..]);
                    }
                }
            }
            b"acTL" | b"fcTL" => (),
            _ => {
                if kind == b"IHDR" && len >= 8 {
                    width = be32(body);
                    height = be32(&body[4..]);
                }
                header.extend_from_slice(chunk);
            }
        }
    }
    if width == 0 || height == 0 || frames.len() != count as usize {
        return None;
    }
    if preload(width, height, count) {
        for frame in frames {
            decode(&header, frame)?;
        }
    }
    Some((width, height, count))
}

fn preload(width: u32, height: u32, frames: u32) -> bool {
    u64::from(width)
        .saturating_mul(height.into())
        .saturating_mul(frames.into())
        <= 0xa00000 / 4
}

pub fn open(device: &IDirect3DDevice9, path: &str, is_gif: bool) -> Result<(), String> {
    let native = super::super::local_path(path);
    let meta = metadata(Path::new(&native), is_gif);
    let Some((width, height, frames)) = meta else {
        return Err(format!("failed to open '{path}'"));
    };
    if frames == 0 || (is_gif && frames == 1) {
        return Err(format!(
            "failed to open '{path}': source image must be animated"
        ));
    }
    let cached = !is_gif && preload(width, height, frames);
    let (usage, pool) = if cached {
        (0, D3DPOOL_MANAGED)
    } else {
        (D3DUSAGE_DYNAMIC as u32, D3DPOOL_DEFAULT)
    };
    let mut textures = vec![];
    for _ in 0..if cached { frames } else { 1 } {
        textures.push(
            texture::create(
                device,
                Kind::Image,
                [width, height, 1],
                1,
                usage,
                D3DFMT_A8R8G8B8,
                pool,
            )
            .map_err(|_| {
                format!(
                    "failed to {} '{path}'",
                    if cached { "open" } else { "load" }
                )
            })?,
        );
    }
    Ok(())
}
