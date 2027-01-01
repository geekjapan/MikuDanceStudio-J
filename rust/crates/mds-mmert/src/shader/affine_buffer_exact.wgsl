fn mds_slope(low: f32, high: f32, count: f32) -> f32 {
    return mds_exact_rz(1.0, high, -low) / (count + 1.0);
}

fn mds_eval_plane(pixel: f32, start: f32, step: f32) -> f32 {
    return mds_exact_rz(pixel + 1.0, step, start);
}
