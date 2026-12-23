//! CPU-only asset loading through the same paths as the editor and frame dump.
use mds_app::editor::Editor;
use mds_app::transact::Refused;
use mds_app::{file, mme, scene};
use mds_doc::retarget::{Edit, Target};
use mds_doc::{Command, Document, ModelFile};
use mds_formats::path::{Access, Reason};
use std::path::{Path, PathBuf};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mds-assets-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn scene_paths_keep_native_precedence_and_basename_fallback() {
    let dir = scratch("resolve");
    let file = dir.join("Model.PMX");
    std::fs::write(&file, b"model").unwrap();
    let stored = dir.join("model.pmx").to_string_lossy().replace('/', "\\");
    let native = PathBuf::from(stored.replace('\\', std::path::MAIN_SEPARATOR_STR));
    let expected = if native.is_file() {
        native
    } else {
        file.clone()
    };
    assert_eq!(scene::resolve(Path::new("unused"), &stored), expected);
    assert_eq!(scene::resolve(&dir, "C:\\Old\\model.pmx"), file);
    assert_eq!(
        scene::read_model(&dir, "C:\\Old\\model.pmx").unwrap(),
        b"model"
    );
    assert_eq!(
        scene::resolve(&dir, "C:\\Old\\Missing.PMX"),
        dir.join("Missing.PMX")
    );
    let exact = dir.join("exact.bin");
    std::fs::write(&exact, b"exact").unwrap();
    std::fs::create_dir_all(dir.join("fallback")).unwrap();
    std::fs::write(dir.join("fallback/exact.bin"), b"fallback").unwrap();
    assert_eq!(
        scene::resolve(&dir.join("fallback"), exact.to_str().unwrap()),
        exact
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn pmm_models_materials_accessories_and_background_load_without_rewriting_paths() {
    let dir = scratch("document");
    std::fs::create_dir_all(dir.join("Textures")).unwrap();
    let image = std::fs::read(fixtures().join("golden2/background.png")).unwrap();
    std::fs::write(dir.join("Textures/Image.PNG"), &image).unwrap();
    let mut pmx =
        mds_formats::pmx::Pmx::read(&std::fs::read(fixtures().join("chain8.pmx")).unwrap())
            .unwrap();
    let name = |text: &str| mds_formats::text::PmxText {
        raw: if pmx.globals[0] == 0 {
            text.encode_utf16().flat_map(u16::to_le_bytes).collect()
        } else {
            text.as_bytes().to_vec()
        },
        text: text.into(),
    };
    let absolute = dir
        .join("textures/image.png")
        .to_string_lossy()
        .into_owned();
    pmx.textures = vec![name("textures\\image.png"), name(&absolute)];
    for material in &mut pmx.materials {
        material.texture = 0;
        material.sphere = 1;
        material.sphere_mode = 1;
        material.shared_toon = 0;
        material.toon = 0;
    }
    std::fs::write(dir.join("Chain8.PMX"), pmx.write().unwrap()).unwrap();
    std::fs::copy(fixtures().join("accessory/cube.x"), dir.join("Cube.X")).unwrap();
    let mut doc = Document::startup();
    doc.apply(Command::LoadModel {
        path: "C:\\Old\\chain8.pmx".into(),
        data: pmx.write().unwrap(),
    })
    .unwrap();
    doc.pmm.picture.enabled = 1;
    doc.pmm.picture.path.text = "C:\\Old\\image.png".into();
    doc.pmm.picture.path.raw.fill(0);
    doc.pmm.picture.path.raw[..16].copy_from_slice(b"C:\\Old\\image.png");
    std::fs::write(dir.join("Image.PNG"), &image).unwrap();
    let data = doc.save().unwrap();
    let loaded = file::load(&data, &dir).unwrap();
    assert!(matches!(loaded.models[0], ModelFile::Pmx(_)));
    assert_eq!(loaded.pmm.models[0].path.text, "C:\\Old\\chain8.pmx");
    let mut assets = scene::Assets::load(&loaded, &dir).unwrap();
    assert!(assets.picture.is_some());
    assert!(assets.reload_textures(&loaded, &dir).is_empty());
    std::fs::write(dir.join("Textures/Image.PNG"), b"invalid image").unwrap();
    let errors = assets.reload_textures(&loaded, &dir);
    assert!(!errors.is_empty());
    assert!(errors.iter().any(|(name, _)| name == "textures\\image.png"));
    assert!(errors.iter().any(|(name, _)| name == &absolute));
    assert!(scene::accessory(&dir, "C:\\Old\\cube.x").is_some());
    let wave = std::fs::read(fixtures().join("script/inputs/tone.wav")).unwrap();
    std::fs::write(dir.join("Tone.WAV"), &wave).unwrap();
    assert_eq!(
        std::fs::read(scene::resolve(&dir, "C:\\Old\\tone.wav")).unwrap(),
        wave
    );
    assert_eq!(loaded.save().unwrap(), data);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn vac_ui_loads_case_folded_mesh_and_keeps_inner_name() {
    let dir = scratch("vac-ui");
    std::fs::create_dir_all(dir.join("Sub")).unwrap();
    std::fs::copy(fixtures().join("accessory/cube.x"), dir.join("Sub/mesh.x")).unwrap();
    let text = std::fs::read_to_string(fixtures().join("accessory/placed.vac"))
        .unwrap()
        .replace("cube.x", "Sub\\Mesh.X");
    let path = dir.join("placed.vac");
    std::fs::write(&path, &text).unwrap();
    let mut editor = mds_app::editor::Editor::empty();
    let mut status = String::new();
    let mut ctx = mds_app::ui::Ctx {
        editor: &mut editor,
        now_ms: 0,
        egui: None,
        viewport: None,
        status: &mut status,
    };
    mds_app::ui::file::load_vac_path(&mut ctx, &path).unwrap();
    assert_eq!(
        mds_accessory::vac::parse(text.as_bytes()).mesh,
        "Sub\\Mesh.X"
    );
    assert_eq!(ctx.editor.doc.pmm.accessories.len(), 1);
    assert_eq!(ctx.editor.doc.pmm.accessories[0].list_name.text, "Mesh.X");
    assert_eq!(ctx.editor.doc.pmm.accessories[0].state.scale, 2.5);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn uppercase_emm_is_discovered_but_save_path_remains_canonical() {
    let dir = scratch("emm");
    std::fs::copy(fixtures().join("chain8.pmx"), dir.join("chain8.pmx")).unwrap();
    let mut doc = Document::startup();
    doc.apply(Command::LoadModel {
        path: "chain8.pmx".into(),
        data: std::fs::read(fixtures().join("chain8.pmx")).unwrap(),
    })
    .unwrap();
    std::fs::write(dir.join("effect.fx"), b"effect").unwrap();
    let mut source = mme::Mme::none(&dir);
    source.assignments = vec![mds_mmert::emm::Assignment::default()];
    source.assignments[0].effect = dir.join("effect.fx").to_string_lossy().into_owned();
    let pmm = dir.join("Scene.PMM");
    std::fs::write(dir.join("Scene.EMM"), source.save_emm(&doc)).unwrap();
    let loaded = mme::Mme::autoload(&doc, Some(&pmm));
    assert!(!loaded.assignments[0].effect.is_empty());
    assert_eq!(mme::emm_path(&pmm), dir.join("Scene.emm"));
    let mut editor = mds_app::editor::Editor::new(doc, Some(pmm.clone())).unwrap();
    editor.mme = loaded;
    editor.save_as(&pmm).unwrap();
    assert!(dir.join("Scene.emm").is_file());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn toon_dialog_uses_selected_models_folder_and_preserves_typed_name() {
    let dir = scratch("toon-dialog");
    std::fs::create_dir_all(dir.join("Materials")).unwrap();
    let pmd = std::fs::read(fixtures().join("script3/inputs/lips.pmd")).unwrap();
    std::fs::write(dir.join("Lips.PMD"), &pmd).unwrap();
    std::fs::write(dir.join("Materials/Custom.BMP"), b"toon").unwrap();
    let mut editor =
        mds_app::editor::Editor::new(Document::startup(), Some(dir.join("Scene.pmm"))).unwrap();
    let egui = egui::Context::default();
    let mut status = String::new();
    let mut ctx = mds_app::ui::Ctx {
        editor: &mut editor,
        now_ms: 0,
        egui: Some(egui),
        viewport: None,
        status: &mut status,
    };
    mds_app::ui::model_panel::load(&mut ctx, "C:\\Old\\lips.pmd", pmd).unwrap();
    mds_app::actions::run(&mut ctx, "dlg:IDD_TOON_TEXTURE").unwrap();
    mds_app::ui::dialog::set_field(&mut ctx, 2, "materials\\custom.bmp");
    mds_app::ui::dialog::submit(&mut ctx).unwrap();
    let ModelFile::Pmd(pmd) = &ctx.editor.doc.models[0] else {
        panic!("PMD")
    };
    assert_eq!(
        pmd.extension.as_ref().unwrap().toon_textures[2].text,
        "materials\\custom.bmp"
    );
    assert_eq!(ctx.editor.doc.pmm.models[0].path.text, "C:\\Old\\lips.pmd");
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn scene_exact_direct_candidates_win_before_case_folded_candidates() {
    let dir = scratch("case-collision");
    for name in ["Model.PMX", "model.pmx"] {
        std::fs::write(dir.join(name), name).unwrap();
    }
    let literal = dir.join("literal\\asset.bin");
    std::fs::write(&literal, b"literal").unwrap();
    std::fs::create_dir_all(dir.join("literal")).unwrap();
    std::fs::write(dir.join("literal/asset.bin"), b"normalized").unwrap();
    assert_eq!(
        scene::resolve(Path::new("unused"), literal.to_str().unwrap()),
        literal
    );
    let stored = dir.join("model.pmx").to_string_lossy().replace('/', "\\");
    assert_eq!(
        scene::resolve(Path::new("unused"), &stored),
        dir.join("model.pmx")
    );
    assert_eq!(
        scene::resolve(&dir, "C:\\Old\\MODEL.PMX"),
        dir.join("Model.PMX")
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn material_paths_keep_symlink_parent_semantics() {
    let dir = scratch("symlink-parent");
    std::fs::create_dir_all(dir.join("models")).unwrap();
    std::fs::create_dir_all(dir.join("assets/sub")).unwrap();
    std::os::unix::fs::symlink(dir.join("assets/sub"), dir.join("models/link")).unwrap();
    let image = std::fs::read(fixtures().join("golden2/background.png")).unwrap();
    std::fs::write(dir.join("assets/toon.png"), &image).unwrap();
    std::fs::write(dir.join("models/toon.png"), b"wrong image").unwrap();
    let mut pmx =
        mds_formats::pmx::Pmx::read(&std::fs::read(fixtures().join("chain8.pmx")).unwrap())
            .unwrap();
    let absolute = dir
        .join("models/link/../toon.png")
        .to_string_lossy()
        .into_owned();
    pmx.textures = ["link\\..\\toon.png", absolute.as_str()]
        .into_iter()
        .map(|text| mds_formats::text::PmxText {
            raw: text.as_bytes().to_vec(),
            text: text.into(),
        })
        .collect();
    for material in &mut pmx.materials {
        material.texture = 0;
        material.sphere = 1;
        material.sphere_mode = 1;
        material.shared_toon = 0;
        material.toon = 0;
    }
    let mut doc = Document::startup();
    doc.apply(Command::LoadModel {
        path: dir.join("models/chain8.pmx").to_string_lossy().into_owned(),
        data: std::fs::read(fixtures().join("chain8.pmx")).unwrap(),
    })
    .unwrap();
    doc.models[0] = ModelFile::Pmx(pmx.into());
    std::fs::write(dir.join("models/chain8.pmx"), b"model").unwrap();
    let mut assets = scene::Assets::load(&doc, &dir).unwrap();
    assert!(assets.reload_textures(&doc, &dir).is_empty());
    std::fs::write(dir.join("assets/toon.png"), b"invalid target image").unwrap();
    let errors = assets.reload_textures(&doc, &dir);
    assert!(
        errors.iter().any(|(name, _)| name == "link\\..\\toon.png"),
        "{errors:?}"
    );
    assert!(errors.iter().any(|(name, _)| name == &absolute));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn trace_uses_the_executable_and_project_not_the_launch_directory() {
    use std::fs;
    let dir = scratch("foreign-cwd");
    let app = dir.join("application");
    let project = dir.join("project");
    let cwd = dir.join("other");
    for folder in [&app, &project, &cwd] {
        fs::create_dir_all(folder).unwrap();
    }
    let binary = Path::new(env!("CARGO_BIN_EXE_mds-app"));
    let copy = app.join(binary.file_name().unwrap());
    if fs::hard_link(binary, &copy).is_err() {
        fs::copy(binary, &copy).unwrap();
    }
    let bytes = fs::read(fixtures().join("chain8.pmx")).unwrap();
    let pmm = project.join("project.pmm");
    let trace = cwd.join("frame.bin");
    let save = |name: &str| {
        let mut doc = Document::startup();
        doc.apply(Command::LoadModel {
            path: name.into(),
            data: bytes.clone(),
        })
        .unwrap();
        file::write(&doc, &pmm).unwrap();
    };
    let run_path = |input: &Path, success: bool| {
        fs::write(&trace, b"keep").unwrap();
        let result = std::process::Command::new(&copy)
            .current_dir(&cwd)
            .arg("--mds-trace")
            .arg(input)
            .arg(&trace)
            .arg("2")
            .output()
            .unwrap();
        assert_eq!(result.status.success(), success, "{result:?}");
        let data = fs::read(&trace).unwrap();
        assert_eq!(data == b"keep", !success);
        data
    };

    let run = |success| run_path(&pmm, success);
    save("chain8.pmx");
    fs::write(app.join("chain8.pmx"), &bytes).unwrap();
    fs::write(cwd.join("chain8.pmx"), b"wrong model").unwrap();
    fs::write(project.join("chain8.pmx"), b"wrong model").unwrap();
    let expected = run(true);
    fs::write(cwd.join("chain8.pmx"), &bytes).unwrap();
    fs::write(project.join("chain8.pmx"), &bytes).unwrap();
    fs::write(app.join("chain8.pmx"), b"bad application model").unwrap();
    run(false);
    fs::write(app.join("chain8.pmx"), &bytes).unwrap();
    for folder in [&cwd, &project] {
        fs::write(folder.join("chain8.fx"), b"float nope(;").unwrap();
    }
    assert_eq!(run(true), expected);

    // UserFile 以下は移動前の PC のパスよりも、現在の実行ファイル側を優先する。
    save(r"C:\Old\UserFile\Model\chain8.pmx");
    for root in [&app, &project] {
        fs::create_dir_all(root.join("UserFile/Model")).unwrap();
    }
    let local = app.join("UserFile/Model/chain8.pmx");
    let moved = project.join("UserFile/Model/chain8.pmx");
    fs::write(&local, &bytes).unwrap();
    fs::write(&moved, b"bad project model").unwrap();
    assert_eq!(run(true), expected);
    fs::remove_file(local).unwrap();
    run(false);
    fs::write(&moved, &bytes).unwrap();
    assert_eq!(run(true), expected);

    // PMM 自体が UserFile 配下なら、そのツリーのモデルが元の絶対名よりも優先される。
    let original = dir.join("old/UserFile/Model/chain8.pmx");
    fs::create_dir_all(original.parent().unwrap()).unwrap();
    fs::write(&original, b"bad original").unwrap();
    save(original.to_str().unwrap());
    let nested = project.join("UserFile/Project/scene.pmm");
    fs::create_dir_all(nested.parent().unwrap()).unwrap();
    fs::copy(&pmm, &nested).unwrap();
    run(false);
    assert_eq!(run_path(&nested, true), expected);
    fs::write(&original, &bytes).unwrap();
    fs::write(&moved, b"bad relocated file").unwrap();
    assert_eq!(run(true), expected);
    run_path(&nested, false);
    #[cfg(windows)]
    for _ in 0..3 {
        const ERROR_SHARING_VIOLATION: i32 = 32;
        match fs::remove_dir_all(&dir) {
            Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            result => return result.unwrap(),
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

fn fixed_path(text: &str) -> mds_formats::text::FixedSjis<256> {
    let mut raw = [0; 256];
    raw[..text.len()].copy_from_slice(text.as_bytes());
    mds_formats::text::FixedSjis {
        raw,
        text: text.into(),
    }
}

/// `chain8.pmx` with one texture on every material.
fn textured_model(texture: &str) -> Vec<u8> {
    let bytes = std::fs::read(fixtures().join("chain8.pmx")).unwrap();
    let mut pmx = mds_formats::pmx::Pmx::read(&bytes).unwrap();
    pmx.textures = vec![mds_formats::text::PmxText {
        raw: texture.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        text: texture.into(),
    }];
    for material in &mut pmx.materials {
        (material.texture, material.sphere_mode) = (0, 0);
        (material.shared_toon, material.toon) = (1, 0);
    }
    pmx.write().unwrap()
}

/// The files `access` refused as outside, by name.
fn outside(access: &Access) -> Vec<String> {
    let refused = access.take_refused().into_iter();
    refused
        .map(|r| {
            assert_eq!(r.reason, Reason::Outside, "{:?}", r.path);
            r.path.file_name().unwrap().to_string_lossy().into_owned()
        })
        .collect()
}

/// A project in `in` whose model, accessory and media name files in `out`.
fn reaching_project(dir: &Path) -> PathBuf {
    let (inside, out) = (dir.join("in"), dir.join("out"));
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    for (from, to) in [
        ("golden2/background.png", "texture.png"),
        ("golden2/background.png", "picture.png"),
        ("script/inputs/tone.wav", "tone.wav"),
        ("accessory/cube.x", "cube.x"),
    ] {
        std::fs::copy(fixtures().join(from), out.join(to)).unwrap();
    }
    std::fs::write(
        inside.join("model.pmx"),
        textured_model("..\\out\\texture.png"),
    )
    .unwrap();
    std::fs::write(out.join("other.pmx"), textured_model("none.png")).unwrap();
    let vac = std::fs::read_to_string(fixtures().join("accessory/placed.vac")).unwrap();
    let vac = vac.replace("cube.x", "..\\out\\cube.x");
    std::fs::write(inside.join("cube.vac"), &vac).unwrap();
    let mut doc = Document::startup();
    doc.apply(Command::LoadModel {
        path: "model.pmx".into(),
        data: std::fs::read(inside.join("model.pmx")).unwrap(),
    })
    .unwrap();
    doc.apply(Command::LoadVac {
        path: "\\cube.vac".into(),
        vac: vac.into_bytes(),
        mesh_path: "\\cube.x".into(),
        mesh: std::fs::read(out.join("cube.x")).unwrap(),
    })
    .unwrap();
    doc.pmm.accessories[0].path = fixed_path("cube.vac");
    let stored = |name: &str| fixed_path(&out.join(name).to_string_lossy());
    doc.pmm.picture.enabled = 1;
    doc.pmm.picture.path = stored("picture.png");
    doc.pmm.wave.enabled = 1;
    doc.pmm.wave.path = stored("tone.wav");
    let pmm = inside.join("scene.pmm");
    std::fs::write(&pmm, doc.save().unwrap()).unwrap();
    pmm
}

#[test]
fn an_agents_project_leaves_the_files_outside_its_folders_unread() {
    let dir = scratch("access-project");
    let pmm = reaching_project(&dir);
    // A person's project reads them all.
    let editor = Editor::open(&pmm).unwrap();
    assert!(editor.wave.is_some());
    let assets = scene::Assets::load(&editor.doc, &dir.join("in")).unwrap();
    assert!(assets.picture.is_some() && assets.accessories[0].is_some());

    let access = Access::within([dir.join("in")]).unwrap();
    let mut editor = access.enter(|| Editor::open(&pmm)).unwrap();
    let all = ["cube.x", "picture.png", "texture.png", "tone.wav"];
    assert_eq!(outside(&access), all);
    assert!(editor.wave.is_none());
    let assets = scene::Assets::load(&editor.doc, &dir.join("in")).unwrap();
    assert!(assets.picture.is_none() && assets.accessories[0].is_none());
    assert_eq!(outside(&access), ["cube.x", "picture.png", "texture.png"]);
    // The person reads the textures again: the project is still the agent's.
    assert_eq!(editor.reload_textures(), []);
    assert_eq!(outside(&access), ["texture.png"]);
    assert_eq!(editor.doc.save().unwrap(), {
        let mut doc = Editor::open(&pmm).unwrap().doc;
        doc.pmm.wave = editor.doc.pmm.wave.clone();
        doc.save().unwrap()
    });

    // A model outside is missing, not read.
    let mut doc = Document::load(&std::fs::read(&pmm).unwrap(), |_| None).unwrap();
    doc.pmm.models[0].path = fixed_path(&dir.join("out/other.pmx").to_string_lossy());
    let data = doc.pmm.write().unwrap();
    let load = || file::load(&data, &dir.join("in")).unwrap().models.remove(0);
    assert!(matches!(load(), ModelFile::Pmx(_)));
    assert!(matches!(access.enter(load), ModelFile::Missing));
    assert_eq!(outside(&access), ["other.pmx"]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn each_model_keeps_the_access_it_was_loaded_with() {
    let dir = scratch("access-models");
    let pmm = reaching_project(&dir);
    let access = Access::within([dir.join("in")]).unwrap();
    let model = dir.join("in/model.pmx");
    // The person's model is read in full although the agent's load reads every texture again.
    let mut editor = Editor::open(&pmm).unwrap();
    access.enter(|| editor.load_model(&model)).unwrap();
    assert_eq!(outside(&access), ["texture.png"]);
    let broken = dir.join("out/texture.png");
    std::fs::write(&broken, b"not a picture").unwrap();
    let errors = editor.reload_textures();
    assert_eq!(
        errors.len(),
        1,
        "only the person's model finds it: {errors:?}"
    );
    assert_eq!(outside(&access), ["texture.png"]);
    // Nor does one that an edit puts in the place of the person's.
    let mut other = Editor::open(&pmm).unwrap();
    let slot = other.doc.pmm.models[0].slot;
    let replace = access.enter(|| {
        let mut conn = other.connect();
        other.transact(&mut conn, |tx| {
            tx.apply(Edit::new(Command::DeleteModel(slot)).unwrap())?;
            tx.load_model("model.pmx".as_ref())
        })
    });
    assert_eq!(replace, Ok(slot));
    assert_eq!(outside(&access), ["texture.png"]);
    assert_eq!(other.reload_textures(), []);
    assert_eq!(outside(&access), ["texture.png"]);
    // Saving the agent's model elsewhere or deleting the person's does not free it.
    let slots: Vec<u8> = editor.doc.pmm.models.iter().map(|m| m.slot).collect();
    editor.apply(Command::DeleteModel(slots[0])).unwrap();
    assert_eq!(outside(&access), ["texture.png"]);
    assert_eq!(editor.reload_textures(), []);
    assert_eq!(outside(&access), ["texture.png"]);
    // In its place, the person's own model is the person's.
    editor.apply(Command::DeleteModel(slots[1])).unwrap();
    editor.load_model(&model).unwrap();
    editor.load_model(&model).unwrap();
    assert_eq!(editor.reload_textures().len(), 2);
    assert!(outside(&access).is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_small_file_that_decodes_to_a_huge_picture_is_refused_before_it_is_decoded() {
    let dir = scratch("access-huge");
    let pmm = reaching_project(&dir);
    // 12000 x 12000 grey pixels are 576 MB of RGBA.
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, 12000, 12000);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::One);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&vec![0; 1500 * 12000]).unwrap();
    writer.finish().unwrap();
    for name in ["texture.png", "picture.png"] {
        std::fs::write(dir.join("out").join(name), &png).unwrap();
    }
    let access = Access::within([&dir]).unwrap();
    let editor = access.enter(|| Editor::open(&pmm)).unwrap();
    let refused = access.take_refused();
    let reasons: Vec<_> = refused.iter().map(|r| r.reason).collect();
    assert_eq!(reasons, [Reason::ImageSize; 2], "{refused:?}");
    assert!(editor.wave.is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

/// The application stores what it loads this way on every system.
fn stored(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\")
}

#[test]
fn a_path_with_backslashes_is_found_in_the_folders_and_refused_outside() {
    let dir = scratch("access-backslash");
    std::fs::create_dir_all(dir.join("in/project")).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    // The current folder is not in the access: these are absolute, not names below it.
    let find = |file: &Path| {
        let project = dir.join("in/project");
        let mesh = access.enter(|| scene::accessory(&project, &stored(file)));
        (mesh.is_some(), access.take_refused())
    };
    for folder in ["in", "out"] {
        let file = dir.join(folder).join("accessory/cube.x");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let before = find(&file);
        std::fs::copy(fixtures().join("accessory/cube.x"), &file).unwrap();
        let after = find(&file);
        let refused: Vec<_> = after.1.iter().map(|r| (&r.path, r.reason)).collect();
        if folder == "in" {
            assert!(after.0);
            assert_eq!(refused, []);
        } else {
            assert!(!after.0);
            assert_eq!(refused, [(&file, Reason::Outside)]);
            assert_eq!(before, after, "whether the file is there is not told");
            // Nor when a file of the same name takes its place.
            let moved = dir.join("in/project/cube.x");
            std::fs::copy(&file, &moved).unwrap();
            assert_eq!(find(&file), (true, vec![]));
            std::fs::remove_file(&file).unwrap();
            assert_eq!(find(&file), (true, vec![]));
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// [`reaching_project`] with more files in `out`, and a mesh in `in` whose texture is there.
fn reaching_assets(dir: &Path) {
    reaching_project(dir);
    let (inside, out) = (dir.join("in"), dir.join("out"));
    let movies = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-media/tests/fixtures/bgmovie");
    std::fs::copy(movies.join("mjpeg.avi"), out.join("movie.avi")).unwrap();
    let mesh = std::fs::read_to_string(fixtures().join("accessory/cube.x")).unwrap();
    let mesh = mesh.replace("cube.bmp", "../out/texture.png");
    std::fs::write(inside.join("mesh.x"), &mesh).unwrap();
}

/// Loads the asset `name` of [`reaching_assets`].
fn load_asset(dir: &Path, name: &str) -> Command {
    let read = |name: &str| std::fs::read(dir.join(name)).unwrap();
    let path = |name: &str| stored(&dir.join(name));
    match name {
        "mesh.x" => Command::LoadAccessory {
            path: path("in/mesh.x"),
            data: read("in/mesh.x"),
        },
        "cube.x" => Command::LoadVac {
            path: path("in/cube.vac"),
            vac: read("in/cube.vac"),
            mesh_path: path("in/cube.x"),
            mesh: read("out/cube.x"),
        },
        "movie.avi" => Command::LoadBackgroundMovie {
            path: path("out/movie.avi"),
            data: read("out/movie.avi"),
        },
        "picture.png" => Command::LoadBackgroundPicture {
            path: path("out/picture.png"),
            data: read("out/picture.png"),
        },
        "tone.wav" => Command::LoadWave {
            path: path("out/tone.wav"),
            data: read("out/tone.wav"),
        },
        _ => unreachable!(),
    }
}

/// The files an agent adds to a person's scene are the agent's for every later read.
#[test]
fn what_an_agent_adds_to_a_persons_scene_keeps_its_access() {
    let dir = scratch("access-added");
    reaching_assets(&dir);
    let inside = dir.join("in");
    let load = |name: &str| load_asset(&dir, name);
    let agent = Access::within([&inside]).unwrap();
    for (name, refused, stays) in [
        ("mesh.x", "texture.png", false),
        ("cube.x", "cube.x", false),
        ("movie.avi", "movie.avi", false),
        ("picture.png", "picture.png", true),
        ("tone.wav", "tone.wav", false),
    ] {
        for access in [&agent, &Access::default()] {
            let expected = if *access == agent {
                vec![refused]
            } else {
                vec![]
            };
            let names = |access: &Access| {
                let mut names = outside(access);
                names.dedup();
                names
            };
            let mut editor = Editor::empty();
            editor.doc.edit.viewport = Some(mds_app::viewport::media_viewport([0, 0, 640, 480]));
            access.enter(|| editor.apply(load(name))).unwrap();
            // The other puts the same file in its place: a restore brings back what this one saw.
            let seen = |e: &Editor| {
                e.with_stage([64, 48], &[[0.0; 2]], |_, s| {
                    (s.accessories.len(), s.movie.is_some(), s.picture.is_some())
                })
                .unwrap()
            };
            let (before, there) = (editor.snapshot(), seen(&editor));
            let other = match *access == agent {
                true => Access::default(),
                false => agent.clone(),
            };
            if !editor.doc.pmm.accessories.is_empty() {
                editor.apply(Command::DeleteAccessory(0)).unwrap();
            }
            other.enter(|| editor.apply(load(name))).unwrap();
            agent.take_refused();
            editor.restore(before).unwrap();
            assert_eq!(seen(&editor), there, "{name} restored");
            // The snapshot holds the wave itself.
            let again = if name == "tone.wav" {
                &vec![]
            } else {
                &expected
            };
            assert_eq!(&names(access), again, "{name} restored");
            // The person opens the assets again, then shows the picture in a new scene.
            scene::Assets::load(&editor.doc, &inside).unwrap();
            Editor::new(editor.doc.clone(), Some(inside.join("scene.pmm"))).unwrap();
            assert_eq!(names(access), expected, "{name}");
            editor.apply(Command::NewScene).unwrap();
            // Hidden, but still named.
            let _ = editor.apply(Command::ShowBackgroundPicture(true));
            let expected = if stays { expected } else { vec![] };
            assert_eq!(names(access), expected, "{name} in a new scene");
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// The same for an edit beside the person, whose own file of that name was there before.
#[test]
fn what_an_edit_of_an_agent_brings_keeps_its_access() {
    let dir = scratch("access-edit");
    reaching_assets(&dir);
    let inside = dir.join("in");
    let agent = Access::within([&inside]).unwrap();
    let names = |access: &Access| {
        let mut names = outside(access);
        names.dedup();
        names
    };
    let edit = |c: Command| Edit::new(c).unwrap();
    let person = |name: &str| {
        let mut editor = Editor::empty();
        editor.doc.edit.viewport = Some(mds_app::viewport::media_viewport([0, 0, 640, 480]));
        editor.apply(load_asset(&dir, name)).unwrap();
        editor
    };
    let seen = |e: &Editor| {
        e.with_stage([64, 48], &[[0.0; 2]], |_, s| {
            (s.accessories.len(), s.movie.is_some(), s.picture.is_some())
        })
        .unwrap()
    };
    for (name, refused, left) in [
        // Its texture alone is outside.
        ("mesh.x", "texture.png", (1, false, false)),
        ("cube.x", "cube.x", (0, false, false)),
        ("movie.avi", "movie.avi", (0, false, false)),
        ("picture.png", "picture.png", (0, false, false)),
    ] {
        let mut editor = person(name);
        assert_ne!(seen(&editor), (0, false, false), "{name}");
        let mut conn = editor.connect();
        let replace = agent.enter(|| {
            editor.transact(&mut conn, |tx| {
                if !tx.doc().pmm.accessories.is_empty() {
                    tx.apply(edit(Command::DeleteAccessory(0)))?;
                }
                tx.apply(edit(load_asset(&dir, name)))
            })
        });
        assert_eq!(replace, Ok(()), "{name}");
        assert_eq!(names(&agent), [refused], "{name}");
        assert_eq!(seen(&editor), left, "{name}");
        // The person opens it again later.
        Editor::new(editor.doc.clone(), Some(inside.join("scene.pmm"))).unwrap();
        assert_eq!(names(&agent), [refused], "{name} again");
    }
    // Without its sound the edit is not whole.
    let mut editor = person("tone.wav");
    let mut conn = editor.connect();
    let load = edit(load_asset(&dir, "tone.wav"));
    let wave = agent.enter(|| editor.transact(&mut conn, |tx| tx.apply(load)));
    assert!(matches!(wave, Err(Refused::Failed(_))), "{wave:?}");
    assert_eq!(names(&agent), ["tone.wav"]);
    Editor::new(editor.doc.clone(), Some(inside.join("scene.pmm"))).unwrap();
    assert!(outside(&agent).is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_project_of_an_agent_leaves_a_movie_outside_unread() {
    let dir = scratch("access-movie");
    let pmm = reaching_project(&dir);
    let movies = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-media/tests/fixtures/bgmovie");
    std::fs::copy(movies.join("mjpeg.avi"), dir.join("out/movie.avi")).unwrap();
    let mut doc = Document::startup();
    doc.pmm.avi.enabled = 1;
    doc.pmm.avi.path = fixed_path(&dir.join("out/movie.avi").to_string_lossy());
    std::fs::write(&pmm, doc.save().unwrap()).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    access.enter(|| Editor::open(&pmm)).unwrap();
    assert_eq!(outside(&access), ["movie.avi"]);
    // Inside, a frame that is too large is not decoded either.
    let huge = Access::within([&dir]).unwrap();
    let mut avi = std::fs::read(dir.join("out/movie.avi")).unwrap();
    let format = avi.windows(4).position(|w| w == b"strf").unwrap() + 8;
    for field in [4, 8] {
        avi[format + field..][..4].copy_from_slice(&20_000u32.to_le_bytes());
    }
    std::fs::write(dir.join("out/movie.avi"), avi).unwrap();
    huge.enter(|| Editor::open(&pmm)).unwrap();
    assert_eq!(huge.take_refused()[0].reason, Reason::ImageSize);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_vac_an_agent_loads_does_not_reach_outside() {
    let dir = scratch("access-vac");
    reaching_project(&dir);
    let access = Access::within([dir.join("in")]).unwrap();
    let mut editor = Editor::empty();
    let mut status = String::new();
    let mut ctx = mds_app::ui::Ctx {
        editor: &mut editor,
        now_ms: 0,
        egui: None,
        viewport: None,
        status: &mut status,
    };
    let vac = dir.join("in/cube.vac");
    let load = |ctx: &mut _| mds_app::ui::file::load_vac_path(ctx, &vac);
    assert!(access.enter(|| load(&mut ctx)).is_err());
    assert_eq!(outside(&access), ["cube.x"]);
    assert!(ctx.editor.doc.pmm.accessories.is_empty());
    load(&mut ctx).unwrap();
    assert_eq!(ctx.editor.doc.pmm.accessories.len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

/// A person's PMD in `out` with a texture beside it; `image` names files that do not decode, so
/// that reading one shows.
#[test]
fn a_file_name_an_agent_puts_in_a_persons_model_has_the_agents_access() {
    let dir = scratch("access-toons");
    let (inside, out) = (dir.join("in"), dir.join("out"));
    for folder in [&inside, &out] {
        std::fs::create_dir_all(folder).unwrap();
        for name in ["own.bmp", "toon.bmp", "lips.pmd"] {
            std::fs::write(folder.join(name), b"not a picture").unwrap();
        }
    }
    let bytes = std::fs::read(fixtures().join("script3/inputs/lips.pmd")).unwrap();
    let mut pmd = mds_formats::pmd::Pmd::read(&bytes).unwrap();
    for material in &mut pmd.materials {
        material.toon = 0;
        material.texture.raw.fill(0);
        material.texture.raw[..7].copy_from_slice(b"own.bmp");
        material.texture.text = "own.bmp".into();
    }
    let access = Access::within([&inside]).unwrap();
    let read = |doc: &Document| -> Vec<String> {
        let mut assets = scene::Assets::load(doc, &dir).unwrap();
        let errors = assets.reload_textures(doc, &dir);
        errors.into_iter().map(|(name, _)| name).collect()
    };
    let toons = |name: &str| Command::SetToonFileNames(vec![name.into(); 10]);
    let mut person = Document::startup();
    person
        .apply(Command::LoadModel {
            path: out.join("lips.pmd").to_string_lossy().into_owned(),
            data: mds_formats::pmd::Pmd::write(&pmd).unwrap(),
        })
        .unwrap();
    assert_eq!(read(&person), ["own.bmp"]);

    // One name of the ten too long: none is taken.
    let mut doc = person.clone();
    let mut names = vec!["toon.bmp".to_string(); 10];
    names[9] = "x".repeat(150);
    let long = access.enter(|| doc.apply(Command::SetToonFileNames(names)));
    assert!(long.is_err());
    assert_eq!(read(&doc), ["own.bmp"]);
    assert!(outside(&access).is_empty());
    // The agent's name is the agent's, the rest of the model stays the person's.
    access.enter(|| doc.apply(toons("toon.bmp"))).unwrap();
    assert_eq!(read(&doc), ["own.bmp"]);
    assert_eq!(outside(&access), ["toon.bmp"]);
    // So it is when the edit runs beside the person.
    let mut editor = Editor::new(person.clone(), Some(dir.join("scene.pmm"))).unwrap();
    let slot = person.pmm.models[0].slot;
    let mut conn = editor.connect();
    let named = access.enter(|| {
        editor.transact(&mut conn, |tx| {
            tx.at(Target::Model(slot), 0)?;
            tx.apply(Edit::new(toons("toon.bmp")).unwrap())
        })
    });
    assert_eq!(named, Ok(()));
    assert_eq!(outside(&access), ["toon.bmp"]);
    assert_eq!(read(&editor.doc), ["own.bmp"]);
    assert_eq!(outside(&access), ["toon.bmp"]);
    // A name the model has already shows the agent nothing new.
    access.enter(|| doc.apply(toons("own.bmp"))).unwrap();
    assert_eq!(read(&doc), ["own.bmp"]);
    assert!(outside(&access).is_empty());
    access
        .enter(|| doc.apply(toons("..\\in\\toon.bmp")))
        .unwrap();
    assert_eq!(read(&doc), ["own.bmp", "..\\in\\toon.bmp"]);
    // The person names it, and has it.
    doc.apply(toons("toon.bmp")).unwrap();
    assert_eq!(read(&doc), ["own.bmp", "toon.bmp"]);
    assert!(outside(&access).is_empty());

    // A model the agent moves is the agent's in its new place.
    let slot = person.pmm.models[0].slot;
    let to = |folder: &Path| Command::SetModelPath {
        slot,
        path: folder.join("lips.pmd").to_string_lossy().into_owned(),
    };
    access.enter(|| doc.apply(to(&inside))).unwrap();
    assert_eq!(read(&doc), ["own.bmp", "toon.bmp"]);
    access.enter(|| doc.apply(to(&out))).unwrap();
    assert!(read(&doc).is_empty());
    let mut refused = outside(&access);
    refused.dedup();
    assert_eq!(refused, ["lips.pmd", "own.bmp", "toon.bmp"]);
    std::fs::remove_dir_all(dir).unwrap();
}
