//! 実際の egui 入力から行名、フレーム帯、ドラッグと幅変更を検査する。
use super::{global, selected, Rig};
use egui::{pos2, vec2, Event, Modifiers, PointerButton, RawInput, Rect};
use mds_app::ui::{timeline, view};
use mds_doc::GlobalTrack;

fn pass(rig: &mut Rig, x: f32, y: f32, down: Option<bool>, modifiers: Modifiers) -> Vec<Rect> {
    let pos = pos2(x, y);
    let mut events = vec![Event::ModifiersChanged(modifiers), Event::PointerMoved(pos)];
    if let Some(pressed) = down {
        events.push(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        });
    }
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(1000., 600.))),
        events,
        ..Default::default()
    };
    let egui = rig.egui.clone();
    let mut output = egui.run_ui(input, |ui| timeline::sidebar(ui, &mut rig.ctx()));
    output.textures_delta.clear();
    output
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Rect(r) if r.fill == egui::Color32::from_white_alpha(30) => Some(r.rect),
            _ => None,
        })
        .collect()
}

fn click(rig: &mut Rig, x: f32, y: f32) {
    for press in [None, Some(true), Some(false)] {
        pass(rig, x, y, press, Modifiers::NONE);
    }
}

#[test]
fn names_and_cells_highlight_and_select_separately() {
    let mut rig = Rig::of(mds_doc::Document::startup());
    let before = rig.marks();
    pass(&mut rig, 0., 0., None, Modifiers::NONE);
    let name = pass(&mut rig, 50., 37., None, Modifiers::NONE);
    assert_eq!(name, [Rect::from_min_size(pos2(0., 30.), vec2(100., 14.))]);
    let cell = pass(&mut rig, 124., 37., None, Modifiers::NONE);
    assert_eq!(cell, [Rect::from_min_size(pos2(113., 30.), vec2(13., 14.))]);
    assert_eq!(rig.marks(), before);
    click(&mut rig, 45., 37.);
    assert_eq!(rig.panel().global_rows, [false, true, false, false]);
    assert_eq!(rig.marks(), before);
    assert!(!rig.editor.modified);
}

#[test]
fn box_hover_changes_marks_before_release_and_ctrl_shift_removes() {
    let mut rig = Rig::of(mds_doc::Document::startup());
    for modifiers in [Modifiers::NONE, Modifiers::CTRL | Modifiers::SHIFT] {
        pass(&mut rig, 130., 23., None, modifiers);
        pass(&mut rig, 130., 23., Some(true), modifiers);
        pass(&mut rig, 106., 37., None, modifiers);
        if modifiers.ctrl {
            assert!(rig.marks().is_empty());
        } else {
            assert_eq!(
                rig.marks(),
                [
                    (global(GlobalTrack::Camera), 0),
                    (global(GlobalTrack::Light), 0)
                ]
            );
        }
        pass(&mut rig, 106., 37., Some(false), modifiers);
        assert!(rig.panel().drag.is_none());
    }
}

#[test]
fn double_click_reloads_the_first_column_even_after_recentering() {
    let mut rig = Rig::of(mds_doc::Document::startup());
    for _ in 0..2 {
        click(&mut rig, 222., 8.);
        assert_eq!(rig.editor.current_frame(), 9);
    }
    pass(&mut rig, 222., 8., None, Modifiers::NONE);
    assert_eq!(rig.panel().scroll[0], 39.);
    assert_eq!(rig.editor.physics_opens, 1);
    rig.run("menu:290").unwrap();
    click(&mut rig, 110., 8.);
    assert_eq!(rig.editor.current_frame(), 9);
}

#[test]
fn a_group_name_toggles_its_members_without_inserting_keys_or_folding() {
    let mut rig = Rig::replay("bones", 12);
    let before = rig.marks();
    let rows = timeline::rows(&rig.editor.doc, &[]);
    let members: Vec<_> = rows[2..]
        .iter()
        .map_while(|r| match r.kind {
            timeline::RowKind::Bone(n) => Some(n),
            _ => None,
        })
        .collect();
    assert!(!members.is_empty());
    click(&mut rig, 50., 37.);
    let bones = selected(&rig);
    assert_eq!(bones.len(), members.len());
    assert!(members.iter().all(|n| bones.contains(n)));
    assert!(rig.panel().folded.is_empty());
    timeline::click_name(&mut rig.ctx(), &rows[1], true).unwrap();
    assert!(selected(&rig).is_empty());
    assert_eq!(rig.marks(), before);
    click(&mut rig, 22., 37.);
    assert!(!rig.panel().folded.is_empty());
}

#[test]
fn sidebar_drag_and_window_resize_preserve_the_stored_fraction() {
    for (x, w, expected) in [
        (0, 1000, 250),
        (250, 1000, 250),
        (440, 1000, 440),
        (1001, 1000, 995),
        (10, 230, 225),
    ] {
        assert_eq!(view::Sidebar::from_drag(x, w).width, expected);
    }
    let mut rig = Rig::of(mds_doc::Document::startup());
    let dir = std::env::temp_dir().join(format!("mds-sidebar-{}", std::process::id()));
    let config = view::window::WindowConfig::load(&dir, &rig.egui, &rig.editor);
    for (x, press) in [
        (247., None),
        (247., Some(true)),
        (400., None),
        (400., Some(false)),
    ] {
        pass(&mut rig, x, 135., press, Modifiers::NONE);
    }
    let side = view::options(&rig.egui, &rig.editor).sidebar.unwrap();
    assert_eq!(side.width, 400);
    assert_eq!(side.resized(1200), 480);
    assert_eq!(side.resized(420), 250);
    rig.run("menu:280").unwrap();
    for (x, press) in [
        (397., None),
        (397., Some(true)),
        (520., None),
        (520., Some(false)),
    ] {
        pass(&mut rig, x, 135., press, Modifiers::NONE);
    }
    assert_eq!(view::options(&rig.egui, &rig.editor).sidebar, Some(side));
    config.save(&rig.editor).unwrap();
    let path = dir.join("Data/mmconfig.ini");
    let contents = std::fs::read_to_string(&path).unwrap();
    assert_eq!(contents.lines().nth(7), Some("400"));
    assert_eq!(contents.lines().nth(27), Some("0.400000"));
    let next = Rig::of(mds_doc::Document::startup());
    view::window::WindowConfig::load(&dir, &next.egui, &next.editor);
    assert_eq!(view::options(&next.egui, &next.editor).sidebar, Some(side));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn morph_group_selection_is_independent_of_the_active_morph() {
    let mut rig = Rig::replay("morphs", 5);
    let rows = timeline::rows(&rig.editor.doc, &[]);
    let header = rows
        .iter()
        .find(|row| row.kind == timeline::RowKind::Header(timeline::MORPHS))
        .unwrap();
    let face = rig.morph("まばたき");
    let before = rig.editor.doc.pmm.models[0].selection.selected_morphs;
    timeline::click_name(&mut rig.ctx(), header, false).unwrap();
    let (_, group) = rig.panel().morph_rows.unwrap();
    assert!(group.contains(&face) && group.len() > 1);
    assert_eq!(
        rig.editor.doc.pmm.models[0].selection.selected_morphs,
        before
    );
    let row = rig.row(mds_doc::Track::Morph(face));
    timeline::click_name(&mut rig.ctx(), &row, true).unwrap();
    assert!(!rig.panel().morph_rows.unwrap().1.contains(&face));
    timeline::click_name(&mut rig.ctx(), &row, false).unwrap();
    assert_eq!(rig.panel().morph_rows.unwrap().1, [face]);
    assert_eq!(
        rig.editor.doc.pmm.models[0].selection.selected_morphs[1],
        face as i32
    );
}

#[test]
fn sidebar_wheel_steps_three_rows_without_inertia() {
    let mut rig = Rig::replay("bones", 12);
    for (dy, rows) in [(0., 0.), (-1., 3.), (0., 3.), (1., 0.), (1., 0.)] {
        let mut events = vec![Event::PointerMoved(pos2(50., 30.))];
        if dy != 0. {
            events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0., dy),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: Modifiers::NONE,
            });
        }
        let input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(900., 64.))),
            ..Default::default()
        };
        let mut out = rig
            .egui
            .clone()
            .run_ui(input, |ui| timeline::sidebar(ui, &mut rig.ctx()));
        out.textures_delta.clear();
        assert_eq!(rig.panel().scroll[1], rows * timeline::ROW);
    }
}
