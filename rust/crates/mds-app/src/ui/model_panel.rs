//! The `model-panel` area: load model 435 (`OpenModelFile`, `src/window/command_frame_edit.cpp:1135`),
//! the model combo 436 with Tab, Shift+Tab and the extra key left of Z (`ApplyModelComboSelection`,
//! `src/window/ui_model_reload.cpp:386`; `PumpTabCycle`, `src/app/pump_edit_keys.cpp:266`), the
//! model-mode register button 438 (`command_frame_edit.cpp:1548`), the IK chain combo 443 and the
//! model/camera toggle 536 (`src/window/command_frame_register.cpp:636`).
//!
//! Every action here goes through `Editor::apply`, which seeks the physics world, so the table
//! refuses them while playing, as the Tab handler does (`!playing()`).
//!
//! The check boxes 439 to 441 (`command_frame_edit.cpp:1566` to `:1592`) and the IK radios 444 and
//! 445 (`:1598` to `:1617`, on the chain the combo 443 has selected).
//!
//! Delete model 437 (`DeleteSelectedModel`, `command_frame_edit.cpp:1186`) asks its OK/Cancel
//! question first, then runs `Command::DeleteModel` on the model the combo shows. The C++ closes
//! an open physics model dialog first; the dialog area closes itself when its model is gone.
//! Button 442 (`EditAccessoryAttachments`, `:1344`) opens the outside parent dialog of the
//! dialog area.
//! Both are model mode only: `RestorePlaybackMenus` greys 437 to 445 in camera mode
//! (`src/app/playback_state.cpp:122`).

use super::{button, Ctx};
use crate::actions::{self, Action, Mode};
use mds_doc::{Command, Document, ModelFlag};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};

const ACTIONS: &[Action] = &[
    Action::run("ctl:435", load_dialog, true),
    Action::inline("ctl:436"),
    Action::run("ctl:437", delete_model, true).in_mode(Mode::Model),
    Action::run("ctl:438", register_display, true),
    Action::run("ctl:439", |c| flip(c, ModelFlag::Visible), true),
    Action::run("ctl:440", |c| flip(c, ModelFlag::Shadow), true),
    Action::run("ctl:441", |c| flip(c, ModelFlag::AddBlend), true),
    Action::inline("ctl:443"),
    Action::run("ctl:444", |c| ik(c, true), true),
    Action::run("ctl:442", open_outside_parent, false).in_mode(Mode::Model),
    Action::run("ctl:445", |c| ik(c, false), true),
    Action::run("ctl:536", mode_toggle, true),
    Action::run("key:Tab", |c| cycle(c, true), true),
    Action::run("key:Shift+Tab", |c| cycle(c, false), true),
    Action::run("key:VK226", |c| cycle(c, true), true),
];

pub fn actions() -> &'static [Action] {
    ACTIONS
}

/// The selected model's index in `pmm.models`, in model mode.
pub fn selected_index(doc: &Document) -> Option<usize> {
    doc.selected_model()?;
    let slot = doc.pmm.selected_model_slot;
    doc.pmm.models.iter().position(|m| m.slot == slot)
}

/// Entries of the model combo: the camera entry and one for each model.
pub fn combo_len(doc: &Document) -> u8 {
    doc.pmm.models.len() as u8 + 1
}

/// The combo's cursor: 0 in camera mode, else the selected model's `comboSelIndex`.
pub fn combo_cursor(doc: &Document) -> u8 {
    selected_index(doc).map_or(0, |i| doc.pmm.models[i].selection.combo_index)
}

/// The text of combo entry `entry`.
pub fn combo_text(doc: &Document, entry: u8) -> String {
    if entry == 0 {
        return "camera / light / accessory".into();
    }
    doc.pmm
        .models
        .iter()
        .find(|m| m.selection.combo_index == entry)
        .map_or_else(String::new, |m| m.name.text.clone())
}

/// `ApplyModelComboSelection` for the combo cursor `entry`: 0 is camera mode, else the model whose
/// `comboSelIndex` it is.
pub fn select_combo(ctx: &mut Ctx, entry: u8) -> Result<(), String> {
    let cmd = match entry {
        0 => Command::SelectCameraMode,
        n => {
            let m = ctx
                .editor
                .doc
                .pmm
                .models
                .iter()
                .find(|m| m.selection.combo_index == n)
                .ok_or("no model at that combo entry")?;
            Command::SelectModel(m.slot)
        }
    };
    ctx.editor.apply(cmd)
}

/// One step of the Tab handler: forward wraps to entry 0, backward wraps to the last entry.
fn cycle(ctx: &mut Ctx, forward: bool) -> Result<(), String> {
    let doc = &ctx.editor.doc;
    let (cursor, len) = (combo_cursor(doc), combo_len(doc));
    let entry = match (forward, cursor) {
        (true, c) if c + 1 >= len => 0,
        (true, c) => c + 1,
        (false, 0) => len - 1,
        (false, c) => c - 1,
    };
    select_combo(ctx, entry)
}

/// Button 536: from camera mode to the selected model, or to the load dialog when there is none;
/// from model mode to the camera entry.
fn mode_toggle(ctx: &mut Ctx) -> Result<(), String> {
    let doc = &ctx.editor.doc;
    if doc.pmm.settings.options[0] == 0 {
        return select_combo(ctx, 0);
    }
    let slot = doc.pmm.selected_model_slot;
    match doc.pmm.models.iter().find(|m| m.slot == slot) {
        Some(m) => select_combo(ctx, m.selection.combo_index),
        None => load_dialog(ctx),
    }
}

fn flag_of(m: &mds_formats::pmm::Model, flag: ModelFlag) -> bool {
    let v = match flag {
        ModelFlag::Visible => m.selection.load_complete,
        ModelFlag::Shadow => m.toon,
        ModelFlag::AddBlend => m.post_load,
    };
    v != 0
}

/// Check boxes 439 to 441 on the selected model.
fn flip(ctx: &mut Ctx, flag: ModelFlag) -> Result<(), String> {
    let i = selected_index(&ctx.editor.doc).ok_or("no model selected")?;
    let on = !flag_of(&ctx.editor.doc.pmm.models[i], flag);
    ctx.editor.apply(Command::SetModelFlag { flag, on })
}

fn ik_chain_id() -> egui::Id {
    egui::Id::unique("model-panel-ik")
}

/// The chain the combo 443 has selected: the window keeps the cursor, a test has chain 0.
pub fn ik_chain(ctx: &Ctx) -> usize {
    ctx.egui
        .as_ref()
        .and_then(|e| e.data(|d| d.get_temp(ik_chain_id())))
        .unwrap_or(0)
}

/// Radios 444 (on) and 445 (off): the switch of the selected chain.
fn ik(ctx: &mut Ctx, on: bool) -> Result<(), String> {
    let chain = ik_chain(ctx) as u32;
    set_ik(ctx, chain, on)
}

pub fn set_ik(ctx: &mut Ctx, chain: u32, on: bool) -> Result<(), String> {
    selected_index(&ctx.editor.doc).ok_or("no model selected")?;
    ctx.editor.apply(Command::SetIkEnabled { chain, on })
}

/// The question of `DeleteSelectedModel`, with the model's name (`kMsgDelModelJp`,
/// `kMsgDelModelEn`) and the caption `kCaptionDelModelJp` for both languages.
pub fn delete_question(name: &str, english: bool) -> (&'static str, String) {
    let text = match english {
        true => format!(
            "Trying to delete Model({name}). \nAll flame data about this model will be deleted too.\n(This operation cannot undo!!)\n\nAre you OK?"
        ),
        false => format!(
            "モデル：{name}を削除します\nモデルのフレームデータも全て削除されます\nまたアクセサリでこのモデルに追従しるものは地面に追従しるように変更されます\n(この操作は元に戻す事はできません)\n\n削除してもよろしいですか？"
        ),
    };
    ("モデル削除", text)
}

/// Button 437. The model is the one the combo shows, which is the selected one in model mode.
/// Without a window the question is answered OK, as the script runner answers it.
fn delete_model(ctx: &mut Ctx) -> Result<(), String> {
    let i = selected_index(&ctx.editor.doc).ok_or("no model selected")?;
    let m = &ctx.editor.doc.pmm.models[i];
    let slot = m.slot;
    if let Some(egui) = &ctx.egui {
        let en = super::help::english(egui);
        let name = if en { &m.name_en } else { &m.name };
        let (caption, text) = delete_question(&name.text, en);
        let question = MessageDialog::new()
            .set_title(caption)
            .set_description(text)
            .set_buttons(MessageButtons::OkCancel);
        let answer = super::native(caption, || question.show());
        if answer != MessageDialogResult::Ok {
            return Ok(());
        }
    }
    ctx.editor.apply(Command::DeleteModel(slot))
}

/// Button 442: the outside parent dialog (`DialogBoxParamA` of `IDD_OUTSIDE_PARENT`).
fn open_outside_parent(ctx: &mut Ctx) -> Result<(), String> {
    actions::run(ctx, "dlg:IDD_OUTSIDE_PARENT")
}

fn register_display(ctx: &mut Ctx) -> Result<(), String> {
    if selected_index(&ctx.editor.doc).is_none() {
        return Err("no model selected".into());
    }
    ctx.editor.apply(Command::RegisterDisplayKey)
}

fn load_dialog(ctx: &mut Ctx) -> Result<(), String> {
    let picker = FileDialog::new()
        .set_directory(super::file::model_folder())
        .set_title("load model")
        .add_filter("All Model files(*.pmd,*.pmx)", &["pmd", "pmx"]);
    let Some(path) = super::native("load model", || picker.pick_file()) else {
        return Ok(());
    };
    super::file::remember_model(&path);
    let data = crate::edit::load::read(&path)?;
    load(ctx, &path.to_string_lossy(), data)
}

/// `LoadModelFile` with the path as the dialog returns it (the PMM stores it as given).
pub fn load(ctx: &mut Ctx, path: &str, data: Vec<u8>) -> Result<(), String> {
    ctx.editor.add_model(path.into(), data, |models, added| {
        super::file::prepare_models(
            ctx.egui.as_ref(),
            ctx.viewport.as_deref_mut(),
            models.iter().map(|m| &**m).chain([added]),
        )
    })
}

pub fn show(ui: &mut egui::Ui, ctx: &mut Ctx) {
    ui.horizontal(|ui| {
        button(ui, ctx, "ctl:435", "load");
        let camera = ctx.editor.doc.pmm.settings.options[0] != 0;
        button(
            ui,
            ctx,
            "ctl:536",
            if camera { "to model" } else { "to camera" },
        );
    });
    let (cursor, len) = (combo_cursor(&ctx.editor.doc), combo_len(&ctx.editor.doc));
    let mut picked = None;
    ui.add_enabled_ui(can_cycle(ui.ctx(), ctx), |ui| {
        egui::ComboBox::from_id_salt("model-combo")
            .selected_text(combo_text(&ctx.editor.doc, cursor))
            .show_ui(ui, |ui| {
                for entry in 0..len {
                    let text = combo_text(&ctx.editor.doc, entry);
                    if ui.selectable_label(entry == cursor, text).clicked() && entry != cursor {
                        picked = Some(entry);
                    }
                }
            });
    });
    if let Some(entry) = picked {
        if let Err(e) = select_combo(ctx, entry) {
            *ctx.status = e;
        }
    }
    if selected_index(&ctx.editor.doc).is_none() {
        return;
    }
    ui.horizontal(|ui| {
        button(ui, ctx, "ctl:438", "register");
        button(ui, ctx, "ctl:437", "delete");
        button(ui, ctx, "ctl:442", super::help::pick(ui.ctx(), "外", "OP"));
    });
    // The model may have been deleted just now.
    let Some(i) = selected_index(&ctx.editor.doc) else {
        return;
    };
    let m = &ctx.editor.doc.pmm.models[i];
    let flags = [
        ("ctl:439", "visible", flag_of(m, ModelFlag::Visible)),
        ("ctl:440", "shadow", flag_of(m, ModelFlag::Shadow)),
        ("ctl:441", "add blend", flag_of(m, ModelFlag::AddBlend)),
    ];
    for (id, label, on) in flags {
        let enabled = ctx.enabled(id);
        if ui
            .add_enabled(enabled, egui::Checkbox::new(&mut { on }, label))
            .clicked()
        {
            ctx.run(id);
        }
    }
    let m = &ctx.editor.doc.pmm.models[i];
    if m.ik_bones.is_empty() {
        return;
    }
    let mut chain: usize = ik_chain(ctx);
    chain = chain.min(m.ik_bones.len() - 1);
    let name = |c: usize| {
        usize::try_from(m.ik_bones[c])
            .ok()
            .and_then(|b| m.bone_names.get(b))
            .map_or_else(|| format!("ik {c}"), |n| n.text.clone())
    };
    egui::ComboBox::from_id_salt("model-ik-combo")
        .selected_text(name(chain))
        .show_ui(ui, |ui| {
            for c in 0..m.ik_bones.len() {
                ui.selectable_value(&mut chain, c, name(c));
            }
        });
    let on = m.ik_pose.get(chain).is_some_and(|&b| b != 0);
    ui.data_mut(|d| d.insert_temp(ik_chain_id(), chain));
    ui.horizontal(|ui| {
        for (id, label, shown) in [("ctl:444", "IK on", on), ("ctl:445", "IK off", !on)] {
            let enabled = ctx.enabled(id);
            if ui
                .add_enabled(enabled, egui::RadioButton::new(shown, label))
                .clicked()
            {
                ctx.run(id);
            }
        }
    });
}

// PumpTabCycle は英語名の編集中に対象モデルを切り替えない。
pub(super) fn can_cycle(egui: &egui::Context, ctx: &Ctx) -> bool {
    !ctx.editor.playing() && !super::dialog::is_open(egui, "IDD_ENGLISH_NAMES")
}

/// Tab and Shift+Tab are one-shot chords ([`super::keys`]); the extra key left of Z, VK 226, is
/// egui's `IntlBackslash` and has no chord name, so it is read here as the C++ reads it.
pub fn pass(ui: &mut egui::Ui, ctx: &mut Ctx) {
    if !super::keyboard_active(ui.ctx())
        || ui.ctx().egui_wants_keyboard_input()
        || !can_cycle(ui.ctx(), ctx)
    {
        return;
    }
    let shift = ui.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Key {
                key: egui::Key::IntlBackslash,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } => Some(modifiers.shift),
            _ => None,
        })
    });
    match shift {
        Some(false) => ctx.run("key:VK226"),
        Some(true) => ctx.run("key:Shift+Tab"),
        None => {}
    }
}
