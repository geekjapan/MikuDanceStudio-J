// D3D9 の固定頂点処理。SM 2 の oT0..7 が 0..7、oD0 と oD1 が 8 と 9。
struct VertexState {
    wvp: mat4x4f,
    world_view: mat4x4f,
    ambient: vec4f,
    diffuse: vec4f,
    specular: vec4f,
    light: vec4f,
    flags: vec4f,
    screen: vec4f,
    coordinates: array<vec4f, 8>,
}
@group(0) @binding(0) var<uniform> state: VertexState;

struct Vertex {
    @location(0) position: vec4f,
    @location(1) normal: vec4f,
    @location(2) color: vec4f,
    @location(3) uv: vec4f,
    @location(4) uv1: vec4f,
    @location(5) uv2: vec4f,
    @location(6) uv3: vec4f,
    @location(7) uv4: vec4f,
}
struct Interpolated {
    @builtin(position) clip: vec4f,
    @location(0) uv0: vec4f,
    @location(1) uv1: vec4f,
    @location(2) uv2: vec4f,
    @location(3) uv3: vec4f,
    @location(4) uv4: vec4f,
    @location(5) uv5: vec4f,
    @location(6) uv6: vec4f,
    @location(7) uv7: vec4f,
    @location(8) diffuse: vec4f,
    @location(9) specular: vec4f,
}

fn coordinates(index: u32, v: Vertex, n: vec3f, position: vec3f, light: vec3f) -> vec4f {
    let mode = state.coordinates[index];
    var uv = vec4f(0, 0, 0, 1);
    switch u32(mode.x) {
        case 0u: { uv = v.uv; }
        case 1u: { uv = v.uv1; }
        case 2u: { uv = v.uv2; }
        case 3u: { uv = v.uv3; }
        case 4u: { uv = v.uv4; }
        case 0x10000u: { uv = vec4f(n, 1); }
        case 0x20000u: { uv = vec4f(position, 1); }
        case 0x30000u: { uv = vec4f(reflect(normalize(position), n), 1); }
        default: {}
    }
    if mode.y == 1.0 {
        // BuildToonTransform の基底、X 軸回転、拡縮と平行移動。
        let vertical = select(vec3f(0, 1, 0), vec3f(0, 0, -1), light.x == 0.0 && light.z == 0.0);
        let horizontal = normalize(cross(vertical, light));
        return vec4f(0.5 + 0.5 * dot(uv.xyz, horizontal), 0.5 - 0.5 * dot(uv.xyz, light), 0, 1);
    }
    if mode.y == 2.0 {
        return vec4f(0.5 + 0.5 * uv.x, 0.5 - 0.5 * uv.y, 0, 1);
    }
    return uv;
}

@vertex
fn fixed_vertex(v: Vertex) -> Interpolated {
    var o: Interpolated;
    let c = state.wvp * v.position;
    o.clip = c;
    if c.w > 0.0 && c.z >= 0.0 {
        // mds-render の本体と同じく XY だけを 1/256 画素単位にそろえる。
        let scale = state.screen.xy * (256.0 * 0.5);
        o.clip = vec4f(round((c.xy / c.w) * scale) / scale * c.w, c.zw);
    }
    let p = (state.world_view * v.position).xyz;
    var n = (state.world_view * vec4f(v.normal.xyz, 0)).xyz;
    if state.flags.z != 0.0 && dot(n, n) > 0.0 {
        n = normalize(n);
    }
    let l = state.light.xyz;
    o.diffuse = select(vec4f(1), v.color, state.flags.y != 0.0);
    o.specular = vec4f(0);
    if state.flags.x != 0.0 {
        let ndl = max(dot(n, l), 0.0);
        o.diffuse = saturate(vec4f(state.ambient.rgb + ndl * state.diffuse.rgb, state.diffuse.a));
        if state.flags.w != 0.0 && ndl > 0.0 && state.specular.a > 0.0 {
            let h = normalize(l - normalize(p));
            o.specular = saturate(vec4f(state.specular.rgb * pow(max(dot(n, h), 0.0), state.specular.a), 0.0));
        }
    }
    o.uv0 = coordinates(0u, v, n, p, l);
    o.uv1 = coordinates(1u, v, n, p, l);
    o.uv2 = coordinates(2u, v, n, p, l);
    o.uv3 = coordinates(3u, v, n, p, l);
    o.uv4 = coordinates(4u, v, n, p, l);
    o.uv5 = coordinates(5u, v, n, p, l);
    o.uv6 = coordinates(6u, v, n, p, l);
    o.uv7 = coordinates(7u, v, n, p, l);
    return o;
}
