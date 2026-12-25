//! `window.set` and `app.set`: how the window looks to the person. `project.get` tells how it
//! does.

use super::super::edit::warning;
use super::super::handles::fail;
use super::super::lines::{needs, one_track};
use super::super::sight::Sight;
use super::{alone, refused, Alone, Fail, Op, Stage, When};
use crate::editor::Editor;
use crate::ui::timeline::{self, active, bone_groups, camera_mode, facial, Panel, MORPHS};
use crate::ui::view::{self, Sidebar, ViewOptions};
use crate::ui::{file, help, viewport};
use mds_agent::args;
use mds_agent::args::{Arg, Int, Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{Frame, Model, Track};
use mds_doc::{Command, Document};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[alone::<WindowSet>(), alone::<AppSet>()];

args! {
    /// 右の操作パネルの開閉。true で開く
    pub struct PanelStates {
        /// カメラ
        camera: Option<bool>,
        /// 照明
        light: Option<bool>,
        /// アクセサリ
        accessory: Option<bool>,
        /// ボーン
        bone: Option<bool>,
        /// 表情
        morph: Option<bool>,
        /// セルフ影
        self_shadow: Option<bool>,
    }
    /// タイムラインの枠 1 つの開閉
    pub struct GroupState where [Rule::AnyOf(&["expanded", "folded"])] {
        /// 枠のモデル
        model: Option<Model>,
        /// 枠の名前、"表情"、"#<番号>"。番号は project.get の gui.window.groups での順
        group: String,
        /// 名前の左の印。true が -。PMM に入る
        expanded: Option<bool>,
        /// 名前の前の三角。true で行を隠す
        folded: Option<bool>,
    }
    /// タイムラインの左上に出す所
    pub struct TimelineScroll where [Rule::AnyOf(&["track", "first_frame"])] {
        /// 一番上に出す系列。いま行があるものだけ
        track: Option<Track>,
        /// track のモデル。画面に出ているものだけ
        model: Option<Model>,
        /// 一番左に出すフレーム
        first_frame: Option<Frame>,
    }
    /// 現在フレームか、出す所
    pub enum Scroll {
        "current_frame" => CurrentFrame,
        _ => To(TimelineScroll),
    }
    /// ギズモの座標系
    pub enum GizmoSpace {
        "local" => Local,
        "global" => Global,
        "accessory" => Accessory,
    }
    /// 人の画面の全画面、別窓、パネル、スクロール、ギズモの座標系を変える。開いている画面でだけ使える
    pub struct WindowSet {
        /// 全画面
        fullscreen: Option<bool>,
        /// 描画の部分を別窓に出す
        separate_window: Option<bool>,
        /// 別窓をほかの窓の前に置く
        on_top: Option<bool>,
        /// タイムラインの幅。窓の幅 - 5 まで。別窓か全画面の間は効かない
        sidebar_width: Option<Int<250, 16_384>>,
        /// 操作パネルの開閉
        panels: Option<PanelStates>,
        /// タイムラインの枠の開閉
        groups: Option<Vec<GroupState>>,
        /// タイムラインのスクロール
        scroll: Option<Scroll>,
        /// ギズモの座標系。accessory はカメラモードだけ
        gizmo_space: Option<GizmoSpace>,
    }
    /// 表示言語
    pub enum Language {
        "ja" => Ja,
        "en" => En,
    }
    /// 表示言語と、ファイル選択が前回のフォルダーから始まるかを変える。開いている画面でだけ使える
    pub struct AppSet {
        /// 表示言語
        language: Option<Language>,
        /// ファイル選択を前回のフォルダーから始める
        remember_folders: Option<bool>,
    }
}

const PANELS: [&str; 6] = [
    "camera",
    "light",
    "accessory",
    "bone",
    "morph",
    "self_shadow",
];
const SPACES: [&str; 3] = ["local", "global", "accessory"];

fn live_only(stage: &Stage) -> Result<(), Fail> {
    let message =
        "開いている画面でだけ使えます。mds-app --agent-listen の画面に --live で接続します";
    match stage.visitor {
        Some(_) => Ok(()),
        None => Err(fail(Code::LiveOnly, "", message)),
    }
}

pub fn state_types(types: &mut Types) {
    PanelStates::label(types);
    GroupState::label(types);
    types.insert("WindowState", "{fullscreen:bool, separate_window:bool, on_top:bool, sidebar_width:int, panels:PanelStates, groups:[GroupState], gizmo_space:local|global|accessory} — groups は表示中のモデルの分だけ".into());
}

/// `GuiState`.
pub fn gui_state(sight: &Sight, editor: &Editor, egui: &egui::Context) -> Value {
    let looks = Looks::of(editor, egui);
    json!({
        "window": looks.value(sight, egui),
        "app": {
            "language": if help::english(egui) { "en" } else { "ja" },
            "remember_folders": file::remembers(),
        },
    })
}

/// What `window.set` changes.
#[derive(Clone, PartialEq)]
struct Looks {
    view: ViewOptions,
    panel: Panel,
    /// The index of the gizmo space in [`SPACES`].
    space: u8,
    panels: [bool; 6],
}

/// The names and the flags of the groups of a model on the timeline, in their order, with what
/// [`Panel::folded`] calls each.
fn groups(doc: &Document, model: usize) -> Vec<(usize, String, Option<u8>)> {
    let bones = bone_groups(doc, model).into_iter().enumerate();
    let mut groups: Vec<_> = bones.map(|(g, (name, _, flag))| (g, name, flag)).collect();
    if !doc.pmm.models[model].morph_names.is_empty() {
        groups.push((MORPHS, "表情".into(), facial(doc, model).then_some(2)));
    }
    groups
}

impl Looks {
    fn of(editor: &Editor, egui: &egui::Context) -> Looks {
        let options = &editor.doc.pmm.settings.options;
        Looks {
            view: view::options(egui, editor),
            panel: timeline::panel_in(egui).unwrap_or_default(),
            space: viewport::state_in(egui).coordinate,
            panels: std::array::from_fn(|i| options[i + 1] != 0),
        }
    }

    fn value(&self, sight: &Sight, egui: &egui::Context) -> Value {
        let window = egui.content_rect().width() as i32;
        let width = (self.view.sidebar).map_or(250, |s| s.resized(window).min(window - 5));
        let panels = PANELS.iter().zip(self.panels);
        let panels: serde_json::Map<_, _> = panels
            .map(|(name, on)| (name.to_string(), on.into()))
            .collect();
        let groups = active(sight.doc()).map(|m| self.groups(sight, m));
        json!({
            "fullscreen": self.view.fullscreen,
            "separate_window": self.view.separate_window,
            "on_top": self.view.on_top,
            "sidebar_width": width,
            "panels": panels,
            "groups": groups.unwrap_or_default(),
            "gizmo_space": SPACES[usize::from(self.space).min(2)],
        })
    }

    fn groups(&self, sight: &Sight, model: usize) -> Vec<Value> {
        let m = &sight.doc().pmm.models[model];
        let all = groups(sight.doc(), model);
        let one = |(i, (g, name, flag)): (usize, &(usize, String, Option<u8>))| {
            let alone = all.iter().filter(|(_, other, _)| other == name).count() == 1;
            let named = alone && !name.starts_with('#') && !name.is_empty();
            let mut out = json!({
                "model": sight.model(model),
                "group": if named { name.clone() } else { format!("#{i}") },
                "folded": self.panel.folded.contains(&(m.slot, *g)),
            });
            if let Some(flag) = flag {
                let flag = m.selection.group_flags.get(usize::from(*flag));
                out["expanded"] = flag.is_some_and(|f| *f != 0).into();
            }
            out
        };
        all.iter().enumerate().map(one).collect()
    }
}

impl GroupState {
    /// The model, and the group in [`groups`] of it.
    fn find(&self, sight: &Sight) -> Result<(usize, usize, Option<u8>), Fail> {
        let model = sight.handles.find_model(sight.doc(), &self.model)?;
        let all = groups(sight.doc(), model);
        let number: Option<usize> = self.group.strip_prefix('#').and_then(|n| n.parse().ok());
        let named = |(i, (_, name, _)): &(usize, &(usize, String, Option<u8>))| match number {
            Some(number) => *i == number,
            None => *name == self.group,
        };
        let found: Vec<_> = all.iter().enumerate().filter(named).collect();
        let (code, message) = match found[..] {
            [(_, (g, _, flag))] => return Ok((model, *g, *flag)),
            [] => (Code::NotFound, "この枠はありません"),
            _ => (
                Code::Ambiguous,
                "同じ名前の枠が複数あります。番号で指します",
            ),
        };
        let mut e = fail(code, "group", message);
        let names = all.iter().enumerate();
        let names = names.map(|(i, (_, name, _))| match code {
            Code::NotFound => name.clone(),
            _ => format!("#{i}"),
        });
        *e = e.got(&json!(self.group)).candidates(names.take(20));
        Err(e)
    }
}

impl TimelineScroll {
    fn apply(&self, sight: &Sight, looks: &mut Looks) -> Result<Option<Value>, Fail> {
        let doc = sight.doc();
        if let Some(track) = &self.track {
            let shown = active(doc).map(|m| Model(sight.model(m)));
            let model = self.model.clone().or(shown);
            let line = one_track(sight, track, &model, "track")?;
            needs(&self.model, "model", [line].iter())?;
            if line.model.is_some() && line.model != active(doc) {
                let message =
                    "画面に出ているモデルではありません。先に selection.set の target で出します";
                return Err(fail(Code::BadArgs, "model", message));
            }
            let rows = |folded: &[_]| timeline::rows(doc, folded);
            let at = |rows: Vec<timeline::Row>| {
                rows.iter().position(|row| row.track() == Some(line.track))
            };
            let row = at(rows(&looks.panel.folded)).ok_or_else(|| {
                let message = match at(rows(&[])) {
                    Some(_) => "閉じている枠の中です。先に groups の folded:false で開きます",
                    None => "今のタイムラインに、この行はありません。場面の行はカメラモード、モデルの行はモデルモードで出ます",
                };
                fail(Code::BadArgs, "track", message)
            })?;
            looks.panel.scroll_to[1] = Some(row as f32 * timeline::ROW);
        }
        let Some(first) = self.first_frame else {
            return Ok(None);
        };
        looks.panel.scroll_to[0] = Some(first as f32 * timeline::CELL);
        let t = &doc.pmm.timeline;
        let last = t
            .last_registered_frame
            .max(t.play_stop_frame)
            .max(sight.frame() as i32);
        let far = i64::from(last) + timeline::BEYOND as i64 <= first;
        let message = "タイムラインはこのフレームまで伸びていないので、一番左には出ません";
        Ok(far.then(|| warning("NOT_EFFECTIVE", message, Some("scroll.first_frame".into()))))
    }
}

/// The fault `e` of the argument `at`.
fn within(at: String) -> impl FnOnce(Fail) -> Fail {
    move |mut e| {
        e.at = match e.at.as_str() {
            "" => at,
            inner => format!("{at}.{inner}"),
        };
        e
    }
}

impl Alone for WindowSet {
    const NAME: &'static str = "window.set";
    const RETURNS: &'static str = "{changed:bool, state:WindowState}";
    const WHEN: When = When::Always;
    const BESIDE_JOB: bool = true;
    fn outputs(types: &mut Types) {
        state_types(types);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        live_only(stage)?;
        let was = Looks::of(stage.editor, stage.egui);
        let mut looks = was.clone();
        let mut doc = stage.editor.doc.clone();
        let sight = Sight::new(&stage.editor.doc, &stage.handles);
        let v = &mut looks.view;
        v.fullscreen = self.fullscreen.unwrap_or(v.fullscreen);
        v.separate_window = self.separate_window.unwrap_or(v.separate_window);
        v.on_top = self.on_top.unwrap_or(v.on_top);
        if let Some(width) = self.sidebar_width {
            let window = stage.egui.content_rect().width() as i32;
            v.sidebar = Some(Sidebar::from_drag(width as i32, window));
            if v.fullscreen || v.separate_window {
                let message = "別窓か全画面の間は、この幅で出ません";
                let at = Some("sidebar_width".into());
                stage.warnings.push(warning("NOT_EFFECTIVE", message, at));
            }
        }
        if let Some(p) = &self.panels {
            let given = [
                p.camera,
                p.light,
                p.accessory,
                p.bone,
                p.morph,
                p.self_shadow,
            ];
            for (i, open) in given.into_iter().enumerate() {
                looks.panels[i] = open.unwrap_or(looks.panels[i]);
                doc.pmm.settings.options[i + 1] = u8::from(looks.panels[i]);
            }
        }
        for (i, state) in self.groups.iter().flatten().enumerate() {
            let at = || format!("groups[{i}]");
            let (model, group, flag) = state.find(&sight).map_err(within(at()))?;
            let m = &mut doc.pmm.models[model];
            if let Some(expanded) = state.expanded {
                let flag = flag.and_then(|n| m.selection.group_flags.get_mut(usize::from(n)));
                let flag = flag.ok_or_else(|| {
                    let message = "この枠には +/- の印がありません。行を隠すのは folded です";
                    fail(Code::NotFound, &format!("{}.expanded", at()), message)
                })?;
                *flag = u8::from(expanded);
            }
            if let Some(folded) = state.folded {
                looks.panel.folded.retain(|one| *one != (m.slot, group));
                looks.panel.folded.extend(folded.then_some((m.slot, group)));
            }
        }
        match &self.scroll {
            None => {}
            Some(Scroll::CurrentFrame) => looks.panel.scroll_to_current = true,
            Some(Scroll::To(to)) => {
                let warned = to
                    .apply(&sight, &mut looks)
                    .map_err(within("scroll".into()))?;
                stage.warnings.extend(warned);
            }
        }
        if let Some(space) = self.gizmo_space {
            if space == GizmoSpace::Accessory && !camera_mode(&doc) {
                let message = "accessory はカメラモードだけです";
                return Err(fail(Code::BadArgs, "gizmo_space", message));
            }
            looks.space = space as u8;
        }
        let shown = |doc: &Document| {
            let models = doc.pmm.models.iter();
            let flags = models.map(|m| m.selection.group_flags.clone());
            flags.collect::<Vec<_>>()
        };
        let changed = looks != was || shown(&doc) != shown(&stage.editor.doc);
        let state = looks.value(&Sight::new(&doc, &stage.handles), stage.egui);
        if !stage.is_dry() {
            for (i, open) in looks.panels.into_iter().enumerate() {
                if open != was.panels[i] {
                    let panel = i as u8 + 1;
                    let command = Command::SetPanelExpanded {
                        panel,
                        expanded: open,
                    };
                    stage.editor.apply(command).map_err(refused)?;
                }
            }
            for (m, new) in (stage.editor.doc.pmm.models.iter_mut()).zip(&doc.pmm.models) {
                (m.selection.group_flags).clone_from(&new.selection.group_flags);
            }
            view::with(stage.egui, |o| {
                o.separate_window = looks.view.separate_window;
                o.on_top = looks.view.on_top;
                o.sidebar = looks.view.sidebar;
            });
            if looks.view.fullscreen != was.view.fullscreen {
                view::set_fullscreen(stage.egui, looks.view.fullscreen);
            }
            if looks.panel != was.panel {
                timeline::put_panel(stage.egui, looks.panel);
            }
            if looks.space != was.space {
                viewport::set_coordinate(stage.egui, looks.space);
            }
        }
        Ok(json!({ "changed": changed, "state": state }))
    }
}

impl Alone for AppSet {
    const NAME: &'static str = "app.set";
    const RETURNS: &'static str = "{changed:bool}";
    const WHEN: When = When::Always;
    const BESIDE_JOB: bool = true;

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        live_only(stage)?;
        let was = (help::english(stage.egui), file::remembers());
        let new = (
            self.language.map_or(was.0, |l| l == Language::En),
            self.remember_folders.unwrap_or(was.1),
        );
        if !stage.is_dry() {
            help::set_english(stage.egui, new.0);
            file::set_remembers(new.1);
        }
        Ok(json!({ "changed": new != was }))
    }
}
