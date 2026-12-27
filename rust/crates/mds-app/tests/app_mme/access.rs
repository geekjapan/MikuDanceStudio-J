//! The effects of a scene an agent opened: what they name outside its folders is not read, and
//! nothing of it shows, whoever draws the frame. The file outside is `out/secret.fxsub`, whose
//! text reaches the log and the disassembly when a person's effect includes it.

use super::menu::run;
use super::{fixtures, stage, vkd3d_lib};
use mds_app::editor::Editor;
use mds_app::mme::View;
use mds_app::ui::mme::{answer, dialog, select, select_tab, Row};
use mds_formats::path::{Access, Reason};
use std::path::{Path, PathBuf};

const SECRET: &str = "SECRET_c0ffee";

/// The `control` scene in `in`, its effect rewritten by `edit`.
fn scene(name: &str, edit: impl FnOnce(String) -> String) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("mds-app-access-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    stage("control", &dir.join("in"), Path::new(""));
    let source = format!("#ifdef FAIL\n#error {SECRET}\n#endif\nfloat {SECRET};\n");
    std::fs::write(dir.join("out/secret.fxsub"), source).unwrap();
    let effect = dir.join("in/mmegold/control.fx");
    let bytes = std::fs::read(&effect).unwrap();
    std::fs::write(
        &effect,
        edit(latin(&bytes))
            .chars()
            .map(|c| c as u8)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    (dir, effect)
}

/// The Shift-JIS source with a character per byte, so that an edit keeps the rest.
fn latin(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

pub fn draw(editor: &Editor) -> Result<Vec<u8>, String> {
    let camera = editor.camera_frame();
    let view = View {
        camera,
        view_offset: [0.0; 2],
        shadow_map: Default::default(),
        shadow_map_display: false,
        light: [0.6, 0.6, 0.6, -0.5, -1.0, 0.5],
        frame: 0,
        elapsed: 0.0,
        size: [64, 36],
    };
    editor.mme.render(&editor.doc, &editor.physics, &view)
}

/// Everything the effects say about themselves, after a frame.
fn shown(editor: &Editor, effect: &Path) -> String {
    let frame = draw(editor).map(|_| ());
    let assembly = editor
        .mme
        .disassemble(&effect.to_string_lossy(), &Access::default());
    let targets = editor.mme.offscreen_targets();
    let log = editor.mme.log.borrow();
    format!("{frame:?}\n{assembly}\n{targets:?}\n{log:?}")
}

/// Whether effects draw here: an adapter and the vkd3d-shader library.
pub fn ready() -> bool {
    let gpu = mds_mmert::Gpu::new().ok().flatten().is_some();
    let ready = gpu && mds_shader::vkd3d::Vkd3d::open(&vkd3d_lib()).is_ok();
    if !ready {
        eprintln!("SKIP: no wgpu adapter or no vkd3d-shader");
    }
    ready
}

fn open(dir: &Path, access: &Access) -> Editor {
    let mut editor = access
        .enter(|| Editor::open(&dir.join("in/control.pmm")))
        .unwrap();
    editor.mme.vkd3d = Some(vkd3d_lib());
    editor
}

fn refused(access: &Access) -> Vec<(PathBuf, Reason)> {
    let refused = access.take_refused().into_iter();
    refused.map(|r| (r.path, r.reason)).collect()
}

#[test]
fn an_include_outside_the_folders_shows_nowhere() {
    if !ready() {
        return;
    }
    for define in ["", "#define FAIL\n"] {
        let include = format!("{define}#include \"../../out/secret.fxsub\"\n");
        let (dir, effect) = scene("include", |fx| include + &fx);
        let access = Access::within([dir.join("in")]).unwrap();
        let editor = open(&dir, &access);
        // The window draws the frame, the agent reads the text.
        let text = access.enter(|| {
            Access::default().enter(|| draw(&editor)).unwrap();
            shown(&editor, &effect)
        });
        assert!(!text.contains(SECRET), "{text}");
        assert_eq!(editor.mme.loaded(), 0, "{text}");
        let secret = [(dir.join("out/secret.fxsub"), Reason::Outside)];
        assert_eq!(refused(&access), secret);
        // The next frames do not try again.
        draw(&editor).unwrap();
        assert_eq!(refused(&access), []);
        // The person asks for the assembly of the agent's effect.
        let mut editor = editor;
        select(&[Row::Object(0)]);
        run(&mut editor, "menu:mme-dialog-40014");
        assert_eq!(dialog::disassembly().as_deref(), Some(""));
        assert_eq!(refused(&access), secret);
        let log = editor.mme.log.borrow().concat();
        assert!(!log.contains(SECRET), "{log}");
        // A person's scene reads it, and says so when it fails.
        let editor = open(&dir, &Access::default());
        let text = shown(&editor, &effect);
        assert_eq!(text.contains(SECRET), !define.is_empty(), "{text}");
        assert_eq!(editor.mme.loaded(), usize::from(define.is_empty()));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn auto_reload_keeps_the_access_of_the_effect() {
    if !ready() {
        return;
    }
    let (dir, effect) = scene("reload", |fx| fx);
    let secret = (dir.join("out/secret.fxsub"), Reason::Outside);
    let access = Access::within([dir.join("in")]).unwrap();
    let mut editor = open(&dir, &access);
    draw(&editor).unwrap();
    assert_eq!((editor.mme.loaded(), refused(&access)), (1, vec![]));
    let mut source = b"#include \"../../out/secret.fxsub\"\n".to_vec();
    source.extend(std::fs::read(&effect).unwrap());
    std::fs::write(&effect, source).unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    let file = std::fs::File::options().write(true).open(&effect).unwrap();
    file.set_modified(later).unwrap();
    assert_eq!(editor.mme.reload_changed(), 1);
    draw(&editor).unwrap();
    assert_eq!(
        (editor.mme.loaded(), refused(&access)),
        (0, vec![secret.clone()])
    );

    // Another object that goes does not free it, nor does Reload All.
    let other = editor.doc.pmm.models[1].slot;
    editor.apply(mds_doc::Command::DeleteModel(other)).unwrap();
    editor.mme.unload();
    draw(&editor).unwrap();
    assert_eq!((editor.mme.loaded(), refused(&access)), (0, vec![secret]));

    // The person picks the same effect: now it is the person's.
    let path = editor.mme.assignments[0].effect.clone();
    editor.mme.assignments[0].assign(-1, path);
    editor.mme.unload();
    draw(&editor).unwrap();
    assert_eq!((editor.mme.loaded(), refused(&access)), (1, vec![]));
    std::fs::remove_dir_all(dir).unwrap();
}

/// `turn.fx` and `draw.fx` of the mds-mmert tests: a carrier that draws `morph4.pmx`, whose row
/// this adds, into its target.
fn carrier(row: &str) -> (String, String) {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-mmert/tests/data");
    let read = |name| std::fs::read_to_string(data.join(name)).unwrap();
    let rows = "CHAIN*.pmx = draw.fx;";
    let turn = read("turn.fx");
    assert!(turn.contains(rows));
    (turn.replace(rows, row), read("draw.fx"))
}

#[test]
fn what_an_effect_names_outside_the_folders_is_refused() {
    if !ready() {
        return;
    }
    let texture = "texture Outside < string ResourceName = \"../../out/a.png\"; >;\n\
                   sampler OutsideS = sampler_state { texture = <Outside>; };\n";
    let secret = "#include \"../../out/secret.fxsub\"\n";
    let row = |row: &str| carrier(row).0;
    // A row's effect inside inherits the access of the one that has the row.
    let cases: [(&str, String, &str, usize); 3] = [
        ("texture", texture.to_owned() + &row(""), "a.png", 0),
        ("row", row("morph4.pmx = ../../out/draw.fx;"), "draw.fx", 0),
        ("inner", row("morph4.pmx = inner.fx;"), "secret.fxsub", 1),
    ];
    for (name, source, file, loaded) in cases {
        let (dir, effect) = scene(name, |_| source);
        let draws = carrier("").1;
        std::fs::write(
            effect.with_file_name("inner.fx"),
            secret.to_owned() + &draws,
        )
        .unwrap();
        std::fs::write(dir.join("out/draw.fx"), draws).unwrap();
        let image = fixtures().join("golden2/background.png");
        std::fs::copy(image, dir.join("out/a.png")).unwrap();
        let access = Access::within([dir.join("in")]).unwrap();
        let editor = open(&dir, &access);
        draw(&editor).unwrap();
        let log = &editor.mme.log;
        let expected = [(dir.join("out").join(file), Reason::Outside)];
        assert_eq!(refused(&access), expected, "{log:?}");
        assert_eq!(editor.mme.loaded(), loaded, "{name}: {log:?}");
        let editor = open(&dir, &Access::default());
        draw(&editor).unwrap();
        let all = 1 + usize::from(name != "texture");
        assert_eq!(editor.mme.loaded(), all, "{name}: {:?}", editor.mme.log);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn an_effect_an_emm_names_outside_the_folders_is_refused() {
    if !ready() {
        return;
    }
    let (dir, _) = scene("emm", |fx| fx);
    let file = dir.join("out/row.fx");
    std::fs::write(&file, carrier("").1).unwrap();
    let emm = dir.join("in/control.emm");
    let text = std::fs::read_to_string(&emm).unwrap();
    std::fs::write(&emm, format!("{text}Pmd1 = {}\r\n", file.display())).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    let editor = open(&dir, &access);
    let expected = [(file.clone(), Reason::Outside)];
    assert_eq!(refused(&access), expected);
    draw(&editor).unwrap();
    assert_eq!(
        (editor.mme.loaded(), refused(&access)),
        (1, expected.to_vec())
    );
    // The same row from an EMD.
    let emd = dir.join("in/one.emd");
    let text = format!(
        "[Info]\r\nVersion = 3\r\n\r\n[Effect]\r\nObj = {}\r\n",
        file.display()
    );
    std::fs::write(&emd, text).unwrap();
    let mut editor = open(&dir, &Access::default());
    select(&[Row::Object(1)]);
    answer(Some(emd));
    access.enter(|| run(&mut editor, "menu:mme-dialog-40016"));
    assert_eq!(editor.mme.assignments[1].effect, file.to_string_lossy());
    draw(&editor).unwrap();
    assert_eq!(
        (editor.mme.loaded(), refused(&access)),
        (1, expected.to_vec())
    );
    // A person who opens the same mapping has all of it.
    editor.mme.load_emm(&editor.doc, &emm).unwrap();
    draw(&editor).unwrap();
    assert_eq!((editor.mme.loaded(), refused(&access)), (2, vec![]));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_effect_chosen_for_a_target_has_the_access_of_who_chose_it() {
    if !ready() {
        return;
    }
    let (turn, draws) = carrier("");
    let (dir, _) = scene("chosen", |_| turn);
    let file = dir.join("out/draw.fx");
    std::fs::write(&file, draws).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    let mut editor = open(&dir, &Access::default());
    draw(&editor).unwrap();
    let target = editor.mme.offscreen_targets().remove(0);
    select_tab(Some((target.file, target.name)));
    select(&[Row::Object(1)]);
    let mut choose = |access: &Access| {
        answer(Some(file.clone()));
        access.enter(|| run(&mut editor, "menu:mme-dialog-40007"));
        draw(&editor).unwrap();
        run(&mut editor, "menu:mme-dialog-40014");
        let empty = dialog::disassembly().unwrap().is_empty();
        (editor.mme.loaded(), empty)
    };
    // Then the person asks for the assembly of the row.
    let expected = [(file.clone(), Reason::Outside)];
    assert_eq!(choose(&access), (1, true));
    assert_eq!(refused(&access), expected);
    assert_eq!(choose(&Access::default()), (2, false));
    assert!(refused(&access).is_empty());
    select_tab(None);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_effect_over_the_include_limit_is_not_read_again_each_frame() {
    if !ready() {
        return;
    }
    let (dir, effect) = scene("many", |fx| "#include \"f0.fxsub\"\n".to_owned() + &fx);
    let folder = effect.parent().unwrap();
    for i in 0..9 {
        let next = format!("#include \"f{}.fxsub\"\n", i + 1);
        std::fs::write(folder.join(format!("f{i}.fxsub")), next.repeat(3)).unwrap();
    }
    std::fs::write(folder.join("f9.fxsub"), "\n").unwrap();
    let access = Access::within([&dir]).unwrap();
    let editor = open(&dir, &access);
    draw(&editor).unwrap();
    assert_eq!(refused(&access), [(effect, Reason::Includes)]);
    draw(&editor).unwrap();
    assert_eq!((editor.mme.loaded(), refused(&access)), (0, vec![]));
    let editor = open(&dir, &Access::default());
    draw(&editor).unwrap();
    assert_eq!(editor.mme.loaded(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

/// `effect_for_model` looks beside the object, which may be outside.
#[test]
fn the_effect_beside_an_agents_object_has_the_access_of_the_object() {
    let (dir, effect) = scene("beside", |fx| fx);
    let model = dir.join("out/other.pmx");
    let data = std::fs::read(dir.join("in/morph4.pmx")).unwrap();
    std::fs::write(&model, &data).unwrap();
    std::fs::copy(&effect, model.with_extension("fx")).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    for access in [&access, &Access::default()] {
        let mut editor = open(&dir, &Access::default());
        let slot = editor.doc.pmm.models.len();
        let load = mds_doc::Command::LoadModel {
            path: model.to_string_lossy().into_owned(),
            data: data.clone(),
        };
        access.enter(|| editor.apply(load)).unwrap();
        let assigned = !editor.mme.assignments[slot].effect.is_empty();
        assert_eq!(assigned, *access == Access::default());
    }
    assert!(refused(&access).contains(&(model, Reason::Outside)));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_effect_outside_is_refused_once_and_not_each_frame() {
    if !ready() {
        return;
    }
    let (dir, effect) = scene("once", |fx| fx);
    let file = dir.join("out/row.fx");
    std::fs::copy(&effect, &file).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    let mut editor = open(&dir, &access);
    let path = file.to_string_lossy().into_owned();
    access.enter(|| editor.mme.assignments[0].assign(-1, path));
    let expected = [(file.clone(), Reason::Outside)];
    for expected in [&expected[..], &[], &[]] {
        draw(&editor).unwrap();
        assert_eq!(refused(&access), expected);
        assert_eq!(editor.mme.reload_changed(), 0);
    }
    assert_eq!((editor.mme.loaded(), refused(&access)), (0, vec![]));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_default_effect_keeps_the_access_of_who_set_it() {
    if !ready() {
        return;
    }
    let (dir, effect) = scene("default", |fx| fx);
    let file = dir.join("out/row.fx");
    std::fs::copy(&effect, &file).unwrap();
    let emm = dir.join("in/control.emm");
    let text = std::fs::read_to_string(&emm).unwrap();
    assert!(text.contains("Default = none"), "{text}");
    let default = format!("Default = {}", file.display());
    std::fs::write(&emm, text.replace("Default = none", &default)).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    let mut editor = open(&dir, &access);
    draw(&editor).unwrap();
    assert_eq!((editor.mme.loaded(), refused(&access)), (1, vec![]));
    let expected = [(file.clone(), Reason::Outside)];
    // The person loads a model without an effect beside it, which gets the default.
    let load = |editor: &mut Editor| {
        editor.load_model(&dir.join("in/morph4.pmx")).unwrap();
        editor.mme.assignments[2].effect.clone()
    };
    // Also after Cancel or a restore put the default back.
    for back in ["", "cancel", "restore"] {
        if back == "restore" {
            let before = editor.snapshot();
            select(&[Row::Default]);
            answer(Some(file.clone()));
            run(&mut editor, "menu:mme-dialog-40007");
            editor.restore(before).unwrap();
        }
        if back == "cancel" {
            run(&mut editor, "dlg:IDD_MME_MAPPING");
            select(&[Row::Default]);
            answer(Some(effect.clone()));
            run(&mut editor, "menu:mme-dialog-40007");
            run(&mut editor, "ctl:mme-dialog-2");
        }
        assert_eq!(load(&mut editor), "");
        draw(&editor).unwrap();
        assert_eq!(
            (editor.mme.loaded(), refused(&access)),
            (1, expected.to_vec())
        );
        let slot = editor.doc.pmm.models[2].slot;
        let gone = mds_doc::Command::DeleteModel(slot);
        editor.apply(gone).unwrap();
    }
    // The person sets the same default.
    select(&[Row::Default]);
    answer(Some(file.clone()));
    run(&mut editor, "menu:mme-dialog-40007");
    assert_eq!(load(&mut editor), file.to_string_lossy());
    draw(&editor).unwrap();
    assert_eq!((editor.mme.loaded(), refused(&access)), (2, vec![]));
    std::fs::remove_dir_all(dir).unwrap();
}

/// The runtime reads the textures of the models and the accessories, and the meshes of these,
/// by itself.
#[test]
fn the_objects_of_an_effect_scene_reach_nothing_outside() {
    if !ready() {
        return;
    }
    let (dir, _) = scene("objects", |fx| fx);
    let (inside, out) = (dir.join("in"), dir.join("out"));
    let copy = |from: &str, to: &str| std::fs::copy(fixtures().join(from), out.join(to)).unwrap();
    copy("golden2/background.png", "model.png");
    copy("golden2/background.png", "mesh.png");
    copy("accessory/cube.x", "cube.x");
    let mut pmx =
        mds_formats::pmx::Pmx::read(&std::fs::read(inside.join("morph4.pmx")).unwrap()).unwrap();
    let texture = "..\\out\\model.png";
    pmx.textures = vec![mds_formats::text::PmxText {
        raw: texture.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        text: texture.into(),
    }];
    for material in &mut pmx.materials {
        (material.texture, material.sphere_mode) = (0, 0);
        (material.shared_toon, material.toon) = (1, 0);
    }
    std::fs::write(inside.join("morph4.pmx"), pmx.write().unwrap()).unwrap();
    let accessory = |file: &str| fixtures().join("accessory").join(file);
    let vac = std::fs::read_to_string(accessory("placed.vac")).unwrap();
    std::fs::write(
        inside.join("cube.vac"),
        vac.replace("cube.x", "..\\out\\cube.x"),
    )
    .unwrap();
    let mesh = std::fs::read_to_string(accessory("cube.x")).unwrap();
    std::fs::write(
        inside.join("mesh.x"),
        mesh.replace("cube.bmp", "../out/mesh.png"),
    )
    .unwrap();
    let access = Access::within([&inside]).unwrap();
    for access in [&access, &Access::default()] {
        let mut editor = open(&dir, access);
        let read = |name: &str| std::fs::read(inside.join(name)).unwrap();
        access.enter(|| {
            let vac = mds_doc::Command::LoadVac {
                path: "\\cube.vac".into(),
                vac: read("cube.vac"),
                mesh_path: "\\cube.x".into(),
                mesh: std::fs::read(out.join("cube.x")).unwrap(),
            };
            editor.apply(vac).unwrap();
            let x = mds_doc::Command::LoadAccessory {
                path: "\\mesh.x".into(),
                data: read("mesh.x"),
            };
            editor.apply(x).unwrap();
        });
        access.take_refused();
        // The first frame starts the runtime, for the person.
        draw(&editor).unwrap();
        let mut names: Vec<_> = refused(access)
            .into_iter()
            .map(|(path, reason)| {
                assert_eq!(reason, Reason::Outside, "{path:?}");
                path.file_name().unwrap().to_string_lossy().into_owned()
            })
            .collect();
        names.dedup();
        let log = &editor.mme.log;
        let all = ["cube.x", "mesh.png", "model.png"];
        match *access == Access::default() {
            true => assert!(names.is_empty()),
            false => assert_eq!(names, all, "{log:?}"),
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// The frame without effects and the frame with them. A renderer keeps the textures of a mesh it
/// has drawn, so each frame has a new one.
fn drawn(editor: &Editor) -> [Vec<u8>; 2] {
    let gpu = mds_render::Gpu::new().unwrap().unwrap();
    let plain = editor.with_stage([64, 36], &[[0.0; 2]], |frame, stage| {
        mds_render::render_frame_with(&gpu, frame, stage)
    });
    [plain.unwrap().unwrap(), draw(editor).unwrap()]
}

/// A mesh of the person whose texture is outside, deleted and loaded again by an agent. The
/// effects of the objects are the same before and after.
#[test]
fn a_restored_accessory_has_its_textures_back() {
    if !ready() {
        return;
    }
    let (dir, _) = scene("restore-accessory", |fx| fx);
    let accessory = fixtures().join("accessory");
    let image = fixtures().join("golden2/background.png");
    std::fs::copy(image, dir.join("out/mesh.png")).unwrap();
    let mesh = std::fs::read_to_string(accessory.join("cube.x")).unwrap();
    let mesh = mesh.replace("cube.bmp", "../out/mesh.png");
    std::fs::write(dir.join("in/mesh.x"), &mesh).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    let mut editor = open(&dir, &Access::default());
    let load = || mds_doc::Command::LoadAccessory {
        path: "\\mesh.x".into(),
        data: mesh.clone().into_bytes(),
    };
    let last = editor.mme.assignments.len();
    let no_effect = |editor: &mut Editor| {
        access.enter(|| editor.mme.assignments[last].assign(-1, String::new()));
    };
    editor.apply(load()).unwrap();
    no_effect(&mut editor);
    let (before, there) = (editor.snapshot(), drawn(&editor));
    let slot = editor.doc.pmm.accessories[0].slot;
    editor
        .apply(mds_doc::Command::DeleteAccessory(slot))
        .unwrap();
    access.enter(|| editor.apply(load())).unwrap();
    no_effect(&mut editor);
    let agents = drawn(&editor);
    assert!(agents[0] != there[0] && agents[1] != there[1]);
    editor.restore(before).unwrap();
    let back = drawn(&editor);
    assert!(back[0] == there[0], "without effects");
    assert!(back[1] == there[1], "with effects");
    std::fs::remove_dir_all(dir).unwrap();
}

/// The file of a model stays the same one when only its path is set, there and back.
#[test]
fn a_restored_model_has_its_textures_back() {
    if !ready() {
        return;
    }
    let (dir, _) = scene("restore-model", |fx| fx);
    for (name, color) in [
        ("out/own.png", [250, 200, 40]),
        ("out/toon.png", [90, 20, 20]),
    ] {
        let file = std::fs::File::create(dir.join(name)).unwrap();
        let mut image = png::Encoder::new(file, 4, 4);
        image.set_color(png::ColorType::Rgb);
        let mut image = image.write_header().unwrap();
        image.write_image_data(&color.repeat(16)).unwrap();
    }
    let bytes = std::fs::read(fixtures().join("script3/inputs/lips.pmd")).unwrap();
    let mut pmd = mds_formats::pmd::Pmd::read(&bytes).unwrap();
    for material in &mut pmd.materials {
        let name = b"..\\out\\own.png";
        material.toon = 0;
        material.texture.raw.fill(0);
        material.texture.raw[..name.len()].copy_from_slice(name);
    }
    let data = mds_formats::pmd::Pmd::write(&pmd).unwrap();
    std::fs::write(dir.join("in/own.pmd"), &data).unwrap();
    let access = Access::within([dir.join("in")]).unwrap();
    let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
    // The person's model, or an agent's in which the person named a toon.
    for person in [true, false] {
        for around in [true, false] {
            let mut editor = open(&dir, &Access::default());
            let load = mds_doc::Command::LoadModel {
                path: path("in/own.pmd"),
                data: data.clone(),
            };
            let owner = if person {
                Access::default()
            } else {
                access.clone()
            };
            owner.enter(|| editor.apply(load)).unwrap();
            let slot = editor.doc.pmm.models.last().unwrap().slot;
            let put = |place: &str| mds_doc::Command::SetModelPath {
                slot,
                path: path(place),
            };
            if !person {
                editor.apply(mds_doc::Command::SelectModel(slot)).unwrap();
                let names = vec!["..\\out\\toon.png".into(); 10];
                editor
                    .apply(mds_doc::Command::SetToonFileNames(names))
                    .unwrap();
                // The window takes the new names with a new mesh.
                editor.apply(put("in/elsewhere.pmd")).unwrap();
                editor.apply(put("in/own.pmd")).unwrap();
            }
            let (before, there) = (editor.snapshot(), drawn(&editor));
            let places: &[&str] = match around {
                true => &["in/elsewhere.pmd", "in/own.pmd"],
                false => &["in/own.pmd"],
            };
            for place in places {
                access.enter(|| editor.apply(put(place))).unwrap();
            }
            editor.reload_textures();
            editor.mme.unload();
            let agents = drawn(&editor);
            let case = format!("person {person}, around {around}");
            assert!(agents[0] != there[0], "{case}, agent, without effects");
            assert!(agents[1] != there[1], "{case}, agent, with effects");
            editor.restore(before).unwrap();
            let back = drawn(&editor);
            assert!(back[0] == there[0], "{case}, without effects");
            assert!(back[1] == there[1], "{case}, with effects");
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
