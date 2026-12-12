//! 数学ベクトルとカメラの両方が使う D3DX9 の行列演算。
pub type Matrix = [f32; 16];
pub type Rotation = extern "system" fn(&mut Matrix, f32) -> *mut Matrix;

// 各参照の要素数は D3DXMATRIX と一致する。入出力は呼び出し中のみ有効。
#[link(name = "d3dx9_43", kind = "raw-dylib")]
unsafe extern "system" {
    pub safe fn D3DXMatrixMultiply(out: &mut Matrix, a: &Matrix, b: &Matrix) -> *mut Matrix;
    pub safe fn D3DXMatrixRotationX(out: &mut Matrix, angle: f32) -> *mut Matrix;
    pub safe fn D3DXMatrixRotationY(out: &mut Matrix, angle: f32) -> *mut Matrix;
    pub safe fn D3DXMatrixRotationZ(out: &mut Matrix, angle: f32) -> *mut Matrix;
    pub safe fn D3DXMatrixTranslation(out: &mut Matrix, x: f32, y: f32, z: f32) -> *mut Matrix;
}

pub fn rotation(axis: Rotation, angle: f32) -> Matrix {
    let mut m = [0.0; 16];
    axis(&mut m, angle);
    m
}

pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [0.0; 16];
    D3DXMatrixMultiply(&mut out, a, b);
    out
}
