//! 旧 mds_scene_cli の --trace。評価前にモデルを解決し、出力 PMM には触れない。
mod common;

use mds_formats::{pmd::Pmd, pmm::Pmm, pmx::Pmx};
use std::collections::HashMap;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

struct Request {
    input: PathBuf,
    trace: PathBuf,
    frames: u32,
    roots: Vec<PathBuf>,
    models: HashMap<u8, PathBuf>,
}

fn number(text: &str) -> Option<u32> {
    text.trim_start()
        .parse::<u32>()
        .ok()
        .filter(|&n| n <= i32::MAX as u32)
}

fn parse() -> Option<Request> {
    let mut args = std::env::args().skip(1);
    let input = PathBuf::from(args.next()?);
    let output = PathBuf::from(args.next()?);
    let mut roots = vec![input.parent()?.to_owned()];
    let mut models = HashMap::new();
    let (mut frames, mut trace) = (None, None);
    while let Some(key) = args.next() {
        let value = args.next()?;
        match key.as_str() {
            "--root" => roots.push(PathBuf::from(value)),
            "--reselect" => {
                models.insert(
                    u8::try_from(number(&value)?).ok()?,
                    PathBuf::from(args.next()?),
                );
            }
            "--trace" if !value.is_empty() => trace = Some(PathBuf::from(value)),
            "--frames" => frames = Some(number(&value)?),
            "--frame" => {
                number(&value)?;
            }
            "--seconds" => {
                value
                    .trim_start()
                    .parse::<f32>()
                    .ok()
                    .filter(|s| s.is_finite() && *s >= 0.)?;
            }
            _ => return None,
        }
    }
    let trace = trace?;
    if common::same_file(&input, &output)
        || common::same_file(&input, &trace)
        || common::same_file(&output, &trace)
    {
        return None;
    }
    Some(Request {
        input,
        trace,
        frames: frames?,
        roots,
        models,
    })
}

impl Request {
    fn resolve<T>(&self, slot: u8, raw: &[u8], parse: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
        let read = |path: &Path| parse(&std::fs::read(path).ok()?);
        if let Some(path) = self.models.get(&slot) {
            return read(path);
        }
        let raw = raw.split(|&b| b == 0).next()?;
        if raw.is_empty() || !raw.iter().all(|b| (32..127).contains(b)) {
            return None;
        }
        let name = std::str::from_utf8(raw).ok()?;
        self.roots.iter().find_map(|dir| read(&dir.join(name)))
    }

    fn load(&self) -> Option<Pmm> {
        let data = std::fs::read(&self.input).ok()?;
        let mut resolved_v1 = false;
        let scene = Pmm::read_with(&data, |slot, _, path| {
            resolved_v1 = true;
            self.resolve(slot, &path.raw, |bytes| Pmd::read(bytes).ok())
        })
        .ok()?;
        if scene.timeline.current_frame < 0 {
            return None;
        }
        if !resolved_v1 {
            for model in &scene.models {
                if self
                    .resolve(model.slot, &model.path.raw, |bytes| {
                        (Pmd::read(bytes).is_ok() || Pmx::read(bytes).is_ok()).then_some(())
                    })
                    .is_none()
                {
                    eprintln!("missing model slot={} path={}", model.slot, model.path.text);
                    return None;
                }
            }
        }
        Some(scene)
    }
}

fn main() -> ExitCode {
    let Some(request) = parse() else {
        eprintln!("usage: mds_scene_cli input.pmm output.pmm [--root directory] [--reselect slot model] [--frame index] [--seconds elapsed] --trace file --frames count");
        return ExitCode::from(2);
    };
    let Some(scene) = request.load() else {
        eprintln!("scene load failed");
        return ExitCode::from(3);
    };
    match common::write_file(&request.trace, |file| {
        let mut buf = BufWriter::new(file);
        mds_scene::trace::write_scene_trace(&mut buf, &scene, request.frames)?;
        Ok(buf.flush()?)
    }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => {
            eprintln!("trace failed");
            ExitCode::from(7)
        }
    }
}
