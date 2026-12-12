//! 旧版の WideToSjis が作る、PMX の名前と PMM に書き出すパスのバイト列。
//! PMX の本文や、PMD/PMM から読み込んだ生のバイト列は変換し直さない。

use encoding_rs::SHIFT_JIS;
use mds_formats::text::{FixedSjis, Sjis};

#[cfg(not(windows))]
mod portable;
#[cfg(windows)]
mod windows;

/// 空文字では変換先を変更しない。失敗時の途中まで書かれたバイトも PMM に残る。
pub(super) fn wide_to_sjis(text: &str, dest: &mut [u8]) {
    let text = text.split_once('\0').map_or(text, |(head, _)| head);
    if text.is_empty() || dest.is_empty() {
        return;
    }
    #[cfg(windows)]
    windows::encode(text, dest);
    #[cfg(not(windows))]
    portable::encode(text, dest);
}

/// strncpy_s(..., _TRUNCATE) は 2 バイト文字の途中でも切る。
fn put(dest: &mut [u8], bytes: &[u8]) {
    let n = bytes.len().min(dest.len() - 1);
    dest[..n].copy_from_slice(&bytes[..n]);
    dest[n] = 0;
}

pub(super) fn sjis(text: &str, width: usize) -> Sjis {
    let mut raw = vec![0; width];
    wide_to_sjis(text, &mut raw);
    raw.truncate(raw.iter().position(|&b| b == 0).unwrap_or(raw.len()));
    Sjis::from_raw(raw)
}

/// 実際に開くパスは Unicode のまま持つ。保存用の 256 バイトだけを変換する。
pub(super) fn fixed_path(text: &str) -> FixedSjis<256> {
    let mut raw = [0; 256];
    wide_to_sjis(text, &mut raw);
    FixedSjis {
        raw,
        text: text.to_string(),
    }
}

/// GetWindowTextA や WideToAnsi を通る編集欄は WideToSjis と別経路。
/// 従来の移植で使っている一文字ごとの代替と、その後のバイト数制限を保つ。
pub(super) fn control_bytes(text: &str, limit: usize) -> Vec<u8> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4];
    for c in text.chars() {
        let (bytes, _, bad) = SHIFT_JIS.encode(c.encode_utf8(&mut buf));
        if bad {
            raw.push(b'?');
        } else {
            raw.extend_from_slice(&bytes);
        }
    }
    raw.truncate(limit);
    raw
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_empty_retains_the_buffer_and_the_first_nul_ends_the_source() {
        let mut dest = *b"retained\0";
        for text in ["", "\0初音"] {
            wide_to_sjis(text, &mut dest);
            assert_eq!(&dest, b"retained\0");
        }
        wide_to_sjis("初音\0😀", &mut dest);
        assert_eq!(&dest, b"\x8f\x89\x89\xb9\0ned\0");
        wide_to_sjis("a", &mut dest);
        assert_eq!(&dest, b"a\0\x89\xb9\0ned\0");
    }

    #[test]
    fn cp932_clips_bytes_even_in_the_middle_of_a_character() {
        for width in 1..=5 {
            assert_eq!(sjis("初音", width).raw, b"\x8f\x89\x89\xb9"[..width - 1]);
        }
        assert_eq!(sjis("ｱｲｳ", 4).raw, [0xb1, 0xb2, 0xb3]);
        assert_eq!(sjis("①髙", 5).raw, [0x87, 0x40, 0xfb, 0xfc]);
        assert_eq!(control_bytes("A😀B", 99), b"A?B");
    }

    #[test]
    #[cfg(not(windows))]
    fn portable_cp932_matches_the_complete_bmp_probe() {
        // 旧版で代替候補を使う前の結果。1 文字につき UTF-16LE の 2 バイト、
        // CP932 の 2 バイト (右は 0 埋め、既定文字への置換時は両方 0) の順。
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        let mut fallback_hash = hash;
        let mut direct = 0;
        for code in 1..=u16::MAX {
            let Some(c) = char::from_u32(u32::from(code)) else {
                continue;
            };
            let mut bytes = [0; 3];
            wide_to_sjis(c.encode_utf8(&mut [0; 4]), &mut bytes);
            direct += usize::from(bytes[0] != 0);
            for b in code.to_le_bytes().into_iter().chain([bytes[0], bytes[1]]) {
                hash = (hash ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
            }
            // 末尾で必ず失敗させ、旧版に JPN だけを指定した際のバッファ全体を照合。
            let mut dest = *b"abcdefg\0";
            wide_to_sjis(&format!("A{c}😀"), &mut dest);
            for b in code.to_le_bytes().into_iter().chain(dest) {
                fallback_hash = (fallback_hash ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
            }
        }
        assert_eq!(direct, 9484);
        assert_eq!(hash, 0x1fc3_d42e_642b_bae9);
        assert_eq!(fallback_hash, 0x29cf_1185_c972_acbf);
    }

    #[test]
    #[cfg(not(windows))]
    fn portable_cp932_has_no_implicit_western_locale() {
        assert_eq!(sjis("Müller", 20).raw, b"Muller");
        assert_eq!(
            sjis("\u{e000}\u{e03f}\u{e757}", 7).raw,
            [0xf0, 0x40, 0xf0, 0x80, 0xf9, 0xfc]
        );
        for s in ["€", "Ł", "‾", "−", "A😀B"] {
            assert!(sjis(s, 20).raw.is_empty(), "{s}");
        }
        let mut dest = *b"abcdefgh";
        wide_to_sjis("ABC😀", &mut dest);
        assert_eq!(&dest, b"\0BCdefgh");
        wide_to_sjis("ABC😀", &mut dest[..2]);
        assert_eq!(&dest[..2], b"A\0");
        let mut dest = *b"abcdefgh";
        wide_to_sjis("Aゔ😀", &mut dest);
        assert_eq!(&dest, b"\0bcdefgh");
    }
}
