//! Windows x64 の D3DX9 と UCRT を直接測定する。手順は math.md を参照。
mod cpu_brand;
mod d3dx;
mod digest_cli;

use d3dx::*;
use digest_cli::{Func, Options};
use std::fmt::Write;
use std::process::ExitCode;

type Quat = [f32; 4];
type Vec3 = [f32; 3];

// D3DX の各関数は固定長の入出力を受け取る。行列式だけは NULL も渡せる。
#[link(name = "d3dx9_43", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn D3DXMatrixInverse(out: &mut Matrix, det: Option<&mut f32>, m: &Matrix) -> *mut Matrix;
    safe fn D3DXQuaternionRotationMatrix(out: &mut Quat, m: &Matrix) -> *mut Quat;
    safe fn D3DXVec3Normalize(out: &mut Vec3, v: &Vec3) -> *mut Vec3;
    safe fn D3DXQuaternionMultiply(out: &mut Quat, a: &Quat, b: &Quat) -> *mut Quat;
    safe fn D3DXMatrixRotationQuaternion(out: &mut Matrix, q: &Quat) -> *mut Matrix;
    safe fn D3DXQuaternionToAxisAngle(q: &Quat, axis: &mut Vec3, angle: &mut f32);
    safe fn D3DXQuaternionNormalize(out: &mut Quat, q: &Quat) -> *mut Quat;
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn float(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / 4194304.0 - 2.0
    }

    fn array<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.float())
    }

    fn quat(&mut self, unit: bool) -> Quat {
        let mut q = self.array();
        if unit {
            let [x, y, z, w] = q;
            let length = (x * x + y * y + z * z + w * w).sqrt();
            for v in &mut q {
                *v /= length;
            }
        }
        q
    }
}

fn words(values: &[f32]) -> String {
    let mut text = String::new();
    for v in values {
        if !text.is_empty() {
            text.push(',');
        }
        write!(&mut text, "{:08x}", v.to_bits()).unwrap();
    }
    text
}

const RANDOM: usize = 32;
const SENTINEL: f32 = f32::from_bits(0x3f80_0001);
const IDENTITY: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
const UNIT: Quat = [0., 0., 0., 1.];

fn d3dx(seed: u64) {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let mut rng = SplitMix64(seed);
    let mut summary = String::new();
    let mut cases = |name: &str, extra: usize, f: &mut dyn FnMut(usize) -> String| {
        let count = RANDOM + extra;
        for n in 0..count {
            println!("d3dx {name} {n} {}", f(n));
        }
        writeln!(&mut summary, "summary d3dx {name} {count}").unwrap();
    };
    // 境界値で差し替える場合も旧版と同じ個数だけ乱数を消費する。
    cases("multiply", 3, &mut |n| {
        let mut a = rng.array();
        let mut b = rng.array();
        if n == RANDOM {
            a = IDENTITY;
        }
        if n == RANDOM + 1 {
            b = IDENTITY;
        }
        if n == RANDOM + 2 {
            a = [0.; 16];
        }
        let mut out = [SENTINEL; 16];
        let ret = !D3DXMatrixMultiply(&mut out, &a, &b).is_null();
        format!(
            "a={} b={} ret={} out={}",
            words(&a),
            words(&b),
            u8::from(ret),
            words(&out)
        )
    });
    cases("inverse", 2, &mut |n| {
        let mut m = rng.array();
        if n == RANDOM {
            m = IDENTITY;
        }
        if n == RANDOM + 1 {
            m = [0.; 16];
        }
        let mut out = [SENTINEL; 16];
        let mut det = SENTINEL;
        let with_det = n % 2 == 0;
        let ret = !D3DXMatrixInverse(&mut out, with_det.then_some(&mut det), &m).is_null();
        format!(
            "m={} detarg={} ret={} det={:08x} out={}",
            words(&m),
            u8::from(with_det),
            u8::from(ret),
            det.to_bits(),
            words(&out)
        )
    });
    cases("quatFromMatrix", 1, &mut |n| {
        let m = if n == RANDOM {
            IDENTITY
        } else if n % 2 == 0 {
            let x = rotation(D3DXMatrixRotationX, rng.float() * 3.);
            let y = rotation(D3DXMatrixRotationY, rng.float() * 3.);
            let z = rotation(D3DXMatrixRotationZ, rng.float() * 3.);
            multiply(&multiply(&x, &y), &z)
        } else {
            rng.array()
        };
        let mut out = [SENTINEL; 4];
        let ret = !D3DXQuaternionRotationMatrix(&mut out, &m).is_null();
        format!("m={} ret={} out={}", words(&m), u8::from(ret), words(&out))
    });
    cases("vec3Normalize", 3, &mut |n| {
        let mut v = rng.array();
        if n == RANDOM {
            v = [0.; 3];
        }
        if n == RANDOM + 1 {
            v = [1e-30, 0., 0.];
        }
        if n == RANDOM + 2 {
            v = [3e18, 4e18, 0.];
        }
        let mut out = [SENTINEL; 3];
        let ret = !D3DXVec3Normalize(&mut out, &v).is_null();
        format!("v={} ret={} out={}", words(&v), u8::from(ret), words(&out))
    });
    cases("quatMultiply", 1, &mut |n| {
        let mut a = rng.quat(n & 1 != 0);
        let b = rng.quat(n & 2 != 0);
        if n == RANDOM {
            a = UNIT;
        }
        let mut out = [SENTINEL; 4];
        let ret = !D3DXQuaternionMultiply(&mut out, &a, &b).is_null();
        format!(
            "a={} b={} ret={} out={}",
            words(&a),
            words(&b),
            u8::from(ret),
            words(&out)
        )
    });
    cases("matrixRotationQuaternion", 2, &mut |n| {
        let mut q = rng.quat(n & 1 != 0);
        if n == RANDOM {
            q = [0.; 4];
        }
        if n == RANDOM + 1 {
            q = UNIT;
        }
        let mut out = [SENTINEL; 16];
        let ret = !D3DXMatrixRotationQuaternion(&mut out, &q).is_null();
        format!("q={} ret={} out={}", words(&q), u8::from(ret), words(&out))
    });
    cases("quatToAxisAngle", 3, &mut |n| {
        let mut q = rng.quat(n & 1 != 0);
        if n == RANDOM {
            q = UNIT;
        }
        if n == RANDOM + 1 {
            q = [0.; 4];
        }
        if n == RANDOM + 2 {
            q = [0., 0., 0., 1.5];
        }
        let mut axis = [SENTINEL; 3];
        let mut angle = SENTINEL;
        D3DXQuaternionToAxisAngle(&q, &mut axis, &mut angle);
        format!(
            "q={} axis={} angle={:08x}",
            words(&q),
            words(&axis),
            angle.to_bits()
        )
    });
    cases("quatNormalize", 2, &mut |n| {
        let mut q = rng.quat(false);
        if n == RANDOM {
            q = [0.; 4];
        }
        if n == RANDOM + 1 {
            q = UNIT;
        }
        let mut out = [SENTINEL; 4];
        let ret = !D3DXQuaternionNormalize(&mut out, &q).is_null();
        format!("q={} ret={} out={}", words(&q), u8::from(ret), words(&out))
    });
    let angles = [0., FRAC_PI_2, -FRAC_PI_2, PI, -PI, TAU, 1e-8, 100., 1e6];
    for (name, axis) in [
        ("rotX", D3DXMatrixRotationX as Rotation),
        ("rotY", D3DXMatrixRotationY),
        ("rotZ", D3DXMatrixRotationZ),
    ] {
        cases(name, angles.len(), &mut |n| {
            let angle = if n < RANDOM {
                rng.float() * 3.
            } else {
                angles[n - RANDOM]
            };
            let mut out = [SENTINEL; 16];
            let ret = !axis(&mut out, angle).is_null();
            format!(
                "angle={:08x} ret={} out={}",
                angle.to_bits(),
                u8::from(ret),
                words(&out)
            )
        });
    }
    cases("translation", 0, &mut |_| {
        let t = [rng.float() * 100., rng.float() * 100., rng.float()];
        let mut out = [SENTINEL; 16];
        let ret = !D3DXMatrixTranslation(&mut out, t[0], t[1], t[2]).is_null();
        format!("t={} ret={} out={}", words(&t), u8::from(ret), words(&out))
    });
    println!("{summary}# end d3dx");
}

// math_digest_host と異なり、すべてのビット列を UCRT の単精度関数に直接渡す。
#[link(name = "ucrtbase", kind = "raw-dylib")]
unsafe extern "C" {
    fn _set_FMA3_enable(enable: i32) -> i32;
    safe fn sinf(x: f32) -> f32;
    safe fn cosf(x: f32) -> f32;
    safe fn tanf(x: f32) -> f32;
    safe fn asinf(x: f32) -> f32;
    safe fn acosf(x: f32) -> f32;
    safe fn atanf(x: f32) -> f32;
    safe fn atan2f(y: f32, x: f32) -> f32;
    safe fn expf(x: f32) -> f32;
    safe fn logf(x: f32) -> f32;
    safe fn powf(x: f32, y: f32) -> f32;
}

fn crt(opts: Options) {
    // UCRT の設定を変更するのはワーカースレッドを作る前の一度だけ。
    let enabled = unsafe { _set_FMA3_enable(i32::from(!opts.no_fma3)) };
    println!("# fma3_enabled={enabled} {}", opts.header());
    opts.print(
        [
            ("sinf", Func::One(|x| sinf(x))),
            ("cosf", Func::One(|x| cosf(x))),
            ("tanf", Func::One(|x| tanf(x))),
            ("asinf", Func::One(|x| asinf(x))),
            ("acosf", Func::One(|x| acosf(x))),
            ("atanf", Func::One(|x| atanf(x))),
            ("atan2f", Func::Atan2(|y, x| atan2f(y, x))),
            ("expf", Func::One(|x| expf(x))),
            ("logf", Func::One(|x| logf(x))),
            ("powf", Func::Pow(|x, y| powf(x, y))),
        ],
        false,
    );
    println!("# end crt");
}

fn header(mode: &str) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleA(name: *const i8) -> *mut std::ffi::c_void;
        fn GetModuleFileNameW(module: *mut std::ffi::c_void, path: *mut u16, size: u32) -> u32;
    }
    println!("# math-vectors 1 mode={mode}");
    println!("# cpu={}", cpu_brand::cpu_brand());
    println!(
        "# compiler={}",
        option_env!("MATH_RUSTC_VERSION").unwrap_or("rustc")
    );
    let mut path = [0; 32768];
    // DLL は直接インポート済み。パス用バッファの長さを UTF-16 単位で渡す。
    let len = unsafe {
        let module = GetModuleHandleA(c"d3dx9_43.dll".as_ptr());
        GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32)
    };
    println!(
        "# d3dx_module={}",
        String::from_utf16_lossy(&path[..len as usize])
    );
}

fn parse_seed(s: &str) -> Option<u64> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()
    } else if s.starts_with('0') {
        u64::from_str_radix(s, 8).ok()
    } else {
        s.parse().ok()
    }
}

fn run() -> Option<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next()?;
    match mode.as_str() {
        "d3dx" => {
            let seed = match args.next().as_deref() {
                None => 0x4d44_5331,
                Some("--seed") => parse_seed(&args.next()?)?,
                _ => return None,
            };
            if args.next().is_some() {
                return None;
            }
            header(&mode);
            println!("# seed=0x{seed:x}");
            d3dx(seed);
        }
        "crt" => {
            let opts = Options::parse(args, true)?;
            header(&mode);
            crt(opts);
        }
        _ => return None,
    }
    Some(())
}

fn main() -> ExitCode {
    if run().is_some() {
        ExitCode::SUCCESS
    } else {
        eprintln!("usage: math_vectors d3dx [--seed N]\n       math_vectors crt [--func a,b] [--blocks first last] [--threads n] [--no-fma3]");
        ExitCode::from(2)
    }
}
