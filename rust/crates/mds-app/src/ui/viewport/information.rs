//! PrepareFrameTextOverlay の情報表示。録画用テクスチャには描き込まない。

use crate::editor::Editor;
use crate::ui::{help, view};
use egui::{Align2, Color32, FontId, Painter, Vec2};

pub(super) fn draw(painter: &Painter, editor: &Editor) {
    // ui_viewport_refresh.cpp の倍率と整数化は、余白を除いた物理画素で計算する。
    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point();
    let Some(placement) = editor.doc.edit.viewport else {
        return;
    };
    let scale = placement.view_scale;
    let top = placement.hide_bottom - (30.0 * scale) as i32;
    let pair = |x: f32, text: &str| {
        let left = placement.hide_right + (x * scale) as i32;
        let pos = egui::pos2(left as f32, top as f32) / ppp;
        let size = 20.0 * scale / ppp;
        // 日本語用のフォールバックは window.rs が Proportional に登録する。
        let font = if text.is_ascii() {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        };
        painter.text(
            pos,
            Align2::LEFT_TOP,
            text,
            font.clone(),
            Color32::from_gray(224),
        );
        painter.text(
            pos - Vec2::splat(2.0 / ppp),
            Align2::LEFT_TOP,
            text,
            font,
            Color32::BLUE,
        );
    };

    let fps = editor.frames_per_second();
    if fps <= 0 {
        pair(30.5, help::pick(ctx, "1fps 未満", "1fps or less"));
        return;
    }
    // scene_font.cpp の 192 行目、横位置 224 の固定文字はハイフン。
    let value = if !editor.playing() && view::options(ctx, editor).low_power {
        " --".to_owned()
    } else {
        format!("{fps:3}")
    };
    let mut x = 15.0;
    for digit in value.chars() {
        if digit != ' ' {
            pair(x, digit.encode_utf8(&mut [0; 4]));
        }
        x += 12.0;
    }
    pair(x + 4.0, "fps");
}
