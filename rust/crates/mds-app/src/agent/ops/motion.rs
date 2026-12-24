//! `motion.save`.

use super::super::edit::warning;
use super::super::export::{Made, Output, Plan, Work};
use super::super::handles::fail;
use super::super::lines::{self, Held};
use super::super::read::shared;
use super::super::sight::Sight;
use super::{export, Export, Fail, Op};
use crate::editor::Editor;
use crate::file::Pending;
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::error::Code;
use mds_agent::spec::{Model, Select, WritePath};
use mds_doc::keys::Line;
use mds_doc::vmd_save;
use mds_doc::{Document, GlobalTrack, Track};
use mds_formats::key_pool::{Key, KeyPool};
use serde_json::json;
use std::io::Write;
use std::path::PathBuf;

pub(super) const OPS: &[Op] = &[export::<MotionSave>()];

/// How many names a list of the result has.
const SHOWN: usize = 20;

/// The bytes that a VMD has for the name of a bone or a morph.
const NAME: usize = 15;

args! {
    /// VMD に入れるもの。model はボーン、表情、表示のキー、camera はカメラ、照明、影のキー
    pub enum MotionContent {
        "model" => Model,
        "camera" => Camera,
    }
    /// キーをモーションのファイル（VMD）に書く。最初のキーがフレーム 0 になる
    pub struct MotionSave {
        /// 書くファイル。拡張子がなければ .vmd が付く
        path: WritePath,
        /// 入れるもの
        content: MotionContent,
        /// モデル。content が model のとき
        model: Option<Model>,
        /// 書くキー。省くと content の全部
        select: Option<Select>,
        /// 同じ名前のファイルを置き換えてよい
        overwrite: bool = false,
    }
}

const OTHER: &str = "content と違う種類の系列です。1 つの VMD には、モデルのキーかカメラ側のキーの片方だけが入ります";

const SCENE: [GlobalTrack; 3] = [
    GlobalTrack::Camera,
    GlobalTrack::Light,
    GlobalTrack::SelfShadow,
];

impl Export for MotionSave {
    const NAME: &'static str = "motion.save";
    const RETURNS: &'static str = "{written:[WritePath], keys:{bone:int, morph:int, display:int, camera:int, light:int, shadow:int}, first_frame:Frame, last_frame:Frame, truncated_names:[str], skipped_tracks:[Track], warnings:[Warning]}";
    fn outputs(types: &mut Types) {
        shared!(types: WritePath Frame Track);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let mut path = PathBuf::from(&self.path.0);
        if path.extension().is_none() {
            path.set_extension("vmd");
        }
        let doc = &plan.editor.doc;
        let sight = Sight::new(doc, plan.handles);
        let model = match (&self.content, &self.model) {
            (MotionContent::Model, model) => Some(plan.handles.find_model(doc, model)?),
            (MotionContent::Camera, None) => None,
            (MotionContent::Camera, Some(_)) => {
                let message = "content が camera のときは渡せません";
                return Err(fail(Code::BadArgs, "model", message));
            }
        };
        let held = self.held(&sight, model)?;
        let frames = held.iter().flat_map(|(_, keys)| keys);
        let frames: Vec<u32> = frames.map(|(_, key)| key.frame()).collect();
        let (Some(first), Some(last)) = (frames.iter().min(), frames.iter().max()) else {
            let message = "書くキーがありません";
            return Err(fail(Code::NotFound, "select", message));
        };
        let count = |of: fn(Track) -> bool| -> usize {
            let lines = held.iter().filter(|(line, _)| of(line.track));
            lines.map(|(_, keys)| keys.len()).sum()
        };
        let mut warnings = Vec::new();
        let mut list = |name: &str, code: &str, all: Vec<String>, message: &str| {
            if !message.is_empty() && !all.is_empty() {
                warnings.push(warning(code, message, Some(name.into())));
            }
            if all.len() > SHOWN {
                let message = format!(
                    "{name} は全部で {} 件です。先頭の {SHOWN} 件です",
                    all.len()
                );
                warnings.push(warning("TRUNCATED", &message, Some(name.into())));
            }
            json!(all[..all.len().min(SHOWN)])
        };
        let label = |line: &Line| lines::label(&sight, *line);
        let cut = held
            .iter()
            .filter(|(line, keys)| !keys.is_empty() && is_cut(doc, *line));
        let cut = cut.map(|(line, _)| label(line)).collect();
        let empty = held.iter().filter(|(_, keys)| keys.is_empty());
        let empty = empty.map(|(line, _)| label(line)).collect();
        let message = "VMD の名前は 15 バイトまでなので、途中で切れます。読み込むと、元のボーンや表情に合わないことがあります";
        let result = json!({
            "keys": {
                "bone": count(|t| matches!(t, Track::Bone(_))),
                "morph": count(|t| matches!(t, Track::Morph(_))),
                "display": count(|t| t == Track::Display),
                "camera": count(|t| t == Track::Global(GlobalTrack::Camera)),
                "light": count(|t| t == Track::Global(GlobalTrack::Light)),
                "shadow": count(|t| t == Track::Global(GlobalTrack::SelfShadow)),
            },
            "first_frame": first,
            "last_frame": last,
            "truncated_names": list("truncated_names", "NAMES_CUT", cut, message),
            "skipped_tracks": list("skipped_tracks", "", empty, ""),
            "warnings": warnings,
        });
        let bytes = vmd(doc, model, &held);
        let write = move |_: &Editor, pending: &mut Pending| {
            let written = pending.write(0, |f| f.write_all(&bytes).map_err(|e| e.to_string()));
            written.map_err(|e| e.to_string())
        };
        Ok(Output {
            files: vec![path],
            overwrite: self.overwrite,
            project: None,
            make: Box::new(move |_| {
                let work = Work::Now(Box::new(write));
                Ok(Made {
                    work,
                    result,
                    after: None,
                })
            }),
        })
    }
}

impl MotionSave {
    fn held<'a>(&self, sight: &Sight<'a>, model: Option<usize>) -> Result<Vec<Held<'a>>, Fail> {
        let doc = sight.doc();
        let own = |line: &Line| match line.track {
            Track::Global(g) => model.is_none() && SCENE.contains(&g),
            _ => model.is_some(),
        };
        let marked = match &self.select {
            Some(select @ (Select::Part(_) | Select::Parts(_))) => {
                let held = match lines::keys(sight, &self.model, select) {
                    // The model is there: what is wrong is that no track is of one.
                    Err(e) if e.at == "model" => return Err(fail(Code::BadArgs, "select", OTHER)),
                    held => held?,
                };
                let Some((other, _)) = held.iter().find(|(line, _)| !own(line)) else {
                    return Ok(held);
                };
                let message = match other.track {
                    Track::Global(GlobalTrack::Gravity | GlobalTrack::Accessory(_)) => {
                        "重力とアクセサリは VMD に入りません"
                    }
                    _ => OTHER,
                };
                let mut e = fail(Code::BadArgs, "select", message);
                *e = e.got(&json!(lines::label(sight, *other)));
                return Err(e);
            }
            Some(Select::Selected) => true,
            None => false,
        };
        let lines = model.map_or_else(|| lines::of_scene(sight), |m| lines::of_model(sight, m));
        let held = lines.into_iter().filter(own).map(|line| {
            let mut keys = doc.keys_of(line);
            keys.retain(|(_, key)| !marked || key.is_marked());
            (line, keys)
        });
        // Of all of them, only those with a key are what the caller means.
        Ok(held.filter(|(_, keys)| !keys.is_empty()).collect())
    }
}

/// Whether the name of `line` does not go into the file whole.
fn is_cut(doc: &Document, line: Line) -> bool {
    let model = line.model.map(|m| &doc.pmm.models[m]);
    let name = match (line.track, model) {
        (Track::Bone(b), Some(m)) => &m.bone_names[b as usize],
        (Track::Morph(n), Some(m)) => &m.morph_names[n as usize],
        _ => return false,
    };
    name.raw.len() > NAME
}

/// What the window saves with only the keys of `held` marked.
fn vmd(doc: &Document, model: Option<usize>, held: &[Held]) -> Vec<u8> {
    fn mark<K: Key>(pool: &mut KeyPool<K>, keys: Vec<u32>, set: fn(&mut K, u8)) {
        pool.values_mut().for_each(|key| set(key, 0));
        for i in keys {
            set(pool.get_mut(i).expect("it was just found"), 1);
        }
    }
    let of = |wanted: fn(Track) -> bool| -> Vec<u32> {
        let lines = held.iter().filter(|(line, _)| wanted(line.track));
        lines
            .flat_map(|(_, keys)| keys.iter().map(|(i, _)| *i))
            .collect()
    };
    let mut p = doc.pmm.clone();
    p.settings.options[0] = model.is_none().into();
    if let Some(m) = model {
        let m = &mut p.models[m];
        mark(
            &mut m.bone_keys,
            of(|t| matches!(t, Track::Bone(_))),
            |k, on| k.allocated = on,
        );
        mark(
            &mut m.morph_keys,
            of(|t| matches!(t, Track::Morph(_))),
            |k, on| k.allocated = on,
        );
        mark(&mut m.display_keys, of(|t| t == Track::Display), |k, on| {
            k.allocated = on
        });
    } else {
        mark(
            &mut p.camera,
            of(|t| t == Track::Global(GlobalTrack::Camera)),
            |k, on| k.selected = on,
        );
        mark(
            &mut p.light,
            of(|t| t == Track::Global(GlobalTrack::Light)),
            |k, on| k.selected = on,
        );
        mark(
            &mut p.self_shadow,
            of(|t| t == Track::Global(GlobalTrack::SelfShadow)),
            |k, on| k.selected = on,
        );
    }
    vmd_save::save(&p, model.map(|m| &p.models[m]))
}
