//! The `bone-panel` area: the register button 500 and Enter in model mode
//! (`src/window/command_frame_register.cpp:375`; `PumpModelEnterRegister`,
//! `src/app/pump_edit_keys.cpp:358`), the edit mode radios 490 to 493 with the keys C, X and Z
//! (`command_panel_toggles.cpp:612` to `:650`; `key_ladder.cpp:99`, `:259`, `:290`), select all
//! 494 and A (`command_panel_toggles.cpp:658`), select unregistered 501 and S
//! (`command_frame_register.cpp:399`), reset 495, copy 496, paste 497 and reverse paste 498
//! (`command_panel_toggles.cpp:696` to `:730`), and the collapse and expand buttons 502 and 503
//! (`command_frame_register.cpp:402`; kept in the window, although `Command::SetPanelExpanded`
//! could now store it in `options[4]`).
//!
//! The camera parent combos 449 and 450 (`command_dispatch.cpp:203` to `:293`) are filed under
//! this area by their id; they exist in camera mode only, so `show` draws them there.
//! 親ボーンの種別は読み込み済みモデル、英語名は編集中の PMD/PMX を参照する。
//!
//! The keys do nothing in camera mode, as the C++ gates them on `modelMode()`.
//!
//! The edit mode, the selection and the copy are no scene edit in the C++ (none sets
//! `SceneModified`), and the editor leaves [`Editor::modified`] as it was.

use super::camera_panel::camera_mode_only;
use super::model_panel::{combo_len, selected_index};
use super::{button, help, timeline, Ctx};
use crate::actions::Action;
use crate::editor::Editor;
use mds_doc::{Command, Document, GlobalTrack, ModelFile};
use mds_pose::model::kind;

/// `ViewportEditMode` (`include/mikudancestudio/mmd_app.hpp:67`).
const BONE: i32 = 0;
const BOX: i32 = 1;
const NONE: i32 = 2;
const ROTATE: i32 = 3;
const MOVE: i32 = 4;

const ACTIONS: &[Action] = &[
    Action::inline("ctl:449"),
    Action::inline("ctl:450"),
    Action::run("ctl:490", |c| edit_mode(c, BONE), true),
    Action::run("ctl:491", |c| edit_mode(c, BOX), true),
    Action::run("ctl:492", |c| edit_mode(c, MOVE), true),
    Action::run("ctl:493", |c| edit_mode(c, ROTATE), true),
    Action::run("ctl:494", select_all, true),
    Action::run("ctl:495", reset, true),
    Action::run("ctl:496", copy, true),
    Action::run("ctl:497", |c| paste(c, false), true),
    Action::run("ctl:498", |c| paste(c, true), true),
    Action::run("ctl:500", register, true),
    Action::run("ctl:501", select_unregistered, true),
    Action::inline("ctl:502"),
    Action::inline("ctl:503"),
    Action::run("key:C", |c| model_key(c, toggle_bone_mode), true),
    Action::run("key:X", |c| model_key(c, |c| edit_mode(c, ROTATE)), true),
    Action::run("key:Z", |c| model_key(c, |c| edit_mode(c, MOVE)), true),
    Action::run("key:A", |c| model_key(c, select_all), true),
    Action::run("key:S", |c| model_key(c, select_unregistered), true),
    Action::run("key:Enter@model-mode", register, true),
];

pub fn actions() -> &'static [Action] {
    ACTIONS
}

fn camera_mode(ctx: &Ctx) -> bool {
    ctx.editor.doc.pmm.settings.options[0] != 0
}

fn model_mode_only(ctx: &Ctx) -> Result<(), String> {
    match camera_mode(ctx) {
        true => Err("model mode only".into()),
        false => Ok(()),
    }
}

/// A key of the model ladder: nothing in camera mode.
fn model_key(ctx: &mut Ctx, run: fn(&mut Ctx) -> Result<(), String>) -> Result<(), String> {
    match camera_mode(ctx) {
        true => Ok(()),
        false => run(ctx),
    }
}

/// The radios 490 to 493 and the keys X and Z: `timeline.edit_mode`.
fn edit_mode(ctx: &mut Ctx, mode: i32) -> Result<(), String> {
    model_mode_only(ctx)?;
    ctx.editor.apply(Command::SetEditMode(mode))
}

/// Key C: the bone mode radio, off when it was on.
fn toggle_bone_mode(ctx: &mut Ctx) -> Result<(), String> {
    let on = ctx.editor.doc.pmm.timeline.edit_mode == BONE;
    edit_mode(ctx, if on { NONE } else { BONE })
}

/// Button 494 and key A, which also checks the bone mode radio.
fn select_all(ctx: &mut Ctx) -> Result<(), String> {
    model_mode_only(ctx)?;
    ctx.editor.apply(Command::SelectAllBones)
}

/// Button 501 and key S.
fn select_unregistered(ctx: &mut Ctx) -> Result<(), String> {
    model_mode_only(ctx)?;
    ctx.editor.apply(Command::SelectUnregisteredBones)
}

fn reset(ctx: &mut Ctx) -> Result<(), String> {
    model_mode_only(ctx)?;
    ctx.editor.apply(Command::ResetBonePose)
}

fn copy(ctx: &mut Ctx) -> Result<(), String> {
    model_mode_only(ctx)?;
    ctx.editor.apply(Command::CopyBonePose)
}

/// Button 497, or 498 with `mirror`.
fn paste(ctx: &mut Ctx, mirror: bool) -> Result<(), String> {
    model_mode_only(ctx)?;
    ctx.editor.apply(Command::PasteBonePose { mirror })
}

/// The selected bones' keys at the current frame. Without a model in the selected slot the C++
/// does nothing (`command_frame_register.cpp:384`).
fn register(ctx: &mut Ctx) -> Result<(), String> {
    if selected_index(&ctx.editor.doc).is_none() {
        return Ok(());
    }
    ctx.editor.apply(Command::RegisterBoneKeys)
}

fn stopped(ctx: &Ctx) -> Result<(), String> {
    match ctx.editor.playing() {
        true => Err("not while playing".into()),
        false => Ok(()),
    }
}

/// The combo 449's cursor: 0 for no parent, else the parent model's `comboSelIndex`.
pub fn camera_parent_entry(ctx: &Ctx) -> u8 {
    let pmm = &ctx.editor.doc.pmm;
    let parent = pmm.appearance.camera_parent_model;
    pmm.models
        .iter()
        .find(|m| i32::from(m.slot) == parent)
        .map_or(0, |m| m.selection.combo_index)
}

/// The combo 449 at `entry`: 0 detaches the camera, else the model whose `comboSelIndex` it is
/// becomes the parent.
pub fn set_camera_parent_model(ctx: &mut Ctx, entry: u8) -> Result<(), String> {
    camera_mode_only(ctx)?;
    stopped(ctx)?;
    let slot = match entry {
        0 => None,
        n => Some(
            ctx.editor
                .doc
                .pmm
                .models
                .iter()
                .find(|m| m.selection.combo_index == n)
                .ok_or("no model at that combo entry")?
                .slot,
        ),
    };
    ctx.editor.apply(Command::SetCameraParentModel(slot))?;
    select_camera_track(ctx);
    Ok(())
}

// ui_refresh.cpp:43。カメラ行が選択済みなら複数行の選択を維持する。
fn select_camera_track(ctx: &Ctx) {
    timeline::update(ctx, |p| {
        if !p.global_rows[0] {
            p.select_only(GlobalTrack::Camera);
        }
    });
}

// PMD に英語拡張がなければ pmd_load.cpp:541 と同じく日本語名を使用する。
pub(super) fn bone_name(doc: &Document, model: usize, bone: usize, en: bool) -> &str {
    if en {
        let name = match doc.models.get(model) {
            Some(ModelFile::Pmd(p)) => p
                .extension
                .as_ref()
                .and_then(|ext| ext.english.as_ref())
                .and_then(|e| e.bone_names.get(bone))
                .map(|n| n.text.as_str()),
            Some(ModelFile::Pmx(p)) => p.bones.get(bone).map(|b| b.name_en.text.as_str()),
            _ => None,
        };
        if let Some(name) = name {
            return name;
        }
    }
    doc.pmm.models[model]
        .bone_names
        .get(bone)
        .map_or("", |n| &n.text)
}

// RepopulateBoneCombo と RebuildTargetBoneList は同じ条件で、元の番号順に並べる。
pub(super) fn parent_bones(editor: &Editor, slot: u8, en: bool) -> Vec<(u32, &str)> {
    let Some(model) = editor.doc.pmm.models.iter().position(|m| m.slot == slot) else {
        return Vec::new();
    };
    let Some(pose) = editor.physics.scene.models.iter().find(|m| m.slot == slot) else {
        return Vec::new();
    };
    pose.bones
        .iter()
        .enumerate()
        .filter(|(_, b)| b.kind < kind::INERT_TIP || b.kind == kind::FIXED_AXIS)
        .map(|(i, _)| (i as u32, bone_name(&editor.doc, model, i, en)))
        .collect()
}

/// The combo 450: bone `bone` of the parent model. Without a parent the C++ finds no bone to
/// store.
pub fn set_camera_parent_bone(ctx: &mut Ctx, bone: u32) -> Result<(), String> {
    camera_mode_only(ctx)?;
    stopped(ctx)?;
    let doc = &ctx.editor.doc;
    let parent = doc.pmm.appearance.camera_parent_model;
    if parent < 0 {
        return Ok(());
    }
    let model = doc
        .pmm
        .models
        .iter()
        .position(|m| i32::from(m.slot) == parent)
        .ok_or("no parent model")?;
    let en = ctx.egui.as_ref().is_some_and(help::english);
    let (_, text) = parent_bones(ctx.editor, doc.pmm.models[model].slot, en)
        .into_iter()
        .find(|&(index, _)| index == bone)
        .ok_or("no such selectable bone")?;
    // FindBoneByName は候補から除いたボーンも含め、日英どちらかが最初に一致した番号を返す。
    let index = (0..doc.pmm.models[model].bone_names.len())
        .find(|&i| {
            bone_name(doc, model, i, false) == text || bone_name(doc, model, i, true) == text
        })
        .ok_or("no such bone")?;
    ctx.editor
        .apply(Command::SetCameraParentBone(index as u32))?;
    select_camera_track(ctx);
    Ok(())
}

fn camera_parent_row(ui: &mut egui::Ui, ctx: &mut Ctx) {
    let (entry, len) = (camera_parent_entry(ctx), combo_len(&ctx.editor.doc));
    let en = help::english(ui.ctx());
    let pmm = &ctx.editor.doc.pmm;
    let bones = u8::try_from(pmm.appearance.camera_parent_model)
        .map(|slot| parent_bones(ctx.editor, slot, en))
        .unwrap_or_default();
    let bone = pmm.appearance.camera_parent_bone;
    let none = help::pick(ui.ctx(), "なし", "non");
    let text = |entry| match entry {
        0 => none,
        n => pmm
            .models
            .iter()
            .find(|m| m.selection.combo_index == n)
            .map_or("", |m| {
                if en {
                    m.name_en.text.as_str()
                } else {
                    m.name.text.as_str()
                }
            }),
    };
    let mut model = None;
    let mut parent_bone = None;
    ui.add_enabled_ui(!ctx.editor.playing(), |ui| {
        ui.horizontal(|ui| {
            let model_row = egui::ComboBox::from_id_salt("camera-parent-model")
                .selected_text(text(entry))
                .show_ui(ui, |ui| {
                    for n in 0..len {
                        if ui.selectable_label(n == entry, text(n)).clicked() && n != entry {
                            model = Some(n);
                        }
                    }
                });
            let bone_row = egui::ComboBox::from_id_salt("camera-parent-bone")
                .selected_text(
                    bones
                        .iter()
                        .find(|(i, _)| *i as i32 == bone)
                        .map_or("", |(_, n)| *n),
                )
                .show_ui(ui, |ui| {
                    for &(i, name) in &bones {
                        if ui.selectable_label(i as i32 == bone, name).clicked() {
                            parent_bone = Some(i);
                        }
                    }
                });
            super::tab_group(ui, &[model_row.response.id, bone_row.response.id]);
        });
    });
    let result = match (model, parent_bone) {
        (Some(n), _) => set_camera_parent_model(ctx, n),
        (None, Some(b)) => set_camera_parent_bone(ctx, b),
        _ => Ok(()),
    };
    if let Err(e) = result {
        *ctx.status = e;
    }
}

fn radio(ui: &mut egui::Ui, ctx: &mut Ctx, id: &str, label: &str, on: bool) {
    if ui
        .add_enabled(ctx.enabled(id), egui::RadioButton::new(on, label))
        .clicked()
    {
        ctx.run(id);
    }
}

pub fn show(ui: &mut egui::Ui, ctx: &mut Ctx) {
    if camera_mode(ctx) {
        camera_parent_row(ui, ctx);
        return;
    }
    if selected_index(&ctx.editor.doc).is_none() {
        ui.label("no model selected");
        return;
    }
    let id = egui::Id::unique("bone-panel-expanded");
    let initial = ctx.editor.doc.pmm.settings.options[4] != 0;
    let expanded: bool = ui.data(|d| d.get_temp(id)).unwrap_or(initial);
    // 502 collapses and 503 expands; each shows while the other state holds.
    if expanded && ui.small_button("-").clicked() {
        ui.data_mut(|d| d.insert_temp(id, false));
    } else if !expanded && ui.small_button("+").clicked() {
        ui.data_mut(|d| d.insert_temp(id, true));
    }
    if !expanded {
        return;
    }
    let mode = ctx.editor.doc.pmm.timeline.edit_mode;
    ui.horizontal_wrapped(|ui| {
        radio(ui, ctx, "ctl:490", "select", mode == BONE);
        radio(ui, ctx, "ctl:491", "BOX-sel", mode == BOX);
        radio(ui, ctx, "ctl:492", "move", mode == MOVE);
        radio(ui, ctx, "ctl:493", "rotate", mode == ROTATE);
    });
    ui.horizontal_wrapped(|ui| {
        button(ui, ctx, "ctl:494", "select all");
        button(ui, ctx, "ctl:501", "unregisted");
        button(ui, ctx, "ctl:500", "register");
    });
    ui.horizontal_wrapped(|ui| {
        button(ui, ctx, "ctl:495", "reset");
        button(ui, ctx, "ctl:496", "copy");
        button(ui, ctx, "ctl:497", "paste");
        button(ui, ctx, "ctl:498", "revers");
    });
}

pub fn pass(_ui: &mut egui::Ui, _ctx: &mut Ctx) {}
