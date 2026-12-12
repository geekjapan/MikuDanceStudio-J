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
    let row = [2, 2, 0, 8, 136, 128, 136, 64, 136, 32, 132, 130, 132, 129];
    let mut hdr = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n".to_vec();
    hdr.extend(row);
    check_texture(
        &dir,
        &gpu,
        &lib,
        &hdr,
        [[112, 56, 28], [128, 64, 32], [96, 48, 24]],
    );

    // D3DX9 は露出が 0 の場合も最終ミップまで正の無限大を保ち、白を描く。
    let mut zero = b"#?RADIANCE\nEXPOSURE=0\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n".to_vec();
    zero.extend(row);
    check_texture(&dir, &gpu, &lib, &zero, [[255; 3]; 3]);

    // 非圧縮 RGBE 4×2。D3DX9 では各行の先頭を捨てた後に拡大とミップ生成を行う。
    let mut raw = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 2 +X 4\n".to_vec();
    raw.extend([
        201, 100, 50, 129, 50, 100, 120, 130, 250, 2, 250, 125, 150, 120, 200, 130, 100, 100, 100,
        129, 255, 0, 200, 128, 200, 0, 0, 128, 0, 0, 210, 130,
    ]);
    check_texture(
        &dir,
        &gpu,
        &lib,
        &raw,
        [[38, 16, 42], [58, 22, 59], [40, 28, 73]],
    );

    // 赤・緑・青の 3 行を 16×3 に拡大。最初のミップは上の 2 行だけを平均する。
    let fx = include_str!("file-textures.fx")
        .replace("int Width = 16;", "int Width = 16; int Height = 3;");
    fs::write(effects.join("post.fx"), fx).unwrap();
    let mut odd = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 3 +X 8\n".to_vec();
    for [r, g, b] in [[200, 0, 0], [0, 200, 0], [0, 0, 200]] {
        odd.extend([2, 2, 0, 8, 136, r, 136, g, 136, b, 136, 130]);
    }
    check_texture(
        &dir,
        &gpu,
        &lib,
        &odd,
        [[25, 150, 25], [25, 150, 25], [88, 88, 25]],
    );
    fs::remove_dir_all(dir).unwrap();
}

fn check_texture(dir: &Path, gpu: &mds_render::Gpu, lib: &Path, hdr: &[u8], rgb: [[u8; 3]; 3]) {
    fs::write(dir.join("mmegold/light.hdr"), hdr).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .env("MDS_VKD3D_LIB", lib)
        .arg("--frame-dump")
        .arg(dir.join("post.pmm"))
        .arg(dir.join("out"))
        .arg("0")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let frame = read_png(&dir.join("out/post-0.png"));
    let mut editor = mds_app::editor::Editor::open(&dir.join("post.pmm")).unwrap();
    editor.mme.vkd3d = Some(lib.to_path_buf());
    let view = editor.view(0, [W, H], 0.0).unwrap();
    assert!(!gpu
        .device()
        .features()
        .contains(wgpu::Features::FLOAT32_FILTERABLE));
    let target = super::window::target(gpu, view.size);
    let window = super::window::render_into(&editor, gpu, &view, &target);
    // Microsoft D3DX9 9.29.952.3111 でこの FX を描画して得た RGB。
    for (column, expected, tolerance) in [
        (80, [210, 127, 198], 2),
        (200, [144, 144, 144], 1),
        (280, [144, 144, 144], 1),
        (360, rgb[0], 1),
        (440, rgb[1], 1),
        (560, rgb[2], 1),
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
}
