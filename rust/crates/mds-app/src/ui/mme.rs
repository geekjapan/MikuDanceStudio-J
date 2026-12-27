//! The `mme` area: the MMEffect menu (`third_party/mmeffect/res/MMEffect.rc`, dispatched by
//! `MmeMainWindowProc` in `third_party/mmeffect/src/mmeffect/mme_ui.cpp`) and its log window; and
//! in [`dialog`], the `mme-dialog` area: the effect mapping dialog (`mme_dlg.cpp`).
//!
//! The switches live in the editor's [`crate::mme::Mme`]; which windows are open, and the file
//! answers of the window-less runs, in [`STATE`].

pub(crate) mod settings;
pub use settings::load_settings;

use super::Ctx;
use crate::actions::Action;
use crate::edit::effect;
use crate::mme::ObjectKey;
use crate::transact::InHand;
use mds_doc::scope::Scope;
use mds_doc::Document;
use mds_formats::path::Access;
use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};
use std::path::PathBuf;

const ACTIONS: &[Action] = &[
    Action::run("menu:mme-40005", open_mapping, false),
    Action::run("menu:mme-40006", toggle_effects, false),
    Action::run("key:Ctrl+Shift+E", toggle_effects, false),
    Action::run("menu:mme-40001", toggle_auto_reload, false),
    Action::run("menu:mme-40022", toggle_auto_save, false),
    Action::run("menu:mme-40004", reload_all, false),
    Action::run("menu:mme-40002", open_log, false),
    Action::run("menu:mme-40003", open_about, false),
    Action::inline("dlg:IDD_MME_LOG"),
];

pub fn actions() -> &'static [Action] {
    ACTIONS
}

/// A row of the mapping dialog's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Row {
    /// `(default)`: the EMM's `Default` effect.
    Default,
    /// An object: an index into the assignments (models, then accessories).
    Object(usize),
    /// A material subset of a model, after Subset-Extract.
    Subset(usize, i32),
}

#[derive(Default)]
struct State {
    log: bool,
    about: bool,
    dialog: bool,
    ini: Option<PathBuf>,
    skip_checked: bool,
    /// The project and the objects that the rows below are of ([`dialog::follow`]).
    project: u64,
    objects: Vec<ObjectKey>,
    selected: BTreeSet<Row>,
    /// The objects Subset-Extract expanded.
    expanded: BTreeSet<usize>,
    /// The Apply button is enabled: an edit since the last Apply.
    dirty: bool,
    /// The default effect Cancel restores (taken at open and at Apply).
    default_snapshot: (String, Access),
    /// The answers of the file dialogs without a window, in order; `None` is a cancel.
    answers: VecDeque<Option<PathBuf>>,
    /// The text of the open Disassemble Effect window (40014).
    disassembly: Option<String>,
    /// The offscreen tab (1002): the file of the effect declaring the target and its name;
    /// `None` is Main.
    tab: Option<(PathBuf, String)>,
}

impl State {
    /// The mapping dialog as it opens on the scene of `ctx`.
    fn start_mapping(&mut self, ctx: &Ctx) {
        self.project = ctx.editor.project_since();
        self.objects = ctx.editor.mme.objects().to_vec();
        self.dirty = false;
        self.default_snapshot = ctx.editor.mme.default_effect();
        self.expanded.clear();
        self.selected.clear();
        self.tab = None;
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// Queues the answer of the next file dialog of the window-less runs.
pub fn answer(path: Option<PathBuf>) {
    STATE.with_borrow_mut(|s| s.answers.push_back(path));
}

/// Whether the log window (40002), the About box (40003) and the mapping dialog (40005) are open.
pub fn open_windows() -> [bool; 3] {
    STATE.with_borrow(|s| [s.log, s.about, s.dialog])
}

/// The mapping dialog. Its rows go by the place of the object in the scene.
pub(super) fn in_hand(egui: &egui::Context) -> Option<InHand> {
    let holds = |_: &Document, _: &Document, scopes: &[Scope]| {
        let mut scopes = scopes.iter();
        scopes.any(|s| matches!(s, Scope::Effects | Scope::Objects))
    };
    let name = super::help::pick(egui, "エフェクトファイル割り当て", "Map Effect File");
    open_windows()[2].then_some(InHand { name, holds })
}

/// Selects the rows of the mapping dialog (a click in the list, 1003).
pub fn select(rows: &[Row]) {
    STATE.with_borrow_mut(|s| s.selected = rows.iter().copied().collect());
}

/// Selects a tab of the mapping dialog (a click on the tab control, 1002): an offscreen target
/// by its effect file and name, `None` Main.
pub fn select_tab(tab: Option<(PathBuf, String)>) {
    STATE.with_borrow_mut(|s| s.tab = tab);
}

/// Whether Apply (1005) is enabled.
pub fn dirty() -> bool {
    STATE.with_borrow(|s| s.dirty)
}

fn english(ctx: &Ctx) -> bool {
    ctx.egui.as_ref().is_some_and(super::help::english)
}

fn mapping_id() -> egui::Id {
    egui::Id::unique("mme.mapping")
}

/// 40005 は開いている割当画面を前面に戻す。新規作成時だけ作業状態を初期化する。
fn open_mapping(ctx: &mut Ctx) -> Result<(), String> {
    STATE.with_borrow_mut(|s| {
        if !s.dialog {
            s.dialog = true;
            s.start_mapping(ctx);
        }
    });
    if let Some(egui) = &ctx.egui {
        egui.move_to_top(egui::LayerId::new(egui::Order::Middle, mapping_id()));
    }
    Ok(())
}

/// 40006 and Ctrl+Shift+E: `effectEnabled` flips (`mme_ui.cpp:367`, default on,
/// `mme_context.cpp:124`). The effects stay loaded and assigned.
fn toggle_effects(ctx: &mut Ctx) -> Result<(), String> {
    let s = &mut ctx.editor.mme.switches;
    s.enabled = !s.enabled;
    Ok(())
}

/// 40001: `g_autoReload` flips (`mme_ui.cpp:331`, default on, `mme_globals.cpp:59`).
fn toggle_auto_reload(ctx: &mut Ctx) -> Result<(), String> {
    let s = &mut ctx.editor.mme.switches;
    s.auto_reload = !s.auto_reload;
    Ok(())
}

/// 40022 は現在の保存動作を変更し、次回の起動設定にも反映する。
fn toggle_auto_save(ctx: &mut Ctx) -> Result<(), String> {
    let s = &mut ctx.editor.mme.switches;
    s.auto_save = !s.auto_save;
    settings::write(settings::AUTO_SAVE, s.auto_save)
}

/// 40028 が変更するのはダイアログ側のフラグ。SAS は起動時に読んだ値を使う。
fn toggle_skip_validation(_: &mut Ctx) -> Result<(), String> {
    let checked = STATE.with_borrow_mut(|s| {
        s.skip_checked = !s.skip_checked;
        s.skip_checked
    });
    settings::write(settings::SKIP, checked)
}

/// 40004.
fn reload_all(ctx: &mut Ctx) -> Result<(), String> {
    effect::reload(&mut ctx.editor.mme);
    Ok(())
}

fn open_log(_: &mut Ctx) -> Result<(), String> {
    STATE.with_borrow_mut(|s| s.log = true);
    Ok(())
}

fn open_about(_: &mut Ctx) -> Result<(), String> {
    STATE.with_borrow_mut(|s| s.about = true);
    Ok(())
}

/// The About text of `mme_ui.cpp:342` (the author's name decoded from Shift-JIS).
pub const ABOUT: &str = "MikuMikuEffect ver0.37 in MikuMikuDance\n(by 舞力介入Ｐ)";

/// A menu item of action `id`, with a check mark when `checked` is `Some(true)`.
fn item(ui: &mut egui::Ui, ctx: &mut Ctx, id: &str, ja: &str, en: &str, checked: Option<bool>) {
    let label = if english(ctx) { en } else { ja };
    let label = match checked {
        Some(true) => format!("✔ {label}"),
        Some(false) => format!("   {label}"),
        None => label.to_string(),
    };
    super::button(ui, ctx, id, &label);
}

pub fn show(ui: &mut egui::Ui, ctx: &mut Ctx) {
    let s = ctx.editor.mme.switches;
    item(
        ui,
        ctx,
        "menu:mme-40005",
        "特效配置(&M)",
        "Effect Mapping(&M)",
        None,
    );
    ui.separator();
    let enable = (
        "使用特效(&E)  Ctrl+Shift+E",
        "Enable Effect(&E)  Ctrl+Shift+E",
    );
    item(
        ui,
        ctx,
        "menu:mme-40006",
        enable.0,
        enable.1,
        Some(s.enabled),
    );
    let reload = ("自动更新(&O)", "Auto Reload(&O)");
    item(
        ui,
        ctx,
        "menu:mme-40001",
        reload.0,
        reload.1,
        Some(s.auto_reload),
    );
    let save = ("自动保存配置文件(&S)", "Auto Save Mapping File(&S)");
    item(ui, ctx, "menu:mme-40022", save.0, save.1, Some(s.auto_save));
    ui.separator();
    item(
        ui,
        ctx,
        "menu:mme-40004",
        "全部更新(&R)",
        "Reload All(&R)",
        None,
    );
    item(
        ui,
        ctx,
        "menu:mme-40002",
        "日志窗口(&L)",
        "Log Window(&L)",
        None,
    );
    ui.separator();
    let about = ("MMEffect版本信息(&A)", "About MMEffect(&A)");
    item(ui, ctx, "menu:mme-40003", about.0, about.1, None);
}

/// MmeLogWrite は入力ごとに CR、LF、CRLF を 1 改行にし、最後の行も CRLF で閉じる。
fn log_text(entries: &[String]) -> String {
    let mut text = String::new();
    for entry in entries {
        let entry = entry.split_once('\0').map_or(entry.as_str(), |(s, _)| s);
        for line in entry.replace("\r\n", "\n").split_terminator(['\r', '\n']) {
            text.push_str(line);
            text.push_str("\r\n");
        }
    }
    text
}

/// The log window (`IDD_MME_LOG`: the read-only log, Close) and the About box.
pub fn pass(ui: &mut egui::Ui, ctx: &mut Ctx) {
    let warnings = &ctx.editor.mme.warnings;
    let next = warnings.borrow().front().cloned();
    if let Some(message) = next {
        let dialog =
            egui::Modal::new(egui::Id::unique("mme-shader-warning")).show(ui.ctx(), |ui| {
                ui.heading("MikuMikuEffect");
                ui.label(message);
                ui.button("OK").clicked()
            });
        if dialog.inner || dialog.should_close() {
            warnings.borrow_mut().pop_front();
        }
    }
    let [mut log, mut about, _] = open_windows();
    if log {
        let mut text = log_text(&ctx.editor.mme.log.borrow());
        egui::Window::new("MMEffect Log")
            .open(&mut log)
            .show(ui.ctx(), |ui| {
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut text).interactive(false))
                    });
                if ui.button("Close").clicked() {
                    STATE.with_borrow_mut(|s| s.log = false);
                }
            });
        if !log {
            STATE.with_borrow_mut(|s| s.log = false);
        }
    }
    if about {
        egui::Window::new("About MikuMikuEffect")
            .open(&mut about)
            .collapsible(false)
            .show(ui.ctx(), |ui| {
                ui.label(ABOUT);
                if ui.button("OK").clicked() {
                    STATE.with_borrow_mut(|s| s.about = false);
                }
            });
        if !about {
            STATE.with_borrow_mut(|s| s.about = false);
        }
    }
}

/// The `mme-dialog` area: `IDD_MME_MAPPING` (`mme_dlg.cpp`), on the Main tab and on a tab per
/// offscreen target of the loaded effects (`DlgSyncTabs`, `mme_dlg.cpp:440`), where the edits
/// are the target's overrides of its `DefaultEffect` rows (`DlgUpsertOffscreenRow`, `:357`).
pub mod dialog {
    use super::{english, select_tab, Row, State, STATE};
    use crate::actions::Action;
    use crate::edit::effect::{self, file_name, key};
    use crate::mme::live;
    use crate::ui::Ctx;
    use mds_formats::path::Access;
    use mds_mmert::host::OffscreenTarget;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    const ACTIONS: &[Action] = &[
        Action::run("dlg:IDD_MME_MAPPING", super::open_mapping, false),
        Action::run("menu:mme-dialog-40009", open_emm, false),
        Action::run("menu:mme-dialog-40010", save_emm, false),
        Action::run("menu:mme-dialog-40016", open_emd, false),
        Action::run("menu:mme-dialog-40017", save_emd, false),
        Action::run("menu:mme-dialog-40011", close, false),
        Action::run("menu:mme-dialog-40007", set_effect, false),
        Action::run("menu:mme-dialog-40012", remove_effect, false),
        Action::run("menu:mme-dialog-40013", hide_show, false),
        Action::run("menu:mme-dialog-40008", reset_default, false),
        Action::run("menu:mme-dialog-40006", subset_extract, false),
        Action::run("menu:mme-dialog-40014", disassemble, false),
        Action::run("ctl:mme-dialog-1", close, false),
        Action::run("ctl:mme-dialog-2", cancel, false),
        Action::run("ctl:mme-dialog-1005", apply, false),
        Action::run("ctl:mme-dialog-1007", set_effect, false),
        Action::run("ctl:mme-dialog-1008", remove_effect, false),
        Action::run("ctl:mme-dialog-1011", hide_show, false),
        Action::inline("ctl:mme-dialog-1002"),
        Action::inline("ctl:mme-dialog-1003"),
        Action::inline("mouse:mme-dialog-dblclick"),
        Action::inline("drop:mme-dialog"),
        Action::run(
            "menu:mme-dialog-40028",
            super::toggle_skip_validation,
            false,
        ),
    ];

    pub fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn state<T>(f: impl FnOnce(&mut State) -> T) -> T {
        STATE.with_borrow_mut(f)
    }

    /// The file a dialog returns: the queued answer without a window, else the system dialog.
    fn pick(ctx: &Ctx, filter: &str, ext: &str, save: bool) -> Option<PathBuf> {
        if ctx.egui.is_none() {
            return state(|s| s.answers.pop_front().flatten());
        }
        let f = rfd::FileDialog::new().add_filter(filter, &[ext]);
        let choose = || if save { f.save_file() } else { f.pick_file() };
        let mut path = super::super::native(filter, choose)?;
        if save && path.extension().is_none() {
            path.set_extension(ext);
        }
        Some(path)
    }

    fn edited(ctx: &mut Ctx) {
        ctx.editor.mme.unload();
        state(|s| s.dirty = true);
    }

    /// After an edit of an offscreen tab the effects stay loaded.
    fn written(ctx: &mut Ctx, offscreen: bool) {
        match offscreen {
            true => state(|s| s.dirty = true),
            false => edited(ctx),
        }
    }

    /// The rows go by the place of their object in the scene, which changes under the open dialog:
    /// they stay with the objects that are still there, as `g_expanded` and the rows of the C++
    /// hold the models themselves. Another project starts the dialog anew.
    fn follow(ctx: &Ctx) {
        let now = ctx.editor.mme.objects();
        state(|s| {
            if s.dialog && s.project != ctx.editor.project_since() {
                s.start_mapping(ctx);
            }
            if !s.dialog || s.objects == now {
                return;
            }
            let was = std::mem::replace(&mut s.objects, now.to_vec());
            let place = |o: usize| now.iter().position(|object| was.get(o) == Some(object));
            let row = |row: &Row| match *row {
                Row::Default => Some(Row::Default),
                Row::Object(o) => place(o).map(Row::Object),
                Row::Subset(o, material) => place(o).map(|o| Row::Subset(o, material)),
            };
            s.selected = s.selected.iter().filter_map(row).collect();
            s.expanded = s.expanded.iter().filter_map(|&o| place(o)).collect();
        });
    }

    /// The selected rows, without the `(default)` row when `objects` or on an offscreen tab
    /// (`DlgCollectSelected`, `mme_dlg.cpp:603`).
    fn selected(ctx: &Ctx, objects: bool) -> Vec<Row> {
        follow(ctx);
        state(|s| {
            let objects = objects || s.tab.is_some();
            s.selected
                .iter()
                .copied()
                .filter(|r| !objects || *r != Row::Default)
                .collect()
        })
    }

    /// The object and subset (`-1` the whole object) of a row.
    fn subset_of(r: Row) -> Option<(usize, i32)> {
        match r {
            Row::Default => None,
            Row::Object(o) => Some((o, -1)),
            Row::Subset(o, s) => Some((o, s)),
        }
    }

    /// The offscreen target of the selected tab (`DlgCurrentOffscreen`, `mme_dlg.cpp:326`):
    /// `None` on Main, and when the tab's target is not loaded.
    pub fn current_tab(ctx: &Ctx) -> Option<OffscreenTarget> {
        follow(ctx);
        let tab = state(|s| s.tab.clone())?;
        let targets = ctx.editor.mme.offscreen_targets();
        targets.into_iter().find(|t| key(t) == tab)
    }

    /// `DlgOffscreenDefaultRowText` (`mme_dlg.cpp:393`): the target's rows.
    fn rows_text(t: &OffscreenTarget) -> String {
        let text: String = t.rows.iter().map(|(k, v)| format!("{k}={v}; ")).collect();
        if text.is_empty() {
            "*=none;".into()
        } else {
            text
        }
    }

    /// The selected whole-object rows (`DlgCollectSelected(true, true)`).
    fn whole_objects(ctx: &Ctx) -> Vec<usize> {
        selected(ctx, true)
            .into_iter()
            .filter_map(|r| match r {
                Row::Object(o) => Some(o),
                _ => None,
            })
            .collect()
    }

    /// 40009: `MmeEmmLoad` of the picked file.
    fn open_emm(ctx: &mut Ctx) -> Result<(), String> {
        let Some(path) = pick(ctx, "emm files(*.emm)", "emm", false) else {
            return Ok(());
        };
        let editor = &mut *ctx.editor;
        editor.mme.load_emm(&editor.doc, &path)?;
        edited(ctx);
        Ok(())
    }

    /// 40010: `MmeEmmSave` to the picked file.
    fn save_emm(ctx: &mut Ctx) -> Result<(), String> {
        let Some(path) = pick(ctx, "emm files(*.emm)", "emm", true) else {
            return Ok(());
        };
        let bytes = ctx.editor.mme.save_emm(&ctx.editor.doc);
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// 40016: `MmeEmdLoad` over every selected whole-object row (none selected: nothing).
    fn open_emd(ctx: &mut Ctx) -> Result<(), String> {
        let rows = whole_objects(ctx);
        if rows.is_empty() {
            return Ok(());
        }
        let Some(path) = pick(ctx, "emd files(*.emd)", "emd", false) else {
            return Ok(());
        };
        let editor = &mut *ctx.editor;
        effect::load_emd(&mut editor.mme, &editor.doc, &path, &rows)?;
        edited(ctx);
        Ok(())
    }

    /// 40017: `MmeEmdSave` of the one selected whole-object row (else nothing).
    fn save_emd(ctx: &mut Ctx) -> Result<(), String> {
        let [o] = whole_objects(ctx)[..] else {
            return Ok(());
        };
        let Some(path) = pick(ctx, "emd files(*.emd)", "emd", true) else {
            return Ok(());
        };
        let bytes = effect::emd(&ctx.editor.mme, &ctx.editor.doc, o, &path);
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// OK (1) and 40011: the assignments are live already; the dialog closes.
    fn close(_: &mut Ctx) -> Result<(), String> {
        state(|s| s.dialog = false);
        Ok(())
    }

    /// Cancel (2): the default effect of the snapshot again (`MmeEmmSetDefaultEffect`), then close.
    fn cancel(ctx: &mut Ctx) -> Result<(), String> {
        follow(ctx);
        let default = state(|s| s.default_snapshot.clone());
        ctx.editor.mme.restore_default(default);
        close(ctx)
    }

    /// Apply (1005): the default effect is snapshotted, the button greys out.
    fn apply(ctx: &mut Ctx) -> Result<(), String> {
        let default = ctx.editor.mme.default_effect();
        state(|s| {
            s.default_snapshot = default;
            s.dirty = false;
        });
        Ok(())
    }

    /// `DlgWriteEffectForSelection` (`mme_dlg.cpp:780`): `effect` (`""` to unassign) on every
    /// selected row, on an offscreen tab as the target's override.
    fn write_selection(ctx: &mut Ctx, effect: &str) {
        let tab = current_tab(ctx);
        let rows = selected(ctx, false);
        let mme = &mut ctx.editor.mme;
        for row in rows {
            match subset_of(row) {
                None => mme.set_default(effect.to_string()),
                Some((o, s)) => effect::assign(mme, tab.as_ref(), o, s, effect),
            }
        }
        written(ctx, tab.is_some());
    }

    /// 40007 and 1007: an `.fx` for the selection.
    fn set_effect(ctx: &mut Ctx) -> Result<(), String> {
        if selected(ctx, false).is_empty() {
            return Ok(());
        }
        if let Some(path) = pick(ctx, "effect files(*.fx)", "fx", false) {
            write_selection(ctx, &path.to_string_lossy());
        }
        Ok(())
    }

    /// 40012 and 1008: the selection unassigned.
    fn remove_effect(ctx: &mut Ctx) -> Result<(), String> {
        if !selected(ctx, false).is_empty() {
            write_selection(ctx, "");
        }
        Ok(())
    }

    /// 40013 and 1011 (`DlgToggleHideShowFlow`): hide every selected row when one is shown, else
    /// show them all.
    fn hide_show(ctx: &mut Ctx) -> Result<(), String> {
        let tab = current_tab(ctx);
        let rows: Vec<(usize, i32)> = selected(ctx, true)
            .into_iter()
            .filter_map(subset_of)
            .collect();
        let editor = &mut *ctx.editor;
        let shown = |&(o, s): &_| effect::shown(&editor.mme, &editor.doc, tab.as_ref(), o, s);
        let show = !rows.iter().any(shown);
        for (o, s) in rows {
            effect::show(&mut editor.mme, tab.as_ref(), o, s, show);
        }
        written(ctx, tab.is_some());
        Ok(())
    }

    /// 40008 (`DlgResetWithDefaultFlow`): the objects of the selection without an effect and
    /// without anything for their materials, on an offscreen tab without its overrides.
    fn reset_default(ctx: &mut Ctx) -> Result<(), String> {
        let tab = current_tab(ctx);
        let objects = selected_objects(ctx);
        if objects.is_empty() {
            return Ok(());
        }
        for o in objects {
            effect::reset(&mut ctx.editor.mme, tab.as_ref(), o);
        }
        written(ctx, tab.is_some());
        Ok(())
    }

    /// The objects of the selected rows; the row of a material counts for its object
    /// (`DlgCollectSelected(true, false)`).
    fn selected_objects(ctx: &Ctx) -> BTreeSet<usize> {
        let rows = selected(ctx, true).into_iter().filter_map(subset_of);
        rows.map(|(o, _)| o).collect()
    }

    /// 40006 (`DlgSubsetExtractFlow`): the objects of the selection expand into a row per
    /// material, or collapse when every one is expanded already. The new list has no selection.
    fn subset_extract(ctx: &mut Ctx) -> Result<(), String> {
        let objects = selected_objects(ctx);
        let models = ctx.editor.doc.pmm.models.len();
        state(|s| {
            let collapse = objects.iter().all(|o| s.expanded.contains(o));
            let mut changed = false;
            for o in objects.into_iter().filter(|&o| o < models) {
                changed |= match collapse {
                    true => s.expanded.remove(&o),
                    false => s.expanded.insert(o),
                };
            }
            if changed {
                s.selected.clear();
                s.dirty = true;
            }
        });
        Ok(())
    }

    /// `DlgSelectedEffectPath` (`mme_dlg.cpp:652`): the effect of the first selected row in
    /// list order, the object's own for a subset row; `""` for the `(default)` row or none. On
    /// an offscreen tab the row's text, unless it names no file.
    pub fn selected_effect(ctx: &Ctx) -> String {
        selected_assignment(ctx).0
    }

    /// [`selected_effect`] and the access it was assigned under.
    fn selected_assignment(ctx: &Ctx) -> (String, Access) {
        let mut rows = rows(ctx).into_iter();
        let row = state(|s| rows.find(|r| s.selected.contains(r)));
        let Some((o, s)) = row.and_then(subset_of) else {
            return Default::default();
        };
        let tab = current_tab(ctx);
        let s = if tab.is_some() { s } else { -1 };
        effect::assigned(&ctx.editor.mme, &ctx.editor.doc, tab.as_ref(), o, s)
    }

    /// 40014 (`DlgDisassembleFlow`, `mme_dlg.cpp:1459`): the selected row's effect in shader
    /// assembly, in the Disassemble Effect window; the window opens empty when there is none.
    fn disassemble(ctx: &mut Ctx) -> Result<(), String> {
        let (path, access) = selected_assignment(ctx);
        let text = match path.is_empty() {
            true => String::new(),
            false => ctx.editor.mme.disassemble(&path, &access),
        };
        state(|s| s.disassembly = Some(text));
        Ok(())
    }

    /// The text of the Disassemble Effect window, when it is open.
    pub fn disassembly() -> Option<String> {
        state(|s| s.disassembly.clone())
    }

    /// The dialog's `WM_DROPFILES`: one `.emm` loads, one `.fx`, `.fxm` or `.fxsub` goes to the
    /// selection; anything else is refused.
    pub fn drop_files(ctx: &mut Ctx, paths: &[PathBuf]) -> Result<(), String> {
        let [path] = paths else {
            return Err("Two or more files cannot be specified.".into());
        };
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase());
        match ext.as_deref() {
            Some("emm") => {
                let editor = &mut *ctx.editor;
                editor.mme.load_emm(&editor.doc, path)?;
                edited(ctx);
                Ok(())
            }
            Some("fx" | "fxm" | "fxsub") => {
                write_selection(ctx, &path.to_string_lossy());
                Ok(())
            }
            _ => Err("Please specify .fx file or .emm file.".into()),
        }
    }

    /// The list rows: `(default)`, then each object, with its subsets when expanded.
    pub fn rows(ctx: &Ctx) -> Vec<Row> {
        follow(ctx);
        let live = live(&ctx.editor.doc);
        let expanded = state(|s| s.expanded.clone());
        let mut rows = vec![Row::Default];
        for (o, l) in live.iter().enumerate() {
            rows.push(Row::Object(o));
            if expanded.contains(&o) {
                rows.extend((0..l.materials).map(|s| Row::Subset(o, s)));
            }
        }
        rows
    }

    /// The name and effect columns of `row` on the selected tab.
    pub fn row_text(ctx: &Ctx, row: Row) -> (String, String) {
        if let Some(t) = current_tab(ctx) {
            let (name, _) = main_row_text(ctx, row);
            let (mme, doc) = (&ctx.editor.mme, &ctx.editor.doc);
            return match row {
                Row::Default => (name, rows_text(&t)),
                Row::Object(o) => {
                    let live = live(doc);
                    let hidden = if effect::shown(mme, doc, Some(&t), o, -1) {
                        ""
                    } else {
                        " (hide)"
                    };
                    let name = format!("{}{hidden}", file_name(&live[o].path));
                    (name, effect::tab_text(mme, doc, &t, o, -1))
                }
                Row::Subset(o, s) => (name, effect::tab_text(mme, doc, &t, o, s)),
            };
        }
        main_row_text(ctx, row)
    }

    fn main_row_text(ctx: &Ctx, row: Row) -> (String, String) {
        let mme = &ctx.editor.mme;
        let live = live(&ctx.editor.doc);
        let none = |p: &str| {
            if p.is_empty() {
                "(none)".to_string()
            } else {
                p.to_string()
            }
        };
        match row {
            Row::Default => ("(default)".into(), none(&mme.default)),
            Row::Object(o) => {
                let name = live[o].path.rsplit(['\\', '/']).next().unwrap_or("");
                let a = &mme.assignments[o];
                let hidden = if a.shown { "" } else { " (hide)" };
                (format!("{name}{hidden}"), none(&a.effect))
            }
            Row::Subset(o, s) => {
                let a = &mme.assignments[o];
                let last = s + 1 == live[o].materials;
                let lead = if last { "  `--" } else { "  |--" };
                let effect = a
                    .subsets
                    .get(&s)
                    .cloned()
                    .unwrap_or_else(|| a.effect.clone());
                (format!("{lead} {s}:"), none(&effect))
            }
        }
    }

    pub fn show(ui: &mut egui::Ui, ctx: &mut Ctx) {
        if !state(|s| s.dialog) {
            return;
        }
        let en = english(ctx);
        let t = |ja: &'static str, e: &'static str| if en { e } else { ja };
        // DlgSyncSelectionState は選択行と、モデル単位の操作が可能な行を区別する。
        let enabled = !selected(ctx, false).is_empty();
        let whole = whole_objects(ctx).len();
        let expanded = state(|s| {
            let mut ids = s
                .selected
                .iter()
                .filter_map(|&r| subset_of(r).map(|v| v.0))
                .peekable();
            ids.peek().is_some() && ids.all(|o| s.expanded.contains(&o))
        });
        let mut open = true;
        let b = crate::ui::button;
        egui::Window::new(t("エフェクトファイル割り当て", "Map Effect File"))
            .id(super::mapping_id())
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button(t("文件(&F)", "File(&F)"), |ui| {
                        b(
                            ui,
                            ctx,
                            "menu:mme-dialog-40009",
                            t("导入设定(&O)", "Open(&O)"),
                        );
                        b(
                            ui,
                            ctx,
                            "menu:mme-dialog-40010",
                            t("保存设定(&S)", "Save(&S)"),
                        );
                        ui.separator();
                        let m = t("模型为单位导入设定(&M)", "Open by Model(&M)");
                        ui.add_enabled_ui(whole > 0, |ui| b(ui, ctx, "menu:mme-dialog-40016", m));
                        let n = t("模型为单位保存设定(&N)", "Save by Model(&N)");
                        ui.add_enabled_ui(whole == 1, |ui| b(ui, ctx, "menu:mme-dialog-40017", n));
                        ui.separator();
                        b(ui, ctx, "menu:mme-dialog-40011", t("关闭(&C)", "Close(&C)"));
                    });
                    ui.menu_button(t("编辑(&E)", "Edit(&E)"), |ui| {
                        ui.add_enabled_ui(enabled, |ui| {
                            let f = t("文件选择(&F)", "Set Effect File(&F)");
                            b(ui, ctx, "menu:mme-dialog-40007", f);
                            let n = t("解除(&N)", "Remove Effect(&N)");
                            b(ui, ctx, "menu:mme-dialog-40012", n);
                            let h = t("不显示/显示(&H)", "Hide/Show(&H)");
                            b(ui, ctx, "menu:mme-dialog-40013", h);
                            let r = t("重置为默认设定(&R)", "Reset with default(&R)");
                            b(ui, ctx, "menu:mme-dialog-40008", r);
                            ui.separator();
                            super::item(
                                ui,
                                ctx,
                                "menu:mme-dialog-40006",
                                "子集展开(&E)",
                                "Subset-Extract(&E)",
                                Some(expanded),
                            );
                        });
                    });
                    ui.menu_button(t("工具(&T)", "Tool(&T)"), |ui| {
                        // Enabled only when the first selected row has an effect (mme_dlg.cpp:1088).
                        let d = t("反编译特效文件(&D)", "Disassemble Effect(&D)");
                        let has = !selected_effect(ctx).is_empty();
                        ui.add_enabled_ui(has, |ui| b(ui, ctx, "menu:mme-dialog-40014", d));
                        ui.separator();
                        super::item(
                            ui,
                            ctx,
                            "menu:mme-dialog-40028",
                            "跳过设备验证(&S)",
                            "Skip Device Validation(&S)",
                            Some(state(|s| s.skip_checked)),
                        );
                    });
                });
                // The tab control (1002) and its caption (1004, `DlgRefreshCaption`,
                // `mme_dlg.cpp:423`).
                let current = current_tab(ctx);
                let targets = ctx.editor.mme.offscreen_targets();
                ui.horizontal(|ui| {
                    if ui.selectable_label(current.is_none(), "Main").clicked() {
                        select_tab(None);
                    }
                    for t in &targets {
                        let on = current.as_ref() == Some(t);
                        if ui.selectable_label(on, &t.name).clicked() {
                            select_tab(Some(key(t)));
                        }
                    }
                });
                let caption = current.as_ref().map(|t| t.description.as_str());
                ui.label(caption.unwrap_or("Main Render Target"));
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        egui::Grid::new("mme-dialog-list")
                            .striped(true)
                            .show(ui, |ui| {
                                ui.strong("Object");
                                ui.strong("Effect File");
                                ui.end_row();
                                for row in rows(ctx) {
                                    let (name, effect) = row_text(ctx, row);
                                    let on = state(|s| s.selected.contains(&row));
                                    let r = ui.selectable_label(on, name);
                                    ui.label(effect);
                                    ui.end_row();
                                    if r.clicked() {
                                        let add =
                                            ui.input(|i| i.modifiers.command || i.modifiers.shift);
                                        state(|s| {
                                            if !add {
                                                s.selected.clear();
                                            }
                                            if !s.selected.insert(row) {
                                                s.selected.remove(&row);
                                            }
                                        });
                                    }
                                    if r.double_clicked() {
                                        state(|s| s.selected = [row].into());
                                        ctx.run("menu:mme-dialog-40007");
                                    }
                                }
                            });
                    });
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        b(ui, ctx, "ctl:mme-dialog-1007", t("文件选择", "Set Effect"));
                        b(ui, ctx, "ctl:mme-dialog-1008", t("解除", "Remove Effect"));
                        b(
                            ui,
                            ctx,
                            "ctl:mme-dialog-1011",
                            t("不显示/显示", "Hide/Show"),
                        );
                    });
                    ui.separator();
                    b(ui, ctx, "ctl:mme-dialog-1", t("确定", "OK"));
                    b(ui, ctx, "ctl:mme-dialog-2", t("取消", "Cancel"));
                    let dirty = super::dirty();
                    ui.add_enabled_ui(dirty, |ui| {
                        b(ui, ctx, "ctl:mme-dialog-1005", t("更新", "Apply"))
                    });
                });
            });
        if !open {
            ctx.run("ctl:mme-dialog-2");
        }
        if let Some(mut text) = disassembly() {
            let (mut open, mut close) = (true, false);
            egui::Window::new("Disassemble Effect")
                .open(&mut open)
                .show(ui.ctx(), |ui| {
                    egui::ScrollArea::both().max_height(400.0).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut text)
                                .code_editor()
                                .interactive(false),
                        )
                    });
                    close = ui.button("Close").clicked();
                });
            if !open || close {
                state(|s| s.disassembly = None);
            }
        }
    }

    /// `MDS_APP_MME_TAB=<target>` opens the dialog when the window starts and selects the tab
    /// of the offscreen target of that name once its effect loads, for screenshots.
    fn startup(ctx: &mut Ctx) {
        thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
        if DONE.get() {
            return;
        }
        let Ok(want) = std::env::var("MDS_APP_MME_TAB") else {
            DONE.set(true);
            return;
        };
        if !state(|s| s.dialog) {
            ctx.run("dlg:IDD_MME_MAPPING");
        }
        let targets = ctx.editor.mme.offscreen_targets();
        if let Some(t) = targets.iter().find(|t| t.name == want) {
            select_tab(Some(key(t)));
            DONE.set(true);
        }
    }

    /// モデルレス画面と主画面が同じファイルを二度処理しないようにする。
    pub(crate) fn handles_drop(egui: &egui::Context) -> bool {
        if !state(|s| s.dialog) {
            return false;
        }
        let layer = egui::LayerId::new(egui::Order::Middle, super::mapping_id());
        egui.input(|i| i.pointer.hover_pos()).map_or_else(
            || egui.top_layer_id() == Some(layer),
            |pos| egui.layer_id_at(pos) == Some(layer),
        )
    }

    pub fn pass(ui: &mut egui::Ui, ctx: &mut Ctx) {
        startup(ctx);
        if !handles_drop(ui.ctx()) {
            return;
        }
        let paths: Vec<PathBuf> = ui.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if !paths.is_empty() {
            if let Err(e) = drop_files(ctx, &paths) {
                *ctx.status = e;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::log_text;

    #[test]
    fn log_preserves_history_with_one_crlf_per_line() {
        let mut entries = vec!["first\r\nsecond\nthird\rfourth".to_string()];
        let first = "first\r\nsecond\r\nthird\r\nfourth\r\n";
        assert_eq!(log_text(&entries), first);
        entries.extend(["error\n", "error\n", "", "\r\n\r", "end\0ignored"].map(str::to_owned));
        assert_eq!(
            log_text(&entries),
            format!("{first}error\r\nerror\r\n\r\n\r\nend\r\n")
        );
    }
}
