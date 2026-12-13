//! The window's viewport: one [`Renderer`] on eframe's wgpu device draws the editor's frame into
//! a texture this module owns, and egui shows that texture as a native texture. With effects on
//! ([`crate::mme`]) `mds-mmert` draws into the same texture on the same device. Nothing is read
//! back.

use crate::editor::Editor;
use eframe::egui_wgpu;
use mds_mmert::Gpu;
use mds_render::{Renderer, COLOR_FORMAT, DEPTH_FORMAT};
use wgpu::TextureFormatFeatureFlags as Flags;

/// d3d_init.cpp の優先順。wgpu には NONMASKABLE がないので最後は単一サンプル。
pub fn window_samples(color: Flags, depth: Flags) -> u32 {
    [8, 4, 2]
        .into_iter()
        .find(|&n| {
            color.contains(Flags::MULTISAMPLE_RESOLVE)
                && color.sample_count_supported(n)
                && depth.sample_count_supported(n)
        })
        .unwrap_or(1)
}

/// RefreshMainWindowViewport と同じく、収める側の辺を中心から左右または上下に等分する。
pub fn fit_viewport([l, t, r, b]: [i32; 4], [width, height]: [u32; 2]) -> [i32; 4] {
    if width == 0 || height == 0 || l >= r || t >= b {
        return [l, t, l, t];
    }
    let (w, h) = (i64::from(r - l), i64::from(b - t));
    let (rw, rh) = (i64::from(width), i64::from(height));
    let fitted = h * rw / rh;
    if w >= fitted {
        let center = l + (w / 2) as i32;
        let half = (fitted / 2) as i32;
        [center - half, t, center + half, b]
    } else {
        let center = t + (h / 2) as i32;
        let half = (w * rh / rw / 2) as i32;
        [l, center - half, r, center + half]
    }
}

#[derive(Clone, Copy, Default)]
pub struct ModelDisplay {
    pub transparent: bool,
    pub hidden: bool,
    pub disable_mipmaps: bool,
    pub wireframe: bool,
}

impl ModelDisplay {
    fn apply(self, editor: &Editor, stage: &mut mds_render::Stage) {
        stage.wireframe = self.wireframe;
        stage.disable_mipmaps = self.disable_mipmaps;
        stage.transparent_models = self.transparent;
        stage.hide_models = self.hidden
            && (editor.playing() || editor.doc.pmm.timeline.edit_mode >= 2)
            && stage.self_shadow.is_some_and(|s| s.mode > 0);
    }
}

pub struct Viewport {
    gpu: Gpu,
    renderer: Renderer,
    target: Option<(wgpu::Texture, wgpu::TextureView)>,
    /// When the last MME frame was drawn (its `ELAPSEDTIME`).
    last_mme: Option<std::time::Instant>,
}

impl Viewport {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Viewport, String> {
        Self::on_gpu(Gpu::from_device(device, queue, "window"))
    }

    fn on_gpu(gpu: Gpu) -> Result<Viewport, String> {
        Ok(Viewport {
            renderer: Renderer::new(&gpu.device, &gpu.queue)?,
            gpu,
            target: None,
            last_mme: None,
        })
    }

    /// Draws the editor's frame at `size` pixels. Returns the target and whether it is a new
    /// texture (the first draw or a new size).
    pub fn draw(
        &mut self,
        editor: &Editor,
        size: [u32; 2],
        sample_count: u32,
    ) -> Result<(&wgpu::Texture, &wgpu::TextureView, bool), String> {
        self.draw_with_models(editor, size, sample_count, ModelDisplay::default())
    }

    pub fn draw_with_models(
        &mut self,
        editor: &Editor,
        size: [u32; 2],
        sample_count: u32,
        models: ModelDisplay,
    ) -> Result<(&wgpu::Texture, &wgpu::TextureView, bool), String> {
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        if size.iter().any(|&v| v == 0 || v > limit) {
            return Err(format!("invalid viewport size {size:?} (limit {limit})"));
        }
        let resolution = editor.window_projection(size);
        let resized = self
            .target
            .as_ref()
            .is_none_or(|(t, _)| [t.width(), t.height()] != size);
        if resized {
            let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("viewport"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: COLOR_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            self.target = Some((texture, view));
        }
        let (texture, view) = self.target.as_ref().expect("target created above");
        editor.mme.retry_failed_device(&editor.doc, size, &self.gpu);
        if editor.mme.active() {
            let now = std::time::Instant::now();
            let elapsed = self.last_mme.map_or(0.0, |t| (now - t).as_secs_f32());
            self.last_mme = Some(now);
            let shot = editor.view(editor.shown_frame(), size, elapsed)?;
            let (doc, physics) = (&editor.doc, &editor.physics);
            editor.with_stage(size, &[[0.0, 0.0]], |_, stage| {
                let mut stage = if editor.playing() {
                    *stage
                } else {
                    crate::mme::edit_stage(doc, *stage)
                };
                models.apply(editor, &mut stage);
                editor.mme.render_into_with_stage(
                    &self.gpu,
                    doc,
                    physics,
                    &shot,
                    crate::mme::WindowTarget {
                        texture,
                        resolution,
                        samples: Some(sample_count),
                    },
                    stage,
                )
            })??;
            return Ok((texture, view, resized));
        }
        let renderer = &mut self.renderer;
        editor.with_stage(size, &[[0.0, 0.0]], |f, s| {
            let frame = mds_render::Frame {
                view: editor
                    .camera_view(resolution)
                    .with_edge_origin(crate::scene::state_camera(&editor.doc).target),
                ..*f
            };
            let mut stage = *s;
            models.apply(editor, &mut stage);
            renderer.render_into_with(view, &frame, &stage, sample_count)
        })??;
        Ok((texture, view, resized))
    }
}

/// The viewport fields `MediaAspect` reads when a background movie or picture loads, for the view
/// at `[left, top, right, bottom]` window pixels: the edges as `RefreshMainWindowViewport` keeps
/// them (`hideLeft` the right edge, `hideRight` the left one) and `viewScale = width * 1.2 / 1280`
/// (`src/window/ui_viewport_refresh.cpp:224`).
pub fn media_viewport([left, top, right, bottom]: [i32; 4]) -> mds_media::background::Viewport {
    mds_media::background::Viewport {
        hide_left: right,
        hide_right: left,
        hide_top: top,
        hide_bottom: bottom,
        view_scale: (f64::from(right - left) * 1.2 / f64::from(mds_render::picture::OVERLAY_WIDTH))
            as f32,
    }
}

/// A [`Viewport`] registered with eframe's egui renderer.
pub struct WindowViewport {
    viewport: Viewport,
    egui: egui_wgpu::RenderState,
    samples: u32,
    texture: Option<egui::TextureId>,
}

impl WindowViewport {
    pub fn new(egui: &egui_wgpu::RenderState) -> Result<WindowViewport, String> {
        let gpu = Gpu::from_device(&egui.device, &egui.queue, "window").with_adapter(&egui.adapter);
        let flags = |format| gpu.format_features(format).flags;
        Ok(WindowViewport {
            samples: window_samples(
                flags(COLOR_FORMAT) & flags(mds_mmert::MAIN_COLOR),
                flags(DEPTH_FORMAT),
            ),
            viewport: Viewport::on_gpu(gpu)?,
            egui: egui.clone(),
            texture: None,
        })
    }

    pub(crate) fn prepare_models<'a>(
        &mut self,
        meshes: impl IntoIterator<Item = &'a mds_render::Mesh>,
    ) -> Result<(), mds_render::ModelUploadError> {
        self.viewport.renderer.prepare_models(meshes)
    }

    /// Draws the editor's frame at `size` pixels and returns the egui texture that shows it.
    pub fn show(&mut self, editor: &Editor, size: [u32; 2]) -> Result<egui::TextureId, String> {
        self.show_with_antialias(editor, size, true)
    }

    pub fn supports_antialias(&self) -> bool {
        self.samples > 1
    }

    pub fn show_with_antialias(
        &mut self,
        editor: &Editor,
        size: [u32; 2],
        antialias: bool,
    ) -> Result<egui::TextureId, String> {
        self.show_with_models(editor, size, antialias, ModelDisplay::default())
    }

    pub(crate) fn show_with_models(
        &mut self,
        editor: &Editor,
        size: [u32; 2],
        antialias: bool,
        models: ModelDisplay,
    ) -> Result<egui::TextureId, String> {
        let samples = if antialias { self.samples } else { 1 };
        let (_, view, resized) = self
            .viewport
            .draw_with_models(editor, size, samples, models)?;
        let mut egui = self.egui.renderer.write();
        let filter = wgpu::FilterMode::Nearest;
        let id = match self.texture {
            Some(id) if resized => {
                egui.update_egui_texture_from_wgpu_texture(&self.egui.device, view, filter, id);
                id
            }
            Some(id) => id,
            None => egui.register_native_texture(&self.egui.device, view, filter),
        };
        self.texture = Some(id);
        Ok(id)
    }
}
