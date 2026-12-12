//! ケースごとにスキニング後の頂点・材質を出力する。
#[path = "support/cases.rs"]
mod cases;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [dir, file] = args.as_slice() else {
        eprintln!("usage: skin_check <fixture dir> <case file>");
        return ExitCode::FAILURE;
    };
    let result = std::fs::read(file)
        .map_err(|e| format!("{}: {e}", file.to_string_lossy()))
        .and_then(|input| cases::run(Path::new(dir), &input))
        .and_then(|report| {
            io::stdout()
                .lock()
                .write_all(&report)
                .map_err(|e| e.to_string())
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("skin_check: {e}");
            ExitCode::FAILURE
        }
    }
}
