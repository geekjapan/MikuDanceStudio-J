//! `Mme::render_into`, the window's path: the MME frame drawn on the caller's device into the
//! caller's texture is the picture `Mme::render` reads back from a device of its own.

use super::menu::{control, run};
use super::{stage, vkd3d_lib};
use mds_app::editor::Editor;
use mds_app::record::png_path;
use mds_app::ui::dialog::{AviFormat, AviSettings};
use mds_app::ui::mme::{select, Row};
use mds_app::viewport::{Viewport, WINDOW_SAMPLES};

const SIZE: [u32; 2] = [160, 90];

/// The pixels of an RGBA8 texture, top row first.
fn read(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u8> {
    let [w, h] = SIZE;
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
    let (device, queue) = (gpu.device(), gpu.queue());
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE[0],
            height: SIZE[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    editor
        .mme
        .render_into(device, queue, &editor.doc, &editor.physics, &view, &texture)
        .unwrap();
    let shown = read(device, queue, &texture);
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
        editor
            .mme
            .render_into(device, queue, &editor.doc, &editor.physics, &view, &texture)
            .unwrap();
        assert_eq!(read(device, queue, &texture), pixels);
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
        let (texture, ..) = viewport.draw(editor, SIZE, WINDOW_SAMPLES).unwrap();
        read(gpu.device(), gpu.queue(), texture)
    };
    assert!(editor.mme.active());
    let hidden = draw(&editor);
    assert!(hidden.chunks_exact(4).all(|p| p == [255; 4]));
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
    assert_eq!(draw(&editor), hidden);
    let path = dir.join("hidden.avi");
    let settings = AviSettings {
        start_frame: 0,
        end_frame: 0,
        fps: 30.0,
        width: SIZE[0] as i32,
        height: SIZE[1] as i32,
        include_wave: false,
        format: AviFormat::PngSequence,
    };
    editor.start_recording(&settings, &path).unwrap();
    editor.pump(0).unwrap();
    editor.pump(33).unwrap();
    assert!(editor.recording.is_none());
    assert_eq!(
        std::fs::read(png_path(&path, 0)).unwrap(),
        mds_render::encode_png(SIZE[0], SIZE[1], &hidden)
    );

    run(&mut editor, "menu:mme-40006");
    assert!(!editor.mme.active());
    let shown = draw(&editor);
    assert_ne!(shown, hidden);
    for assignment in &mut editor.mme.assignments {
        assignment
            .subset_shows
            .values_mut()
            .for_each(|value| *value = true);
    }
    run(&mut editor, "menu:mme-40006");
    assert!(!editor.mme.active());
    assert_eq!(draw(&editor), shown);
    std::fs::remove_dir_all(dir).unwrap();
}
