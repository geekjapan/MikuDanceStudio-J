use std::process::ExitCode;

type Matrix = [f32; 16];

#[cfg_attr(
    target_pointer_width = "64",
    link(name = "d3dx9_43", kind = "raw-dylib")
)]
#[cfg_attr(
    target_pointer_width = "32",
    link(name = "d3dx9_32", kind = "raw-dylib")
)]
unsafe extern "system" {
    safe fn D3DXMatrixTranslation(out: &mut Matrix, x: f32, y: f32, z: f32) -> *mut Matrix;
    safe fn D3DXMatrixScaling(out: &mut Matrix, x: f32, y: f32, z: f32) -> *mut Matrix;
    safe fn D3DXMatrixMultiply(out: &mut Matrix, a: &Matrix, b: &Matrix) -> *mut Matrix;
    safe fn D3DXMatrixTranspose(out: &mut Matrix, a: &Matrix) -> *mut Matrix;
    safe fn D3DXQuaternionToAxisAngle(q: &[f32; 4], axis: &mut [f32; 3], angle: &mut f32);
}

fn main() -> ExitCode {
    if let Some(marker) = std::env::args_os().nth(1) {
        if std::fs::write(marker, "entered main").is_err() {
            return ExitCode::from(2);
        }
    }
    let mut a = [0.0; 16];
    let mut b = [0.0; 16];
    let mut product = [0.0; 16];
    D3DXMatrixTranslation(&mut a, 1.0, 2.0, 3.0);
    D3DXMatrixScaling(&mut b, 2.0, 3.0, 4.0);
    D3DXMatrixMultiply(&mut product, &a, &b);
    if product[12..15] != [2.0, 6.0, 12.0] {
        return ExitCode::from(3);
    }
    let mut angle = f32::NAN;
    D3DXQuaternionToAxisAngle(&[0.0, 0.0, 0.0, 1.0], &mut [0.0; 3], &mut angle);
    if angle != 0.0 {
        return ExitCode::from(4);
    }
    let mut identity = [0.0; 16];
    for i in [0, 5, 10, 15] {
        identity[i] = 1.0;
    }
    D3DXMatrixTranspose(&mut a, &identity);
    if a.map(f32::to_bits) != identity.map(f32::to_bits) {
        return ExitCode::from(5);
    }
    println!("D3DX direct imports passed");
    ExitCode::SUCCESS
}
