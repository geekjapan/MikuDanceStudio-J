//! The window shell on eframe: each pass answers a request to close ([`ui::file::Closing`]), runs
//! every area's `pass`, the key chords, one [`Editor::pump`], then draws the areas where
//! [`ui::AREAS`] places them. While the window is hidden only the first of these runs. The labels
//! are Japanese, so the window installs one CJK font of the system ([`CJK_FONTS`]) at start, and
//! it opens the sound output there (`mds_app::audio::open_device`).

use eframe::{egui, egui_wgpu};
use mds_app::agent::{Allowed, Gpu, Live};
use mds_app::editor::Editor;
use mds_app::file::Prompt;
use mds_app::ui::view::window::WindowConfig;
use mds_app::ui::{self, Ctx, Place, AREAS};
use mds_app::viewport::WindowViewport;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// `allowed`: lets agents in.
pub fn run(
    pmm: Option<PathBuf>,
    virtual_kinect: bool,
    allowed: Option<Allowed>,
) -> Result<(), String> {
    let editor = match &pmm {
        Some(path) => Editor::startup(path)?,
        None => Editor::empty(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MikuDanceStudio")
            .with_position([0.0, 0.0])
            .with_inner_size([1280.0, 720.0]),
        wgpu_options: egui_wgpu::WgpuConfiguration {
            wgpu_setup: egui_wgpu::WgpuSetup::CreateNew(mme_device()),
            ..Default::default()
        },
        ..Default::default()
    };
    let result = eframe::run_native(
        "MikuDanceStudio",
        options,
        Box::new(move |cc| {
            install_cjk_font(&cc.egui_ctx);
            #[cfg(target_os = "macos")]
            mds_app::quit::install(&cc.egui_ctx);
            ui::mocap::update(&cc.egui_ctx, |s| s.virtual_kinect = virtual_kinect);
            #[cfg(all(windows, feature = "dxopenni"))]
            ui::mocap::attach_window(cc);
            let root = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(PathBuf::from));
            if let Some(root) = &root {
                ui::help::set_english(&cc.egui_ctx, ui::help::startup_english(root));
            }
            // The passes run on this thread, which owns the sound (`mds_app::audio`).
            #[cfg(feature = "audio")]
            if let Err(e) = mds_app::audio::open_device() {
                eprintln!("mds-app: no sound: {e}");
            }
            let state = cc.wgpu_render_state.as_ref().ok_or("no wgpu renderer")?;
            let limits = state.device.limits();
            let max = limits.max_texture_dimension_2d as i32;
            let mut viewport = WindowViewport::new(state)?;
            let screenshot = Screenshot::from_env();
            let (mut editor, status) = ui::file::prepare_startup(
                editor,
                screenshot.is_none().then_some(&cc.egui_ctx),
                &mut viewport,
            );
            if let Some(dir) = &root {
                ui::mme::load_settings(dir, &mut editor);
            }
            if screenshot.is_some() && pmm.is_some() && editor.path.is_none() {
                return Err(status.into());
            }
            // 自動撮影は主画面を撮り、対話時の別窓設定を変更しない。
            let config = root
                .filter(|_| screenshot.is_none())
                .map(|dir| WindowConfig::load(&dir, &cc.egui_ctx, &editor));
            let gpu = Gpu {
                name: state.adapter.get_info().name,
                max_texture_size: limits.max_texture_dimension_2d,
                max_buffer_size: limits.max_buffer_size,
                antialias: viewport.supports_antialias(),
            };
            let live = allowed.map(|allowed| {
                let folder = mds_agent::endpoint::folder()?;
                Live::listen(allowed, &mut editor, &cc.egui_ctx, gpu, folder)
            });
            Ok(Box::new(App {
                #[cfg(all(windows, feature = "dxopenni"))]
                kinect_ctx: cc.egui_ctx.clone(),
                config,
                max_texture_size: [max; 2],
                viewport,
                status,
                editor,
                clock: Instant::now(),
                screenshot,
                closing: Default::default(),
                live: live
                    .transpose()
                    .map_err(|e| format!("agents cannot be let in: {e}"))?,
            }))
        }),
    )
    .map_err(|e| e.to_string());
    mds_app::audio::close_device();
    result
}

/// eframe と MME は同じデバイスで描画する。
fn mme_device() -> egui_wgpu::WgpuSetupCreateNew {
    let mut setup = egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    let base = setup.device_descriptor.clone();
    setup.device_descriptor = std::sync::Arc::new(move |adapter| {
        let mut d = base(adapter);
        d.required_features |= adapter.features() & mds_mmert::Gpu::OPTIONAL_FEATURES;
        d
    });
    setup
}

/// System fonts with the Japanese glyphs, by platform, first found wins: file and face index.
const CJK_FONTS: &[(&str, u32)] = &[
    ("/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc", 0),
    ("/System/Library/Fonts/Hiragino Sans GB.ttc", 0),
    ("/Library/Fonts/Arial Unicode.ttf", 0),
    ("C:\\Windows\\Fonts\\meiryo.ttc", 0),
    ("C:\\Windows\\Fonts\\YuGothM.ttc", 0),
    ("C:\\Windows\\Fonts\\msgothic.ttc", 0),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
    ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 0),
    (
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
        0,
    ),
    ("/usr/share/fonts/truetype/fonts-japanese-gothic.ttf", 0),
];

/// The first of [`CJK_FONTS`] as the fallback of egui's own fonts, which keep the Latin text;
/// with none, egui's fonts alone and a warning.
fn install_cjk_font(ctx: &egui::Context) {
    use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
    let Some((path, data, index)) = CJK_FONTS
        .iter()
        .find_map(|&(p, i)| Some((p, std::fs::read(p).ok()?, i)))
    else {
        eprintln!("mds-app: no CJK font found; Japanese labels will not show");
        return;
    };
    let families = [egui::FontFamily::Proportional, egui::FontFamily::Monospace]
        .map(|family| InsertFontFamily {
            family,
            priority: FontPriority::Lowest,
        })
        .to_vec();
    let data = egui::FontData::from_blob(std::sync::Arc::new(data), index);
    ctx.add_font(FontInsert::new(path, data, families));
}

struct App {
    #[cfg(all(windows, feature = "dxopenni"))]
    kinect_ctx: egui::Context,
    config: Option<WindowConfig>,
    editor: Editor,
    /// The device's largest texture, which bounds the render size (menu 212).
    max_texture_size: [i32; 2],
    viewport: WindowViewport,
    clock: Instant,
    status: String,
    screenshot: Option<Screenshot>,
    closing: ui::file::Closing,
    /// The agents that work in this window, if it was opened to them.
    live: Option<Live>,
}

/// `MDS_APP_SCREENSHOT=<png>`: play from the start; after [`Screenshot::AFTER_MS`], with
/// `MDS_APP_SAVE_AS=<pmm>` set, stop and save the scene there (through Ctrl+S, which playback
/// refuses); then write the window's own pixels to the PNG and quit (a capture where screen
/// recording is not allowed).
struct Screenshot {
    png: PathBuf,
    save_as: Option<PathBuf>,
    started: bool,
}

impl Screenshot {
    const AFTER_MS: u64 = 4000;

    fn from_env() -> Option<Screenshot> {
        Some(Screenshot {
            png: std::env::var_os("MDS_APP_SCREENSHOT")?.into(),
            save_as: std::env::var_os("MDS_APP_SAVE_AS").map(PathBuf::from),
            started: false,
        })
    }

    fn pass(&mut self, ui: &egui::Ui, ctx: &mut Ctx) -> bool {
        if !self.started {
            self.started = true;
            ctx.run("ctl:408");
        }
        if ctx.now_ms < Self::AFTER_MS {
            return false;
        }
        if let Some(path) = &self.save_as {
            if ctx.editor.playing() {
                ctx.run("ctl:408");
            }
            ctx.editor.path = Some(path.clone());
            ctx.run("key:Ctrl+S");
            eprintln!("mds-app: {}", ctx.status);
        }
        let png = self.png.clone();
        eprintln!("mds-app: screenshot scale {}", ui.ctx().pixels_per_point());
        ui.ctx().request_screenshot(move |image| {
            let [w, h] = image.size.map(|n| n as u32);
            let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
            let code = match std::fs::write(&png, mds_render::encode_png(w, h, &rgba)) {
                Ok(()) => 0,
                Err(e) => {
                    eprintln!("mds-app: {}: {e}", png.display());
                    1
                }
            };
            mds_app::audio::close_device();
            std::process::exit(code);
        });
        true
    }
}

impl eframe::App for App {
    fn on_exit(&mut self) {
        if let Some(live) = &mut self.live {
            live.close(&mut self.editor);
        }
        #[cfg(all(windows, feature = "dxopenni"))]
        ui::mocap::detach_window(&self.kinect_ctx);
        if let Some(config) = &self.config {
            if let Err(e) = config.save(&self.editor) {
                eprintln!("mds-app: mmconfig.ini: {e}");
            }
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let wait = self
            .editor
            .display_wait_ms(self.clock.elapsed().as_millis() as u64);
        let hidden = self.live.as_ref().is_some_and(Live::is_hidden);
        if wait > 0 && !hidden {
            std::thread::sleep(Duration::from_millis(wait));
        }
        ui::split_tab_input(ctx, raw);
    }

    fn logic(&mut self, egui: &egui::Context, _frame: &mut eframe::Frame) {
        let mut ctx = Ctx {
            editor: &mut self.editor,
            now_ms: self.clock.elapsed().as_millis() as u64,
            egui: Some(egui.clone()),
            viewport: Some(&mut self.viewport),
            status: &mut self.status,
        };
        if let Some(live) = &mut self.live {
            live.logic(&mut ctx);
            if live.may_close(ctx.editor) {
                return;
            }
        }
        self.closing
            .logic(&ctx, |ctx| ui::file::confirm(ctx, Prompt::Quit));
        #[cfg(target_os = "macos")]
        mds_app::quit::asks(&ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Some(live) = &mut self.live {
            live.draws();
        }
        // Set every pass: opening a scene builds a new document.
        self.editor.doc.edit.max_texture_size = Some(self.max_texture_size);
        self.editor.held = ui::button_down(ui.ctx());
        let mut ctx = Ctx {
            editor: &mut self.editor,
            now_ms: self.clock.elapsed().as_millis() as u64,
            egui: Some(ui.ctx().clone()),
            viewport: Some(&mut self.viewport),
            status: &mut self.status,
        };
        if self
            .screenshot
            .as_mut()
            .is_some_and(|s| s.pass(ui, &mut ctx))
        {
            self.screenshot = None;
        }
        for area in &AREAS {
            (area.pass)(ui, &mut ctx);
        }
        ui::keys(ui, &mut ctx);
        // Gate A of the physics (`Editor::low_power`): any input is a window message.
        let english = ui::dialog::current(ui.ctx()) == Some("IDD_ENGLISH_NAMES");
        ctx.editor.low_power = ui::view::options(ui.ctx(), ctx.editor).low_power && !english;
        if ui.input(|i| !i.events.is_empty()) {
            ctx.editor.message();
        }
        if let Err(e) = ctx.editor.pump(ctx.now_ms) {
            *ctx.status = e;
        }

        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                for area in &AREAS {
                    if let Place::Menu(title) = area.place {
                        ui.menu_button(title, |ui| (area.show)(ui, &mut ctx));
                    }
                }
            });
        });
        let bottom = egui::Panel::bottom("bottom").show(ui, |ui| {
            for area in AREAS.iter().filter(|a| a.place == Place::Bottom) {
                ui.horizontal(|ui| (area.show)(ui, &mut ctx));
            }
            ui.label(ctx.status.as_str());
            if let Some(live) = &mut self.live {
                live.show(ui, &mut ctx);
            }
        });
        if !ctx.editor.playing()
            && ctx.editor.doc.pmm.settings.options[0] == 0
            && ui.input(|i| {
                i.pointer
                    .button_double_clicked(egui::PointerButton::Secondary)
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|pos| bottom.response.rect.contains(pos))
            })
        {
            if let Err(error) = ui::model_panel::select_combo(&mut ctx, 0) {
                *ctx.status = error;
            }
        }
        let side: Vec<_> = AREAS
            .iter()
            .filter(|a| a.place == Place::Side && !(a.actions)().is_empty())
            .collect();
        if !side.is_empty() {
            egui::Panel::right("side").show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for area in side {
                        area.show_side(ui, &mut ctx);
                    }
                });
            });
        }
        ui::timeline::sidebar(ui, &mut ctx);
        egui::CentralPanel::default().show(ui, |ui| {
            for place in [Place::Viewport, Place::Dialog] {
                for area in AREAS.iter().filter(|a| a.place == place) {
                    (area.show)(ui, &mut ctx);
                }
            }
        });
        #[cfg(target_os = "macos")]
        mds_app::quit::asks(&ctx);
        // The C++ frame loop runs every pass: physics settles and plays without input.
        ui.ctx().request_repaint();
    }
}
