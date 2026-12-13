//! Offscreen turns on `tests/data/turn.fx` (a carrier whose `DefaultEffect` rows hide the
//! owner, give `chain*.pmx` `draw.fx`, give `Miku.pmx` its main effect, and leave the rest to
//! the host) and on the fixtures' `offscreen.fx` (`self=hide; *=none;`). The turn test draws
//! `chain8.pmx` red with `draw.fx` into the blue-cleared target, and the carrier then samples it.

use std::path::{Path, PathBuf};

use mds_mme::sas::{parse, Location, Sas, BACKBUFFER, SEM_OFFSCREEN};
use mds_mmert::bind::{look_at_lh, DRAW_OBJECT};
use mds_mmert::emm::Assignment;
use mds_mmert::scene::{turn_draw, Overrides, TurnDraw, TurnObject, NO_OVERRIDES};
use mds_mmert::{DrawInput, Effect, Gpu, Model, Scene, Target, BACKBUFFER as MAIN};

mod common;
use common::vkd3d;

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

fn load(root: &Path, name: &str) -> Sas {
    let fx = mds_fx::Effect::parse_file(&root.join(name)).unwrap();
    let loc = Location {
        root,
        dir: String::new(),
        backbuffer: BACKBUFFER,
    };
    parse(mds_mme::fx::Fx::new(&fx), &format!("<root>/{name}"), &loc).unwrap()
}

fn object<'a>(name: &'a str, main: &'a Assignment) -> TurnObject<'a> {
    TurnObject {
        name,
        owner: false,
        render_class: 0,
        main,
        overrides: &NO_OVERRIDES,
        resolve: &same,
    }
}

fn same(p: &str) -> PathBuf {
    PathBuf::from(p)
}

#[test]
fn default_effect_rows_pick_the_turn_draw() {
    let sas = load(&data(), "turn.fx");
    let r = sas
        .resources
        .iter()
        .find(|r| r.semantic == SEM_OFFSCREEN)
        .unwrap();
    let plain = Assignment::default();
    let mut miku = Assignment {
        effect: "C:\\fx\\main.fx".into(),
        ..Assignment::default()
    };
    miku.subsets.insert(1, "C:\\fx\\hair.fx".into());
    miku.subset_shows.insert(2, false);

    let owner = TurnObject {
        owner: true,
        ..object("chain8.pmx", &plain)
    };
    assert_eq!(turn_draw(r, &owner, None), TurnDraw::Hide);
    assert_eq!(
        turn_draw(r, &object("chain8.pmx", &plain), Some(0)),
        TurnDraw::Effect(data().join("draw.fx"))
    );
    let m = object("Miku.pmx", &miku);
    assert_eq!(
        turn_draw(r, &m, None),
        TurnDraw::Effect("C:\\fx\\main.fx".into())
    );
    assert_eq!(
        turn_draw(r, &m, Some(1)),
        TurnDraw::Effect("C:\\fx\\hair.fx".into())
    );
    assert_eq!(turn_draw(r, &m, Some(2)), TurnDraw::Hide);
    assert_eq!(
        turn_draw(r, &object("Miku.pmx", &plain), None),
        TurnDraw::Host
    );
    assert_eq!(
        turn_draw(r, &object("stage.x", &plain), None),
        TurnDraw::Host
    );
    let carrier = TurnObject {
        render_class: 1,
        ..object("stage.x", &plain)
    };
    assert_eq!(turn_draw(r, &carrier, None), TurnDraw::Hide);

    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/mme/effects");
    let sas = load(&root, "offscreen.fx");
    let r = sas
        .resources
        .iter()
        .find(|r| r.semantic == SEM_OFFSCREEN)
        .unwrap();
    assert_eq!(turn_draw(r, &owner, None), TurnDraw::Hide);
    assert_eq!(
        turn_draw(r, &object("chain8.pmx", &plain), None),
        TurnDraw::Host
    );
}

/// The dialog's overrides (`mme_dlg.cpp:357`, `:741`) win over the rows, a subset's over the
/// object's (`MmeOffscreenEffectValue`, `MmeOffscreenObjectShown`, `material_bind.cpp:968-1060`).
#[test]
fn the_dialogs_overrides_pick_the_turn_draw_before_the_rows() {
    let sas = load(&data(), "turn.fx");
    let r = sas
        .resources
        .iter()
        .find(|r| r.semantic == SEM_OFFSCREEN)
        .unwrap();
    let plain = Assignment::default();
    let fx = |p: &str| PathBuf::from("/fx").join(p);
    let with = |o: &Overrides, name: &'static str, owner: bool| {
        let mut t = object(name, &plain);
        t.owner = owner;
        t.overrides = o;
        t.resolve = &fx;
        turn_draw(r, &t, Some(1))
    };
    let mut o = Overrides::default();
    // `* = none` is the host's draw; an object override gives an effect, resolved as stored.
    o.effects.insert(-1, "o.fx".into());
    assert_eq!(
        with(&o, "stage.x", false),
        TurnDraw::Effect("/fx/o.fx".into())
    );
    // A subset's own override wins over the object's.
    o.effects.insert(1, "none".into());
    assert_eq!(with(&o, "stage.x", false), TurnDraw::Host);
    o.effects.insert(1, "s.fx".into());
    assert_eq!(
        with(&o, "chain8.pmx", false),
        TurnDraw::Effect("/fx/s.fx".into())
    );
    // Hidden by the dialog: the whole object, or the subset alone.
    let mut o = Overrides::default();
    o.shown.insert(-1, false);
    assert_eq!(with(&o, "chain8.pmx", false), TurnDraw::Hide);
    // A subset shown inherits the object's row through the object, which is hidden: the C++
    // recursion to subset -1 re-checks the shown state and binds nothing, the host's draw.
    o.shown.insert(1, true);
    assert_eq!(with(&o, "chain8.pmx", false), TurnDraw::Host);
    o.effects.insert(1, "s.fx".into());
    assert_eq!(
        with(&o, "chain8.pmx", false),
        TurnDraw::Effect("/fx/s.fx".into())
    );
    // `self = hide` shown again by the dialog draws as the host.
    let mut o = Overrides::default();
    o.shown.insert(-1, true);
    assert_eq!(with(&o, "chain8.pmx", true), TurnDraw::Host);
    assert_eq!(
        with(&Overrides::default(), "chain8.pmx", true),
        TurnDraw::Hide
    );
}

#[test]
fn a_turn_draws_its_objects_into_the_offscreen_target() {
    let Some(gpu) = Gpu::new().unwrap() else {
        eprintln!("SKIP: no wgpu adapter (a skip is not a pass)");
        return;
    };
    let Some(vk) = vkd3d() else { return };
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let pmx =
        mds_formats::pmx::Pmx::read(&std::fs::read(fixtures.join("chain8.pmx")).unwrap()).unwrap();
    let model = Model::from_pmx(&gpu.device, &pmx).unwrap();
    let ((turn_pixels, main_pixels), errors) = gpu.scoped(|| {
        let mut carrier = Effect::load(&gpu, &vk, &data().join("turn.fx"), &data(), MAIN).unwrap();
        let r = carrier
            .sas
            .resources
            .iter()
            .position(|r| r.semantic == SEM_OFFSCREEN)
            .unwrap();
        let plain = Assignment::default();
        let TurnDraw::Effect(path) = turn_draw(
            &carrier.sas.resources[r],
            &object("chain8.pmx", &plain),
            None,
        ) else {
            panic!("chain8.pmx has draw.fx");
        };
        let mut drawer = Effect::load(&gpu, &vk, &path, &data(), MAIN).unwrap();
        let scene_map = carrier
            .sas
            .resources
            .iter()
            .position(|r| r.name == "ScnMap")
            .unwrap();
        let scene_color = carrier.created[scene_map]
            .as_ref()
            .unwrap()
            .texture
            .clone()
            .unwrap();
        let target = carrier.begin_offscreen(&gpu, r).unwrap();
        let saved = Target {
            color: scene_color,
            depth: target.depth.clone(),
        };
        saved.clear_turn(&gpu, Some(0xffff_00ff), 1.0, false);
        assert_eq!((target.color.width(), target.color.height()), (64, 32));
        let mut scene = Scene::default_view(64, 32);
        scene.view = look_at_lh([0.0, 4.0, 20.0], [0.0, 4.0, 0.0], [0.0, 1.0, 0.0]);
        let input = DrawInput {
            scene: &scene,
            geometry: Some((&model, 0)),
            draw_type: DRAW_OBJECT,
            controls: None,
            owner: None,
            offscreen_owner: None,
        };
        let report = drawer.draw(&gpu, &target, &input);
        assert_eq!((report.draws, report.drawn), (1, 1), "{:?}", report.skipped);
        let turn = target.read(&gpu).unwrap();
        let next = carrier.begin_offscreen(&gpu, r).unwrap();
        assert_eq!(next.color, target.color);
        assert!(next
            .read(&gpu)
            .unwrap()
            .chunks_exact(4)
            .all(|p| p == [0, 0, 255, 255]));
        assert_eq!(drawer.draw(&gpu, &next, &input).drawn, 1);
        assert_eq!(next.read(&gpu).unwrap(), turn);
        assert!(saved
            .read(&gpu)
            .unwrap()
            .chunks_exact(4)
            .all(|p| p == [255, 0, 255, 255]));

        let main = Target::new(&gpu, MAIN);
        let mut scene = Scene::default_view(MAIN.0, MAIN.1);
        scene.view = look_at_lh([0.0, 4.0, 20.0], [0.0, 4.0, 0.0], [0.0, 1.0, 0.0]);
        let input = DrawInput {
            scene: &scene,
            ..input
        };
        carrier.frame(&gpu, &main, &input);
        (turn, main.read(&gpu).unwrap())
    });
    assert!(errors.is_empty(), "wgpu errors {errors:?}");
    let px = |p: &[u8], i: usize| [p[4 * i], p[4 * i + 1], p[4 * i + 2], p[4 * i + 3]];
    let turn: Vec<[u8; 4]> = (0..64 * 32).map(|i| px(&turn_pixels, i)).collect();
    let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    assert_eq!(turn[0], blue, "the ClearColor");
    assert!(turn.contains(&red), "chain8.pmx drawn by draw.fx");
    assert!(turn.iter().all(|&p| p == red || p == blue));
    // The carrier draws chain8.pmx in the colour at the centre of its offscreen target.
    let centre = turn[16 * 64 + 32];
    let main = main_pixels.len() / 4;
    assert!((0..main).any(|i| px(&main_pixels, i) == centre));
}

fn buffer_pixels(gpu: &Gpu, post: &mut Effect, w: u32, h: u32) -> Vec<u8> {
    let target = Target::new(gpu, (w, h));
    let input = DrawInput {
        scene: &Scene::default_view(w, h),
        geometry: None,
        draw_type: DRAW_OBJECT,
        controls: None,
        owner: None,
        offscreen_owner: None,
    };
    let report = post.frame(gpu, &target, &input);
    assert_eq!((report.draws, report.drawn), (1, 1), "{:?}", report.skipped);
    target.read(gpu).unwrap()
}

#[test]
fn legacy_square_root_and_reciprocal_use_the_absolute_value() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = vkd3d() else { return };
    let mut post = Effect::load(&gpu, &vk, &data().join("rsq.fx"), &data(), MAIN).unwrap();
    let param = post.sas.fx.param_by_name("Value").unwrap();
    // D3D9 の同じ FX では ±0.25 で (128, 64, 90)、±0 で (0, 255, 0)。
    for (value, expected) in [
        (-0.25, [128, 64, 90, 255]),
        (0.25, [128, 64, 90, 255]),
        (-0.0, [0, 255, 0, 255]),
        (0.0, [0, 255, 0, 255]),
    ] {
        post.values[param][0] = value;
        let pixel = buffer_pixels(&gpu, &mut post, 1, 1);
        for (actual, expected) in pixel.iter().zip(expected) {
            assert!(actual.abs_diff(expected) <= 1, "Value={value}: {pixel:?}");
        }
    }
}

#[test]
fn draw_buffer_samples_integer_centers_for_both_uv_and_position() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = vkd3d() else { return };
    let mut post =
        Effect::load(&gpu, &vk, &data().join("buffer-center.fx"), &data(), MAIN).unwrap();
    for (w, h) in [(640, 360), (19, 11), (1, 1)] {
        // D3D9 は全画素で (0.25, 0.75, 0.25)。頂点位置だけをずらすと青が変わる。
        for (i, pixel) in buffer_pixels(&gpu, &mut post, w, h)
            .chunks_exact(4)
            .enumerate()
        {
            for (actual, expected) in pixel.iter().zip([64, 191, 64, 255]) {
                assert!(
                    actual.abs_diff(expected) <= 4,
                    "{w}x{h} pixel {i}: {pixel:?}"
                );
            }
        }
    }
}

#[test]
fn the_scene_draws_into_the_targets_bound_at_script_external() {
    let Some(gpu) = Gpu::new().unwrap() else {
        eprintln!("SKIP: no wgpu adapter (a skip is not a pass)");
        return;
    };
    let Some(vk) = vkd3d() else { return };
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let pmx =
        mds_formats::pmx::Pmx::read(&std::fs::read(fixtures.join("chain8.pmx")).unwrap()).unwrap();
    let model = Model::from_pmx(&gpu.device, &pmx).unwrap();
    let effects = fixtures.join("mme/effects");
    let ((with, without, sizes), errors) = gpu.scoped(|| {
        let mut post = Effect::load(&gpu, &vk, &effects.join("post.fx"), &effects, MAIN).unwrap();
        let mut drawer = Effect::load(&gpu, &vk, &data().join("draw.fx"), &data(), MAIN).unwrap();
        let mut scene = Scene::default_view(MAIN.0, MAIN.1);
        scene.view = look_at_lh([0.0, 4.0, 20.0], [0.0, 4.0, 0.0], [0.0, 1.0, 0.0]);
        let input = DrawInput {
            scene: &scene,
            geometry: Some((&model, 0)),
            draw_type: DRAW_OBJECT,
            controls: None,
            owner: None,
            offscreen_owner: None,
        };
        let main = Target::new(&gpu, MAIN);
        let mut sizes = Vec::new();
        post.frame_with_scene(&gpu, &main, &input, &mut |gpu, t| {
            sizes.push((t.color.width(), t.color.height(), t.depth.width()));
            drawer.draw(gpu, t, &input);
        });
        let with = main.read(&gpu).unwrap();
        post.frame(&gpu, &main, &input);
        (with, main.read(&gpu).unwrap(), sizes)
    });
    assert!(errors.is_empty(), "wgpu errors {errors:?}");
    // `Work` and `WorkDepth` are bound at the suspension, half the back buffer each.
    assert_eq!(sizes, [(500, 300, 500)]);
    let red = |p: &[u8]| p.chunks(4).any(|c| c == [255, 0, 0, 255]);
    assert!(red(&with), "the Final pass shows the scene drawn into Work");
    assert!(!red(&without));
}

fn rows(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|&(key, value)| (key.into(), value.into()))
        .collect()
}

/// tests/mme_effect_mapping_test.cpp の優先順位、同名の別個体と実ファイル名。
#[test]
fn ray_default_rows_use_owner_identity_and_the_first_matching_basename() {
    use mds_mmert::scene::{find_row, shown};
    let main = Assignment::default();
    let mut owner = object("ray.x", &main);
    owner.owner = true;
    let other = object("ray.x", &main);
    let controller = object("ray_controller.pmx", &main);
    let sky = object("Time of day fast.pmx", &main);
    let identity = rows(&[("", "ignored.fx"), ("self", "hide"), ("*", "none")]);
    assert_eq!(find_row(&identity, &owner), Some(1));
    assert_eq!(find_row(&identity, &other), Some(2));
    assert_eq!(find_row(&[], &owner), None);
    assert_eq!(find_row(&rows(&[("SELF", "hide")]), &owner), None);

    let mut order = rows(&[("*.PMX", "main_default.fx"), ("*controller*.pmx", "hide")]);
    assert_eq!(find_row(&order, &controller), Some(0));
    assert!(shown(&order, &controller, -1));
    order.reverse();
    assert_eq!(find_row(&order, &controller), Some(0));
    assert!(!shown(&order, &controller, -1));
    for (name, key, hit) in [
        ("GroundFog01.PMX", "GroundFog??.pmx", true),
        ("GroundFog01.PMX", "GroundFog?.pmx", false),
        ("Sky Blue BOX.pmx", "**sky***box*.*", true),
        (
            "ray_controller.pmx",
            r"C:\EFFECTS\RAY_CONTROLLER.PMX",
            false,
        ),
        ("a*b.pmx", r"a\*b.pmx", true),
        ("a*b.pmx", "a\\", false),
    ] {
        let rules = rows(&[(key, "draw.fx")]);
        assert_eq!(find_row(&rules, &object(name, &main)), hit.then_some(0));
    }

    let material = rows(&[
        ("self", "hide"),
        ("*fog.pmx", "hide"),
        ("*controller*.pmx", "hide"),
        ("*editor*.pmx", "hide"),
        ("Volumetric*.pmx", "hide"),
        ("sky*box*.*", "sky.fx"),
        ("LED*.pmx", "led.fx"),
        ("*Light*.pmx", "light.fx"),
        ("*.pmd", "material.fx"),
        ("*.pmx", "material.fx"),
        ("*.x", "hide"),
        ("*", "hide"),
    ]);
    for (obj, row, visible) in [
        (&owner, 0, false),
        (&controller, 2, false),
        (&sky, 9, true),
        (&object("场景_空.pmx", &main), 9, true),
    ] {
        assert_eq!(find_row(&material, obj), Some(row));
        assert_eq!(shown(&material, obj, -1), visible);
    }
    for (key, name) in [
        ("GroundFog*.*", "GroundFog01.PMX"),
        ("DirectionalLight.pmx", "DirectionalLight.pmx"),
        ("sky*box*.*", "Sky Blue BOX.pmx"),
    ] {
        let rules = rows(&[(key, "light.fx"), ("*", "hide")]);
        assert_eq!(find_row(&rules, &object(name, &main)), Some(0));
        for obj in [&owner, &controller, &sky] {
            assert_eq!(find_row(&rules, obj), Some(1));
            assert!(!shown(&rules, obj, -1));
        }
    }
}

#[test]
fn hidden_materials_keep_their_effect_across_target_and_visibility_changes() {
    use mds_mmert::scene::{row_text, shown, RowText};
    let mut main = Assignment::default();
    main.subset_shows.insert(7, false);
    let rules = rows(&[("*.pmx", "shadow.fx")]);
    let mut edits = Overrides::default();
    edits.shown.insert(7, false);
    edits.effects.insert(7, "sky_material.fx".into());
    let name = "Time of day fast.pmx";
    let original = object(name, &main);
    assert!(!main.subset_shown(7) && main.subset_shown(0) && main.shown);
    assert!(shown(&rules, &original, 7));
    let changed = TurnObject {
        overrides: &edits,
        ..object(name, &main)
    };
    assert_eq!(row_text(&rules, &changed, 7), RowText::Hide);
    assert_eq!(row_text(&rules, &changed, 0), RowText::Effect("shadow.fx"));
    assert!(shown(&rules, &changed, -1));
    edits.shown.insert(7, true);
    edits.shown.insert(-1, false);
    let changed = TurnObject {
        overrides: &edits,
        ..object(name, &main)
    };
    assert_eq!(
        row_text(&rules, &changed, 7),
        RowText::Effect("sky_material.fx")
    );
    assert_eq!(row_text(&rules, &changed, 0), RowText::Hide);
    assert_eq!(row_text(&rules, &original, 7), RowText::Effect("shadow.fx"));
    for (text, expected) in [
        ("none", RowText::None),
        ("main_default", RowText::MainDefault),
        ("main_default.fx", RowText::Effect("main_default.fx")),
        ("./main/main.fx", RowText::Effect("./main/main.fx")),
        ("", RowText::Effect("")),
    ] {
        let rule = rows(&[("*", text)]);
        assert_eq!(row_text(&rule, &original, 0), expected);
    }
}

/// tests/mme_buffer_pass_test.cpp の既知の 2 画素と、描画先に依存しない
/// VIEWPORTPIXELSIZE。ホストが先に深度を 0 にしていても中央を緑で更新する。
#[test]
fn draw_buffer_respects_the_hosts_scissor_and_the_turn_size() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = vkd3d() else { return };
    let ((), errors) = gpu.scoped(|| {
        let mut effect = Effect::load(&gpu, &vk, &data().join("buffer.fx"), &data(), MAIN).unwrap();
        let view_size = effect.sas.fx.param_by_name("ViewSize").unwrap();
        for (viewport, extent) in [
            ((1024, 512), (256, 128)),
            ((640, 360), (160, 90)),
            ((64, 64), (64, 64)),
        ] {
            let target = Target::new(&gpu, extent);
            target.clear_turn(&gpu, Some(0xffff0000), 0.0, true);
            let mut scene = Scene::default_view(viewport.0, viewport.1);
            scene.scissor = Some([16, 16, 48, 48]);
            let input = DrawInput {
                scene: &scene,
                geometry: None,
                draw_type: DRAW_OBJECT,
                controls: None,
                owner: None,
                offscreen_owner: None,
            };
            let report = effect.draw(&gpu, &target, &input);
            assert_eq!((report.draws, report.drawn), (1, 1), "{:?}", report.skipped);
            assert_eq!(
                effect.values[view_size][..2],
                [viewport.0 as f32, viewport.1 as f32]
            );
            let pixels = target.read(&gpu).unwrap();
            for y in 0..extent.1 {
                for x in 0..extent.0 {
                    let off = ((y * extent.0 + x) * 4) as usize;
                    let inside = (16..48).contains(&x) && (16..48).contains(&y);
                    let expected = if inside { [0, 255, 0] } else { [255, 0, 0] };
                    assert_eq!(pixels[off..off + 3], expected, "{extent:?} ({x},{y})");
                }
            }
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn ray_material_map_selects_the_sky_effects_and_hides_its_owner() {
    let Some(root) = common::corpus() else { return };
    let ray = load(&root, "ray.fx");
    let material = ray
        .resources
        .iter()
        .find(|r| r.name == "MaterialMap")
        .unwrap();
    let main = Assignment::default();
    let owner = TurnObject {
        owner: true,
        ..object("ray.x", &main)
    };
    assert_eq!(turn_draw(material, &owner, None), TurnDraw::Hide);
    for (model, child) in [
        ("Time of day fast.pmx", "material_2.0.fx"),
        ("Sky with box.pmx", "material_skybox.fx"),
    ] {
        let TurnDraw::Effect(path) = turn_draw(material, &object(model, &main), None) else {
            panic!("{model} の子エフェクトが見つかりません");
        };
        assert!(path.ends_with(child), "{path:?}");
        assert!(path.is_file(), "{path:?}");
    }
}
