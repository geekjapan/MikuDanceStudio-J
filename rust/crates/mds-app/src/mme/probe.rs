//! The post-draw parameter snapshot of `src/tools/mme_probe.cpp`.

use super::Mme;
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
    pub(crate) fn has_probe_effects(&self) -> bool {
        !self.initial_effects.is_empty() || self.loaded() != 0
    }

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
        let active: Vec<_> = rt.iter().flat_map(|r| r.host.effects()).collect();
        let directory = self.dir.to_string_lossy().replace('\\', "/");
        let directory = directory.trim_end_matches('/');
        for ((_, _, object), assignment) in self.objects.iter().zip(&self.assignments) {
            let file = self.assigned_file(&assignment.effect);
            let sas = active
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
                relative(&assignment.effect, directory)
            };
            writeln!(
                out,
                "object {} effect {path} class {class} render {render} shown {}",
                relative(object, directory),
                u8::from(assignment.shown)
            )?;
        }
        let mut effects: Vec<_> = self
            .initial_effects
            .iter()
            .map(|(file, sas)| (std::borrow::Cow::Borrowed(file.as_str()), sas, None))
            .chain(active.into_iter().map(|e| {
                let name = e
                    .assignment_path(&self.assignments)
                    .map(std::borrow::Cow::Borrowed)
                    .unwrap_or_else(|| e.file.to_string_lossy());
                (name, &e.effect.sas, Some(&e.effect.values))
            }))
            .collect();
        effects.sort_by_cached_key(|(file, _, _)| effect_order_key(file));
        for (file, sas, current) in effects {
            writeln!(
                out,
                "effect {} class {} order {} errors {}",
                relative(&file, directory),
                sas.script_class,
                sas.script_order,
                u8::from(sas.has_errors || sas.run_failed)
            )?;
            for (index, param) in sas.fx.params.iter().enumerate() {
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
                let initial;
                let values = if let Some(values) = current {
                    &values[index]
                } else {
                    initial = mds_mmert::bind::initial(param);
                    &initial
                };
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

fn effect_order_key(file: &str) -> Vec<u8> {
    let path = file.replace('/', "\\");
    encoding_rs::SHIFT_JIS.encode(&path).0.to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::effect_order_key;

    #[test]
    fn probe_effect_order_is_stable_ascii_folded_and_shift_jis_encoded() {
        let mut effects = ["z.fx", "a/あ.fx", "a\\B.FX", "A/b.fx", "a/Ａ.fx"];
        effects.sort_by_cached_key(|file| effect_order_key(file));
        assert_eq!(effects, ["a\\B.FX", "A/b.fx", "a/Ａ.fx", "a/あ.fx", "z.fx"]);
    }
}
