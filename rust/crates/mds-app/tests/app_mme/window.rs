//! `Mme::render_into`, the window's path: the MME frame drawn on the caller's device into the
//! caller's texture is the picture `Mme::render` reads back from a device of its own.

use super::menu::{control, run};
use super::{stage, vkd3d_lib};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_app::record::png_path;
use mds_app::ui::dialog::{AviFormat, AviSettings};
use mds_app::ui::mme::{select, Row};
use mds_app::viewport::Viewport;
use mds_formats::path::Access;
use serde_json::{json, Value};

const SIZE: [u32; 2] = [160, 90];

/// The pixels of an RGBA8 texture, top row first.
pub(super) fn read(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u8> {
    let (w, h) = (texture.width(), texture.height());
    let padded = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(padded * h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(h),
            },
        },
        texture.size(),
    );
    queue.submit([enc.finish()]);
    buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let mapped = buf.slice(..).get_mapped_range().unwrap();
    mapped
        .chunks(padded as usize)
        .flat_map(|row| row[..(w * 4) as usize].to_vec())
        .collect()
}

pub(super) fn target(gpu: &mds_render::Gpu, size: [u32; 2]) -> wgpu::Texture {
    gpu.device().create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

pub(super) fn render_into(
    editor: &Editor,
    gpu: &mds_render::Gpu,
    view: &mds_app::mme::View,
    texture: &wgpu::Texture,
) -> Vec<u8> {
    let (device, queue) = (gpu.device(), gpu.queue());
    editor
        .mme
        .render_into(device, queue, &editor.doc, &editor.physics, view, texture)
        .unwrap();
    read(device, queue, texture)
}

#[test]
fn the_window_texture_gets_the_frame_without_a_read_back() {
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-app-mme-window-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    stage("control", &dir, std::path::Path::new(""));
    let mut editor = Editor::open(&dir.join("control.pmm")).unwrap();
    editor.mme.vkd3d = Some(lib);
    let view = editor.view(0, SIZE, 0.0).unwrap();
    let read_back = editor
        .mme
        .render(&editor.doc, &editor.physics, &view)
        .unwrap();
    let texture = target(&gpu, SIZE);
    let shown = render_into(&editor, &gpu, &view, &texture);
    // The two models (control.fx on chain8, morph4 in the host's shading) are on the picture.
    let background = &read_back[..4];
    let drawn = read_back.chunks(4).filter(|p| p != &background).count();
    assert!(drawn > 300, "{drawn} pixels drawn");
    assert_eq!(shown, read_back);
    editor
        .apply(mds_doc::Command::SelectModel(
            editor.doc.pmm.selected_model_slot,
        ))
        .unwrap();
    editor.doc.pmm.appearance.follow_camera = 0;
    editor.doc.pmm.self_shadow_mode = 1;
    editor.doc.pmm.self_shadow.heads_mut()[0].mode = 2;
    editor.doc.pmm.self_shadow.heads_mut()[0].distance = 0.01;
    for assignment in &mut editor.mme.assignments {
        assignment.effect = super::fixtures()
            .join("mme/effects/objects.fx")
            .to_string_lossy()
            .into_owned();
    }
    editor.mme.unload();
    let mut baseline = None;
    for (offset, display, size) in [
        ([0.0; 2], false, mds_render::ShadowMapSize::Texels2048),
        ([1.5, -0.75], false, mds_render::ShadowMapSize::Texels2048),
        ([1.5, -0.75], true, mds_render::ShadowMapSize::Texels2048),
        ([1.5, -0.75], true, mds_render::ShadowMapSize::Texels4096),
        ([0.0; 2], false, mds_render::ShadowMapSize::Texels4096),
    ] {
        editor
            .apply(mds_doc::Command::SetViewOffset(offset))
            .unwrap();
        editor.shadow_map = size;
        editor.shadow_map_display = display;
        let view = editor.view(0, SIZE, 0.0).unwrap();
        assert_eq!(view.view_offset, offset);
        assert_eq!(view.shadow_map, size);
        let pixels = editor
            .mme
            .render(&editor.doc, &editor.physics, &view)
            .unwrap();
        assert_eq!(editor.mme.loaded(), 1, "the assigned effect loaded");
        assert_eq!(render_into(&editor, &gpu, &view, &texture), pixels);
        match &baseline {
            None => baseline = Some(pixels.clone()),
            Some(base) if offset == [0.0; 2] => assert_eq!(
                &pixels, base,
                "turning the display off restores the effects"
            ),
            Some(base) => assert_ne!(
                &pixels, base,
                "offset and map display reach the all-effect scene"
            ),
        }
        if display {
            assert!(pixels.chunks_exact(4).all(|p| p[0] == p[1] && p[1] == p[2]));
            assert!(
                pixels.chunks_exact(4).any(|p| p[0] < 255),
                "the map contains model depth"
            );
        }
    }
    editor.doc.pmm.self_shadow.heads_mut()[0].distance = 0.0;
    editor.shadow_map_display = false;
    let view = editor.view(0, SIZE, 0.0).unwrap();
    let no_map = editor
        .mme
        .render(&editor.doc, &editor.physics, &view)
        .unwrap();
    editor.shadow_map_display = true;
    let view = editor.view(0, SIZE, 0.0).unwrap();
    assert_eq!(
        editor
            .mme
            .render(&editor.doc, &editor.physics, &view)
            .unwrap(),
        no_map,
        "a zero-distance shadow has no map to display over the effects"
    );
    editor.doc.pmm.self_shadow.heads_mut()[0].distance = 0.01;
    for assignment in &mut editor.mme.assignments {
        assignment.shown = false;
    }
    editor.mme.assignments[0].effect = dir.join("mmegold/post.fx").to_string_lossy().into_owned();
    editor.mme.assignments[0].shown = true;
    editor.mme.unload();
    editor.shadow_map_display = false;
    let view = editor.view(0, SIZE, 0.0).unwrap();
    let post_only = editor
        .mme
        .render(&editor.doc, &editor.physics, &view)
        .unwrap();
    for (got, want) in post_only[..4].iter().zip([64u8, 128, 191, 255]) {
        assert!(
            got.abs_diff(want) <= 1,
            "the post-only scene keeps its colored clear"
        );
    }
    editor.shadow_map_display = true;
    let view = editor.view(0, SIZE, 0.0).unwrap();
    let empty = editor
        .mme
        .render(&editor.doc, &editor.physics, &view)
        .unwrap();
    assert!(
        empty.chunks_exact(4).all(|p| p == [255; 4]),
        "an empty depth map is cleared white"
    );
    editor.shadow_map_display = false;
    let view = editor.view(0, SIZE, 0.0).unwrap();
    assert_eq!(
        editor
            .mme
            .render(&editor.doc, &editor.physics, &view)
            .unwrap(),
        post_only,
        "turning the empty map off restores the post effect"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// tests/mme_snapshot_cache_test.cpp の A→B→A。B を描画しても外部が保持する
/// A の色は変わらず、元の寸法を再利用しても B の残像がない。
#[test]
fn resizing_the_viewport_preserves_old_images_and_restores_the_same_frame() {
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-app-mme-resize-{}", std::process::id()));
    stage("control", &dir, std::path::Path::new(""));
    let mut editor = Editor::open(&dir.join("control.pmm")).unwrap();
    editor.mme.vkd3d = Some(lib);
    let (device, queue) = (gpu.device(), gpu.queue());
    let mut viewport = mds_app::viewport::Viewport::new(device, queue).unwrap();
    let (a, _, changed) = viewport.draw(&editor, SIZE, 1).unwrap();
    assert!(changed);
    let a = a.clone();
    let pixels = read(device, queue, &a);
    assert!(pixels.chunks_exact(4).any(|p| p != &pixels[..4]));
    let (same, _, changed) = viewport.draw(&editor, SIZE, 1).unwrap();
    assert!(!changed);
    assert_eq!(&a, same);
    let (aa, _, changed) = viewport.draw(&editor, SIZE, 4).unwrap();
    assert!(!changed);
    assert!(read(device, queue, aa) != pixels);
    let (same, _, changed) = viewport.draw(&editor, SIZE, 1).unwrap();
    assert!(!changed);
    assert!(read(device, queue, same) == pixels);
    assert!(!editor
        .mme
        .log
        .borrow()
        .iter()
        .any(|line| line.contains("wgpu errors")));
    let (b, _, changed) = viewport.draw(&editor, [128, 128], 1).unwrap();
    assert!(changed);
    assert_ne!(&a, b);
    assert_eq!(read(device, queue, b).len(), 128 * 128 * 4);
    assert!(read(device, queue, &a) == pixels);
    let (restored, _, changed) = viewport.draw(&editor, SIZE, 1).unwrap();
    assert!(changed);
    assert!(read(device, queue, restored) == pixels);
    editor.mme.unload();
    assert_eq!(editor.mme.loaded(), 0);
    let (reset, _, _) = viewport.draw(&editor, SIZE, 1).unwrap();
    assert_eq!(editor.mme.loaded(), 1);
    assert!(read(device, queue, reset) == pixels);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn window_samples_survive_post_and_offscreen_passes() {
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter (not a pass)");
        return;
    };
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-window-aa-{}", std::process::id()));
    let (device, queue) = (gpu.device(), gpu.queue());
    let mut viewport = mds_app::viewport::Viewport::new(device, queue).unwrap();
    for name in ["post", "main", "offscreen", "objects"] {
        stage(name, &dir, std::path::Path::new(""));
        let mut editor = Editor::open(&dir.join(format!("{name}.pmm"))).unwrap();
        editor.mme.vkd3d = Some(lib.clone());
        for samples in [4, 1] {
            let (target, _, _) = viewport.draw(&editor, SIZE, samples).unwrap();
            let pixels = read(device, queue, target);
            let log = editor.mme.log.borrow();
            assert!(
                !log.iter()
                    .any(|line| line.contains("wgpu errors") || line.contains("skipped draws")),
                "{name}: {log:?}"
            );
            assert!(
                pixels.chunks_exact(4).any(|p| p != &pixels[..4]),
                "{name}: {log:?}"
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// The RGBA pixels of the first frame as a PNG sequence in `dir`.
fn record(editor: &mut Editor, dir: &std::path::Path) -> Vec<u8> {
    let path = dir.join("frames.avi");
    let settings = AviSettings {
        start_frame: 0,
        end_frame: 0,
        fps: 30.0,
        width: super::W as i32,
        height: super::H as i32,
        include_wave: false,
        format: AviFormat::PngSequence,
    };
    editor.start_recording(&settings, &path).unwrap();
    editor.pump(0).unwrap();
    editor.pump(33).unwrap();
    assert!(editor.recording.is_none());
    super::read_png(&png_path(&path, 0))
}

/// How many pixels are drawn on in `picture` where `clear`, on a clear background, has nothing.
fn stray(picture: &[u8], clear: &[u8]) -> usize {
    let pixels = picture.chunks(4).zip(clear.chunks(4));
    let stray = pixels.filter(|(px, clear)| clear[3] == 0 && px[..3] != [255; 3]);
    stray.count()
}

#[test]
fn hiding_still_applies_in_the_viewport_and_recording_after_remove() {
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let (mut editor, dir) = control("remove-render-visibility");
    editor.mme.vkd3d = Some(lib);
    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(0), Row::Object(1)]);
    run(&mut editor, "menu:mme-dialog-40013");
    run(&mut editor, "menu:mme-dialog-40012");

    let mut viewport = Viewport::new(gpu.device(), gpu.queue()).unwrap();
    let mut draw = |editor: &Editor| {
        let (texture, ..) = viewport.draw(editor, SIZE, 1).unwrap();
        read(gpu.device(), gpu.queue(), texture)
    };
    assert!(editor.mme.active());
    let hidden = draw(&editor);
    let (mut empty, empty_dir) = control("remove-render-empty");
    for slot in [0, 1].map(|i| empty.doc.pmm.models[i].slot) {
        let gone = mds_doc::Command::DeleteModel(slot);
        empty.apply(gone).unwrap();
    }
    assert!(!empty.mme.active());
    assert!(hidden == draw(&empty), "a hidden model shows");
    assert_eq!(editor.mme.loaded(), 0);

    let objects = mds_app::mme::live(&editor.doc);
    for (object, assignment) in objects.iter().zip(&mut editor.mme.assignments) {
        assert!(object.materials > 0);
        assignment.shown = true;
        assignment.subset_shows = (0..object.materials)
            .map(|material| (material, false))
            .collect();
    }
    assert!(editor.mme.active());
    assert!(draw(&editor) == hidden);
    // Without effects the background is clear, and the lines of the grid have softer edges.
    let clear = record(&mut empty, &empty_dir);
    let hides = record(&mut editor, &dir);
    let all_hidden = editor.mme.assignments.clone();
    editor.mme.assignments[0].subset_shows.clear();
    let shows = record(&mut editor, &dir);
    editor.mme.assignments = all_hidden;
    let strays = [&hides, &shows].map(|px| stray(px, &clear));
    assert!(strays[0] < 100 && strays[1] > 1000, "{strays:?}");
    std::fs::remove_dir_all(empty_dir).unwrap();

    run(&mut editor, "menu:mme-40006");
    assert!(!editor.mme.active());
    let shown = draw(&editor);
    assert!(shown != hidden);
    for assignment in &mut editor.mme.assignments {
        assignment
            .subset_shows
            .values_mut()
            .for_each(|value| *value = true);
    }
    run(&mut editor, "menu:mme-40006");
    assert!(!editor.mme.active());
    assert!(draw(&editor) == shown);
    std::fs::remove_dir_all(dir).unwrap();
}

/// What is hidden is so without the shader compiler, and the rest of the picture is the one
/// without effects.
#[test]
fn hiding_needs_no_effect_and_no_compiler() {
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let mut viewport = Viewport::new(gpu.device(), gpu.queue()).unwrap();
    let mut draw = |editor: &Editor| {
        let (texture, ..) = viewport.draw(editor, SIZE, 1).unwrap();
        read(gpu.device(), gpu.queue(), texture)
    };
    let (mut editor, dir) = control("hide-without-compiler");
    editor.mme.vkd3d = Some(dir.join("no-such-library"));
    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(0), Row::Object(1)]);
    run(&mut editor, "menu:mme-dialog-40012");
    assert!(!editor.mme.active());
    let both = draw(&editor);
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40013");
    assert!(editor.mme.active());
    let hidden = draw(&editor);
    assert!(editor.mme.active(), "{:?}", editor.mme.log.borrow());
    let slot = editor.doc.pmm.models[0].slot;
    editor.apply(mds_doc::Command::DeleteModel(slot)).unwrap();
    assert!(!editor.mme.active());
    let alone = draw(&editor);
    assert!(both != hidden);
    let apart = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max();
    assert_eq!(apart(&hidden, &alone), Some(0));
    std::fs::remove_dir_all(dir).unwrap();
}

/// The pictures and the videos of an agent leave out what it hid, in a scene without any effect
/// and without the compiler.
#[test]
fn what_an_agent_hides_is_not_in_its_pictures() {
    if mds_render::Gpu::new().expect("device").is_none() {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    }
    let (mut editor, dir) = control("agent-hides");
    editor.mme.vkd3d = Some(dir.join("no-such-library"));
    editor.mme.assignments[0].assign(-1, String::new());
    let mut session = Session::over(editor, Grants::from(Access::default()));
    let mut call = |verb: Verb, ops: Value| {
        let answer = session.call(verb, &json!({ "ops": ops }));
        let answer = session.finish(answer);
        assert_eq!(answer["ok"], true, "{answer}");
        assert!(!answer.to_string().contains("NOT_EFFECTIVE"), "{answer}");
    };
    let picture = |name: &str, effects: bool| {
        json!([{ "op": "image.save", "path": dir.join(name), "size": [super::W, super::H],
            "effects": effects, "allow_missing": true }])
    };
    let both = json!([{ "model": "m1" }, { "model": "m2" }]);
    let hide = json!([{ "op": "effect.assign", "targets": both, "visible": false }]);
    call(Verb::Edit, hide);
    call(Verb::Export, picture("hidden.png", true));
    call(Verb::Export, picture("shown.png", false));
    let video = json!([{ "op": "video.record", "path": dir.join("video.png"), "to": 0,
        "size": [super::W, super::H], "allow_missing": true }]);
    call(Verb::Export, video);
    let delete = ["m1", "m2"].map(|m| json!({ "op": "model.delete", "model": m }));
    call(Verb::Edit, json!(delete));
    call(Verb::Export, picture("clear.png", true));

    let names = ["hidden.png", "video_00000.png", "shown.png", "clear.png"];
    let [hidden, video, shown, clear] = names.map(|name| super::read_png(&dir.join(name)));
    let strays = [&hidden, &video, &shown].map(|px| stray(px, &clear));
    assert!(
        strays[0] < 100 && strays[1] < 100 && strays[2] > 1000,
        "{strays:?}"
    );
    assert!(hidden.chunks(4).all(|px| px[3] == 255));
    std::fs::remove_dir_all(dir).unwrap();
}
