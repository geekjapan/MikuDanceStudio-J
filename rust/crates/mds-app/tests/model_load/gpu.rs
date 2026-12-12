use super::{fixture, load, trace};
use eframe::egui_wgpu;
use mds_app::editor::Editor;
use mds_app::{
    ui::{file, model_panel, Ctx},
    viewport::WindowViewport,
};
use mds_doc::Command;
use mds_formats::pmx::Pmx;

const LIMIT: u64 = 65_536;

fn viewport() -> Option<WindowViewport> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle().with_env());
    let Ok(adapter) =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
    else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return None;
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits {
            max_buffer_size: LIMIT,
            ..Default::default()
        },
        ..Default::default()
    }))
    .unwrap();
    eprintln!(
        "GPU {} max_buffer_size={}",
        adapter.get_info().name,
        device.limits().max_buffer_size
    );
    assert_eq!(device.limits().max_buffer_size, LIMIT);
    let target_format = wgpu::TextureFormat::Rgba8Unorm;
    let renderer = egui_wgpu::Renderer::new(&device, target_format, Default::default());
    let state = egui_wgpu::RenderState {
        available_adapters: vec![adapter.clone()],
        adapter,
        instance,
        device,
        queue,
        target_format,
        renderer: std::sync::Arc::new(egui::epaint::mutex::RwLock::new(renderer)),
    };
    Some(WindowViewport::new(&state).unwrap())
}

fn vertices(count: usize) -> Vec<u8> {
    let mut pmx = Pmx::read(&fixture("chain8.pmx")).unwrap();
    pmx.vertices.resize(count, pmx.vertices[0].clone());
    pmx.write().unwrap()
}

fn too_many_indices(width: u8) -> Vec<u8> {
    let mut pmx = Pmx::read(&fixture("chain8.pmx")).unwrap();
    pmx.globals[2] = width;
    pmx.indices
        .resize((LIMIT as usize / 4 + 1).next_multiple_of(3), 0);
    pmx.materials[0].face_vertex_count = pmx.indices.len() as i32;
    pmx.write().unwrap()
}

const VERTICES: usize = LIMIT as usize / 32;
const SIZE: [u32; 2] = [96, 54];

#[test]
fn failed_buffers_preserve_the_scene_and_allow_a_smaller_retry() {
    let Some(mut viewport) = viewport() else {
        return;
    };
    let mut editor = Editor::empty();
    editor.apply(load("a.pmx", fixture("chain8.pmx"))).unwrap();
    for edit in [
        Command::SetFrame(15),
        Command::SelectBones(vec![1, 2]),
        Command::RegisterBoneKeys,
    ] {
        editor.apply(edit).unwrap();
    }
    let id = viewport.show(&editor, SIZE).unwrap();
    let mut status = String::new();
    let mut ctx = Ctx {
        editor: &mut editor,
        now_ms: 0,
        egui: None,
        viewport: Some(&mut viewport),
        status: &mut status,
    };
    let before = ctx.editor.doc.save().unwrap();
    let poses = trace(ctx.editor);
    let opens = ctx.editor.physics_opens;
    for (bad, caption) in [
        (vertices(VERTICES + 1), "ファイル読込"),
        (too_many_indices(2), "CreateIndexBuffer"),
        (too_many_indices(4), "CreateIndexBuffer"),
    ] {
        let result = model_panel::load(&mut ctx, "b.pmx", bad);
        assert_eq!(
            result,
            Err(format!("{caption}: グラフィックカードの性能が足りません"))
        );
        assert!(ctx.editor.modified);
        assert_eq!(ctx.editor.physics_opens, opens);
        assert_eq!(ctx.editor.doc.pmm.selected_model_slot, 0);
        assert!(ctx.editor.doc.save().unwrap() == before);
        assert_eq!(trace(ctx.editor), poses);
        assert_eq!(
            ctx.viewport
                .as_mut()
                .unwrap()
                .show(ctx.editor, SIZE)
                .unwrap(),
            id
        );
    }
    ctx.editor.apply(Command::Undo).unwrap();
    assert!(ctx.editor.doc.save().unwrap() != before);
    ctx.editor.apply(Command::Redo).unwrap();
    assert!(ctx.editor.doc.save().unwrap() == before);
    model_panel::load(&mut ctx, "b.pmx", vertices(VERTICES)).unwrap();
    assert_eq!(ctx.editor.doc.pmm.selected_model_slot, 1);
    assert_eq!(ctx.editor.physics_opens, opens + 1);
    assert_eq!(ctx.editor.physics.body_poses().unwrap().len(), 2);
    assert_eq!(viewport.show(&editor, SIZE).unwrap(), id);
}

#[test]
fn rendering_a_rejected_mesh_twice_reports_the_same_allocation_error() {
    let Some(mut viewport) = viewport() else {
        return;
    };
    let mut editor = Editor::empty();
    editor
        .apply(load("bad.pmx", vertices(VERTICES + 1)))
        .unwrap();
    let first = viewport.show(&editor, SIZE).unwrap_err();
    assert_eq!(viewport.show(&editor, SIZE).unwrap_err(), first);
    editor.apply(Command::DeleteModel(0)).unwrap();
    editor.apply(load("bad.pmx", vertices(VERTICES))).unwrap();
    viewport.show(&editor, SIZE).unwrap();
}

struct Project {
    dir: std::path::PathBuf,
}

impl Project {
    fn new(kind: &str) -> Project {
        let dir = std::env::temp_dir().join(format!("mds-pmx-{kind}-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let project = Project { dir };
        let mut source = Editor::empty();
        for (name, data) in [
            ("first.pmx", fixture("chain8.pmx")),
            ("too-large.pmx", too_many_indices(4)),
        ] {
            std::fs::write(project.dir.join(name), &data).unwrap();
            source.apply(load(name, data)).unwrap();
        }
        std::fs::write(project.file(), source.doc.save().unwrap()).unwrap();
        project
    }

    fn file(&self) -> std::path::PathBuf {
        self.dir.join("large.pmm")
    }

    fn model(&self) -> std::path::PathBuf {
        self.dir.join("too-large.pmx")
    }

    fn repair(&self) {
        std::fs::write(self.model(), fixture("chain8.pmx")).unwrap();
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const INDEX_FAILURE: &str = "CreateIndexBuffer: グラフィックカードの性能が足りません";

#[test]
fn failed_startup_leaves_an_empty_editor_with_no_save_target() {
    let Some(mut viewport) = viewport() else {
        return;
    };
    let project = Project::new("startup");
    let saved = std::fs::read(project.file()).unwrap();
    let editor = Editor::startup(&project.file()).unwrap();
    let (empty, status) = file::prepare_startup(editor, None, &mut viewport);
    assert_eq!(status, INDEX_FAILURE);
    assert!(empty.path.is_none());
    assert!(!empty.modified);
    assert!(empty.physics.scene.models.is_empty());
    viewport.show(&empty, SIZE).unwrap();
    assert!(std::fs::read(project.file()).unwrap() == saved);
    project.repair();
    let editor = Editor::startup(&project.file()).unwrap();
    let (fixed, status) = file::prepare_startup(editor, None, &mut viewport);
    assert_eq!(status, project.file().display().to_string());
    assert_eq!(fixed.path, Some(project.file()));
    assert_eq!(fixed.physics.scene.models.len(), 2);
    viewport.show(&fixed, SIZE).unwrap();
}

#[test]
fn dropping_a_model_or_opening_a_project_checks_the_gpu_before_replacing_work() {
    let Some(mut viewport) = viewport() else {
        return;
    };
    let project = Project::new("drop");
    let mut editor = Editor::empty();
    editor.apply(load("a.pmx", fixture("chain8.pmx"))).unwrap();
    let before = editor.doc.save().unwrap();
    let mut status = String::new();
    let mut ctx = Ctx {
        editor: &mut editor,
        now_ms: 0,
        egui: None,
        viewport: Some(&mut viewport),
        status: &mut status,
    };
    for path in [project.model(), project.file()] {
        ctx.status.clear();
        file::drop_files(&mut ctx, &[path]);
        assert_eq!(ctx.status, INDEX_FAILURE);
        assert!(ctx.editor.doc.save().unwrap() == before);
        assert!(ctx.editor.modified);
        assert!(ctx.editor.path.is_none());
    }
    project.repair();
    file::open_path(&mut ctx, &project.file()).unwrap();
    assert_eq!(ctx.editor.path, Some(project.file()));
    assert!(!ctx.editor.modified);
    assert_eq!(ctx.editor.physics.scene.models.len(), 2);
    viewport.show(&editor, SIZE).unwrap();
}

#[test]
fn an_empty_model_can_share_the_viewport_with_a_mesh() {
    let Some(mut viewport) = viewport() else {
        return;
    };
    let mut editor = Editor::empty();
    editor
        .apply(load("empty.pmx", super::empty_model(true)))
        .unwrap();
    viewport.show(&editor, SIZE).unwrap();
    editor
        .apply(load("chain8.pmd", fixture("chain8.pmd")))
        .unwrap();
    viewport.show(&editor, SIZE).unwrap();
}
