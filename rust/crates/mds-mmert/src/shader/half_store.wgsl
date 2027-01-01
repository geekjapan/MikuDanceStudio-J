fn mds_round_half_output(value: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(mds_quantize_binary16(value.x, false),
                     mds_quantize_binary16(value.y, false),
                     mds_quantize_binary16(value.z, false),
                     mds_quantize_binary16(value.w, false));
}
