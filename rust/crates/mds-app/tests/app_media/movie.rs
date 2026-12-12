//! 背景 AVI が画像の上に合成され、表示・再生・記録で正しいサンプルを使うか調べる。
use super::{run, scratch, stage};
use mds_app::dump::{self, Mode, Request};
use mds_app::editor::Editor;
use mds_app::ui::dialog::{AviFormat, AviSettings};
use mds_formats::pmm::Pmm;
use mds_formats::text::FixedSjis;
use mds_media::avi::{AviWriter, Config};
use mds_render::{Gpu, Image, Renderer};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const CLIP: [[u8; 3]; 4] = [[227, 27, 9], [27, 214, 22], [11, 53, 248], [230, 184, 41]];
const STILL: [u8; 3] = [31, 72, 96];
const SIZE: [u32; 2] = [160, 90];

fn stored(text: &str) -> FixedSjis<256> {
    let mut raw = [0; 256];
    raw[..text.len()].copy_from_slice(text.as_bytes());
    FixedSjis {
        raw,
        text: text.to_owned(),
    }
}

fn scene(folder: &Path, fps: u32) -> PathBuf {
    stage(folder);
    let file = fs::File::create(folder.join("movie.avi")).unwrap();
    let mut movie = AviWriter::new(
        file,
        Config {
            width: 8,
            height: 4,
            fps_num: fps,
            fps_den: 1,
            audio: None,
        },
    )
    .unwrap();
    for [r, g, b] in CLIP {
        movie.write_frame(&[b, g, r].repeat(32)).unwrap();
    }
    movie.finish().unwrap();
    fs::write(
        folder.join("still.png"),
        mds_render::encode_png(8, 5, &[STILL[0], STILL[1], STILL[2], 255].repeat(40)),
    )
    .unwrap();
    let mut pmm = Pmm::read(&fs::read(folder.join("background.pmm")).unwrap()).unwrap();
    pmm.settings.render_width = SIZE[0] as i32;
    pmm.settings.render_height = SIZE[1] as i32;
    pmm.view.ground_grid = 0;
    pmm.view.ground_shadow = 0;
    pmm.picture.path = stored("still.png");
    pmm.picture.scale = 160.;
    pmm.picture.offset = [0, 0];
    pmm.picture.enabled = 1;
    pmm.avi.path = stored("movie.avi");
    pmm.avi.offset = [128, 96];
    pmm.avi.scale = 32.;
    pmm.avi.enabled = 1;
    pmm.timeline.current_frame = 2;
    let path = folder.join("video.pmm");
    fs::write(&path, pmm.write().unwrap()).unwrap();
    path
}

fn image(editor: &Editor) -> Option<Arc<Image>> {
    editor
        .with_stage(SIZE, &[[0., 0.]], |_, stage| {
            stage.movie.map(|pic| {
                assert_eq!(pic.rect, [15., 11., 48., 28.]);
                pic.image.clone()
            })
        })
        .unwrap()
}

fn pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * width + x) * 4) as usize;
    rgba[i..i + 3].try_into().unwrap()
}

#[test]
fn seek_show_and_play_select_a_sample_without_redecoding_the_same_frame() {
    let dir = scratch("movie-control");
    let mut editor = Editor::open(&scene(&dir, 30)).unwrap();
    let saved = image(&editor).unwrap();
    assert_eq!(saved.rgba[..3], CLIP[2]);
    assert!(Arc::ptr_eq(&saved, &image(&editor).unwrap()));
    editor.seek(0).unwrap();
    assert_eq!(image(&editor).unwrap().rgba[..3], CLIP[0]);
    editor.seek(99).unwrap();
    assert_eq!(image(&editor).unwrap().rgba[..3], CLIP[3]);
    run(&mut editor, "menu:216").unwrap();
    assert!(image(&editor).is_none());
    run(&mut editor, "menu:216").unwrap();
    editor.seek(0).unwrap();
    editor.toggle_play(0).unwrap();
    // 30 fps でも再生中はミリ秒に直してから AVI のサンプルに変換する。
    for (seconds, sample) in [(0.061, 1), (0.0665, 1), (0.0675, 2), (0.1, 3)] {
        editor.playback.as_mut().unwrap().cursor = seconds;
        assert_eq!(image(&editor).unwrap().rgba[..3], CLIP[sample]);
    }
}

#[test]
fn window_composes_the_movie_above_the_picture_and_forgets_it_when_hidden() {
    let Some(gpu) = Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let dir = scratch("movie-window");
    let mut editor = Editor::open(&scene(&dir, 30)).unwrap();
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let mut check = |editor: &Editor, want| {
        let pixels = editor
            .with_stage(SIZE, &[[0., 0.]], |frame, stage| {
                renderer.render_frame_with(frame, stage)
            })
            .unwrap()
            .unwrap();
        assert_eq!(pixel(&pixels, SIZE[0], 5, 5), STILL);
        assert_eq!(pixel(&pixels, SIZE[0], 25, 19), want);
    };
    check(&editor, CLIP[2]);
    editor.seek(1).unwrap();
    check(&editor, CLIP[1]);
    run(&mut editor, "menu:216").unwrap();
    check(&editor, STILL);
    run(&mut editor, "menu:216").unwrap();
    check(&editor, CLIP[1]);
}

#[test]
fn step_recording_starts_at_the_first_recorded_frame_instead_of_the_saved_cursor() {
    if Gpu::new().expect("device").is_none() {
        eprintln!("SKIP: no wgpu adapter");
        return;
    }
    let dir = scratch("movie-record");
    let mut editor = Editor::open(&scene(&dir, 30)).unwrap();
    let path = dir.join("output.avi");
    let settings = AviSettings {
        start_frame: 1,
        end_frame: 3,
        fps: 30.,
        width: SIZE[0] as i32,
        height: SIZE[1] as i32,
        include_wave: false,
        format: AviFormat::PngSequence,
    };
    editor.start_recording(&settings, &path).unwrap();
    for t in 0..6 {
        if editor.recording.is_none() {
            break;
        }
        editor.pump(t * 33).unwrap();
    }
    assert!(editor.recording.is_none());
    for n in 0..3 {
        let file = mds_app::record::png_path(&path, n);
        let image = Image::decode(&fs::read(file).unwrap()).unwrap();
        assert_eq!(
            pixel(&image.rgba, image.width, 25, 19),
            CLIP[n as usize + 1]
        );
    }
}

#[test]
fn native_dump_keeps_the_saved_avi_sample_and_continuous_output_follows_the_frame() {
    let Some(gpu) = Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let dir = scratch("movie-dump");
    let req = Request {
        pmm: scene(&dir, 30),
        out: dir.clone(),
        frames: vec![0, 3],
        picture_viewport: Some([0., 0., 160., 90.]),
    };
    for (mode, expected) in [
        (Mode::Requested(Default::default()), [2, 2]),
        (Mode::Continuous, [0, 3]),
    ] {
        dump::run_mode(&gpu, &req, mode).unwrap();
        for (frame, n) in req.frames.iter().zip(expected) {
            let image =
                Image::decode(&fs::read(dir.join(format!("video-{frame}.png"))).unwrap()).unwrap();
            assert_eq!(pixel(&image.rgba, image.width, 25, 19), CLIP[n]);
        }
    }
}

#[test]
fn the_main_window_sets_avi_placement_independently_of_the_pmm_render_width() {
    let Some(gpu) = Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let dir = scratch("movie-viewport");
    let req = Request {
        pmm: scene(&dir, 30),
        out: dir.clone(),
        frames: vec![0],
        picture_viewport: Some([259., 103., 1272., 671.]),
    };
    let mut saved = Pmm::read(&fs::read(&req.pmm).unwrap()).unwrap();
    saved.avi.scale = 8.;
    saved.picture.enabled = 0;
    // 旧版の同じビューポートで、8×4 の AVI が覆う最初と最後の画素。
    for width in [640, 1280, 1920] {
        saved.settings.render_width = width;
        saved.settings.render_height = width * 9 / 16;
        for (offset, bounds) in [
            ([192, 48], [411, 141, 461, 165]),
            ([0, 0], [259, 103, 309, 127]),
        ] {
            saved.avi.offset = offset;
            fs::write(&req.pmm, saved.write().unwrap()).unwrap();
            dump::run_mode(&gpu, &req, Mode::Requested(Default::default())).unwrap();
            let image = Image::decode(&fs::read(dir.join("video-0.png")).unwrap()).unwrap();
            let mut rect = [image.width, image.height, 0, 0];
            for (n, px) in image.rgba.chunks_exact(4).enumerate() {
                if px[..3] == CLIP[2] {
                    let (x, y) = (n as u32 % image.width, n as u32 / image.width);
                    rect = [
                        rect[0].min(x),
                        rect[1].min(y),
                        rect[2].max(x),
                        rect[3].max(y),
                    ];
                }
            }
            assert_eq!(rect, bounds, "PMM {width}, offset {offset:?}");
        }
    }
}

#[test]
fn a_background_without_sample_zero_keeps_the_existing_outputs_even_when_hidden() {
    let Some(gpu) = Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let dir = scratch("movie-offset");
    let pmm = scene(&dir, 30);
    let path = dir.join("movie.avi");
    let mut bytes = fs::read(&path).unwrap();
    let start = bytes.windows(4).position(|tag| tag == b"strh").unwrap() + 8 + 28;
    let mut saved = Pmm::read(&fs::read(&pmm).unwrap()).unwrap();
    let req = Request {
        pmm,
        out: dir.clone(),
        frames: vec![0, 4],
        picture_viewport: Some([0., 0., 160., 90.]),
    };
    let files = [dir.join("video-0.png"), dir.join("video-4.png")];
    for file in &files {
        fs::write(file, b"keep").unwrap();
    }
    for (offset, enabled) in [(1u32, 1), (3, 1), (3, 0)] {
        bytes[start..start + 4].copy_from_slice(&offset.to_le_bytes());
        fs::write(&path, &bytes).unwrap();
        saved.avi.enabled = enabled;
        fs::write(&req.pmm, saved.write().unwrap()).unwrap();
        let message = dump::run_mode(&gpu, &req, Mode::Requested(Default::default())).unwrap_err();
        assert!(message.contains("movie.avi"), "{message}");
        for file in &files {
            assert_eq!(fs::read(file).unwrap(), b"keep");
        }
    }
}

#[test]
fn mme_keeps_both_background_layers_when_every_material_uses_an_effect() {
    let Some(gpu) = Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    if let Err(e) = mds_shader::vkd3d::Vkd3d::load() {
        eprintln!("SKIP: {e}");
        return;
    }
    let dir = scratch("movie-mme");
    let pmm = scene(&dir, 30);
    let fx = dir.join("control.fx");
    fs::copy(super::fixtures().join("mmegold/control.fx"), &fx).unwrap();
    fs::write(dir.join("video.emm"),format!(
        "[Info]\r\nVersion = 3\r\n\r\n[Object]\r\nPmd0 = chain8.pmx\r\n\r\n[Effect]\r\nDefault = none\r\nPmd0 = {}\r\n",
        fx.display())).unwrap();
    let editor = Editor::open(&pmm).unwrap();
    assert!(editor.mme.active());
    let req = Request {
        pmm,
        out: dir.clone(),
        frames: vec![1],
        picture_viewport: Some([0., 0., 160., 90.]),
    };
    for (mode, sample) in [
        (Mode::Requested(Default::default()), 2),
        (Mode::Continuous, 1),
        (Mode::Mme, 2),
    ] {
        dump::run_mode(&gpu, &req, mode).unwrap();
        let image = Image::decode(&fs::read(dir.join("video-1.png")).unwrap()).unwrap();
        assert_eq!(pixel(&image.rgba, image.width, 5, 5), STILL);
        assert_eq!(pixel(&image.rgba, image.width, 25, 19), CLIP[sample]);
    }
    let probe = fs::read_to_string(dir.join("video-1.mme.txt")).unwrap();
    assert!(probe.contains("frame 1 "));
    assert!(probe.contains("control.fx"));
}

#[test]
fn each_motion_jpeg_sample_reaches_the_editor_at_its_own_rate() {
    let dir = scratch("movie-mjpeg");
    let pmm = scene(&dir, 30);
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-media/tests/fixtures/bgmovie");
    fs::copy(fixtures.join("mjpeg.avi"), dir.join("movie.avi")).unwrap();
    let rgb = fs::read(fixtures.join("mjpeg.rgb24")).unwrap();
    assert_eq!(rgb.len(), 4 * 32 * 24 * 3);
    let mut editor = Editor::open(&pmm).unwrap();
    for (k, expected) in rgb.chunks_exact(32 * 24 * 3).enumerate() {
        editor.seek((3 * k) as u32).unwrap();
        editor
            .with_stage(SIZE, &[[0., 0.]], |_, stage| {
                let image = stage.movie.unwrap().image;
                assert_eq!((image.width, image.height), (32, 24));
                for (pixel, rgb) in image.rgba.chunks_exact(4).zip(expected.chunks_exact(3)) {
                    assert_eq!(pixel[3], 255);
                    for i in 0..3 {
                        assert!(
                            pixel[i].abs_diff(rgb[i]) <= 6,
                            "frame {k}: {pixel:?} vs {rgb:?}"
                        );
                    }
                }
            })
            .unwrap();
    }
}

#[test]
fn picture_reloads_the_same_path_and_reopens_the_saved_scene() {
    let dir = scratch("picture-reload");
    let mut e = Editor::open(&scene(&dir, 30)).unwrap();
    e.doc.edit.viewport = Some(mds_app::viewport::media_viewport([0, 0, 2285, 1284]));
    let sample = |editor: &Editor| {
        editor
            .with_stage(SIZE, &[[0., 0.]], |_, stage| {
                stage.picture.map(|p| p.image.clone())
            })
            .unwrap()
    };
    let bytes = |red| {
        let mut data = b"Pf\n1 1\n-1\n".to_vec();
        data.extend(f32::to_le_bytes(red));
        data
    };
    let set = |e: &mut Editor, data: Vec<u8>| {
        fs::write(dir.join("still.pfm"), &data).unwrap();
        e.apply(mds_doc::Command::LoadBackgroundPicture {
            path: "still.pfm".into(),
            data,
        })
    };
    set(&mut e, bytes(0.25)).unwrap();
    assert_eq!(sample(&e).unwrap().rgba, [64, 64, 64, 255]);
    set(&mut e, bytes(0.5)).unwrap();
    assert_eq!(sample(&e).unwrap().rgba, [128, 128, 128, 255]);
    let reopened = dir.join("reopened.pmm");
    fs::write(&reopened, e.doc.pmm.write().unwrap()).unwrap();
    assert_eq!(
        sample(&Editor::open(&reopened).unwrap()).unwrap().rgba,
        [128, 128, 128, 255]
    );

    assert!(set(&mut e, b"Pf\n1 1\n-1\n".to_vec()).is_err());
    assert!(e.doc.pmm.picture.path.text.is_empty());
    assert!(sample(&e).is_none());
    set(&mut e, bytes(1.0)).unwrap();
    assert_eq!(sample(&e).unwrap().rgba, [255; 4]);
    fs::remove_dir_all(dir).unwrap();
}
