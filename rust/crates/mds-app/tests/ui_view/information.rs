use crate::rig::Rig;
use egui::{Color32, Pos2, Rect, Shape};
use mds_app::ui::{help, viewport};

fn draw(rig: &mut Rig, events: Vec<egui::Event>) -> egui::FullOutput {
    let mut input = egui::RawInput {
        events,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(980., 650.))),
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .native_pixels_per_point = Some(2.0);
    let mut out = rig
        .egui
        .clone()
        .unwrap()
        .run_ui(input, |ui| rig.with_ctx(|ctx| viewport::show(ui, ctx)));
    out.textures_delta.clear();
    out
}

fn labels(rig: &mut Rig) -> Vec<(String, Pos2, Color32, Rect)> {
    draw(rig, vec![])
        .shapes
        .into_iter()
        .filter_map(|item| {
            let Shape::Text(t) = item.shape else {
                return None;
            };
            let color = t.galley.job.sections[0].format.color;
            (color == Color32::BLUE || color == Color32::from_gray(224))
                .then(|| (t.galley.text().to_owned(), t.pos, color, item.clip_rect))
        })
        .collect()
}

#[test]
fn information_switches_and_language() {
    let mut r = Rig::new();
    assert!(labels(&mut r).is_empty());
    r.run("menu:211").unwrap();
    let jp = labels(&mut r);
    assert_eq!(jp.len(), 2);
    assert_eq!(jp[0].0, "1fps 未満");
    assert_eq!(jp[0].2, Color32::from_gray(224));
    assert_eq!(jp[1].2, Color32::BLUE);
    assert_eq!(jp[0].1 - jp[1].1, egui::vec2(1., 1.));
    help::set_english(r.egui.as_ref().unwrap(), true);
    assert_eq!(labels(&mut r)[0].0, "1fps or less");
    r.run("ctl:551").unwrap();
    assert!(labels(&mut r).is_empty());
}

#[test]
fn checkbox_click_changes_the_pmm_flag_and_the_picture() {
    let mut r = Rig::new();
    let pos = draw(&mut r, vec![])
        .shapes
        .into_iter()
        .find_map(|s| match s.shape {
            Shape::Text(t) if t.galley.text() == "情報" => Some(t.pos + egui::vec2(2., 4.)),
            _ => None,
        })
        .unwrap();
    let press = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    draw(&mut r, vec![egui::Event::PointerMoved(pos), press(true)]);
    draw(&mut r, vec![press(false)]);
    assert_eq!(r.editor.doc.pmm.view.fps_overlay, 1);
    assert_eq!(labels(&mut r)[0].0, "1fps 未満");
    let bytes = r.editor.doc.save().unwrap();
    let doc = mds_doc::Document::load(&bytes, |_| None).unwrap();
    r.run("menu:211").unwrap();
    assert!(labels(&mut r).is_empty());
    r.editor
        .adopt(mds_app::editor::Editor::new(doc, None).unwrap())
        .unwrap();
    assert_eq!(labels(&mut r)[0].0, "1fps 未満");
}

fn reading(r: &mut Rig) -> String {
    labels(r).into_iter().step_by(2).map(|l| l.0).collect()
}

#[test]
fn counts_pumps_while_hidden_and_uses_the_fitted_physical_width() {
    for (count, expected) in [
        (1, "1fps 未満"),
        (2, "1fps"),
        (10, "9fps"),
        (11, "10fps"),
        (29, "28fps"),
        (30, "30fps"),
        (31, "30fps"),
        (59, "58fps"),
        (60, "60fps"),
        (61, "60fps"),
        (101, "100fps"),
        (1001, "1000fps"),
    ] {
        let mut r = Rig::new();
        for _ in 0..count {
            r.editor.pump(0).unwrap();
        }
        r.editor.pump(1001).unwrap();
        r.run("ctl:551").unwrap();
        assert_eq!(reading(&mut r), expected, "{count}");
        let items = labels(&mut r);
        let clip = items[0].3;
        let scale = 2. * clip.width() * 1.2 / 1280.;
        let x = if count == 1 {
            30.5
        } else if count <= 10 {
            39.
        } else if count <= 100 {
            27.
        } else {
            15.
        };
        assert_eq!(items[0].1.x, clip.left() + (x * scale).trunc() / 2.);
        assert_eq!(items[0].1.y, clip.bottom() - (30. * scale).trunc() / 2.);
        if count > 1 {
            let suffix = if count == 1001 { 67. } else { 55. };
            assert_eq!(
                items[items.len() - 2].1.x,
                clip.left() + (suffix * scale).trunc() / 2.
            );
        }
    }
}

#[test]
fn one_second_is_not_enough_and_playback_overrides_low_power() {
    let mut r = Rig::new();
    r.run("menu:211").unwrap();
    r.editor.pump(0).unwrap();
    r.editor.pump(1000).unwrap();
    assert_eq!(reading(&mut r), "1fps 未満");
    r.editor.pump(1001).unwrap();
    assert_eq!(reading(&mut r), "1fps");
    r.run("menu:299").unwrap();
    assert_eq!(reading(&mut r), "--fps");
    r.editor.options.stop_frame = 120;
    r.editor.toggle_play(1001).unwrap();
    assert_eq!(reading(&mut r), "1fps");
    r.editor.toggle_play(1001).unwrap();
    assert_eq!(reading(&mut r), "--fps");
    r.run("ctl:552").unwrap();
    assert_eq!(reading(&mut r), "1fps");
}
