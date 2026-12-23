//! 復号せずにヘッダーから求める、展開後のバイト数。

fn le16(b: &[u8], i: usize) -> Option<u32> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?).into())
}

fn le32(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn be16(b: &[u8], i: usize) -> Option<u32> {
    Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?).into())
}

fn be32(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn rgba(w: u32, h: u32) -> u64 {
    (u64::from(w) * u64::from(h)).saturating_mul(4)
}

/// RGBA8（HDR は RGBA32F）に展開したときのバイト数。GIF は全コマの合計、APNG は最大のコマ。
/// 復号する側がファイルを拒否する形式やヘッダーは `None`。
pub fn decoded_size(b: &[u8]) -> Option<u64> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return png(b);
    }
    if b.starts_with(b"\xff\xd8") {
        return jpeg(b);
    }
    if b.starts_with(b"GIF8") {
        return gif(b);
    }
    if b.starts_with(b"DDS ") {
        return Some(rgba(le32(b, 16)?, le32(b, 12)?));
    }
    if b.starts_with(b"#?") {
        // 空行の次が `-Y 高さ +X 幅`。
        let blank = b.windows(2).position(|w| w == b"\n\n")? + 2;
        let line = b[blank..].split(|&c| c == b'\n').next()?;
        return Some(numbers(line)?.saturating_mul(4));
    }
    if b.starts_with(b"PF") || b.starts_with(b"Pf") {
        return numbers(b.split(|&c| c == b'\n').nth(1)?);
    }
    // BMP は 14 バイトのファイルヘッダーの後、DIB は先頭から同じヘッダーが続く。
    let dib = if b.starts_with(b"BM") { 14 } else { 0 };
    match le32(b, dib)? {
        12 => return Some(rgba(le16(b, dib + 4)?, le16(b, dib + 6)?)),
        40.. if dib != 0 || le16(b, 12) == Some(1) => {
            let height = le32(b, dib + 8)? as i32;
            return Some(rgba(le32(b, dib + 4)?, height.unsigned_abs()));
        }
        _ => {}
    }
    // TGA には識別子がない。
    matches!(b.get(2), Some(1..=3 | 9..=11)).then_some(rgba(le16(b, 12)?, le16(b, 14)?))
}

/// 1 行に書かれた幅と高さ。
fn numbers(line: &[u8]) -> Option<u64> {
    let mut numbers = line
        .split(|c| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
        .map(|n| std::str::from_utf8(n).ok()?.parse().ok());
    Some(rgba(numbers.next()??, numbers.next()??))
}

/// APNG の各コマは、fcTL の寸法を持つ PNG として復号される。
fn png(b: &[u8]) -> Option<u64> {
    let mut largest = None;
    let mut pos = 8;
    while let (Some(len), Some(kind)) = (be32(b, pos), b.get(pos + 4..pos + 8)) {
        let at = match kind {
            b"IHDR" => Some(pos + 8),
            b"fcTL" => Some(pos + 12),
            _ => None,
        };
        if let Some((w, h)) = at.and_then(|at| Some((be32(b, at)?, be32(b, at + 4)?))) {
            largest = largest.max(Some(rgba(w, h)));
        }
        pos += 12 + len as usize;
    }
    largest
}

fn jpeg(b: &[u8]) -> Option<u64> {
    let mut largest = None;
    let mut pos = 2;
    while let Some(&[mark, kind]) = b.get(pos..pos + 2).and_then(|m| m.first_chunk()) {
        if mark != 0xff || kind == 0xff {
            pos += 1;
            continue;
        }
        match kind {
            0x00 | 0x01 | 0xd0..=0xd8 => {
                pos += 2;
                continue;
            }
            0xd9 | 0xda => break,
            0xc0..=0xcf if !matches!(kind, 0xc4 | 0xc8 | 0xcc) => {
                let size = be16(b, pos + 7).zip(be16(b, pos + 5));
                largest = largest.max(size.map(|(w, h)| rgba(w, h)));
            }
            _ => {}
        }
        let Some(len) = be16(b, pos + 2) else { break };
        pos += 2 + len as usize;
    }
    largest
}

fn gif(b: &[u8]) -> Option<u64> {
    let palette = |flags: u8| match flags & 0x80 {
        0 => 0,
        _ => 6usize << (flags & 7),
    };
    let blocks = |mut pos: usize| -> Option<usize> {
        loop {
            let n = usize::from(*b.get(pos)?);
            pos += 1 + n;
            if n == 0 {
                return Some(pos);
            }
        }
    };
    let mut total = rgba(le16(b, 6)?, le16(b, 8)?);
    let mut pos = 13 + palette(*b.get(10)?);
    loop {
        pos = match b.get(pos) {
            Some(0x21) => blocks(pos + 2),
            Some(0x2c) => {
                let (Some(w), Some(h)) = (le16(b, pos + 5), le16(b, pos + 7)) else {
                    return Some(total);
                };
                total = total.saturating_add(rgba(w, h));
                b.get(pos + 9)
                    .and_then(|&flags| blocks(pos + 11 + palette(flags)))
            }
            _ => return Some(total),
        }
        .unwrap_or(b.len());
    }
}

#[cfg(test)]
mod tests {
    use super::decoded_size;

    #[test]
    fn sizes_come_from_the_header_of_each_format() {
        let mut dds = [0; 128];
        dds[..4].copy_from_slice(b"DDS ");
        (dds[12], dds[16]) = (3, 5);
        let mut bmp = [0; 54];
        bmp[..2].copy_from_slice(b"BM");
        bmp[14] = 40;
        bmp[18] = 5;
        bmp[22..26].copy_from_slice(&(-3i32).to_le_bytes());
        let mut dib = [0; 40];
        (dib[0], dib[4], dib[8], dib[12]) = (40, 5, 3, 1);
        let mut tga = [0; 18];
        (tga[2], tga[12], tga[14]) = (2, 5, 3);
        let ihdr = |kind: &[u8], skip: usize, w: u32, h: u32| {
            let data = [&vec![0; skip], &w.to_be_bytes()[..], &h.to_be_bytes()].concat();
            [&(data.len() as u32).to_be_bytes()[..], kind, &data, &[0; 4]].concat()
        };
        let png = [b"\x89PNG\r\n\x1a\n".to_vec(), ihdr(b"IHDR", 0, 5, 3)].concat();
        let apng = [png.clone(), ihdr(b"fcTL", 4, 50, 30)].concat();
        let jpeg = b"\xff\xd8\xff\xe0\0\x04ab\xff\xff\xc2\0\x0b\x08\0\x03\0\x05";
        let hdr = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 3 +X 5\n";
        let frame = b"\x2c\0\0\0\0\x05\0\x03\0\0\x02\x01\0\0";
        let gif = [&b"GIF89a\x05\0\x03\0\0\0\0"[..], frame, frame, b";"].concat();
        for (file, bytes) in [
            (&dds[..], 60),
            (&bmp, 60),
            (&dib, 60),
            (&tga, 60),
            (&png, 60),
            (&apng, 6000),
            (jpeg, 60),
            (hdr, 240),
            (b"PF\n5 3\n-1.0\n", 60),
            (&gif, 180),
        ] {
            assert_eq!(decoded_size(file), Some(bytes), "{:?}", &file[..4]);
        }
        assert_eq!(decoded_size(b"no picture"), None);
        assert_eq!(decoded_size(&jpeg[..12]), None);
    }
}
