//! MMD と他の制作環境の間の変換。内部の姿勢は MMD 座標、時刻は 30 fps。
use anyhow::{bail, ensure, Context, Result};
use glam::{Mat4, Quat, Vec3};
use mds_formats::{
    pmx::*,
    text::{FixedSjis, PmxText, Sjis},
    vmd::{BoneKey, MorphKey, Vmd},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::Write,
    path::Path,
};
mod bvh;
mod camera;
mod container;
mod export;
mod import;
mod motion;
mod recording;
mod reduce;
mod texture;
mod vrm;
use import::Contents;
use motion::*;
const HELP: &str = concat!(
    "mds-interop INPUT OUTPUT [--motion FILE.vmd] [--model FILE.pmx] ",
    "[--original FILE.vmd|FILE.pmx] [--scale 0.08] [--png-depth 8] ",
    "[--bake FILE.pmm --end FRAME [--settle-steps COUNT | --recording FILE.timed]] ",
    "[--author NAME] [--clip INDEX] [--rig fk] [--frames FIRST-LAST] [--tracks model|camera] ",
    "[--position-mm MM --rotation-deg DEG] [--bone-keys MAX] [--keep-frames FIRST-LAST] [--joint-weight WEIGHT] [--joint-mm MM] [--interpolation linear|bezier]"
);
fn fingerprint(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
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
fn load(p: &Path) -> Result<Vec<u8>> {
    ensure!(
        fs::metadata(p)?.len() <= 512 << 20,
        "512 MiB を超えるファイルです"
    );
    fs::read(p).with_context(|| p.display().to_string())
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
    let mut data = load(src)?;
    let a = suffix(src);
    let b = suffix(dst);
    let png8 = get("--png-depth").is_some();
    if a == "pmx" && b == "pmx" {
        ensure!(
            png8 && opts.len() == 1,
            "PMX から PMX への変換は --png-depth 8 専用です"
        );
    }
    for &key in opts.keys() {
        let valid = match key {
            "--motion" => a == "pmx" && b != "vrm",
            "--model" => a == "vmd",
            "--original" => b == "vmd" || b == "pmx",
            "--png-depth" => b == "pmx" && get(key) == Some("8"),
            "--author" => b == "vrm",
            "--bake" => a == "pmx" && b != "vrm",
            "--end" | "--settle-steps" | "--recording" => get("--bake").is_some(),
            "--clip" => a != "bvh" && b == "vmd",
            "--rig" => b == "pmx" && get("--original").is_some() && get("--rig") == Some("fk"),
            "--bone-keys" | "--keep-frames" => {
                matches!(a.as_str(), "glb" | "gltf" | "vrm")
                    && b == "vmd"
                    && get("--original").is_none()
                    && get("--tracks") != Some("camera")
            }
            "--frames" | "--tracks" | "--position-mm" | "--rotation-deg" => {
                b == "vmd" && get("--original").is_none()
            }
            _ => true,
        };
        ensure!(valid, "この変換には {key} を指定できません");
    }
    let reduction = match (get("--position-mm"), get("--rotation-deg")) {
        (None, None) => None,
        (Some(mm), Some(deg)) => Some(reduce::Tolerance::new(mm.parse()?, deg.parse()?, scale)?),
        _ => bail!("--position-mm と --rotation-deg は両方指定してください"),
    };
    let budget = get("--bone-keys").map(str::parse::<usize>).transpose()?;
    if get("--joint-mm").is_some() || get("--joint-weight").is_some() {
        ensure!(
            budget.is_some() && reduction.is_some(),
            "--joint-mm と --joint-weight の使用には --bone-keys、--position-mm、--rotation-deg が必要です"
        );
    }
    let reduction = match (reduction, get("--joint-mm")) {
        (Some(tol), Some(mm)) => Some(tol.with_joints(mm.parse()?, scale)?),
        _ => reduction,
    };
    let reduction = match (reduction, get("--interpolation")) {
        (_, None) => reduction,
        (Some(mut tol), Some(mode @ ("linear" | "bezier"))) if budget.is_some() => {
            tol.bezier = mode == "bezier";
            Some(tol)
        }
        _ => bail!(
            "--interpolation は --bone-keys、--position-mm、--rotation-deg とともに linear または bezier で指定してください"
        ),
    };
    let reduction = match (reduction, get("--keep-frames")) {
        (_, None) => reduction,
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
    let write_vmd = |mut motion: Motion, skin: Option<&Pmx>| -> Result<_> {
        if let Some(frames) = get("--frames") {
            let (first, last) = frames
                .split_once('-')
                .context("--frames には 開始-終了 を指定してください")?;
            motion.trim(first.parse()?, last.parse()?)?;
        }
        match get("--tracks") {
            Some("camera") => {
                ensure!(
                    reduction.is_none(),
                    "カメラのみの出力にはボーンの許容差を指定できません"
                );
                ensure!(!motion.camera.is_empty(), "カメラのトラックがありません");
                motion.bones.clear();
                motion.morphs.clear();
            }
            Some("model") => {
                ensure!(
                    !motion.bones.is_empty() || !motion.morphs.is_empty(),
                    "モデルのトラックがありません"
                );
                motion.camera.clear();
                motion.camera_controls = None;
            }
            Some(_) => bail!("--tracks には model または camera を指定してください"),
            None => {}
        }
        if let Some(n) = budget {
            let model = skin.context("スキンが必要です")?;
            let curves = if let Some(tolerance) = reduction {
                reduce::constrained::fit(&mut motion, model, n, tolerance, joint_weight)?
            } else {
                reduce::fit(&mut motion, model, n)?;
                Default::default()
            };
            return motion::encode_reduced(motion, curves);
        }
        to_vmd(motion, get("--original"), reduction)
    };
    if a == "gltf" {
        data = container::pack(src, &data)?;
    }

    let read_pmx = |bytes: &[u8]| -> Result<Pmx> {
        let m = Pmx::read(bytes)?;
        verify(&m)?;
        Ok(m)
    };
    let out = match (a.as_str(), b.as_str()) {
        ("pmx", "pmx") => {
            ensure!(
                directory(src).canonicalize()? == directory(dst).canonicalize()?,
                "相対テクスチャ維持のため元PMXと同じフォルダに保存してください"
            );
            texture::pmx(read_pmx(&data)?, dst, None, true)?
        }
        ("pmx" | "vmd", "glb" | "gltf" | "vrm" | "bvh") => {
            let model = if a == "pmx" {
                src
            } else {
                Path::new(get("--model").context("VMDには --model が必要です")?)
            };
            let m = if a == "pmx" {
                read_pmx(&data)?
            } else {
                read_pmx(&load(model)?)?
            };
            let v = if a == "vmd" {
                Some(Vmd::read(&data)?)
            } else {
                get("--motion")
                    .map(|p| -> Result<_> { Ok(Vmd::read(&load(Path::new(p))?)?) })
                    .transpose()?
            };
            let mut motion = if let Some(scene) = get("--bake") {
                ensure!(v.is_none(), "--bake と VMD は同時指定できません");
                ensure!(
                    get("--recording").is_none() || get("--settle-steps").is_none(),
                    "記録済みの姿勢には --settle-steps を指定できません"
                );
                bake(
                    &m,
                    Path::new(scene),
                    get("--end").context("--end が必要です")?.parse()?,
                    get("--settle-steps").unwrap_or("0").parse()?,
                    get("--recording").map(Path::new),
                    b != "bvh",
                )?
            } else if let Some(v) = &v {
                from_vmd(&m, v)?
            } else {
                Motion::default()
            };
            if let Some(v) = v {
                if matches!(b.as_str(), "glb" | "gltf") {
                    motion.camera = camera::sample(&v)?;
                    motion.camera_controls = camera::controls(&v)?;
                } else if v.cameras.as_ref().is_some_and(|x| !x.is_empty()) {
                    ensure!(
                        !motion.bones.is_empty() || !motion.morphs.is_empty(),
                        "カメラの交換には GLB または glTF が必要です"
                    );
                    eprintln!("{} はカメラを収録しません", b);
                }
                motion.source = Some(fingerprint(&v.write()?));
            }
            if b == "bvh" {
                bvh::encode(&m, &motion, scale)?
            } else {
                let author = if b == "vrm" {
                    ensure!(
                        motion.bones.is_empty() && motion.morphs.is_empty(),
                        "VRM はモデル専用です"
                    );
                    Some(get("--author").context("VRMには --author が必要です")?)
                } else {
                    None
                };
                export::encode(&m, &motion, directory(model), scale, author)?
            }
        }
        ("glb" | "gltf" | "vrm", "pmx" | "vmd") => {
            let (model, motion, extras) = import::decode(
                &data,
                scale,
                get("--clip").unwrap_or("0").parse()?,
                if b == "pmx" {
                    Contents::Geometry
                } else if budget.is_some() {
                    Contents::SkinnedAnimation
                } else {
                    Contents::Animation
                },
                a == "vrm",
            )?;
            if b == "pmx" {
                if let Some(path) = get("--original") {
                    let path = Path::new(path);
                    let original = read_pmx(&load(path)?)?;
                    ensure!(
                        original.textures.is_empty()
                            || directory(path).canonicalize()? == directory(dst).canonicalize()?,
                        "相対テクスチャ維持のため元PMXと同じフォルダに保存してください"
                    );
                    let mut restored =
                        import::restore(original, &model, motion.source, &extras.source_ids)?;
                    if get("--rig") == Some("fk") {
                        import::replay_rig(&mut restored)?;
                    }
                    return save(dst, &texture::pmx(restored, dst, None, png8)?);
                }
                let sdef = model.vertices.iter().filter(|v| v.weight_kind == 3).count();
                eprintln!(
                    "新規PMXに SDEF {sdef} 頂点を復元。元のIK・物理・特殊材質は復元されません"
                );
                texture::pmx(model, dst, Some(extras.images), png8)?
            } else {
                write_vmd(motion, Some(&model))?
            }
        }
        ("bvh", "vmd") => write_vmd(bvh::decode(std::str::from_utf8(&data)?, scale)?, None)?,
        _ => bail!("{HELP}"),
    };
    if b == "gltf" {
        return save(dst, &container::unpack(&out)?);
    }
    save(dst, &out)
}

#[cfg(test)]
mod tests;
