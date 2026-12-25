//! The effect mapping: what the rows of the mapping dialog say, and its edits. Everywhere `t` is
//! the offscreen target of the tab, `None` Main; `o` the place of the object in the scene; and `s`
//! the material, -1 the whole object.

use super::load;
use crate::mme::{live, Mme};
use mds_doc::Document;
use mds_formats::path::{self, Access};
use mds_mmert::emm::{self, Assignment};
use mds_mmert::host::OffscreenTarget;
use mds_mmert::scene::{self, Overrides, RowText, TurnObject, NO_OVERRIDES};
use std::path::{Path, PathBuf};

/// By what the overrides of a target are kept: the file of its effect and its name.
pub(crate) fn key(t: &OffscreenTarget) -> (PathBuf, String) {
    (t.file.clone(), t.name.clone())
}

fn as_stored(p: &str) -> PathBuf {
    PathBuf::from(p)
}

/// The last part of a path of either system.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or("")
}

/// The overrides of object `o` in target `t`.
fn overrides<'a>(mme: &'a Mme, t: &OffscreenTarget, o: usize) -> &'a Overrides {
    let m = mme.offscreen.get(&key(t));
    m.and_then(|m| m.get(&o)).unwrap_or(&NO_OVERRIDES)
}

fn overrides_mut<'a>(mme: &'a mut Mme, t: &OffscreenTarget, o: usize) -> &'a mut Overrides {
    let m = mme.offscreen.entry(key(t)).or_default();
    m.entry(o).or_default()
}

/// Object `o` as the turn of target `t` sees it, for the row text and the shown state.
fn turn_object<'a>(mme: &'a Mme, t: &OffscreenTarget, name: &'a str, o: usize) -> TurnObject<'a> {
    TurnObject {
        name,
        owner: t.owner == o,
        render_class: i32::from(t.carriers.get(o).copied().unwrap_or(false)),
        main: &mme.assignments[o],
        overrides: overrides(mme, t, o),
        resolve: &as_stored,
    }
}

/// Whether it is shown (`MmeOffscreenObjectShown` in a target).
pub(crate) fn shown(
    mme: &Mme,
    doc: &Document,
    t: Option<&OffscreenTarget>,
    o: usize,
    s: i32,
) -> bool {
    let Some(t) = t else {
        return mme.assignments[o].subset_shown(s);
    };
    let live = live(doc);
    let obj = turn_object(mme, t, file_name(&live[o].path), o);
    scene::shown(&t.rows, &obj, s)
}

/// `EffectTextForModel` (`mme_dlg.cpp:240`): the main tab's effect of subset `s`.
fn main_text(a: &Assignment, s: i32) -> String {
    if !a.subset_shown(s) {
        return "(hide)".into();
    }
    let p = a.subsets.get(&s).filter(|_| s >= 0).unwrap_or(&a.effect);
    if p.is_empty() {
        "(none)".into()
    } else {
        p.clone()
    }
}

/// `DlgOffscreenRowText` (`mme_dlg.cpp:383`).
pub(crate) fn tab_text(mme: &Mme, doc: &Document, t: &OffscreenTarget, o: usize, s: i32) -> String {
    let live = live(doc);
    let obj = turn_object(mme, t, file_name(&live[o].path), o);
    match scene::row_text(&t.rows, &obj, s) {
        RowText::Hide => "(hide)".into(),
        RowText::None => "(none)".into(),
        RowText::MainDefault => main_text(&mme.assignments[o], s),
        RowText::Effect(p) => p.to_string(),
    }
}

/// The access of the effect [`tab_text`] shows.
pub(crate) fn tab_access(
    mme: &Mme,
    doc: &Document,
    t: &OffscreenTarget,
    o: usize,
    s: i32,
) -> Access {
    let live = live(doc);
    let obj = turn_object(mme, t, file_name(&live[o].path), o);
    if scene::row_text(&t.rows, &obj, s) == RowText::MainDefault {
        let subset = if obj.main.subsets.contains_key(&s) {
            s
        } else {
            -1
        };
        return obj.main.access.get(subset);
    }
    scene::row_access(&obj, s).unwrap_or_else(|| t.access.clone())
}

/// `DlgWriteEffectForSelection` (`mme_dlg.cpp:780`): `effect`, `""` to unassign. On Main it also
/// shows what it is given to; in a target it is an override, `none` to unassign.
pub(crate) fn assign(mme: &mut Mme, t: Option<&OffscreenTarget>, o: usize, s: i32, effect: &str) {
    if let Some(t) = t {
        let value = if effect.is_empty() { "none" } else { effect };
        return overrides_mut(mme, t, o).assign(s, value.to_string());
    }
    let a = &mut mme.assignments[o];
    a.assign(s, effect.to_string());
    if !effect.is_empty() {
        show(mme, None, o, s, true);
    }
}

/// `DlgApplyShown` (`mme_dlg.cpp:741`).
pub(crate) fn show(mme: &mut Mme, t: Option<&OffscreenTarget>, o: usize, s: i32, on: bool) {
    let shows = match t {
        Some(t) => &mut overrides_mut(mme, t, o).shown,
        None if s < 0 => return mme.assignments[o].shown = on,
        None => &mut mme.assignments[o].subset_shows,
    };
    shows.insert(s, on);
}

/// `DlgResetWithDefaultFlow`: the whole object back to the effect that it gets at load, without
/// anything for its materials. In a target `DlgRemoveOffscreenRows` (`mme_dlg.cpp:363`): without
/// any override.
pub(crate) fn reset(mme: &mut Mme, doc: &Document, t: Option<&OffscreenTarget>, o: usize) {
    match t {
        Some(t) => {
            if let Some(m) = mme.offscreen.get_mut(&key(t)) {
                m.remove(&o);
            }
        }
        None => mme.reset(doc, o),
    }
}

/// `MmeEmdLoad`: the EMD at `path` over the assignment of each of `objects`.
pub(crate) fn load_emd(
    mme: &mut Mme,
    doc: &Document,
    path: &Path,
    objects: &[usize],
) -> Result<(), String> {
    let bytes = load::read(path)?;
    let name = path.to_string_lossy();
    let (emd, log) = emm::parse_emd(&bytes, &name);
    mme.log.borrow_mut().extend(log.into_iter().map(|l| l.text));
    let emd = emd.ok_or_else(|| format!("{name}: not an EMD file"))?;
    let live = live(doc);
    let exists = |p: &str| path::is_file(Path::new(p));
    for &o in objects {
        let materials = live.get(o).map_or(0, |l| l.materials);
        let r = emm::apply_emd(&emd, &name, materials, &mut mme.assignments[o], &exists);
        mme.log
            .borrow_mut()
            .extend(r.log.into_iter().map(|l| l.text));
    }
    Ok(())
}

/// `MmeEmdSave`: the EMD of object `o` for the file `path`.
pub(crate) fn emd(mme: &Mme, doc: &Document, o: usize, path: &Path) -> Vec<u8> {
    let n = live(doc).get(o).map_or(0, |l| l.materials);
    let cwd = path.parent().unwrap_or(Path::new(".")).to_string_lossy();
    emm::save_emd(&mme.assignments[o], &path.to_string_lossy(), n, 0, &cwd)
}

/// `MmeUiReloadAllEffects` (`mme_ui.cpp:614`): every effect compiles again from the assignment as
/// it is; the EMM is not read again.
pub(crate) fn reload(mme: &mut Mme) {
    mds_shader::apart::forget();
    // The C++ keeps the dialog's offscreen edits on the effect's targets, which load anew.
    mme.offscreen.clear();
    mme.unload();
}
