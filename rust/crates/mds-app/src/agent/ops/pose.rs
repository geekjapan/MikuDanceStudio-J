//! The operations on the pose of the bones, `outside_parent.set` and `pose.save`. With a frame they
//! write keys there and leave the screen alone; without one they change what is on screen.

use super::super::export::{Made, Output, Plan, Work};
use super::super::handles::fail;
use super::super::read::{file_fault, shared};
use super::super::sight::Sight;
use super::super::values;
use super::keys::{has_file, keys_fault, link, no_rotation, selector, Done, NOT_MOVABLE};
use super::{export, refused, step, Draft, Export, Fail, Op, Step};
use crate::edit::bone::{self, Rig};
use crate::edit::load;
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::error::Code;
use mds_agent::spec::{self, Axis, BonePose, ChildBone, Frame, Model, OutsideParent};
use mds_agent::spec::{
    ReadPath, Rotation, RotationSpace, Translation, TranslationSpace, WritePath,
};
use mds_doc::keys::{Keys, Lane, Line};
use mds_doc::retarget::Target;
use mds_doc::{Command, Document, Track};
use mds_formats::vpd::Vpd;
use mds_math::Mat4;
use mds_pose::model::kind;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

pub(super) const OPS: &[Op] = &[
    step::<OutsideParentSet>(),
    export::<PoseSave>(),
    step::<PoseSet>(),
    step::<PoseTransform>(),
    step::<PoseReset>(),
    step::<PoseCopy>(),
    step::<PoseLoad>(),
];

args! {
    /// 外部親で登録するもの。link は表示キーの外部親、pose は見た目の位置を保つボーンのキー
    pub enum ParentWrite {
        "both" => Both,
        "link" => Link,
        "pose" => Pose,
    }
    /// ボーンを、指定フレームからほかのモデルのボーンか地面に付ける
    pub struct OutsideParentSet {
        /// モデル
        model: Option<Model>,
        /// 付けるボーン。モデル全体は root
        bone: ChildBone,
        /// 付ける先
        parent: OutsideParent,
        /// 付け始めるフレーム
        frame: Frame,
        /// 登録するもの。省くと both、root では link
        write: Option<ParentWrite>,
    }
    /// 書き出すボーン
    pub enum SavedBones {
        "selected" => Selected,
        _ => List(Vec<spec::Bone>),
    }
    /// ボーンの姿勢を VPD に書く。物理で動くボーンは、動いた後の姿勢になる
    pub struct PoseSave {
        /// VPD。拡張子を省くと .vpd
        path: WritePath,
        /// モデル
        model: Option<Model>,
        /// 書き出すボーン。selected は人が画面で選んでいるもの。省くと全部
        bones: Option<SavedBones>,
        /// 書き出すフレーム。省くと今の画面の姿勢
        frame: Option<Frame>,
        /// 既存のファイルに上書きする
        overwrite: bool = false,
    }
    /// ボーンの位置と角度を決める。省いた項目と null の軸は変えない
    pub struct PoseSet {
        /// 姿勢
        bones: Vec<BonePose>,
        /// モデル
        model: Option<Model>,
        /// キーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// ボーンを今の姿勢から回すか動かす。もう一度呼ぶと、さらに動く
    pub struct PoseTransform where [
        mds_agent::args::Rule::Exclusive("rotate", "move"),
        mds_agent::args::Rule::AnyOf(&["rotate", "move"]),
    ] {
        /// ボーン
        bones: Vec<spec::Bone>,
        /// 回す
        rotate: Option<Rotation>,
        /// 動かす
        r#move: Option<Translation>,
        /// 中心にする、bones の中のボーン。省くと先頭
        pivot: Option<spec::Bone>,
        /// モデル
        model: Option<Model>,
        /// 元の姿勢を読み、キーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// 対象のボーン
    pub enum Bones {
        "all" => All,
        _ => List(Vec<spec::Bone>),
    }
    /// 初期化するもの。pose は位置と角度、rotation は角度だけ
    pub enum ResetWhat {
        "pose" => Pose,
        "rotation" => Rotation,
    }
    /// ボーンの姿勢を初期化する
    pub struct PoseReset {
        /// ボーン
        bones: Bones,
        /// 初期化するもの
        what: ResetWhat = "pose",
        /// モデル
        model: Option<Model>,
        /// キーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// 姿勢を、ほかのフレーム、ほかのモデル、左右の反対側へ写す
    pub struct PoseCopy {
        /// 写し元のボーン
        bones: Bones,
        /// 写し元のモデル
        model: Option<Model>,
        /// 写し元のフレーム。キーの値を写す。省くと今の画面の値
        from_frame: Option<Frame>,
        /// 写し先のモデル。省くと写し元と同じ。ほかのモデルでは、同じ名前の最初のボーンに写る
        to_model: Option<Model>,
        /// 左右を反転して、名前の「左」と「右」を入れ替えたボーンへ写す
        mirror: bool = false,
        /// キーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// VPD の姿勢をモデルに当てる。VPD にないボーンは変えない
    pub struct PoseLoad {
        /// VPD
        path: ReadPath,
        /// モデル
        model: Option<Model>,
        /// キーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
}

const PHYSICS_WINS: &str = "PHYSICS_WINS";
const DEPENDS_ON_PHYSICS: &str = "DEPENDS_ON_PHYSICS";
const ROOT_PARENT_LEFT_OUT: &str = "ROOT_PARENT_LEFT_OUT";

/// The poses that `pose.transform` shows.
const SHOWN: usize = 100;

/// Where a step sets values: a model and the frame of its keys, or its values on screen.
pub(super) struct Stand {
    pub model: usize,
    frame: Option<u32>,
}

impl Stand {
    pub fn new(
        draft: &mut Draft,
        model: &Option<Model>,
        at: &str,
        frame: Option<i64>,
    ) -> Result<Stand, Fail> {
        let doc = draft.tx.screen();
        let model = draft.handles.find_model(doc, model).map_err(|mut e| {
            e.at = at.into();
            e
        })?;
        has_file(doc, model)?;
        let slot = doc.pmm.models[model].slot;
        let frame = frame.map(|frame| frame as u32);
        match frame {
            Some(frame) => draft.tx.at(Target::Model(slot), frame),
            None => draft.tx.here(Some(Target::Model(slot))),
        }
        .map_err(refused)?;
        Ok(Stand { model, frame })
    }

    /// Registers what the bench shows of `tracks` as it is, also of a bone that the physics moves,
    /// and gives `keys`. Without a frame, `unregistered` with those that no key holds.
    pub fn register(&self, draft: &mut Draft, tracks: &[Track]) -> Result<Value, Fail> {
        let line = |&track: &Track| Line {
            model: Some(self.model),
            track,
        };
        let Some(frame) = self.frame else {
            let sight = Sight::new(draft.tx.doc(), draft.handles);
            let mut names = Vec::new();
            for track in tracks {
                let (held, name) = match *track {
                    Track::Bone(b) => (
                        sight.is_unregistered(self.model, b as usize)?,
                        sight.bones(self.model).label(b as usize),
                    ),
                    Track::Morph(n) => (
                        sight.is_morph_unregistered(self.model, n as usize)?,
                        sight.morphs(self.model).label(n as usize),
                    ),
                    _ => continue,
                };
                names.extend(held.then_some(name));
            }
            return Ok(json!({ "unregistered": draft.list("unregistered", names) }));
        };
        let mut done = Done::new(draft, Vec::new());
        for line in tracks.iter().map(line) {
            let m = &draft.tx.doc().pmm.models[self.model];
            let bone = |b: u32| {
                let b = &m.bone_pose[b as usize];
                (b.translation, b.rotation)
            };
            let morph = |n: u32| m.morph_pose[n as usize];
            let keys = keys_at(draft.tx.doc(), line, &[frame])?;
            let keys = match (line.track, keys) {
                (Track::Bone(b), Keys::Bone(mut keys)) => {
                    (keys[0].position, keys[0].rotation) = bone(b);
                    Keys::Bone(keys)
                }
                (Track::Morph(n), Keys::Morph(mut keys)) => {
                    keys[0].value = morph(n);
                    Keys::Morph(keys)
                }
                (_, keys) => keys,
            };
            put(draft, &mut done, line, &[frame], keys, &[])?;
        }
        Ok(json!({ "keys": {
            "frame": frame,
            "added": done.added,
            "replaced": done.replaced,
        }}))
    }
}

/// `KeyCount`, for what [`Stand::register`] gives.
pub(super) fn key_count(types: &mut Types) {
    shared!(types: Frame);
    let form = "{frame:Frame, added:int, replaced:int} — replaced は、値が変わったキーだけを数える";
    types.insert("KeyCount", form.into());
}

pub(super) fn keys_at(doc: &Document, line: Line, frames: &[u32]) -> Result<Keys, Fail> {
    let keys = doc.keys_at(line, frames);
    keys.ok_or_else(super::super::sight::broken_track)
}

/// Writes `keys` of `line` at `frames` and counts them in `done`.
pub(super) fn put(
    draft: &mut Draft,
    done: &mut Done,
    line: Line,
    frames: &[u32],
    keys: Keys,
    lanes: &[[Lane; 4]],
) -> Result<(), Fail> {
    let put = draft.tx.bench().put_keys(line, keys, lanes);
    put.map_err(keys_fault)?;
    done.count(draft, line, frames);
    Ok(())
}

/// `result` with the members of `more`.
pub(super) fn with(mut result: Value, more: Value) -> Value {
    if let (Value::Object(result), Value::Object(more)) = (&mut result, more) {
        result.extend(more);
    }
    result
}

pub(super) fn nothing_given(at: &str) -> Fail {
    fail(Code::BadArgs, at, "1 つ以上を渡します")
}

pub(super) fn twice(at: String, name: &str) -> Fail {
    let mut e = fail(Code::BadArgs, &at, "同じものが 2 回あります");
    *e = e.got(&json!(name));
    e
}

/// Bone `bone` of the request, which stands in `at` and no other before it.
fn one_bone(
    sight: &Sight,
    model: usize,
    bone: &spec::Bone,
    at: String,
    seen: &mut BTreeSet<usize>,
) -> Result<usize, Fail> {
    let i = sight.bones(model).find(&bone.0, bone.number());
    let i = i.map_err(|mut e| {
        e.at.clone_from(&at);
        e
    })?;
    match seen.insert(i) {
        true => Ok(i),
        false => Err(twice(at, &bone.0)),
    }
}

fn bone_list(sight: &Sight, model: usize, bones: &[spec::Bone]) -> Result<Vec<usize>, Fail> {
    if bones.is_empty() {
        return Err(nothing_given("bones"));
    }
    let mut seen = BTreeSet::new();
    let bones = bones.iter().enumerate();
    let one = |(i, bone)| one_bone(sight, model, bone, format!("bones[{i}]"), &mut seen);
    bones.map(one).collect()
}

impl Bones {
    fn find(&self, sight: &Sight, model: usize) -> Result<Vec<usize>, Fail> {
        match self {
            Bones::All => Ok((0..sight.bones(model).len()).collect()),
            Bones::List(bones) => bone_list(sight, model, bones),
        }
    }
}

fn tracks(bones: &[usize]) -> Vec<Track> {
    bones.iter().map(|&b| Track::Bone(b as u32)).collect()
}

fn command(draft: &mut Draft, command: Command) -> Result<(), Fail> {
    draft.tx.run(command).map_err(|e| refused(e.to_string()))
}

/// A bone that stands like this already keeps its "edited" mark as it is, too: the mark alone would
/// be a change.
fn set_pose(
    draft: &mut Draft,
    bone: usize,
    translation: [f32; 3],
    rotation: [f32; 4],
) -> Result<(), Fail> {
    let now = draft.tx.doc().selected_model();
    let now = now.and_then(|m| m.bone_pose.get(bone));
    if now.is_some_and(|b| (b.translation, b.rotation) == (translation, rotation)) {
        return Ok(());
    }
    let set = Command::SetBonePose {
        bone: bone as u32,
        translation,
        rotation,
    };
    command(draft, set)
}

/// Whether the physics moves the bone now, whatever its own value is.
fn is_driven(doc: &Document, model: usize, bone: usize) -> bool {
    let on = match doc.pmm.physics.playback_mode {
        0 => false,
        1 => true,
        _ => doc.pmm.models[model].bone_pose[bone].flags[0] == 0,
    };
    on && doc.has_rigid_body(model, bone)
}

/// Warns that some of `bones` do not show what they were given.
fn warn_driven(draft: &mut Draft, model: usize, bones: &[usize]) {
    let doc = draft.tx.doc();
    let driven = bones.iter().filter(|&&b| is_driven(doc, model, b));
    let sight = Sight::new(doc, draft.handles);
    let names: Vec<_> = driven.map(|&b| sight.bones(model).label(b)).collect();
    if let Some(first) = names.first() {
        let message = format!(
            "{first} など {} 本は物理で動くので、画面では値のとおりになりません。値のとおりにするには keys.physics で物理を切ります",
            names.len()
        );
        draft.warn(PHYSICS_WINS, &message, Some("bones"));
    }
}

/// The first bone that the physics moves among `bones` and all that they hang on, each of them a
/// model and a bone of it. The outside parents count as they stand now, also those of the models in
/// between: [`mds_doc::retarget::Bench::posed`] brings every model to the frame of the step.
fn driven_above(doc: &Document, mut bones: Vec<(usize, usize)>) -> Option<(usize, usize)> {
    let mut parents: BTreeMap<usize, Vec<i32>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    while let Some((m, bone)) = bones.pop() {
        if !seen.insert((m, bone)) {
            continue;
        }
        if is_driven(doc, m, bone) {
            return Some((m, bone));
        }
        let parents = parents.entry(m).or_insert_with(|| file_parents(doc, m));
        let up = tied(doc, m, bone as i32).unwrap_or_else(|| untied(doc, m, parents, bone));
        bones.extend(up);
    }
    None
}

/// What the outside parent of a bone, or of the whole model for -1, is now: `None` without one, and
/// `Some(None)` for the ground.
fn tied(doc: &Document, model: usize, child: i32) -> Option<Option<(usize, usize)>> {
    let models = &doc.pmm.models;
    let m = &models[model];
    let at = m.selector_bones.iter().position(|b| *b == child)?;
    let [_, _, slot, bone] = m.selector_pose[at];
    if slot == -2 {
        return Some(None);
    }
    let on = models.iter().position(|m| i32::from(m.slot) == slot)?;
    Some(Some((on, usize::try_from(bone).ok()?)))
}

/// What a bone hangs on while it has no outside parent: its parent in the file, and without one what
/// the whole model hangs on.
fn untied(doc: &Document, model: usize, parents: &[i32], bone: usize) -> Option<(usize, usize)> {
    match parents.get(bone).and_then(|up| usize::try_from(*up).ok()) {
        Some(up) => Some((model, up)),
        None => tied(doc, model, -1).flatten(),
    }
}

/// The parent of each bone in the file of the model.
fn file_parents(doc: &Document, model: usize) -> Vec<i32> {
    let facts = doc.bone_facts(model).unwrap_or_default();
    facts.iter().map(|bone| bone.parent).collect()
}

/// The name of a bone for a message to someone who works on `model`.
fn name_of(sight: &Sight, model: usize, (m, bone): (usize, usize)) -> String {
    let name = sight.bones(m).label(bone);
    match m == model {
        true => name,
        false => format!("{} の {name}", sight.model(m)),
    }
}

impl Step for OutsideParentSet {
    const NAME: &'static str = "outside_parent.set";
    const RETURNS: &'static str = "{bone:Bone|root, parent:OutsideParent, frame:Frame, keys:{display:int, bone:int}, relative:{position:Vec3, rotation_deg:Vec3}|null}";
    fn outputs(types: &mut Types) {
        shared!(types: Bone OutsideParent Frame Vec3);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let stand = Stand::new(draft, &self.model, "model", Some(self.frame))?;
        let (m, frame) = (stand.model, self.frame as u32);
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let child = selector(&sight, m, &self.bone, "bone")?;
        let to = link(&sight, &self.parent, "parent")?;
        let doc = sight.doc();
        let bone = usize::try_from(doc.pmm.models[m].selector_bones[child]).ok();
        let write = match (&self.write, bone) {
            (None, None) => ParentWrite::Link,
            (None, Some(_)) => ParentWrite::Both,
            (Some(write), None) if *write != ParentWrite::Link => {
                let message = "root に登録できるのは link だけです";
                return Err(fail(Code::BadArgs, "write", message));
            }
            (Some(write), _) => *write,
        };
        let (parent, upper) = match *to.map(|v| usize::try_from(v).ok()).as_slice() {
            [Some(_), Some(on)] => {
                let models = &doc.pmm.models;
                let of = models.iter().position(|m| i32::from(m.slot) == to[0]);
                let of = of.expect("found above");
                if !sight.is_operable(of, on) {
                    let message = "ほかのものを付けられないボーンです";
                    let mut e = fail(Code::BadArgs, "parent.bone", message);
                    *e = e.got(&json!(sight.bones(of).label(on)));
                    return Err(e);
                }
                let parent = mds_doc::OutsideParent::Bone {
                    model: to[0] as u8,
                    bone: on as u32,
                };
                (parent, Some((of, on)))
            }
            _ if to[0] == -2 => (mds_doc::OutsideParent::Ground, None),
            _ => (mds_doc::OutsideParent::None, None),
        };
        let mut out = json!({
            "bone": sight.child_bone(m, bone.map_or(-1, |b| b as i32)),
            "parent": sight.outside_parent(to),
            "frame": frame,
            "keys": {
                "display": u8::from(write != ParentWrite::Pose),
                "bone": u8::from(write != ParentWrite::Link),
            },
            "relative": null,
        });
        let line = |track| Line {
            model: Some(m),
            track,
        };
        if let Some(b) = bone {
            let models = draft.tx.bench().posed().map_err(keys_fault)?;
            let doc = draft.tx.doc();
            // What it hangs on now, and what it is to hang on.
            let (upper, root) = match parent {
                mds_doc::OutsideParent::None => {
                    let parents = file_parents(doc, m);
                    let upper = untied(doc, m, &parents, b);
                    // As in the window, the pose does not allow for what carries the whole model.
                    let has_parent = parents.get(b).is_some_and(|up| *up >= 0);
                    (upper, upper.filter(|_| !has_parent))
                }
                _ => (upper, None),
            };
            let hung = [Some((m, b)), upper].into_iter().flatten().collect();
            let sight = Sight::new(doc, draft.handles);
            let driven = driven_above(doc, hung).map(|at| name_of(&sight, m, at));
            let root = root.map(|at| name_of(&sight, m, at));
            let pose = doc.pose_under(m, b, parent, &models);
            let (position, rotation) = pose.map_err(|e| refused(e.to_string()))?;
            if !position.iter().chain(&rotation).all(|v| v.is_finite()) {
                return Err(refused("the pose is no number".into()));
            }
            out["relative"] = json!({
                "position": values::reals(&position),
                "rotation_deg": values::bone_degrees(rotation),
            });
            if let Some(name) = driven {
                let message = format!("{name} は物理で動きます。相対姿勢は、物理で動く前の姿勢から求めたので、画面では位置がずれることがあります");
                draft.warn(DEPENDS_ON_PHYSICS, &message, Some("parent"));
            }
            if let Some(name) = root {
                let message = format!("親のないボーンなので、外すと root の外部親の {name} に付いて動きます。相対姿勢はその動きを含まないので、画面では位置がずれます。その場に残すには parent を \"ground\" に、root と一緒に動かすには root と同じ付け先にします");
                draft.warn(ROOT_PARENT_LEFT_OUT, &message, Some("parent"));
            }
            if write != ParentWrite::Link {
                let line = line(Track::Bone(b as u32));
                let mut keys = keys_at(draft.tx.doc(), line, &[frame])?;
                if let Keys::Bone(keys) = &mut keys {
                    (keys[0].position, keys[0].rotation) = (position, rotation);
                }
                // As the button does while the check box for it is on, which it is at the start.
                let put = draft.tx.bench().put_keys(line, keys, &[[Lane::Auto; 4]]);
                put.map_err(keys_fault)?;
            }
        }
        if write != ParentWrite::Pose {
            let line = line(Track::Display);
            let mut keys = keys_at(draft.tx.doc(), line, &[frame])?;
            if let Keys::Display(keys) = &mut keys {
                keys[0].selectors[child] = to;
            }
            let put = draft.tx.bench().put_keys(line, keys, &[]);
            put.map_err(keys_fault)?;
        }
        Ok(out)
    }
}

impl Export for PoseSave {
    const NAME: &'static str = "pose.save";
    const RETURNS: &'static str =
        "{written:[WritePath], bones:int, frame:Frame, from_physics:[Bone]}";
    fn outputs(types: &mut Types) {
        shared!(types: WritePath Frame Bone);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let mut path = PathBuf::from(&self.path.0);
        if path.extension().is_none() {
            path.set_extension("vpd");
        }
        let mut doc = plan.editor.doc.clone();
        let model = plan.handles.find_model(&doc, &self.model)?;
        has_file(&doc, model)?;
        let bones: Vec<usize> = {
            let sight = Sight::new(&doc, plan.handles);
            let pose = &doc.pmm.models[model].bone_pose;
            match &self.bones {
                None => (0..pose.len()).collect(),
                Some(SavedBones::List(bones)) => bone_list(&sight, model, bones)?,
                Some(SavedBones::Selected) => {
                    (0..pose.len()).filter(|&b| pose[b].flags[2] != 0).collect()
                }
            }
        };
        if bones.is_empty() {
            let message = "画面で選んでいるボーンがありません";
            return Err(fail(Code::NotFound, "bones", message));
        }
        let moves = self.frame.is_some();
        if let Some(frame) = self.frame {
            let seek = doc.apply(Command::SetFrame(frame as u32));
            seek.map_err(|e| refused(e.to_string()))?;
        }
        let sight = Sight::new(&doc, plan.handles);
        // In the first mode the file has the value of the bone, as that of the window has.
        let physics = doc.pmm.physics.playback_mode >= 2;
        let physics = bones
            .iter()
            .filter(|&&b| physics && is_driven(&doc, model, b));
        let physics: Vec<_> = physics.map(|&b| sight.bones(model).label(b)).collect();
        let result = json!({
            "bones": bones.len(),
            "frame": sight.frame(),
            "from_physics": physics,
        });
        let settle = moves && !physics.is_empty();
        Ok(Output {
            files: vec![path],
            overwrite: self.overwrite,
            project: None,
            make: Box::new(move |plan| {
                let vpd = match settle {
                    true => plan.editor.at_rest(doc),
                    false => Ok(doc),
                };
                let vpd = vpd.and_then(|doc| doc.pose_of(model, &bones).map_err(|e| e.to_string()));
                let vpd = vpd.map_err(|detail| {
                    let mut e = fail(Code::Internal, "", "ポーズファイルの中身を作れませんでした");
                    e.detail = Some(detail);
                    e
                })?;
                Ok(Made {
                    work: Work::Now(Box::new(move |_, pending| {
                        let write = |w: &mut std::io::BufWriter<std::fs::File>| {
                            w.write_all(&vpd).map_err(|e| e.to_string())
                        };
                        pending.write(0, write).map_err(|e| e.to_string())
                    })),
                    result,
                    after: None,
                })
            }),
        })
    }
}

impl Step for PoseSet {
    const NAME: &'static str = "pose.set";
    const RETURNS: &'static str = "{bones:int, keys?:KeyCount, unregistered?:[Bone]}";
    fn outputs(types: &mut Types) {
        shared!(types: Bone);
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        if self.bones.is_empty() {
            return Err(nothing_given("bones"));
        }
        let stand = Stand::new(draft, &self.model, "model", self.frame)?;
        let model = stand.model;
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let mut seen = BTreeSet::new();
        let (mut poses, mut unmovable) = (Vec::new(), false);
        for (i, given) in self.bones.iter().enumerate() {
            let at = format!("bones[{i}].bone");
            let b = one_bone(&sight, model, &given.bone, at, &mut seen)?;
            let now = &sight.doc().pmm.models[model].bone_pose[b];
            // An angle that the bone shows already is a box that nobody typed in.
            let shown = values::shown_rotation(now.rotation);
            let axis = |part: &Option<[Option<f32>; 3]>, i: usize| part.and_then(|part| part[i]);
            let boxes = std::array::from_fn(|i| match i {
                0..3 => axis(&given.position, i),
                _ => axis(&given.rotation_deg, i - 3).filter(|v| *v != shown[i - 3]),
            });
            let boxes = boxes.map(|v| v.map(values::typed));
            let (position, mut rotation) = bone::typed(now, boxes);
            if let Some(q) = given.rotation_quat {
                let at = format!("bones[{i}].rotation_quat");
                rotation = values::unit(q).ok_or_else(|| no_rotation(&at, q))?;
            }
            unmovable |=
                given.position.is_some() && position != [0.0; 3] && !sight.is_movable(model, b);
            poses.push((b, position, rotation));
        }
        for &(b, position, rotation) in &poses {
            set_pose(draft, b, position, rotation)?;
        }
        if unmovable {
            draft.warn("NOT_MOVABLE", NOT_MOVABLE, Some("bones"));
        }
        let bones: Vec<usize> = poses.iter().map(|pose| pose.0).collect();
        warn_driven(draft, model, &bones);
        let held = stand.register(draft, &tracks(&bones))?;
        Ok(with(json!({ "bones": bones.len() }), held))
    }
}

/// The right, the up and the depth of the view with the angles of the camera panel.
fn view_axes(view_deg: [f32; 3]) -> [[f32; 3]; 3] {
    let [x, y, z] = values::camera_rotation(view_deg, [0.0; 3]);
    let turned = Mat4::multiply(&Mat4::rotation_z(-z), &Mat4::rotation_x(-x));
    let m = Mat4::multiply(&turned, &Mat4::rotation_y(-y)).0;
    std::array::from_fn(|row| [m[4 * row], m[4 * row + 1], m[4 * row + 2]])
}

/// Why a bone does not turn or move as it was told: the argument, and the rest of the sentence that
/// begins with its name.
type NoAxis = (&'static str, &'static str);

fn turned(rig: &Rig, rotate: &Rotation) -> Result<Vec<bone::Pose>, NoAxis> {
    let Some(b) = rig.selected() else {
        return Ok(Vec::new());
    };
    // The panel shows an angle about Y or Z with the other sign, and a fixed axis has its own.
    let (r, sign) = match rotate.axis {
        Axis::X => (0, 1.0),
        Axis::Y => (1, -1.0),
        Axis::Z => (2, -1.0),
    };
    let fixed = bone::fixed_axis(rig, b);
    let sign = fixed.map_or(sign, |_| 1.0);
    let [x, y, z] = fixed.unwrap_or_else(|| match rotate.space {
        RotationSpace::Local => bone::local_axis(rig, b, r),
        RotationSpace::View => {
            bone::world_axis(b, view_axes(rotate.view_deg.unwrap_or_default())[r])
        }
    });
    // The window turns by a quaternion that is no rotation here.
    let Some([x, y, z, _]) = values::unit([x, y, z, 0.0]) else {
        return Err(match fixed {
            Some(_) => (
                "bones",
                "は決まった軸だけで回るボーンですが、モデルに書かれたその軸に向きがありません。pose.set の rotation_quat で向きを渡します",
            ),
            None => ("rotate.space", NO_AXIS),
        });
    };
    let half = (values::typed(rotate.angle_deg) / 2.0).to_radians() * sign;
    Ok(bone::turn(rig, [x, y, z], half as f32))
}

const NO_AXIS: &str = "では軸の向きが決まりません。space を変えます";

fn moved(rig: &Rig, by: &Translation) -> Result<Vec<bone::Pose>, NoAxis> {
    let Some(b) = rig.selected() else {
        return Ok(Vec::new());
    };
    let parts = (0..3).filter(|&r| by.delta[r] != 0.0);
    let ways: Vec<[f32; 3]> = match by.space {
        TranslationSpace::Global => vec![by.delta],
        TranslationSpace::Local => parts
            .map(|r| bone::local_way(rig, b, r, by.delta[r]))
            .collect(),
        TranslationSpace::View => {
            let axes = view_axes(by.view_deg.unwrap_or_default());
            parts.map(|r| axes[r].map(|v| v * by.delta[r])).collect()
        }
    };
    if ways.contains(&[0.0; 3]) && by.delta != [0.0; 3] {
        return Err(("move.space", NO_AXIS));
    }
    Ok(bone::shift(rig, &ways))
}

impl Step for PoseTransform {
    const NAME: &'static str = "pose.transform";
    const RETURNS: &'static str = "{poses:[BonePose], skipped:[{bone:Bone, reason:not_move_or_ik|parent_in_bones}], keys?:KeyCount, unregistered?:[Bone]}";
    fn outputs(types: &mut Types) {
        shared!(types: BonePose Bone);
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let stand = Stand::new(draft, &self.model, "model", self.frame)?;
        let model = stand.model;
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let bones = bone_list(&sight, model, &self.bones)?;
        let pivot = match &self.pivot {
            None => bones[0],
            Some(pivot) => {
                let at = |mut e: Fail| {
                    e.at = "pivot".into();
                    e
                };
                let found = sight.bones(model).find(&pivot.0, pivot.number());
                let found = found.map_err(at)?;
                if !bones.contains(&found) {
                    let mut e = fail(Code::BadArgs, "pivot", "bones の中のボーンを渡します");
                    *e = e
                        .got(&json!(pivot.0))
                        .candidates(bones.iter().take(5).map(|&b| sight.bones(model).label(b)));
                    return Err(e);
                }
                found
            }
        };
        let models = draft.tx.bench().posed().map_err(keys_fault)?;
        let doc = draft.tx.doc();
        let slot = doc.pmm.models[model].slot;
        let live = models.iter().find(|m| m.slot == slot);
        let rig = live.and_then(|live| Rig::new(doc, model, live));
        let mut rig = rig.ok_or_else(|| refused("the file does not fit the model".into()))?;
        rig.selected_bone = pivot as i32;
        for &b in &bones {
            rig.bones[b].selected = true;
        }
        let poses = match (&self.rotate, &self.r#move) {
            (Some(rotate), _) => turned(&rig, rotate),
            (_, Some(by)) => moved(&rig, by),
            _ => Ok(Vec::new()),
        };
        let sight = Sight::new(doc, draft.handles);
        let label = |b: usize| sight.bones(model).label(b);
        let poses = poses.map_err(|(at, why)| {
            let message = format!("{} {why}", label(pivot));
            fail(Code::BadArgs, at, &message)
        })?;
        let finite = |(_, t, r): &bone::Pose| t.iter().chain(r).all(|v| v.is_finite());
        if !poses.iter().all(finite) {
            let message = "このボーンの軸では求められません。space を変えます";
            return Err(fail(Code::BadArgs, "", message));
        }
        let turns = |b| self.rotate.is_some() && b == pivot;
        let skipped = bones
            .iter()
            .filter(|&&b| !turns(b) && !rig.selected_root(b, false));
        let skipped: Vec<Value> = skipped
            .map(|&b| {
                let roots = [kind::MOVE, kind::IK].contains(&rig.bones[b].kind);
                let reason = match roots {
                    true => "parent_in_bones",
                    false => "not_move_or_ik",
                };
                json!({ "bone": label(b), "reason": reason })
            })
            .collect();
        let shown = poses.iter().take(SHOWN).map(|(b, position, rotation)| {
            json!({
                "bone": label(*b as usize),
                "position": values::reals(position),
                "rotation_quat": values::reals(rotation),
            })
        });
        let mut out = json!({
            "poses": shown.collect::<Vec<_>>(),
            "skipped": skipped[..skipped.len().min(SHOWN)],
        });
        let driven = driven_above(doc, bones.iter().map(|&b| (model, b)).collect());
        let driven = driven.map(|at| name_of(&sight, model, at));
        for (list, all) in [("poses", poses.len()), ("skipped", skipped.len())] {
            if all > SHOWN {
                let message = format!("{list} は全部で {all} 件です。先頭の {SHOWN} 件です");
                draft.warn("TRUNCATED", &message, Some(list));
            }
        }
        if let Some(name) = driven {
            let from = match self.frame {
                Some(_) => "物理で動く前",
                None => "画面で最後に物理が動かした後",
            };
            let message =
                format!("{name} は物理で動きます。向きと位置は、{from}の姿勢から求めました");
            draft.warn(DEPENDS_ON_PHYSICS, &message, Some("bones"));
        }
        for &(b, position, rotation) in &poses {
            set_pose(draft, b as usize, position, rotation)?;
        }
        let changed: Vec<Track> = poses.iter().map(|pose| Track::Bone(pose.0)).collect();
        out = with(out, stand.register(draft, &changed)?);
        Ok(out)
    }
}

impl Step for PoseReset {
    const NAME: &'static str = "pose.reset";
    const RETURNS: &'static str = "{bones:int, keys?:KeyCount, unregistered?:[Bone]}";
    fn outputs(types: &mut Types) {
        shared!(types: Bone);
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let stand = Stand::new(draft, &self.model, "model", self.frame)?;
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let bones = self.bones.find(&sight, stand.model)?;
        match self.what {
            ResetWhat::Pose => {
                let select = bones.iter().map(|&b| b as u32).collect();
                command(draft, Command::SelectBones(select))?;
                command(draft, Command::ResetBonePose)?;
            }
            ResetWhat::Rotation => {
                for &b in &bones {
                    let pose = &draft.tx.doc().pmm.models[stand.model].bone_pose[b];
                    let position = pose.translation;
                    set_pose(draft, b, position, [0.0, 0.0, 0.0, 1.0])?;
                }
            }
        }
        warn_driven(draft, stand.model, &bones);
        let held = stand.register(draft, &tracks(&bones))?;
        Ok(with(json!({ "bones": bones.len() }), held))
    }
}

impl Step for PoseCopy {
    const NAME: &'static str = "pose.copy";
    const RETURNS: &'static str = "{copied:int, unmatched:[str], mirrored_onto_itself:[Bone], keys?:KeyCount, unregistered?:[Bone]}";
    fn outputs(types: &mut Types) {
        shared!(types: Bone);
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let from = sight.handles.find_model(sight.doc(), &self.model)?;
        let bones = self.bones.find(&sight, from)?;
        let m = &sight.doc().pmm.models[from];
        let mut source = Vec::new();
        let keyed = match self.from_frame {
            Some(frame) => Some(sight.keyed(from, frame as u32)?),
            None => None,
        };
        for &b in &bones {
            let (position, rotation) = match &keyed {
                Some(pose) => (pose.bones[b].translation, pose.bones[b].rotation),
                None => (m.bone_pose[b].translation, m.bone_pose[b].rotation),
            };
            let name = &m.bone_names[b].raw;
            let name = name.split(|c| *c == 0).next().unwrap_or_default().to_vec();
            source.push((b, name, position, rotation));
        }
        let (to, at) = match &self.to_model {
            None => (&self.model, "model"),
            to => (to, "to_model"),
        };
        let stand = Stand::new(draft, to, at, self.frame)?;
        let mut unmatched = Vec::new();
        let (mut itself, mut targets) = (Vec::new(), BTreeSet::new());
        for (b, name, mut position, mut rotation) in source {
            let doc = draft.tx.doc();
            let first = doc.paste_target(stand.model, &name, false);
            let own = if stand.model == from { Some(b) } else { first };
            let other = doc.paste_target(stand.model, &name, self.mirror);
            let target = other.filter(|_| other != first).or(own);
            // Two bones of one name come to the same one: the first of them has it.
            let Some(target) = target.filter(|target| targets.insert(*target)) else {
                unmatched.push(b);
                continue;
            };
            if self.mirror {
                (position, rotation) = mds_doc::mirrored(position, rotation);
                if Some(target) == own {
                    itself.push(target);
                }
            }
            set_pose(draft, target, position, rotation)?;
        }
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let unmatched = unmatched.iter().map(|&b| sight.bones(from).label(b));
        let unmatched: Vec<_> = unmatched.collect();
        let itself = itself.iter().map(|&b| sight.bones(stand.model).label(b));
        let itself: Vec<_> = itself.collect();
        let targets: Vec<usize> = targets.into_iter().collect();
        warn_driven(draft, stand.model, &targets);
        let out = json!({
            "copied": targets.len(),
            "unmatched": draft.list("unmatched", unmatched),
            "mirrored_onto_itself": draft.list("mirrored_onto_itself", itself),
        });
        Ok(with(out, stand.register(draft, &tracks(&targets))?))
    }
}

impl Step for PoseLoad {
    const NAME: &'static str = "pose.load";
    const RETURNS: &'static str = "{matched:int, unmatched_bones:[str], file_model_name:str, keys?:KeyCount, unregistered?:[Bone]}";
    fn outputs(types: &mut Types) {
        shared!(types: Bone);
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let path = &self.path.0;
        let data = load::read(Path::new(path));
        let data = data.map_err(|e| file_fault("path", &e.path, &e.error))?;
        let unusable = |message: &str, detail: String| {
            let mut e = fail(Code::UnsupportedFile, "path", message);
            *e = e.got(&json!(path));
            e.detail = Some(detail);
            e
        };
        let vpd = Vpd::read(&data);
        let vpd = vpd.map_err(|e| unusable("VPD として読めません", e.to_string()))?;
        let bad = vpd.bones.iter().find(|b| {
            let mut values = b.translation.iter().chain(&b.rotation);
            !values.all(|v| v.is_finite())
        });
        if let Some(b) = bad {
            let message = "数でない値が入っているので、読み込めません";
            return Err(unusable(message, format!("ボーン {}", b.name.text)));
        }
        let stand = Stand::new(draft, &self.model, "model", self.frame)?;
        let cut = |raw: &[u8]| raw.split(|c| *c == 0).next().unwrap_or_default().to_vec();
        let names = &draft.tx.doc().pmm.models[stand.model].bone_names;
        let names: Vec<_> = names.iter().map(|n| cut(&n.raw)).collect();
        let (mut unmatched, mut bones) = (Vec::new(), BTreeSet::new());
        for b in &vpd.bones {
            let want = cut(&b.name.raw);
            let there = (0..names.len()).filter(|&i| names[i] == want);
            let mut there = there.peekable();
            if there.peek().is_none() {
                unmatched.push(b.name.text.to_string());
            }
            bones.extend(there);
        }
        let bones: Vec<usize> = bones.into_iter().collect();
        // On a copy: it marks every bone of the file as edited.
        let mut loaded = draft.tx.doc().clone();
        let load = loaded.apply(Command::LoadPose(data));
        load.map_err(|e| refused(e.to_string()))?;
        for &b in &bones {
            let pose = &loaded.pmm.models[stand.model].bone_pose[b];
            // The window shrinks the angle of a bone with a fixed axis. This is the file's.
            let mut last = vpd.bones.iter().rev();
            let last = last.find(|of| cut(&of.name.raw) == names[b]);
            let rotation = last.map_or(pose.rotation, |of| of.rotation);
            set_pose(draft, b, pose.translation, rotation)?;
        }
        warn_driven(draft, stand.model, &bones);
        let out = json!({
            "matched": vpd.bones.len() - unmatched.len(),
            "unmatched_bones": draft.list("unmatched_bones", unmatched),
            "file_model_name": vpd.model_name.text.to_string(),
        });
        Ok(with(out, stand.register(draft, &tracks(&bones))?))
    }
}
