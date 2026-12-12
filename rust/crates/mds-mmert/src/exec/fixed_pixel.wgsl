// 各行は D3DTEXTUREOP、D3DTA の第 1、2、0 引数。RGB と A は同じ入力から独立に求める。
struct Combiner {
    color: vec4f,
    alpha: vec4f,
    constant: vec4f,
    destination: vec4f,
}
struct PixelState {
    factor: vec4f,
    flags: vec4f,
    stages: array<Combiner, 8>,
}
@group(1) @binding(0) var<uniform> state: PixelState;

struct Sources {
    diffuse: vec4f,
    current: vec4f,
    texel: vec4f,
    specular: vec4f,
    temp: vec4f,
    constant: vec4f,
}

fn argument(flags: f32, s: Sources) -> vec4f {
    let selector = u32(flags);
    var v: vec4f;
    switch selector & 15u {
        case 0u: { v = s.diffuse; }
        case 1u: { v = s.current; }
        case 2u: { v = s.texel; }
        case 3u: { v = state.factor; }
        case 4u: { v = s.specular; }
        case 5u: { v = s.temp; }
        default: { v = s.constant; }
    }
    if (selector & 16u) != 0u { v = 1.0 - v; }
    return select(v, v.aaaa, (selector & 32u) != 0u);
}

fn combine(op: vec4f, s: Sources) -> vec4f {
    let a = argument(op.y, s);
    let b = argument(op.z, s);
    let c = argument(op.w, s);
    switch u32(op.x) {
        case 2u: { return a; }
        case 3u: { return b; }
        case 4u: { return a * b; }
        case 5u: { return 2.0 * a * b; }
        case 6u: { return 4.0 * a * b; }
        case 7u: { return a + b; }
        case 8u: { return a + b - 0.5; }
        case 9u: { return 2.0 * (a + b - 0.5); }
        case 10u: { return a - b; }
        case 11u: { return a + b - a * b; }
        case 12u: { return mix(b, a, s.diffuse.a); }
        case 13u: { return mix(b, a, s.texel.a); }
        case 14u: { return mix(b, a, state.factor.a); }
        case 15u: { return a + b * (1.0 - s.texel.a); }
        case 16u: { return mix(b, a, s.current.a); }
        case 18u: { return a + a.a * b; }
        case 19u: { return a * b + a.a; }
        case 20u: { return a + (1.0 - a.a) * b; }
        case 21u: { return (1.0 - a) * b + a.a; }
        case 24u: { return vec4f(dot(2.0 * a.rgb - 1.0, 2.0 * b.rgb - 1.0)); }
        case 25u: { return a * b + c; }
        case 26u: { return mix(b, a, c); }
        default: { return s.current; }
    }
}

fn alpha_passes(alpha: f32) -> bool {
    let a = round(255.0 * alpha);
    let reference = state.flags.z;
    switch u32(state.flags.y) {
        case 1u: { return false; }
        case 2u: { return a < reference; }
        case 3u: { return a == reference; }
        case 4u: { return a <= reference; }
        case 5u: { return a > reference; }
        case 6u: { return a != reference; }
        case 7u: { return a >= reference; }
        default: { return true; }
    }
}

fn cascade(diffuse: vec4f, specular: vec4f, texels: array<vec4f, 8>) -> vec4f {
    var current = diffuse;
    var temp = vec4f(0);
    for (var i = 0u; i < 8u; i++) {
        let stage = state.stages[i];
        if stage.color.x <= 1.0 { break; }
        let s = Sources(diffuse, current, texels[i], specular, temp, stage.constant);
        let color = combine(stage.color, s);
        // D3DTOP_DOTPRODUCT3 の内積は ALPHAOP にかかわらず全成分に入る。
        let alpha = select(combine(stage.alpha, s).a, color.a, stage.color.x == 24.0);
        let result = saturate(vec4f(color.rgb, alpha));
        if stage.destination.x == 5.0 {
            temp = result;
        } else {
            current = result;
        }
    }
    if !alpha_passes(current.a) { discard; }
    return vec4f(saturate(current.rgb + specular.rgb * state.flags.x), current.a);
}
