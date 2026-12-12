//! Diagnostics written by the headless renderer. The reported device is the
//! D3D9-compatible render target emulated by mds-render, independent of the
//! physical wgpu adapter (which may not support native 8x MSAA).
use super::MME_BACKBUFFER;
use crate::file;
use mds_render::Gpu;
use std::io::Write;
use std::path::Path;

fn validate(pmm: &Path, out: &Path) -> Result<(), String> {
    let source = pmm
        .canonicalize()
        .map_err(|e| format!("{}: {e}", pmm.display()))?;
    if out.canonicalize().is_ok_and(|target| target == source) {
        return Err("input PMM and output report are the same file".into());
    }
    Ok(())
}

pub fn run_msaa_probe(args: &[String]) -> Result<(), String> {
    let usage = "usage: mds-app --mds-msaa-probe <pmm> <out>";
    let [pmm, out] = args else {
        return Err(usage.into());
    };
    if !pmm.to_ascii_lowercase().ends_with(".pmm") || out.is_empty() {
        return Err(usage.into());
    }
    let (pmm, out) = (Path::new(pmm), Path::new(out));
    validate(pmm, out)?;
    file::read(pmm)?;
    let gpu = Gpu::new()?.ok_or("no wgpu adapter")?;
    let coverage = mds_render::probe::sample_masks(&gpu)?;
    file::write_atomic(out, |writer| {
        write_coverage(writer, &coverage).map_err(|e| e.to_string())
    })
}

fn write_coverage(out: &mut impl Write, coverage: &[[u8; 64]; 64]) -> std::io::Result<()> {
    let (w, h) = MME_BACKBUFFER;
    // A8R8G8B8 = 21, D24S8 = 75. One quality level for each buffer.
    writeln!(
        out,
        "mds-msaa-probe 1\ndevice 8 0 1 1 21 75 {w} {h} 1 ffffffff\ngrid 64 5 8 0.03125"
    )?;
    // D3D9's measured sRGB resolve of a binary black/white pixel, indexed by
    // the count of samples left on. The seventh level rounds to 241 on Windows.
    const RED: [u8; 9] = [0, 99, 137, 165, 188, 207, 225, 241, 255];
    for mask in std::iter::once(u32::MAX).chain((0..8).map(|i| 1 << i)) {
        writeln!(out, "mask {mask:x}")?;
        for (b, row) in coverage.iter().enumerate() {
            write!(out, "row {b}")?;
            for bits in row {
                let n = (u32::from(*bits) & mask).count_ones();
                write!(out, " {}", RED[n as usize])?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}
