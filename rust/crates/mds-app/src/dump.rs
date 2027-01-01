//! `--frame-dump` creates the output directory and draws all MME frames.
//! `--mds-mme-dump` draws every frame and writes its PNG and post-draw MME probe for each
//! requested frame in an existing directory.
//! `--mds-frame-dump` and `--mds-frame-dump-4096` draw only the requested frames
//! (`src/tools/trace_mode.cpp`, `RunFrameDump`; arguments as `ParseTraceArgs` in
//! `src/tools/trace_args.hpp`). Loads the PMM as a document, moves the physics the way the C++
//! `RunFrameDump` moves it (the PMM load, then one frame-step pass, `PlaybackCatchup` +
//! `PhysicsFrame` at 30 fps, per frame: [`PhysicsScene::new`] and [`PhysicsScene::step`]), and
//! writes `<out-dir>/<pmm stem>-<frame>.png` at the C++ output size, 640x360, with the 8x sample
//! pattern: the models with their textures, the accessories, the self-shadow and ground shadow
//! of the PMM and its background picture ([`scene::with_stage`]).
//!
//! The C++ places the background picture in its main window's viewport and draws that quad into
//! the output unchanged (README of `tests/fixtures/rust/golden2`), so its picture depends on the
//! host's window. With no window, the dump places it in the output; `MDS_FRAME_DUMP_PICTURE_VIEWPORT
//! =<left>,<top>,<right>,<bottom>` names the viewport instead ([`Request::picture_viewport`]).
//!
//! MME 診断では全フレームを描画し、指定フレームのパラメーターを画像と一緒に記録する。
//! エフェクトがないときは最初の画像とオブジェクト情報だけを書き出して失敗を返す。
//! MME は描画の後にアニメーションテクスチャを更新する。読み込み時の描画で最初の画像を選ぶ。
//! 連続出力はフレーム 0 から毎回描画し、指定出力は保存位置での初回描画後に指定フレームだけ描画する。

mod paths;
mod probe;
pub use probe::{run_msaa_probe, run_probe, Probe};
mod mesh;
pub use mesh::run_mesh;
mod trace;
pub use trace::run_trace;

use crate::file;
use crate::mme::{Mme, View};
use crate::scene::{self, Assets, Shot};
use mds_media::movie::PlaybackState;
use mds_physics::PhysicsScene;
use mds_render::{encode_png, Gpu, Light, SelfShadow, ShadowMapSize, Stage, SAMPLES_8X};
use mds_scene::track::{evaluate_camera, evaluate_light, CameraMode, LightMode};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 360;
/// `kMaxTraceFrames`.
const MAX_FRAMES: u32 = 100_000;
/// The back buffer of the C++ MME dump that `ViewportRatio` targets are sized against: the
/// device of the oracle host's window (README of `tests/fixtures/rust/mmegold`). The picture is
/// its 640x360 corner.
pub const MME_BACKBUFFER: (u32, u32) = (3072, 1728);

pub struct Request {
    pub pmm: PathBuf,
    pub out: PathBuf,
    /// Strictly ascending.
    pub frames: Vec<u32>,
    /// 主ウィンドウの描画領域。背景と、録画開始前の MME の VIEWPORTPIXELSIZE に使う。
    /// 未指定時は出力画像の範囲。
    pub picture_viewport: Option<[f32; 4]>,
}

/// `<left>,<top>,<right>,<bottom>`.
pub fn parse_viewport(text: &str) -> Result<[f32; 4], String> {
    let v: Vec<f32> = text
        .split(',')
        .map(|n| n.trim().parse::<f32>())
        .collect::<Result<_, _>>()
        .map_err(|e| format!("picture viewport {text:?}: {e}"))?;
    v.try_into()
        .map_err(|_| format!("picture viewport {text:?}: four numbers"))
}

/// `ParseDecimal`: up to six decimal digits.
fn decimal(text: &str) -> Option<u32> {
    if text.is_empty() || text.len() > 6 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// The arguments after `--frame-dump`.
pub fn parse(args: &[String]) -> Result<Request, String> {
    parse_frames(
        args,
        "usage: mds-app --frame-dump <pmm> <out-dir> <frame>...",
    )
}

fn parse_frames(args: &[String], usage: &str) -> Result<Request, String> {
    let [pmm, out, frames @ ..] = args else {
        return Err(usage.into());
    };
    if out.is_empty() || frames.is_empty() || !pmm.to_ascii_lowercase().ends_with(".pmm") {
        return Err(usage.into());
    }
    let frames = frames
        .iter()
        .map(|f| decimal(f).filter(|&f| f < MAX_FRAMES))
        .collect::<Option<Vec<_>>>()
        .ok_or("frames are decimal numbers below 100000")?;
    if frames.windows(2).any(|w| w[0] >= w[1]) {
        return Err("frames must be strictly ascending".into());
    }
    Ok(Request {
        pmm: pmm.into(),
        out: out.into(),
        frames,
        picture_viewport: None,
    })
}

pub fn parse_mode(args: &[String], mode: Mode) -> Result<Request, String> {
    let usage = match mode {
        Mode::Continuous => return parse(args),
        Mode::Mme => "usage: mds-app --mds-mme-dump <pmm> <out-dir> <frame>...",
        Mode::Requested(ShadowMapSize::Texels4096) => {
            "usage: mds-app --mds-frame-dump-4096 <pmm> <out-dir> <frame>..."
        }
        Mode::Requested(_) => "usage: mds-app --mds-frame-dump <pmm> <out-dir> <frame>...",
    };
    let mut request = parse_frames(args, usage)?;
    (request.pmm, request.out) = paths::prepare(&request.pmm, &request.out, paths::Output::Images)?;
    Ok(request)
}

/// With effects, the Rust dump renders every frame like the C++ MME dump.
#[derive(Clone, Copy)]
pub enum Mode {
    Continuous,
    /// The C++ frame dumps render only requested frames and require an existing directory.
    Requested(ShadowMapSize),
    /// The C++ MME dump renders every frame and writes the post-draw effect parameters.
    Mme,
}

pub fn run(gpu: &Gpu, request: &Request) -> Result<(), String> {
    run_mode(gpu, request, Mode::Continuous)
}

// The native CLI opens a scene in the running application. A selected
// model with combo index zero switches to camera mode and refreshes the
// tracks at the saved frame before frame-step playback is armed.
fn open_for_playback(path: &Path) -> Result<mds_doc::Document, String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut doc = mds_doc::Document::startup();
    doc.load_scene(&bytes, |name| scene::read_model(dir, name).ok())
        .map_err(|e| e.to_string())?;
    if doc.pmm.timeline.current_frame < 0 {
        return Err("negative current frame".into());
    }
    if doc.pmm.models.is_empty() {
        return Err("the PMM loaded no model".into());
    }
    Ok(doc)
}

pub fn run_mode(gpu: &Gpu, request: &Request, mode: Mode) -> Result<(), String> {
    let native = !matches!(mode, Mode::Continuous);
    if native && !request.out.is_dir() {
        return Err(format!(
            "{}: expected an existing output directory",
            request.out.display()
        ));
    }
    let mut doc = match mode {
        Mode::Requested(_) | Mode::Mme => open_for_playback(&request.pmm)?,
        Mode::Continuous => file::read(&request.pmm)?,
    };
    let (mut mme, dialog) =
        Mme::autoload_report(&doc, Some(&request.pmm), native.then_some(MME_BACKBUFFER));
    if let (true, Some(message)) = (native, dialog) {
        return Err(message);
    }
    mme.backbuffer = Some(MME_BACKBUFFER);
    let result = render_dump(gpu, request, mode, &mut doc, &mme);
    if matches!(mode, Mode::Mme) {
        if let Err(error) = &result {
            eprintln!("{error}");
        }
        eprint!("MikuMikuEffect  ver.0.37\r\n\r\nDevice: {}\r\nShaderVersion: vs_3_0, ps_3_0\r\n\r\n\r\n", gpu.adapter);
        for entry in mme.log.borrow().iter() {
            for line in entry.lines() {
                eprint!("{line}\r\n");
            }
        }
        return result.map_err(|_| "mds-frame-dump: render or save failed".into());
    }
    result
}

fn render_dump(
    gpu: &Gpu,
    request: &Request,
    mode: Mode,
    doc: &mut mds_doc::Document,
    mme: &Mme,
) -> Result<(), String> {
    let shadow_map = match mode {
        Mode::Requested(size) => size,
        Mode::Continuous | Mode::Mme => ShadowMapSize::default(),
    };
    let [l, t, r, b] = request
        .picture_viewport
        .unwrap_or([0.0, 0.0, WIDTH as f32, HEIGHT as f32]);
    doc.edit.viewport = Some(crate::viewport::media_viewport(
        [l, t, r, b].map(|v| v as i32),
    ));
    let dir = request.pmm.parent().unwrap_or(Path::new("."));
    let assets = match mode {
        Mode::Requested(_) | Mode::Mme => checked_assets(doc, dir)?,
        Mode::Continuous => Assets::load(doc, dir)?,
    };
    let mut physics = PhysicsScene::first_paint(&doc.pmm, |p| scene::read_model(dir, p))?;
    if !mme.active() || matches!(mode, Mode::Continuous) {
        physics.arm_frame_step();
    }
    let stem = request
        .pmm
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("PMM file name")?;
    std::fs::create_dir_all(&request.out).map_err(|e| format!("{}: {e}", request.out.display()))?;
    // SelectShadowMapSize releases the old map before playback. The first requested
    // frame must recreate it. Subsequent frames may turn shadows off and retain it.
    let first = request.frames.first().copied().ok_or("no frames")?;
    let check_map = matches!(mode, Mode::Requested(ShadowMapSize::Texels4096));
    let draws_shadow = requested_shadow(doc, first).is_some();
    // 旧診断で一時ファイルを開けないディレクトリ衝突は同じ順序で返す。
    // 同名の通常ファイルは上書きせず、実際の保存には専用の一時ファイルを使う。
    let check_path = |path: &Path| {
        let temp = path.with_added_extension("tmp");
        if !matches!(mode, Mode::Continuous) && temp.is_dir() {
            return Err(format!("{}: is a directory", temp.display()));
        }
        Ok(())
    };
    let write = |frame: u32, seconds: f32, px: &[u8]| {
        let path = Path::new(&request.out).join(format!("{stem}-{frame}.png"));
        check_path(&path)?;
        file::write_atomic(&path, |out| {
            out.write_all(&encode_png(WIDTH, HEIGHT, px))
                .map_err(|e| e.to_string())
        })?;
        if check_map && frame == first && !draws_shadow {
            return Err("the self-shadow map was not created at 4096 texels square".into());
        }
        if matches!(mode, Mode::Mme) {
            let probe = request.out.join(format!("{stem}-{frame}.mme.txt"));
            check_path(&probe)?;
            file::write_atomic(&probe, |out| {
                mme.write_probe(out, frame, seconds)
                    .map_err(|e| e.to_string())
            })?;
            if !mme.has_probe_effects() {
                return Err(format!("mds-mme-dump: frame {frame}: no MME effect loaded"));
            }
        }
        Ok(())
    };
    let saved = doc.pmm.timeline.current_frame;
    if mme.active() {
        let rendered = run_mme(doc, mme, &mut physics, request, &assets, mode, write);
        if rendered.is_ok() || !matches!(mode, Mode::Mme) || mme.active() {
            return rendered;
        }
        // Runtime startup failed on the warm-up draw. The native app still saves its base scene.
    }
    let mut at = 0;
    for &frame in &request.frames {
        while at < frame {
            physics
                .step()
                .map_err(|e| format!("frame {}: {e}", at + 1))?;
            at += 1;
        }
        let (prepared, [r, g, b, x, y, z]) =
            dump_view(doc, &physics, frame, mode, CameraMode::Seek)?;
        let camera = scene::camera_frame(prepared);
        let light = Light {
            color: [r, g, b],
            direction: [x, y, z],
        };
        let shot = Shot {
            physics: &physics,
            frame,
            camera: &camera,
            view_offset: prepared.offset,
            size: [WIDTH, HEIGHT],
            samples: &SAMPLES_8X,
            picture_viewport: request.picture_viewport,
        };
        let px = scene::with_stage_at(
            doc,
            &assets,
            &shot,
            light,
            movie_time(mode, saved, frame),
            |f, s| {
                let self_shadow = match mode {
                    Mode::Continuous => s.self_shadow,
                    Mode::Requested(_) | Mode::Mme => requested_shadow(doc, frame),
                };
                mds_render::render_frame_with(
                    gpu,
                    &scene::output_frame(f, matches!(mode, Mode::Continuous)),
                    &Stage {
                        shadow_map,
                        self_shadow,
                        ..*s
                    },
                )
            },
        )??;
        write(frame, physics.scene.cursor, &px)?;
    }
    Ok(())
}

fn checked_media(doc: &mds_doc::Document, dir: &Path) -> Result<scene::CheckedMedia, String> {
    scene::checked_media(doc, dir).map_err(|(path, e)| {
        let reason = match e {
            scene::MediaIssue::Wave(e) => e.to_string(),
            scene::MediaIssue::Movie(e) => e.message(true),
            scene::MediaIssue::Picture(e) => e,
        };
        format!("{}: {reason}", path.display())
    })
}

fn checked_assets(doc: &mds_doc::Document, dir: &Path) -> Result<Assets, String> {
    let meshes = scene::meshes(doc, dir)?;
    let accessories = Assets::load_accessories(doc, dir);
    let media = checked_media(doc, dir)?;
    let assets = Assets {
        meshes,
        accessories,
        picture: media.picture,
        movie: media.movie,
    };
    if let Some(i) = assets.accessories.iter().position(Option::is_none) {
        return Err(format!(
            "could not load accessory: {}",
            doc.pmm.accessories[i].path.text
        ));
    }
    Ok(assets)
}

/// Before the first playback step, and with camera follow off in model mode,
/// the editor keeps the shadow settings from the saved cursor.
fn requested_shadow(doc: &mds_doc::Document, frame: u32) -> Option<SelfShadow> {
    let pmm = &doc.pmm;
    if pmm.self_shadow_mode == 0 {
        return None;
    }
    if frame == 0 || (pmm.settings.options[0] == 0 && pmm.appearance.follow_camera == 0) {
        return (doc.edit.self_shadow_mode != 0).then_some(SelfShadow {
            mode: doc.edit.self_shadow_mode,
            distance: pmm.physics_interval,
        });
    }
    mds_render::scene::stage_at(pmm, frame).self_shadow
}

// 旧診断コマンドは PMM の読込時に AVI の表示面を用意する。
// ArmFrameStep 後の RenderFrameScene は AviBgOverlayRefresh を呼ばない。
fn movie_time(mode: Mode, saved: i32, frame: u32) -> PlaybackState {
    let current_frame = match mode {
        Mode::Requested(_) | Mode::Mme => saved,
        Mode::Continuous => frame as i32,
    };
    PlaybackState {
        current_frame,
        ..Default::default()
    }
}

/// RefreshMainWindowViewport は投影に出力寸法、描画に主ウィンドウの矩形を使う。
fn opening_viewport(
    doc: &mds_doc::Document,
    request: &Request,
) -> Option<mds_mmert::host::Viewport> {
    let settings = &doc.pmm.settings;
    let w = u32::try_from(settings.render_width).ok()?;
    let h = u32::try_from(settings.render_height).ok()?;
    let [l, t, r, b] = request
        .picture_viewport
        .unwrap_or([0.0, 0.0, WIDTH as f32, HEIGHT as f32]);
    let size = ((r - l) as u32, (b - t) as u32);
    (w > 0 && h > 0 && size.0 > 0 && size.1 > 0).then_some(mds_mmert::host::Viewport {
        resolution: (w, h),
        size,
    })
}

fn run_mme(
    doc: &mut mds_doc::Document,
    mme: &Mme,
    physics: &mut PhysicsScene,
    request: &Request,
    assets: &Assets,
    mode: Mode,
    write: impl Fn(u32, f32, &[u8]) -> Result<(), String>,
) -> Result<(), String> {
    let frames = &request.frames;
    let last = *frames.last().ok_or("no frames")?;
    let initial_frame = match mode {
        Mode::Continuous => 0,
        Mode::Requested(_) | Mode::Mme => doc.pmm.timeline.current_frame as u32,
    };
    let mut draw = |physics: &PhysicsScene, playback: Option<u32>, elapsed: f32| {
        let frame = playback.unwrap_or(initial_frame);
        let (prepared, light) = dump_view(
            doc,
            physics,
            playback.unwrap_or(0),
            mode,
            CameraMode::Playback,
        )?;
        let camera = scene::camera_frame(prepared);
        let view = View {
            camera: &camera,
            view_offset: prepared.offset,
            shadow_map: match mode {
                Mode::Continuous | Mode::Mme => ShadowMapSize::default(),
                Mode::Requested(size) => size,
            },
            shadow_map_display: false,
            light,
            frame,
            elapsed,
            size: [WIDTH, HEIGHT],
        };
        let mut stage = mds_render::scene::stage_at(&doc.pmm, frame);
        let mut viewport = None;
        if !matches!(mode, Mode::Continuous) {
            stage.self_shadow = requested_shadow(doc, playback.unwrap_or(0));
            if playback.is_none() {
                stage = crate::mme::edit_stage(doc, stage);
                viewport = opening_viewport(doc, request);
            }
        }
        assets.with_background(
            doc,
            view.size,
            request.picture_viewport,
            movie_time(mode, initial_frame as i32, frame),
            stage,
            |stage| {
                let pixels = mme.render_in_viewport(
                    doc,
                    physics,
                    &view,
                    stage,
                    !matches!(mode, Mode::Continuous),
                    viewport,
                )?;
                Ok::<_, String>(if matches!(mode, Mode::Continuous) {
                    crate::mme::opaque_readback(pixels)
                } else {
                    pixels
                })
            },
        )?
    };
    // 旧診断では読込中の描画に保存姿勢を使う。再生直後に消えるモデルも
    // ここで MME に値を残す。エフェクトの起動に失敗した場合も標準描画へ進める。
    let first = draw(physics, None, 0.0);
    if !matches!(mode, Mode::Continuous) {
        physics.arm_frame_step();
    }
    first?;
    if matches!(mode, Mode::Mme) {
        // RunFrameDump はロード時の描画に加えて、再生に移った直後にも描画する。
        draw(physics, Some(0), 0.0)?;
    }
    // MmeUpdateFrameTime takes the first playback draw's elapsed time from
    // the clock and subsequent draws' deltas from the playback cursor.
    let started = std::time::Instant::now();
    let mut previous = None;
    let mut requested = frames.iter().copied().peekable();
    for frame in 0..=last {
        if frame > 0 {
            physics.step().map_err(|e| format!("frame {frame}: {e}"))?;
        }
        let save = requested.peek() == Some(&frame);
        let elapsed = match mode {
            Mode::Requested(_) if !save => continue,
            Mode::Requested(_) => {
                let seconds = frame as f32 / 30.0;
                previous.replace(seconds).map_or_else(
                    || started.elapsed().as_millis() as f32 / 1000.0,
                    |old| seconds - old,
                )
            }
            Mode::Mme => {
                let seconds = physics.scene.cursor;
                seconds - previous.replace(seconds).unwrap_or(seconds)
            }
            Mode::Continuous if frame == 0 => 0.0,
            Mode::Continuous => 1.0 / 30.0,
        };
        let px = draw(physics, Some(frame), elapsed)?;
        if save {
            requested.next();
            write(frame, physics.scene.cursor, &px)?;
        }
    }
    if !matches!(mode, Mode::Mme) {
        for line in mme.log.borrow().iter() {
            eprintln!("mme: {line}");
        }
    }
    Ok(())
}

/// RunFrameDump arms playback at frame zero, then PlaybackPoseAdvance updates the
/// global tracks only in camera mode or while following the camera.
fn dump_view(
    doc: &mut mds_doc::Document,
    physics: &PhysicsScene,
    frame: u32,
    mode: Mode,
    legacy_camera: CameraMode,
) -> Result<(mds_doc::CameraFrame, [f32; 6]), String> {
    let camera_mode = doc.pmm.settings.options[0] != 0;
    let track_active = camera_mode || doc.pmm.appearance.follow_camera != 0;
    let sample = match mode {
        Mode::Requested(_) | Mode::Mme if frame == 0 => {
            // InitGlobalTracks positions the cursors but keeps the camera and light.
            if track_active {
                doc.pmm.camera_state[3..5].fill(0.0);
            }
            if camera_mode {
                // The PMM loader previously ran RefreshLightPanel at the saved frame.
                let saved = f64::from(doc.pmm.timeline.current_frame);
                doc.pmm.light_state =
                    evaluate_light(&doc.pmm.light, saved, LightMode::FrameSeek)
                        .ok_or_else(|| format!("light track at saved frame {saved}"))?;
            }
            None
        }
        Mode::Requested(_) | Mode::Mme if track_active => {
            // PlaybackPoseAdvance multiplies in f32 before its milliframe adjustment.
            let mut at = f64::from(physics.scene.cursor * 30.0);
            let scaled = at * 1000.0;
            if scaled.fract() >= 0.5 {
                at = scaled.ceil() / 1000.0;
            }
            Some((at, CameraMode::Playback, LightMode::Playback))
        }
        Mode::Requested(_) | Mode::Mme => None,
        Mode::Continuous => {
            doc.pmm.settings.options[0] = 1;
            let light = match legacy_camera {
                CameraMode::Seek => LightMode::FrameSeek,
                CameraMode::Playback => LightMode::Playback,
            };
            Some((f64::from(frame), legacy_camera, light))
        }
    };
    if let Some((at, camera_mode, light_mode)) = sample {
        let camera = evaluate_camera(&doc.pmm.camera, at, camera_mode)
            .ok_or_else(|| format!("camera track at frame {frame}"))?;
        doc.commit_camera_sample(&camera);
        doc.pmm.light_state = evaluate_light(&doc.pmm.light, at, light_mode)
            .ok_or_else(|| format!("light track at frame {frame}"))?;
    }
    let anchors = mds_doc::camera_anchors(doc, &physics.scene.models);
    Ok((doc.prepare_camera_frame(anchors, true), doc.pmm.light_state))
}

#[cfg(test)]
mod tests {
    use super::{parse, parse_viewport};

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn saved_shadow_key_controls_the_initial_view() {
        let bytes = include_bytes!("../../../../tests/fixtures/rust/golden2/selfshadow.pmm");
        let mut pmm = mds_formats::pmm::Pmm::read(bytes).unwrap();
        pmm.physics_interval = 0.075;
        for camera_mode in [0, 1] {
            pmm.settings.options[0] = camera_mode;
            pmm.appearance.follow_camera = 0;
            // 本家 9.32 で確認した距離の保持に合わせ、末尾のキーを参照する (#370)。
            for (cursor, expected) in [(29, 1), (30, 2), (31, 2), (60, 2)] {
                pmm.timeline.current_frame = cursor;
                let mut doc = mds_doc::Document::startup();
                doc.load_scene(&pmm.write().unwrap(), |_| None).unwrap();
                let shadow = super::requested_shadow(&doc, 0).unwrap();
                assert_eq!(shadow.mode, expected);
                assert_eq!(shadow.distance, if expected == 2 { 0.005 } else { 0.01125 });
                if camera_mode == 0 {
                    assert_eq!(
                        super::requested_shadow(&doc, 30).unwrap().distance,
                        shadow.distance
                    );
                }
            }
        }
    }

    #[test]
    fn arguments_follow_the_cpp_parser() {
        let r = parse(&args(&["a.PMM", "out", "0", "150", "599"])).unwrap();
        assert_eq!(r.frames, [0, 150, 599]);
        for bad in [
            &["a.pmm", "out"][..],
            &["a.pmx", "out", "0"],
            &["a.pmm", "", "0"],
            &["a.pmm", "out", "5", "5"],
            &["a.pmm", "out", "100000"],
            &["a.pmm", "out", "-1"],
            &["a.pmm", "out", "1234567"],
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad:?}");
        }
        assert_eq!(
            parse_viewport("259, 94,2544,1378"),
            Ok([259.0, 94.0, 2544.0, 1378.0])
        );
        assert!(parse_viewport("1,2,3").is_err() && parse_viewport("1,2,3,x").is_err());
    }
}
