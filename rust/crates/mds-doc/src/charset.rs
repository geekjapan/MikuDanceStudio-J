//! 旧版の WideToSjis が作る、PMX の名前と PMM に書き出すパスのバイト列。
//! PMX の本文や、PMD/PMM から読み込んだ生のバイト列は変換し直さない。

use encoding_rs::SHIFT_JIS;
use mds_formats::text::{FixedSjis, Sjis};

#[cfg(not(windows))]
mod portable;
#[cfg(windows)]
mod windows;

/// Win32 の ConvertAnsiToWide に渡していた NUL 終端の文字列を復元する。
/// 起動前は CRT の既定ロケール、それ以降はレンダラーの候補順で再試行する。
/// Windows 以外では日本語版の CP932 を使う。戻り値は終端を除いた UTF-16 単位数。
pub fn ansi_to_wide(source: &[u8], dest: &mut [u16], startup: bool) -> usize {
    let Some(first) = dest.first_mut() else {
        return 0;
    };
    *first = 0;
    let source = source.split(|&b| b == 0).next().unwrap_or_default();
    if source.is_empty() {
        return 0;
    }
    #[cfg(windows)]
    windows::decode(source, dest, startup);
    #[cfg(not(windows))]
    {
        let _ = startup;
        let text = mds_formats::text::decode_sjis(source);
        copy_wide(dest, text.encode_utf16());
    }
    dest.iter().position(|&w| w == 0).unwrap_or(dest.len())
}

fn copy_wide(dest: &mut [u16], words: impl Iterator<Item = u16>) {
    let mut n = 0;
    for w in words.take(dest.len() - 1) {
        dest[n] = w;
        n += 1;
    }
    dest[n] = 0;
}

/// PMD のトゥーン欄のバイト列を旧版のファイル検索用の名前に戻す。
pub fn legacy_toon_name(text: &str) -> String {
    let mut words = [0; 256];
    let n = ansi_to_wide(&control_bytes(text, 255), &mut words, false);
    String::from_utf16_lossy(&words[..n])
}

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
pub fn fixed_path(text: &str) -> FixedSjis<256> {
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

#[cfg(test)]
mod ansi_tests {
    use super::*;
    #[test]
    fn empty_startup_and_truncated_input() {
        let mut buf = [0x5555; 32];
        assert_eq!(ansi_to_wide(b"", &mut buf, false), 0);
        assert_eq!(buf[..2], [0, 0x5555]);
        assert_eq!(ansi_to_wide(b"model.pmx\0later", &mut buf, true), 9);
        assert_eq!(String::from_utf16(&buf[..9]).unwrap(), "model.pmx");
        assert_eq!(buf[9], 0);
        assert_eq!(ansi_to_wide(b"abcdef", &mut buf[..3], false), 2);
        assert_eq!(&buf[..3], &[97, 98, 0]);
        assert_eq!(ansi_to_wide(b"x", &mut [], true), 0);
        assert_eq!(ansi_to_wide(b"x", &mut buf[..1], true), 0);
        assert_eq!(buf[0], 0);
        assert_eq!(legacy_toon_name("toon01.bmp"), "toon01.bmp");
    }
    #[test]
    #[cfg(not(windows))]
    fn japanese_ansi_uses_the_original_code_page() {
        let mut buf = [0; 8];
        assert_eq!(ansi_to_wide(&[0x8f, 0x89, 0x89, 0xb9], &mut buf, false), 2);
        assert_eq!(String::from_utf16(&buf[..2]).unwrap(), "初音");
    }
}
