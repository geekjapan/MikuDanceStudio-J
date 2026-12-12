//! ケースごとにスキニング後の頂点・材質を出力する。
#[path = "support/cases.rs"]
mod cases;

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [dir, file] = args.as_slice() else {
        eprintln!("usage: skin_check <fixture dir> <case file>");
        return ExitCode::FAILURE;
    };
    let result = std::fs::read_to_string(file)
        .map_err(|e| format!("{}: {e}", file.to_string_lossy()))
        .and_then(|text| cases::run(Path::new(dir), &text));
    match result {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("skin_check: {e}");
            ExitCode::FAILURE
        }
    }
}
