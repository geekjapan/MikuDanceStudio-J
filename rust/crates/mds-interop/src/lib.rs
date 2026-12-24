//! MMD と他の制作環境の間の変換。内部の姿勢は MMD 座標、時刻は 30 fps。
//! [`convert`] が変換し、[`run`] はその CLI。
use anyhow::{bail, ensure, Context, Result};
use glam::{Mat4, Quat, Vec3};
use mds_formats::{
    path,
    pmx::*,
    text::{FixedSjis, PmxText, Sjis},
    vmd::{BoneKey, MorphKey, Vmd},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
};
mod bvh;
mod camera;
mod container;
mod convert;
mod export;
mod import;
mod motion;
mod recording;
mod reduce;
mod texture;
mod vrm;
mod watch;
pub use convert::{
    convert, misfits, Bake, Converted, Counts, Files, Reduction, Request, Scene, Tracks,
};
use convert::{perform, Late};
use motion::*;
use watch::{aside, check, part, step, tell, PIECE};
pub use watch::{Note, Watch};
const HELP: &str = concat!(
    "mds-interop INPUT OUTPUT [--motion FILE.vmd] [--model FILE.pmx] ",
    "[--original FILE.vmd|FILE.pmx] [--scale 0.08] [--png-depth 8] ",
    "[--bake FILE.pmm --end FRAME [--settle-steps COUNT | --recording FILE.timed]] ",
    "[--author NAME] [--clip INDEX] [--rig fk] [--frames FIRST-LAST] [--tracks model|camera] ",
    "[--position-mm MM --rotation-deg DEG] [--bone-keys MAX] [--keep-frames FIRST-LAST] [--joint-weight WEIGHT] [--joint-mm MM] [--interpolation linear|bezier]"
);
fn fingerprint(data: &[u8]) -> Result<String> {
    let mut hash = Sha256::new();
    for piece in data.chunks(PIECE) {
        check()?;
        hash.update(piece);
    }
    let hash = hash.finalize();
    Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
}

fn directory(p: &Path) -> &Path {
    p.parent()
        .filter(|v| !v.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

fn suffix(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
/// 入力が上限を超えた。
#[derive(Debug)]
pub struct Excess(String);
impl std::fmt::Display for Excess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Excess {}
fn excess(message: impl Into<String>) -> Excess {
    Excess(message.into())
}
/// 読取りを許可されていない場所なら、ファイルがあるかどうかも答えない。
fn permitted(p: &Path) -> io::Result<()> {
    match path::Access::current().holds(p) {
        Ok(()) => Ok(()),
        Err(_) => path::open(p).map(drop),
    }
}
fn size(p: &Path) -> io::Result<u64> {
    permitted(p)?;
    Ok(fs::metadata(p)?.len())
}
fn real(p: &Path) -> io::Result<PathBuf> {
    permitted(p)?;
    p.canonicalize()
}
fn load(p: &Path) -> Result<Vec<u8>> {
    let fits = |size: usize| {
        ensure!(size <= 512 << 20, excess("512 MiB を超えるファイルです"));
        Ok(size)
    };
    let name = || p.display().to_string();
    let mut data = Vec::with_capacity(fits(size(p)? as usize)?);
    let file = path::open(p).with_context(name)?;
    let piece = || (&file).take(PIECE as u64);
    while piece().read_to_end(&mut data).with_context(name)? > 0 {
        fits(data.len())?;
        check()?;
    }
    Ok(data)
}
fn save(p: &Path, b: &[u8]) -> Result<()> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .with_context(|| format!("{} を新規作成できません", p.display()))?;
    if let Err(e) = f.write_all(b) {
        drop(f);
        let _ = fs::remove_file(p);
        return Err(e.into());
    }
    Ok(())
}
fn text(s: &str) -> PmxText {
    PmxText {
        text: s.into(),
        raw: s.encode_utf16().flat_map(u16::to_le_bytes).collect(),
    }
}
fn reflect(v: Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, -v.z)
}
fn mirror(q: Quat) -> Quat {
    Quat::from_xyzw(-q.x, -q.y, q.z, q.w)
}
fn norm(q: Quat) -> Result<Quat> {
    ensure!(
        q.is_finite() && q.length_squared() > 1e-12 && q.length_squared().is_finite(),
        "無効な回転"
    );
    Ok(q.normalize())
}
fn parent_pos(m: &Pmx, b: &Bone) -> Vec3 {
    m.bones
        .get(b.parent as usize)
        .map_or(Vec3::ZERO, |p| p.position.into())
}
// PMX の BDEF1 はウェイトを省略し、BDEF2 と SDEF は最初の値だけを記録する。
fn skin_weights(v: &Vertex) -> [f32; 4] {
    match v.weight_kind {
        0 => [1., 0., 0., 0.],
        1 | 3 => [v.weights[0], 1. - v.weights[0], 0., 0.],
        _ => v.weights,
    }
}

fn verify(m: &Pmx) -> Result<()> {
    ensure!(
        !m.bones.is_empty() && m.bones.len() <= 65535,
        "ボーン数が範囲外です"
    );
    let mut done = vec![false; m.bones.len()];
    let mut names = HashSet::new();
    for (i, b) in m.bones.iter().enumerate() {
        ensure!(b.position.iter().all(|x| x.is_finite()), "不正なボーン位置");
        ensure!(names.insert(&b.name.text), "重複ボーン名 {}", b.name.text);
        let mut j = i;
        let mut path = Vec::new();
        while !done[j] {
            ensure!(
                path.len() < 512 && !path.contains(&j),
                "ボーンの循環または階層が深すぎます"
            );
            path.push(j);
            let p = m.bones[j].parent;
            if p == -1 {
                break;
            }
            j = p as usize;
            ensure!(j < done.len(), "不正な親ボーン")
        }
        for k in path {
            done[k] = true
        }
    }
    Ok(())
}
pub fn run(args: &[String]) -> Result<()> {
    if args == ["--help"] {
        println!("{HELP}");
        return Ok(());
    }
    ensure!(args.len() >= 2 && args.len().is_multiple_of(2), "{HELP}");
    let src = Path::new(&args[0]);
    let dst = Path::new(&args[1]);
    ensure!(!dst.exists(), "既存の出力は上書きしません");
    let mut opts = HashMap::new();
    for pair in args[2..].chunks_exact(2) {
        let k = pair[0].as_str();
        ensure!(
            matches!(
                k,
                "--motion"
                    | "--model"
                    | "--original"
                    | "--png-depth"
                    | "--scale"
                    | "--bake"
                    | "--end"
                    | "--settle-steps"
                    | "--recording"
                    | "--frames"
                    | "--tracks"
                    | "--rig"
                    | "--position-mm"
                    | "--rotation-deg"
                    | "--bone-keys"
                    | "--keep-frames"
                    | "--joint-weight"
                    | "--joint-mm"
                    | "--interpolation"
                    | "--author"
                    | "--clip"
            ) && opts.insert(k, pair[1].as_str()).is_none(),
            "{HELP}"
        );
    }
    let get = |k: &str| opts.get(k).copied();
    let scale = get("--scale").unwrap_or("0.08").parse::<f32>()?;
    ensure!(
        scale.is_finite() && (1e-6..=1000.).contains(&scale),
        "不正な倍率"
    );
    let data = load(src)?;
    if suffix(src) == "pmx" && suffix(dst) == "pmx" {
        ensure!(
            get("--png-depth").is_some() && opts.len() == 1,
            "PMX から PMX への変換は --png-depth 8 専用です"
        );
    }
    if let Some(key) = misfits(src, dst, &opts).first() {
        bail!("この変換には {key} を指定できません");
    }
    let mut late = Late::default();
    let request = Request {
        input: src.into(),
        output: dst.into(),
        scale,
        model: get("--model").map(Into::into),
        motion: get("--motion").map(Into::into),
        original: get("--original").map(Into::into),
        author: get("--author").map(Into::into),
        reduction: reduction(&get, scale)?,
        fk: get("--rig").is_some(),
        png8: get("--png-depth").is_some(),
        bake: get("--bake").map(|scene| {
            let (end, settle) = bake_range(&get).unwrap_or_else(|e| {
                late.bake = Some(e);
                (0, 0)
            });
            Bake {
                scene: Scene::File(scene.into()),
                end,
                settle,
                recording: get("--recording").map(Into::into),
            }
        }),
        clip: get("--clip").unwrap_or("0").parse().unwrap_or_else(|e| {
            late.clip = Some(anyhow::Error::from(e));
            0
        }),
        frames: get("--frames").and_then(|frames| {
            let range = frame_range(frames);
            range.map_err(|e| late.frames = Some(e)).ok()
        }),
        tracks: match get("--tracks") {
            None => None,
            Some("camera") => Some(Tracks::Camera),
            Some("model") => Some(Tracks::Model),
            Some(_) => {
                let message = "--tracks には model または camera を指定してください";
                late.tracks = Some(anyhow::Error::msg(message));
                None
            }
        },
    };
    for (path, bytes) in perform(&request, data, late)?.files {
        save(&path, &bytes)?;
    }
    Ok(())
}

fn bake_range<'a>(get: &impl Fn(&str) -> Option<&'a str>) -> Result<(u32, u32)> {
    ensure!(
        get("--recording").is_none() || get("--settle-steps").is_none(),
        "記録済みの姿勢には --settle-steps を指定できません"
    );
    let end = get("--end").context("--end が必要です")?.parse()?;
    Ok((end, get("--settle-steps").unwrap_or("0").parse()?))
}

fn frame_range(frames: &str) -> Result<(u32, u32)> {
    let (first, last) = frames
        .split_once('-')
        .context("--frames には 開始-終了 を指定してください")?;
    Ok((first.parse()?, last.parse()?))
}

fn reduction<'a>(get: &impl Fn(&str) -> Option<&'a str>, scale: f32) -> Result<Reduction> {
    let tolerance = match (get("--position-mm"), get("--rotation-deg")) {
        (None, None) => None,
        (Some(mm), Some(deg)) => Some(reduce::Tolerance::new(mm.parse()?, deg.parse()?, scale)?),
        _ => bail!("--position-mm と --rotation-deg は両方指定してください"),
    };
    let budget = get("--bone-keys").map(str::parse::<usize>).transpose()?;
    if get("--joint-mm").is_some() || get("--joint-weight").is_some() {
        ensure!(
            budget.is_some() && tolerance.is_some(),
            "--joint-mm と --joint-weight の使用には --bone-keys、--position-mm、--rotation-deg が必要です"
        );
    }
    let tolerance = match (tolerance, get("--joint-mm")) {
        (Some(tol), Some(mm)) => Some(tol.with_joints(mm.parse()?, scale)?),
        _ => tolerance,
    };
    let tolerance = match (tolerance, get("--interpolation")) {
        (_, None) => tolerance,
        (Some(mut tol), Some(mode @ ("linear" | "bezier"))) if budget.is_some() => {
            tol.bezier = mode == "bezier";
            Some(tol)
        }
        _ => bail!(
            "--interpolation は --bone-keys、--position-mm、--rotation-deg とともに linear または bezier で指定してください"
        ),
    };
    let tolerance = match (tolerance, get("--keep-frames")) {
        (_, None) => tolerance,
        (Some(tol), Some(range)) if budget.is_some() => Some(tol.with_kept_frames(range)?),
        _ => bail!("--keep-frames には --bone-keys、--position-mm、--rotation-deg が必要です"),
    };
    let joint_weight = if let Some(value) = get("--joint-weight") {
        let weight: f32 = value.parse()?;
        ensure!(
            weight.is_finite() && weight >= 0.,
            "--joint-weight は 0 以上の有限値を指定してください"
        );
        weight
    } else {
        0.
    };
    if let Some(n) = budget {
        ensure!(
            (1..=600000).contains(&n),
            "--bone-keys は 1〜600000 で指定してください"
        );
    }
    Ok(Reduction {
        tolerance,
        budget,
        joint_weight,
    })
}

#[cfg(test)]
mod tests;
