const mds_q37_coefficients = array<vec4<u32>, 64>(
    vec4<u32>(0u, 0u, 25737u, 14u),
    vec4<u32>(3372904448u, 0u, 25730u, 48u),
    vec4<u32>(2448834560u, 1u, 25706u, 76u),
    vec4<u32>(1520689152u, 2u, 25668u, 110u),
    vec4<u32>(586457088u, 3u, 25613u, 137u),
    vec4<u32>(3939082240u, 3u, 25544u, 171u),
    vec4<u32>(2986594304u, 4u, 25459u, 201u),
    vec4<u32>(2021974016u, 5u, 25358u, 229u),
    vec4<u32>(1043189760u, 6u, 25243u, 262u),
    vec4<u32>(48267265u, 7u, 25112u, 292u),
    vec4<u32>(3330162688u, 7u, 24966u, 322u),
    vec4<u32>(2296979456u, 8u, 24805u, 352u),
    vec4<u32>(1241706496u, 9u, 24629u, 381u),
    vec4<u32>(162418688u, 10u, 24438u, 410u),
    vec4<u32>(3352104960u, 10u, 24233u, 441u),
    vec4<u32>(2218942464u, 11u, 24013u, 470u),
    vec4<u32>(1056002048u, 12u, 23778u, 497u),
    vec4<u32>(4156338176u, 12u, 23529u, 525u),
    vec4<u32>(2928144384u, 13u, 23266u, 553u),
    vec4<u32>(1664565248u, 14u, 22989u, 581u),
    vec4<u32>(363765760u, 15u, 22698u, 608u),
    vec4<u32>(3318890496u, 15u, 22394u, 637u),
    vec4<u32>(1938251777u, 16u, 22076u, 664u),
    vec4<u32>(515072007u, 17u, 21744u, 688u),
    vec4<u32>(3342532608u, 17u, 21400u, 715u),
    vec4<u32>(1829060608u, 18u, 21042u, 738u),
    vec4<u32>(267902976u, 19u, 20672u, 763u),
    vec4<u32>(2952404992u, 19u, 20290u, 790u),
    vec4<u32>(1290989568u, 20u, 19895u, 812u),
    vec4<u32>(3872034816u, 20u, 19489u, 839u),
    vec4<u32>(2104033280u, 21u, 19070u, 859u),
    vec4<u32>(280436736u, 22u, 18640u, 881u),
    vec4<u32>(2694729728u, 22u, 18199u, 904u),
    vec4<u32>(755507200u, 23u, 17747u, 926u),
    vec4<u32>(3051298816u, 23u, 17284u, 946u),
    vec4<u32>(990769152u, 24u, 16811u, 967u),
    vec4<u32>(3162521601u, 24u, 16328u, 988u),
    vec4<u32>(975331328u, 25u, 15834u, 1004u),
    vec4<u32>(3017809920u, 25u, 15332u, 1025u),
    vec4<u32>(698847232u, 26u, 14820u, 1043u),
    vec4<u32>(2607153152u, 26u, 14299u, 1059u),
    vec4<u32>(151678976u, 27u, 13769u, 1074u),
    vec4<u32>(1921196032u, 27u, 13232u, 1093u),
    vec4<u32>(3619721216u, 27u, 12686u, 1107u),
    vec4<u32>(951238656u, 28u, 12133u, 1123u),
    vec4<u32>(2504720385u, 28u, 11572u, 1136u),
    vec4<u32>(3984252929u, 28u, 11004u, 1148u),
    vec4<u32>(1093976064u, 29u, 10430u, 1162u),
    vec4<u32>(2422984704u, 29u, 9849u, 1172u),
    vec4<u32>(3675496448u, 29u, 9263u, 1185u),
    vec4<u32>(555802624u, 30u, 8671u, 1196u),
    vec4<u32>(1653141504u, 30u, 8073u, 1203u),
    vec4<u32>(2671861760u, 30u, 7471u, 1213u),
    vec4<u32>(3611365377u, 30u, 6864u, 1220u),
    vec4<u32>(176082944u, 31u, 6254u, 1230u),
    vec4<u32>(955498496u, 31u, 5639u, 1236u),
    vec4<u32>(1654120448u, 31u, 5021u, 1242u),
    vec4<u32>(2271543296u, 31u, 4400u, 1247u),
    vec4<u32>(2807402496u, 31u, 3776u, 1250u),
    vec4<u32>(3261362176u, 31u, 3151u, 1258u),
    vec4<u32>(3633156096u, 31u, 2523u, 1260u),
    vec4<u32>(3922579456u, 31u, 1893u, 1260u),
    vec4<u32>(4129415168u, 31u, 1263u, 1263u),
    vec4<u32>(4253573120u, 31u, 632u, 1265u)
);
fn mds_q37_magnitude(phase: u32) -> f32 {
    let segment = phase >> 17u;
    let ell = phase & 131071u;
    let v = ell >> 2u;
    let bottom = v & 127u;
    var discarded = bottom * bottom;
    for (var i = 7u; i < 14u; i++) {
        let mask = (1u << (14u-i)) - 1u;
        discarded += ((v >> i) & 1u) * (v & mask) * (2u << i);
    }
    let square = (v*v - discarded) >> 15u;
    let coeff = mds_q37_coefficients[segment];
    // For this kernel the linear coefficient is nonnegative, its product
    // fits in 32 bits, and the signed quadratic coefficient is nonpositive.
    var low = coeff.x + coeff.z * ell;
    var high = coeff.y + select(0u, 1u, low < coeff.x);
    let quadratic = coeff.w * square;
    high -= select(0u, 1u, low < quadratic);
    low -= quadratic;
    if (high == 0u && low == 0u) {
        return 0.0;
    }
    if (high != 0u) {
        let msb = 32u + firstLeadingBit(high);
        let shift = msb - 23u;
        let mantissa = (low >> shift) | (high << (32u-shift));
        return bitcast<f32>(((msb + 90u) << 23u) | (mantissa & 8388607u));
    }
    let msb = firstLeadingBit(low);
    let mantissa = select(low << (23u - min(msb, 23u)), low >> (max(msb, 23u) - 23u), msb > 23u);
    return bitcast<f32>(((msb + 90u) << 23u) | (mantissa & 8388607u));
}

fn mds_q37_sin(angle: f32) -> f32 {
    let bits = bitcast<u32>(angle);
    let magnitude_bits = bits & 2147483647u;
    if (magnitude_bits >= 2139095040u) {
        return bitcast<f32>(2147483647u);
    }
    if (magnitude_bits < 8388608u) {
        return bitcast<f32>(bits & 2147483648u);
    }
    let magnitude = bitcast<f32>(magnitude_bits);
    let reciprocal = bitcast<f32>(1042479491u);
    let nearest = magnitude * reciprocal;
    let error = mds_exact_rne(magnitude, reciprocal, -nearest);
    let down = (error < 0.0) && (nearest > 0.0);
    let turns = bitcast<f32>(bitcast<u32>(nearest) - select(0u, 1u, down));
    let encoded = u32(fract(turns) * 33554432.0);
    let quadrant = encoded >> 23u;
    let phase = encoded & 8388607u;
    let folded = select(phase, 8388607u-phase, (quadrant & 1u) != 0u);
    let unsigned = bitcast<u32>(mds_q37_magnitude(folded));
    let sign = (bits & 2147483648u) ^ ((quadrant & 2u) << 30u);
    return bitcast<f32>(unsigned | sign);
}
