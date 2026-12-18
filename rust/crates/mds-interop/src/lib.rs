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
mod container;
mod export;
mod import;
mod motion;
mod vrm;
use motion::*;
const HELP:&str="mds-interop INPUT OUTPUT [--motion FILE.vmd] [--model FILE.pmx] [--original FILE.vmd|FILE.pmx] [--scale 0.08] [--bake FILE.pmm --end FRAME] [--author NAME] [--clip INDEX]";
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
                    | "--scale"
                    | "--bake"
                    | "--end"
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
    for &key in opts.keys() {
        let valid = match key {
            "--motion" => a == "pmx" && b != "vrm",
            "--model" => a == "vmd",
            "--original" => b == "vmd" || b == "pmx",
            "--author" => b == "vrm",
            "--bake" => a == "pmx" && b != "vrm",
            "--end" => get("--bake").is_some(),
            "--clip" => a != "bvh" && b == "vmd",
            _ => true,
        };
        ensure!(valid, "この変換には {key} を指定できません");
    }
    if a == "gltf" {
        data = container::pack(src, &data)?;
    }

    let read_pmx = |bytes: &[u8]| -> Result<Pmx> {
        let m = Pmx::read(bytes)?;
        verify(&m)?;
        Ok(m)
    };
    let out = match (a.as_str(), b.as_str()) {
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
                bake(
                    &m,
                    Path::new(scene),
                    get("--end").context("--end が必要です")?.parse()?,
                )?
            } else if let Some(v) = &v {
                from_vmd(&m, v)?
            } else {
                Motion::default()
            };
            if let Some(v) = v {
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
            let (model, motion, images) = import::decode(
                &data,
                scale,
                get("--clip").unwrap_or("0").parse()?,
                b == "pmx",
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
                    let restored = import::restore(original, &model, motion.source)?;
                    return save(dst, &restored.write()?);
                }
                eprintln!(
                    "新規PMXはBDEFと頂点モーフを使用。元のIK・物理・特殊材質は復元されません"
                );
                let bytes = model.write()?;
                for (name, buf) in images {
                    let p = dst.with_file_name(name);
                    if p.exists() {
                        ensure!(load(&p)? == buf, "テクスチャ名が衝突しました")
                    } else {
                        save(&p, &buf)?
                    }
                }
                bytes
            } else {
                to_vmd(motion, get("--original"))?
            }
        }
        ("bvh", "vmd") => to_vmd(
            bvh::decode(std::str::from_utf8(&data)?, scale)?,
            get("--original"),
        )?,
        _ => bail!("{HELP}"),
    };
    if b == "gltf" {
        return save(dst, &container::unpack(&out)?);
    }
    save(dst, &out)
}

#[cfg(test)]
mod tests;
