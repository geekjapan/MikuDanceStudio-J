//! The `view` area: the View menu (`MDS_CMD_*` 211 to 299 in `src/window/command_dispatch.cpp`,
//! `command_view_menu.cpp` and `command_file_menu.cpp`), the three panel mirrors of its check
//! boxes (551, 552, 557), the frame volume slider 534, and the V, Shift+V, Alt+Enter and Esc keys
//! (`src/app/key_ladder.cpp:68` and `:79`, `src/app/pump_edit_keys.cpp:298`).
//!
//! PMM に保存する表示フラグと表示上限は文書だけに置き、メニューとパネルで同じ文書コマンドを使う。
//! 画面固有の設定は egui のメモリに保持する。
//! ビューポートのアンチエイリアスはメニュー 277 で切り替える。
//!
//! Through document commands: the output size dialog (212, `ScreenSizeDlgProc`,
//! `command_file_menu.cpp:436`; a [`super::edit::Form`] that stays open while the size is refused),
//! camera and lighting tracking (247, `command_file_menu.cpp:1769`, a check item on the PMM's
//! `follow_camera`), the modeless edge thickness dialog (253, `EdgeThicknessDlgProc`,
//! `command_view_menu.cpp:550`: the slider 0 to 200 sets the selected model's edge scale as it
//! moves) and the edge color (286, `command_view_menu.cpp:1464`: the color picker in a window).
//!
//! The window sets `EditState::max_texture_size` from the device for menu 212.

pub mod window;

use super::camera_panel::{atof, window_text};
use super::edit::{self, Form};
use super::help;
use super::Ctx;
use crate::actions::Action;
use crate::editor::Editor;
use crate::transact::InHand;
use egui::{Id, ViewportCommand};
use mds_doc::scope::Scope;
use mds_doc::{Command, Document};

/// The View menu's switches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewOptions {
    /// `fpsOverlayEnabled` (menu 211, check box 551); PMM `view.fps_overlay`.
    pub info: bool,
    /// `groundGridEnabled` (menu 215, check box 557); PMM `view.ground_grid`.
    pub axes: bool,
    /// `groundShadowEnabled` (menu 221); PMM `view.ground_shadow`.
    pub ground_shadow: bool,
    /// `projectedShadowBlendEnabled` (menu 254); PMM `physics.projected_shadow_blend`.
    pub ground_shadow_transparent: bool,
    /// `selfShadowEnabled` (menu 279); PMM `self_shadow_mode != 0`.
    pub self_shadow: bool,
    /// `fpsLimit` (menus 234 to 236): 1000, 30 or 60; PMM `view.fps_limit`.
    pub fps_limit: f32,
    /// 旧版の GroundShadowColor は PMM の投影材質とは別の作業領域。
    pub ground_shadow_gray: f32,
    pub ground_shadow_position: i32,
    pub ground_shadow_text: String,
    /// The ground shadow color dialog is open.
    pub shadow_color_dialog: bool,
    /// The edge thickness dialog (menu 253) is open.
    pub edge_dialog: bool,
    /// The edge color picker (menu 286) is open, with the color it shows.
    pub outline_dialog: Option<[u8; 3]>,
    /// `characterTransparentMode` (menu 214, V).
    pub transparent_models: bool,
    /// `modelNonDisplayMode` (menu 283, Shift+V).
    pub hide_models: bool,
    /// Multisample anti-aliasing (menu 277).
    pub antialias: bool,
    /// Mipmap, anisotropic filter (menu 298); checked at start (`ui_init.cpp`).
    pub mipmap: bool,
    /// `WireframeRenderingEnabled` (menu 287).
    pub wireframe: bool,
    /// `FullscreenMode` (menu 290, Alt+Enter, Esc).
    pub fullscreen: bool,
    /// 描画と視点操作を別窓に移す（メニュー 280）。
    pub separate_window: bool,
    /// 通常表示のタイムライン幅と主窓に対する比率。別窓の幅は保存しない。
    pub sidebar: Option<Sidebar>,
    /// Menu 281: that window above the others.
    pub on_top: bool,
    /// `FrameVolumeControlEnabled` (menu 299, check box 552).
    pub low_power: bool,
    /// `FrameNormalization`, 0 to 100; slider 534 shows `100 - FrameNormalization`.
    pub frame_normalization: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sidebar {
    pub width: i32,
    pub ratio: f32,
}

impl Sidebar {
    pub fn from_drag(x: i32, window: i32) -> Self {
        let width = x.max(250).min((window - 5).max(0));
        Self {
            width,
            ratio: width as f32 / window.max(1) as f32,
        }
    }

    pub fn resized(self, window: i32) -> i32 {
        ((f64::from(self.ratio) * f64::from(window)) as i32).max(250)
    }
}

pub(super) fn set_sidebar(ctx: &Ctx, sidebar: Sidebar) {
    if let Some(egui) = &ctx.egui {
        with(egui, |o| o.sidebar = Some(sidebar));
    }
}

impl ViewOptions {
    /// Puts `gray` into the ground shadow color dialog, with its slider and its box on it.
    pub(crate) fn put_shadow_gray(&mut self, gray: f32) {
        self.ground_shadow_gray = gray;
        self.ground_shadow_text = format!("{gray:.2}");
        self.ground_shadow_position = ((f64::from(gray) * 100.0) as i32).clamp(0, 200);
    }
}

/// The options that no document holds, in egui's memory: they stay across New and Open.
pub(crate) fn with<R>(egui: &egui::Context, f: impl FnOnce(&mut ViewOptions) -> R) -> R {
    egui.data_mut(|d| {
        f(
            d.get_temp_mut_or_insert_with(Id::unique("view-options"), || ViewOptions {
                antialias: true,
                mipmap: true,
                frame_normalization: 100,
                ..ViewOptions::default()
            }),
        )
    })
}

/// The current options: what the window shell and the renderer read.
pub fn options(egui: &egui::Context, editor: &Editor) -> ViewOptions {
    let p = &editor.doc.pmm;
    ViewOptions {
        info: p.view.fps_overlay != 0,
        axes: p.view.ground_grid != 0,
        ground_shadow: p.view.ground_shadow != 0,
        ground_shadow_transparent: p.physics.projected_shadow_blend != 0,
        self_shadow: p.self_shadow_mode != 0,
        fps_limit: p.view.fps_limit,
        ..with(egui, |o| o.clone())
    }
}

fn update<R>(ctx: &mut Ctx, f: impl FnOnce(&mut ViewOptions) -> R) -> Result<R, String> {
    let egui = ctx.egui.as_ref().ok_or("no window")?;
    Ok(with(egui, f))
}

macro_rules! flip {
    ($field:ident, $option:ident) => {
        |c: &mut Ctx| {
            let egui = c.egui.as_ref().ok_or("no window")?;
            let on = !options(egui, c.editor).$field;
            c.editor.apply(Command::SetViewOption {
                option: mds_doc::ViewOption::$option,
                on,
            })
        }
    };
    ($field:ident) => {
        |c: &mut Ctx| update(c, |o| o.$field = !o.$field)
    };
}

macro_rules! fps {
    ($limit:expr) => {
        |c: &mut Ctx| c.editor.apply(Command::SetFpsLimit($limit))
    };
}

const ACTIONS: &[Action] = &[
    Action::run("menu:211", flip!(info, Information), false),
    Action::run("ctl:551", flip!(info, Information), false),
    Action::run("menu:215", flip!(axes, CoordinateAxis), false),
    Action::run("ctl:557", flip!(axes, CoordinateAxis), false),
    Action::run("menu:221", flip!(ground_shadow, GroundShadow), false),
    Action::run(
        "menu:254",
        flip!(ground_shadow_transparent, GroundShadowTransparency),
        false,
    ),
    Action::run("menu:279", flip!(self_shadow, SelfShadow), false),
    Action::run("menu:248", open_shadow_color, false),
    Action::run("menu:212", screen_size, true),
    Action::run("menu:247", toggle_follow_camera, true),
    Action::run("menu:253", open_edge_thickness, true),
    Action::run("menu:286", open_outline_color, true),
    Action::run("menu:214", flip!(transparent_models), false),
    Action::run("key:V", flip!(transparent_models), false),
    Action::run("menu:283", flip!(hide_models), false),
    Action::run("key:Shift+V", flip!(hide_models), false),
    Action::run("menu:277", flip!(antialias), false),
    Action::run("menu:298", flip!(mipmap), false),
    Action::run("menu:287", flip!(wireframe), false),
    Action::run("menu:234", fps!(1000.0), false),
    Action::run("menu:235", fps!(30.0), false),
    Action::run("menu:236", fps!(60.0), false),
    Action::run("menu:299", flip!(low_power), false),
    Action::run("ctl:552", flip!(low_power), false),
    Action::run("menu:280", flip!(separate_window), false),
    Action::run("menu:281", flip!(on_top), false),
    Action::run("menu:290", toggle_fullscreen, false),
    Action::run("key:Alt+Enter", toggle_fullscreen, false),
    Action::run("key:Esc@fullscreen", leave_fullscreen, false),
    Action::inline("ctl:534"),
    Action::inline("mouse:sidebar-resize"),
];

pub fn actions() -> &'static [Action] {
    ACTIONS
}

fn open_shadow_color(ctx: &mut Ctx) -> Result<(), String> {
    update(ctx, |o| {
        if !o.shadow_color_dialog {
            o.shadow_color_dialog = true;
            o.put_shadow_gray(o.ground_shadow_gray);
        }
    })
}

/// Menu 212: the width and height boxes hold the render size (`"%3d"`); OK refuses a size above
/// the device's limit and leaves the dialog open.
fn screen_size(ctx: &mut Ctx) -> Result<(), String> {
    let s = &ctx.editor.doc.pmm.settings;
    let form = Form::new(("出力画面サイズ変更", "screen size"), |ctx, f| {
        ctx.editor.apply(Command::SetRenderSize {
            width: f[0].integer(),
            height: f[1].integer(),
        })
    })
    .field(("幅", "width"), format!("{:3}", s.render_width))
    .field(("高さ", "height"), format!("{:3}", s.render_height))
    .sticky();
    edit::open(ctx, form)
}

/// Menu 247 flips `followCameraEnabled`; the item shows it.
fn toggle_follow_camera(ctx: &mut Ctx) -> Result<(), String> {
    let on = ctx.editor.doc.pmm.appearance.follow_camera != 0;
    ctx.editor.apply(Command::SetFollowCamera(!on))
}

/// Menu 253: the dialog opens in model mode only, and once.
fn open_edge_thickness(ctx: &mut Ctx) -> Result<(), String> {
    edit::gated(ctx, edit::Mode::Model, "menu:253")?;
    update(ctx, |o| o.edge_dialog = true)
}

/// The slider of the edge thickness dialog at `position` (`WM_HSCROLL`: `TBM_GETPOS / 100.0`
/// into `SetEdgeThickness`, `command_view_menu.cpp:593`).
pub fn set_edge_thickness(ctx: &mut Ctx, position: u32) -> Result<(), String> {
    if ctx.editor.playing() {
        return Err("not while playing".into());
    }
    let v = f64::from(position.min(200)) / 100.0;
    ctx.editor.apply(Command::SetEdgeScale(v as f32))
}

/// Menu 286 opens the picker on the current color (`ChooseColorA` with `CC_RGBINIT`).
fn open_outline_color(ctx: &mut Ctx) -> Result<(), String> {
    let c = ctx.editor.doc.pmm.appearance.outline_color;
    let rgb = c.map(|v| v.clamp(0, 255) as u8);
    update(ctx, |o| o.outline_dialog = Some(rgb))
}

/// OK of the picker: the model outline color of every model (`SetModelColor`).
pub fn set_outline_color(ctx: &mut Ctx, rgb: [u8; 3]) -> Result<(), String> {
    ctx.editor.apply(Command::SetOutlineColor(rgb))
}

/// MicWndProc の WM_CLOSE は 280 のチェックだけを外す。
pub(super) fn close_separate_window(egui: &egui::Context) {
    with(egui, |o| o.separate_window = false);
}

pub(crate) fn set_fullscreen(egui: &egui::Context, on: bool) {
    with(egui, |o| o.fullscreen = on);
    egui.send_viewport_cmd(ViewportCommand::Fullscreen(on));
}

fn toggle_fullscreen(ctx: &mut Ctx) -> Result<(), String> {
    let egui = ctx.egui.as_ref().ok_or("no window")?;
    set_fullscreen(egui, !with(egui, |o| o.fullscreen));
    Ok(())
}

/// Esc while full screen (`PumpFullscreenKeys`, `pump_edit_keys.cpp:308`); nothing otherwise.
fn leave_fullscreen(ctx: &mut Ctx) -> Result<(), String> {
    let egui = ctx.egui.as_ref().ok_or("no window")?;
    if with(egui, |o| o.fullscreen) {
        set_fullscreen(egui, false);
    }
    Ok(())
}

/// Slider 534 at `position`: `FrameNormalization = 100 - position`
/// (`ui_scroll_mouse.cpp:108`).
pub fn set_frame_volume(ctx: &mut Ctx, position: u8) -> Result<(), String> {
    let egui = ctx.egui.as_ref().ok_or("no window")?;
    set_volume(egui, 100 - position.min(100));
    Ok(())
}

/// `FrameNormalization`, 0 to 100.
pub(crate) fn set_volume(egui: &egui::Context, level: u8) {
    with(egui, |o| o.frame_normalization = level);
    crate::audio::set_volume(level);
}

/// `(id, label_ja, label_en)` of the menu rows, mnemonics dropped.
pub const LABELS: &[(&str, &str, &str)] = &[
    ("menu:212", "出力サイズ", "screen size"),
    ("menu:280", "別窓", "separate window"),
    ("menu:281", "別窓最前列表示", "to the fore"),
    (
        "menu:247",
        "ﾓﾃﾞﾙ編集時ｶﾒﾗ･照明追従",
        "camera & lighting tracking",
    ),
    ("menu:211", "情報表示", "information display"),
    ("menu:215", "座標軸表示", "display coordinate axis"),
    ("menu:221", "地面影表示", "display ground shadow"),
    ("menu:248", "地面影色設定", "ground shadow color"),
    ("menu:254", "地面影色透明化", "transparent ground shadow"),
    (
        "menu:214",
        "半透明化(Vｷｰ)",
        "character transparent mode(V_key)",
    ),
    ("menu:283", "モデル非表示", "character Non-display mode"),
    ("menu:253", "エッジ太さ", "thickness of edge line"),
    ("menu:286", "エッジ色", "edge line color"),
    ("menu:277", "アンチエイリアス", "anti-aliasing"),
    (
        "menu:298",
        "ミップマップ(異方性フィルタ)",
        "mipmap(anisotropic)",
    ),
    ("menu:279", "セルフシャドウ表示", "self-shadow"),
    ("menu:287", "ワイヤーフレーム表示", "wire frame"),
    (
        "menu:290",
        "フルスクリーン表示(Alt+Enter)",
        "full screen(Alt+Enter)",
    ),
    ("menu:234", "fps無制限", "fps no limit"),
    ("menu:235", "30fps制限", "max fps restricted to 30fps"),
    ("menu:236", "60fps制限", "max fps restricted to 60fps"),
    ("menu:299", "省エネモード", "save CPU power"),
];

/// A menu item for `id` that shows `checked` (a check or a radio mark) and runs the action when
/// clicked; greyed out when the action cannot run.
fn item(ui: &mut egui::Ui, ctx: &mut Ctx, id: &str, checked: Option<bool>) {
    let en = help::english(ui.ctx());
    let &(_, ja, e) = LABELS
        .iter()
        .find(|l| l.0 == id)
        .unwrap_or_else(|| panic!("{id}: no label"));
    let label = if en { e } else { ja };
    let button = egui::Button::new(label).selected(checked.unwrap_or(false));
    if ui.add_enabled(ctx.enabled(id), button).clicked() {
        ctx.run(id);
    }
}

pub fn show(ui: &mut egui::Ui, ctx: &mut Ctx) {
    let o = options(ui.ctx(), ctx.editor);
    item(ui, ctx, "menu:212", None);
    ui.separator();
    item(ui, ctx, "menu:280", Some(o.separate_window));
    item(ui, ctx, "menu:281", Some(o.on_top));
    ui.separator();
    let follow = ctx.editor.doc.pmm.appearance.follow_camera != 0;
    item(ui, ctx, "menu:247", Some(follow));
    ui.separator();
    item(ui, ctx, "menu:211", Some(o.info));
    item(ui, ctx, "menu:215", Some(o.axes));
    ui.separator();
    item(ui, ctx, "menu:221", Some(o.ground_shadow));
    item(ui, ctx, "menu:248", None);
    item(ui, ctx, "menu:254", Some(o.ground_shadow_transparent));
    ui.separator();
    item(ui, ctx, "menu:214", Some(o.transparent_models));
    item(ui, ctx, "menu:283", Some(o.hide_models));
    ui.separator();
    let camera = ctx.editor.doc.pmm.settings.options[0] != 0;
    ui.add_enabled_ui(!camera, |ui| item(ui, ctx, "menu:253", None));
    item(ui, ctx, "menu:286", None);
    ui.separator();
    let available = ctx.viewport.as_ref().is_none_or(|v| v.supports_antialias());
    ui.add_enabled_ui(available, |ui| {
        item(ui, ctx, "menu:277", Some(available && o.antialias))
    });
    ui.separator();
    item(ui, ctx, "menu:298", Some(o.mipmap));
    ui.separator();
    item(ui, ctx, "menu:279", Some(o.self_shadow));
    ui.separator();
    item(ui, ctx, "menu:287", Some(o.wireframe));
    ui.separator();
    item(ui, ctx, "menu:290", Some(o.fullscreen));
    ui.separator();
    for (id, limit) in [("menu:234", 1000.0), ("menu:235", 30.0), ("menu:236", 60.0)] {
        item(ui, ctx, id, Some(o.fps_limit == limit));
    }
    ui.separator();
    item(ui, ctx, "menu:299", Some(o.low_power));
}

/// 旧版の再生ボタン横の縦スライダー。上端の位置 0 が最大音量。
pub(super) fn volume_slider(ui: &mut egui::Ui, ctx: &mut Ctx) {
    let mut level = options(ui.ctx(), ctx.editor).frame_normalization;
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = 57.;
        let slider = egui::Slider::new(&mut level, 0..=100)
            .vertical()
            .show_value(false);
        let label = help::pick(ui.ctx(), "WAV音量", "WAV volume");
        if ui
            .add(slider)
            .on_hover_text(format!("{label} {level}%"))
            .changed()
        {
            if let Err(e) = set_frame_volume(ctx, 100 - level) {
                *ctx.status = e;
            }
        }
    });
}

pub fn pass(ui: &mut egui::Ui, ctx: &mut Ctx) {
    let Some(egui) = ctx.egui.clone() else {
        return;
    };
    // The window can leave full screen by itself (the system button).
    if let Some(real) = ui.input(|i| i.viewport().fullscreen) {
        with(&egui, |o| o.fullscreen = real);
    }
    let esc = super::viewport_active(ui.ctx())
        && !egui.egui_wants_keyboard_input()
        && ui.input(|i| i.key_pressed(egui::Key::Escape) && i.modifiers.is_none());
    if esc && with(&egui, |o| o.fullscreen) {
        ctx.run("key:Esc@fullscreen");
    }
    let mut o = options(&egui, ctx.editor);
    if o.shadow_color_dialog {
        let mut open = true;
        let title = help::pick(&egui, "地面影色設定", "ground shadow color");
        egui::Window::new(title).open(&mut open).show(&egui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Slider::new(&mut o.ground_shadow_position, 0..=200).show_value(false),
                    )
                    .changed()
                {
                    o.ground_shadow_gray = (f64::from(o.ground_shadow_position) / 100.0) as f32;
                    o.ground_shadow_text = format!("{:.2}", o.ground_shadow_gray);
                    ctx.editor.message();
                }
                let edit = ui
                    .add(egui::TextEdit::singleline(&mut o.ground_shadow_text).desired_width(56.0));
                if edit.lost_focus()
                    && ui.input_mut(|i| i.consume_key(i.modifiers, egui::Key::Enter))
                {
                    // 旧版の Enter は存在しない 458 に TBM_SETPOS を送り、つまみは動かない。
                    o.ground_shadow_gray = atof(window_text(&o.ground_shadow_text, 8)) as f32;
                }
            });
        });
        with(&egui, |s| {
            s.ground_shadow_gray = o.ground_shadow_gray;
            s.ground_shadow_position = o.ground_shadow_position;
            s.ground_shadow_text = o.ground_shadow_text;
            s.shadow_color_dialog = open;
        });
    }
    if o.edge_dialog {
        edge_dialog(&egui, ctx);
    }
    if let Some(rgb) = o.outline_dialog {
        outline_dialog(&egui, ctx, rgb);
    }
}

/// The windows of this file that are open. That of the ground shadow color is not here: what it
/// holds is not in the document.
pub(super) fn in_hand(egui: &egui::Context) -> Vec<InHand> {
    let (edge, outline) = with(egui, |o| (o.edge_dialog, o.outline_dialog.is_some()));
    let edge = edge.then(|| InHand {
        name: help::pick(egui, "エッジ太さ設定", "thickness of edge line"),
        holds: holds_edge,
    });
    let outline = outline.then(|| InHand {
        name: help::pick(egui, "エッジ色", "edge line color"),
        holds: |before, after, _| {
            let color = |doc: &Document| doc.pmm.appearance.outline_color;
            color(before) != color(after)
        },
    });
    edge.into_iter().chain(outline).collect()
}

/// [`InHand::holds`] of the thickness of the edges of the selected model.
pub(super) fn holds_edge(before: &Document, after: &Document, _: &[Scope]) -> bool {
    let edge = |doc: &Document| doc.selected_model().map(|m| (m.slot, m.edge_scale));
    edge(before) != edge(after)
}

/// The title of the window of the ground shadow color, if it is open.
pub(crate) fn shadow_color_window(egui: &egui::Context) -> Option<&'static str> {
    let title = help::pick(egui, "地面影色設定", "ground shadow color");
    with(egui, |o| o.shadow_color_dialog).then_some(title)
}

/// Window of menu 253: the slider 0 to 200 and the value as `"%3.2f"`. It closes when the
/// selected model goes (camera mode, `DestroyWindow` of the C++ is the close button).
fn edge_dialog(egui: &egui::Context, ctx: &mut Ctx) {
    let Some(edge) = ctx.editor.doc.selected_model().map(|m| m.edge_scale) else {
        with(egui, |o| o.edge_dialog = false);
        return;
    };
    let mut position = ((f64::from(edge) * 100.0) as i64).clamp(0, 200) as u32;
    let mut open = true;
    let title = help::pick(egui, "エッジ太さ設定", "thickness of edge line");
    egui::Window::new(title).open(&mut open).show(egui, |ui| {
        if ui
            .add(egui::Slider::new(&mut position, 0..=200).show_value(false))
            .changed()
        {
            if let Err(e) = set_edge_thickness(ctx, position) {
                *ctx.status = e;
            }
        }
        ui.label(format!("{:3.2}", f64::from(position) / 100.0));
    });
    with(egui, |o| o.edge_dialog = open);
}

/// Window of menu 286: the picker with OK and cancel.
fn outline_dialog(egui: &egui::Context, ctx: &mut Ctx, mut rgb: [u8; 3]) {
    let (mut ok, mut cancel) = (false, false);
    let title = help::pick(egui, "エッジ色", "edge line color");
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .show(egui, |ui| {
            ui.color_edit_button_srgb(&mut rgb);
            ui.horizontal(|ui| {
                ok = ui.button("OK").clicked();
                cancel = ui.button(help::pick(egui, "ｷｬﾝｾﾙ", "cancel")).clicked();
            });
        });
    if ok {
        if let Err(e) = set_outline_color(ctx, rgb) {
            *ctx.status = e;
        }
    }
    with(egui, |o| o.outline_dialog = (!ok && !cancel).then_some(rgb));
}
