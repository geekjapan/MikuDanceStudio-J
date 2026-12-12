//! RM-3 lane 8。旧 det_math.h と同じくホストの f64 演算結果を一度だけ f32 に丸める。
mod digest_cli;
use digest_cli::{Func, Options};
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(opts) = Options::parse(std::env::args().skip(1), false) else {
        eprintln!("usage: math_digest_host [--func a,b] [--blocks first last] [--threads n]");
        return ExitCode::from(2);
    };
    println!("# math-digest 1 source=det_math.h {}", opts.header());
    opts.print(
        [
            ("sinf", Func::One(|x| (x as f64).sin() as f32)),
            ("cosf", Func::One(|x| (x as f64).cos() as f32)),
            ("tanf", Func::One(|x| (x as f64).tan() as f32)),
            ("asinf", Func::One(|x| (x as f64).asin() as f32)),
            ("acosf", Func::One(|x| (x as f64).acos() as f32)),
            ("atanf", Func::One(|x| (x as f64).atan() as f32)),
            (
                "atan2f",
                Func::Atan2(|y, x| (y as f64).atan2(x as f64) as f32),
            ),
            ("expf", Func::One(|x| (x as f64).exp() as f32)),
            ("logf", Func::One(|x| (x as f64).ln() as f32)),
            ("powf", Func::Pow(|x, y| (x as f64).powf(y as f64) as f32)),
        ],
        true,
    );
    ExitCode::SUCCESS
}
