//! The diagnostic mesh dump runs without a device. Match the native argument
//! validation before writing anything, including when a later input is missing.
use super::paths;
use crate::file;
use mds_accessory::mesh::dump;
use std::io::Write;
use std::path::Path;

pub fn run_mesh(args: &[String]) -> Result<(), String> {
    let usage = "usage: mds-app --mds-mesh-dump <pmm> <out-dir> <file>...";
    let [pmm, out, files @ ..] = args else {
        return Err(usage.into());
    };
    if !pmm.to_ascii_lowercase().ends_with(".pmm")
        || out.is_empty()
        || files.is_empty()
        || files.iter().any(String::is_empty)
    {
        return Err(usage.into());
    }
    let (pmm, out) = paths::prepare(Path::new(pmm), Path::new(out), paths::Output::Meshes)?;
    let mut jobs = Vec::with_capacity(files.len());
    for name in files {
        let path = paths::input(Path::new(name))?;
        let target = paths::mesh_name(&out, &path)?;
        jobs.push((path, target));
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
