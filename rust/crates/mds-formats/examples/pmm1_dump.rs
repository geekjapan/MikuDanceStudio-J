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
        // Unix may store the PMM's original CP932 bytes as the file name.
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let raw = path.raw.split(|&b| b == 0).next()?;
            if let Ok(data) = fs::read(dir.join(std::ffi::OsStr::from_bytes(raw))) {
                return Pmd::read(&data).ok();
            }
        }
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

#[cfg(target_os = "linux")]
#[test]
fn original_cp932_and_decoded_utf8_model_paths_load() {
    use std::os::unix::ffi::OsStrExt;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/pmm1");
    let dir = std::env::temp_dir().join(format!("pmm1-path-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut pmm = fs::read(fixtures.join("v1_rig.pmm")).unwrap();
    let at = pmm.windows(8).position(|w| w == b"rig3.pmd").unwrap();
    let bytes = b"\x90\x6c\x8c\x60.pmd";
    pmm[at..at + 8].copy_from_slice(bytes);
    fs::write(dir.join("test.pmm"), pmm).unwrap();
    let raw = dir.join(std::ffi::OsStr::from_bytes(bytes));
    fs::copy(fixtures.join("rig3.pmd"), &raw).unwrap();
    let loaded = read(&dir, Path::new("test.pmm")).unwrap();
    assert_eq!(loaded.models[0].path.text, "人形.pmd");
    fs::rename(raw, dir.join("人形.pmd")).unwrap();
    let utf8 = read(&dir, Path::new("test.pmm")).unwrap();
    assert_eq!(pmm1::render(&utf8), pmm1::render(&loaded));
    fs::remove_dir_all(dir).unwrap();
}
