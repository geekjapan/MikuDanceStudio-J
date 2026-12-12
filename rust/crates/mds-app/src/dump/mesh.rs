//! The diagnostic mesh dump runs without a device. Match the native argument
//! validation before writing anything, including when a later input is missing.
use crate::file;
use mds_accessory::mesh::dump;
use std::io::Write;
use std::path::{absolute, Path, PathBuf};

fn full(name: &str) -> Result<PathBuf, String> {
    absolute(name).map_err(|e| format!("{name}: {e}"))
}

fn wide_len(p: &Path) -> usize {
    p.to_string_lossy().encode_utf16().count()
}

fn input(name: &str) -> Result<PathBuf, String> {
    let p = full(name)?;
    if !p.is_file() || wide_len(&p) >= 256 {
        return Err(format!("invalid mesh dump input: {name}"));
    }
    Ok(p)
}

pub fn run_mesh(args: &[String]) -> Result<(), String> {
    let usage = "usage: mds-app --mds-mesh-dump <pmm> <out-dir> <file>...";
    let [pmm, out, files @ ..] = args else {
        return Err(usage.into());
    };
    if !pmm.to_ascii_lowercase().ends_with(".pmm") || out.is_empty() || files.is_empty() {
        return Err(usage.into());
    }
    let pmm = input(pmm)?;
    let out = full(out)?;
    if !out.is_dir() {
        return Err(format!("not an output directory: {}", out.display()));
    }
    let mut jobs = Vec::with_capacity(files.len());
    for name in files {
        let path = input(name)?;
        let name = path.file_name().ok_or(usage)?;
        if wide_len(&out) + wide_len(Path::new(name)) + 10 >= 1040 {
            return Err("mesh dump output path too long".into());
        }
        let mut target = name.to_owned();
        target.push(".txt");
        jobs.push((path, out.join(target)));
    }
    super::trace::read_project(&pmm)?;
    for (path, target) in jobs {
        let text = dump::describe(&path).map_err(|e| e.to_string())?;
        file::write_atomic(&target, |writer| {
            writer.write_all(text.as_bytes()).map_err(|e| e.to_string())
        })?;
    }
    Ok(())
}
