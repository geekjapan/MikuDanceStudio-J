//! The UI, one file per area of `tools/ui_inventory/inventory.tsv`. Read this first if you own
//! a UI slice.
//!
//! # Contract
//!
//! Each area file `src/ui/<area>.rs` (the inventory area with `-` as `_`) exposes exactly:
//!
//! * `pub fn actions() -> &'static [Action]`: the area's rows of the action table
//!   ([`crate::actions`]), one per inventory id the area implements or drops. Only ids of the
//!   area's own inventory rows go here (`tests/ui_coverage.rs` fails otherwise).
//! * `pub fn show(ui: &mut egui::Ui, ctx: &mut Ctx)`: draws the area where [`AREAS`] places it
//!   ([`Place`]). A menu area draws the items inside its menu; a panel area draws its controls.
//! * `pub fn pass(ui: &mut egui::Ui, ctx: &mut Ctx)`: runs once every window pass, before the
//!   panels and whether or not the area is visible, for input that belongs to no widget (held
//!   keys, dropped files, the close request).
//!
//! Buttons and menu items run their action through [`button`] / [`Ctx::run`], never the handler
//! directly, so every function goes through the table. One-shot key chords need no code in the
//! area: [`keys`] maps each key press to `key:<chord>` (then `key:<chord>@camera-mode` or
//! `@model-mode`) and runs the action with that id. The arrow keys are left to `timeline`,
//! which repeats them while held.
//!
//! A UI slice owns its area file and its tests, nothing else. Its area is done when every
//! inventory row of the area has an action; it then adds the area to [`COMPLETE`] (the one
//! shared line it touches), and `tests/ui_coverage.rs` keeps it complete.
//!
//! Per-area state that must outlive a pass goes into egui's memory under an id of the area
//! (`ui.data_mut(|d| d.get_temp_mut_or_default::<T>(egui::Id::unique(..)))`), not into shared structs.
//! Document state is changed only through [`Editor`] (`ctx.editor.apply(Command)` and the
//! playback and physics calls), which keeps the derived pose, physics and view in step.

use crate::actions::{self, Action};
use crate::editor::Editor;
use crate::transact::InHand;
use crate::viewport::WindowViewport;
use egui::{Event, Id, Key};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub mod accessory_panel;
pub mod background;
pub mod bone_panel;
pub mod camera_panel;
pub mod dialog;
pub mod edit;
pub mod expression;
pub mod file;
pub mod help;
pub mod light_panel;
pub mod mme;
pub mod mocap;
pub mod model_panel;
pub mod morph_panel;
pub mod physics;
pub mod play;
pub mod shadow_panel;
pub mod timeline;
pub mod view;
pub mod viewport;
// The mapping dialog lives in `mme.rs`, the one area file of the `mme` slice.
pub use mme::dialog as mme_dialog;

/// What an area's code gets each call.
pub struct Ctx<'a> {
    pub editor: &'a mut Editor,
    /// The wall clock of this pass, in milliseconds.
    pub now_ms: u64,
    /// egui's context in the window; `None` in tests.
    pub egui: Option<egui::Context>,
    /// The window's viewport; `None` in tests.
    pub viewport: Option<&'a mut WindowViewport>,
    /// The status line: the last error or notice.
    pub status: &'a mut String,
}

impl Ctx<'_> {
    /// Runs the action `id`; an error goes to the status line.
    pub fn run(&mut self, id: &str) {
        if let Err(e) = actions::run(self, id) {
            *self.status = e;
        }
    }

    pub fn enabled(&self, id: &str) -> bool {
        actions::enabled(self, id)
    }
}

/// A button (or menu item) for action `id`, greyed out when the action cannot run.
pub fn button(ui: &mut egui::Ui, ctx: &mut Ctx, id: &str, label: &str) {
    action_button(ui, ctx, id, label);
}

fn action_button(ui: &mut egui::Ui, ctx: &mut Ctx, id: &str, label: &str) -> Id {
    let r = ui.add_enabled(ctx.enabled(id), egui::Button::new(label));
    if r.clicked() {
        ctx.run(id);
    }
    r.id
}

/// Where the shell draws an area's `show`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A top-level menu with this title.
    Menu(&'static str),
    /// A row of the bottom panel.
    Bottom,
    /// A section of the right-hand panel, shown once the area has actions.
    Side,
    /// The central panel.
    Viewport,
    /// Windows over the central panel (`show` is called once per pass, after the viewport).
    Dialog,
}

/// PMM の options[1..=6] に保存する開閉状態と旧版の操作 ID。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Panel {
    slot: u8,
    collapse: &'static str,
    expand: &'static str,
}

impl Panel {
    const fn new(slot: u8, collapse: &'static str, expand: &'static str) -> Self {
        Self {
            slot,
            collapse,
            expand,
        }
    }

    fn set(self, ctx: &mut Ctx, expanded: bool) -> Result<(), String> {
        ctx.editor.apply(mds_doc::Command::SetPanelExpanded {
            panel: self.slot,
            expanded,
        })
    }
}

pub struct Area {
    /// The inventory area.
    pub name: &'static str,
    pub place: Place,
    panel: Option<Panel>,
    pub actions: fn() -> &'static [Action],
    pub show: fn(&mut egui::Ui, &mut Ctx),
    pub pass: fn(&mut egui::Ui, &mut Ctx),
}

impl Area {
    pub fn show_side(&self, ui: &mut egui::Ui, ctx: &mut Ctx) {
        // カメラ操作時の親選択欄とモデル操作時の数値欄は別のモードの開閉に従わない。
        let camera = camera_panel::in_camera_mode(ctx);
        let panel = self.panel.filter(|&p| {
            !matches!(
                (p, camera),
                (bone_panel::PANEL, true) | (camera_panel::PANEL, false)
            )
        });
        let open = panel.map(|p| ctx.editor.doc.pmm.settings.options[p.slot as usize] != 0);
        let response = egui::CollapsingHeader::new(self.name)
            .id_salt((self.name, panel.is_some()))
            .default_open(open.unwrap_or(true))
            .open(open)
            .show(ui, |ui| (self.show)(ui, ctx));
        if let Some(p) = panel.filter(|_| response.header_response.clicked()) {
            ctx.run(if open == Some(true) {
                p.collapse
            } else {
                p.expand
            });
        }
    }
}

macro_rules! area {
    ($name:literal, $module:ident, panel) => {
        Area {
            panel: Some($module::PANEL),
            ..area!($name, $module, Place::Side)
        }
    };
    ($name:literal, $module:ident, $place:expr) => {
        Area {
            name: $name,
            place: $place,
            panel: None,
            actions: $module::actions,
            show: $module::show,
            pass: $module::pass,
        }
    };
}

/// Every area, in menu-bar and panel order.
pub const AREAS: [Area; 21] = [
    area!("file", file, Place::Menu("File")),
    area!("edit", edit, Place::Menu("Edit")),
    area!("view", view, Place::Menu("View")),
    area!("background", background, Place::Menu("Background")),
    area!("expression", expression, Place::Menu("Expression")),
    area!("physics", physics, Place::Menu("Physics")),
    area!("mocap", mocap, Place::Menu("MoCap")),
    area!("help", help, Place::Menu("Help")),
    area!("mme", mme, Place::Menu("MMEffect")),
    area!("play", play, Place::Bottom),
    area!("timeline", timeline, Place::Bottom),
    area!("model-panel", model_panel, Place::Side),
    area!("camera-panel", camera_panel, panel),
    area!("light-panel", light_panel, panel),
    area!("accessory-panel", accessory_panel, panel),
    area!("bone-panel", bone_panel, panel),
    area!("morph-panel", morph_panel, panel),
    area!("shadow-panel", shadow_panel, panel),
    area!("viewport", viewport, Place::Viewport),
    area!("dialog", dialog, Place::Dialog),
    area!("mme-dialog", mme_dialog, Place::Dialog),
];

/// Areas whose every inventory row has an action.
pub const COMPLETE: &[&str] = &[
    "accessory-panel",
    "background",
    "bone-panel",
    "camera-panel",
    "dialog",
    "edit",
    "expression",
    "file",
    "help",
    "light-panel",
    "mme",
    "mocap",
    "model-panel",
    "morph-panel",
    "physics",
    "play",
    "shadow-panel",
    "timeline",
    "view",
    "viewport",
];

/// 停止時にキーが実行する操作名。矢印キーはタイムラインで長押しを扱う。
pub fn chord(key: Key, m: egui::Modifiers) -> Option<String> {
    shortcut(key, m, false).map(|(_, name)| name.to_owned())
}

// ConsumeKeyboardInput は一度に読み取ったキーをこの順で処理する。
// 修飾キーの優先順位は各操作で異なる。特に V は停止中の Ctrl、G は Shift が先。
fn shortcut(key: Key, m: egui::Modifiers, playing: bool) -> Option<(u8, &'static str)> {
    let ctrl = m.command || m.ctrl;
    Some(match key {
        Key::E if ctrl && m.shift && !m.alt => (0, "Ctrl+Shift+E"),
        Key::B => (1, "B"),
        Key::V if ctrl && !playing => (2, "Ctrl+V"),
        Key::V if m.shift => (2, "Shift+V"),
        Key::V => (2, "V"),
        Key::C => (3, if ctrl { "Ctrl+C" } else { "C" }),
        Key::CloseBracket => (4, "]"),
        Key::Delete => (5, "Delete"),
        Key::H => (6, "H"),
        Key::I => (7, "I"),
        Key::K => (8, "K"),
        Key::U => (9, "U"),
        Key::J => (10, "J"),
        Key::Tab => (11, if m.shift { "Shift+Tab" } else { "Tab" }),
        Key::Enter if m.alt => (12, "Alt+Enter"),
        Key::G if m.shift => (13, "Shift+G"),
        Key::G if ctrl => (13, "Ctrl+G"),
        Key::G => (13, "G"),
        Key::L => (14, "L"),
        Key::S if ctrl => (15, "Ctrl+S"),
        Key::P => (16, "P"),
        Key::F => (17, "F"),
        Key::X => (18, if ctrl { "Ctrl+X" } else { "X" }),
        Key::Z => (19, if ctrl { "Ctrl+Z" } else { "Z" }),
        Key::Enter => (20, "Enter"),
        Key::A => (21, "A"),
        Key::S => (22, "S"),
        Key::D => (23, "D"),
        Key::Escape => (24, "Esc"),
        Key::Num2 => (25, "Numpad2"),
        Key::Num4 => (26, "Numpad4"),
        Key::Num6 => (27, "Numpad6"),
        Key::Num8 => (28, "Numpad8"),
        Key::Num5 => (29, "Numpad5"),
        Key::Num0 => (30, "Numpad0"),
        Key::Num1 => (31, "Numpad1"),
        Key::R => (32, "R"),
        _ => return None,
    })
}

// ConsumeKeyboardInput はフォーカスとビューポートのどちらかが有効なら、
// 最小化の有無にかかわらず届いたキーを扱う。
fn app_focused(egui: &egui::Context) -> bool {
    egui.input(|i| i.focused || i.viewport().focused == Some(true))
}

fn shortcuts_available(egui: &egui::Context) -> bool {
    !dialog::modal(egui) && !edit::blocks_shortcuts(egui)
}

fn keyboard_active(egui: &egui::Context) -> bool {
    app_focused(egui) && shortcuts_available(egui)
}

fn viewport_active(egui: &egui::Context) -> bool {
    egui.input(|i| i.viewport().focused.unwrap_or(i.focused)) && shortcuts_available(egui)
}

/// Tab で移動する前後の編集を別々のパスで処理する。egui は同じパスの文字を
/// すべて現在の欄に渡すため、数値と Tab がまとめて届くと入力先が入れ替わる。
pub fn split_tab_input(ctx: &egui::Context, raw: &mut egui::RawInput) {
    let id = Id::unique("mds-tab-events");
    let pending = ctx.data_mut(|d| d.remove_temp::<Vec<Event>>(id));
    if !raw.focused && raw.viewport().focused != Some(true) {
        return;
    }
    // 同じバッチで復帰した場合、focused には復帰後の状態だけが残る。
    let mut start = 0;
    if let Some(lost) = raw
        .events
        .iter()
        .rposition(|e| matches!(e, Event::WindowFocused(false)))
    {
        start = lost + 1;
    } else if let Some(mut events) = pending {
        events.append(&mut raw.events);
        raw.events = events;
    }
    let mut last = None;
    for (i, e) in raw.events.iter().enumerate().skip(start) {
        let tab = match e {
            Event::Key {
                key, pressed: true, ..
            } => *key == Key::Tab,
            Event::Text(_)
            | Event::Paste(_)
            | Event::Cut
            | Event::Copy
            | Event::Ime(_)
            | Event::PointerButton { pressed: true, .. } => false,
            _ => continue,
        };
        if last == Some(true) || tab && last.is_some() {
            let tail = raw.events.split_off(i);
            ctx.data_mut(|d| d.insert_temp(id, tail));
            ctx.request_repaint();
            break;
        }
        last = Some(tab);
    }
}

// PumpPanelFocusChain の循環順は描画順と異なる。次のパスのキー処理は
// 描画より先なので、フォーカスのある欄だけ前後の移動先を記録しておく。
fn tab_group(ui: &egui::Ui, ids: &[Id]) {
    let Some(id) = ui.memory(|m| m.focused()) else {
        return;
    };
    let Some(i) = ids.iter().position(|&x| x == id) else {
        return;
    };
    let n = ids.len();
    remember_tab(ui, id, [ids[(i + 1) % n], ids[(i + n - 1) % n]]);
}

fn tab_to(ui: &egui::Ui, from: Id, to: Id) {
    if ui.memory(|m| m.has_focus(from)) {
        remember_tab(ui, from, [to, to]);
    }
}

fn remember_tab(ui: &egui::Ui, from: Id, targets: [Id; 2]) {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|d| d.insert_temp(from.with("mds-tab"), (pass, targets)));
}

fn panel_tab(ui: &egui::Ui, shift: Option<bool>) {
    let focus = ui.memory(|m| m.focused());
    let pass = ui.ctx().cumulative_pass_nr();
    let targets = focus.and_then(|id| {
        ui.data(|d| d.get_temp::<(u64, [Id; 2])>(id.with("mds-tab")))
            .filter(|(last, _)| *last + 1 == pass)
    });
    // ダイアログなど、パネルに属さない欄は egui の順序を使う。
    if focus.is_some() && targets.is_none() {
        return;
    }
    ui.memory_mut(|m| {
        // 初回の押下だけ移動し、長押し時も egui の標準移動を抑える。
        m.move_focus(egui::FocusDirection::None);
        if let (Some((_, ids)), Some(reverse)) = (targets, shift) {
            let next = ids[usize::from(reverse)];
            if focus != Some(next) {
                m.request_focus(next);
            }
        }
    });
}

/// Runs `f`, which opens the window `name` of the system and holds up this thread until it closes.
pub fn native<R>(name: &str, f: impl FnOnce() -> R) -> R {
    struct Closed;
    impl Drop for Closed {
        fn drop(&mut self) {
            *open_native() = None;
        }
    }
    *open_native() = Some(name.into());
    let _closed = Closed;
    f()
}

fn open_native() -> MutexGuard<'static, Option<String>> {
    static OPEN: Mutex<Option<String>> = Mutex::new(None);
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The window of the system that holds up the thread of the window, for the other threads.
pub(crate) fn native_window() -> Option<String> {
    open_native().clone()
}

/// The form that keeps the person from everything else, by its title.
pub(crate) fn blocking(egui: &egui::Context) -> Option<&'static str> {
    let title = edit::current(egui).map(|form| form.title);
    let title = title.or_else(|| dialog::blocking(egui))?;
    Some(help::pick(egui, title.0, title.1))
}

/// The open windows that a person works beside.
pub(crate) fn in_hand(egui: &egui::Context) -> Vec<InHand> {
    let mut windows = dialog::in_hand(egui);
    windows.extend(view::in_hand(egui));
    windows.extend(mme::in_hand(egui));
    windows
}

/// Whether a mouse button is down in the main window or in the separate one with the picture, whose
/// input is its own.
pub fn button_down(egui: &egui::Context) -> bool {
    let id = view::window::viewport_id();
    let down = |i: &egui::InputState| i.pointer.any_down();
    // To ask for the input of a window that is not there would make one.
    let separate = egui.input(|i| i.raw.viewports.contains_key(&id));
    egui.input(down) || separate && egui.input_for(id, down)
}

/// Runs the action of every key press of this pass (see the module doc).
pub fn keys(ui: &mut egui::Ui, ctx: &mut Ctx) {
    if !keyboard_active(ui.ctx()) {
        return;
    }
    let editing = ui.ctx().egui_wants_keyboard_input();
    let mut presses: Vec<_> = ui.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } => shortcut(*key, *modifiers, ctx.editor.playing()),
                _ => None,
            })
            .collect()
    });
    presses.sort_by_key(|&(order, _)| order);
    presses.dedup_by_key(|(order, _)| *order);
    if ui.input(|i| i.key_pressed(Key::Tab)) {
        let shift = presses.iter().find_map(|&(_, chord)| match chord {
            "Tab" => Some(false),
            "Shift+Tab" => Some(true),
            _ => None,
        });
        panel_tab(ui, shift);
    }
    for (_, chord) in presses {
        // PumpViewAndPlaybackShortcuts は入力欄の編集中でも保存だけは許可する。
        if editing && chord != "Ctrl+S" {
            continue;
        }
        if matches!(chord, "Tab" | "Shift+Tab") && !model_panel::can_cycle(ui.ctx(), ctx) {
            continue;
        }
        // PumpDeleteRebuild と PumpFrameLineShortcuts はメインのみ、
        // PumpFullscreenKeys はビューポートのみで受け取る。
        if matches!(chord, "Delete" | "H" | "I" | "K" | "U" | "J") && !ui.input(|i| i.focused) {
            continue;
        }
        if chord == "Alt+Enter" && !viewport_active(ui.ctx()) {
            continue;
        }
        // フレーム送りで録画している間は再生、別フレームへの貼り付け、全画面切替を送らない。
        if ctx.editor.recording.is_some() && matches!(chord, "P" | "F" | "Alt+Enter") {
            continue;
        }
        let mode = match ctx.editor.doc.pmm.settings.options[0] {
            0 => "model-mode",
            _ => "camera-mode",
        };
        let plain = format!("key:{chord}");
        let moded = format!("{plain}@{mode}");
        // P may have started or stopped playback earlier in this pass.
        if let Some(id) = [plain, moded].iter().find(|id| actions::enabled(ctx, id)) {
            ctx.run(id);
        }
    }
}
