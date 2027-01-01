//! Single-precision evaluation order of the Win64 D3DX9 matrix and vector paths.

use crate::Mat4;

/// The D3DX9 adjugate reuses two sets of 2×2 minors and accumulates in f32.
pub fn inverse(matrix: &Mat4) -> Option<Mat4> {
    let [a, b, c, d, e, f, g, h, i, j, k, l, n, o, p, q] = matrix.0;
    let cd01 = c * h - g * d;
    let cd02 = c * l - k * d;
    let cd03 = c * q - p * d;
    let cd12 = g * l - k * h;
    let cd13 = g * q - p * h;
    let cd23 = k * q - p * l;
    let ab01 = a * f - e * b;
    let ab02 = a * j - i * b;
    let ab03 = a * o - n * b;
    let ab12 = e * j - i * f;
    let ab13 = e * o - n * f;
    let ab23 = i * o - n * j;
    let adj = [
        cd23 * f - cd13 * j + cd12 * o,
        cd03 * j - cd02 * o - cd23 * b,
        cd13 * b - cd03 * f + cd01 * o,
        cd02 * f - cd01 * j - cd12 * b,
        cd13 * i - cd12 * n - cd23 * e,
        cd23 * a - cd03 * i + cd02 * n,
        cd03 * e - cd01 * n - cd13 * a,
        cd12 * a - cd02 * e + cd01 * i,
        ab23 * h - ab13 * l + ab12 * q,
        ab03 * l - ab02 * q - ab23 * d,
        ab13 * d - ab03 * h + ab01 * q,
        ab02 * h - ab01 * l - ab12 * d,
        k * ab13 - p * ab12 - g * ab23,
        c * ab23 - k * ab03 + p * ab02,
        g * ab03 - p * ab01 - c * ab13,
        c * ab12 - g * ab02 + k * ab01,
    ];
    let determinant = ((adj[3] * n + adj[2] * i) + adj[1] * e) + adj[0] * a;
    let reciprocal = 1.0 / determinant;
    reciprocal
        .is_finite()
        .then(|| Mat4(adj.map(|v| v * reciprocal)))
}

/// Each row accumulates its products from left to right.
pub fn multiply(left: &Mat4, right: &Mat4) -> Mat4 {
    Mat4(std::array::from_fn(|index| {
        let row = index / 4;
        let column = index % 4;
        let [a, b, c, d]: [f32; 4] =
            std::array::from_fn(|k| left.0[row * 4 + k] * right.0[k * 4 + column]);
        ((a + b) + c) + d
    }))
}

/// The packed normalization sums squared components in the order of each lane.
pub fn normalize([x, y, z]: [f32; 3]) -> [f32; 3] {
    let [xx, yy, zz] = [x * x, y * y, z * z];
    let lengths = [(yy + xx) + zz, (zz + yy) + xx, (xx + zz) + yy];
    std::array::from_fn(|i| [x, y, z][i] * (1.0 / lengths[i].sqrt()).min(f32::MAX))
}
