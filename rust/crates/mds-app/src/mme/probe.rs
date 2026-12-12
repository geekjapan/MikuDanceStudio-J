//! The post-draw parameter snapshot of `src/tools/mme_probe.cpp`.

use super::{effect_file, Mme};
use mds_mme::fx::{Data, TYPE_BOOL, TYPE_FLOAT};
use mds_mme::plan::fmt_g;
use std::io::{self, Write};

/// C++ compares the PMM directory case-insensitively and only strips a complete prefix.
fn relative(path: &str, directory: &str) -> String {
    let path = path.replace('\\', "/");
    if !directory.is_empty() {
        if let Some(prefix) = path.get(..directory.len()) {
            if prefix.eq_ignore_ascii_case(directory) {
                if let Some(tail) = path[directory.len()..].strip_prefix('/') {
                    return tail.to_owned();
                }
            }
        }
    }
    path
}

impl Mme {
    pub(crate) fn write_probe(
        &self,
        out: &mut impl Write,
        frame: u32,
        seconds: f32,
    ) -> io::Result<()> {
        writeln!(
            out,
            "mds-mme-probe 1\nframe {frame} {}",
            fmt_g(f64::from(seconds), 9)
        )?;
        let rt = self.runtime.borrow();
        let mut effects: Vec<_> = rt.iter().flat_map(|r| r.host.effects()).collect();
        let directory = self.dir.to_string_lossy().replace('\\', "/");
        let directory = directory.trim_end_matches('/');
        for ((_, _, object), assignment) in self.objects.iter().zip(&self.assignments) {
            let file = effect_file(&self.dir, &assignment.effect);
            let sas = effects
                .iter()
                .find(|e| e.file == file)
                .map(|e| &e.effect.sas);
            let class = sas.map_or(0, |s| s.script_class);
            let render = sas
                .filter(|s| s.script_class != 0)
                .map_or(0, |s| s.script_order);
            let path = if assignment.effect.is_empty() {
                "-".to_owned()
            } else {
                relative(&file.to_string_lossy(), directory)
            };
            writeln!(
                out,
                "object {} effect {path} class {class} render {render} shown {}",
                relative(object, directory),
                u8::from(assignment.shown)
            )?;
        }
        effects.sort_by_cached_key(|e| e.file.to_string_lossy().to_ascii_lowercase());
        for entry in effects {
            let effect = &entry.effect;
            let sas = &effect.sas;
            writeln!(
                out,
                "effect {} class {} order {} errors {}",
                relative(&entry.file.to_string_lossy(), directory),
                sas.script_class,
                sas.script_order,
                u8::from(sas.has_errors || sas.run_failed)
            )?;
            for (param, values) in sas.fx.params.iter().zip(&effect.values) {
                let d = param.desc;
                if !d.is_numeric() {
                    continue;
                }
                let semantic = if param.semantic.is_empty() {
                    "-"
                } else {
                    &param.semantic
                };
                write!(
                    out,
                    "param {} {semantic} {} {} {}x{}x{}",
                    param.name, d.class, d.ty, d.rows, d.columns, d.elements
                )?;
                for (i, &v) in values.iter().enumerate() {
                    match d.ty {
                        TYPE_FLOAT => write!(out, " {}", fmt_g(f64::from(v), 9))?,
                        TYPE_BOOL => write!(out, " {}", u8::from(v != 0.0))?,
                        _ => {
                            // The shader registers use f32. Preserve an untouched D3DX integer
                            // initializer above 2^24 when taking its integer view.
                            let value = match &param.data {
                                Data::Nums(n) if n.get(i).is_some_and(|old| old.float() == v) => {
                                    n[i].int()
                                }
                                _ => v as i32,
                            };
                            write!(out, " {value}")?;
                        }
                    }
                }
                writeln!(out)?;
            }
        }
        Ok(())
    }
}
