//! The modal list dialogs and the English name dialog as the script's
//! `dialog` lines drive them (`tests/fixtures/rust/script4/README.md`,
//! `../script3/README.md`): the dialog-local state between the controls
//! and the [`Command`]s their buttons send.

use super::{atol, e};
use crate::{Command, Document, EnglishName, ModelFile, OutsideParent};

#[derive(Clone, Copy)]
pub(super) enum Action<'a> {
    Click,
    Edit { text: &'a str, enter: bool },
    Select(usize),
    Confirm,
    Cancel,
}

use Action::*;

/// DialogControl と DialogSelect は数値で操作し、診断には先頭の 0 も含め
/// 入力された表記を使う。モーダルとモードレスの両方でこの変換を一度だけ行う。
#[derive(Clone, Copy)]
pub(super) struct DialogInput<'a> {
    pub(super) id: u16,
    pub(super) action: Action<'a>,
    pub(super) id_text: &'a str,
    item_text: &'a str,
}

impl<'a> DialogInput<'a> {
    pub(super) fn parse(words: &[&'a str]) -> Result<Self, String> {
        let id_text = words.get(1).copied().unwrap_or_default();
        let id = match words.get(1) {
            Some(s) => s
                .parse()
                .map_err(|_| format!("the dialog has no control {s}"))?,
            None => 0,
        };
        let item_text = words.get(2).copied().unwrap_or_default();
        let action = match words {
            ["text" | "edit", _, text] => Edit {
                text,
                enter: words[0] == "edit",
            },
            ["click", _] => match id {
                1 => Confirm,
                2 => Cancel,
                _ => Click,
            },
            ["select", _, item] => Select(item.parse().map_err(|_| format!("bad item {item}"))?),
            ["ok"] => Confirm,
            ["cancel"] => Cancel,
            _ => return Err("bad dialog command".into()),
        };
        Ok(Self {
            id,
            action,
            id_text,
            item_text,
        })
    }

    /// 順序と外部親の各ダイアログはこのボタン群を LOWORD(wParam) だけで
    /// 判定する。DialogSelect も WM_COMMAND を送るため通知コードは問わない。
    fn modal_action(self) -> Action<'a> {
        match (self.id, self.action) {
            (2, Select(_)) => Cancel,
            (630..=633 | 670 | 671, Select(_)) => Click,
            _ => self.action,
        }
    }

    pub(super) fn missing_item(self) -> String {
        let kind = if self.id == 628 { "list" } else { "combo" };
        format!("{kind} {} has no item {}", self.id_text, self.item_text)
    }

    pub(super) fn disabled(self) -> String {
        format!("dialog control {} is disabled", self.id_text)
    }
}

/// The list box rows of the order dialogs, up (630) and down (631).
#[derive(Default)]
struct Rows {
    slots: Vec<u8>,
    sel: Option<usize>,
}

impl Rows {
    fn select(&mut self, i: usize, input: DialogInput<'_>) -> Result<(), String> {
        if i >= self.slots.len() {
            return Err(input.missing_item());
        }
        self.sel = Some(i);
        Ok(())
    }

    fn step(&mut self, up: bool) {
        let Some(s) = self.sel else { return };
        let to = match up {
            true => s.checked_sub(1),
            false => Some(s + 1).filter(|&n| n < self.slots.len()),
        };
        if let Some(to) = to {
            self.slots.swap(s, to);
            self.sel = Some(to);
        }
    }
}

/// The model draw order (menu 288) or calculation order (menu 289) dialog
/// (`model_order_dialog.cpp`): the models in combo order or in calculation
/// order, OK 632.
pub(super) struct ModelOrderDialog {
    calc: bool,
    rows: Rows,
}

impl ModelOrderDialog {
    pub(super) fn open(doc: &Document, calc: bool) -> ModelOrderDialog {
        let mut models: Vec<_> = doc.pmm.models.iter().collect();
        models.sort_by_key(|m| match calc {
            true => m.display_order,
            false => m.selection.combo_index,
        });
        let slots = models.into_iter().map(|m| m.slot).collect();
        ModelOrderDialog {
            calc,
            rows: Rows { slots, sel: None },
        }
    }

    pub(super) fn run(
        &mut self,
        doc: &mut Document,
        input: DialogInput<'_>,
    ) -> Result<bool, String> {
        match (input.id, input.modal_action()) {
            (628, Select(i)) => self.rows.select(i, input)?,
            (630, Click) => self.rows.step(true),
            (631, Click) => self.rows.step(false),
            (632, Click) => {
                let slots = std::mem::take(&mut self.rows.slots);
                let cmd = match self.calc {
                    true => Command::SetModelCalcOrder(slots),
                    false => Command::SetModelDrawOrder(slots),
                };
                doc.apply(cmd).map_err(e)?;
                return Ok(true);
            }
            (_, Cancel) => return Ok(true),
            // DialogControl が存在を確認済み。対応する通知を処理しない欄は変化しない。
            _ => {}
        }
        Ok(false)
    }
}

/// The accessory order dialog of menu 249 (`AccessorySettingsDlgProc`,
/// `command_file_menu.cpp` 741-900): the combo rows and their texts, the
/// name edit 629 and the render split count edit 635.
pub(super) struct AccessoryOrderDialog {
    rows: Rows,
    names: Vec<String>,
    name: String,
    split: String,
}

impl AccessoryOrderDialog {
    pub(super) fn open(doc: &Document) -> AccessoryOrderDialog {
        let a = &doc.pmm.accessories;
        AccessoryOrderDialog {
            rows: Rows {
                slots: a.iter().map(|a| a.slot).collect(),
                sel: None,
            },
            names: a.iter().map(|a| a.list_name.text.clone()).collect(),
            name: String::new(),
            split: doc.pmm.physics.accessory_render_order.to_string(),
        }
    }

    /// `EN_CHANGE` of 635: the count clamped to `0..=` the rows (the text
    /// rewritten when clamped), and the row of that number selected.
    fn split_changed(&mut self) {
        let count = self.rows.slots.len() as i64;
        let mut n = atol(&self.split, 256);
        if n > 0 {
            if n > count {
                n = count;
                self.split = count.to_string();
            }
        } else {
            n = 0;
            self.split = "0".into();
        }
        self.rows.sel = (n < count).then_some(n as usize);
    }

    pub(super) fn run(
        &mut self,
        doc: &mut Document,
        input: DialogInput<'_>,
    ) -> Result<bool, String> {
        match (input.id, input.modal_action()) {
            (628, Select(i)) => {
                self.rows.select(i, input)?;
                self.name = self.names[i].clone();
            }
            (c @ (630 | 631), Click) => {
                let before = self.rows.sel;
                self.rows.step(c == 630);
                if let (Some(a), Some(b)) = (before, self.rows.sel) {
                    self.names.swap(a, b);
                }
            }
            (629, Edit { text: t, .. }) => self.name = t.to_string(),
            (635, Edit { text: t, .. }) => {
                self.split = t.to_string();
                self.split_changed();
            }
            // The click focuses the button, so the focus is not on 635.
            (633, Click) => {
                let text = super::edit_text(&self.name, 256);
                if let Some(s) = self.rows.sel.filter(|_| !text.is_empty()) {
                    self.names[s] = text.to_string();
                }
            }
            (632, Click) => {
                for (&slot, name) in self.rows.slots.iter().zip(&self.names) {
                    let a = doc.pmm.accessories.iter().find(|a| a.slot == slot);
                    if a.is_some_and(|a| a.list_name.text != *name) {
                        let cmd = Command::RenameAccessory {
                            slot,
                            name: name.clone(),
                        };
                        doc.apply(cmd).map_err(e)?;
                    }
                }
                let slots = self.rows.slots.clone();
                doc.apply(Command::SetAccessoryOrder(slots)).map_err(e)?;
                let split = atol(&self.split, 256) as i32;
                doc.apply(Command::SetAccessoryRenderSplit(split))
                    .map_err(e)?;
                return Ok(true);
            }
            (_, Cancel) => return Ok(true),
            // DialogControl が存在を確認済み。対応する通知を処理しない欄は変化しない。
            _ => {}
        }
        Ok(false)
    }
}

/// The outside-parent dialog of button 442 (`SelectNavDlgProc`,
/// `dialog_select_ops.cpp`): the copy of the selected model's selector
/// records it edits, and the cursors of combos 669 (the selector), 673
/// (none, ground, then the models in calculation order) and 677 (the
/// target bone).
pub(super) struct OutsideParentDialog {
    records: Vec<OutsideParent>,
    models: Vec<u8>,
    bones: Vec<u32>,
    selector: usize,
    target: usize,
}

impl OutsideParentDialog {
    /// `InitSelectNavDialog` (113-196) and `SyncSelectAttachCombo`.
    pub(super) fn open(doc: &Document) -> Result<OutsideParentDialog, String> {
        if doc.camera_mode() {
            return Err("button 442 is a model-mode button".into());
        }
        let m = doc.selected_model().ok_or("no model selected")?;
        let records = m
            .selector_pose
            .iter()
            .map(|s| match (s[2], s[3]) {
                (-2, _) => OutsideParent::Ground,
                (model, bone) if model >= 0 => OutsideParent::Bone {
                    model: model as u8,
                    bone: bone.max(0) as u32,
                },
                _ => OutsideParent::None,
            })
            .collect();
        let mut order: Vec<_> = doc.pmm.models.iter().collect();
        order.sort_by_key(|m| m.display_order);
        let at = m.selection.selected_bone;
        let selector = m
            .selector_bones
            .iter()
            .rposition(|&b| b == at)
            .filter(|&k| k > 0)
            .unwrap_or(1);
        let mut d = OutsideParentDialog {
            records,
            models: order.into_iter().map(|m| m.slot).collect(),
            bones: Vec::new(),
            selector,
            target: 0,
        };
        d.sync(doc);
        Ok(d)
    }

    /// `SyncSelectAttachCombo` (203-229) and `RebuildTargetBoneList` with
    /// the selection kept.
    fn sync(&mut self, doc: &Document) {
        self.target = match self.records.get(self.selector) {
            Some(OutsideParent::Ground) => 1,
            Some(OutsideParent::Bone { model, .. }) => self
                .models
                .iter()
                .position(|s| s == model)
                .map_or(0, |k| k + 2),
            _ => 0,
        };
        self.target_bones(doc);
    }

    fn target_bones(&mut self, doc: &Document) {
        self.bones = match self.target.checked_sub(2) {
            Some(k) => doc.accessory_parent_bones(self.models[k]),
            None => Vec::new(),
        };
    }

    fn record(&mut self) -> Result<&mut OutsideParent, String> {
        self.records
            .get_mut(self.selector)
            .ok_or_else(|| "no such selector".into())
    }

    pub(super) fn run(
        &mut self,
        host: &mut impl super::Host,
        input: DialogInput<'_>,
    ) -> Result<bool, String> {
        let doc = host.borrow();
        if input.id == 630 && self.selector == 0 {
            return Err(input.disabled());
        }
        match (input.id, input.modal_action()) {
            (arrow @ (670 | 671), Click) => {
                let next = if arrow == 670 {
                    self.selector + 1
                } else {
                    self.selector.saturating_sub(1)
                };
                if next < self.records.len() {
                    self.selector = next;
                    self.sync(doc);
                }
            }
            (669, Select(i)) => {
                if i >= self.records.len() {
                    return Err(input.missing_item());
                }
                self.selector = i;
                self.sync(doc);
            }
            // `RebuildTargetBoneList` with the selection reset: bone 0.
            (673, Select(i)) => {
                let record = match i.checked_sub(2) {
                    None if i == 0 => OutsideParent::None,
                    None => OutsideParent::Ground,
                    Some(k) => OutsideParent::Bone {
                        model: *self.models.get(k).ok_or_else(|| input.missing_item())?,
                        bone: 0,
                    },
                };
                self.target = i;
                *self.record()? = record;
                self.target_bones(doc);
            }
            // `CommitTargetBonePick`.
            (677, Select(i)) => {
                let bone = *self.bones.get(i).ok_or_else(|| input.missing_item())?;
                if let OutsideParent::Bone { bone: b, .. } = self.record()? {
                    *b = bone;
                }
            }
            (630, Click) => {
                let parent = *self.record()?;
                let cmd = Command::ApplyOutsideParent {
                    selector: self.selector as u32,
                    parent,
                };
                host.apply_command(cmd)?;
            }
            (632, Click) => {
                let cmd = Command::RegisterOutsideParents(self.records.clone());
                host.apply_command(cmd)?;
            }
            // Its cancel ends the dialog with IDOK.
            (_, Cancel) => {
                host.apply_command(Command::CloseOutsideParentDialog)?;
                return Ok(true);
            }
            // DialogControl が存在を確認済み。対応する通知を処理しない欄は変化しない。
            _ => {}
        }
        Ok(false)
    }
}

/// The English name dialog of menu 259 (`EnglishNameDlgProc`,
/// `english_name_dialog.cpp`): edits 667 (model), 668 (comment), 672
/// (bone), 676 (morph) and 680 (group), and the cursors of combos 669, 673
/// and 677.
pub(super) struct EnglishDialog {
    texts: [String; 5],
    cursors: [usize; 3],
    counts: [usize; 3],
}

const ENGLISH_EDITS: [u16; 5] = [667, 668, 672, 676, 680];

impl EnglishDialog {
    /// `InitEnglishNameDialog` (`english_name_dialog.cpp` 254-323): the
    /// boxes, the edit mode 0, and bone 0 alone selected.
    pub(super) fn open(doc: &mut Document) -> Result<EnglishDialog, String> {
        let i = doc.active().ok_or("no model selected")?;
        let names = doc.models[i].english_names().ok_or("no English names")?;
        let comment = names.comment.replace("\r\n", "\n").replace('\n', "\r\n");
        let first = |c: usize| names.lists[c].first().cloned().unwrap_or_default();
        let d = EnglishDialog {
            texts: [
                doc.pmm.models[i].name_en.text.clone(),
                comment,
                first(0),
                first(1),
                first(2),
            ],
            cursors: [0; 3],
            counts: names.lists.each_ref().map(Vec::len),
        };
        doc.apply(Command::SetEditMode(0)).map_err(e)?;
        doc.apply(Command::SelectBones(vec![0])).map_err(e)?;
        Ok(d)
    }

    // 英名編集中の PMM 読込は入力済みの名前を保持する。旧版の固定配列で
    // 書き込んでも新しいモデルには保存されない項目を、Rust 側では除く。
    pub(super) fn retarget(&mut self, doc: &Document) {
        let Some(names) = doc.active().and_then(|i| doc.models[i].english_names()) else {
            return;
        };
        for (count, list) in self.counts.iter_mut().zip(names.lists) {
            *count = (*count).min(list.len());
        }
    }

    /// `CollectEnglishNameEdit` of box `which` (0 model, 1 comment, 2 bone,
    /// 3 morph, 4 group), at the cursor of its combo.
    fn commit(&self, doc: &mut Document, which: usize) -> Result<(), String> {
        let name = match which {
            0 => EnglishName::Model,
            1 => EnglishName::Comment,
            2 => EnglishName::Bone(self.cursors[0] as u32),
            3 => EnglishName::Morph(self.cursors[1] as u32 + 1),
            _ => EnglishName::Group(self.cursors[2] as u32),
        };
        if which >= 2 && self.cursors[which - 2] >= self.counts[which - 2] {
            return Ok(());
        }
        let text = super::edit_text(&self.texts[which], 256).to_string();
        doc.apply(Command::SetEnglishName { name, text }).map_err(e)
    }

    /// `ApplyEnglishNameDialog` (325-362), which OK and cancel both run.
    fn apply(&self, doc: &mut Document) -> Result<(), String> {
        [1, 0, 2, 3, 4]
            .into_iter()
            .try_for_each(|which| self.commit(doc, which))
    }

    pub(super) fn run(
        &mut self,
        doc: &mut Document,
        input: DialogInput<'_>,
    ) -> Result<bool, String> {
        match (input.id, input.action) {
            (c, Edit { text: t, enter }) if ENGLISH_EDITS.contains(&c) => {
                let k = ENGLISH_EDITS
                    .iter()
                    .position(|&id| id == c)
                    .ok_or("no English name edit")?;
                self.texts[k] = t.to_string();
                // Only the four name edits have EnglishNameEditSubclassProc.
                // Enter commits those immediately. The comment waits for close.
                if enter && k != 1 {
                    self.commit(doc, k)?;
                }
            }
            // EnglishNameDlgProc の前・次は両端で一周し、選択変更と同じ処理を行う。
            (c @ (670 | 671 | 674 | 675 | 678 | 679), Click | Select(_)) => {
                let button = usize::from(c - 670);
                let combo = button / 4;
                let count = self.counts[combo];
                if count > 0 {
                    let delta = if button % 4 == 0 { 1 } else { count - 1 };
                    let index = (self.cursors[combo] + delta) % count;
                    let id = [669, 673, 677][combo];
                    return self.run(
                        doc,
                        DialogInput {
                            id,
                            action: Select(index),
                            ..input
                        },
                    );
                }
            }
            // `SelectEnglishNameBone`, `Morph`, `Group` (364-450): the box
            // of the old entry committed, then the new entry shown.
            (c @ (669 | 673 | 677), Select(i)) => {
                let combo = usize::from((c - 669) / 4);
                if i >= self.counts[combo] {
                    return Err(input.missing_item());
                }
                self.commit(doc, 2 + combo)?;
                self.cursors[combo] = i;
                let m = doc.active().ok_or("no model selected")?;
                let names = doc.models[m].english_names().ok_or("no English names")?;
                self.texts[2 + combo] = names.lists[combo].get(i).ok_or("no such item")?.clone();
                if combo == 0 {
                    let kind = match &doc.models[m] {
                        ModelFile::Pmd(p) => p.bones.get(i).map_or(0, |b| b.kind),
                        _ => 0,
                    };
                    // Effector, inert tip and co-rotate bones select none.
                    let bones = match kind {
                        6 | 7 | 9 => vec![],
                        _ => vec![i as u32],
                    };
                    doc.apply(Command::SelectBones(bones)).map_err(e)?;
                }
            }
            // EnglishNameDlgProc は通知コードを見ず IDOK を受け取る。
            (_, Confirm | Cancel) | (1, Select(_)) => {
                self.apply(doc)?;
                return Ok(true);
            }
            // DialogControl が存在を確認済み。対応する通知を処理しない欄は変化しない。
            _ => {}
        }
        Ok(false)
    }
}
