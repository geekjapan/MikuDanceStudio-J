//! The `mme` and `mme-dialog` areas through the action table, without a window, on the staged
//! `control` scene of mmegold (two models, `control.fx` on the first) and on the `accessory`
//! script of `tests/fixtures/rust/script` for the auto-saved EMM.

use super::{fixtures, stage, vkd3d_lib};
use mds_app::editor::Editor;
use mds_app::mme::{emm_path, View};
use mds_app::ui::mme::{answer, dialog, dirty, open_windows, select, select_tab, Row};
use mds_app::ui::Ctx;
use mds_doc::script::Runner;
use std::path::{Path, PathBuf};

pub fn ctx<'a>(editor: &'a mut Editor, status: &'a mut String) -> Ctx<'a> {
    Ctx {
        editor,
        now_ms: 0,
        egui: None,
        viewport: None,
        status,
    }
}

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mds-app-mme-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The `control` scene of mmegold, staged and opened as `mds-app <pmm>` opens it.
pub fn control(name: &str) -> (Editor, PathBuf) {
    let dir = scratch(name);
    stage("control", &dir, Path::new(""));
    (Editor::open(&dir.join("control.pmm")).unwrap(), dir)
}

pub fn run(editor: &mut Editor, id: &str) {
    let mut status = String::new();
    let mut c = ctx(editor, &mut status);
    c.run(id);
    assert!(status.is_empty(), "{id}: {status}");
}

#[test]
fn the_emm_beside_the_pmm_assigns_the_effects() {
    let (editor, dir) = control("autoload");
    let mme = &editor.mme;
    // `MmeAutoLoadEmmForPmm` (emm_manager.cpp:1777): the `Pmd0` row; `morph4.pmx` has none.
    assert_eq!(mme.assignments.len(), 2);
    assert_eq!(
        Path::new(&mme.assignments[0].effect),
        dir.join("mmegold/control.fx")
    );
    assert_eq!(mme.assignments[1].effect, "");
    assert_eq!(mme.default, "");
    assert!(mme.active());
    // A scene without an EMM and without effect files beside its objects has none.
    assert!(!Editor::empty().mme.active());
}

#[test]
fn the_menu_switches_flip() {
    let (mut editor, _) = control("switches");
    let s = editor.mme.switches;
    // effectEnabled(1) (mme_context.cpp:124), g_autoReload = 1 (mme_globals.cpp:59),
    // g_emmAutoSave = 1 (callbacks.cpp:445).
    assert!(s.enabled && s.auto_reload && s.auto_save);
    // 40006 and its Ctrl+Shift+E hook (mme_ui.cpp:236, :367) flip the one flag.
    run(&mut editor, "menu:mme-40006");
    assert!(!editor.mme.switches.enabled && !editor.mme.active());
    run(&mut editor, "key:Ctrl+Shift+E");
    assert!(editor.mme.switches.enabled && editor.mme.active());
    // 40001 (mme_ui.cpp:331) and 40022 (:383).
    run(&mut editor, "menu:mme-40001");
    run(&mut editor, "menu:mme-40022");
    let s = editor.mme.switches;
    assert!(!s.auto_reload && !s.auto_save && s.enabled);
    // The effects stay assigned with the effects off.
    assert!(!editor.mme.assignments[0].effect.is_empty());
}

#[test]
fn the_log_and_about_windows_open() {
    let (mut editor, _) = control("windows");
    assert_eq!(open_windows(), [false; 3]);
    run(&mut editor, "menu:mme-40002");
    run(&mut editor, "menu:mme-40003");
    run(&mut editor, "menu:mme-40005");
    assert_eq!(open_windows(), [true; 3]);
    assert_eq!(
        mds_app::ui::mme::ABOUT,
        "MikuMikuEffect ver0.37 in MikuMikuDance\n(by 舞力介入Ｐ)"
    );
}

/// `EmmFile::Save` with the C++ checkout's folder in place of `dir`, `\` as `/`.
fn normalized(bytes: &[u8], prefix: &str) -> String {
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace('\\', "/")
        .replace(prefix, "<dir>/")
}

#[test]
fn saving_writes_the_emm_the_cpp_writes() {
    // `accessory.txt` through the script runner, then saved through the editor: the PMM bytes
    // and, with Auto Save on, the `.emm` beside it (`MmeAutoSaveEmmForPmm`, emm_manager.cpp:1751)
    // equal `expected/accessory/`. The C++ wrote the paths it resolved in its build folder.
    let script = fixtures().join("script");
    let dir = scratch("autosave");
    for (from, name) in [
        (fixtures(), "chain8.pmx"),
        (script.join("inputs"), "tri.x"),
        (script.join("inputs"), "tone.wav"),
    ] {
        std::fs::copy(from.join(name), dir.join(name)).unwrap();
    }
    let mut runner = Runner::new();
    let text = std::fs::read_to_string(script.join("accessory.txt")).unwrap();
    let read = &mut |p: &str| std::fs::read(dir.join(p.trim_start_matches(".\\"))).ok();
    for line in text.lines() {
        runner.run_line(line, read).unwrap();
    }
    let mut editor = Editor::new(runner.doc, Some(dir.join("x.pmm"))).unwrap();
    let pmm = dir.join("accessory.pmm");
    editor.save_as(&pmm).unwrap();
    let expected = script.join("expected/accessory");
    assert_eq!(
        std::fs::read(&pmm).unwrap(),
        std::fs::read(expected.join("accessory.pmm")).unwrap()
    );
    let cpp = std::fs::read(expected.join("accessory.emm")).unwrap();
    let rust = std::fs::read(emm_path(&pmm)).unwrap();
    let ours = format!("{}/", dir.to_string_lossy());
    assert_eq!(
        normalized(&rust, &ours),
        normalized(&cpp, "C:/mds/w2-script/repo/out/ci/build/Release/")
    );
    // Auto Save off: no EMM.
    run(&mut editor, "menu:mme-40022");
    let other = dir.join("other.pmm");
    editor.save_as(&other).unwrap();
    assert!(other.is_file() && !emm_path(&other).exists());
}

#[test]
fn the_mapping_dialog_edits_the_assignment() {
    let (mut editor, dir) = control("dialog");
    let fx = dir.join("mmegold/anime.fx");
    let fx_text = fx.to_string_lossy().into_owned();
    run(&mut editor, "menu:mme-40005");
    assert!(!dirty());

    // Set Effect (1007, `DlgWriteEffectForSelection`, mme_dlg.cpp:1228) on morph4.pmx.
    select(&[Row::Object(1)]);
    answer(Some(fx.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    assert_eq!(editor.mme.assignments[1].effect, fx_text);
    assert!(dirty());
    // Apply (1005, mme_dlg.cpp:1995) greys out until the next edit.
    run(&mut editor, "ctl:mme-dialog-1005");
    assert!(!dirty());
    // Hide/Show (1011, `DlgToggleHideShowFlow`): one shown row hides them all, then shows.
    select(&[Row::Object(0), Row::Object(1)]);
    run(&mut editor, "menu:mme-dialog-40013");
    assert!(editor.mme.assignments.iter().all(|a| !a.shown));
    run(&mut editor, "ctl:mme-dialog-1011");
    assert!(editor.mme.assignments.iter().all(|a| a.shown));
    // Remove (1008 and 40012): unassigned.
    select(&[Row::Object(1)]);
    run(&mut editor, "ctl:mme-dialog-1008");
    assert_eq!(editor.mme.assignments[1].effect, "");

    // Subset-Extract (40006) expands chain8.pmx into one row per material; a subset row takes
    // its own effect.
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40006");
    let materials = match &editor.doc.models[0] {
        mds_doc::ModelFile::Pmx(p) => p.materials.len() as i32,
        _ => unreachable!(),
    };
    let mut status = String::new();
    let rows = dialog::rows(&ctx(&mut editor, &mut status));
    assert_eq!(rows.len(), 3 + materials as usize);
    assert_eq!(rows[2], Row::Subset(0, 0));
    select(&[Row::Subset(0, 0)]);
    answer(Some(fx.clone()));
    run(&mut editor, "menu:mme-dialog-40007");
    assert_eq!(editor.mme.assignments[0].subsets[&0], fx_text);

    // Save (40010) and Open (40009) the mapping: the EMM round trips the assignment.
    let saved = dir.join("saved.emm");
    answer(Some(saved.clone()));
    run(&mut editor, "menu:mme-dialog-40010");
    let before = editor.mme.assignments.clone();
    // Reset with default (40008, mme_dlg.cpp:1378): the effects of the object and of its
    // materials go.
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40008");
    assert_eq!(editor.mme.assignments[0].effect, "");
    assert!(editor.mme.assignments[0].subsets.is_empty());
    answer(Some(saved.clone()));
    run(&mut editor, "menu:mme-dialog-40009");
    assert_eq!(editor.mme.assignments, before);

    // Save by Model (40017) needs exactly one whole object; Open by Model (40016) puts its rows
    // on every selected one.
    let emd = dir.join("chain8.emd");
    select(&[Row::Object(0), Row::Object(1)]);
    answer(Some(emd.clone()));
    run(&mut editor, "menu:mme-dialog-40017");
    assert!(!emd.exists());
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40017");
    assert!(emd.is_file());
    select(&[Row::Object(1)]);
    answer(Some(emd.clone()));
    run(&mut editor, "menu:mme-dialog-40016");
    assert_eq!(
        editor.mme.assignments[1].effect,
        editor.mme.assignments[0].effect
    );

    // The (default) row sets the EMM default; Cancel (2) restores the default of the last Apply
    // and closes (mme_dlg.cpp:1976).
    select(&[Row::Default]);
    answer(Some(fx.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    assert_eq!(editor.mme.default, fx_text);
    run(&mut editor, "ctl:mme-dialog-2");
    assert_eq!(editor.mme.default, "");
    assert!(!open_windows()[2]);
    // OK (1) and Close (40011) close as they are.
    run(&mut editor, "menu:mme-40005");
    run(&mut editor, "ctl:mme-dialog-1");
    assert!(!open_windows()[2]);

    // A dropped file (`WM_DROPFILES`): one .fx goes to the selection, one .emm loads, two are
    // refused.
    let mut status = String::new();
    let mut c = ctx(&mut editor, &mut status);
    select(&[Row::Object(1)]);
    dialog::drop_files(&mut c, std::slice::from_ref(&fx)).unwrap();
    assert_eq!(c.editor.mme.assignments[1].effect, fx_text);
    dialog::drop_files(&mut c, &[dir.join("control.emm")]).unwrap();
    assert_eq!(c.editor.mme.assignments[1].effect, fx_text);
    assert!(c.editor.mme.assignments[0].effect.ends_with("control.fx"));
    assert!(dialog::drop_files(&mut c, &[fx.clone(), fx]).is_err());
}

#[test]
fn a_runtime_that_cannot_start_leaves_the_scene_without_effects() {
    let (editor, dir) = control("nostart");
    let camera = *editor.camera_frame();
    let mut mme = editor.mme;
    mme.vkd3d = Some(dir.join("no-such-vkd3d.dylib"));
    assert!(mme.active());
    let view = View {
        camera: &camera,
        view_offset: [0.0; 2],
        shadow_map: Default::default(),
        shadow_map_display: false,
        light: [0.6, 0.6, 0.6, -0.5, -1.0, 0.5],
        frame: 0,
        elapsed: 0.0,
        size: [64, 36],
    };
    assert!(mme.render(&editor.doc, &editor.physics, &view).is_err());
    assert!(!mme.active(), "one failed start, not one per frame");
    // Reload All tries again.
    mme.unload();
    assert!(mme.active());
}

#[test]
fn reload_all_loads_the_effects_again() {
    if mds_render::Gpu::new().expect("device").is_none() {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    }
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let (mut editor, _) = control("reload");
    editor.mme.vkd3d = Some(lib);
    let draw = |e: &Editor| {
        let view: View = e.view(0, [64, 36], 0.0).unwrap();
        e.mme.render(&e.doc, &e.physics, &view).unwrap()
    };
    let px = draw(&editor);
    assert_eq!(px.len(), 64 * 36 * 4);
    assert_eq!(editor.mme.loaded(), 1);
    // 40004 (`MmeUiReloadAllEffects`, mme_ui.cpp:614): unloaded, compiled again at the next frame.
    run(&mut editor, "menu:mme-40004");
    assert_eq!(editor.mme.loaded(), 0);
    assert_eq!(draw(&editor), px);
    assert_eq!(editor.mme.loaded(), 1);
}

#[test]
fn disassemble_lists_the_selected_rows_effect() {
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let (mut editor, _) = control("disassemble");
    editor.mme.vkd3d = Some(lib);
    run(&mut editor, "menu:mme-40005");
    // `DlgSelectedEffectPath` (mme_dlg.cpp:652): the (default) row and an object without an
    // effect have none, and the window opens empty (`DlgDisassembleFlow`, :1459).
    for row in [Row::Default, Row::Object(1)] {
        select(&[row]);
        run(&mut editor, "menu:mme-dialog-40014");
        assert_eq!(dialog::disassembly().as_deref(), Some(""));
    }
    // chain8.pmx with control.fx: every pass in shader assembly, CRLF line ends (:1406).
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40014");
    let text = dialog::disassembly().unwrap();
    assert!(text.starts_with("technique "), "{text}");
    assert!(text.contains("\r\n  pass ") && text.contains(" = compile vs_"));
    assert!(text
        .lines()
        .any(|l| l.trim() == "ps_3_0" || l.trim() == "ps_2_0"));
    assert_eq!(text.matches('\n').count(), text.matches("\r\n").count());
    assert!(
        text.ends_with("\r\n") && !text.contains("// error"),
        "{text}"
    );
}

#[test]
fn disassemble_failure_opens_empty_text_and_logs_the_error() {
    let lib = vkd3d_lib();
    mds_shader::vkd3d::Vkd3d::open(&lib).expect("real shader compiler");
    let (mut editor, _) = control("disassemble-failure");
    editor.mme.vkd3d = Some(lib);
    let path = PathBuf::from(&editor.mme.assignments[0].effect);
    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(0)]);
    for (source, expected_error) in [
        ("float4 main() : COLOR { return nope; } technique T { pass P { PixelShader = compile ps_3_0 main(); } }", "E5005"),
        ("technique T { pass P {", ""),
    ] {
        std::fs::write(&path, source).unwrap();
        editor.mme.log.borrow_mut().clear();
        run(&mut editor, "menu:mme-dialog-40014");
        assert_eq!(dialog::disassembly().as_deref(), Some(""));
        let log = editor.mme.log.borrow();
        assert_eq!(log.len(), 1, "{log:?}");
        assert!(!log[0].is_empty() && log[0].contains(expected_error), "{log:?}");
    }
}

/// The offscreen tab (1002, `mme_dlg.cpp:1746`) on the mmegold `offscreen` scene: `chain8.pmx`
/// with `offscreen.fx`, whose `MirrorRT` rows are `self=hide; *=none;`. The tab's edits are the
/// target's overrides (`DlgUpsertOffscreenRow` :357, `DlgApplyShown` :741,
/// `DlgRemoveOffscreenRows` :363), its texts those of `DlgOffscreenRowText` (:383) and
/// `DlgOffscreenDefaultRowText` (:393), and the turn draws as they say.
#[test]
fn the_offscreen_tab_edits_the_targets_overrides() {
    if mds_render::Gpu::new().expect("device").is_none() {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    }
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let dir = scratch("offscreen-tab");
    stage("offscreen", &dir, Path::new(""));
    let mut editor = Editor::open(&dir.join("offscreen.pmm")).unwrap();
    editor.mme.vkd3d = Some(lib);
    let draw = |e: &Editor| {
        let view: View = e.view(0, [64, 36], 0.0).unwrap();
        e.mme.render(&e.doc, &e.physics, &view).unwrap();
    };
    run(&mut editor, "menu:mme-40005");
    draw(&editor);
    assert_eq!(editor.mme.loaded(), 1);
    let targets = editor.mme.offscreen_targets();
    assert_eq!(targets.len(), 1);
    let t = &targets[0];
    assert_eq!(
        (t.name.as_str(), t.description.as_str(), t.owner),
        ("MirrorRT", "Mirror", 0)
    );
    let key = (t.file.clone(), t.name.clone());
    let mut status = String::new();
    let text = |editor: &mut Editor, row: Row| {
        let mut status = String::new();
        dialog::row_text(&ctx(editor, &mut status), row)
    };
    let main_effect = text(&mut editor, Row::Object(0)).1;
    assert!(main_effect.ends_with("offscreen.fx"), "{main_effect}");

    select_tab(Some(key.clone()));
    assert!(dialog::current_tab(&ctx(&mut editor, &mut status)).is_some());
    assert_eq!(
        text(&mut editor, Row::Default),
        ("(default)".into(), "self=hide; *=none; ".into())
    );
    // The owner is `self`: hidden.
    assert_eq!(
        text(&mut editor, Row::Object(0)),
        ("chain8.pmx (hide)".into(), "(hide)".into())
    );
    // The (default) row is not collected on a target tab: no effect to disassemble, none set.
    select(&[Row::Default]);
    run(&mut editor, "menu:mme-dialog-40014");
    assert_eq!(dialog::disassembly().as_deref(), Some(""));
    run(&mut editor, "menu:mme-dialog-40007");
    assert!(editor.mme.offscreen.is_empty());
    // Shown: the `hide` row is no effect, the host's draw.
    select(&[Row::Object(0)]);
    run(&mut editor, "ctl:mme-dialog-1011");
    assert_eq!(
        text(&mut editor, Row::Object(0)),
        ("chain8.pmx".into(), "(none)".into())
    );
    // An effect for the target: the turn loads it.
    let fx = dir.join("mmegold/control.fx");
    answer(Some(fx.clone()));
    run(&mut editor, "menu:mme-dialog-40007");
    let fx_text = fx.to_string_lossy().into_owned();
    assert_eq!(text(&mut editor, Row::Object(0)).1, fx_text);
    assert_eq!(
        dialog::selected_effect(&ctx(&mut editor, &mut status)),
        fx_text
    );
    select_tab(None);
    assert_eq!(
        text(&mut editor, Row::Object(0)).1,
        main_effect,
        "Main is unchanged"
    );
    draw(&editor);
    assert_eq!(
        editor.mme.loaded(),
        2,
        "the turn draws chain8.pmx with control.fx"
    );
    select_tab(Some(key.clone()));
    // Remove writes `none`; Reset drops every override of the object.
    run(&mut editor, "menu:mme-dialog-40012");
    assert_eq!(text(&mut editor, Row::Object(0)).1, "(none)");
    run(&mut editor, "menu:mme-dialog-40008");
    assert_eq!(text(&mut editor, Row::Object(0)).1, "(hide)");
    assert!(editor.mme.offscreen[&key].is_empty());
    // Reload All loads the effects, and their targets, anew.
    run(&mut editor, "ctl:mme-dialog-1011");
    run(&mut editor, "menu:mme-40004");
    assert!(editor.mme.offscreen.is_empty());
    select_tab(None);
}

#[test]
fn reset_clears_main_effect_assigned_at_registration() {
    let (mut editor, dir) = control("mixed-case-reset");
    let materials = dir.join("Materials");
    std::fs::create_dir_all(&materials).unwrap();
    let model = materials.join("material_2.0.pmx");
    std::fs::copy(fixtures().join("chain8.pmx"), &model).unwrap();
    let effect = materials.join("Material_2.0.fx");
    std::fs::write(&effect, b"effect").unwrap();
    editor.doc.pmm.models[0].path.text = model.to_string_lossy().into_owned();
    editor.mme = mds_app::mme::Mme::autoload(&editor.doc, Some(&dir.join("new-scene.pmm")));
    assert!(editor.mme.default.is_empty());
    let loaded = editor.mme.assignments[0].effect.clone();
    assert_eq!(Path::new(&loaded), model.with_extension("fx"));
    assert_eq!(
        std::fs::read(mds_app::mme::effect_file(&dir, &loaded)).unwrap(),
        b"effect"
    );

    run(&mut editor, "menu:mme-40005");
    select(&[Row::Default]);
    let default = PathBuf::from("MMEGOLD\\CONTROL.FX");
    answer(Some(default.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40008");
    assert!(editor.mme.assignments[0].effect.is_empty());
    assert_eq!(Path::new(&editor.mme.default), default);

    run(&mut editor, "menu:mme-40004");
    assert!(!editor.mme.active());
    let plain = materials.join("plain.pmx");
    std::fs::copy(&model, &plain).unwrap();
    editor.load_model(&plain).unwrap();
    assert_eq!(Path::new(&editor.mme.assignments[2].effect), default);
    editor.load_model(&model).unwrap();
    assert_eq!(editor.mme.assignments[3].effect, loaded);
    assert!(editor.mme.assignments[0].effect.is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

/// tests/mme_initialization_test.cpp の IEIEIEIBB。コンパイラの場所を途中で
/// 直して初期化を成功させ、同じデバイスの次フレームで再試行しないことを確かめる。
#[test]
fn disabled_effects_retry_pending_initialization_until_the_device_is_ready() {
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter on this host (not a pass)");
        return;
    };
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
        return;
    }
    let (mut editor, dir) = control("retry");
    let mut viewport = mds_app::viewport::Viewport::new(gpu.device(), gpu.queue()).unwrap();
    let missing = dir.join("no-such-compiler.dll");
    editor.mme.vkd3d = Some(missing.clone());
    let size = [64, 36];
    let failures = |e: &Editor| {
        e.mme
            .log
            .borrow()
            .iter()
            .filter(|s| s.contains("no-such-compiler"))
            .count()
    };
    assert!(viewport.draw(&editor, size, 1).is_err());
    assert_eq!(failures(&editor), 1);
    for expected in 2..=3 {
        assert!(!editor.mme.active());
        viewport.draw(&editor, size, 1).unwrap();
        assert_eq!(failures(&editor), expected);
    }
    editor.mme.vkd3d = Some(lib);
    viewport.draw(&editor, size, 1).unwrap();
    assert!(!editor.mme.active());
    editor.mme.vkd3d = Some(missing);
    viewport.draw(&editor, size, 1).unwrap();
    assert_eq!(failures(&editor), 3);
    editor.mme.unload();
    assert!(editor.mme.active());
    assert!(viewport.draw(&editor, size, 1).is_err());
    assert_eq!(failures(&editor), 4);
}

/// tests/mme_host_object_cache_test.cpp の削除、再登録、残った個体の順番。
#[test]
fn reused_slot_does_not_inherit_the_removed_models_effect_or_turn_overrides() {
    let (mut editor, dir) = control("object-cache");
    let deleted = editor.doc.pmm.models[0].slot;
    let retained = editor.doc.pmm.models[1].slot;
    let target = (dir.join("turn.fx"), "MaterialMap".to_string());
    assert!(!editor.mme.assignments[0].effect.is_empty());
    editor.mme.assignments[1].effect = "retained.fx".into();
    let rows = editor.mme.offscreen.entry(target.clone()).or_default();
    for (object, effect) in ["deleted.fx", "live.fx"].into_iter().enumerate() {
        rows.entry(object)
            .or_default()
            .effects
            .insert(-1, effect.into());
    }
    editor
        .apply(mds_doc::Command::DeleteModel(deleted))
        .unwrap();
    for _ in 0..2 {
        assert_eq!(editor.doc.pmm.models[0].slot, retained);
        assert_eq!(editor.mme.assignments.len(), 1);
        assert_eq!(editor.mme.assignments[0].effect, "retained.fx");
        let kept = &editor.mme.offscreen[&target];
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[&0].effects[&-1], "live.fx");
        editor.mme.objects_changed(&editor.doc);
    }
    editor.load_model(Path::new("chain8.pmx")).unwrap();
    assert_eq!(editor.doc.pmm.models[0].slot, deleted);
    assert_eq!(editor.doc.pmm.models[1].slot, retained);
    assert_eq!(editor.mme.assignments.len(), 2);
    assert!(editor.mme.assignments[0].effect.is_empty());
    assert_eq!(editor.mme.assignments[1].effect, "retained.fx");
    assert!(!editor.mme.offscreen[&target].contains_key(&0));
    assert_eq!(editor.mme.offscreen[&target][&1].effects[&-1], "live.fx");
    for index in [retained, deleted] {
        editor.apply(mds_doc::Command::DeleteModel(index)).unwrap();
    }
    assert!(editor.mme.assignments.is_empty());
    assert!(editor.mme.offscreen[&target].is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_failed_effect_does_not_reopen_an_acknowledged_shader_warning_each_frame() {
    use egui::{Event, Key, LayerId, Modifiers, RawInput};
    let Some(gpu) = mds_render::Gpu::new().expect("device") else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let lib = vkd3d_lib();
    if let Err(e) = mds_shader::vkd3d::Vkd3d::open(&lib) {
        eprintln!("SKIP: {e}");
        return;
    }
    let (mut editor, dir) = control("shader-retry");
    editor.mme.vkd3d = Some(lib);
    let file = dir.join("mmegold/control.fx");
    let mut invalid = std::fs::read(&file).unwrap();
    for (before, after) in [
        ("ps_3_0 PS()", "ps_2_0 PS()"),
        ("pass P0 {", "pass P0 <int Script=1;> {"),
    ] {
        let pos = invalid
            .windows(before.len())
            .position(|w| w == before.as_bytes())
            .unwrap();
        invalid.splice(pos..pos + before.len(), after.bytes());
    }
    std::fs::write(&file, invalid).unwrap();
    let size = [160, 90];
    let target = super::window::target(&gpu, size);
    let gui = egui::Context::default();
    // 同一内容のまま描画するときの警告は一度だけ。明示的な再読み込みと自動更新も試す。
    for attempt in 0..3 {
        if attempt == 1 {
            editor.mme.unload();
        }
        if attempt == 2 {
            let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
            std::fs::OpenOptions::new()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(time)
                .unwrap();
            assert_eq!(editor.mme.reload_changed(), 1);
        }
        for frame in 0..5 {
            let view = editor.view(frame, size, 0.).unwrap();
            editor
                .mme
                .render_into(
                    gpu.device(),
                    gpu.queue(),
                    &editor.doc,
                    &editor.physics,
                    &view,
                    &target,
                )
                .unwrap();
            let mut input = RawInput::default();
            if frame == 1 {
                for pressed in [true, false] {
                    input.events.push(Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
            let mut status = String::new();
            let mut out = gui.run_ui(input, |ui| {
                let mut c = ctx(&mut editor, &mut status);
                c.egui = Some(gui.clone());
                mds_app::ui::mme::pass(ui, &mut c);
            });
            out.textures_delta.clear();
            let blocked = gui.memory(|m| !m.is_above_modal_layer(LayerId::background()));
            assert_eq!(blocked, frame <= 1, "frame {frame}");
        }
        assert_eq!(editor.mme.reload_changed(), 0);
        let attempts = editor
            .mme
            .log
            .borrow()
            .iter()
            .filter(|line| line.starts_with("Loading effect file:") && line.ends_with("control.fx"))
            .count();
        assert_eq!(attempts, attempt + 1);
    }
}

#[test]
fn mme_system_flags_follow_the_ini_reader_and_keep_unrelated_bytes() {
    use mds_app::ui::mme::load_settings;
    let dir = scratch("ini-parse");
    let ini = dir.join("MMEffect.ini");
    let mut editor = Editor::empty();
    load_settings(&dir, &mut editor);
    assert!(editor.mme.switches.auto_save);
    assert!(!editor.mme.switches.skip_validation);
    for (bytes, auto, skip) in [
        (&b""[..], false, false),
        (b"[System]\nSkipValidation=true", false, true),
        (
            b"[System]\nEMMAutoSave=TRUE\nSkipValidation=True",
            false,
            false,
        ),
        (
            b"[System]\nEMMAutoSave=true ; text\nEMMAutoSave=false\nSkipValidation = true # text",
            true,
            true,
        ),
        (
            b"[Other]\nEMMAutoSave=true\nSkipValidation=true",
            false,
            false,
        ),
        (b"[system]\nEMMAutoSave=true", false, false),
        (b"EMMAutoSave=false", true, false),
        (b"\xef\xbb\xbf[System]\nEMMAutoSave=false", true, false),
        (b"[System]\nSkipValidation=true\nbad key=true", true, false),
    ] {
        std::fs::write(&ini, bytes).unwrap();
        load_settings(&dir, &mut editor);
        let s = editor.mme.switches;
        assert_eq!((s.auto_save, s.skip_validation), (auto, skip), "{bytes:?}");
        assert_eq!(std::fs::read(&ini).unwrap(), bytes);
    }
    std::fs::write(
        &ini,
        b"[System]\r\nEMMAutoSave = true ; \x82\xa0\r\n[Other]\r\nEMMAutoSave=true",
    )
    .unwrap();
    load_settings(&dir, &mut editor);
    run(&mut editor, "menu:mme-40022");
    run(&mut editor, "menu:mme-dialog-40028");
    assert_eq!(std::fs::read(&ini).unwrap(),b"[System]\r\nSkipValidation=true\r\nEMMAutoSave = false ; \x82\xa0\r\n[Other]\r\nEMMAutoSave=true");
    assert!(!editor.mme.switches.auto_save);
    assert!(!editor.mme.switches.skip_validation);
    assert!(!editor.modified);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn auto_save_is_live_but_the_material_selector_reads_on_startup() {
    use mds_app::ui::mme::load_settings;
    let dir = scratch("ini-reopen");
    let (mut editor, project) = control("ini-pmm");
    let pmm = project.join("saved.pmm");
    let ini = dir.join("MMEffect.ini");
    load_settings(&dir, &mut editor);
    run(&mut editor, "menu:mme-40022");
    assert_eq!(
        std::fs::read(&ini).unwrap(),
        b"[System]\r\nEMMAutoSave=false\r\n"
    );
    editor.save_as(&pmm).unwrap();
    assert!(!emm_path(&pmm).exists());
    run(&mut editor, "dlg:IDD_MME_MAPPING");
    assert!(open_windows()[2]);
    run(&mut editor, "menu:mme-dialog-40028");
    assert!(!dirty());
    run(&mut editor, "ctl:mme-dialog-2");
    assert!(!editor.mme.switches.skip_validation);
    let mut restart = Editor::empty();
    load_settings(&dir, &mut restart);
    assert!(restart.mme.switches.skip_validation);
    assert!(!restart.mme.switches.auto_save);
    restart.adopt(Editor::open(&pmm).unwrap()).unwrap();
    assert!(restart.mme.switches.skip_validation);
    assert!(!restart.mme.switches.auto_save);
    run(&mut restart, "menu:mme-40022");
    assert!(restart.save().unwrap());
    assert!(emm_path(&pmm).is_file());
    assert!(!project.join("MMEffect.ini").exists());
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(project).unwrap();
}

#[test]
fn reactivating_mapping_keeps_the_draft_and_reopening_resets_selection() {
    let (mut editor, dir) = control("mapping-reopen");
    let fx = dir.join("mmegold/control.fx");
    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40006");
    select(&[Row::Default]);
    answer(Some(fx.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    assert!(dirty());
    run(&mut editor, "dlg:IDD_MME_MAPPING");
    assert!(dirty());
    assert!(dialog::rows(&ctx(&mut editor, &mut String::new())).contains(&Row::Subset(0, 0)));
    run(&mut editor, "ctl:mme-dialog-2");
    assert!(editor.mme.default.is_empty());
    run(&mut editor, "dlg:IDD_MME_MAPPING");
    assert!(!dirty());
    assert!(!dialog::rows(&ctx(&mut editor, &mut String::new())).contains(&Row::Subset(0, 0)));
    assert!(dialog::selected_effect(&ctx(&mut editor, &mut String::new())).is_empty());
    select(&[Row::Default]);
    answer(Some(fx.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    run(&mut editor, "ctl:mme-dialog-1005");
    run(&mut editor, "ctl:mme-dialog-1008");
    assert!(editor.mme.default.is_empty());
    assert!(dirty());
    run(&mut editor, "menu:mme-40005");
    run(&mut editor, "ctl:mme-dialog-2");
    assert_eq!(editor.mme.default, fx.to_string_lossy());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mapping_receives_the_drop_once_and_the_tool_menu_updates_the_ini() {
    use egui::{
        accesskit::{Action, ActionRequest, NodeId, TreeId},
        Event, RawInput,
    };
    use mds_app::ui::{file, help, mme};
    #[derive(Debug)]
    struct DropPath(PathBuf);
    impl egui::DroppedFile for DropPath {
        fn path(&self) -> &Path {
            &self.0
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            std::fs::read(&self.0).map_err(|e| e.to_string())
        }
    }
    let (mut editor, dir) = control("mapping-draw");
    mme::load_settings(&dir, &mut editor);
    run(&mut editor, "menu:mme-40005");
    let gui = egui::Context::default();
    gui.enable_accesskit();
    help::set_english(&gui, true);
    let draw = |editor: &mut Editor, input: RawInput| {
        let mut status = String::new();
        let mut out = gui.run_ui(input, |ui| {
            let mut c = ctx(editor, &mut status);
            c.egui = Some(gui.clone());
            file::pass(ui, &mut c);
            dialog::pass(ui, &mut c);
            dialog::show(ui, &mut c);
        });
        out.textures_delta.clear();
        assert!(status.is_empty(), "{status}");
        out.platform_output.accesskit_update.unwrap().nodes
    };
    let click = |target_node: NodeId| RawInput {
        events: vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })],
        ..Default::default()
    };
    draw(&mut editor, RawInput::default());
    let nodes = draw(&mut editor, RawInput::default());
    for label in ["Set Effect", "Remove Effect", "Hide/Show", "Apply"] {
        assert!(
            nodes
                .iter()
                .any(|(_, n)| n.label() == Some(label) && n.is_disabled()),
            "{label}"
        );
    }
    let (tool, _) = nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Tool(&T)"))
        .unwrap();
    draw(&mut editor, click(*tool));
    let nodes = draw(&mut editor, RawInput::default());
    let (id, _) = nodes
        .iter()
        .find(|(_, n)| {
            n.label()
                .is_some_and(|v| v.contains("Skip Device Validation"))
        })
        .unwrap();
    draw(&mut editor, click(*id));
    assert_eq!(
        std::fs::read(dir.join("MMEffect.ini")).unwrap(),
        b"[System]\r\nSkipValidation=true\r\n"
    );
    draw(&mut editor, RawInput::default());
    select(&[Row::Object(1)]);
    let path = dir.join("mmegold/control.fx");
    let input = RawInput {
        dropped_files: vec![std::sync::Arc::new(DropPath(path.clone()))],
        ..Default::default()
    };
    let before = editor.mme.assignments[0].effect.clone();
    draw(&mut editor, input);
    assert_eq!(editor.mme.assignments[0].effect, before);
    assert_eq!(editor.mme.assignments[1].effect, path.to_string_lossy());
    assert!(dirty());
    run(&mut editor, "menu:mme-dialog-40011");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mapping_only_unhides_a_row_when_setting_a_nonempty_effect() {
    let (mut editor, dir) = control("mapping-visibility");
    let fx = dir.join("mmegold/control.fx");
    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40006");
    select(&[Row::Object(0)]);
    run(&mut editor, "ctl:mme-dialog-1011");
    run(&mut editor, "ctl:mme-dialog-1008");
    assert!(!editor.mme.assignments[0].shown);
    answer(Some(fx.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    assert!(editor.mme.assignments[0].shown);
    select(&[Row::Subset(0, 0)]);
    run(&mut editor, "ctl:mme-dialog-1011");
    run(&mut editor, "menu:mme-dialog-40012");
    assert!(!editor.mme.assignments[0].subset_shown(0));
    answer(Some(fx));
    run(&mut editor, "menu:mme-dialog-40007");
    assert!(editor.mme.assignments[0].subset_shown(0));
    run(&mut editor, "ctl:mme-dialog-1");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn subset_extract_clears_selection_after_rebuilding_rows() {
    let (mut editor, dir) = control("subset-extract-selection");
    let file = dir.join("mmegold/anime.fx");
    let object = Row::Object(0);
    let subset = Row::Subset(0, 0);
    let mut status = String::new();
    run(&mut editor, "menu:mme-40005");
    select(&[object]);
    run(&mut editor, "menu:mme-dialog-40006");
    assert!(dialog::rows(&ctx(&mut editor, &mut status)).contains(&subset));
    assert!(dialog::selected_effect(&ctx(&mut editor, &mut status)).is_empty());
    select(&[subset]);
    run(&mut editor, "ctl:mme-dialog-1011");
    assert!(!editor.mme.assignments[0].subset_shown(0));

    select(&[object, subset]);
    run(&mut editor, "menu:mme-dialog-40006");
    assert!(!dialog::rows(&ctx(&mut editor, &mut status)).contains(&subset));
    answer(Some(file.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    assert!(!editor.mme.assignments[0].subset_shown(0));
    assert!(editor.mme.assignments[0].subsets.is_empty());

    select(&[object]);
    run(&mut editor, "menu:mme-dialog-40006");
    assert!(dialog::rows(&ctx(&mut editor, &mut status)).contains(&subset));
    select(&[subset]);
    run(&mut editor, "ctl:mme-dialog-1007");
    let object = &editor.mme.assignments[0];
    assert!(object.subset_shown(0));
    assert_eq!(object.subsets[&0], file.to_string_lossy());
    run(&mut editor, "menu:mme-dialog-40006");
    assert!(!dialog::rows(&ctx(&mut editor, &mut status)).contains(&subset));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn subset_extract_keeps_models_expanded_in_a_mixed_selection_with_an_accessory() {
    let (mut editor, dir) = control("subset-extract-accessory");
    let mut status = String::new();
    mds_app::ui::file::load_accessory_path(
        &mut ctx(&mut editor, &mut status),
        &fixtures().join("accessory/cube.x"),
    )
    .unwrap();
    let model = Row::Object(0);
    let subset = Row::Subset(0, 0);
    let accessory = Row::Object(editor.doc.pmm.models.len());
    run(&mut editor, "menu:mme-40005");
    select(&[model]);
    run(&mut editor, "menu:mme-dialog-40006");
    run(&mut editor, "ctl:mme-dialog-1005");
    let rows = dialog::rows(&ctx(&mut editor, &mut status));
    assert!(rows.contains(&model) && rows.contains(&subset) && rows.contains(&accessory));

    select(&[model, accessory]);
    run(&mut editor, "menu:mme-dialog-40006");
    assert_eq!(dialog::rows(&ctx(&mut editor, &mut status)), rows);
    assert!(!dirty());
    assert_eq!(
        dialog::selected_effect(&ctx(&mut editor, &mut status)),
        editor.mme.assignments[0].effect
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn main_set_replaces_whole_effects_and_shows_only_selected_rows() {
    let (mut editor, dir) = control("main-set");
    editor
        .load_model(&fixtures().join("skin/skin.pmx"))
        .unwrap();
    let object_row = Row::Object(2);
    let selected_material = Row::Subset(2, 0);
    let sibling_material = Row::Subset(2, 1);
    let file = dir.join("mmegold/anime.fx");
    let effect = file.to_string_lossy().into_owned();
    let whole = editor.mme.assignments[0].effect.clone();
    let object = &mut editor.mme.assignments[2];
    object.effect.clone_from(&whole);
    object.shown = false;
    object.subsets.insert(1, whole.clone());
    object.subset_shows = [(0, false), (1, false)].into();
    let other = editor.mme.assignments[..2].to_vec();
    editor.mme.default = whole.clone();

    run(&mut editor, "menu:mme-40005");
    select(&[object_row]);
    run(&mut editor, "menu:mme-dialog-40006");
    let mut status = String::new();
    let rows = dialog::rows(&ctx(&mut editor, &mut status));
    assert!(rows.contains(&selected_material) && rows.contains(&sibling_material));
    select(&[selected_material]);
    answer(Some(file.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    let object = &editor.mme.assignments[2];
    assert_eq!(object.effect, whole);
    assert_eq!(
        object.subsets,
        [(0, effect.clone()), (1, whole.clone())].into()
    );
    assert_eq!(object.subset_shows, [(0, true), (1, false)].into());
    assert!(!object.shown);

    select(&[object_row]);
    answer(Some(file.clone()));
    run(&mut editor, "menu:mme-dialog-40007");
    let object = &editor.mme.assignments[2];
    assert_eq!(object.effect, effect);
    assert!(object.subsets.is_empty());
    assert!(object.shown);
    assert_eq!(object.subset_shows, [(0, true), (1, false)].into());

    select(&[object_row, sibling_material]);
    dialog::drop_files(&mut ctx(&mut editor, &mut status), &[file]).unwrap();
    let object = &editor.mme.assignments[2];
    assert_eq!(object.subsets, [(1, effect)].into());
    assert!(object.subset_shown(1));
    assert_eq!(editor.mme.assignments[..2], other);
    assert_eq!(editor.mme.default, whole);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn main_remove_clears_selected_effects_and_preserves_visibility() {
    let (mut editor, dir) = control("main-remove");
    let effect = dir.join("mmegold/anime.fx").to_string_lossy().into_owned();
    let default = effect.clone();
    editor.mme.default = default.clone();
    let object = &mut editor.mme.assignments[0];
    let whole = object.effect.clone();
    assert!(!whole.is_empty());
    object.shown = false;
    object.subsets = [(0, effect.clone()), (1, effect.clone())].into();
    let subset_shows = [(0, true), (1, false)].into();
    object.subset_shows = subset_shows;
    let other = editor.mme.assignments[1].clone();

    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40006");
    select(&[Row::Subset(0, 0)]);
    run(&mut editor, "ctl:mme-dialog-1008");
    let object = &editor.mme.assignments[0];
    assert_eq!(object.effect, whole);
    assert_eq!(object.subsets, [(0, String::new()), (1, effect)].into());
    assert_eq!(object.subset_shows, [(0, true), (1, false)].into());
    assert!(!object.shown);
    assert_eq!(editor.mme.default, default);

    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40012");
    let object = &editor.mme.assignments[0];
    assert!(object.effect.is_empty());
    assert!(object.subsets.is_empty());
    assert_eq!(object.subset_shows, [(0, true), (1, false)].into());
    assert!(!object.shown);
    assert_eq!(editor.mme.assignments[1], other);
    assert_eq!(editor.mme.default, default);
    assert!(
        editor.mme.active(),
        "the remaining visibility rules still apply"
    );

    select(&[Row::Default]);
    run(&mut editor, "menu:mme-dialog-40012");
    assert!(editor.mme.default.is_empty());
    assert_eq!(editor.mme.assignments[1], other);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mapping_rows_follow_retained_models_and_drop_deleted_selections() {
    let (mut editor, dir) = control("mapping-model-lifecycle");
    let first = &editor.doc.pmm.models[0];
    let first_slot = first.slot;
    let first_path = PathBuf::from(&first.path.text);
    let second_slot = editor.doc.pmm.models[1].slot;
    let effect = dir.join("mmegold/control.fx");
    run(&mut editor, "menu:mme-40005");
    select(&[Row::Default, Row::Object(1)]);
    answer(Some(effect.clone()));
    run(&mut editor, "ctl:mme-dialog-1007");
    run(&mut editor, "menu:mme-dialog-40006");
    select(&[Row::Object(0), Row::Subset(1, 0)]);

    editor
        .apply(mds_doc::Command::DeleteModel(first_slot))
        .unwrap();
    let mut status = String::new();
    assert!(dialog::rows(&ctx(&mut editor, &mut status)).contains(&Row::Subset(0, 0)));
    run(&mut editor, "menu:mme-dialog-40008");
    assert!(editor.mme.assignments[0].effect.is_empty());

    editor.load_model(&first_path).unwrap();
    assert_eq!(editor.doc.pmm.models[0].slot, first_slot);
    assert_eq!(
        editor.doc.pmm.models[0].path.text,
        first_path.to_str().unwrap()
    );
    run(&mut editor, "menu:mme-dialog-40008");
    assert_eq!(Path::new(&editor.mme.assignments[0].effect), effect);
    editor
        .apply(mds_doc::Command::DeleteModel(second_slot))
        .unwrap();
    run(&mut editor, "menu:mme-dialog-40008");
    assert_eq!(Path::new(&editor.mme.assignments[0].effect), effect);
    assert_eq!(
        dialog::rows(&ctx(&mut editor, &mut status)),
        [Row::Default, Row::Object(0)]
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replacing_a_project_reinitializes_the_open_mapping_dialog() {
    let (mut editor, dir) = control("mapping-old-project");
    let (mut next, next_dir) = control("mapping-new-project");
    let old_default = dir.join("mmegold/control.fx");
    let new_default = next_dir.join("mmegold/control.fx");
    editor.mme.default = old_default.to_string_lossy().into_owned();
    next.mme.default = new_default.to_string_lossy().into_owned();
    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(0)]);
    run(&mut editor, "menu:mme-dialog-40006");
    run(&mut editor, "ctl:mme-dialog-1011");

    editor.adopt(next).unwrap();
    assert!(open_windows()[2]);
    let mut status = String::new();
    assert_eq!(
        dialog::rows(&ctx(&mut editor, &mut status)),
        [Row::Default, Row::Object(0), Row::Object(1)]
    );
    assert!(!dirty());
    run(&mut editor, "menu:mme-dialog-40008");
    assert_eq!(Path::new(&editor.mme.assignments[0].effect), new_default);
    run(&mut editor, "ctl:mme-dialog-2");
    assert_eq!(Path::new(&editor.mme.default), new_default);

    run(&mut editor, "menu:mme-40005");
    select(&[Row::Object(1)]);
    run(&mut editor, "ctl:mme-dialog-1011");
    editor.apply(mds_doc::Command::NewScene).unwrap();
    run(&mut editor, "menu:mme-dialog-40008");
    assert!(!dirty());
    assert_eq!(dialog::rows(&ctx(&mut editor, &mut status)), [Row::Default]);
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(next_dir).unwrap();
}
