//! D3DX9_43.dll の先頭面を元の幅と高さで A8R8G8B8 に変換した値を使う。
//! ファイル名や拡張子を渡さず、入力データの判別も合わせて確認する。
use mds_media::picture::{decode, PictureError};

#[test]
fn jpeg_decode_stays_within_six_levels_of_d3dx9() {
    let picture = decode(include_bytes!("fixtures/bgmovie/picture.jpg")).unwrap();
    let legacy = include_bytes!("fixtures/bgmovie/picture.jpg.d3dx9.rgba");
    assert_eq!((picture.width, picture.height), (32, 24));
    assert_eq!(picture.rgba.len(), legacy.len());

    let mut max_rgb = 0;
    for (actual, expected) in picture.rgba.chunks_exact(4).zip(legacy.chunks_exact(4)) {
        assert_eq!(actual[3], 255);
        assert_eq!(actual[3], expected[3]);
        for channel in 0..3 {
            max_rgb = max_rgb.max(actual[channel].abs_diff(expected[channel]));
        }
    }
    assert!(max_rgb <= 6, "maximum RGB difference: {max_rgb}");
}

fn dds(size: u32, format: [u32; 7], pixels: &[u8]) -> Vec<u8> {
    let mut words = [0u32; 32];
    words[0..5].copy_from_slice(&[u32::from_le_bytes(*b"DDS "), 124, 0x1007, size, size]);
    words[19] = 32;
    words[20..27].copy_from_slice(&format);
    words[27] = 4096;
    let mut file: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    file.extend(pixels);
    file
}

fn compressed(code: &[u8; 4], block: &[u8]) -> Vec<u8> {
    dds(4, [4, u32::from_le_bytes(*code), 0, 0, 0, 0, 0], block)
}

#[test]
fn dds_handles_masks_luminance_and_float_components() {
    let cases = [
        (
            [0x41, 0, 32, 0xff0000, 0xff00, 255, 0xff000000],
            [3, 2, 1, 4],
            [1, 2, 3, 4],
        ),
        (
            [0x40, 0, 32, 0xff0000, 0xff00, 255, 0],
            [3, 2, 1, 0],
            [1, 2, 3, 255],
        ),
        (
            [0x41, 0, 32, 1023, 1023 << 10, 1023 << 20, 3 << 30],
            [0, 0, 255, 255],
            [255, 239, 0, 255],
        ),
        (
            [0x40, 0, 16, 0xf800, 0x7e0, 31, 0],
            [0x88, 0xf8, 0, 0],
            [255, 16, 66, 255],
        ),
        (
            [0x20001, 0, 16, 255, 0, 0, 0xff00],
            [80, 20, 0, 0],
            [80, 80, 80, 20],
        ),
        ([4, 111, 0, 0, 0, 0, 0], [0, 56, 0, 0], [128, 255, 255, 255]),
        (
            [4, 114, 0, 0, 0, 0, 0],
            0.25_f32.to_le_bytes(),
            [64, 255, 255, 255],
        ),
    ];
    for (format, data, rgba) in cases {
        assert_eq!(
            decode(&dds(1, format, &data)).unwrap().rgba,
            rgba,
            "{format:?}"
        );
    }
}

#[test]
fn dxt_uses_the_order_of_the_endpoints_and_the_original_alpha() {
    let block = [
        0x36, 0xc9, 0x46, 0x41, 0x5c, 0xbf, 0xa8, 0xb6, 0x96, 0x59, 0xf2, 0x6b, 0x4f, 0xa3, 0x56,
        0xf8,
    ];
    let dxt5 = decode(&compressed(b"DXT5", &block)).unwrap();
    assert_eq!(
        &dxt5.rgba[..16],
        &[0, 0, 0, 0, 0, 0, 0, 54, 90, 49, 181, 172, 107, 125, 148, 54]
    );
    assert_eq!(&dxt5.rgba[24..32], &[99, 87, 165, 255, 99, 87, 165, 83]);
    let dxt1 = decode(&compressed(b"DXT1", &block[8..])).unwrap();
    assert_eq!(&dxt1.rgba[..4], &[0; 4]);
    let block = [
        0x2e, 0xb3, 0x2d, 0x8d, 0xe6, 0x85, 0x35, 0x5a, 0x94, 0xd7, 0xf9, 0xe2, 0xa8, 0xaf, 0xf2,
        0xb6,
    ];
    let dxt2 = decode(&compressed(b"DXT2", &block)).unwrap();
    assert_eq!(&dxt2.rgba[..4], &[229, 255, 176, 238]);
    assert_eq!(&dxt2.rgba[16..20], &[0, 0, 0, 221]);
    let dxt3 = decode(&compressed(b"DXT3", &block)).unwrap();
    assert_eq!(&dxt3.rgba[..4], &[214, 243, 165, 238]);
    let block = [
        200, 100, 0, 1, 2, 3, 4, 5, 0, 248, 31, 0, 228, 228, 228, 228,
    ];
    let dxt4 = decode(&compressed(b"DXT4", &block)).unwrap();
    assert_eq!(&dxt4.rgba[8..16], &[255, 0, 138, 157, 108, 0, 217, 200]);
}

#[test]
fn pfm_starts_at_the_bottom_and_uses_the_sign_for_endianness() {
    let source = [1., 0., 0., 0., 1., 0., 0., 0., 1., 0.25, 0.125, 0.0625];
    for (scale, write) in [
        ("-2", f32::to_le_bytes as fn(f32) -> [u8; 4]),
        ("1", f32::to_be_bytes),
    ] {
        let mut b = format!("PF\n2 2\n{scale}\n").into_bytes();
        b.extend(source.into_iter().flat_map(write));
        let pic = decode(&b).unwrap();
        assert_eq!(
            pic.rgba,
            [0, 0, 255, 255, 64, 32, 16, 255, 255, 0, 0, 255, 0, 255, 0, 255]
        );
        b.pop();
        assert_eq!(decode(&b), Err(PictureError::Open));
    }
    let mut b = b"Pf\n1 1\n-0.5\n".to_vec();
    b.extend(0.25_f32.to_le_bytes());
    assert_eq!(decode(&b).unwrap().rgba, [64, 64, 64, 255]);
    assert_eq!(decode(b"PF\r\n1 1\r\n-1\r\n"), Err(PictureError::Open));
}

#[test]
fn hdr_uses_the_same_scanlines_as_mme() {
    let mut b = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n".to_vec();
    b.extend([2, 2, 0, 8, 136, 128, 136, 80, 136, 32, 136, 128]);
    assert_eq!(decode(&b).unwrap().rgba, [128, 80, 32, 255].repeat(8));
    b.pop();
    assert_eq!(decode(&b), Err(PictureError::Open));
}

#[test]
fn tga_observes_both_axes_and_rejects_packets_across_rows() {
    let mut b = vec![0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 24, 16];
    b.extend([129, 0, 0, 255, 1, 0, 255, 0, 255, 0, 0]);
    assert_eq!(
        decode(&b).unwrap().rgba,
        [0, 0, 255, 255, 0, 255, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255]
    );
    b[18] = 131;
    assert_eq!(decode(&b), Err(PictureError::Open));
    b.truncate(18);
    b[2] = 2;
    b[16] = 16;
    b[17] = 33;
    b.extend([0, 252, 224, 3, 31, 128, 255, 255]);
    assert_eq!(
        decode(&b).unwrap().rgba,
        [255, 0, 0, 255, 0, 255, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255]
    );
}

#[test]
fn raw_dib_keeps_only_meaningful_alpha() {
    let mut b = vec![0; 40];
    b[0] = 40;
    b[4] = 2;
    b[8] = 1;
    b[12] = 1;
    b[14] = 32;
    b.extend([3, 2, 1, 0, 6, 5, 4, 0]);
    assert_eq!(decode(&b).unwrap().rgba, [1, 2, 3, 255, 4, 5, 6, 255]);
    b[47] = 63;
    assert_eq!(decode(&b).unwrap().rgba, [1, 2, 3, 0, 4, 5, 6, 63]);
}

#[test]
fn malformed_sizes_and_truncated_blocks_fail_before_allocation() {
    for size in [0, 4, 65535, u32::MAX] {
        let b = dds(
            size,
            [4, u32::from_le_bytes(*b"DXT5"), 0, 0, 0, 0, 0],
            &[1; 15],
        );
        assert_eq!(decode(&b), Err(PictureError::Open));
    }
    assert_eq!(
        decode(b"PF\n2147483647 2147483647\n-1\n"),
        Err(PictureError::Open)
    );
    assert_eq!(
        decode(&dds(1, [0x40, 0, 32, u32::MAX, 0, 0, 0], &[0; 4])),
        Err(PictureError::Open)
    );
}

#[test]
fn dds_recognizes_the_full_pixel_format_before_reading_channels() {
    let rgba = [0x41, 0, 32, 0xff, 0xff00, 0xff0000, 0xff000000];
    for (index, value) in [
        (3, 0),
        (3, 127),
        (4, 0xff),
        (5, 0xff00),
        (6, 0),
        (6, 0xff0000),
        (0, 0x43),
        (2, 24),
    ] {
        let mut fmt = rgba;
        fmt[index] = value;
        assert_eq!(
            decode(&dds(1, fmt, &[1, 2, 3, 4])),
            Err(PictureError::Open),
            "{fmt:?}"
        );
    }
    let mut file = dds(1, rgba, &[1, 2, 3, 4]);
    for size in [0u32, 123, 124, 125] {
        file[4..8].copy_from_slice(&size.to_le_bytes());
        assert_eq!(decode(&file).unwrap().rgba, [1, 2, 3, 4]);
    }
    file[76] = 31;
    assert_eq!(decode(&file), Err(PictureError::Open));
}

#[test]
fn dds_luminance_uses_the_mask_to_determine_the_pixel_stride() {
    let fmt = [0x20000, 0, 32, 0xff, 0xff00, 0xff0000, 0xff000000];
    let file = dds(2, fmt, &[4, 8, 16, 32]);
    assert_eq!(
        decode(&file).unwrap().rgba,
        [4, 4, 4, 255, 8, 8, 8, 255, 16, 16, 16, 255, 32, 32, 32, 255]
    );
    let rg = [0x40, 0, 32, 0xffff, 0xffff0000, 0, 0];
    assert_eq!(
        decode(&dds(1, rg, &[255, 0, 0, 255])).unwrap().rgba,
        [1, 254, 255, 255]
    );
}

fn bitmap(bits: u16, colors: u32, payload: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; 54];
    b[0..2].copy_from_slice(b"BM");
    b[14..18].copy_from_slice(&40u32.to_le_bytes());
    b[18..22].copy_from_slice(&2i32.to_le_bytes());
    b[22..26].copy_from_slice(&1i32.to_le_bytes());
    b[26] = 1;
    b[28..30].copy_from_slice(&bits.to_le_bytes());
    b[46..50].copy_from_slice(&colors.to_le_bytes());
    b.extend(payload);
    b
}

#[test]
fn bitmap_starts_after_the_color_table_and_checks_the_file_size() {
    let mut file = bitmap(32, 0, &[3, 2, 1, 4, 7, 6, 5, 8]);
    let expected = [1, 2, 3, 4, 5, 6, 7, 8];
    for offset in [0u32, 52, 54, 58, 62] {
        file[10..14].copy_from_slice(&offset.to_le_bytes());
        assert_eq!(decode(&file).unwrap().rgba, expected);
        assert_eq!(decode(&file[14..]).unwrap().rgba, expected);
    }
    file[2] = 63;
    assert_eq!(decode(&file), Err(PictureError::Open));
    file.extend([0; 4]);
    file[46] = 1;
    assert_eq!(decode(&file).unwrap().rgba, [5, 6, 7, 8, 0, 0, 0, 0]);
    file[46..50].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(decode(&file), Err(PictureError::Open));
}

#[test]
fn indexed_bitmaps_use_white_for_an_absent_palette_entry() {
    for (bits, indices) in [(1, [64, 0]), (4, [1, 0]), (8, [0, 1])] {
        let file = bitmap(bits, 1, &[3, 2, 1, 0, indices[0], indices[1], 0, 0]);
        assert_eq!(
            decode(&file).unwrap().rgba,
            [1, 2, 3, 255, 255, 255, 255, 255]
        );
        assert_eq!(
            decode(&file[14..]).unwrap().rgba,
            decode(&file).unwrap().rgba
        );
    }
    assert_eq!(decode(&bitmap(2, 1, &[0; 8])), Err(PictureError::Open));
}
