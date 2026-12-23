//! `file.inspect`.

use super::{comment, file_fault, file_name, op, Fail, Op, Reading, View};
use crate::agent::handles::fail;
use crate::agent::values::real;
use crate::scene::{read_model, resolve};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::error::Code;
use mds_agent::spec::ReadPath;
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::path::is_file;
use mds_formats::pmd::Pmd;
use mds_formats::pmm::Pmm;
use mds_formats::pmx::Pmx;
use mds_formats::vmd::Vmd;
use mds_formats::vpd::Vpd;
use mds_formats::{detect, Kind};
use mds_media::movie::Movie;
use mds_media::{picture, wav};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

pub(super) const OPS: &[Op] = &[op::<FileInspect>()];

args! {
    /// 素材ファイルを読み込まずに、種類、名前、数、範囲を調べる
    pub struct FileInspect {
        /// 調べるファイル
        path: ReadPath,
        /// ボーンとモーフの名前も返す
        names: bool = false,
        /// モデルのコメントも返す
        comment: bool = false,
        /// 1 回に返す名前の数
        limit: Int<1, 500> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

/// What each kind of file fills in.
#[derive(Default)]
struct About {
    out: Map<String, Value>,
    comment: Option<String>,
    bones: Vec<String>,
    morphs: Vec<String>,
}
impl About {
    fn set(&mut self, key: &str, value: impl Into<Value>) {
        self.out.insert(key.into(), value.into());
    }
    fn counts<const N: usize>(&mut self, counts: [(&str, usize); N]) {
        let counts = counts.map(|(name, count)| (name.to_owned(), json!(count)));
        self.set("counts", Map::from_iter(counts));
    }
    /// The English name, if there is one.
    fn english(&mut self, name: &str) {
        if !name.is_empty() {
            self.set("name_en", name);
        }
    }
}

impl Reading for FileInspect {
    const NAME: &'static str = "file.inspect";
    const RETURNS: &'static str = "{kind:pmm|pmd|pmx|vmd|vpd|wav|avi|picture|gltf|vrm|bvh|unknown, bytes:int, sha256:str, name?:str, name_en?:str, counts?:FileCounts, last_frame?:int, content?:model|camera, models?:[{slot:int,name:str,file:str,exists:bool}], clips?:[{clip:int,name:str,frames:int}], wave?:{seconds:real,channels:int,sample_rate:int,bits:int,usable:bool}, size?:[int,int], names?:{bones:[str],morphs:[str]}, comment?:str, next?:str}";
    fn outputs(types: &mut Types) {
        types.insert("FileCounts", "{bones?:int, morphs?:int, bodies?:int, joints?:int, materials?:int, vertices?:int, models?:int, accessories?:int, bone_keys?:int, morph_keys?:int, display_keys?:int, camera_keys?:int, light_keys?:int, shadow_keys?:int, gravity_keys?:int}".into());
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let path = Path::new(&self.path.0);
        let data = mds_formats::path::read(path).map_err(|e| file_fault("path", path, &e))?;
        let mut about = About::default();
        let broken = |e: String| {
            let mut fault = fail(Code::UnsupportedFile, "path", "ファイルの中身を読めません");
            fault.detail = Some(e);
            fault
        };
        let kind = match detect(&data) {
            Some(Kind::Pmd) => {
                pmd(
                    &Pmd::read(&data).map_err(|e| broken(e.to_string()))?,
                    &mut about,
                );
                "pmd"
            }
            Some(Kind::Pmx) => {
                pmx(
                    &Pmx::read(&data).map_err(|e| broken(e.to_string()))?,
                    &mut about,
                );
                "pmx"
            }
            Some(Kind::Vmd) => {
                vmd(
                    &Vmd::read(&data).map_err(|e| broken(e.to_string()))?,
                    &mut about,
                );
                "vmd"
            }
            Some(Kind::Vpd) => {
                let vpd = Vpd::read(&data).map_err(|e| broken(e.to_string()))?;
                about.set("name", vpd.model_name.text);
                about.counts([("bones", vpd.bones.len())]);
                about.bones = vpd.bones.into_iter().map(|b| b.name.text).collect();
                "vpd"
            }
            Some(Kind::Pmm) => {
                pmm(view, path, &data, &mut about).map_err(broken)?;
                "pmm"
            }
            None => other(path, &data, &mut about),
        };
        let known: &[&str] = match kind {
            "picture" => &[
                "bmp", "jpg", "jpeg", "png", "gif", "tga", "dds", "sph", "spa", "tif", "tiff",
            ],
            "gltf" => &["gltf", "glb"],
            "unknown" => &[],
            kind => &[kind],
        };
        let extension = path.extension().unwrap_or_default().to_string_lossy();
        if !known.is_empty() && !known.iter().any(|e| extension.eq_ignore_ascii_case(e)) {
            let message = format!("中身は {kind} ですが、拡張子が違います");
            view.warn("WRONG_EXTENSION", &message, Some("path".into()));
        }
        let sha256 = Sha256::digest(&data);
        let sha256: String = sha256.iter().map(|b| format!("{b:02x}")).collect();
        view.bind_cursor(&sha256);
        about.set("kind", kind);
        about.set("bytes", data.len());
        about.set("sha256", sha256);
        if let Some(text) = about.comment.take().filter(|_| self.comment) {
            about.set("comment", comment(view, &text, "comment"));
        }
        let mut out = Value::from(about.out);
        if self.names {
            view.spend(&out);
            let bones = about.bones.iter().map(|name| ("bones", name));
            let morphs = about.morphs.iter().map(|name| ("morphs", name));
            let names: Vec<_> = bones.chain(morphs).collect();
            let show = |(_, name): &(&str, &String)| Ok(json!(name));
            let page = view.page(&names, self.limit, &self.cursor, show)?;
            out["names"] = json!({ "bones": [], "morphs": [] });
            for ((list, _), name) in names[page.start..].iter().zip(page.items) {
                let list = out["names"][list].as_array_mut();
                list.into_iter().for_each(|list| list.push(name.clone()));
            }
            if let Some(next) = page.next {
                out["next"] = next.into();
            }
        } else if self.cursor.is_some() {
            let message = "続きがあるのは names が true のときだけです";
            return Err(fail(Code::BadArgs, "cursor", message));
        }
        Ok(out)
    }
}

fn pmd(m: &Pmd, about: &mut About) {
    about.set("name", m.name.text.as_str());
    about.comment = Some(m.comment.text.clone());
    if let Some(e) = m.extension.as_ref().and_then(|e| e.english.as_ref()) {
        about.english(&e.name.text);
    }
    let physics = m.extension.as_ref().and_then(|e| e.physics.as_ref());
    about.counts([
        ("bones", m.bones.len()),
        ("morphs", m.morphs.len()),
        ("bodies", physics.map_or(0, |e| e.rigids.len())),
        (
            "joints",
            physics.map_or(0, |e| e.joints.as_ref().map_or(0, Vec::len)),
        ),
        ("materials", m.materials.len()),
        ("vertices", m.vertices.len()),
    ]);
    about.bones = m.bones.iter().map(|b| b.name.text.clone()).collect();
    about.morphs = m.morphs.iter().map(|m| m.name.text.clone()).collect();
}

fn pmx(m: &Pmx, about: &mut About) {
    about.set("name", m.name.text.as_str());
    about.english(&m.name_en.text);
    about.comment = Some(m.comment.text.clone());
    about.counts([
        ("bones", m.bones.len()),
        ("morphs", m.morphs.len()),
        ("bodies", m.rigids.len()),
        ("joints", m.joints.as_ref().map_or(0, Vec::len)),
        ("materials", m.materials.len()),
        ("vertices", m.vertices.len()),
    ]);
    about.bones = m.bones.iter().map(|b| b.name.text.clone()).collect();
    about.morphs = m.morphs.iter().map(|m| m.name.text.clone()).collect();
}

fn vmd(m: &Vmd, about: &mut About) {
    let (cameras, lights) = (m.cameras.as_deref(), m.lights.as_deref());
    let (shadows, ik) = (m.shadows.as_deref(), m.ik.as_deref());
    about.set("name", m.model_name.text.as_str());
    about.counts([
        ("bone_keys", m.bones.len()),
        ("morph_keys", m.morphs.len()),
        ("display_keys", ik.map_or(0, <[_]>::len)),
        ("camera_keys", cameras.map_or(0, <[_]>::len)),
        ("light_keys", lights.map_or(0, <[_]>::len)),
        ("shadow_keys", shadows.map_or(0, <[_]>::len)),
    ]);
    let of_model = m.bones.iter().map(|k| k.frame);
    let of_model = of_model
        .chain(m.morphs.iter().map(|k| k.frame))
        .chain(ik.iter().copied().flatten().map(|k| k.frame));
    let of_scene = cameras.iter().copied().flatten().map(|k| k.frame);
    let of_scene = of_scene
        .chain(lights.iter().copied().flatten().map(|k| k.frame))
        .chain(shadows.iter().copied().flatten().map(|k| k.frame));
    about.set("last_frame", of_model.chain(of_scene).max().unwrap_or(0));
    // The name that the camera motions of MMD carry.
    let camera = m.model_name.text.starts_with("カメラ・照明");
    about.set("content", if camera { "camera" } else { "model" });
    let names = |all: &mut dyn Iterator<Item = &String>| {
        let mut seen = std::collections::HashSet::new();
        all.filter(|name| seen.insert(*name)).cloned().collect()
    };
    about.bones = names(&mut m.bones.iter().map(|k| &k.name.text));
    about.morphs = names(&mut m.morphs.iter().map(|k| &k.name.text));
}

fn pmm(view: &View, path: &Path, data: &[u8], about: &mut About) -> Result<(), String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let model = |slot: u8, name: &str, stored: &str| {
        json!({ "slot": slot, "name": name, "file": file_name(stored),
            "exists": is_file(&resolve(dir, stored)) })
    };
    let (mut models, mut missing) = (Vec::new(), false);
    let parsed = Pmm::read_with(data, |slot, name, stored| {
        let name = mds_formats::text::decode_sjis(name);
        models.push(model(slot, &name, &stored.text));
        let file = read_model(dir, &stored.text).ok();
        let file = file.and_then(|data| Pmd::read(&data).ok());
        missing |= file.is_none();
        file
    });
    let p = match parsed {
        Ok(p) => p,
        // How long the rest is stands only in the model.
        Err(_) if missing => {
            let message = "古い版の PMM で、最後の model の PMD を読めません。その先は分かりません";
            view.warn("MISSING_MODEL", message, Some("models".into()));
            about.set("models", models);
            return Ok(());
        }
        Err(e) => return Err(e.to_string()),
    };
    let all = p.models.iter();
    let all = all.map(|m| model(m.slot, &m.name.text, &m.path.text));
    about.set("models", all.collect::<Vec<_>>());
    fn count<K: Key>(pool: &KeyPool<K>) -> usize {
        pool.heads().len() + pool.records().len()
    }
    let keys = |count: fn(&mds_formats::pmm::Model) -> usize| p.models.iter().map(count).sum();
    about.counts([
        ("models", p.models.len()),
        ("accessories", p.accessories.len()),
        ("bone_keys", keys(|m| count(&m.bone_keys))),
        ("morph_keys", keys(|m| count(&m.morph_keys))),
        ("display_keys", keys(|m| count(&m.display_keys))),
        ("camera_keys", count(&p.camera)),
        ("light_keys", count(&p.light)),
        ("shadow_keys", count(&p.self_shadow)),
        ("gravity_keys", count(&p.gravity)),
    ]);
    about.set("last_frame", p.timeline.last_registered_frame);
    Ok(())
}

/// The kinds without a signature of MMD.
fn other(path: &Path, data: &[u8], about: &mut About) -> &'static str {
    if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WAVE") {
        if let Some(chunk) = wav::scan_data_chunk(data, 12).filter(|_| data.len() >= 36) {
            wave(data, chunk.size, about);
        }
        return "wav";
    }
    if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"AVI ") {
        if let Ok(movie) = Movie::open_path(path) {
            let info = movie.info();
            about.set("size", json!([info.width, info.height]));
            about.set("last_frame", (info.end - 1).max(0));
        }
        return "avi";
    }
    if let Some(kind) = gltf(data, about) {
        return kind;
    }
    if data.trim_ascii_start().starts_with(b"HIERARCHY") {
        return "bvh";
    }
    match picture::decode(data) {
        Ok(picture) => {
            about.set("size", json!([picture.width, picture.height]));
            "picture"
        }
        Err(_) => "unknown",
    }
}

fn wave(data: &[u8], size: i32, about: &mut About) {
    let two = |at: usize| u16::from_le_bytes([data[at], data[at + 1]]);
    let rate = |at: usize| u32::from(two(at)) | u32::from(two(at + 2)) << 16;
    about.set(
        "wave",
        json!({
            "seconds": real(size as f32 / rate(28).max(1) as f32),
            "channels": two(22),
            "sample_rate": rate(24),
            "bits": two(34),
            "usable": wav::Wave::validate(data).is_ok(),
        }),
    );
}

/// glTF and VRM, as text or in the chunks of a `.glb`.
fn gltf(data: &[u8], about: &mut About) -> Option<&'static str> {
    let text = match data.starts_with(b"glTF") {
        true => {
            let size = data.get(12..16)?.try_into().ok()?;
            let end = 20usize.checked_add(u32::from_le_bytes(size) as usize)?;
            data.get(20..end)?
        }
        false => data,
    };
    let text = text.trim_ascii_start();
    if !text.starts_with(b"{") {
        return None;
    }
    let doc: Value = serde_json::from_slice(text).ok()?;
    doc["asset"]["version"].as_str()?;
    let clips = doc["animations"].as_array().into_iter().flatten();
    let clips = clips.enumerate().map(|(i, clip)| {
        let samplers = clip["samplers"].as_array().into_iter().flatten();
        let ends = samplers.filter_map(|s| {
            let times = &doc["accessors"][usize::try_from(s["input"].as_u64()?).ok()?];
            times["max"][0].as_f64()
        });
        let end = ends.fold(0.0, f64::max);
        json!({ "clip": i, "name": clip["name"].as_str().unwrap_or_default(),
            "frames": (end * 30.0).round() as i64 })
    });
    about.set("clips", clips.collect::<Vec<_>>());
    let extensions = &doc["extensions"];
    let vrm = extensions.get("VRM").or(extensions.get("VRMC_vrm"));
    if let Some(vrm) = vrm {
        let meta = &vrm["meta"];
        let name = meta["name"].as_str().or(meta["title"].as_str());
        name.into_iter().for_each(|name| about.set("name", name));
    }
    Some(if vrm.is_some() { "vrm" } else { "gltf" })
}
