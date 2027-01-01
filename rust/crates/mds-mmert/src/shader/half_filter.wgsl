fn mds_half_linear(tex: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {
    let dimensions = vec2<i32>(textureDimensions(tex, 0));
    let upper = dimensions - vec2<i32>(1);
    let p = uv * vec2<f32>(dimensions) - vec2<f32>(0.5);
    let lower = vec2<i32>(floor(p));
    let ab = floor(fract(p) * 256.0 + vec2<f32>(0.5)) / 256.0;
    let product = floor(ab.x * ab.y * 256.0 + 0.5) / 256.0;
    let p00 = clamp(lower, vec2<i32>(0), upper);
    let p10 = clamp(lower + vec2<i32>(1,0), vec2<i32>(0), upper);
    let p01 = clamp(lower + vec2<i32>(0,1), vec2<i32>(0), upper);
    let p11 = clamp(lower + vec2<i32>(1,1), vec2<i32>(0), upper);
    let result = textureLoad(tex, p00, 0) * (1.0 - ab.x - ab.y + product)
               + textureLoad(tex, p10, 0) * (ab.x - product)
               + textureLoad(tex, p01, 0) * (ab.y - product)
               + textureLoad(tex, p11, 0) * product;
    return vec4<f32>(mds_quantize_binary16(result.x, true),
                     mds_quantize_binary16(result.y, true),
                     mds_quantize_binary16(result.z, true),
                     mds_quantize_binary16(result.w, true));
}
fn mds_half_sample(tex: texture_2d<f32>, sampler_value: sampler, uv: vec2<f32>) -> vec4<f32> {
    return mds_half_linear(tex, uv);
}
fn mds_half_sample_level(tex: texture_2d<f32>, sampler_value: sampler, uv: vec2<f32>, lod: f32) -> vec4<f32> {
    return mds_half_linear(tex, uv);
}
