//! tests/trace_format_test.cpp の FormatHexFloat と同じ擬似乱数列で L2 の表記を照合する。
use mds_pose::trace::hex_float;
use mds_trace::format::parse_hex_float;

#[test]
fn boundary_numbers_keep_subnormal_exponents_and_signed_zero() {
    for (bits, expected) in [
        (0x0000_0000, "0x0.000000p+0"),
        (0x8000_0000, "-0x0.000000p+0"),
        (0x3f80_0000, "0x1.000000p+0"),
        (0x4040_0000, "0x1.800000p+1"),
        (0xbf00_0000, "-0x1.000000p-1"),
        (0x3dcc_cccd, "0x1.99999ap-4"),
        (0x7f7f_ffff, "0x1.fffffep+127"),
        (0x0080_0000, "0x1.000000p-126"),
        (0x0000_0001, "0x1.000000p-149"),
        (0x0040_0000, "0x1.000000p-127"),
        (0x007f_ffff, "0x1.fffffcp-127"),
    ] {
        assert_eq!(hex_float(f32::from_bits(bits)).as_deref(), Some(expected));
    }
    for value in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        assert_eq!(hex_float(value), None);
    }
}

#[test]
fn two_hundred_thousand_samples_match_the_cpp_text_and_parse_back() {
    let mut state = 12345u32;
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for _ in 0..200_000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let value = f32::from_bits(state);
        let text = hex_float(value);
        if value.is_finite() {
            let word = text.as_deref().unwrap();
            assert!((1..20).contains(&word.len()));
            assert_eq!(
                parse_hex_float(word),
                Ok(f64::from(value).to_bits()),
                "{state:08x}"
            );
        } else {
            assert_eq!(text, None);
        }
        // 旧 Hex() で非有限値を <none> とし、一行に一つずつ LF で区切った FNV-1a。
        for byte in text.as_deref().unwrap_or("<none>").bytes().chain([b'\n']) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
    }
    assert_eq!(hash, 0xd6a1_7af4_3b19_00ad);
}
