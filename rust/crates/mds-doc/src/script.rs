//! The command language of the C++ `--mds-script` oracle
//! (`src/tools/script_parse.hpp`, `src/tools/script_mode.cpp`), mapped onto
//! [`Command`]s. `tests/fixtures/rust/script/README.md` says which handler
//! each line drives; the [`Command`] it maps to ports that handler.

mod controls;
mod dialogs;
mod drag;
mod physics_dialog;

pub mod parse;

use crate::frame::FrameLoop;
use crate::navigation::{DragButton, Modifiers};
use crate::{Command, Document, Error, GlobalTrack, PhysicsField, SelectAll, ViewOption};
use controls::{missing_item, PasteMenu};
use dialogs::{
    AccessoryOrderDialog, Action, DialogInput, EnglishDialog, ModelOrderDialog, OutsideParentDialog,
};
use physics_dialog::PhysicsDialog;
use std::borrow::BorrowMut;
use std::collections::BTreeMap;

/// ViewDrag sends both endpoints through MAKELPARAM. HandleMouseMove
/// sign-corrects only coordinates above 60000, not the whole high half.
fn drag_delta(origin: i32, delta: i32) -> i32 {
    let decode = |v: i32| {
        let v = v & 0xffff;
        if v > 60_000 {
            v - 65_536
        } else {
            v
        }
    };
    decode(origin.wrapping_add(delta)) - decode(origin)
}

/// A file a save step wrote.
#[derive(Clone, Debug)]
pub struct Saved {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// A document and the out directory of one script.
pub struct Runner<H = Document> {
    pub doc: H,
    pub out: BTreeMap<String, Vec<u8>>,
    /// The self-shadow range edit (561), once a script typed into it.
    shadow_range: Option<String>,
    gravity_open: bool,
    paste_menu: PasteMenu,
    /// A modal dialog takes precedence over the two independent modeless windows.
    dialog: Option<Dialog>,
    english: Option<EnglishDialog>,
    physics: Option<PhysicsDialog>,
    physics_clip: physics_dialog::Clipboard,
    frames: FrameLoop,
}

/// The dialogs of the `... open` commands.
enum Dialog {
    /// Menus 288 and 289, modal.
    ModelOrder(ModelOrderDialog),
    /// Menu 249, modal.
    AccessoryOrder(AccessoryOrderDialog),
    /// Button 442, modal.
    OutsideParent(OutsideParentDialog),
}

impl Default for Runner {
    fn default() -> Self {
        Runner::new()
    }
}

/// `SplitScriptWords`: spaces and tabs separate words; a quoted word may
/// hold spaces.
fn words(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut rest = line;
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\r']);
        if rest.is_empty() {
            return Ok(out);
        }
        if let Some(q) = rest.strip_prefix('"') {
            let end = q.find('"').ok_or("unterminated quote")?;
            out.push(q[..end].to_string());
            rest = &q[end + 1..];
        } else {
            let end = rest.find([' ', '\t', '\r']).unwrap_or(rest.len());
            out.push(rest[..end].to_string());
            rest = &rest[end..];
        }
    }
}

use crate::PI_LIT;

/// The first `max - 1` characters of an edit (`GetWindowTextA(edit, buf,
/// max)`).
fn edit_text(s: &str, max: usize) -> &str {
    let n = s.char_indices().nth(max - 1).map_or(s.len(), |(i, _)| i);
    &s[..n]
}

/// `atof` of the edit text: the longest leading decimal number, else 0.
fn atof(s: &str, max: usize) -> f64 {
    let s = edit_text(s, max).trim_start();
    (1..=s.len())
        .rev()
        .filter(|&n| s.is_char_boundary(n))
        .find_map(|n| s[..n].parse::<f64>().ok())
        .unwrap_or(0.0)
}

/// `atol` of the edit text.
fn atol(s: &str, max: usize) -> i64 {
    let s = edit_text(s, max).trim_start();
    (1..=s.len())
        .rev()
        .filter(|&n| s.is_char_boundary(n))
        .find_map(|n| s[..n].parse::<i64>().ok())
        .unwrap_or(0)
}

/// A morph-panel lane: 0 eyebrow, 1 eye, 2 lip, 3 other.
fn lane_of(s: &str) -> Result<u8, String> {
    s.parse()
        .ok()
        .filter(|&l| l < 4)
        .ok_or_else(|| format!("bad lane {s}"))
}

fn e(e: Error) -> String {
    e.to_string()
}

const SCRIPT_CENTER: (i32, i32) = (1265, 515);

/// A document-only replay and the application's live editor share the command handlers.
pub trait Host: BorrowMut<Document> {
    /// mmconfig.ini の表示言語。文書だけの実行は日本語で起動する。
    fn english(&self) -> bool {
        false
    }

    /// 編集中の情報表示。文書だけの実行ではダイアログを出さず、数値を補正する。
    fn dialog_message(&mut self, _caption: &str, _text: &str) -> Result<(), String> {
        Ok(())
    }

    /// The window disables frame controls from play until stop.
    fn playing(&self) -> bool {
        false
    }

    /// Win32 points in the hidden script window, independent of the
    /// dimensions used to position media in a host's back buffer.
    fn drag_center(&self) -> (i32, i32) {
        SCRIPT_CENTER
    }

    fn apply_command(&mut self, cmd: Command) -> Result<(), String> {
        self.borrow_mut().apply(cmd).map_err(e)
    }

    fn load(
        &mut self,
        _path: &str,
        data: &[u8],
        read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(), String> {
        self.borrow_mut().load_scene(data, read).map_err(e)
    }

    fn advance(
        &mut self,
        frames: &mut FrameLoop,
        read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(), String> {
        let read = |p: &str| read(p).ok_or_else(|| format!("model file not found: {p}"));
        frames.pump(self.borrow_mut(), 1.0 / 30.0, read)
    }
}
impl Host for Document {
    fn drag_center(&self) -> (i32, i32) {
        self.edit.viewport.map_or(SCRIPT_CENTER, |v| {
            (
                v.hide_right.midpoint(v.hide_left),
                v.hide_top.midpoint(v.hide_bottom),
            )
        })
    }
}

impl Runner {
    /// The scene the application starts with.
    pub fn new() -> Runner {
        Runner::with_host(Document::startup())
    }
}

impl<H: Host> Runner<H> {
    pub fn with_host(host: H) -> Runner<H> {
        Runner {
            doc: host,
            out: BTreeMap::new(),
            shadow_range: None,
            gravity_open: false,
            paste_menu: PasteMenu::Mode,
            dialog: None,
            english: None,
            physics: None,
            physics_clip: physics_dialog::Clipboard::default(),
            frames: FrameLoop::default(),
        }
    }

    /// Runs one script line, then the two `FrameDriver` pumps of 1/30 s
    /// the C++ runner runs after every step ([`FrameLoop`]). `read` maps a
    /// load path as written to the file bytes. Returns the files a save
    /// wrote.
    pub fn run_line(
        &mut self,
        line: &str,
        read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<Vec<Saved>, String> {
        let saved = self.step(line, read)?;
        if !self.modal() && !words(line)?.first().is_none_or(|w| w.starts_with('#')) {
            self.pump(read)?;
        }
        Ok(saved)
    }

    /// The two `FrameDriver` pumps of 1/30 s that follow every step, for a
    /// caller that edited [`Runner::doc`] itself.
    pub fn pump(&mut self, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> Result<(), String> {
        for _ in 0..2 {
            self.frame(read)?;
        }
        Ok(())
    }

    pub fn frame(&mut self, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> Result<(), String> {
        let playing = self.doc.playing();
        self.doc.advance(&mut self.frames, read)?;
        if playing && !self.doc.playing() {
            self.playback_stopped();
        }
        Ok(())
    }

    /// ホストの明示停止と再生終端の自動停止に共通する復元。
    pub fn playback_stopped(&mut self) {
        self.paste_menu = PasteMenu::Stopped;
    }

    /// ドロップやコンボ選択でクリップボードの対象が変わったときのメニュー。
    pub fn model_selection_changed(&mut self) {
        self.paste_menu = PasteMenu::Mode;
        if let Some(d) = &mut self.english {
            d.retarget(self.doc.borrow());
        }
    }

    /// 読み込み先の RefreshSelfShadowPanel が以前の範囲入力を置き換える。
    pub fn project_loaded(&mut self) {
        self.model_selection_changed();
        self.shadow_range = None;
    }

    pub fn model_dialog_open(&self) -> bool {
        !self.modal() && (self.english.is_some() || self.physics.is_some())
    }

    /// 物理モデルの編集中だけ再生ボタン (408) が無効になる。
    pub fn physics_dialog_open(&self) -> bool {
        self.physics.is_some()
    }

    fn reset_dialogs(&mut self) {
        self.model_selection_changed();
        self.physics = None;
        self.english = None;
        self.gravity_open = false;
        self.shadow_range = None;
        self.doc.borrow_mut().edit.physics_scratch = None;
    }

    pub fn modal(&self) -> bool {
        self.dialog.is_some()
    }

    /// EnabledControl in script_mode.cpp, before clicking or editing.
    fn frame_control(&self, id: u16, enabled: bool) -> Result<(), String> {
        if self.doc.playing() || !enabled {
            return Err(format!("control {id} is disabled"));
        }
        Ok(())
    }

    pub fn step(
        &mut self,
        line: &str,
        read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<Vec<Saved>, String> {
        self.doc.borrow_mut().edit.reported = None;
        let w = words(line)?;
        if w.is_empty() || w[0].starts_with('#') {
            return Ok(Vec::new());
        }
        let w: Vec<&str> = w.iter().map(String::as_str).collect();
        self.check_controls(&w)?;
        let mut load = |p: &str| -> Result<Vec<u8>, String> {
            match p.strip_prefix("out/") {
                Some(name) => self.out.get(name).cloned().or_else(|| read(p)),
                None => read(p),
            }
            .ok_or_else(|| format!("input file not found: {p}"))
        };
        let cmd = match w.as_slice() {
            ["new"] => {
                self.reset_dialogs();
                Command::NewScene
            }
            ["load", "pmm", p] => {
                let data = load(p)?;
                // ファイルを開くと編集対象だけ切り替わる。新規作成と違い、既に
                // 開いているモデル編集ウィンドウの入力は閉じる操作まで保持する。
                let scratch = self.doc.borrow_mut().edit.physics_scratch.take();
                let loaded = self.doc.load(p, &data, read);
                self.doc.borrow_mut().edit.physics_scratch = scratch;
                loaded?;
                self.project_loaded();
                return Ok(Vec::new());
            }
            ["save", "pmm", name] => {
                let bytes = self.doc.borrow().save().map_err(e)?;
                return Ok(self.saved(name, bytes));
            }
            ["select", "camera"] => Command::SelectCameraMode,
            ["frame", f] => {
                self.frame_control(417, true)?;
                Command::SetFrame(atol(f, 8) as u32)
            }
            ["step", dir @ ("forward" | "back")] => {
                let forward = *dir == "forward";
                self.frame_control(if forward { 419 } else { 418 }, true)?;
                Command::StepFrame { forward }
            }
            // 位置と角度の欄はカメラとボーンで共用する。距離欄はカメラ操作時だけ読み取る。
            ["bone", what @ ("position" | "rotation"), x, y, z]
            | ["camera", what @ ("position" | "rotation"), x, y, z]
                if self.doc.borrow().selected_model().is_some() =>
            {
                let base = if *what == "position" { 0 } else { 3 };
                for (i, v) in [x, y, z].into_iter().enumerate() {
                    let cmd = Command::BoneReadoutEdit {
                        axis: base + i as u8,
                        value: atof(v, 100),
                    };
                    self.doc.apply_command(cmd)?;
                }
                return Ok(Vec::new());
            }
            ["bone", "position" | "rotation", ..] => return Err("no model selected".into()),
            ["camera", "distance", _] if !self.doc.borrow().camera_mode() => return Ok(Vec::new()),
            ["camera", "position", x, y, z] => {
                for (axis, v) in [x, y, z].into_iter().enumerate() {
                    let mut v = atof(v, 100);
                    if axis == 2 && self.doc.borrow().pmm.appearance.camera_parent_model >= 0 {
                        v = -v;
                    }
                    self.camera(|s| s[axis] = v as f32)?;
                }
                return Ok(Vec::new());
            }
            ["camera", "rotation", x, y, z] => {
                // `CommitEditControlTail`: pitch is the negated X.
                let x = atof(x, 100);
                self.camera(|s| s[6] = (-x * PI_LIT / 180.0) as f32)?;
                let y = atof(y, 100);
                self.camera(|s| s[7] = (y * PI_LIT / 180.0) as f32)?;
                let z = atof(z, 100);
                self.camera(|s| s[8] = (z * PI_LIT / 180.0) as f32)?;
                return Ok(Vec::new());
            }
            ["camera", "distance", d] => {
                let d = atof(d, 100);
                self.camera(|s| s[5] = (-d) as f32)?;
                return Ok(Vec::new());
            }
            ["camera", "fov", f] => {
                let f = atol(f, 8) as f32;
                let p = &self.doc.borrow().pmm;
                let mut position = [0.0; 3];
                position.copy_from_slice(&p.camera_state[..3]);
                let rotation = [p.camera_state[6], p.camera_state[7], p.camera_state[8]];
                Command::SetCamera {
                    position,
                    rotation,
                    distance: p.camera_state[5],
                    fov: f,
                    perspective: p.camera_perspective != 0,
                }
            }
            ["light", "color", r, g, b] => {
                for (i, v) in [r, g, b].into_iter().enumerate() {
                    let v = (atol(v, 8) as f64 * 0.00390625) as f32;
                    self.light(|l| l[i] = v)?;
                }
                return Ok(Vec::new());
            }
            ["light", "direction", x, y, z] => {
                for (i, v) in [x, y, z].into_iter().enumerate() {
                    let v = atof(v, 8) as f32;
                    self.light(|l| l[3 + i] = v)?;
                }
                return Ok(Vec::new());
            }
            ["shadow", "mode", m] => Command::SetSelfShadow {
                mode: match *m {
                    "0" => 0,
                    "1" => 1,
                    "2" => 2,
                    _ => return Err("the self-shadow mode is 0, 1, or 2".into()),
                },
                distance: self.doc.borrow().pmm.physics_interval,
            },
            ["shadow", "range", v] => {
                self.shadow_range = Some(v.to_string());
                Command::SetSelfShadow {
                    mode: self.doc.borrow().edit.self_shadow_mode,
                    distance: ((10000.0 - atof(v, 8)) / 100000.0) as f32,
                }
            }
            ["register", "camera"] => Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]),
            ["register", "light"] => Command::RegisterGlobalKeys(vec![GlobalTrack::Light]),
            ["register", "shadow"] => {
                // 565 は入力欄を 7 バイトまで読み直し、float に丸めて使う。
                let current = self.doc.borrow().pmm.physics_interval;
                let text = self.shadow_range.as_deref().filter(|v| {
                    // 停止、モデル読込、貼り付けでキーから復元された値を
                    // 以前の編集文字列で上書きしない。
                    ((10000.0 - atof(v, 8)) / 100000.0) as f32 == current
                });
                let v = match text {
                    Some(input) => atof(input, 8) as f32,
                    None => {
                        // RefreshSelfShadowPanel は小数部が +0.5 以上のときだけ切り上げる。
                        let raw = 10000.0 - f64::from(current) * 100000.0;
                        let range = raw as i32;
                        let add = raw - f64::from(range) >= 0.5;
                        let text = range.saturating_add(i32::from(add)).to_string();
                        atof(&text, 8) as f32
                    }
                };
                let distance = ((10000.0 - f64::from(v)) / 100000.0) as f32;
                let mode = self.doc.borrow().edit.self_shadow_mode;
                self.doc
                    .apply_command(Command::SetSelfShadow { mode, distance })?;
                Command::RegisterGlobalKeys(vec![GlobalTrack::SelfShadow])
            }
            ["gravity", "open"] => {
                self.gravity_open = true;
                return Ok(Vec::new());
            }
            ["gravity", "magnitude", m] => {
                self.gravity_dialog()?;
                Command::SetGravityChannel(0, atof(m, 256) as f32)
            }
            ["gravity", "direction", x, y, z] => {
                self.gravity_dialog()?;
                for (i, v) in [x, y, z].into_iter().enumerate() {
                    let v = atof(v, 256) as f32;
                    self.doc
                        .apply_command(Command::SetGravityChannel(1 + i as u8, v))?;
                }
                return Ok(Vec::new());
            }
            ["register", "gravity"] => {
                self.gravity_dialog()?;
                Command::RegisterGlobalKeys(vec![GlobalTrack::Gravity])
            }
            ["gravity", "close"] => {
                self.gravity_dialog()?;
                self.gravity_open = false;
                Command::CloseGravityDialog
            }
            ["select", "all", what] => Command::SelectAll(match *what {
                "bone" => SelectAll::Bone,
                "display" => SelectAll::Display,
                "morph" => SelectAll::Morph,
                "camera" => SelectAll::Camera,
                "light" => SelectAll::Light,
                "shadow" => SelectAll::SelfShadow,
                "gravity" => SelectAll::Gravity,
                "accessory" => SelectAll::Accessory,
                _ => return Err("unknown select all".into()),
            }),
            ["save", "vmd", name] => {
                let model = self.doc.borrow().selected_model();
                let bytes = crate::vmd_save::save(&self.doc.borrow().pmm, model);
                return Ok(self.saved(name, bytes));
            }
            ["save", "vpd", name] => {
                let bytes = self.doc.borrow_mut().save_pose().map_err(e)?;
                return Ok(self.saved(name, bytes));
            }
            ["save", "pmd", name] => {
                // The C++ runner answers the save dialog with `.\<name>`
                // (script3/README.md, "Saved PMDs").
                let bytes = self
                    .doc
                    .borrow_mut()
                    .save_pmd(&format!(".\\{name}"))
                    .map_err(e)?;
                return Ok(self.saved(name, bytes));
            }
            ["load", "vpd", p] => Command::LoadPose(load(p)?),
            ["select", "model", name] => self.model_combo(name)?,
            ["load", "model", p] => Command::LoadModel {
                path: p.to_string(),
                data: load(p)?,
            },
            ["select", "bone", name] => {
                // `SelectDisplayBone`: that bone only.
                let doc = self.doc.borrow();
                let i = doc.active().ok_or("no model is selected (select model)")?;
                let b = doc.pmm.models[i]
                    .bone_names
                    .iter()
                    .enumerate()
                    .position(|(j, n)| {
                        n.text == *name
                            || match &doc.models[i] {
                                crate::ModelFile::Pmx(p) => {
                                    p.bones.get(j).is_some_and(|b| b.name_en.text == *name)
                                }
                                crate::ModelFile::Pmd(p) => p
                                    .extension
                                    .as_ref()
                                    .and_then(|e| e.english.as_ref())
                                    .and_then(|e| e.bone_names.get(j))
                                    .is_some_and(|b| b.text == *name),
                                crate::ModelFile::Missing => false,
                            }
                    })
                    .ok_or_else(|| format!("the selected model has no bone \"{name}\""))?;
                Command::SelectBones(vec![b as u32])
            }
            ["register", "bone"] if self.doc.borrow().active().is_none() => {
                return Ok(Vec::new());
            }
            ["register", "bone"] => Command::RegisterBoneKeys,
            ["register", "display"] => Command::RegisterDisplayKey,
            ["load", "accessory", p] if p.contains(".vac") && p.contains('\\') => {
                // `LoadAccessoryObject` looks for the mesh next to the `.vac`.
                let vac = load(p)?;
                let name = mds_formats::text::decode_sjis(&crate::vac_mesh_name(&vac));
                let dir = p.rsplit_once('\\').map_or("", |(d, _)| d);
                let mesh_path = format!("{dir}\\{name}");
                Command::LoadVac {
                    path: p.to_string(),
                    // VAC は既に読めた。参照先の欠損は空の X ファイルと同じ
                    // 読み込み失敗として扱い、入力 VAC の欠損とは区別する。
                    mesh: load(&mesh_path).unwrap_or_default(),
                    vac,
                    mesh_path,
                }
            }
            ["load", "accessory", p] => Command::LoadAccessory {
                path: p.to_string(),
                data: load(p)?,
            },
            ["load", "wav", p] => Command::LoadWave {
                path: p.to_string(),
                data: load(p)?,
            },
            ["select", "accessory", name] => {
                let a = self
                    .doc
                    .borrow()
                    .pmm
                    .accessories
                    .iter()
                    .find(|a| a.list_name.text.eq_ignore_ascii_case(name))
                    .ok_or_else(|| missing_item(471, name))?;
                Command::SelectAccessory(a.slot)
            }
            ["accessory", what @ ("position" | "rotation"), x, y, z] => {
                let base = if *what == "position" { 0 } else { 3 };
                for (i, v) in [x, y, z].into_iter().enumerate() {
                    let cmd = Command::AccessoryEdit {
                        field: base + i as u8,
                        value: atof(v, 8),
                    };
                    self.doc.apply_command(cmd)?;
                }
                return Ok(Vec::new());
            }
            ["accessory", "scale", v] => Command::AccessoryEdit {
                field: 6,
                value: atof(v, 8),
            },
            ["accessory", "opacity", v] => Command::AccessoryEdit {
                field: 7,
                value: atof(v, 8),
            },
            ["accessory", "parent", model, bone] => {
                let slot = if *model == "ground" {
                    None
                } else {
                    let m = self
                        .doc
                        .borrow()
                        .pmm
                        .models
                        .iter()
                        .find(|m| m.name.text.eq_ignore_ascii_case(model))
                        .ok_or_else(|| missing_item(474, model))?;
                    Some(m.slot)
                };
                self.doc
                    .apply_command(Command::SetAccessoryParentModel(slot))?;
                if *bone == "-" {
                    return Ok(Vec::new());
                }
                // 親モデル欄 474 はアクセサリがなくても存在する。ボーン欄 475 は
                // 選択中のアクセサリがあるときだけ SyncAccessoryEditPanel が埋める。
                let pmm = &self.doc.borrow().pmm;
                let m = slot
                    .filter(|_| {
                        pmm.accessories
                            .iter()
                            .any(|a| a.slot == pmm.selected_accessory_slot)
                    })
                    .and_then(|s| pmm.models.iter().find(|m| m.slot == s))
                    .ok_or_else(|| missing_item(475, bone))?;
                let b = m
                    .bone_names
                    .iter()
                    .position(|n| n.text == *bone)
                    .ok_or_else(|| missing_item(475, bone))?;
                Command::SetAccessoryParentBone(b as u32)
            }
            ["register", "accessory"] => {
                let pmm = &self.doc.borrow().pmm;
                let slot = pmm.selected_accessory_slot;
                if !pmm.accessories.iter().any(|a| a.slot == slot) {
                    return Ok(Vec::new());
                }
                Command::RegisterGlobalKeys(vec![GlobalTrack::Accessory(slot)])
            }
            ["select", "morph", lane, name] => {
                let lane = lane_of(lane)?;
                Command::SelectMorphLane {
                    lane,
                    morph: self.lane_morph(lane, name)?,
                }
            }
            ["morph", lane, v] => {
                // Edits 506/511/516/521 (`CommitEditControl`): the lane's
                // selected morph, if any.
                let lane = lane_of(lane)?;
                let m = self
                    .doc
                    .borrow()
                    .selected_model()
                    .ok_or("no model selected")?;
                let morph = m.selection.selected_morphs[usize::from(lane)];
                if morph < 0 {
                    return Ok(Vec::new());
                }
                Command::SetMorph {
                    morph: morph as u32,
                    value: atof(v, 8) as f32,
                }
            }
            ["register", "morph", lane] => {
                let lane = lane_of(lane)?;
                let m = self
                    .doc
                    .borrow()
                    .selected_model()
                    .ok_or("no model selected")?;
                Command::RegisterMorphKey(m.selection.selected_morphs[usize::from(lane)])
            }
            ["load", "vmd", p] => Command::LoadMotion(load(p)?),
            ["copy"] => Command::Copy,
            ["paste"] | ["paste", "reverse"] => {
                let (cmd, control) = if w.len() == 1 {
                    (Command::Paste, 421)
                } else {
                    (Command::PasteMirrored, 422)
                };
                if self.doc.borrow().paste_runs(&cmd) == Some(false) {
                    return Err(format!("control {control} is disabled"));
                }
                cmd
            }
            ["paste", "different"] => Command::PasteToSelectedBone,
            ["delete"] => Command::DeleteSelectedKeys,
            ["line", op, track] => Command::FrameLine {
                morph: match *track {
                    "bone" => false,
                    "morph" => true,
                    _ => return Err("unknown line".into()),
                },
                insert: match *op {
                    "insert" => true,
                    "delete" => false,
                    _ => return Err("unknown line".into()),
                },
            },
            ["bias", x, y, z] => Command::CenterPositionBias([x, y, z].map(|v| atof(v, 20) as f32)),
            ["delete", "unused"] => Command::RemoveUnusedKeys,
            ["shift", "lip", n] => Command::ShiftLipFrames(atol(n, 20) as i32),
            ["delete", "lip"] => Command::DeleteLipFrames,
            ["delete", "eye"] => Command::DeleteEyeFrames,
            ["delete", "eyebrow"] => Command::DeleteEyebrowFrames,
            ["register", "blink", start, end] => Command::RegisterBlinks {
                start: atol(start, 20) as i32,
                end: atol(end, 20) as i32,
            },
            ["register", "all", "morph"] => Command::RegisterAllMorphFrames,
            ["reset", "morphs"] => Command::ResetMorphs,
            ["multiply", "camera", v @ ..] if v.len() == 16 => {
                let mut p = mds_ops::CameraScale::default();
                for (i, pair) in v.chunks(2).enumerate() {
                    p.scale[i] = atof(pair[0], 20) as f32;
                    p.add[i] = atof(pair[1], 20) as f32;
                }
                Command::MultiplyCamera(p)
            }
            ["multiply", "bone", v @ ..] if v.len() == 12 => {
                let mut p = mds_ops::BoneScale::default();
                for (i, pair) in v.chunks(2).enumerate() {
                    p.scale[i] = atof(pair[0], 20) as f32;
                    p.add[i] = atof(pair[1], 20) as f32;
                }
                Command::MultiplyBone(p)
            }
            ["multiply", "morph", scale, add] => Command::MultiplyMorph {
                scale: atof(scale, 20) as f32,
                add: atof(add, 20) as f32,
            },
            ["physics", "frames", on @ ("on" | "off")] => Command::SetKeyPhysics {
                disabled: *on == "off",
            },
            ["scale", "range", from, to, rate, bone, morph, display] => {
                self.frame_control(424, self.doc.borrow().selected_model().is_some())?;
                let check = |w: &str| match w {
                    "on" => Ok(true),
                    "off" => Ok(false),
                    _ => Err(format!("bad check box {w}")),
                };
                let p = mds_ops::RangeScale {
                    start: atol(from, 8) as i32,
                    end: atol(to, 8) as i32,
                    scale: atof(rate, 8),
                    bones: check(bone)?,
                    morphs: check(morph)?,
                    display: check(display)?,
                };
                if p.validate().is_err() {
                    return Ok(Vec::new());
                }
                Command::ScaleFrames(p)
            }
            ["camera", "reference", m] => {
                let mode = lane_of(m)?;
                if mode > 2 {
                    return Err("the camera reference is 0, 1, or 2".into());
                }
                Command::SetCameraReference(mode)
            }
            ["delete", "model"] => {
                if self.english.is_some() {
                    return Err("the handler asked no question (no model in the combo, or a dialog is open)".into());
                }
                let m = self
                    .doc
                    .borrow()
                    .selected_model()
                    .ok_or("no model selected")?;
                let slot = m.slot;
                if self.physics.take().is_some() {
                    self.doc.borrow_mut().edit.physics_scratch = None;
                }
                Command::DeleteModel(slot)
            }
            ["drag", start, frames] => {
                Command::MoveSelectedKeys(drag::distance(self.doc.borrow(), start, frames)?)
            }
            ["load", "lip", "sync", p] => {
                let data = load(p)?;
                return self.lip_sync(p, &data, false);
            }
            ["drop", p] if p.to_ascii_lowercase().ends_with(".vsq") => {
                let data = load(p)?;
                return self.lip_sync(p, &data, true);
            }
            [action @ ("undo" | "redo")] => {
                let (cmd, control) = if *action == "undo" {
                    (Command::UndoButton, 400)
                } else {
                    (Command::RedoButton, 401)
                };
                self.frame_control(control, self.doc.borrow().history_enabled(&cmd))?;
                cmd
            }
            ["physics", "model", "open"] => {
                if self.physics.is_none() {
                    if self.doc.borrow().camera_mode() {
                        return Err("the physics model dialog did not open (camera mode?)".into());
                    }
                    self.physics = Some(PhysicsDialog::open(self.doc.borrow_mut())?);
                }
                return Ok(Vec::new());
            }
            ["english", "open"] => {
                if self.english.is_none() {
                    if self.doc.borrow().camera_mode() {
                        return Err("the English name dialog did not open (camera mode?)".into());
                    }
                    self.english = Some(EnglishDialog::open(self.doc.borrow_mut())?);
                }
                return Ok(Vec::new());
            }
            ["model", which @ ("draw" | "calc"), "order", "open"] => {
                let calc = *which == "calc";
                if self.doc.borrow().pmm.models.is_empty() {
                    let id = if calc { 289 } else { 288 };
                    return Err(format!("menu item {id} is disabled"));
                }
                return self.open(|doc| Ok(Dialog::ModelOrder(ModelOrderDialog::open(doc, calc))));
            }
            ["accessory", "order", "open"] => {
                if self.doc.borrow().pmm.accessories.is_empty() {
                    return Err("menu item 249 is disabled".into());
                }
                return self
                    .open(|doc| Ok(Dialog::AccessoryOrder(AccessoryOrderDialog::open(doc))));
            }
            ["outside", "parent", "open"] => {
                return self.open(|doc| Ok(Dialog::OutsideParent(OutsideParentDialog::open(doc)?)));
            }
            ["dialog", rest @ ..] => {
                self.dialog_step(rest)?;
                return Ok(Vec::new());
            }
            ["view", "drag", button, modifier, dx, dy] => {
                let button = match *button {
                    "right" => DragButton::Right,
                    "middle" => DragButton::Middle,
                    _ => return Err(format!("bad view drag button {button}")),
                };
                let modifiers = match *modifier {
                    "shift" | "ctrl" | "none" => Modifiers {
                        shift: *modifier == "shift",
                        ctrl: *modifier == "ctrl",
                    },
                    _ => return Err(format!("bad view drag modifier {modifier}")),
                };
                let pixels = |v: &str| v.parse::<i32>().map_err(|_| format!("bad pixel delta {v}"));
                let (x, y) = self.doc.drag_center();
                let (dx, dy) = (drag_delta(x, pixels(dx)?), drag_delta(y, pixels(dy)?));
                // ViewDrag advances one frame each on press, hold and release.
                self.frame(read)?;
                if let Some(cmd) = self
                    .doc
                    .borrow()
                    .viewport_drag(button, dx, dy, modifiers, false)
                {
                    self.doc.apply_command(cmd)?;
                }
                self.pump(read)?;
                return Ok(Vec::new());
            }
            ["physics", "drag", what, axis, modifier, dy] => {
                let Some(d) = self.physics.as_mut() else {
                    return Err("the physics model dialog is not open (physics model open)".into());
                };
                if self.doc.borrow().camera_mode() {
                    return Err("no model is selected (select model)".into());
                }
                let axis = match *axis {
                    "x" => 0,
                    "y" => 1,
                    "z" => 2,
                    _ => return Err(format!("bad axis {axis}")),
                };
                let field = match (*what, *modifier) {
                    ("rotate", _) => PhysicsField::Rotation,
                    ("move", "shift") => PhysicsField::Size,
                    ("move", _) => PhysicsField::Position,
                    _ => return Err(format!("bad drag {what}")),
                };
                d.drag(self.doc.borrow_mut(), field, axis, atol(dy, 20) as i32)?;
                return Ok(Vec::new());
            }
            ["load", "background", what @ ("movie" | "picture"), p] => {
                let (path, data) = (p.to_string(), load(p)?);
                match *what {
                    "movie" => Command::LoadBackgroundMovie { path, data },
                    _ => Command::LoadBackgroundPicture { path, data },
                }
            }
            ["toggle", "background", "movie"] => {
                Command::ShowBackgroundMovie(self.doc.borrow().pmm.avi.enabled == 0)
            }
            ["toggle", "background", "picture"] => {
                Command::ShowBackgroundPicture(self.doc.borrow().pmm.picture.enabled == 0)
            }
            ["toggle", "black", "background"] => Command::SetViewOption {
                option: ViewOption::BlackBackground,
                on: self.doc.borrow().pmm.appearance.black_background == 0,
            },
            // The refusal is a box; no file is written.
            ["save", "pmd", "refused", name] => {
                if self.doc.borrow().active().is_none() {
                    return Err("the handler showed no box".into());
                }
                return match self.doc.borrow_mut().save_pmd(&format!(".\\{name}")) {
                    Err(_) => Ok(Vec::new()),
                    Ok(_) => Err(format!("{name} was saved, not refused")),
                };
            }
            // Menu 261: the dialog's edit `708 + slot` set, then OK
            // (`CollectToonFileNames`, `enhance_model_io.cpp` 57-95). The
            // texture has to load from the model directory, which
            // `pmd_load.cpp` cuts after the last backslash of the path, or
            // after its first character.
            ["toon", slot, name] => {
                let slot: usize = slot
                    .parse()
                    .ok()
                    .filter(|s| (1..=10).contains(s))
                    .ok_or("the toon slot is 1..10")?;
                let path = &self
                    .doc
                    .borrow()
                    .selected_model()
                    .ok_or("the handler did not open its dialog")?
                    .path
                    .text;
                let dir = match path.rfind('\\') {
                    Some(i) => &path[..=i],
                    None => path.get(..1).unwrap_or(""),
                };
                let file = format!("{dir}{name}");
                if load(&file).is_err() {
                    return Err(if self.doc.english() {
                        format!("message box: toon texture: Cannot find '{name}'.\n\nPlease put '{name}' in the same folder as model file (*.pmd).")
                    } else {
                        format!("message box: トゥーンテクスチャ: ﾃｸｽﾁｬﾌｧｲﾙ：{name}が見つかりません。\n\n{name}をﾓﾃﾞﾙﾌｧｲﾙ(*.pmd)と同じフォルダ内に置いて下さい。")
                    });
                }
                let names = (1..=10)
                    .map(|i| match i == slot {
                        true => name.to_string(),
                        false => format!("toon{i:02}.bmp"),
                    })
                    .collect();
                Command::SetToonFileNames(names)
            }
            _ => return Err("not ported".into()),
        };
        self.doc.apply_command(cmd)?;
        match w.as_slice() {
            ["copy"] => self.paste_menu = PasteMenu::Copied,
            // 同じ番号を再指定したときも RefreshSelfShadowPanel が編集欄を更新する。
            ["frame" | "step", _] => self.shadow_range = None,
            ["select", "camera"] | ["select" | "load", "model", _] | ["delete", "model"] => {
                self.model_selection_changed();
            }
            _ => {}
        }
        Ok(Vec::new())
    }

    /// `ModelessDialog` in script_mode.cpp permits opening both windows, but
    /// needs an unambiguous destination for each `dialog` command.
    fn dialog_step(&mut self, rest: &[&str]) -> Result<(), String> {
        if !self.modal() {
            match (self.english.is_some(), self.physics.is_some()) {
                (true, true) => {
                    return Err(
                        "both the English name and the physics model dialogs are open".into(),
                    )
                }
                (false, false) => {
                    return Err("no dialog is open (english open, physics model open)".into())
                }
                _ => {}
            }
        }
        // DialogClose はボタンがなくても IDOK/IDCANCEL を直接送る。
        // DialogClick は GetDlgItem で確認した後に同じ通知を送る。
        let input = DialogInput::parse(rest)?;
        if !input.id_text.is_empty() {
            let id = input.id;
            let exists = match &self.dialog {
                Some(Dialog::ModelOrder(_)) => matches!(id, 2 | 628 | 630..=633),
                Some(Dialog::AccessoryOrder(_)) => matches!(id, 2 | 628..=633 | 635 | 650),
                Some(Dialog::OutsideParent(_)) => {
                    matches!(id, 630 | 632 | 669..=671 | 673 | 677 | 686..=693)
                }
                None if self.english.is_some() => matches!(id, 1 | 667..=680),
                None => matches!(id, 1 | 2 | 685..=801),
            };
            if !exists {
                return Err(format!("the dialog has no control {}", input.id_text));
            }
        }
        if let Some(dialog) = &mut self.dialog {
            // ここで使うモーダルの OK は 632。IDOK では閉じない。
            if matches!(input.action, Action::Confirm) {
                return Err("the dialog is still open".into());
            }
            let closed = match dialog {
                Dialog::ModelOrder(d) => d.run(self.doc.borrow_mut(), input)?,
                Dialog::AccessoryOrder(d) => d.run(self.doc.borrow_mut(), input)?,
                Dialog::OutsideParent(d) => d.run(&mut self.doc, input)?,
            };
            if closed {
                self.dialog = None;
            }
            return Ok(());
        }
        if let Some(d) = &mut self.english {
            if d.run(self.doc.borrow_mut(), input)? {
                self.english = None;
            }
        } else if let Some(d) = &mut self.physics {
            if d.run(&mut self.doc, input, &mut self.physics_clip)? {
                self.physics = None;
            }
        }
        Ok(())
    }

    fn open(
        &mut self,
        open: impl FnOnce(&mut Document) -> Result<Dialog, String>,
    ) -> Result<Vec<Saved>, String> {
        if self.dialog.is_some() {
            return Err("a dialog is open".into());
        }
        self.dialog = Some(open(self.doc.borrow_mut())?);
        Ok(Vec::new())
    }

    /// The morph that `CB_FINDSTRINGEXACT` picks in a lane's combo (the
    /// morphs of panel `lane + 1`, case-insensitive), then the first morph
    /// of that name, as `MorphRowSelect` matches it.
    fn lane_morph(&self, lane: u8, name: &str) -> Result<u32, String> {
        let i = self.doc.borrow().active().ok_or("no model selected")?;
        let names = &self.doc.borrow().pmm.models[i].morph_names;
        let panels: Vec<u8> = match &self.doc.borrow().models[i] {
            crate::ModelFile::Pmx(p) => p.morphs.iter().map(|m| m.panel).collect(),
            crate::ModelFile::Pmd(p) => p.morphs.iter().map(|m| m.panel).collect(),
            crate::ModelFile::Missing => return Err("the model file is missing".into()),
        };
        let item = names
            .iter()
            .zip(&panels)
            .find(|(n, &p)| p == lane + 1 && n.text.eq_ignore_ascii_case(name))
            .ok_or_else(|| missing_item(504 + 5 * u16::from(lane), name))?;
        let first = names.iter().position(|n| n.raw == item.0.raw).unwrap_or(0);
        Ok(first as u32)
    }

    fn gravity_dialog(&self) -> Result<(), String> {
        if self.gravity_open {
            Ok(())
        } else {
            Err("the gravity dialog is not open (gravity open)".into())
        }
    }

    /// One commit of a camera readout edit (`CommitEditControlTail`, VA
    /// 0x0044BEF0): the other values stay.
    fn camera(&mut self, f: impl FnOnce(&mut [f32; 9])) -> Result<(), String> {
        let p = &self.doc.borrow().pmm;
        let mut s = p.camera_state;
        f(&mut s);
        let cmd = Command::SetCamera {
            position: [s[0], s[1], s[2]],
            rotation: [s[6], s[7], s[8]],
            distance: s[5],
            fov: p.settings.camera_fov,
            perspective: p.camera_perspective != 0,
        };
        self.doc.borrow_mut().pmm.camera_state[3..5].copy_from_slice(&s[3..5]);
        self.doc.apply_command(cmd)
    }

    /// One commit of a light edit (`CommitEditControl`, VA 0x00463640).
    fn light(&mut self, f: impl FnOnce(&mut [f32; 6])) -> Result<(), String> {
        let mut l = self.doc.borrow().pmm.light_state;
        f(&mut l);
        let cmd = Command::SetLight {
            color: [l[0], l[1], l[2]],
            direction: [l[3], l[4], l[5]],
        };
        self.doc.apply_command(cmd)
    }

    /// `LoadVsqFile`, and the `.txt` it writes beside the VSQ (`L"wt"`:
    /// CRLF lines), named after the VSQ. The refusal of a drop in camera
    /// mode is an info box, not a failed step.
    fn lip_sync(&mut self, path: &str, vsq: &[u8], dropped: bool) -> Result<Vec<Saved>, String> {
        let run = match self.doc.borrow_mut().lip_sync(vsq, dropped) {
            Err(Error::NotApplicable(_)) if dropped && self.doc.borrow().camera_mode() => {
                return Ok(Vec::new());
            }
            r => r.map_err(e)?,
        };
        let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
        let txt = mds_vsq::txt_path(name).ok_or("a VSQ path without .vsq")?;
        let mut bytes = Vec::with_capacity(run.txt.len());
        for &b in &run.txt {
            if b == b'\n' {
                bytes.push(b'\r');
            }
            bytes.push(b);
        }
        Ok(self.saved(&txt, bytes))
    }

    fn saved(&mut self, name: &str, bytes: Vec<u8>) -> Vec<Saved> {
        self.out.insert(name.to_string(), bytes.clone());
        vec![Saved {
            name: name.to_string(),
            bytes,
        }]
    }
}
