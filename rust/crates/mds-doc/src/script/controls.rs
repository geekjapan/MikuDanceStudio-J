//! 非表示ウィンドウの Menu、EnabledControl、Model の順序。
//! キー入力や Document の直接操作は同じ制限を受けない。
use super::{lane_of, Host, Runner};
use crate::{Command, Document};

/// メニュー 250 は通常貼付ボタンと独立に更新される。
pub(super) enum PasteMenu {
    Mode,
    Copied,
    Stopped,
}

impl PasteMenu {
    fn enabled(&self, doc: &Document) -> bool {
        // frame_clipboard.cpp:169,374 は全種類、ui_model_reload.cpp:451,524 は
        // ボーンかアクセサリだけを数える。StopPlayback:378 は後者の判定を反転する。
        match self {
            Self::Copied => doc.paste_runs(&Command::Paste) == Some(true),
            Self::Mode => doc.paste_runs(&Command::PasteToSelectedBone) == Some(true),
            Self::Stopped => doc.paste_runs(&Command::PasteToSelectedBone) == Some(false),
        }
    }
}

pub(super) fn missing_item(id: u16, text: &str) -> String {
    format!("combo {id} has no item \"{text}\"")
}

impl<H: Host> Runner<H> {
    /// PMM 読込時の一覧は保存されたコンボ番号順。ApplyModelComboSelection は
    /// 名前が一致した行の番号でスロットを引き直す。先頭の番号が 0 の PMM では
    /// その行のモデルと実際に選択されるモデルが異なる。
    pub(super) fn model_combo(&self, name: &str) -> Result<Command, String> {
        let english = self.doc.english();
        // 英語表示の先頭行は CB_FINDSTRINGEXACT でも一致し、カメラに切り替わる。
        if english && name.eq_ignore_ascii_case("camera/light/accessory") {
            return Ok(Command::SelectCameraMode);
        }
        let p = &self.doc.borrow().pmm;
        let mut rows: Vec<_> = p.models.iter().collect();
        rows.sort_unstable_by_key(|m| (m.selection.combo_index, m.slot));
        rows.dedup_by_key(|m| m.selection.combo_index);
        let row = rows
            .iter()
            .position(|m| {
                let title = if english { &m.name_en } else { &m.name };
                title.text.eq_ignore_ascii_case(name)
            })
            .ok_or_else(|| missing_item(436, name))?
            + 1;
        let slot = rows
            .iter()
            .find(|m| usize::from(m.selection.combo_index) == row)
            .map_or(p.selected_model_slot, |m| m.slot);
        Ok(Command::SelectModel(slot))
    }

    /// script_mode.cpp から呼ぶ操作のうち、この条件で無効になるものだけを列挙する。
    pub(super) fn check_controls(&self, words: &[&str]) -> Result<(), String> {
        let doc = self.doc.borrow();
        let camera = doc.camera_mode();
        let playing = self.doc.playing();

        // クリック前に Model() を確認する操作。500 は例外で、カメラモードでも
        // アクティブなスロットが残っていればそのモデルを更新する。
        if matches!(
            words,
            ["select", "bone" | "morph", ..]
                | ["bone", "position" | "rotation", ..]
                | ["morph", ..]
                | ["register", "morph" | "display", ..]
        ) && doc.selected_model().is_none()
        {
            return Err("no model is selected (select model)".into());
        }

        // ApplyModelComboSelection と DisablePlaybackMenus。
        let menu = match words {
            ["load", "vpd", _] if camera || playing => 202,
            ["save", "vpd", _] if camera || playing => 203,
            ["new"] if playing => 204,
            ["load", "pmm", _] if playing => 205,
            ["load", "wav", _] if playing => 206,
            ["save", "pmm", _] if playing => 208,
            ["load", "vmd", _] if playing => 209,
            ["save", "vmd", _] if playing => 210,
            ["load", "background", "movie", _] if playing => 213,
            ["select", "all", "bone"] if camera || playing => 217,
            ["select", "all", "display"] if camera || playing => 218,
            ["bias", ..] if camera || playing => 219,
            ["select", "all", "morph"] if camera || playing => 220,
            ["delete", "unused"] if camera || playing => 222,
            ["load", "lip", "sync", _] if camera || playing => 224,
            ["shift", "lip", _] if camera || playing => 225,
            ["delete", "lip"] if camera || playing => 226,
            ["register", "blink", ..] if camera || playing => 227,
            ["delete", "eye"] if camera || playing => 228,
            ["register", "all", "morph"] if camera || playing => 229,
            ["reset", "morphs"] if camera || playing => 230,
            ["delete", "eyebrow"] if camera || playing => 231,
            ["load", "background", "picture", _] if playing => 232,
            ["select", "all", "camera"] if !camera || playing => 237,
            ["select", "all", "light"] if !camera || playing => 238,
            ["select", "all", "shadow"] if !camera || playing => 239,
            ["select", "all", "gravity"] if !camera || playing => 240,
            ["select", "all", "accessory"] if !camera || playing => 241,
            ["multiply", "camera", ..] if !camera || playing => 242,
            ["paste", "different"] if !self.paste_menu.enabled(doc) => 250,
            ["multiply", "bone", ..] if camera || playing => 251,
            ["multiply", "morph", ..] if camera || playing => 252,
            ["physics", "frames", _] if camera => 275,
            _ => 0,
        };
        if menu != 0 {
            return Err(format!("menu item {menu} is disabled"));
        }
        // StartPlayback の EnableRange。3 軸を順に入力するときは先頭欄で止まる。
        let control = match words {
            ["copy"] if playing => 420,
            ["paste"] if playing => 421,
            ["paste", "reverse"] if playing => 422,
            ["delete"] if playing => 423,
            ["load", "model", _] if playing => 435,
            ["select", "camera"] | ["select", "model", _] if playing || self.english.is_some() => {
                436
            }
            ["delete", "model"] if camera || playing => 437,
            ["register", "display"] if playing => 438,
            ["outside", "parent", "open"] if camera || playing => 442,
            ["camera", "fov", _] if playing => 448,
            ["register", "camera"] if playing => 452,
            ["light", "color", ..] if playing => 461,
            ["light", "direction", ..] if playing => 464,
            ["register", "light"] if playing => 468,
            ["select", "accessory", _] if playing => 471,
            ["load", "accessory", _] if playing => 472,
            ["accessory", "parent", ..] if playing => 474,
            ["accessory", "position", ..] if playing => 478,
            ["accessory", "rotation", ..] if playing => 481,
            ["accessory", "scale", _] if playing => 484,
            ["accessory", "opacity", _] if playing => 485,
            ["register", "accessory"] if playing => 487,
            ["register", "bone"] if playing => 500,
            ["select", "morph", lane, _] if playing => 504 + 5 * u16::from(lane_of(lane)?),
            ["morph", lane, _] if playing => 506 + 5 * u16::from(lane_of(lane)?),
            ["register", "morph", lane] if playing => {
                [525, 524, 527, 526][usize::from(lane_of(lane)?)]
            }
            ["bone" | "camera", "position", ..] if playing => 544,
            ["bone" | "camera", "rotation", ..] if playing => 547,
            ["camera", "distance", _] if playing => 550,
            _ => return Ok(()),
        };
        Err(format!("control {control} is disabled"))
    }
}
