//! 画像出力メニューの保存形式。旧版の frame_driver.cpp はパス全体を順番に検索する。
use image::codecs::{hdr::HdrEncoder, jpeg::JpegEncoder};

pub const EXTENSIONS: &[&str] = &["bmp", "jpg", "png", "dds", "dib", "pfm", "hdr"];

/// 描画前の透過判定と保存時に同じ形式を選ぶ。
pub fn format_from_path(path: &std::path::Path) -> Option<&'static str> {
    let name = path.to_string_lossy();
    EXTENSIONS
        .iter()
        .copied()
        .find(|ext| name.contains(&format!(".{ext}")))
}

/// 上から順の RGBA 画素を、品質 1〜100 の JPEG にする。
pub fn jpeg(width: u32, height: u32, rgba: &[u8], quality: u8) -> Result<Vec<u8>, String> {
    let rgb: Vec<u8> = rgba
        .chunks_exact(4)
        .flat_map(|p| p[..3].iter().copied())
        .collect();
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality)
        .encode(&rgb, width, height, image::ExtendedColorType::Rgb8)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// A8R8G8B8 バックバッファに相当する上から順の RGBA 画素を保存用に変換する。
pub fn encode(
    path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<Vec<u8>, String> {
    let size = width
        .checked_mul(height)
        .and_then(|v| v.checked_mul(4))
        .ok_or("picture too large")?;
    if size == 0 || rgba.len() != size as usize {
        return Err("invalid picture size".into());
    }
    let ext = format_from_path(path).ok_or("unsupported picture format")?;
    let mut out = Vec::new();
    let rows = rgba.chunks_exact(width as usize * 4);
    let bgra = |p: &[u8]| [p[2], p[1], p[0], p[3]];
    let unit = |v: u8| f32::from(v) * (1.0 / 255.0);
    match ext {
        "bmp" | "dib" => {
            // D3DXSaveSurfaceToFileW は DIB でもファイルヘッダーを付け、末尾を4バイトに揃える。
            let total = size.checked_add(56).ok_or("picture too large")?;
            out.extend_from_slice(b"BM");
            for word in [
                total, 0, 54, 40, width, height, 0x00200001, 0, 0, 2834, 2834, 0, 0,
            ] {
                out.extend(word.to_le_bytes());
            }
            for row in rows.rev() {
                out.extend(row.chunks_exact(4).flat_map(bgra));
            }
            out.extend([0, 0]);
        }
        "jpg" => return jpeg(width, height, rgba, 95),
        "png" => return Ok(crate::encode_png(width, height, rgba)),
        "dds" => {
            out.extend_from_slice(b"DDS ");
            for word in [124, 0x1007, height, width, 0, 0, 0] {
                out.extend(word.to_le_bytes());
            }
            out.resize(76, 0);
            for word in [
                32u32, 0x41, 0, 32, 0xff0000, 0xff00, 0xff, 0xff000000, 0x1002, 0, 0, 0, 0,
            ] {
                out.extend(word.to_le_bytes());
            }
            out.extend(rgba.chunks_exact(4).flat_map(bgra));
        }
        "pfm" => {
            out.extend(format!("PF\n{width} {height}\n-1.000000\n").as_bytes());
            for row in rows.rev() {
                for pixel in row.chunks_exact(4) {
                    for &v in &pixel[..3] {
                        out.extend(unit(v).to_le_bytes());
                    }
                }
            }
        }
        "hdr" => {
            let rgb: Vec<_> = rgba
                .chunks_exact(4)
                .map(|p| image::Rgb([unit(p[0]), unit(p[1]), unit(p[2])]))
                .collect();
            HdrEncoder::new(&mut out)
                .encode(&rgb, width as usize, height as usize)
                .map_err(|e| e.to_string())?;
        }
        _ => unreachable!(),
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    const FRAME: [u8; 16] = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 0, 0, 0, 255];

    fn picture(name: &str) -> Vec<u8> {
        encode(Path::new(name), 2, 2, &FRAME).unwrap()
    }

    #[test]
    fn bitmap_and_dib_have_the_same_bottom_up_bgra_layout() {
        let file = picture("frame.bmp");
        assert_eq!(file, picture("frame.dib"));
        assert_eq!(&file[..6], b"BMH\0\0\0");
        assert_eq!(
            &file[54..],
            &[255, 0, 0, 255, 0, 0, 0, 255, 0, 0, 255, 255, 0, 255, 0, 255, 0, 0]
        );
    }

    #[test]
    fn dds_keeps_the_alpha_and_top_row_first() {
        let file = picture("frame.dds");
        assert_eq!(&file[..4], b"DDS ");
        assert_eq!(&file[104..108], &0xff000000u32.to_le_bytes());
        assert_eq!(&file[128..136], &[0, 0, 255, 255, 0, 255, 0, 255]);
    }

    #[test]
    fn pfm_starts_at_the_bottom_left_with_little_endian_floats() {
        let file = picture("frame.pfm");
        let data = file.strip_prefix(b"PF\n2 2\n-1.000000\n").unwrap();
        assert_eq!(data.len(), 48);
        assert_eq!(&data[..12], &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 63]);
    }

    #[test]
    fn jpeg_png_and_radiance_are_decodable() {
        for name in ["a.jpg", "b.png", "c.hdr"] {
            let decoded = image::load_from_memory(&picture(name)).unwrap();
            assert_eq!((decoded.width(), decoded.height()), (2, 2));
            if name.ends_with(".png") {
                assert_eq!(decoded.to_rgba8().as_raw(), &FRAME);
            }
        }
    }

    #[test]
    fn path_search_is_ordered_and_case_sensitive() {
        assert_eq!(picture("dir.bmp/frame.png"), picture("a.bmp"));
        assert_eq!(picture("dir.png/frame.jpg"), picture("a.jpg"));
        assert!(encode(Path::new("test.PNG"), 2, 2, &FRAME).is_err());
        assert!(encode(Path::new("test.bmp"), u32::MAX, 1, &FRAME).is_err());
        assert!(encode(Path::new("test.bmp"), 2, 1, &FRAME).is_err());
    }
}
