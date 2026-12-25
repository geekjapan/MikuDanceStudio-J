//! LoadSceneFile がモデルの確認で中断したら、次の pass で選択を受け取る。
//! すべてのモデルが確定するまで編集中の Editor を差し替えない。
use super::{adopt, drop_files, english, pick, read, Ctx, Dialog, Editor};
use crate::file::Opening;
use crate::ui::dialog::{self, LoadChoice, Prompt};
use mds_doc::{ModelFile, ProjectModel};
use std::path::{Path, PathBuf};

const MODEL: Dialog = Dialog {
    title: "ファイルを読込",
    title_en: "load model",
    filter: "Polygon Model (*.pmd, *.pmx)",
    ext: &["pmd", "pmx"],
    folder: "model",
    save: false,
};

#[derive(Clone)]
struct Pending {
    opening: Opening,
    index: usize,
    candidate: Option<ProjectModel>,
    remaining: Vec<PathBuf>,
}

type Saved = Option<Box<Pending>>;

fn key() -> egui::Id {
    egui::Id::unique("file.pmm.load")
}

pub(super) fn pending(ctx: &Ctx) -> bool {
    ctx.egui.as_ref().is_some_and(is_pending)
}

pub(super) fn is_pending(egui: &egui::Context) -> bool {
    egui.data(|d| {
        d.get_temp_raw(egui::util::id_type_map::RawKey::new::<Saved>(key()))
            .is_some()
    })
}

fn locate_legacy(ctx: &Ctx, raw: &[u8]) -> Option<String> {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    let name = mds_formats::text::decode_sjis(&raw[..end]);
    let (caption, text) = if english(ctx) {
        (
            "open file",
            format!("Cannot open the model file:{name}\n\nPlease select the same model"),
        )
    } else {
        (
            "ファイル読込",
            format!(
            "{name}のモデルファイルが見つかりません\n\nモデルファイルの場所を指定して下さい\n\n\
             (ポリゴン頂点数やボーン構造、表情の種類等全く同じモデルファイルでないと\n\
             読み込みエラーが発生しMMDが強制終了する可能性がありますので注意して下さい)"
        ),
        )
    };
    super::notice(ctx.viewport.is_some(), caption, &text);
    pick(ctx, &MODEL).map(|p| p.to_string_lossy().into_owned())
}

pub(super) fn open(ctx: &mut Ctx, path: &Path, remaining: &[PathBuf]) -> Result<(), String> {
    if ctx.egui.is_none() {
        return adopt(ctx, path, Editor::open(path)?);
    }
    let opening = Opening::read(path, &read(path)?, |_, name, _| locate_legacy(ctx, name))?;
    let load = Pending {
        opening,
        index: 0,
        candidate: None,
        remaining: Vec::new(),
    };
    load.advance(ctx, None, remaining)
}

pub(super) fn resume(ctx: &mut Ctx) {
    let Some(egui) = &ctx.egui else { return };
    if !pending(ctx) {
        return;
    }
    let Some(choice) = dialog::take_choice(egui) else {
        return;
    };
    let Some(mut load) = egui.data_mut(|d| d.remove_temp::<Saved>(key())).flatten() else {
        return;
    };
    let remaining = std::mem::take(&mut load.remaining);
    if let Err(e) = load.advance(ctx, Some(choice), &remaining) {
        *ctx.status = e;
    }
    if !pending(ctx) {
        drop_files(ctx, &remaining);
    }
}

impl Pending {
    fn advance(
        mut self,
        ctx: &mut Ctx,
        mut choice: Option<LoadChoice>,
        remaining: &[PathBuf],
    ) -> Result<(), String> {
        while let Some(m) = self.opening.doc.pmm.models.get(self.index) {
            // v1 の PMD はファイル解析時に確定している。
            if !matches!(self.opening.doc.models[self.index], ModelFile::Missing) {
                self.index += 1;
                continue;
            }
            let answer = choice.take();
            let candidate = match answer {
                Some(LoadChoice::Abort) => return Ok(()),
                Some(LoadChoice::Skip) => {
                    self.candidate = None;
                    let (slot, doc) = (m.slot, &mut self.opening.doc);
                    doc.skip_pmm_model(slot).map_err(|e| e.to_string())?;
                    continue;
                }
                Some(LoadChoice::Fit) => self.candidate.take(),
                Some(LoadChoice::Locate | LoadChoice::AnotherFile) => {
                    let Some(path) = pick(ctx, &MODEL) else {
                        return Ok(());
                    };
                    let en = english(ctx);
                    Some(
                        self.opening
                            .model(self.index, Some(&path), en)
                            .map_err(|_| {
                                let (caption, text) = if en {
                                    ("open file", "Cannot open the model file")
                                } else {
                                    ("ファイル読込", "モデルファイル読み込み失敗")
                                };
                                super::notice(ctx.viewport.is_some(), caption, text)
                            })?,
                    )
                }
                None => self.opening.model(self.index, None, english(ctx)).ok(),
            };
            let model_name = &m.name.text;
            let source_name = &m.name_en.text;
            let prompt = match candidate {
                Some(model) if answer == Some(LoadChoice::Fit) || model.matches(m) => {
                    model
                        .install(&mut self.opening.doc, self.index)
                        .map_err(|e| e.to_string())?;
                    self.index += 1;
                    continue;
                }
                Some(model) => {
                    self.candidate = Some(model);
                    Prompt::ModelMismatch {
                        model_name,
                        source_name,
                        again: answer == Some(LoadChoice::AnotherFile),
                    }
                }
                None => Prompt::MissingModel {
                    model_name,
                    source_name,
                },
            };
            let egui = ctx.egui.as_ref().expect("interactive open");
            dialog::ask(egui, prompt);
            self.remaining = remaining.to_vec();
            egui.data_mut(|d| d.insert_temp(key(), Some(Box::new(self))));
            return Ok(());
        }
        let path = self.opening.path.clone();
        adopt(ctx, &path, self.opening.open(true)?)
    }
}
