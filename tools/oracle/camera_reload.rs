//! PostModelReload (0x41A650) の比較用。製品側の mds-doc と mds-math を使わない。
mod d3dx;

use d3dx::*;
use std::io::{self, Read};
use std::process::ExitCode;
use std::str::{FromStr, SplitWhitespace};

struct Bone {
    matrix: Matrix,
    position: [f32; 3],
}

impl Bone {
    fn point(&self) -> [f32; 3] {
        let m = &self.matrix;
        let [x, y, z] = self.position;
        std::array::from_fn(|i| m[i] * x + m[i + 4] * y + m[i + 8] * z + m[i + 12])
    }
}

struct Model {
    center: i32,
    selected: i32,
    bones: Vec<Bone>,
}

fn number<T: FromStr>(tokens: &mut SplitWhitespace<'_>) -> Option<T> {
    tokens.next()?.parse().ok()
}

fn floats<const N: usize>(tokens: &mut SplitWhitespace<'_>) -> Option<[f32; N]> {
    let mut values = [0.; N];
    for v in &mut values {
        *v = number::<f32>(tokens).filter(|x| x.is_finite())?;
    }
    Some(values)
}

fn translated(point: [f32; 3], rotation: &Matrix) -> Matrix {
    let mut translation = [0.; 16];
    D3DXMatrixTranslation(&mut translation, point[0], point[1], point[2]);
    multiply(&translation, rotation)
}

fn reload(input: &str) -> Option<([f32; 9], Matrix)> {
    let mut tokens = input.split_whitespace();
    let parent: i32 = number(&mut tokens)?;
    let parent_bone: i32 = number(&mut tokens)?;
    let selected: i32 = number(&mut tokens)?;
    let reference: i32 = number(&mut tokens)?;
    let count = number::<usize>(&mut tokens).filter(|n| (1..=255).contains(n))?;
    let mut camera = floats::<9>(&mut tokens)?;
    let mut models = Vec::with_capacity(count);
    for _ in 0..count {
        let center = number(&mut tokens)?;
        let selected = number(&mut tokens)?;
        let count = number::<usize>(&mut tokens).filter(|n| (1..=100_000).contains(n))?;
        let mut bones = Vec::with_capacity(count);
        for _ in 0..count {
            bones.push(Bone {
                matrix: floats(&mut tokens)?,
                position: floats(&mut tokens)?,
            });
        }
        models.push(Model {
            center,
            selected,
            bones,
        });
    }

    let y = rotation(D3DXMatrixRotationY, camera[7]);
    let x = rotation(D3DXMatrixRotationX, camera[6]);
    let z = rotation(D3DXMatrixRotationZ, camera[8]);
    let mut r = multiply(&multiply(&y, &x), &z);
    let mut basis = [0.; 16];
    let target = if parent >= 0 {
        let bone = models
            .get(parent as usize)?
            .bones
            .get(parent_bone as usize)?;
        for row in 0..3 {
            for col in 0..3 {
                basis[4 * row + col] = bone.matrix[4 * col + row];
            }
        }
        basis[15] = 1.;
        r = multiply(&basis, &r);
        bone.point()
    } else {
        [-camera[0], -camera[1], -camera[2]]
    };

    let reference = match reference {
        1 => {
            let m = models.get(selected as usize)?;
            let b = m.bones.get(m.center as usize)?;
            Some([b.matrix[12], b.matrix[13], b.matrix[14]])
        }
        2 => {
            let m = models.get(selected as usize)?;
            // ボーン未選択時に 0 番を参照するのは親子付けしたカメラだけ。
            if parent < 0 && m.selected < 0 {
                None
            } else {
                Some(m.bones.get(m.selected.max(0) as usize)?.point())
            }
        }
        _ => None,
    };
    let reference = if parent < 0 {
        reference.map(|p| p.map(|x| -x))
    } else {
        reference
    };
    let t = translated(target, &r);
    let o = translated(reference.unwrap_or([0.; 3]), &r);
    for i in 0..3 {
        let delta = t[12 + i] - o[12 + i];
        if parent >= 0 {
            camera[3 + i] = delta + camera[i];
        } else {
            camera[3 + i] -= delta;
        }
    }
    Some((camera, basis))
}

// 旧 std::setprecision(9) の有効数字と指数表記の範囲を維持する。
fn decimal(value: f32) -> String {
    let scientific = format!("{value:.8e}");
    let Some((digits, exp)) = scientific.split_once('e') else {
        return scientific;
    };
    let exp: i32 = exp.parse().unwrap();
    if !(-4..9).contains(&exp) {
        let digits = digits.trim_end_matches('0').trim_end_matches('.');
        return format!("{digits}e{exp:+03}");
    }
    let decimals = (8 - exp) as usize;
    let s = format!("{value:.decimals$}");
    if decimals == 0 {
        s
    } else {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn main() -> ExitCode {
    let mut text = String::new();
    if io::stdin().read_to_string(&mut text).is_err() {
        return ExitCode::FAILURE;
    }
    let Some((camera, basis)) = reload(&text) else {
        return ExitCode::FAILURE;
    };
    for value in camera.into_iter().chain(basis) {
        print!("{} ", decimal(value));
    }
    print!("\r\n");
    ExitCode::SUCCESS
}
