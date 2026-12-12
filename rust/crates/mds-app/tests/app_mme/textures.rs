use super::{read_png, stage, vkd3d_lib, H, W};
use std::{fs, path::Path, process::Command};

#[test]
fn jpeg_and_hdr_effect_textures_reach_the_frame_dump() {
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e}");
        return;
    }

    let dir = std::env::temp_dir().join(format!("mds-app-file-textures-{}", std::process::id()));
    stage("post", &dir, Path::new(""));
    let effects = dir.join("mmegold");
    let media = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-media/tests/fixtures/bgmovie");
    fs::copy(media.join("picture.jpg"), effects.join("picture.jpg")).unwrap();
    fs::write(effects.join("gray.jpg"), include_bytes!("gray.jpg")).unwrap();
    fs::write(effects.join("post.fx"), include_str!("file-textures.fx")).unwrap();

    // RGBE の RLE 走査線。仮数 (128, 64, 32) を共有し、前半 4 画素が指数 130、後半が 129。
    let mut hdr = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n".to_vec();
    hdr.extend([2, 2, 0, 8, 136, 128, 136, 64, 136, 32, 132, 130, 132, 129]);
    fs::write(effects.join("light.hdr"), hdr).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .env("MDS_VKD3D_LIB", &lib)
        .arg("--frame-dump")
        .arg(dir.join("post.pmm"))
        .arg(dir.join("out"))
        .arg("0")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let frame = read_png(&dir.join("out/post-0.png"));
    let mut editor = mds_app::editor::Editor::open(&dir.join("post.pmm")).unwrap();
    editor.mme.vkd3d = Some(lib);
    let view = editor.view(0, [W, H], 0.0).unwrap();
    assert!(!gpu
        .device()
        .features()
        .contains(wgpu::Features::FLOAT32_FILTERABLE));
    let target = super::window::target(&gpu, view.size);
    let window = super::window::render_into(&editor, &gpu, &view, &target);
    // Microsoft D3DX9 9.29.952.3111 でこの FX を描画して得た RGB。
    for (column, expected, tolerance) in [
        (80, [210, 127, 198], 2),
        (200, [144, 144, 144], 1),
        (280, [144, 144, 144], 1),
        (360, [112, 56, 28], 1),
        (440, [128, 64, 32], 1),
        (560, [96, 48, 24], 1),
    ] {
        let pixel = (W as usize * 40 + column) * 4;
        for (name, image) in [("frame dump", &frame), ("window", &window)] {
            let actual = &image[pixel..pixel + 3];
            assert!(
                actual
                    .iter()
                    .zip(&expected)
                    .all(|(a, b)| a.abs_diff(*b) <= tolerance),
                "{name}, x={column}, expected={expected:?}, actual={actual:?}"
            );
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
