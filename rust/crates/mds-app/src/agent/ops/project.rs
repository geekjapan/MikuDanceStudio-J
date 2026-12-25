//! `project.new`, `project.open`, `project.save` and `app.quit`.

use super::super::edit::{warning, Stage};
use super::super::export::{Made, Output, Plan, Work};
use super::super::handles::fail;
use super::super::open::{Dropped, Request};
use super::super::values;
use super::{alone, effect, export, Alone, Export, Fail, Op, When};
use crate::agent::read::{gpu, shared, size, Source, ROOM};
use crate::editor::Editor;
use crate::file::Pending;
use crate::mme;
use crate::scene::resolve;
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::error::Code;
use mds_agent::spec::{ModelFix, ReadPath, WritePath};
use mds_doc::{Command, Document};
use mds_formats::path::{is_file, Access};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

pub(super) const OPS: &[Op] = &[
    alone::<ProjectNew>(),
    alone::<ProjectOpen>(),
    export::<ProjectSave>(),
    alone::<AppQuit>(),
];

args! {
    /// 空の場面にする。未保存の内容は失われる。ほかの操作と混ぜず、これだけの edit にする
    pub struct ProjectNew {
        /// 未保存の内容を捨ててよい
        discard_unsaved: bool = false,
    }
    /// 見つからないか読めないモデルの扱い
    pub enum MissingModel {
        "error" => Error,
        "skip" => Skip,
    }
    /// ボーンかモーフの名前が違うモデルの扱い
    pub enum Mismatch {
        "error" => Error,
        "fit" => Fit,
        "skip" => Skip,
    }
    /// PMM を開く。見つからないモデルと構造が違うモデルの扱いは引数で決める。これだけの edit にする
    pub struct ProjectOpen {
        /// PMM
        path: ReadPath,
        /// 未保存の内容を捨ててよい
        discard_unsaved: bool = false,
        /// 見つからないか読めないモデルの扱い。error は開かずに一覧を返す
        missing_model: MissingModel = "error",
        /// ボーンかモーフの名前が違うモデルの扱い。error は開かずに一覧を返す
        mismatch: Mismatch = "error",
        /// モデルごとの扱い。missing_model と mismatch より優先する
        models: Option<Vec<ModelFix>>,
    }
    /// PMM を保存する。path を省くと開いたファイルが対象で、上書きには overwrite が要る
    pub struct ProjectSave {
        /// 保存先。以後の保存先も変わる
        path: Option<WritePath>,
        /// 同じ名前のファイルを置き換えてよい
        overwrite: bool = false,
    }
    /// アプリを終える。画面なしではセッションを終える
    pub struct AppQuit {
        /// 未保存の内容を捨ててよい
        discard_unsaved: bool = false,
    }
}

/// What would be lost with the scene, `null` for nothing. Refused unless `allowed`.
fn discard(stage: &Stage, allowed: bool) -> Result<Value, Fail> {
    let doc = &stage.editor.doc;
    let files = unsaved_files(doc, &stage.handles);
    if !stage.editor.modified && files.is_empty() {
        return Ok(Value::Null);
    }
    let may = stage.visitor.is_none_or(|visitor| visitor.discard);
    let (code, message) = match (allowed, may) {
        (true, true) => {
            return Ok(json!({ "unsaved": stage.editor.modified, "model_files": files }));
        }
        (true, false) => (
            Code::DiscardDenied,
            "人の画面で保存していない変更は捨てられません。project.save で保存するか、画面を --allow-discard で起動してもらいます",
        ),
        (false, true) => (
            Code::NeedsConfirmation,
            "保存していない変更があります。project.save で保存するか、捨てるなら discard_unsaved:true を渡します",
        ),
        (false, false) => (
            Code::NeedsConfirmation,
            "保存していない変更があります。先に project.save で保存します",
        ),
    };
    Err(fail(code, "discard_unsaved", message))
}

/// The models whose files were edited and not written with `model.save` since.
fn unsaved_files(doc: &Document, handles: &super::Handles) -> Vec<String> {
    let models = doc.pmm.models.iter().enumerate();
    let models = models.filter(|(i, _)| doc.has_unsaved_file(*i));
    models.filter_map(|(_, m)| handles.model(m.slot)).collect()
}

impl Alone for ProjectNew {
    const NAME: &'static str = "project.new";
    const RETURNS: &'static str = "{discarded:{unsaved:bool,model_files:[Model]}|null}";
    const OPENS: bool = true;
    fn outputs(types: &mut Types) {
        shared!(types: Model);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        let discarded = discard(stage, self.discard_unsaved)?;
        let new = stage.editor.replace(stage.conn, |e| {
            e.apply(Command::NewScene)?;
            // A save without a name must not go over the file of the last project.
            e.path = None;
            e.modified = false;
            Ok(())
        });
        new.map_err(|e| stage.refused(e))?;
        stage.source = Some(Source::default());
        Ok(json!({ "changed": true, "discarded": discarded }))
    }
}

impl Alone for ProjectOpen {
    const NAME: &'static str = "project.open";
    const RETURNS: &'static str = "{models:[{slot:int,model:Model|null,name:str,action:loaded|replaced|fitted|skipped}], dropped_tracks:[{model:Model,tracks:[Track],keys:int}], missing_files:[{kind:accessory|wave|movie|picture|effect|texture,file:str}], blocked:[str], frame:Frame, last_frame:Frame}";
    const OPENS: bool = true;
    fn outputs(types: &mut Types) {
        shared!(types: Model Track Frame);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        discard(stage, self.discard_unsaved)?;
        let path = Path::new(&self.path.0);
        let fixes = self.models.as_deref().unwrap_or_default();
        let request = Request {
            path,
            missing_model: self.missing_model,
            mismatch: self.mismatch,
            fixes,
        };
        let found = request.open(stage.access)?;
        if let Some(gpu) = gpu(stage.gpu).filter(|_| stage.visitor.is_some()) {
            let mut meshes = found.editor.meshes();
            meshes.try_for_each(|mesh| gpu.check(mesh, "path"))?;
        }
        // A refusal still names the models of the scene that stays.
        let mut handles = stage.handles.clone();
        handles.sync(&found.editor.doc);
        let id = |slot| handles.model(slot);
        let models = found.models.iter().map(|(slot, name, action)| {
            json!({ "slot": slot, "model": id(*slot).filter(|_| *action != "skipped"),
                "name": name, "action": action })
        });
        let blocked = found.source.blocked.iter().map(|p| values::path(p));
        let mut lists = Lists {
            room: ROOM,
            warnings: &mut stage.warnings,
        };
        let models = lists.first(usize::MAX, models.collect(), "models");
        let dropped = lists.dropped(&found.dropped, id);
        let missing = lists.first(LISTED, found.missing, "missing_files");
        let blocked = lists.first(LISTED, blocked.collect(), "blocked");
        let timeline = &found.editor.doc.pmm.timeline;
        let out = json!({
            "changed": true,
            "models": models,
            "dropped_tracks": dropped,
            "missing_files": missing,
            "blocked": blocked,
            "frame": timeline.current_frame,
            "last_frame": timeline.last_registered_frame,
        });
        let put = |e: &mut Editor| e.adopt(found.editor);
        let new = stage.editor.replace(stage.conn, put);
        new.map_err(|e| stage.refused(e))?;
        (stage.handles, stage.source) = (handles, Some(found.source));
        Ok(out)
    }
}

/// How many entries of a list an answer names.
const LISTED: usize = 100;

/// The lists of one answer. A client may refuse one that is too long, and by then the scene has
/// changed.
struct Lists<'a> {
    /// The characters that are left for them.
    room: usize,
    warnings: &'a mut Vec<Value>,
}

impl Lists<'_> {
    fn fits(&mut self, item: &Value) -> bool {
        let left = self.room.checked_sub(size(item) + 1);
        // Nothing after the first one that does not fit.
        self.room = left.unwrap_or(0);
        left.is_some()
    }

    /// Up to `limit` of `all`.
    fn first(&mut self, limit: usize, all: Vec<Value>, at: &str) -> Vec<Value> {
        let total = all.len();
        let items = all.into_iter().take(limit);
        let items: Vec<_> = items.take_while(|item| self.fits(item)).collect();
        self.told(items.len(), total, at);
        items
    }

    fn dropped(&mut self, all: &[Dropped], id: impl Fn(u8) -> Option<String>) -> Vec<Value> {
        let (mut listed, mut named) = (Vec::new(), 0);
        for d in all {
            let mut item = json!({ "model": id(d.slot), "tracks": [], "keys": d.keys });
            if !self.fits(&item) {
                break;
            }
            let tracks = d.tracks.iter().take(LISTED - named).map(|t| json!(t));
            let tracks: Vec<_> = tracks.take_while(|t| self.fits(t)).collect();
            named += tracks.len();
            item["tracks"] = tracks.into();
            listed.push(item);
        }
        let total = all.iter().map(|d| d.tracks.len()).sum();
        self.told(named, total, "dropped_tracks");
        listed
    }

    fn told(&mut self, named: usize, total: usize, at: &str) {
        if named < total {
            let message = format!("全部で {total} 件のうち、先頭の {named} 件だけです");
            (self.warnings).push(warning("TRUNCATED", &message, Some(at.into())));
        }
    }
}

impl Export for ProjectSave {
    const NAME: &'static str = "project.save";
    const RETURNS: &'static str =
        "{written:[WritePath], path:WritePath, unsaved_model_files:[Model]}";
    fn outputs(types: &mut Types) {
        shared!(types: WritePath Model);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let editor = plan.editor;
        let path = self.path.map(|path| {
            let mut path = PathBuf::from(path.0);
            if path.extension().is_none() {
                path.set_extension("pmm");
            }
            path
        });
        let path = path.or_else(|| plan.path.clone()).ok_or_else(|| {
            let message = "この場面には保存先がありません。path を渡します";
            fail(Code::BadArgs, "path", message)
        })?;
        let mapping = editor.mme.switches.auto_save;
        let emm = mapping.then(|| mme::emm_path(&path));
        let result = json!({ "path": values::path(&path) });
        let folder = path.parent().unwrap_or(Path::new(".")).to_owned();
        let write = Box::new(move |editor: &Editor, pending: &mut Pending| {
            let bytes = |bytes: Vec<u8>| {
                move |w: &mut std::io::BufWriter<std::fs::File>| {
                    w.write_all(&bytes).map_err(|e| e.to_string())
                }
            };
            let pmm = editor.doc.save_opacity_as_is();
            let pmm = pmm.map_err(|e| e.to_string())?;
            pending.write(0, bytes(pmm)).map_err(|e| e.to_string())?;
            if mapping {
                let emm = editor.mme.save_emm(&editor.doc);
                pending.write(1, bytes(emm)).map_err(|e| e.to_string())?;
            }
            Ok(())
        });
        Ok(Output {
            files: [path.clone()].into_iter().chain(emm).collect(),
            overwrite: self.overwrite,
            project: Some(path),
            make: Box::new(move |plan| {
                let handles = plan.handles.clone();
                Ok(Made {
                    work: Work::Now(write),
                    result,
                    // A `model.save` before this one may have written them.
                    after: Some(Box::new(move |editor, _| {
                        let left = unsaved_files(&editor.doc, &handles);
                        let mut out = json!({ "unsaved_model_files": left });
                        let mut warnings = Vec::new();
                        let lost = left_behind(editor, &folder);
                        if lost > 0 {
                            let message = format!(
                                "素材 {lost} 件は PMM からの相対パスなので、この場所の PMM からは見つかりません。素材と同じフォルダーに保存し直すと開けます"
                            );
                            let at = Some("path".into());
                            warnings.push(warning("NOT_BESIDE", &message, at));
                        }
                        if mapping {
                            warnings.extend(effect::lost(editor.mme.lost_in_emm(&editor.doc)));
                        }
                        if !warnings.is_empty() {
                            out["warnings"] = warnings.into();
                        }
                        Ok(out)
                    })),
                })
            }),
        })
    }
}

/// How many files of the scene a PMM in `folder` would not find under the names that it stores.
fn left_behind(editor: &Editor, folder: &Path) -> usize {
    let p = &editor.doc.pmm;
    let mut stored: BTreeSet<&str> = p.models.iter().map(|m| &*m.path.text).collect();
    stored.extend(p.accessories.iter().map(|a| &*a.path.text));
    let media = [
        (p.wave.enabled != 0, &p.wave.path),
        (p.avi.enabled != 0, &p.avi.path),
        (p.picture.enabled != 0, &p.picture.path),
    ];
    let media = media.into_iter().filter(|(enabled, _)| *enabled);
    stored.extend(media.map(|(_, path)| &*path.text));
    // A folder to write in need not be one to read in. Only the count is told.
    Access::default().enter(|| {
        let there = |dir: &Path, stored: &str| is_file(&resolve(dir, stored));
        let lost = stored.iter().filter(|stored| {
            !stored.is_empty() && there(editor.mme.dir(), stored) && !there(folder, stored)
        });
        lost.count()
    })
}

impl Alone for AppQuit {
    const NAME: &'static str = "app.quit";
    const RETURNS: &'static str = "{closing:bool}";
    const WHEN: When = When::Always;

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        discard(stage, self.discard_unsaved)?;
        stage.closing = !stage.is_dry();
        Ok(json!({ "changed": false, "closing": true }))
    }
}
