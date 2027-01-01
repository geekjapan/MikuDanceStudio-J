// Quantize via binary32 bits, so the binary16 rounding is observable even
// when a backend combines a pack and unpack into one operation.
fn mds_quantize_binary16(value: f32, nearest: bool) -> f32 {
    let word = bitcast<u32>(value);
    let magnitude = word & 0x7fffffffu;
    let sign = word & 0x80000000u;
    let exponent = magnitude >> 23u;
    if exponent == 255u { return value; }
    if !nearest && magnitude > 0x477fe000u {
        return bitcast<f32>(sign | 0x477fe000u);
    }
    if nearest && magnitude >= 0x477ff000u {
        return bitcast<f32>(sign | 0x7f800000u);
    }
    if exponent < 102u { return bitcast<f32>(sign); }

    let subnormal = exponent < 113u;
    let shift = select(13u, 126u - min(exponent, 126u), subnormal);
    let half = 1u << (shift - 1u);
    let low_mask = (half << 1u) - 1u;
    if subnormal {
        let normalized = (magnitude & 0x7fffffu) | 0x800000u;
        let kept = normalized >> shift;
        let rem = normalized & low_mask;
        let carry = nearest && (rem > half || (rem == half && (kept & 1u) != 0u));
        let result = f32(kept + u32(carry)) * 5.960464477539063e-8;
        return bitcast<f32>(bitcast<u32>(result) | sign);
    }

    let rem = magnitude & low_mask;
    let kept = magnitude & ~low_mask;
    let carry = nearest && (rem > half || (rem == half && ((kept >> shift) & 1u) != 0u));
    return bitcast<f32>((kept + (u32(carry) << shift)) | sign);
}
