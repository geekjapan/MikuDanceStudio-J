//! The operations on the keys. Each names the keys it acts on, in any track and at any frame, and
//! leaves the marks, the clipboard and the values on screen of the person as they are.

mod copy;
mod set;
mod time;
mod values;

pub(super) use set::{chain, link, no_rotation, parent_bone, selector, shadow_mode};

use super::super::handles::fail;
use super::super::lines;
use super::super::read::{accessory, camera, physics, scene, shared};
use super::super::sight::Sight;
use super::{refused, step, Draft, Fail, Op, Step, When, LAST_FRAME};
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::error::Code;
use mds_agent::spec::{self, Model, Rebuild, Select, Tracks};
use mds_doc::keys::{AnyKey, Held, Keys, Line};
use mds_doc::retarget::{Edit, KeyOptions, Target};
use mds_doc::{Command, Document, GlobalTrack, ModelFile, Track};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[
    step::<spec::KeysSet>(),
    step::<KeysRegister>(),
    step::<KeysDelete>(),
    step::<time::KeysMove>(),
    step::<copy::KeysCopy>(),
    step::<values::KeysCurve>(),
    step::<values::KeysScale>(),
    step::<values::KeysOffsetCenter>(),
    step::<values::KeysPhysics>(),
    step::<time::KeysRetime>(),
    step::<time::KeysShiftFrames>(),
    step::<KeysPrune>(),
    step::<KeysOptions>(),
];

args! {
    /// 登録する系列。unregistered は、値が今のフレームのキーと違うもの全部。場面の系列は、
    /// 画面がカメラの系列に従っているときだけ入る
    pub enum RegisterTracks {
        "unregistered" => Unregistered,
        _ => Tracks(Vec<Tracks>),
    }
    /// 登録するキーの補間曲線。auto はボーンの自動補間で、回転とカメラは直線。keep は置き換えるキーの曲線を残す
    pub enum RegisterCurve {
        "auto" => Auto,
        "linear" => Linear,
        "keep" => Keep,
    }
    /// 今の画面の値を、現在フレームのキーとして登録する
    pub struct KeysRegister {
        /// モデルの系列のモデル
        model: Option<Model>,
        /// 登録する系列
        tracks: RegisterTracks,
        /// 剛体付きボーンのキーを物理 ON にする
        physics: bool = true,
        /// 補間曲線
        curve: RegisterCurve = "auto",
    }
    /// 条件に合うキーを消す。フレーム 0 のキーは消えず、初期値に戻る
    pub struct KeysDelete {
        /// モデルの系列のモデル
        model: Option<Model>,
        /// 消すキー
        select: Select,
        /// 隣に残るキーの補間曲線
        curve: Rebuild = "auto",
    }
    /// 前後のキーと値が同じキーを、モデル全体から消す
    pub struct KeysPrune {
        /// モデル
        model: Option<Model>,
        /// 隣に残るキーの補間曲線
        curve: Rebuild = "auto",
    }
    /// 人が押す登録ボタン用の、画面の「物理」と「自動補間」のチェックを変える
    pub struct KeysOptions {
        /// 物理
        physics: Option<bool>,
        /// 自動補間
        auto_interpolation: Option<bool>,
    }
}

/// `KeyEdit`, and what stands after it in `RETURNS`.
fn key_edit(types: &mut Types) {
    shared!(types: Track Model);
    types.insert("KeyEdit", "{matched:int, added:int, replaced:int, removed:int, changed:bool, tracks:[{track:Track, model?:Model, keys:int}], skipped?:[{track:Track, reason:not_applicable|no_match}], last_frame:int} — tracks と skipped は先頭 20 件まで。not_applicable はその操作が効かない系列、no_match は写し先に同名がない系列。last_frame は場面に残るキーの最大フレーム".into());
}

/// The entries of `tracks` and of `skipped`.
const SHOWN: usize = 20;

/// Also of `pose.set`.
pub(super) const NOT_MOVABLE: &str = "画面では移動できないボーンに、0 以外の position を入れました";
pub(super) const OUT_OF_SLIDER: &str = "画面のスライダーの範囲（0 から 1）の外の値を入れました";

const NOT_APPLICABLE: &str = "not_applicable";
const NO_MATCH: &str = "no_match";

pub(super) fn keys_fault(e: mds_doc::Error) -> Fail {
    match e.is_full() {
        true => {
            let message = "キーの空きが足りません。使わないキーを消してから、もう一度呼びます";
            fail(Code::Limit, "", message)
        }
        false => refused(e.to_string()),
    }
}

fn rebuild(curve: &Rebuild) -> KeyOptions {
    KeyOptions {
        auto_interpolation: *curve == Rebuild::Auto,
        physics: true,
    }
}

/// Writes the one key in `keys` to `line` at `frame`. Gives `key` of the result.
pub(super) fn put_key(
    draft: &mut Draft,
    line: Line,
    frame: u32,
    keys: Keys,
) -> Result<Value, Fail> {
    let old = draft.tx.doc().keys_of(line);
    let replaced = old.iter().any(|(_, key)| key.frame() == frame);
    let put = draft.tx.bench().put_keys(line, keys, &[]);
    put.map_err(keys_fault)?;
    Ok(json!({ "frame": frame, "replaced": replaced }))
}

/// Refuses to touch keys of a model whose file is not there: what its bones are is not known.
pub(super) fn has_file(doc: &Document, model: usize) -> Result<(), Fail> {
    match doc.models[model] {
        ModelFile::Missing => {
            let message = "モデルのファイルが見つからないので、キーを変えられません";
            Err(fail(Code::File, "model", message))
        }
        _ => Ok(()),
    }
}

/// A key that a step acts on.
#[derive(Clone, Copy)]
struct Key {
    /// Where it is in the pool.
    place: u32,
    frame: u32,
}

struct Picked {
    line: Line,
    /// In the order of their frames, also none.
    keys: Vec<Key>,
}

/// The keys that a step acts on, and the tracks that it does nothing to.
struct Picks {
    lines: Vec<Picked>,
    skipped: Vec<(Line, &'static str)>,
}

impl Picks {
    /// The keys of `select` in the tracks that `fits`.
    fn new(
        draft: &Draft,
        model: &Option<Model>,
        select: &Select,
        fits: impl Fn(&Sight, Line) -> bool,
    ) -> Result<Picks, Fail> {
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let held = lines::keys(&sight, model, select)?;
        if let Some(model) = held.iter().find_map(|(line, _)| line.model) {
            has_file(sight.doc(), model)?;
        }
        let mut picks = Picks {
            lines: Vec::new(),
            skipped: Vec::new(),
        };
        for (line, keys) in held {
            if !fits(&sight, line) {
                picks.skipped.push((line, NOT_APPLICABLE));
                continue;
            }
            let keys = keys.into_iter().map(|(place, key)| Key {
                place,
                frame: key.frame(),
            });
            picks.lines.push(Picked {
                line,
                keys: keys.collect(),
            });
        }
        Ok(picks)
    }

    /// The keys to mark at a time: those of the model, then those of the scene.
    fn sides(&self) -> Vec<Vec<Held>> {
        let side = |of_model: bool| {
            let some = self.lines.iter();
            let some = some.filter(|p| p.line.model.is_some() == of_model && !p.keys.is_empty());
            some.map(Picked::held).collect::<Vec<_>>()
        };
        let sides = [side(true), side(false)];
        sides.into_iter().filter(|held| !held.is_empty()).collect()
    }

    fn matched(&self) -> usize {
        self.lines.iter().map(|p| p.keys.len()).sum()
    }
}

impl Picked {
    fn held(&self) -> Held {
        (self.line, self.keys.iter().map(|key| key.place).collect())
    }

    fn frames(&self) -> Vec<u32> {
        self.keys.iter().map(|key| key.frame).collect()
    }
}

/// What a step did to the keys, for `KeyEdit`.
pub(super) struct Done {
    before: Document,
    matched: usize,
    pub added: usize,
    pub replaced: usize,
    removed: usize,
    tracks: Vec<(Line, usize)>,
    skipped: Vec<(Line, &'static str)>,
}

impl Done {
    /// At the start of a step.
    pub fn new(draft: &Draft, skipped: Vec<(Line, &'static str)>) -> Done {
        Done {
            before: draft.tx.screen().clone(),
            matched: 0,
            added: 0,
            replaced: 0,
            removed: 0,
            tracks: Vec::new(),
            skipped,
        }
    }

    /// Counts what became of the keys of `line` at `frames`, which are in order. The curve of a key
    /// beside them may have changed, too, and does not count.
    pub fn count(&mut self, draft: &Draft, line: Line, frames: &[u32]) {
        if frames.is_empty() {
            return;
        }
        self.tracks.push((line, frames.len()));
        let before = self.before.keys_of(line);
        let after = draft.tx.doc().keys_of(line);
        let at = |keys: &[(u32, AnyKey)], from: &mut usize, frame| {
            *from += keys[*from..].partition_point(|(_, key)| key.frame() < frame);
            keys.get(*from)
                .filter(|(_, key)| key.frame() == frame)
                .map(|_| *from)
        };
        let (mut a, mut b) = (0, 0);
        for &frame in frames {
            match (at(&before, &mut a, frame), at(&after, &mut b, frame)) {
                (None, Some(_)) => self.added += 1,
                (Some(_), None) => self.removed += 1,
                (Some(a), Some(b)) if !before[a].1.holds_same(&after[b].1) => self.replaced += 1,
                _ => {}
            }
        }
    }

    /// Counts what became of the keys that the step was given.
    fn count_all(&mut self, draft: &Draft, picks: &Picks) {
        self.matched = picks.matched();
        for picked in &picks.lines {
            self.count(draft, picked.line, &picked.frames());
        }
    }

    /// `KeyEdit` with `more`.
    fn answer(self, draft: &mut Draft, more: Value) -> Value {
        let mut out = json!({
            "matched": self.matched,
            "added": self.added,
            "replaced": self.replaced,
            "removed": self.removed,
            "last_frame": draft.tx.doc().last_key_frame(),
        });
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let tracks = self.tracks.iter().take(SHOWN).map(|(line, keys)| {
            let mut out = json!({ "track": lines::label(&sight, *line), "keys": keys });
            if let Some(m) = line.model {
                out["model"] = sight.model(m).into();
            }
            out
        });
        out["tracks"] = tracks.collect();
        let skipped = self.skipped.iter().take(SHOWN);
        let skipped = skipped
            .map(|(line, why)| json!({ "track": lines::label(&sight, *line), "reason": why }));
        if !self.skipped.is_empty() {
            out["skipped"] = skipped.collect();
        }
        for (list, all) in [
            ("tracks", self.tracks.len()),
            ("skipped", self.skipped.len()),
        ] {
            if all > SHOWN {
                let message = format!("{list} は全部で {all} 件です。先頭の {SHOWN} 件です");
                draft.warn("TRUNCATED", &message, Some(list));
            }
        }
        if let (Value::Object(out), Value::Object(more)) = (&mut out, more) {
            out.extend(more);
        }
        out
    }
}

fn run(draft: &mut Draft, command: Command, options: KeyOptions) -> Result<(), Fail> {
    let edit = Edit::new(command).map_err(keys_fault)?;
    let done = draft.tx.bench().apply_as(edit, Some(options));
    done.map_err(keys_fault)
}

/// Whether the value on screen is not that of the keys at the frame.
pub(super) fn is_unregistered(sight: &Sight, line: Line) -> Result<bool, Fail> {
    let (doc, now) = (sight.doc(), sight.frame());
    match (line.track, line.model) {
        (Track::Bone(b), Some(m)) => sight.is_unregistered(m, b as usize),
        (Track::Morph(n), Some(m)) if lines::is_base(sight, m, n as usize) => Ok(false),
        (Track::Morph(n), Some(m)) => sight.is_morph_unregistered(m, n as usize),
        (Track::Display, Some(m)) => sight.is_display_unregistered(m),
        (Track::Global(GlobalTrack::Camera), _) => camera::is_unregistered(doc, now),
        (Track::Global(GlobalTrack::Light), _) => scene::is_light_unregistered(&doc.pmm, now),
        (Track::Global(GlobalTrack::SelfShadow), _) => scene::is_shadow_unregistered(doc, now),
        (Track::Global(GlobalTrack::Gravity), _) => physics::is_gravity_unregistered(&doc.pmm, now),
        (Track::Global(GlobalTrack::Accessory(slot)), _) => {
            let a = doc.pmm.accessories.iter().find(|a| a.slot == slot);
            a.map_or(Ok(false), |a| accessory::is_unregistered(a, now))
        }
        _ => Ok(false),
    }
}

impl KeysRegister {
    fn lines(&self, sight: &Sight) -> Result<Vec<Line>, Fail> {
        let doc = sight.doc();
        let one_model = || Ok(vec![sight.handles.find_model(doc, &self.model)?]);
        if let RegisterTracks::Tracks(tracks) = &self.tracks {
            let lines = lines::select(sight, tracks, "tracks", one_model)?;
            lines::needs(&self.model, "model", lines.iter())?;
            for line in &lines {
                refuse_base(sight, *line, "tracks")?;
            }
            return Ok(lines);
        }
        let mut all = Vec::new();
        if self.model.is_some() || !doc.pmm.models.is_empty() {
            let model = sight.handles.find_model(doc, &self.model)?;
            has_file(doc, model)?;
            all.extend(lines::of_model(sight, model));
        }
        if doc.follows_global_keys() {
            all.extend(lines::of_scene(sight));
        }
        let mut lines = Vec::new();
        for line in all {
            if is_unregistered(sight, line)? {
                lines.push(line);
            }
        }
        Ok(lines)
    }
}

/// The first morph of a PMD has no keys: it is the shape without the others.
fn refuse_base(sight: &Sight, line: Line, at: &str) -> Result<(), Fail> {
    match (line.track, line.model) {
        (Track::Morph(n), Some(m)) if lines::is_base(sight, m, n as usize) => {
            let message = "PMD の最初のモーフは、ほかのモーフの元の形です。キーを持ちません";
            let mut e = fail(Code::BadArgs, at, message);
            *e = e.got(&json!(lines::label(sight, line)));
            Err(e)
        }
        _ => Ok(()),
    }
}

/// The curves of the bone key of `line` at `frame`.
fn bone_curves(doc: &Document, line: Line, frame: u32) -> Option<(u32, [u8; 16])> {
    let keys = doc.keys_of(line);
    let mut here = keys.iter().filter(|(_, key)| key.frame() == frame);
    here.find_map(|(place, key)| match key {
        AnyKey::Bone(key) => Some((*place, key.interpolation)),
        _ => None,
    })
}

impl Step for KeysRegister {
    const NAME: &'static str = "keys.register";
    const RETURNS: &'static str = "KeyEdit + {frame:int}";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let doc = sight.doc();
        let lines = self.lines(&sight)?;
        let frame = sight.frame();
        let (mut bones, mut models, mut scene) = (Vec::new(), Vec::new(), Vec::new());
        let model = lines.iter().find_map(|line| line.model);
        if let Some(model) = model {
            has_file(doc, model)?;
        }
        let slot = model.map(|m| doc.pmm.models[m].slot);
        for line in &lines {
            match line.track {
                Track::Bone(b) => bones.push(b),
                Track::Morph(n) => models.push(Command::RegisterMorphKey(n as i32)),
                Track::Display => models.push(Command::RegisterDisplayKey),
                Track::Global(track) => scene.push(track),
            }
        }
        let other = !scene.is_empty() && !doc.follows_global_keys();
        if other {
            let message = "モデルモードの画面は、カメラなどの系列に従っていません。登録した値は、画面だけの視点やほかのフレームの値のことがあります";
            draft.warn("CURRENT_NOT_TRACK", message, Some("tracks"));
        }
        let mut done = Done::new(draft, Vec::new());
        let options = |auto_interpolation| KeyOptions {
            auto_interpolation,
            physics: self.physics,
        };
        if let Some(slot) = slot {
            let here = draft.tx.here(Some(Target::Model(slot)));
            here.map_err(refused)?;
            if !bones.is_empty() {
                models.insert(0, Command::SelectBones(bones));
                models.insert(1, Command::RegisterBoneKeys);
            }
            for command in models {
                run(draft, command, options(self.curve == RegisterCurve::Auto))?;
            }
        }
        if !scene.is_empty() {
            draft.tx.here(Some(Target::Scene)).map_err(refused)?;
            // Without automatic interpolation a camera key keeps its curves.
            let options = options(self.curve != RegisterCurve::Keep);
            run(draft, Command::RegisterGlobalKeys(scene), options)?;
        }
        if self.curve == RegisterCurve::Keep {
            for line in &lines {
                let old = bone_curves(&done.before, *line, frame);
                let new = bone_curves(draft.tx.doc(), *line, frame);
                let (Some((_, old)), Some((place, _))) = (old, new) else {
                    continue;
                };
                let old = |c: usize, _| [0, 4, 8, 12].map(|row| old[row + c]);
                let kept = draft.tx.bench().write_curves(*line, &[place], old);
                kept.map_err(keys_fault)?;
            }
        }
        done.matched = lines.len();
        for line in lines {
            done.count(draft, line, &[frame]);
        }
        Ok(done.answer(draft, json!({ "frame": frame })))
    }
}

impl Step for KeysDelete {
    const NAME: &'static str = "keys.delete";
    const RETURNS: &'static str = "KeyEdit + {reset:int}";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let mut picks = Picks::new(draft, &self.model, &self.select, |_, _| true)?;
        let mut done = Done::new(draft, std::mem::take(&mut picks.skipped));
        for side in picks.sides() {
            let bench = draft.tx.bench();
            bench.mark(&side).map_err(keys_fault)?;
            let deleted = bench.delete_marked(rebuild(&self.curve));
            deleted.map_err(keys_fault)?;
        }
        done.count_all(draft, &picks);
        let keys = picks.lines.iter().flat_map(|p| &p.keys);
        let reset = keys.filter(|key| key.frame == 0).count();
        Ok(done.answer(draft, json!({ "reset": reset })))
    }
}

impl Step for KeysPrune {
    const NAME: &'static str = "keys.prune";
    const RETURNS: &'static str = "KeyEdit + {removed_by:{bone:int, morph:int, display:int}}";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let model = draft.handles.find_model(sight.doc(), &self.model)?;
        has_file(sight.doc(), model)?;
        let lines = lines::of_model(&sight, model);
        let (slot, frame) = (sight.doc().pmm.models[model].slot, sight.frame());
        let mut done = Done::new(draft, Vec::new());
        let at = draft.tx.at(Target::Model(slot), frame);
        at.map_err(refused)?;
        run(draft, Command::RemoveUnusedKeys, rebuild(&self.curve))?;
        let mut by = [0; 3];
        for line in lines {
            let left = draft.tx.doc().keys_of(line);
            let left: Vec<u32> = left.iter().map(|(_, key)| key.frame()).collect();
            let before = done.before.keys_of(line);
            let gone = before.iter().map(|(_, key)| key.frame());
            let gone: Vec<u32> = gone.filter(|f| left.binary_search(f).is_err()).collect();
            by[match line.track {
                Track::Bone(_) => 0,
                Track::Morph(_) => 1,
                _ => 2,
            }] += gone.len();
            done.matched += gone.len();
            done.count(draft, line, &gone);
        }
        let [bone, morph, display] = by;
        let by = json!({ "bone": bone, "morph": morph, "display": display });
        Ok(done.answer(draft, json!({ "removed_by": by })))
    }
}

impl Step for KeysOptions {
    const NAME: &'static str = "keys.options";
    const RETURNS: &'static str = "{physics:bool, auto_interpolation:bool, changed:bool}";
    const WHEN: When = When::Always;

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let commands = [
            self.physics.map(Command::SetPhysicsCheckbox),
            self.auto_interpolation.map(Command::SetAutoInterpolation),
        ];
        for command in commands.into_iter().flatten() {
            draft.tx.run(command).map_err(keys_fault)?;
        }
        let edit = &draft.tx.doc().edit;
        Ok(json!({
            "physics": edit.physics_checkbox,
            "auto_interpolation": edit.auto_interpolation,
        }))
    }
}
