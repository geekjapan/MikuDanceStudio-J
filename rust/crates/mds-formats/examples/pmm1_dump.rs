//! PMM 0001 の読み取り結果を旧ポータブル版の形式で出力する。
#[path = "support/pmm1.rs"]
mod pmm1;

use mds_formats::{pmd::Pmd, pmm::Pmm};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

fn read(dir: &Path, name: &Path) -> Option<Pmm> {
    let bytes = fs::read(dir.join(name)).ok()?;
    if !bytes.starts_with(b"Polygon Movie maker 0001") {
        return None;
    }
    Pmm::read_with(&bytes, |_, _, path| {
        Pmd::read(&fs::read(dir.join(&path.text)).ok()?).ok()
    })
    .ok()
}

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [dir, name] = args.as_slice() else {
        eprintln!("usage: pmm1_dump <fixture dir> <scene file>");
        return 2.into();
    };
    match read(Path::new(dir), Path::new(name)) {
        Some(pmm) => {
            if let Err(e) = io::stdout().lock().write_all(&pmm1::render(&pmm)) {
                eprintln!("pmm1_dump: {e}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        None => {
            eprintln!(
                "pmm1_dump: {}: not a readable 0001 scene",
                name.to_string_lossy()
            );
            ExitCode::FAILURE
        }
    }
}
