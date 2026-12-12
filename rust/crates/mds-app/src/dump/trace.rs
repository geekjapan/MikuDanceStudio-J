//! The headless C++ application's `--mds-trace` mode (trace_mode.cpp).
use super::{decimal, MAX_FRAMES};
use crate::{file, scene};
use mds_physics::PhysicsScene;
use std::path::Path;

pub fn run_trace(args: &[String]) -> Result<(), String> {
    let usage = "usage: mds-app --mds-trace <pmm> <out> <frames>";
    let [pmm, out, count] = args else {
        return Err(usage.into());
    };
    if !pmm.to_ascii_lowercase().ends_with(".pmm") || out.is_empty() {
        return Err(usage.into());
    }
    let frames = decimal(count)
        .filter(|f| (1..=MAX_FRAMES).contains(f))
        .ok_or(usage)?;
    let pmm = Path::new(pmm);
    let out = Path::new(out);
    let source = pmm
        .canonicalize()
        .map_err(|e| format!("{}: {e}", pmm.display()))?;
    if out.canonicalize().is_ok_and(|path| path == source) {
        return Err("input PMM and output trace are the same file".into());
    }
    let doc = read_project(pmm)?;
    if doc.pmm.models.is_empty() {
        return Err("the PMM loaded no model".into());
    }
    let dir = pmm.parent().unwrap_or(Path::new("."));
    let mut physics = PhysicsScene::new(&doc.pmm, |p| scene::read_model(dir, p))?;

    file::write_atomic(out, |writer| physics.write_trace(writer, frames))
}

/// 非表示の診断モードではモデルやアクセサリの代替ファイルを選択できない。
/// モデルを描画しないメッシュ出力でも、PMM の読み込みが完了するまでは書き込まない。
pub(super) fn read_project(pmm: &Path) -> Result<mds_doc::Document, String> {
    let doc = file::read(pmm)?;
    let dir = pmm.parent().unwrap_or(Path::new("."));
    for (file, model) in doc.models.iter().zip(&doc.pmm.models) {
        if matches!(file, mds_doc::ModelFile::Missing) {
            return Err(format!("{}: model file not found", model.path.text));
        }
    }
    for accessory in &doc.pmm.accessories {
        let path = scene::resolve(dir, &accessory.path.text);
        mds_accessory::vac::load_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    super::checked_media(&doc, dir)?;
    check_effects(&doc, pmm)?;
    Ok(doc)
}

pub(super) fn check_effects(doc: &mds_doc::Document, pmm: &Path) -> Result<(), String> {
    let (mme, dialog) = crate::mme::Mme::autoload_report(doc, Some(pmm));
    if let Some(message) = dialog {
        return Err(message);
    }
    mme.validate_effects(super::MME_BACKBUFFER)
}
