//! `selection.set` and `timeline.seek`: what the person sees selected, and the frame that is on
//! screen. The other operations go by neither.

use super::super::edit::{in_hand, NAMES};
use super::super::handles::fail;
use super::super::lines::{self, label, of_model, of_scene, of_shown};
use super::super::read::scene::is_light_turned;
use super::super::read::selection::value;
use super::super::read::shared;
use super::super::sight::Sight;
use super::keys::is_unregistered;
use super::{alone, refused, Alone, Fail, Op, Stage, LAST_FRAME};
use crate::editor::Editor;
use crate::transact::guarded;
use crate::ui::timeline::{self, active, camera_mode, morph_lane, Panel};
use mds_agent::args;
use mds_agent::args::{Int, Nullable, Types};
use mds_agent::error::Code;
use mds_agent::spec::{self, Acc, Bone, BoneSet, Model, Morph, SeekKey, SeekStep};
use mds_agent::spec::{SeekTo, SeekTracks, Select};
use mds_doc::keys::Line;
use mds_doc::{camera_anchors, Command, Document, GlobalTrack, ModelFile, Track};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[alone::<SelectionSet>(), alone::<TimelineSeek>()];

args! {
    /// 画面に出すもの。camera はカメラモード、モデルならそのモデルのモデルモード
    pub enum Target {
        "camera" => Camera,
        _ => Model(Model),
    }
    /// ボーンか、"*"(全部)か、ボーンの集合
    pub enum BoneChoice {
        "*" => All,
        _ => Set(BoneSet),
        _ => One(Bone),
    }
    /// 表情パネルの 4 つの欄で選ぶ表情。その区分のものだけ
    pub struct Morphs {
        /// まゆ
        eyebrow: Option<Morph>,
        /// 目
        eye: Option<Morph>,
        /// リップ
        lip: Option<Morph>,
        /// その他
        other: Option<Morph>,
    }
    /// 渡したものだけにする、足す、外す、渡した系列の印だけを置き換える
    pub enum Mode {
        "replace" => Replace,
        "add" => Add,
        "remove" => Remove,
        "replace_tracks" => ReplaceTracks,
    }
    /// 編集画面の道具。none 以外はモデルモードだけ
    pub enum Tool {
        "select" => Select,
        "box" => Box,
        "move" => Move,
        "rotate" => Rotate,
        "none" => None,
    }
    /// 人の画面の選択を変える。人に見せるためのもので、ほかの操作には要らない。target、bones、primary_bone、rows、morphs、accessory、keys、same_frames、tool の順に効く
    pub struct SelectionSet {
        /// 画面に出すもの
        target: Option<Target>,
        /// 選ぶボーン。mode が replace なら先頭が primary_bone になる。集合は番号の順
        bones: Option<Vec<BoneChoice>>,
        /// 数値の欄に出すボーン。null はなし
        primary_bone: Option<Nullable<Bone>>,
        /// 表情パネルの選択
        morphs: Option<Morphs>,
        /// 選ぶアクセサリ
        accessory: Option<Acc>,
        /// 選ぶタイムラインの行。画面があるときだけ。bone の行は bones と同じもの
        rows: Option<Vec<spec::Track>>,
        /// 印を付けるキー。null は、印を全部外す
        keys: Option<Nullable<Select>>,
        /// 印のあるフレームのキーすべてに印を付ける
        same_frames: bool = false,
        /// bones、rows、keys の変え方。replace の keys は、同じ側(モデルか場面)のほかの印を外す。replace_tracks は keys だけに使える
        mode: Mode = "replace",
        /// 編集画面の道具
        tool: Option<Tool>,
        /// target を変えると失われる、キーに登録していない値を捨てる
        discard_unregistered: bool = false,
    }
    /// 動かす先。first は 0、last は最後に登録したフレーム
    pub enum Destination {
        "first" => First,
        "last" => Last,
        _ => Frame(Int<0, 999_999_999>),
        _ => Step(SeekStep),
        _ => Key(SeekKey),
    }
    /// 人の画面の現在フレームを動かす。ほかの操作には要らない。キーに登録していない姿勢は失われる
    pub struct TimelineSeek {
        /// 動かす先
        to: Destination,
        /// to.tracks の bone、morph、display のモデル
        model: Option<Model>,
        /// ボーンの選択を全モデルで残す。{key} は、これがなくても選択中のモデルの分を残す
        keep_bone_selection: bool = false,
        /// キーに登録していない値を捨てる
        discard_unregistered: bool = false,
    }
}

/// Refuses to lose `lost`, whose values no key has, unless `discard` says so.
fn may_lose(sight: &Sight, lost: &[Line], discard: bool) -> Result<(), Fail> {
    if discard || lost.is_empty() {
        return Ok(());
    }
    let message = format!(
        "キーに登録していない値 {} 件が、画面から失われます。keys.register で登録するか、捨ててよければ discard_unregistered:true を渡します",
        lost.len()
    );
    let name = |line: &Line| match line.model {
        Some(m) => format!("{} {}", sight.model(m), label(sight, *line)),
        None => label(sight, *line),
    };
    let mut e = fail(Code::UnregisteredEdits, "", &message);
    *e = e.candidates(lost.iter().take(20).map(name));
    Err(e)
}

fn at(place: &'static str) -> impl Fn(Fail) -> Fail {
    move |mut e| {
        e.at = place.into();
        e
    }
}

/// The model whose bones and morphs the window selects.
fn shown_model(doc: &Document, place: &str) -> Result<usize, Fail> {
    active(doc).ok_or_else(|| fail(Code::NotFound, place, "場面にモデルがありません"))
}

impl SelectionSet {
    /// Refuses what never goes together.
    fn check(&self) -> Result<(), Fail> {
        let bad = |place: &str, message| Err(fail(Code::BadArgs, place, message));
        if self.mode == Mode::ReplaceTracks && (self.bones.is_some() || self.rows.is_some()) {
            return bad("mode", "replace_tracks は keys だけに使えます");
        }
        let rows = self.rows.iter().flatten();
        let mut of_bones = rows.filter(|row| matches!(row, spec::Track::Bone(_)));
        if self.bones.is_some() && of_bones.next().is_some() {
            let message = "rows の bone の行は bones と同じものなので、一緒に渡せません";
            return bad("rows", message);
        }
        Ok(())
    }

    /// Shows the target. Returns the lines whose values were lost with it.
    fn show(&self, doc: &mut Document, stage: &Stage) -> Result<Vec<Line>, Fail> {
        let Some(target) = &self.target else {
            return Ok(Vec::new());
        };
        // The commands would also reset the tool where nothing changes.
        let command = match target {
            Target::Camera if camera_mode(doc) => return Ok(Vec::new()),
            Target::Camera => Command::SelectCameraMode,
            Target::Model(model) => {
                let i = stage.handles.find_model(doc, &Some(model.clone()));
                let i = i.map_err(at("target"))?;
                if !camera_mode(doc) && active(doc) == Some(i) {
                    return Ok(Vec::new());
                }
                Command::SelectModel(doc.pmm.models[i].slot)
            }
        };
        let sight = Sight::new(doc, &stage.handles);
        let lost = lost_with(&sight, &command)?;
        may_lose(&sight, &lost, self.discard_unregistered)?;
        let models = &stage.editor.physics.scene.models;
        doc.apply_with_camera_pose(command, &mut |doc, _| Ok(camera_anchors(doc, models)))
            .map_err(|e| refused(e.to_string()))?;
        Ok(lost)
    }

    fn select_bones(&self, doc: &mut Document, rows: &[Line], stage: &Stage) -> Result<(), Fail> {
        let wanted = match &self.bones {
            Some(wanted) => {
                let model = shown_model(doc, "bones")?;
                let sight = Sight::new(doc, &stage.handles);
                let names = sight.bones(model);
                let mut bones = Vec::new();
                for (i, some) in wanted.iter().enumerate() {
                    match some {
                        BoneChoice::All => bones.extend(0..names.len()),
                        BoneChoice::Set(set) => bones.extend(
                            (0..names.len()).filter(|&b| sight.in_bone_set(model, b, *set)),
                        ),
                        BoneChoice::One(bone) => {
                            let found = names.find(&bone.0, bone.number());
                            bones.push(found.map_err(|mut e| {
                                e.at = format!("bones[{i}]");
                                e
                            })?);
                        }
                    }
                }
                bones
            }
            None => {
                let bones = rows.iter().filter_map(|row| match row.track {
                    Track::Bone(b) => Some(b as usize),
                    _ => None,
                });
                let bones: Vec<_> = bones.collect();
                let all = self.mode == Mode::Replace && self.rows.is_some() && !camera_mode(doc);
                if bones.is_empty() && !all {
                    return Ok(());
                }
                bones
            }
        };
        let m = shown_model(doc, "bones")?;
        let m = &mut doc.pmm.models[m];
        let (poses, primary) = (&mut m.bone_pose, &mut m.selection.selected_bone);
        if self.mode == Mode::Replace {
            poses.iter_mut().for_each(|p| p.flags[2] = 0);
            *primary = wanted.first().map_or(-1, |&b| b as i32);
        }
        for b in wanted {
            let on = self.mode != Mode::Remove;
            poses[b].flags[2] = on.into();
            if !on && *primary == b as i32 {
                *primary = -1;
            }
        }
        Ok(())
    }

    fn select_primary(&self, doc: &mut Document, stage: &Stage) -> Result<(), Fail> {
        let Some(bone) = &self.primary_bone else {
            return Ok(());
        };
        let m = shown_model(doc, "primary_bone")?;
        let primary = match bone {
            None => -1,
            Some(bone) => {
                let sight = Sight::new(doc, &stage.handles);
                let found = sight.bones(m).find(&bone.0, bone.number());
                found.map_err(at("primary_bone"))? as i32
            }
        };
        doc.pmm.models[m].selection.selected_bone = primary;
        Ok(())
    }

    fn select_morphs(&self, doc: &mut Document, stage: &Stage) -> Result<(), Fail> {
        let Some(Morphs {
            eyebrow,
            eye,
            lip,
            other,
        }) = &self.morphs
        else {
            return Ok(());
        };
        let m = shown_model(doc, "morphs")?;
        let lanes = [
            ("morphs.eyebrow", eyebrow),
            ("morphs.eye", eye),
            ("morphs.lip", lip),
            ("morphs.other", other),
        ];
        for (lane, (place, morph)) in lanes.into_iter().enumerate() {
            let Some(morph) = morph else {
                continue;
            };
            let sight = Sight::new(doc, &stage.handles);
            let found = sight.morphs(m).find(&morph.0, morph.number());
            let n = found.map_err(at(place))?;
            if morph_lane(doc, m, n as u32) != Some(lane as u8) {
                let message = "この区分の表情ではありません。区分は morph.list の category です";
                let mut e = fail(Code::BadArgs, place, message);
                *e = e.got(&json!(morph.0));
                return Err(e);
            }
            doc.pmm.models[m].selection.selected_morphs[lane] = n as i32;
        }
        Ok(())
    }

    fn select_accessory(&self, doc: &mut Document, stage: &Stage) -> Result<(), Fail> {
        if let Some(accessory) = &self.accessory {
            let i = stage.handles.find_accessory(doc, accessory);
            let i = i.map_err(at("accessory"))?;
            doc.pmm.selected_accessory_slot = doc.pmm.accessories[i].slot;
        }
        Ok(())
    }

    /// The rows of the timeline that are asked for.
    fn rows(&self, doc: &Document, stage: &Stage) -> Result<Vec<Line>, Fail> {
        let sight = Sight::new(doc, &stage.handles);
        let there = timeline::rows(doc, &[]);
        let mut rows = Vec::new();
        for (i, row) in self.rows.iter().flatten().enumerate() {
            let place = format!("rows[{i}]");
            let model = active(doc).map(|m| Model(sight.model(m)));
            let line = lines::one_track(&sight, row, &model, &place)?;
            if !there.iter().any(|row| row.track() == Some(line.track)) {
                let message = "今のタイムラインに、この行はありません。場面の行はカメラモード、モデルの行はモデルモードで出ます";
                return Err(fail(Code::BadArgs, &place, message));
            }
            rows.push(line);
        }
        Ok(rows)
    }

    fn mark(&self, doc: &mut Document, stage: &Stage) -> Result<(), Fail> {
        match &self.keys {
            None => {}
            Some(None) => {
                doc.clear_marks_of(None);
                if let Some(m) = active(doc) {
                    doc.clear_marks_of(Some(m));
                }
            }
            Some(Some(select)) => {
                let sight = Sight::new(doc, &stage.handles);
                let held = lines::keys_of(&sight, select, "keys", &|| shown_model(doc, ""))?;
                let frames = held.into_iter().map(|(line, keys)| {
                    let frames = keys.iter().map(|(_, key)| key.frame());
                    (line, frames.collect::<Vec<_>>())
                });
                let held: Vec<_> = frames.collect();
                if self.mode == Mode::Replace {
                    let mut sides: Vec<_> = held.iter().map(|(line, _)| line.model).collect();
                    sides.sort();
                    sides.dedup();
                    sides.into_iter().for_each(|side| doc.clear_marks_of(side));
                }
                for (line, frames) in held {
                    doc.mark_keys(line, |frame, marked| {
                        // In the order of the track.
                        let listed = frames.binary_search(&frame).is_ok();
                        match self.mode {
                            Mode::Replace | Mode::ReplaceTracks => listed,
                            Mode::Add => marked || listed,
                            Mode::Remove => marked && !listed,
                        }
                    });
                }
            }
        }
        if self.same_frames {
            let want = timeline::synced_marks(doc);
            timeline::mark(doc, &want);
        }
        Ok(())
    }

    fn take_tool(&self, doc: &mut Document) -> Result<(), Fail> {
        let Some(tool) = self.tool else {
            return Ok(());
        };
        if camera_mode(doc) && tool != Tool::None {
            let message = "カメラモードでは none だけです。target でモデルを選びます";
            return Err(fail(Code::BadArgs, "tool", message));
        }
        doc.pmm.timeline.edit_mode = match tool {
            Tool::Select => 0,
            Tool::Box => 1,
            Tool::None => 2,
            Tool::Rotate => 3,
            Tool::Move => 4,
        };
        Ok(())
    }
}

/// The lines whose values on screen no key has and that `command` puts back to their keys or, for
/// the light, to the one of model mode.
fn lost_with(sight: &Sight, command: &Command) -> Result<Vec<Line>, Fail> {
    let doc = sight.doc();
    let a = &doc.pmm.appearance;
    let follows = a.follow_camera != 0;
    let scene = |g| Line {
        model: None,
        track: Track::Global(g),
    };
    let lines = match command {
        Command::SelectModel(slot) if !camera_mode(doc) => {
            let ends = [*slot, doc.pmm.selected_model_slot].map(i32::from);
            match follows && ends.contains(&a.camera_parent_model) {
                true => vec![scene(GlobalTrack::Camera)],
                false => Vec::new(),
            }
        }
        Command::SelectModel(_) if !follows => {
            let turned = is_light_turned(&doc.pmm, sight.frame())?;
            return Ok(Vec::from_iter(turned.then(|| scene(GlobalTrack::Light))));
        }
        _ => of_scene(sight),
    };
    unregistered(sight, lines)
}

fn unregistered(sight: &Sight, lines: Vec<Line>) -> Result<Vec<Line>, Fail> {
    let mut found = Vec::new();
    for line in lines {
        if is_unregistered(sight, line)? {
            found.push(line);
        }
    }
    Ok(found)
}

impl Alone for SelectionSet {
    const NAME: &'static str = "selection.set";
    const RETURNS: &'static str = "{target:camera|Model, model:Model|null, bones:[Bone], primary_bone:Bone|null, morphs:{eyebrow:Morph|null, eye:Morph|null, lip:Morph|null, other:Morph|null}, accessory:Acc|null, rows:[Track]|null, tool:select|box|move|rotate|none, keys_total:int, changed:bool, dropped?:[Track]}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Track Acc);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        self.check()?;
        let window = timeline::panel_in(stage.egui);
        let mut panel: Option<Panel> = window.clone();
        if self.rows.is_some() && panel.is_none() {
            let message = "タイムラインの行は、開いている画面でだけ選べます";
            return Err(fail(Code::LiveOnly, "rows", message));
        }
        // All of it, or nothing, comes on screen.
        let mut doc = stage.editor.doc.clone();
        let dropped = self.show(&mut doc, stage)?;
        let rows = self.rows(&doc, stage)?;
        self.select_bones(&mut doc, &rows, stage)?;
        self.select_primary(&mut doc, stage)?;
        if let Some(panel) = panel.as_mut().filter(|_| self.rows.is_some()) {
            // The rows of the morphs may still be those of the panel that the morphs go to.
            match self.mode {
                Mode::Replace => timeline::clear_rows(&doc, panel),
                _ => timeline::keep_morph_rows(&doc, panel),
            }
            for row in &rows {
                timeline::set_row(&doc, panel, row.track, self.mode != Mode::Remove);
            }
        }
        self.select_morphs(&mut doc, stage)?;
        self.select_accessory(&mut doc, stage)?;
        self.mark(&mut doc, stage)?;
        self.take_tool(&mut doc)?;

        let mut windows = stage.editor.in_hand.iter();
        if let Some(window) = windows.find(|w| (w.holds)(&stage.editor.doc, &doc, &[])) {
            return Err(in_hand(window.name));
        }
        let shown = |doc: &Document, panel: &Option<Panel>| {
            let value = value(&Sight::new(doc, &stage.handles), panel.as_ref());
            (value, timeline::marks(doc))
        };
        let before = shown(&stage.editor.doc, &window);
        let after = shown(&doc, &panel);
        let changed = after != before || !dropped.is_empty();
        let (mut out, marks) = after;
        let mut room = NAMES;
        let named = |names: &Value| {
            let names = names.as_array().into_iter().flatten();
            let names = names.filter_map(Value::as_str);
            names.map(str::to_owned).collect::<Vec<_>>()
        };
        for list in ["bones", "rows"] {
            if out[list].is_array() {
                out[list] = stage.list(list, named(&out[list]), &mut room);
            }
        }
        out["keys_total"] = marks.len().into();
        out["changed"] = changed.into();
        if !dropped.is_empty() {
            let sight = Sight::new(&stage.editor.doc, &stage.handles);
            let names = dropped.iter().map(|line| label(&sight, *line)).collect();
            out["dropped"] = stage.list("dropped", names, &mut room);
        }
        if !stage.is_dry() {
            stage.editor.look(stage.conn, |e| {
                e.doc = doc;
                e.refresh_camera();
            });
            if let Some(panel) = panel.filter(|_| self.rows.is_some()) {
                timeline::put_panel(stage.egui, panel);
            }
        }
        Ok(out)
    }
}

impl TimelineSeek {
    /// The frame to go to, if there is one.
    fn target(&self, sight: &Sight, egui: &egui::Context) -> Result<Option<u32>, Fail> {
        let doc = sight.doc();
        let to = match &self.to {
            Destination::Key(key) => return self.key(sight, egui, key),
            Destination::First => 0,
            Destination::Last => doc.pmm.timeline.last_registered_frame.max(0) as u32,
            Destination::Frame(frame) => *frame as u32,
            Destination::Step(by) => sight.frame().saturating_add_signed(by.step as i32),
        };
        let none = [].iter();
        lines::needs(&self.model, "model", none)?;
        Ok(Some(to))
    }

    /// The nearest key on that side: nothing after the last one, and frame 0 before the first.
    fn key(
        &self,
        sight: &Sight,
        egui: &egui::Context,
        SeekKey { key, tracks }: &SeekKey,
    ) -> Result<Option<u32>, Fail> {
        let (doc, now) = (sight.doc(), sight.frame());
        let lines = match tracks {
            SeekTracks::SelectedRows => {
                lines::needs(&self.model, "model", [].iter())?;
                // Without a window the rows are those that every window begins with.
                let panel = timeline::panel_in(egui).unwrap_or_default();
                let rows = timeline::active_tracks(doc, &panel).into_iter();
                rows.map(|track| of_shown(doc, track)).collect()
            }
            SeekTracks::Tracks(tracks) => {
                let one = || Ok(vec![sight.handles.find_model(doc, &self.model)?]);
                let lines = lines::select(sight, tracks, "to.tracks", one)?;
                lines::needs(&self.model, "model", lines.iter())?;
                lines
            }
        };
        let frames = lines.into_iter().flat_map(|line| doc.keys_of(line));
        let frames = frames.map(|(_, key)| key.frame());
        Ok(match key {
            SeekTo::Next => frames.filter(|f| *f > now).min(),
            SeekTo::Previous => frames.filter(|f| *f < now).max().or(Some(0)),
        })
    }

    fn go(&self, editor: &mut Editor, to: u32) -> Result<(), String> {
        match &self.to {
            Destination::Step(by) => {
                let now = editor.last_pump_ms.unwrap_or(0);
                let selected = selected_bones(&editor.doc);
                for i in 0..by.step.abs() {
                    if i > 0 {
                        // The physics sees every frame, as it does between two presses.
                        editor.pump(now)?;
                    }
                    editor.step_frame(by.step > 0)?;
                }
                if self.keep_bone_selection {
                    for (m, b) in selected {
                        editor.doc.pmm.models[m].bone_pose[b].flags[2] = 1;
                    }
                }
                Ok(())
            }
            _ if self.keep_bone_selection => editor.apply(Command::ClickFrame(to)),
            Destination::Key(_) => timeline::seek_selected(editor, to),
            _ => editor.seek(to),
        }
    }
}

/// The selected bones, each with the index of its model.
fn selected_bones(doc: &Document) -> Vec<(usize, usize)> {
    let models = doc.pmm.models.iter().enumerate();
    let bones = models.flat_map(|(m, model)| {
        let bones = model.bone_pose.iter().enumerate();
        let bones = bones.filter(|(_, b)| b.flags[2] != 0);
        bones.map(move |(b, _)| (m, b))
    });
    bones.collect()
}

/// The lines whose values on screen no key has and that a change of frame evaluates again.
fn lost_at_a_seek(sight: &Sight) -> Result<Vec<Line>, Fail> {
    let doc = sight.doc();
    let mut lines = Vec::new();
    if doc.follows_global_keys() {
        lines = of_scene(sight);
    }
    for (m, file) in doc.models.iter().enumerate() {
        // One without its file stays as it is.
        if !matches!(file, ModelFile::Missing) {
            lines.extend(of_model(sight, m));
        }
    }
    unregistered(sight, lines)
}

impl Alone for TimelineSeek {
    const NAME: &'static str = "timeline.seek";
    const RETURNS: &'static str =
        "{changed:bool, frame:int, unregistered_lost:[{model?:Model,tracks:[Track]}]}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Track);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        let doc = &stage.editor.doc;
        let sight = Sight::new(doc, &stage.handles);
        let now = sight.frame();
        let Some(to) = self.target(&sight, stage.egui)? else {
            return Ok(json!({ "changed": false, "frame": now, "unregistered_lost": [] }));
        };
        let lost = lost_at_a_seek(&sight)?;
        may_lose(&sight, &lost, self.discard_unregistered)?;
        let unselected = !self.keep_bone_selection && {
            let of_key = matches!(self.to, Destination::Key(_));
            let kept = active(doc).filter(|_| of_key);
            let mut bones = selected_bones(doc).into_iter();
            bones.any(|(m, _)| Some(m) != kept)
        };
        let changed = to != now || !lost.is_empty() || unselected;
        let models = lost.chunk_by(|a, b| a.model == b.model).map(|lines| {
            let names = lines.iter().map(|line| label(&sight, *line));
            (lines[0].model.map(|m| sight.model(m)), names.collect())
        });
        let models: Vec<(Option<String>, Vec<String>)> = models.collect();
        let mut room = NAMES;
        let mut groups = Vec::new();
        for (model, names) in models {
            let tracks = stage.list("unregistered_lost", names, &mut room);
            groups.push(match model {
                Some(model) => json!({ "model": model, "tracks": tracks }),
                None => json!({ "tracks": tracks }),
            });
        }
        if i64::from(to) > LAST_FRAME {
            let message = format!("キーを置けるのは {LAST_FRAME} フレームまでです");
            stage.warn("BEYOND_KEYS", &message, "to");
        }
        if !stage.is_dry() {
            let before = stage.editor.snapshot();
            let go = |e: &mut Editor| guarded(|| self.go(e, to));
            if let Err(e) = stage.editor.look(stage.conn, go) {
                stage.editor.restore(before).map_err(refused)?;
                return Err(stage.refused(e));
            }
        }
        Ok(json!({ "changed": changed, "frame": to, "unregistered_lost": groups }))
    }
}
