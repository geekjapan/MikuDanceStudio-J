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
use std::collections::BTreeSet;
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
fn tab_access(mme: &Mme, doc: &Document, t: &OffscreenTarget, o: usize, s: i32) -> Access {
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

/// The effect of a row of the dialog with its access, empty for one without. On Main a material
/// without one has that of the object, as in a frame.
pub(crate) fn assigned(
    mme: &Mme,
    doc: &Document,
    t: Option<&OffscreenTarget>,
    o: usize,
    s: i32,
) -> (String, Access) {
    let Some(t) = t else {
        let main = &mme.assignments[o];
        return match main.subsets.get(&s).filter(|p| !p.is_empty()) {
            Some(own) => (own.clone(), main.access.get(s)),
            None => (main.effect.clone(), main.access.get(-1)),
        };
    };
    let text = tab_text(mme, doc, t, o, s);
    let none = ["", "(none)", "(hide)", "none", "hide", "main_default"];
    match none.iter().any(|n| text.eq_ignore_ascii_case(n)) {
        true => Default::default(),
        false => (text, tab_access(mme, doc, t, o, s)),
    }
}

/// What a frame draws it with.
pub(crate) fn drawn(
    mme: &Mme,
    doc: &Document,
    t: Option<&OffscreenTarget>,
    o: usize,
    s: i32,
) -> Option<String> {
    let carries = t.is_some_and(|t| t.carriers.get(o) == Some(&true));
    let hidden = carries || !shown(mme, doc, t, o, s);
    let effect = assigned(mme, doc, t, o, s).0;
    (!hidden && !effect.is_empty()).then_some(effect)
}

/// The materials of the object that need not be as the object.
pub(crate) fn own_materials(mme: &Mme, t: Option<&OffscreenTarget>, o: usize) -> BTreeSet<i32> {
    let main = &mme.assignments[o];
    let mut own: BTreeSet<i32> = main.subsets.keys().copied().collect();
    own.extend(main.subset_shows.keys());
    if let Some(t) = t {
        let there = overrides(mme, t, o);
        own.extend(there.effects.keys());
        own.extend(there.shown.keys());
    }
    own.retain(|&s| s >= 0);
    own
}

/// `DlgWriteEffectForSelection` (`mme_dlg.cpp:780`): `effect`, `""` to unassign. In a target it is
/// an override, `none` to unassign.
pub(crate) fn assign(mme: &mut Mme, t: Option<&OffscreenTarget>, o: usize, s: i32, effect: &str) {
    if let Some(t) = t {
        let value = if effect.is_empty() { "none" } else { effect };
        return overrides_mut(mme, t, o).assign(s, value.to_string());
    }
    mme.assignments[o].assign(s, effect.to_string());
    settle(mme, o, s, effect);
}

/// What else an assignment on Main does (`MmeAssignEffect`, `emm_manager.cpp`): that of the whole
/// object takes the place of those of its materials, and what is given an effect is shown.
pub(crate) fn settle(mme: &mut Mme, o: usize, s: i32, effect: &str) {
    if s < 0 {
        mme.assignments[o].clear_subsets();
    }
    if !effect.is_empty() {
        show(mme, None, o, s, true);
    }
}

/// Whether [`assign`] would leave the effect of the row as it is.
pub(crate) fn has(mme: &Mme, t: Option<&OffscreenTarget>, o: usize, s: i32, effect: &str) -> bool {
    let main = &mme.assignments[o];
    let own = match t {
        Some(t) => overrides(mme, t, o).effects.get(&s),
        None if s < 0 => Some(&main.effect),
        None => main.subsets.get(&s),
    };
    let none = if t.is_some() { "none" } else { "" };
    own.is_some_and(|own| own == if effect.is_empty() { none } else { effect })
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

/// `DlgResetWithDefaultFlow`: the whole object without an effect, and without anything for its
/// materials; whether it is shown stays. In a target `DlgRemoveOffscreenRows` (`mme_dlg.cpp:363`):
/// without any override.
pub(crate) fn reset(mme: &mut Mme, t: Option<&OffscreenTarget>, o: usize) {
    match t {
        Some(t) => {
            if let Some(m) = mme.offscreen.get_mut(&key(t)) {
                m.remove(&o);
            }
        }
        None => {
            assign(mme, None, o, -1, "");
            mme.assignments[o].subset_shows.clear();
        }
    }
}

/// `MmeEmdLoad`: the EMD at `path` over the assignment of each of `objects`. Returns the effects
/// in it whose files are not there.
pub(crate) fn load_emd(
    mme: &mut Mme,
    doc: &Document,
    path: &Path,
    objects: &[usize],
) -> Result<Vec<String>, String> {
    let bytes = load::read(path)?;
    let name = path.to_string_lossy();
    let (emd, log) = emm::parse_emd(&bytes, &name);
    mme.log.borrow_mut().extend(log.into_iter().map(|l| l.text));
    let emd = emd.ok_or_else(|| format!("{name}: not an EMD file"))?;
    let live = live(doc);
    let exists = |p: &str| path::is_file(Path::new(p));
    let mut missing = BTreeSet::new();
    for &o in objects {
        let materials = live.get(o).map_or(0, |l| l.materials);
        let r = emm::apply_emd(&emd, &name, materials, &mut mme.assignments[o], &exists);
        mme.log
            .borrow_mut()
            .extend(r.log.into_iter().map(|l| l.text));
        missing.extend(r.missing);
    }
    Ok(missing.into_iter().collect())
}

/// `MmeEmdSave`: the EMD of object `o` for the file `path`.
pub(crate) fn emd(mme: &Mme, doc: &Document, o: usize, path: &Path) -> Vec<u8> {
    let n = live(doc).get(o).map_or(0, |l| l.materials);
    let cwd = path.parent().unwrap_or(Path::new(".")).to_string_lossy();
    emm::save_emd(&mme.assignments[o], &path.to_string_lossy(), n, 0, &cwd)
}

/// The effects of object `o` that do not come back from `bytes`, its [`emd`] for the file `path`.
pub(crate) fn lost_in_emd(mme: &Mme, o: usize, path: &Path, bytes: &[u8]) -> Vec<String> {
    let name = path.to_string_lossy();
    let mut back = Assignment::default();
    if let (Some(emd), _) = emm::parse_emd(bytes, &name) {
        emm::apply_emd(&emd, &name, i32::MAX, &mut back, &|_| true);
    }
    let cwd = path.parent().unwrap_or(Path::new(".")).to_string_lossy();
    emm::lost(&mme.assignments[o], &back, &cwd)
}

/// How many edits there are in the offscreen targets, of one object or of all.
pub(crate) fn overridden(mme: &Mme, object: Option<usize>) -> usize {
    let all = mme.offscreen.values().flatten();
    let all = all.filter(|(o, _)| object.is_none_or(|object| object == **o));
    all.map(|(_, own)| own.effects.len() + own.shown.len())
        .sum()
}

/// `MmeUiReloadAllEffects` (`mme_ui.cpp:614`): every effect compiles again from the assignment as
/// it is; the EMM is not read again.
pub(crate) fn reload(mme: &mut Mme) {
    mds_shader::apart::forget();
    // The C++ keeps the dialog's offscreen edits on the effect's targets, which load anew.
    mme.offscreen.clear();
    mme.unload();
}
