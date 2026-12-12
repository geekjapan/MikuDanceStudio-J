// Each instance renders a grid in its own 640x360 region of the target.
// The CPU supplies the same pixel shift as a frame-dump sample.
@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) sample: u32,
      @location(0) shift: vec2<f32>) -> @builtin(position) vec4<f32> {
    let corners = array<vec2f, 6>(vec2f(0, 0), vec2f(2, 0), vec2f(0, 2),
                                  vec2f(2, 0), vec2f(2, 2), vec2f(0, 2));
    let cell = i / 6u;
    let ab = vec2f(f32(cell % 64u), f32(cell / 64u));
    let top_left = vec2f(7.0) + ab * 5.0 + (ab + 0.5) / 32.0;
    let origin = vec2f(f32(sample % 2u), f32(sample / 2u)) * vec2f(640, 360);
    let p = origin + top_left + shift + corners[i % 6u];
    return vec4f(p.x / 640.0 - 1.0, 1.0 - p.y / 720.0, 0.5, 1.0);
}

@fragment
fn fs() -> @location(0) f32 {
    return 1.0;
}
