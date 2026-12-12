//! LoadSceneFile がモデルの確認で中断したら、次の pass で選択を受け取る。
//! すべてのモデルが確定するまで編集中の Editor を差し替えない。
use super::{adopt, drop_files, english, pick, read, Ctx, Dialog, Editor};
use crate::scene::{read_model, PmxIssue};
use crate::ui::dialog::{self, LoadChoice, Prompt};
use mds_doc::{Document, ModelFile, ProjectAsset, ProjectModel};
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
    path: PathBuf,
    doc: Document,
    index: usize,
    candidate: Option<ProjectModel>,
    remaining: Vec<PathBuf>,
}

type Saved = Option<Box<Pending>>;

fn key() -> egui::Id {
    egui::Id::unique("file.pmm.load")
}

pub(super) fn pending(ctx: &Ctx) -> bool {
    ctx.egui.as_ref().is_some_and(|e| {
        e.data(|d| {
            d.get_temp_raw(egui::util::id_type_map::RawKey::new::<Saved>(key()))
                .is_some()
        })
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
    let dir = path.parent().unwrap_or(Path::new("."));
    let doc = Document::load_for_model_dialogs(
        &read(path)?,
        |name| read_model(dir, name).ok(),
        |asset| match asset {
            ProjectAsset::MissingLegacyModel(raw) => Ok(locate_legacy(ctx, raw)),
            ProjectAsset::Accessory(_) => Ok(None),
        },
    )
    .map_err(|e| format!("{}: {e}", path.display()))?;
    if doc.pmm.timeline.current_frame < 0 {
        return Err(format!("{}: negative current frame", path.display()));
    }
    let load = Pending {
        path: path.to_owned(),
        doc,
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
    fn read_model(&self, path: Option<&Path>, en: bool) -> Result<ProjectModel, String> {
        let m = &self.doc.pmm.models[self.index];
        let data = match path {
            Some(p) => read(p)?,
            None => read_model(self.path.parent().unwrap_or(Path::new(".")), &m.path.text)?,
        };
        let name = path.map(|p| p.to_string_lossy());
        let model = ProjectModel::read(m, name.as_deref(), &data).map_err(|e| e.to_string())?;
        if let ModelFile::Pmx(p) = model.file() {
            if let Some(issue) = PmxIssue::check(p.version, p.globals[0]) {
                return Err(issue.message(en).into());
            }
        }
        Ok(model)
    }

    fn advance(
        mut self,
        ctx: &mut Ctx,
        mut choice: Option<LoadChoice>,
        remaining: &[PathBuf],
    ) -> Result<(), String> {
        while let Some(m) = self.doc.pmm.models.get(self.index) {
            // v1 の PMD はファイル解析時に確定している。
            if !matches!(self.doc.models[self.index], ModelFile::Missing) {
                self.index += 1;
                continue;
            }
            let answer = choice.take();
            let candidate = match answer {
                Some(LoadChoice::Abort) => return Ok(()),
                Some(LoadChoice::Skip) => {
                    self.candidate = None;
                    self.doc.skip_pmm_model(m.slot).map_err(|e| e.to_string())?;
                    continue;
                }
                Some(LoadChoice::Fit) => self.candidate.take(),
                Some(LoadChoice::Locate | LoadChoice::AnotherFile) => {
                    let Some(path) = pick(ctx, &MODEL) else {
                        return Ok(());
                    };
                    let en = english(ctx);
                    Some(self.read_model(Some(&path), en).map_err(|_| {
                        let (caption, text) = if en {
                            ("open file", "Cannot open the model file")
                        } else {
                            ("ファイル読込", "モデルファイル読み込み失敗")
                        };
                        super::notice(ctx.viewport.is_some(), caption, text)
                    })?)
                }
                None => self.read_model(None, english(ctx)).ok(),
            };
            let model_name = &m.name.text;
            let source_name = &m.name_en.text;
            let prompt = match candidate {
                Some(model) if answer == Some(LoadChoice::Fit) || model.matches(m) => {
                    model
                        .install(&mut self.doc, self.index)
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
        let fresh = Editor::open_document(&self.path, self.doc, true)?;
        adopt(ctx, &self.path, fresh)
    }
}
