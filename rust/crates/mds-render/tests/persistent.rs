//! The persistent path (`Renderer`) against `render_frame`: the same pixels, no pipeline rebuilt
//! on later frames, buffers refreshed for a new pose, and multisampling into a caller's texture.
//! With no adapter, every test reports SKIP, which is not a pass.

use mds_formats::pmx::Pmx;
use mds_render::{
    Camera, Frame, Gpu, Light, Mesh, Pose, Renderer, SelfShadow, Stage, PIXEL_OFFSET_D3D9,
};

const W: u32 = 128;
const H: u32 = 96;
const BACKGROUND: [u8; 4] = [209, 219, 230, 255];

fn gpu_or_skip() -> Option<Gpu> {
    let gpu = Gpu::new().expect("device");
    if gpu.is_none() {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
    }
    gpu
}

fn morph4_pmx() -> Pmx {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/rust/morph4.pmx");
    Pmx::read(&std::fs::read(path).unwrap()).unwrap()
}

fn morph4() -> Mesh {
    Mesh::from_pmx(&morph4_pmx()).unwrap()
}

fn morph_pose(mesh_morphs: usize, weight: f32) -> Pose {
    Pose {
        morphs: vec![weight; mesh_morphs],
        ..Pose::default()
    }
}

fn frame<'a>(models: &'a [(&'a Mesh, Option<&'a Pose>)]) -> Frame<'a> {
    let camera = Camera {
        target: [0.0, 0.5, 0.0],
        rotation: [0.0, std::f32::consts::PI, 0.0],
        distance: -3.0,
        fov_deg: 30.0,
        orthographic: false,
    };
    Frame {
        width: W,
        height: H,
        view: camera.view(W, H),
        light: Light {
            color: [0.6; 3],
            direction: [-0.5, -1.0, 0.5],
        },
        background: BACKGROUND,
        toon: true,
        models,
        samples: &[[0.0, 0.0]],
        pixel_offset: PIXEL_OFFSET_D3D9,
    }
}

fn target(device: &wgpu::Device) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("test target"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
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

fn read(gpu: &Gpu, texture: &wgpu::Texture) -> Vec<u8> {
    let (device, queue) = (gpu.device(), gpu.queue());
    let padded = (W * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(padded * H),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(H),
            },
        },
        texture.size(),
    );
    queue.submit([encoder.finish()]);
    buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let mapped = buf.slice(..).get_mapped_range().unwrap();
    mapped
        .chunks(padded as usize)
        .take(H as usize)
        .flat_map(|row| row[..(W * 4) as usize].iter().copied())
        .collect()
}

fn covered(px: &[u8]) -> usize {
    px.chunks(4).filter(|p| *p != BACKGROUND).count()
}

fn render_into(gpu: &Gpu, renderer: &mut Renderer, f: &Frame, samples: u32) -> Vec<u8> {
    let texture = target(gpu.device());
    let view = texture.create_view(&Default::default());
    renderer.render_into(&view, f, samples).unwrap();
    read(gpu, &texture)
}

fn triangle_pmx(flags: u8, alpha: f32) -> Pmx {
    let mut pmx = morph4_pmx();
    pmx.indices = vec![0, 1, 2, 2, 1, 0];
    pmx.morphs.clear();
    pmx.materials.truncate(1);
    let m = &mut pmx.materials[0];
    m.face_vertex_count = 6;
    m.flags = flags;
    m.edge_color = [1.0, 0.0, 0.0, 1.0];
    m.edge_size = 0.0;
    m.ambient = [0.0, 1.0, 0.0];
    m.diffuse = [0.0, 0.0, 0.0, alpha];
    m.specular = [0.0; 3];
    pmx.vertices[0].position = [-0.5, 0.0, 0.0];
    pmx.vertices[1].position = [0.5, 0.0, 0.0];
    pmx.vertices[2].position = [0.0, 1.0, 0.0];
    pmx
}

fn coincident_triangles(flags: u8, alpha: f32) -> Mesh {
    Mesh::from_pmx(&triangle_pmx(flags, alpha)).unwrap()
}

#[test]
fn transparent_model_texels_leave_the_background_visible() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mut pmx = triangle_pmx(0, 1.0);
    pmx.textures = vec![pmx.name.clone()];
    pmx.textures[0].text = "decal.png".into();
    pmx.materials[0].texture = 0;
    let mut mesh = Mesh::from_pmx(&pmx).unwrap();
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::new(1, 1)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    assert!(mesh
        .load_textures(|name| (name == "decal.png").then(|| png.get_ref().clone()))
        .is_empty());
    let models = [(&mesh, None)];
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let px = renderer
        .render_frame_with(&frame(&models), &Stage::default())
        .unwrap();
    assert!(px.chunks_exact(4).all(|pixel| pixel == BACKGROUND));
}

/// 同じ位置に表裏の三角形を置く。幅 0 の輪郭と本体は深度が一致する。
/// 旧 RenderModelsFixed は輪郭だけ LESS、RenderModelsEffect は LESSEQUAL。
#[test]
fn coincident_outline_depends_on_the_model_pass() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mesh = coincident_triangles(0x10, 1.0);
    let models = [(&mesh, None)];
    let mut f = frame(&models);
    f.toon = false;
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let mut center = |self_shadow| {
        let stage = Stage {
            self_shadow,
            ..Stage::default()
        };
        let px = renderer.render_frame_with(&f, &stage).unwrap();
        let i = (H / 2 * W + W / 2) as usize * 4;
        [px[i], px[i + 1], px[i + 2]]
    };
    assert_eq!(center(None), [0, 255, 0]);
    assert_eq!(
        center(Some(SelfShadow {
            mode: 2,
            distance: 0.0,
        })),
        [255, 0, 0]
    );
    assert_eq!(center(None), [0, 255, 0]);
}

#[test]
fn render_into_equals_render_frame_and_keeps_its_pipelines() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mesh = morph4();
    let rest = morph_pose(0, 0.0);
    let bent = morph_pose(4, 1.0);
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    assert_eq!(renderer.pipelines_created(), 0);

    let models_a = [(&mesh, Some(&rest))];
    let frame_a = frame(&models_a);
    let a1 = render_into(&gpu, &mut renderer, &frame_a, 1);
    let built = renderer.pipelines_created();
    assert_eq!(built, 14);
    assert!(covered(&a1) > 100, "the model should cover some pixels");
    assert_eq!(a1, gpu_frame(&gpu, &frame_a), "render_into vs render_frame");

    let a2 = render_into(&gpu, &mut renderer, &frame_a, 1);
    assert_eq!(a1, a2, "the same frame twice");

    // A new pose must reach the persistent buffers.
    let models_b = [(&mesh, Some(&bent))];
    let frame_b = frame(&models_b);
    let b = render_into(&gpu, &mut renderer, &frame_b, 1);
    assert_ne!(a1, b, "the morph moves the model");
    assert_eq!(b, gpu_frame(&gpu, &frame_b));
    assert_eq!(render_into(&gpu, &mut renderer, &frame_a, 1), a1);

    assert_eq!(renderer.pipelines_created(), built, "no pipeline rebuilt");
    eprintln!(
        "pipelines after four frames: {}",
        renderer.pipelines_created()
    );
}

fn gpu_frame(gpu: &Gpu, f: &Frame) -> Vec<u8> {
    mds_render::render_frame(gpu, f).unwrap()
}

#[test]
fn render_frame_on_gpu_reuses_pipelines() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mesh = morph4();
    let models = [(&mesh, None)];
    let f = frame(&models);
    let first = gpu_frame(&gpu, &f);
    let built = gpu.pipelines_created();
    assert_eq!(built, 14);
    assert_eq!(gpu_frame(&gpu, &f), first);
    assert_eq!(gpu.pipelines_created(), built);
}

#[test]
fn one_mesh_listed_twice_keeps_two_poses() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mesh = morph4();
    let (rest, bent) = (morph_pose(0, 0.0), morph_pose(4, 1.0));
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let mut draw = |a: &Pose, b: &Pose| {
        let models = [(&mesh, Some(a)), (&mesh, Some(b))];
        render_into(&gpu, &mut renderer, &frame(&models), 1)
    };
    let mixed = draw(&rest, &bent);
    assert_ne!(mixed, draw(&rest, &rest));
    assert_ne!(mixed, draw(&bent, &bent));
}

#[test]
fn multisampled_render_resolves_into_the_target() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mesh = morph4();
    let models = [(&mesh, None)];
    let f = frame(&models);
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let px = render_into(&gpu, &mut renderer, &f, 4);
    assert!(covered(&px) > 100);
    assert_eq!(renderer.pipelines_created(), 14);
    render_into(&gpu, &mut renderer, &f, 1);
    assert_eq!(renderer.pipelines_created(), 28, "one set per sample count");
    render_into(&gpu, &mut renderer, &f, 4);
    assert_eq!(renderer.pipelines_created(), 28);
    assert!(renderer
        .render_into(
            &target(gpu.device()).create_view(&Default::default()),
            &f,
            3
        )
        .is_err());
}

/// The window path with the grid, the self-shadow map and its display, multisampled: the grid
/// changes the picture, and the display's rectangle is gray.
#[test]
fn render_into_draws_the_grid_and_the_shadow_map_display() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mesh = morph4();
    let models = [(&mesh, None)];
    let f = frame(&models);
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let mut draw = |stage: &Stage| {
        let texture = target(gpu.device());
        let view = texture.create_view(&Default::default());
        renderer.render_into_with(&view, &f, stage, 4).unwrap();
        read(&gpu, &texture)
    };
    let shadow = Stage {
        self_shadow: Some(SelfShadow {
            mode: 1,
            distance: 0.01125,
        }),
        ..Stage::default()
    };
    let plain = draw(&shadow);
    let shown = draw(&Stage {
        grid: true,
        shadow_map_display: Some([0.0, 0.0, 32.0, 32.0]),
        ..shadow
    });
    assert_ne!(plain, shown);
    for y in 1..31 {
        for x in 1..31 {
            let p = &shown[((y * W + x) * 4) as usize..][..3];
            assert!(p[0] == p[1] && p[1] == p[2], "({x}, {y}): {p:?}");
        }
    }
}

#[test]
fn additive_models_leave_the_destination_and_skip_outlines() {
    use mds_render::probe::{observe, Kind};
    let Some(gpu) = gpu_or_skip() else { return };
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let shadow = Some(SelfShadow {
        mode: 2,
        distance: 0.0,
    });
    for (self_shadow, flags, alpha, bodies, green) in [
        (None, 0x10, 1.0, 1, 255),
        (None, 0x10, 0.5, 2, 255),
        (shadow, 0x10, 0.5, 1, 128),
        (shadow, 0x11, 0.5, 1, 255),
        (shadow, 0x10, 1.0, 1, 255),
    ] {
        let mesh = coincident_triangles(flags, alpha);
        let models = [(&mesh, None)];
        let mut f = frame(&models);
        f.toon = false;
        f.background = [17, 0, 89, 255];
        let stage = Stage {
            additive_models: &[true],
            self_shadow,
            ..Default::default()
        };
        let draws = observe(&gpu, &f, &stage).unwrap();
        assert!(!draws.iter().any(|d| d.kind == Kind::Edge));
        assert_eq!(
            draws.iter().filter(|d| d.kind == Kind::Body).count(),
            bodies
        );
        let px = renderer.render_frame_with(&f, &stage).unwrap();
        let i = (H / 2 * W + W / 2) as usize * 4;
        assert_eq!([px[i], px[i + 2], px[i + 3]], [17, 89, 255]);
        assert!(px[i + 1].abs_diff(green) <= 1, "{} vs {green}", px[i + 1]);
    }
}

#[test]
fn changing_mipmaps_reuses_the_mesh_and_restores_the_filtered_image() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mut pmx = morph4_pmx();
    pmx.indices = vec![0, 1, 2, 2, 1, 0];
    pmx.morphs.clear();
    pmx.materials.truncate(1);
    pmx.textures = vec![pmx.name.clone()];
    pmx.textures[0].text = "stripes.png".into();
    let m = &mut pmx.materials[0];
    m.texture = 0;
    m.flags = 0;
    m.face_vertex_count = 6;
    m.ambient = [1.0; 3];
    m.diffuse = [1.0; 4];
    for (v, (x, y)) in pmx
        .vertices
        .iter_mut()
        .zip([(-0.5, 0.0), (0.5, 0.0), (0.0, 1.0)])
    {
        v.position = [x, y, 0.0];
        v.uv = [x * 5.0, y * 5.0];
    }
    let mut mesh = Mesh::from_pmx(&pmx).unwrap();
    let stripes = image::GrayImage::from_fn(64, 64, |x, _| {
        image::Luma([if x % 2 == 0 { 255 } else { 0 }])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    stripes.write_to(&mut png, image::ImageFormat::Png).unwrap();
    assert!(mesh
        .load_textures(|name| (name == "stripes.png").then(|| png.get_ref().clone()))
        .is_empty());
    let models = [(&mesh, None)];
    let f = frame(&models);
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let mut draw = |disable_mipmaps| {
        renderer
            .render_frame_with(
                &f,
                &Stage {
                    disable_mipmaps,
                    ..Stage::default()
                },
            )
            .unwrap()
    };
    let filtered = draw(false);
    let base = draw(true);
    let changes = filtered
        .chunks_exact(4)
        .zip(base.chunks_exact(4))
        .filter(|(a, b)| a[0].abs_diff(b[0]) > 32)
        .count();
    assert!(changes > 100, "changed pixels: {changes}");
    assert_eq!(filtered, draw(false));
}

#[test]
fn wireframe_leaves_the_face_empty_and_skips_the_outline() {
    let Some(gpu) = gpu_or_skip() else { return };
    let mesh = coincident_triangles(0x10, 1.0);
    let models = [(&mesh, None)];
    let f = frame(&models);
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let center = ((H / 2 * W + W / 2) * 4) as usize;
    for self_shadow in [
        None,
        Some(SelfShadow {
            mode: 2,
            distance: 0.0,
        }),
    ] {
        let mut draw = |wireframe| {
            renderer
                .render_frame_with(
                    &f,
                    &Stage {
                        wireframe,
                        self_shadow,
                        ..Stage::default()
                    },
                )
                .unwrap()
        };
        let solid = draw(false);
        assert_ne!(&solid[center..center + 4], &BACKGROUND);
        let wire = draw(true);
        assert_eq!(&wire[center..center + 4], &BACKGROUND);
        let lines = wire
            .chunks_exact(4)
            .filter(|p| *p != BACKGROUND)
            .collect::<Vec<_>>();
        assert!(
            (40..500).contains(&lines.len()),
            "line pixels: {}",
            lines.len()
        );
        assert!(lines.iter().all(|p| p[1] > p[0]));
        assert_eq!(draw(true), wire);
        assert_eq!(draw(false), solid);
    }
}

fn screen_mesh() -> mds_render::AccessoryMesh {
    use mds_accessory::{accessory::TextureSlot, mesh::Vertex, Accessory, AccessoryMaterial};
    mds_render::AccessoryMesh::new(Accessory {
        vertices: [[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0], [0.0, 1.0, 0.0]]
            .map(|position| Vertex {
                position,
                normal: [0.0, 0.0, 1.0],
                texcoord: [0.5; 2],
            })
            .to_vec(),
        indices: vec![0, 1, 2, 2, 1, 0],
        face_material: vec![0, 0],
        attribute_table: vec![],
        materials: vec![AccessoryMaterial {
            diffuse: [1.0; 4],
            ambient: [0.0; 4],
            specular: [0.0; 4],
            emissive: [1.0; 4],
            power: 1.0,
            texture: TextureSlot::parse(Some(b"screen.bmp")),
        }],
        normals_computed: false,
        state: Default::default(),
    })
}

#[test]
fn screen_reads_the_previous_frame_or_the_current_avi() {
    use mds_render::{AccessoryDraw, Image, Picture};
    let Some(gpu) = gpu_or_skip() else { return };
    let mut renderer = Renderer::new(gpu.device(), gpu.queue()).unwrap();
    let mesh = screen_mesh();
    let accessories = [AccessoryDraw {
        mesh: &mesh,
        state: &Default::default(),
        world: [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ],
    }];
    let avi = std::sync::Arc::new(Image::new(1, 1, vec![0, 0, 255, 255]));
    let movie = Some(Picture {
        image: &avi,
        rect: [0., 0., 10., 10.],
    });
    let mut f = frame(&[]);
    let center = ((H / 2 * W + W / 2) * 4) as usize;
    let rgb = |px: Vec<u8>| [px[center], px[center + 1], px[center + 2]];
    let mut stage = Stage {
        accessories: &accessories,
        ..Stage::default()
    };
    assert_eq!(
        rgb(renderer.render_frame_with(&f, &stage).unwrap()),
        [255; 3]
    );
    f.background = [255, 0, 0, 255];
    stage.accessories = &[];
    stage.capture_mode = 1;
    f.samples = &[[0., 0.], [0.25, -0.25]];
    renderer.render_frame_with(&f, &stage).unwrap();
    f.background = [0, 255, 0, 255];
    stage.accessories = &accessories;
    stage.capture_mode = 0;
    assert_eq!(
        rgb(renderer.render_frame_with(&f, &stage).unwrap()),
        [255, 0, 0]
    );
    stage.capture_mode = 3;
    stage.movie = movie;
    assert_eq!(
        rgb(renderer.render_frame_with(&f, &stage).unwrap()),
        [0, 0, 255]
    );
    stage.movie = None;
    stage.capture_mode = 2;
    stage.accessories = &[];
    let texture = target(gpu.device());
    renderer
        .render_into_with(&texture.create_view(&Default::default()), &f, &stage, 1)
        .unwrap();
    stage.accessories = &accessories;
    f.background = [255, 0, 0, 255];
    assert_eq!(
        rgb(renderer.render_frame_with(&f, &stage).unwrap()),
        [0, 255, 0]
    );
    let attachment = gpu.device().create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: texture.size(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: texture.format(),
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    stage.accessories = &[];
    renderer
        .render_into_with(&attachment.create_view(&Default::default()), &f, &stage, 1)
        .unwrap();
    stage.accessories = &accessories;
    stage.capture_mode = 0;
    assert_eq!(
        rgb(renderer.render_frame_with(&f, &stage).unwrap()),
        [255, 0, 0]
    );
    stage.capture_mode = 3;
    assert_eq!(
        rgb(renderer.render_frame_with(&f, &stage).unwrap()),
        [255; 3]
    );
}
