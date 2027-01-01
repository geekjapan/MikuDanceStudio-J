// Binary32 multiply-add control that does not depend on the backend contracting
// floating operations. The two words retain the full 24 x 24 product.
fn mds_wadd(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    let lo = a.x + b.x;
    return vec2<u32>(lo, a.y + b.y + u32(lo < a.x));
}

fn mds_wsub(a: vec2<u32>, b: vec2<u32>) -> vec2<u32> {
    return vec2<u32>(a.x - b.x, a.y - b.y - u32(a.x < b.x));
}

fn mds_wmul(a: u32, b: u32) -> vec2<u32> {
    let al = a & 65535u;
    let bl = b & 65535u;
    let low = al * bl;
    let mid = al * (b >> 16u) + (a >> 16u) * bl;
    let lo = low + (mid << 16u);
    return vec2<u32>(lo, (a >> 16u) * (b >> 16u) + (mid >> 16u) + u32(lo < low));
}

fn mds_wbits(a: vec2<u32>) -> u32 {
    if a.y != 0u { return 64u - countLeadingZeros(a.y); }
    return 32u - countLeadingZeros(a.x);
}

fn mds_wleft(a: vec2<u32>, n: u32) -> vec2<u32> {
    if n == 0u { return a; }
    if n >= 32u { return vec2<u32>(0u, a.x << (n - 32u)); }
    return vec2<u32>(a.x << n, (a.y << n) | (a.x >> (32u - n)));
}

// Bits shifted away from the low word are represented by a sticky bit.
fn mds_wright(a: vec2<u32>, n: u32) -> vec2<u32> {
    if n == 0u { return a; }
    if n >= 64u { return vec2<u32>(u32(any(a != vec2<u32>(0u))), 0u); }
    if n >= 32u {
        let s = n - 32u;
        let hi = a.y >> s;
        let sticky = a.x != 0u || (hi << s) != a.y;
        return vec2<u32>(hi | u32(sticky), 0u);
    }
    let lo = a.x >> n;
    let sticky = (lo << n) != a.x;
    return vec2<u32>(lo | (a.y << (32u - n)) | u32(sticky), a.y >> n);
}

fn mds_mantissa(word: u32, exponent: u32) -> u32 {
    return (word & 0x7fffffu) | select(0u, 0x800000u, exponent != 0u);
}

fn mds_align(magnitude: vec2<u32>, bits: u32, separation: i32) -> vec2<u32> {
    if bits == 0u { return vec2<u32>(0u); }
    return mds_wright(mds_wleft(magnitude, 63u - bits), u32(separation));
}

fn mds_exact_madd(a: f32, b: f32, c: f32, nearest: bool) -> f32 {
    let words = bitcast<vec3<u32>>(vec3<f32>(a, b, c));
    let exponents = (words >> vec3<u32>(23u)) & vec3<u32>(255u);
    if any(exponents == vec3<u32>(255u)) { return fma(a, b, c); }
    let product_sign = (words.x ^ words.y) & 0x80000000u;
    let addend_sign = words.z & 0x80000000u;
    let p = mds_wmul(mds_mantissa(words.x, exponents.x), mds_mantissa(words.y, exponents.y));
    let q = mds_mantissa(words.z, exponents.z);
    let pbits = mds_wbits(p);
    let qbits = 32u - countLeadingZeros(q);
    if pbits == 0u {
        if qbits == 0u { return bitcast<f32>(product_sign & addend_sign); }
        return c;
    }
    let base = vec3<i32>(max(exponents, vec3<u32>(1u))) - vec3<i32>(150);
    let pexp = base.x + base.y + i32(pbits) - 1;
    let qexp = select(-1024, base.z + i32(qbits) - 1, qbits != 0u);
    let top = max(pexp, qexp);
    let left = mds_align(p, pbits, top - pexp);
    let right = mds_align(vec2<u32>(q, 0u), qbits, top - qexp);
    var sign = product_sign;
    var magnitude: vec2<u32>;
    if product_sign == addend_sign {
        magnitude = mds_wadd(left, right);
    } else if left.y > right.y || (left.y == right.y && left.x >= right.x) {
        magnitude = mds_wsub(left, right);
    } else {
        magnitude = mds_wsub(right, left);
        sign = addend_sign;
    }
    let bits = mds_wbits(magnitude);
    if bits == 0u { return 0.0; }
    if bits > 63u {
        magnitude = mds_wright(magnitude, 1u);
    } else {
        magnitude = mds_wleft(magnitude, 63u - bits);
    }
    var exp = top + i32(bits) - 63;
    let subnormal = exp < -126;
    if subnormal {
        magnitude = mds_wright(magnitude, u32(-126 - exp));
        exp = -126;
    }
    var mantissa = magnitude.y >> 7u;
    let guard = (magnitude.y & 64u) != 0u;
    let sticky = (magnitude.y & 63u) != 0u || magnitude.x != 0u;
    if nearest && guard && (sticky || (mantissa & 1u) != 0u) {
        mantissa += 1u;
    }
    if mantissa >= 0x1000000u {
        mantissa >>= 1u;
        exp += 1;
    }
    if exp > 127 {
        return bitcast<f32>(sign | select(0x7f7fffffu, 0x7f800000u, nearest));
    }
    if subnormal && mantissa < 0x800000u { return bitcast<f32>(sign | mantissa); }
    return bitcast<f32>(sign | (u32(exp + 127) << 23u) | (mantissa & 0x7fffffu));
}

fn mds_exact_rne(a: f32, b: f32, c: f32) -> f32 {
    return mds_exact_madd(a, b, c, true);
}

fn mds_exact_rz(a: f32, b: f32, c: f32) -> f32 {
    return mds_exact_madd(a, b, c, false);
}
