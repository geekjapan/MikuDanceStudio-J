//! `model.save`, `model.set`, `model.order`, `model.edit_file` and `model.reload_textures`.

mod file;

use super::super::export::{Made, Output, Plan, Work};
use super::super::handles::fail;
use super::super::read::{file_name, name_blocked, shared};
use super::super::sight::Sight;
use super::keys::{chain, Done};
use super::load::fits;
use super::pose::{key_count, keys_at, put, Stand};
use super::{
    alone, export, is_free, refused, step, Alone, Draft, Export, Fail, Op, Stage, Step, When,
};
use crate::agent::edit::warning;
use crate::editor::Editor;
use crate::revision::Conn;
use crate::scene;
use mds_agent::args;
use mds_agent::args::{Real, Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{Frame, IkSwitch, Model, WritePath};
use mds_doc::keys::{Keys, Line};
use mds_doc::retarget::Target;
use mds_doc::{Asset, Command, ModelFile, ModelFlag, Track};
use mds_formats::path::{is_file, Access};
use mds_formats::pmm;
use mds_render::Mesh;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

pub(super) const OPS: &[Op] = &[
    export::<ModelSave>(),
    step::<ModelSet>(),
    step::<ModelOrder>(),
    step::<file::ModelEditFile>(),
    alone::<ModelReloadTextures>(),
];

args! {
    /// 英名、トゥーン、剛体を編集した PMD を書く。以後、場面はこのファイルを使うので、続けて project.save が要る。PMX は書けない
    pub struct ModelSave {
        /// PMD。拡張子を省くと .pmd
        path: WritePath,
        /// モデル
        model: Option<Model>,
        /// 同じ名前のファイルを置き換えてよい
        overwrite: bool = false,
    }
    /// モデルの表示、IK、影、加算合成、エッジの太さを変える
    pub struct ModelSet where [
        Rule::AnyOf(&["visible", "ik", "shadow", "additive", "edge_thickness"]),
    ] {
        /// モデル
        model: Option<Model>,
        /// 表示
        visible: Option<bool>,
        /// IK の入切。書いたものだけを変える
        ik: Option<Vec<IkSwitch>>,
        /// 影。すべてのフレームに効く
        shadow: Option<bool>,
        /// 加算合成。すべてのフレームに効く
        additive: Option<bool>,
        /// エッジの太さ。標準は 1、画面のスライダーは 0〜2。すべてのフレームに効く
        edge_thickness: Option<Real>,
        /// visible と ik のキーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// モデルの描画順か計算順を決める。先頭のモデルが先
    pub struct ModelOrder where [Rule::AnyOf(&["draw", "calculate"])] {
        /// 描画順。すべてのモデルを 1 回ずつ
        draw: Option<Vec<Model>>,
        /// 計算順。外部親は、先に計算したモデルに付く。すべてのモデルを 1 回ずつ
        calculate: Option<Vec<Model>>,
    }
    /// 全モデルと全アクセサリのテクスチャを、ファイルから読み直す
    pub struct ModelReloadTextures {}
}

impl Export for ModelSave {
    const NAME: &'static str = "model.save";
    const RETURNS: &'static str =
        "{written:[WritePath], model:Model, unresolved_textures:[str], blocked?:[str], warnings:[Warning]}";
    fn outputs(types: &mut Types) {
        shared!(types: WritePath Model);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let doc = &plan.editor.doc;
        let model = plan.handles.find_model(doc, &self.model)?;
        let refuse = |code, message| Err(fail(code, "model", message));
        match &doc.models[model] {
            ModelFile::Pmd(_) => {}
            ModelFile::Pmx(_) => {
                return refuse(
                    Code::UnsupportedFile,
                    "PMX は書けません。変更はこのセッションの間だけ残ります",
                )
            }
            ModelFile::Missing => return refuse(Code::File, "モデルのファイルが見つかりません"),
        }
        let mut path = PathBuf::from(self.path.0);
        if path.extension().is_none() {
            path.set_extension("pmd");
        }
        let message = "画面の「拡張モデル保存」で書いた PMD は面が壊れますが、このファイルには面の番号を正しく書きました";
        let mut warnings = vec![warning("FACES_WHOLE", message, None)];
        let stored = path.display().to_string();
        warnings.extend(fits("path", &stored)?);
        let (slot, frame) = (doc.pmm.models[model].slot, plan.editor.current_frame());
        let result = json!({ "model": plan.handles.model(slot) });
        Ok(Output {
            files: vec![path],
            overwrite: self.overwrite,
            project: None,
            make: Box::new(move |plan| {
                let pmd = plan.editor.doc.pmd_file(model).map_err(|e| {
                    let mut fault = fail(Code::Internal, "", "PMD の中身を作れませんでした");
                    fault.detail = Some(e.to_string());
                    fault
                })?;
                Ok(Made {
                    work: Work::Now(Box::new(move |_, pending| {
                        let write = |w: &mut std::io::BufWriter<std::fs::File>| {
                            w.write_all(&pmd).map_err(|e| e.to_string())
                        };
                        pending.write(0, write).map_err(|e| e.to_string())
                    })),
                    result,
                    after: Some(Box::new(move |editor, conn| {
                        go_on_with(editor, conn, (slot, frame), &stored)?;
                        let (missing, mut refused) = not_beside(editor, slot, Path::new(&stored))?;
                        if !missing.is_empty() {
                            let message = "新しい場所の隣から見つからないテクスチャがあります。同じフォルダーに写すと直ります";
                            let at = Some("unresolved_textures".into());
                            warnings.push(warning("MISSING_TEXTURES", message, at));
                        }
                        let mut out = json!({ "unresolved_textures": missing });
                        let at = || Some("blocked".into());
                        let unchecked = (!refused.is_empty()).then(|| {
                            let message = "読込みを許可したフォルダーの外なので、テクスチャが新しい場所の隣にあるかを確かめられません。起動時の --read-root で許可します";
                            warning("TEXTURES_UNCHECKED", message, at())
                        });
                        if Access::current().holds(Path::new(&stored)).is_err() {
                            refused.push(stored.into());
                            let message = "読込みを許可したフォルダーの外に書いたので、この起動ではこのファイルを開き直せません。保存したプロジェクトを開くと、モデルが見つからないか、プロジェクトのフォルダーにある同じ名前の別のファイルが開き、編集が消えて見えます。起動時の --read-root で許可します";
                            let at = Some("written".into());
                            warnings.push(warning("MODEL_OUT_OF_SIGHT", message, at));
                        }
                        warnings.extend(unchecked);
                        if !refused.is_empty() {
                            let (named, cut) = name_blocked(refused);
                            out["blocked"] = named;
                            warnings.extend(cut.map(|m| warning("TRUNCATED", &m, at())));
                        }
                        out["warnings"] = warnings.into();
                        Ok(out)
                    })),
                })
            }),
        })
    }
}

/// The scene has the model in `slot` from the file `path` from now on.
fn go_on_with(
    editor: &mut Editor,
    conn: &mut Conn,
    (slot, frame): (u8, u32),
    path: &str,
) -> Result<(), Fail> {
    conn.unread_too = true;
    let done = editor.transact(conn, |tx| {
        tx.at(Target::Model(slot), frame)?;
        tx.bench().model_saved(path).map_err(|e| e.to_string())
    });
    conn.unread_too = false;
    done.map_err(|e| {
        let message = "ファイルは書きましたが、場面のモデルは前のファイルのままです";
        let mut fault = fail(Code::Internal, "", message);
        fault.detail = Some(format!("{e:?}"));
        fault
    })?;
    editor.model_saved_in(slot, Path::new(path));
    Ok(())
}

/// The textures of the model in `slot` that are not beside its file `path`, and the files that
/// the session may not read to tell. The scene has a file that it cannot read from elsewhere.
fn not_beside(
    editor: &Editor,
    slot: u8,
    path: &Path,
) -> Result<(BTreeSet<String>, Vec<PathBuf>), Fail> {
    let mut models = editor.doc.pmm.models.iter().zip(&editor.doc.models);
    let Some((_, ModelFile::Pmd(pmd))) = models.find(|(m, _)| m.slot == slot) else {
        return Err(refused("the model that was written is gone".into()));
    };
    let access = Access::current();
    access.take_refused();
    let mesh = Mesh::from_pmd(pmd).map_err(refused)?;
    let mut missing = scene::missing_beside(mesh, path);
    let mut refused: Vec<_> = access.take_refused().into_iter().map(|r| r.path).collect();
    let name = |path: &PathBuf| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    };
    // The shared toons are looked for, too, and the built-in ones stand for them.
    refused.retain(|path| {
        missing
            .iter()
            .any(|m| name(path).as_deref() == Some(file_name(m)))
    });
    let names: BTreeSet<_> = refused.iter().filter_map(name).collect();
    missing.retain(|name| !names.contains(file_name(name)));
    Ok((missing, refused))
}

/// The items of [`ModelSet`] that a display key holds, on screen or in a key.
struct Display<'a> {
    visible: &'a mut u8,
    ik: &'a mut [u8],
}

impl ModelSet {
    /// Writes what is given into `display`, and names what became another value.
    fn fill(&self, sight: &Sight, model: usize, display: Display) -> Result<Vec<String>, Fail> {
        let mut changed = Vec::new();
        let mut set = |now: &mut u8, on: bool, name: String| {
            if (*now != 0) != on {
                *now = on.into();
                changed.push(name);
            }
        };
        if let Some(on) = self.visible {
            set(display.visible, on, "visible".into());
        }
        for (n, switch) in self.ik.iter().flatten().enumerate() {
            let chain = chain(sight, model, switch, &format!("ik[{n}]"))?;
            let bone = sight.doc().pmm.models[model].ik_bones[chain];
            let name = format!("ik:{}", sight.child_bone(model, bone));
            set(&mut display.ik[chain], switch.enabled, name);
        }
        Ok(changed)
    }
}

impl Step for ModelSet {
    const NAME: &'static str = "model.set";
    const RETURNS: &'static str = "{updated:[str], keys?:KeyCount, unregistered?:[str]}";
    fn outputs(types: &mut Types) {
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let keyed = self.visible.is_some() || self.ik.is_some();
        if self.frame.is_some() && !keyed {
            let message = "frame は visible と ik にだけ効きます。ほかはすべてのフレームに効くので、frame を外します";
            return Err(fail(Code::BadArgs, "frame", message));
        }
        let run = |draft: &mut Draft, command| {
            let done = draft.tx.run(command);
            done.map_err(|e| refused(e.to_string()))
        };
        let stand = Stand::new(draft, &self.model, "model", self.frame)?;
        let model = stand.model;
        let line = Line {
            model: Some(model),
            track: Track::Display,
        };
        let mut updated = Vec::new();
        let mut out = json!({});
        if let Some(frame) = self.frame.map(|frame| frame as u32) {
            let mut done = Done::new(draft, Vec::new());
            let mut keys = keys_at(draft.tx.doc(), line, &[frame])?;
            if let Keys::Display(keys) = &mut keys {
                let sight = Sight::new(draft.tx.doc(), draft.handles);
                let key = &mut keys[0];
                let chains = sight.doc().pmm.models[model].ik_bones.len();
                key.ik_enabled.resize(chains, 1);
                let display = Display {
                    visible: &mut key.visible,
                    ik: &mut key.ik_enabled,
                };
                updated = self.fill(&sight, model, display)?;
            }
            put(draft, &mut done, line, &[frame], keys, &[])?;
            out["keys"] = json!({
                "frame": frame,
                "added": done.added,
                "replaced": done.replaced,
            });
        } else if keyed {
            let sight = Sight::new(draft.tx.doc(), draft.handles);
            let now = &draft.tx.doc().pmm.models[model];
            let (mut visible, mut ik) = (now.selection.load_complete, now.ik_pose.clone());
            let display = Display {
                visible: &mut visible,
                ik: &mut ik,
            };
            updated = self.fill(&sight, model, display)?;
            let mut commands = Vec::new();
            if visible != now.selection.load_complete {
                commands.push(Command::SetModelFlag {
                    flag: ModelFlag::Visible,
                    on: visible != 0,
                });
            }
            for (chain, (on, was)) in ik.iter().zip(&now.ik_pose).enumerate() {
                if on != was {
                    commands.push(Command::SetIkEnabled {
                        chain: chain as u32,
                        on: *on != 0,
                    });
                }
            }
            for command in commands {
                run(draft, command)?;
            }
            out["unregistered"] = self.unregistered(draft, model)?;
        }
        let now = &draft.tx.doc().pmm.models[model];
        let mut commands = Vec::new();
        for (name, given, was, flag) in [
            ("shadow", self.shadow, now.toon, ModelFlag::Shadow),
            (
                "additive",
                self.additive,
                now.post_load,
                ModelFlag::AddBlend,
            ),
        ] {
            if let Some(on) = given.filter(|on| *on != (was != 0)) {
                commands.push((name, Command::SetModelFlag { flag, on }));
            }
        }
        if let Some(scale) = self.edge_thickness {
            if scale != now.edge_scale {
                commands.push(("edge_thickness", Command::SetEdgeScale(scale)));
            }
            if !(0.0..=2.0).contains(&scale) {
                let message = "画面のスライダーの範囲（0〜2）の外です";
                draft.warn("OUT_OF_SLIDER", message, Some("edge_thickness"));
            }
        }
        for (name, command) in commands {
            run(draft, command)?;
            updated.push(name.into());
        }
        out["updated"] = json!(updated);
        Ok(out)
    }
}

impl ModelSet {
    /// What is given and stands on screen with another value than in the keys.
    fn unregistered(&self, draft: &Draft, model: usize) -> Result<Value, Fail> {
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let keyed = sight.keyed(model, sight.frame())?;
        let mut ik = vec![1; sight.doc().pmm.models[model].ik_bones.len()];
        for (now, key) in ik.iter_mut().zip(&keyed.ik_enabled) {
            *now = *key;
        }
        let display = Display {
            visible: &mut keyed.visible.clone(),
            ik: &mut ik,
        };
        Ok(json!(self.fill(&sight, model, display)?))
    }
}

impl Step for ModelOrder {
    const NAME: &'static str = "model.order";
    const RETURNS: &'static str = "{draw:[Model], calculate:[Model]}";
    fn outputs(types: &mut Types) {
        shared!(types: Model);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        type Place = fn(&pmm::Model) -> u8;
        const DRAW: Place = |m| m.selection.combo_index;
        const CALCULATE: Place = |m| m.display_order;
        let sorted = |draft: &Draft, place: Place| {
            let mut models: Vec<_> = draft.tx.doc().pmm.models.iter().collect();
            models.sort_by_key(|m| place(m));
            models.into_iter().map(|m| m.slot).collect::<Vec<_>>()
        };
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        for (at, given, place, command) in [
            (
                "draw",
                &self.draw,
                DRAW,
                Command::SetModelDrawOrder as fn(Vec<u8>) -> Command,
            ),
            (
                "calculate",
                &self.calculate,
                CALCULATE,
                Command::SetModelCalcOrder,
            ),
        ] {
            let Some(given) = given else {
                continue;
            };
            let slots = every_model(draft, at, given)?;
            if slots != sorted(draft, place) {
                let done = draft.tx.run(command(slots));
                done.map_err(|e| refused(e.to_string()))?;
            }
        }
        if self.draw.is_some() {
            let message = "描画順は PMM とモデルの一覧に入りますが、このアプリは今のところ、読み込んだ順に描きます";
            draft.warn("NOT_EFFECTIVE", message, Some("draw"));
        }
        let names = |place| -> Vec<_> {
            let slots = sorted(draft, place).into_iter();
            slots.filter_map(|slot| draft.handles.model(slot)).collect()
        };
        Ok(json!({ "draw": names(DRAW), "calculate": names(CALCULATE) }))
    }
}

/// The slots of `given`, which has every model of the scene once.
fn every_model(draft: &Draft, at: &str, given: &[Model]) -> Result<Vec<u8>, Fail> {
    let doc = draft.tx.doc();
    let mut slots = Vec::new();
    for (i, model) in given.iter().enumerate() {
        let at = format!("{at}[{i}]");
        let found = draft.handles.find_model(doc, &Some(Model(model.0.clone())));
        let found = found.map_err(|mut e| {
            e.at.clone_from(&at);
            e
        })?;
        let slot = doc.pmm.models[found].slot;
        if slots.contains(&slot) {
            return Err(super::pose::twice(at, &model.0));
        }
        slots.push(slot);
    }
    let all = doc.pmm.models.iter().map(|m| m.slot);
    let left: Vec<_> = all.filter(|slot| !slots.contains(slot)).collect();
    if left.is_empty() {
        return Ok(slots);
    }
    let message = "すべてのモデルを 1 回ずつ並べます。候補のモデルがありません";
    let mut e = fail(Code::BadArgs, at, message);
    let left = left.iter().filter_map(|slot| draft.handles.model(*slot));
    *e = e.candidates(left.take(20));
    Err(e)
}

impl Alone for ModelReloadTextures {
    const NAME: &'static str = "model.reload_textures";
    const RETURNS: &'static str =
        "{reloaded:int, failed:[{file:str, reason:str}], missing:[str], blocked?:[str]}";
    const WHEN: When = When::Always;

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        is_free(stage.editor)?;
        let mut copy = None;
        let is_dry = stage.is_dry();
        let editor = &mut *stage.editor;
        let mut failed = match is_dry {
            true => {
                let (doc, dir) = (&editor.doc, editor.mme.dir());
                let copy = copy.insert(editor.assets.fork(doc, dir));
                copy.reload_textures(doc, dir)
            }
            false => editor.reload_textures(),
        };
        failed.sort();
        failed.dedup();
        // Those beside a model that was saved where it may not be read stay unread, and what the
        // project has under the same names is there instead.
        for (m, model) in editor.doc.pmm.models.iter().enumerate() {
            let access = editor.doc.edit.access.of(Asset::Model(model.slot));
            access.enter(|| editor.doc.saved_to(m).map(is_file));
        }
        let assets = copy.as_ref().unwrap_or(&editor.assets);
        let accessories = || assets.accessories.iter().flatten();
        let models = assets.meshes.iter().map(|m| m.loaded_textures().len());
        let of_accessories = accessories().map(|m| m.loaded_textures().len());
        let reloaded: usize = models.chain(of_accessories).sum();
        let models = assets.meshes.iter().flat_map(|m| m.missing_textures());
        let missing = models.chain(accessories().flat_map(|m| m.missing_textures()));
        let mut missing: BTreeSet<&str> = missing.collect();
        for (name, _) in &failed {
            missing.remove(name.as_str());
        }
        let refused = stage.access.take_refused();
        let refused: Vec<_> = refused.into_iter().map(|r| r.path).collect();
        let of_refused = refused.iter().filter_map(|path| path.file_name());
        let of_refused: BTreeSet<_> = of_refused.map(|name| name.to_string_lossy()).collect();
        missing.retain(|name| !of_refused.contains(file_name(name)));
        let shown = &failed[..failed.len().min(SHOWN)];
        let shown = shown.iter();
        let mut out = json!({
            "changed": true,
            "reloaded": reloaded,
            "failed": shown.map(|(file, reason)| json!({ "file": file, "reason": reason }))
                .collect::<Vec<_>>(),
            "missing": missing.iter().take(SHOWN).collect::<Vec<_>>(),
        });
        let cut = [("failed", failed.len()), ("missing", missing.len())];
        for (at, all) in cut.into_iter().filter(|(_, all)| *all > SHOWN) {
            let message = format!("{at} は全部で {all} 件です。先頭の {SHOWN} 件です");
            stage.warn("TRUNCATED", &message, at);
        }
        if !refused.is_empty() {
            let (named, cut) = name_blocked(refused);
            out["blocked"] = named;
            if let Some(message) = cut {
                stage.warn("TRUNCATED", &message, "blocked");
            }
        }
        Ok(out)
    }
}

/// The files that [`ModelReloadTextures`] names of each kind.
const SHOWN: usize = 100;
