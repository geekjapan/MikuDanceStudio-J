//! `model.load`, `model.delete`, `motion.load`, `accessory.load`, `accessory.delete`,
//! `background.set` and `audio.set`: the files that a scene is made of.

use super::super::edit::warning;
use super::super::handles::fail;
use super::{refused, step, Draft, Fail, Op, Step, When, LAST_FRAME};
use crate::agent::read::scene::{audio_state, audio_type, background, background_types};
use crate::agent::read::{accessory, file_fault, file_name, shared};
use crate::agent::values;
use crate::edit::load::{self, Unread};
use crate::transact::pose_model;
use crate::{scene, viewport};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::error::Code;
use mds_agent::spec::{Acc, AccessoryPath, Frame, Model, ReadPath};
use mds_doc::retarget::Target;
use mds_doc::{vmd_save, Command, Document, ModelFile, ViewOption};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmm;
use mds_formats::vmd::{BoneKey, Vmd};
use mds_media::wav::Wave;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::sync::Arc;

pub(super) const OPS: &[Op] = &[
    step::<ModelLoad>(),
    step::<ModelDelete>(),
    step::<MotionLoad>(),
    step::<AccessoryLoad>(),
    step::<AccessoryDelete>(),
    step::<BackgroundSet>(),
    step::<AudioSet>(),
];

/// `LoadModelFile` and `LoadAccessoryFile` give the slots 0 to 254.
const SLOTS: usize = 255;

args! {
    /// PMD か PMX を読み込み、モデルを 1 体足す。as の別名はこのセッションの間だけ使える
    pub struct ModelLoad {
        /// モデルのファイル
        path: ReadPath,
        /// このモデルの別名。同じ edit の後の操作から使える
        r#as: Option<String>,
    }
    /// モデルをキーごと削除し、それを親にしていたものを切り離す
    pub struct ModelDelete {
        /// モデル
        model: Model,
    }
    /// VMD を読み込む先
    pub enum MotionTarget {
        "camera" => Camera,
        _ => Model(Model),
    }
    /// VMD をモデルかカメラに読み込み、キーを足す。同じフレームのキーは置き換える
    pub struct MotionLoad {
        /// VMD ファイル
        path: ReadPath,
        /// 読み込む先。camera はカメラ、照明、セルフ影。省くと、カメラ用の VMD は camera、ほかは 1 体だけのモデル
        model: Option<MotionTarget>,
        /// ファイルのフレームに足す数。camera では 0 だけ
        at_frame: Frame = 0,
        /// 別のモデル用の VMD も読み込む
        allow_name_mismatch: bool = false,
    }
    /// アクセサリ(.x か .vac)を読み込む。as の別名はこのセッションの間だけ使える
    pub struct AccessoryLoad {
        /// アクセサリのファイル
        path: AccessoryPath,
        /// このアクセサリの別名。同じ edit の後の操作から使える
        r#as: Option<String>,
    }
    /// アクセサリとそのキーを削除する
    pub struct AccessoryDelete {
        /// アクセサリ
        accessory: Acc,
    }
    /// アクセサリの screen.bmp に渡す絵。full は前のフレーム、crop_4_3 はその 4:3 の範囲、
    /// background_movie は背景の動画
    pub enum ScreenCapture {
        "off" => Off,
        "full" => Full,
        "crop_4_3" => Crop43,
        "background_movie" => BackgroundMovie,
    }
    /// 背景の動画、画像、黒背景、画面取込みを変える。読み込んだ背景は表示になる
    pub struct BackgroundSet {
        /// 動画。AVI
        movie: Option<ReadPath>,
        /// 動画の表示
        movie_visible: Option<bool>,
        /// 画像。bmp、jpg、png、tga、dds、dib、pfm、hdr
        picture: Option<ReadPath>,
        /// 画像の表示
        picture_visible: Option<bool>,
        /// 黒背景
        black: Option<bool>,
        /// 画面取込み
        screen_capture: Option<ScreenCapture>,
    }
    /// WAV の読込み、消音、フレーム移動時の再生、音量を変える。path の外は PMM に入らず、history.restore で戻らない
    pub struct AudioSet {
        /// PCM の WAV
        path: Option<ReadPath>,
        /// 消音。次に鳴り始める音から効く
        muted: Option<bool>,
        /// フレームを移したときに、そこの音を鳴らす
        play_on_seek: Option<bool>,
        /// 音量
        volume: Option<Int<0, 100>>,
    }
}

fn unread(at: &str, e: Unread) -> Fail {
    file_fault(at, &e.path, &e.error)
}

/// The fault of the file `path`, which the caller named in `at`.
fn unusable(at: &str, path: &str, message: &str, detail: String) -> Fail {
    let mut e = fail(Code::UnsupportedFile, at, message);
    *e = e.got(&json!(path));
    e.detail = Some(detail);
    e
}

fn taken(what: &str) -> Fail {
    let message = format!("{what}は {SLOTS} 個までです");
    fail(Code::Limit, "", &message)
}

/// Refuses a path that is longer than its field in a PMM, and warns of one with letters that the
/// field does not hold: the scene works, and its file is not found when the project opens again.
fn keeps(draft: &mut Draft, at: &str, stored: &str) -> Result<(), Fail> {
    draft.warnings.extend(fits(at, stored)?);
    Ok(())
}

/// The warning of [`keeps`].
pub(super) fn fits(at: &str, stored: &str) -> Result<Option<Value>, Fail> {
    let field = mds_doc::fixed_path(stored);
    if mds_formats::text::decode_sjis(&field.raw) == stored {
        return Ok(None);
    }
    let bytes = |c: char| {
        let one = mds_doc::fixed_path(c.encode_utf8(&mut [0; 4])).raw;
        one.iter().take_while(|&&b| b != 0).count()
    };
    if stored.chars().map(bytes).sum::<usize>() >= field.raw.len() {
        let message = "パスが長すぎて PMM に入りません。Shift_JIS で 255 バイトまでです";
        let mut e = fail(Code::BadArgs, at, message);
        *e = e.got(&json!(stored));
        return Err(e);
    }
    let message = "パスに Shift_JIS にない文字があり、PMM に正しく書けません。保存して開き直すと、このファイルは見つかりません";
    Ok(Some(warning("PATH_LOST", message, Some(at.into()))))
}

/// Refuses to load a file while the scene plays. The rest of the operation goes on.
fn at_rest(draft: &Draft, at: &str) -> Result<(), Fail> {
    match draft.beside.playing {
        false => Ok(()),
        true => Err(fail(
            Code::Playing,
            at,
            "再生中は読み込めません。止めてから読み込みます",
        )),
    }
}

/// The names of `missing` files without those that this step was not allowed to read.
pub(super) fn not_there(draft: &mut Draft, mut missing: Vec<String>) -> Vec<String> {
    let blocked = draft.blocked().iter().filter_map(|path| path.file_name());
    let blocked: HashSet<_> = blocked.map(|name| name.to_string_lossy()).collect();
    missing.retain(|name| !blocked.contains(file_name(name)));
    missing
}

fn names_of(missing: BTreeSet<&str>) -> Vec<String> {
    missing.into_iter().map(Into::into).collect()
}

impl Step for ModelLoad {
    const NAME: &'static str = "model.load";
    const RETURNS: &'static str = "{model:Model, name:str, format:pmd|pmx, bones:int, morphs:int, bodies:int, joints:int, missing_textures:[str], blocked:[str]}";
    fn outputs(types: &mut Types) {
        shared!(types: Model);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let path = Path::new(&self.path.0);
        if draft.tx.doc().pmm.models.len() >= SLOTS {
            return Err(taken("モデル"));
        }
        keeps(draft, "path", &self.path.0)?;
        let data = load::read(path).map_err(|e| unread("path", e))?;
        let broken = |e| unusable("path", &self.path.0, "モデルとして読めません", e);
        let added = draft.tx.add_model(self.path.0.clone(), data);
        let (slot, mesh) = added.map_err(broken)?;
        if let Some(gpu) = draft.beside.gpu().filter(|_| draft.beside.live) {
            gpu.check(mesh, "path")?;
        }
        let missing = names_of(mesh.missing_textures());
        let missing = not_there(draft, missing);
        let missing = draft.list("missing_textures", missing);
        let doc = draft.tx.doc();
        let id = draft.handles.add_model(doc, slot, self.r#as.as_deref())?;
        let (m, file) = model_in(doc, slot)?;
        let pose = pose_model(slot, file);
        pose.and_then(|m| m.check_parents()).map_err(broken)?;
        let (format, bodies, joints) = match file {
            ModelFile::Pmx(p) => ("pmx", p.rigids.len(), p.joints.as_ref().map_or(0, Vec::len)),
            ModelFile::Pmd(p) => {
                let physics = p.extension.as_ref().and_then(|e| e.physics.as_ref());
                let joints = physics.and_then(|p| p.joints.as_ref());
                (
                    "pmd",
                    physics.map_or(0, |p| p.rigids.len()),
                    joints.map_or(0, Vec::len),
                )
            }
            ModelFile::Missing => return Err(refused("the model has no file".into())),
        };
        Ok(json!({
            "model": id,
            "name": m.name.text,
            "format": format,
            "bones": m.bone_names.len(),
            "morphs": m.morph_names.len(),
            "bodies": bodies,
            "joints": joints,
            "missing_textures": missing,
            "blocked": [],
        }))
    }
}

fn model_in(doc: &Document, slot: u8) -> Result<(&pmm::Model, &ModelFile), Fail> {
    let models = doc.pmm.models.iter().zip(&doc.models);
    let mut found = models.filter(|(m, _)| m.slot == slot);
    found
        .next()
        .ok_or_else(|| refused("no model in the slot".into()))
}

fn any<K: Key>(keys: &KeyPool<K>, is: impl Fn(&K) -> bool) -> bool {
    keys.track(0).any(is)
}

impl Step for ModelDelete {
    const NAME: &'static str = "model.delete";
    const RETURNS: &'static str =
        "{deleted:Model, detached:{outside_parents:int, camera:bool, accessories:[Acc]}}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Acc);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let i = draft
            .handles
            .find_model(draft.tx.doc(), &Some(self.model))?;
        // With what the person set and has no key of yet.
        draft.tx.here(None).map_err(refused)?;
        let p = &draft.tx.doc().pmm;
        let slot = p.models[i].slot;
        let it = i32::from(slot);
        let tied = p.models.iter().filter(|m| m.slot != slot).map(|m| {
            let bones = 0..m.selector_pose.len();
            let tied = |&n: &usize| {
                let of = |k: &pmm::DisplayKey| k.selectors.get(n).is_some_and(|s| s[0] == it);
                m.selector_pose[n][2] == it || any(&m.display_keys, of)
            };
            bones.filter(tied).count()
        });
        let accessories = p
            .accessories
            .iter()
            .filter(|a| a.state.parent_model == it || any(&a.keys, |k| k.parent_model == it));
        let accessories = accessories.filter_map(|a| draft.handles.accessory(a.slot));
        let detached = json!({
            "outside_parents": tied.sum::<usize>(),
            "camera": p.appearance.camera_parent_model == it
                || any(&p.camera, |k| k.parent_model == it),
            "accessories": accessories.collect::<Vec<_>>(),
        });
        let id = draft.handles.model(slot);
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        let gone = draft.tx.run(Command::DeleteModel(slot));
        gone.map_err(|e| refused(e.to_string()))?;
        draft.handles.sync(draft.tx.doc());
        Ok(json!({ "deleted": id, "detached": detached }))
    }
}

fn until_nul(raw: &[u8]) -> &[u8] {
    raw.split(|&b| b == 0).next().unwrap_or_default()
}

/// The name of a key as its registration cuts it.
fn key_name(raw: &[u8]) -> &[u8] {
    let mut lines = until_nul(raw).split(|&b| b == b'\n');
    lines.next().unwrap_or_default()
}

/// Whether a motion with the model name in `field` is one for a model called `name`. A longer name
/// is cut in the field: to 10 bytes in the old format, to 20 in the new one.
fn is_for(field: &[u8], name: &[u8]) -> bool {
    let (given, name) = (until_nul(field), until_nul(name));
    given == name || given.len() + 1 >= field.len() && name.starts_with(given)
}

/// The keys of a motion that go into the scene, by what they are for.
#[derive(Default)]
struct Loaded {
    count: [usize; 6],
    frames: Option<[i64; 2]>,
}

/// The names of [`Loaded::count`].
const KINDS: [&str; 6] = ["bone", "morph", "display", "camera", "light", "shadow"];

impl Loaded {
    /// Counts a frame of a track once: the later key replaces the one before.
    fn add<T: Eq + std::hash::Hash>(
        &mut self,
        kind: usize,
        keys: impl Iterator<Item = (T, i64)>,
        offset: i64,
    ) {
        let keys: HashSet<(T, i64)> = keys.collect();
        self.count[kind] = keys.len();
        for (_, frame) in keys {
            let frame = frame + offset;
            let [first, last] = self.frames.unwrap_or([frame; 2]);
            self.frames = Some([first.min(frame), last.max(frame)]);
        }
    }
}

/// The first of `keys` with a value that is no number.
fn not_finite<K, const N: usize>(mut keys: impl Iterator<Item = (K, [f32; N])>) -> Option<K> {
    let bad = keys.find(|(_, values)| values.iter().any(|v| !v.is_finite()));
    bad.map(|(key, _)| key)
}

/// The names that are not in `known`, each once, in the order of the file.
fn unmatched<'a>(names: impl Iterator<Item = &'a [u8]>, known: &HashSet<&[u8]>) -> Vec<String> {
    let mut seen = HashSet::new();
    let new = names.filter(|name| !known.contains(name) && seen.insert(*name));
    new.map(mds_formats::text::decode_sjis).collect()
}

impl Step for MotionLoad {
    const NAME: &'static str = "motion.load";
    const RETURNS: &'static str = "{target:Model|camera, keys:{bone:int, morph:int, display:int, camera:int, light:int, shadow:int}, unmatched_bones:[str], unmatched_morphs:[str], first_frame:Frame, last_frame:Frame}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Frame);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let path = &self.path.0;
        let data = load::read(Path::new(path)).map_err(|e| unread("path", e))?;
        let vmd = Vmd::read(&data)
            .map_err(|e| unusable("path", path, "VMD として読めません", e.to_string()))?;
        let name = &vmd.model_name;
        let for_camera = is_for(&name.raw, vmd_save::CAMERA_LIGHT);
        let doc = draft.tx.doc();
        let model = match &self.model {
            Some(MotionTarget::Camera) => None,
            None if for_camera => None,
            Some(MotionTarget::Model(_)) if for_camera => {
                let message = "カメラと照明の VMD です。モデルには読み込めません";
                let mut e = fail(Code::BadArgs, "model", message);
                *e = e.candidates(["camera".to_string()]);
                return Err(e);
            }
            Some(MotionTarget::Model(model)) => {
                Some(draft.handles.find_model(doc, &Some(model.clone()))?)
            }
            None => Some(draft.handles.find_model(doc, &None)?),
        };
        let mut loaded = Loaded::default();
        let (mut bones, mut morphs) = (Vec::new(), Vec::new());
        let scene_keys = [
            vmd.cameras.as_ref().map_or(0, Vec::len),
            vmd.lights.as_ref().map_or(0, Vec::len),
            vmd.shadows.as_ref().map_or(0, Vec::len),
        ];
        // A kind of key and a frame.
        let bad;
        let (id, at) = match model {
            None => {
                if self.at_frame != 0 {
                    let message = "camera では、キーをずらせません";
                    let mut e = fail(Code::BadArgs, "at_frame", message);
                    *e = e.got(&json!(self.at_frame));
                    return Err(e);
                }
                let cameras = vmd.cameras.iter().flatten().map(|k| ((), k.frame.into()));
                loaded.add(3, cameras, 0);
                let lights = vmd.lights.iter().flatten().map(|k| ((), k.frame.into()));
                loaded.add(4, lights, 0);
                let shadows = vmd.shadows.iter().flatten().map(|k| ((), k.frame.into()));
                loaded.add(5, shadows, 0);
                let cameras = vmd.cameras.iter().flatten();
                let cameras = cameras.map(|k| {
                    let ([x, y, z], [pitch, yaw, roll]) = (k.eye, k.target);
                    (k.frame, [k.distance, x, y, z, pitch, yaw, roll])
                });
                let lights = vmd.lights.iter().flatten();
                let lights = lights.map(|k| {
                    let ([r, g, b], [x, y, z]) = (k.color, k.direction);
                    (k.frame, [r, g, b, x, y, z])
                });
                let shadows = vmd.shadows.iter().flatten();
                let shadows = shadows.map(|k| (k.frame, [k.distance]));
                let kinds = [
                    ("カメラ", not_finite(cameras)),
                    ("照明", not_finite(lights)),
                    ("セルフ影", not_finite(shadows)),
                ];
                let mut kinds = kinds.into_iter();
                bad = kinds.find_map(|(kind, frame)| Some((kind.to_string(), frame?)));
                ("camera".into(), Target::Scene)
            }
            Some(i) => {
                let m = &doc.pmm.models[i];
                let known_bones = m.bone_names.iter().map(|n| until_nul(&n.raw)).collect();
                let known_morphs = m.morph_names.iter().map(|n| until_nul(&n.raw)).collect();
                let offset = self.at_frame;
                let named = vmd.bones.iter();
                let named = named.map(|k| (key_name(&k.name.raw), k.frame.into()));
                bones = unmatched(named.clone().map(|k| k.0), &known_bones);
                loaded.add(0, named.filter(|k| known_bones.contains(k.0)), offset);
                let named = vmd.morphs.iter();
                let named = named.map(|k| (key_name(&k.name.raw), k.frame.into()));
                morphs = unmatched(named.clone().map(|k| k.0), &known_morphs);
                loaded.add(1, named.filter(|k| known_morphs.contains(k.0)), offset);
                let known = |k: &&BoneKey| known_bones.contains(key_name(&k.name.raw));
                let known = vmd.bones.iter().filter(known).map(|k| {
                    let ([x, y, z], [a, b, c, w]) = (k.position, k.rotation);
                    (k, [x, y, z, a, b, c, w])
                });
                bad = not_finite(known).map(|k| {
                    let name = mds_formats::text::decode_sjis(key_name(&k.name.raw));
                    (format!("ボーン {name}"), k.frame)
                });
                let display = mds_doc::vmd_display_frames(&vmd, &data);
                let there = |frame: &i32| (0..=LAST_FRAME).contains(&i64::from(*frame));
                if scene_keys != [0; 3] && !display.iter().all(there) {
                    let message = "カメラ、照明、セルフ影のキーもある VMD で、IK と表示のキーを正しく読めません。そのキーを除いた VMD を使います";
                    let mut e = fail(Code::UnsupportedFile, "path", message);
                    *e = e.got(&json!(path));
                    return Err(e);
                }
                let display = display.into_iter().map(|frame| ((), frame.into()));
                loaded.add(2, display, offset);
                let id = draft.handles.model(m.slot).unwrap_or_default();
                (id, Target::Model(m.slot))
            }
        };
        if let Some((what, frame)) = bad {
            let message = format!("{what} のフレーム {frame} のキーに、数でない値があります");
            let mut e = fail(Code::UnsupportedFile, "path", &message);
            *e = e.got(&json!(path));
            return Err(e);
        }
        let Some([first, last]) = loaded.frames else {
            let message = match model {
                Some(_) => {
                    "このモデルに読み込めるキーがありません。ボーンもモーフも名前が合いません"
                }
                None => "カメラ、照明、セルフ影のキーがありません",
            };
            let mut e = fail(Code::NotFound, "path", message);
            *e = e.got(&json!(path));
            return Err(e);
        };
        if first < 0 || last > LAST_FRAME {
            let message = format!(
                "キーが {first} から {last} フレームになります。0 から {LAST_FRAME} までです"
            );
            return Err(fail(Code::Limit, "at_frame", &message));
        }
        if let Some(i) = model {
            let of = &doc.pmm.models[i].name;
            if !self.allow_name_mismatch && !is_for(&name.raw, &of.raw) {
                let shown = mds_formats::text::decode_sjis(&name.raw);
                let message = format!(
                    "{shown} 用の VMD で、このモデルは {} です。同じ名前のボーンとモーフにだけ読み込むなら、allow_name_mismatch を true にします",
                    of.text
                );
                let mut e = fail(Code::NeedsConfirmation, "allow_name_mismatch", &message);
                *e = e.got(&json!(shown));
                return Err(e);
            }
        }
        if model.is_some() && scene_keys != [0; 3] {
            let message = "カメラ、照明、セルフ影のキーもある VMD です。モデルに読むと、本家の MMD と同じく、IK と表示のキーを正しく読めません。display の数を確かめます";
            draft.warn("BROKEN_DISPLAY_KEYS", message, None);
        }
        let place = draft.tx.at(at, self.at_frame as u32);
        place.map_err(refused)?;
        let done = draft.tx.run(Command::LoadMotion(data));
        done.map_err(|e| match e.is_full() {
            true => {
                let mut full = fail(Code::Limit, "path", "キーの数が上限を超えます");
                full.detail = Some(e.to_string());
                full
            }
            false => refused(e.to_string()),
        })?;
        let keys: serde_json::Map<_, _> = KINDS
            .iter()
            .zip(loaded.count)
            .map(|(kind, count)| (kind.to_string(), count.into()))
            .collect();
        Ok(json!({
            "target": id,
            "keys": keys,
            "unmatched_bones": draft.list("unmatched_bones", bones),
            "unmatched_morphs": draft.list("unmatched_morphs", morphs),
            "first_frame": first,
            "last_frame": last,
        }))
    }
}

impl Step for AccessoryLoad {
    const NAME: &'static str = "accessory.load";
    const RETURNS: &'static str = "{accessory:Acc, name:str, order:int, before_models:bool, value:AccessoryValue, effect?:str, warnings:[Warning]}";
    fn outputs(types: &mut Types) {
        shared!(types: Acc Vec3 BoneAt);
        accessory::value_type(types);
        types.insert("Warning", "{code:str, message:str, at?:str}".into());
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let path = Path::new(&self.path.0);
        let p = &draft.tx.doc().pmm;
        if p.accessories.len() >= SLOTS {
            return Err(taken("アクセサリ"));
        }
        let split = p.physics.accessory_render_order;
        let behind = p.accessories.iter();
        let behind = behind.filter(|a| i32::from(a.order) >= split).count();
        let stored = load::stored(path);
        keeps(draft, "path", &stored)?;
        let is_vac = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("vac"));
        let command = match is_vac {
            true => load::vac(path),
            false => load::accessory(path),
        };
        let command = command.map_err(|e| unread("path", e))?;
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        let done = draft.tx.run(command);
        done.map_err(|e| {
            let message = "アクセサリとして読めません";
            unusable("path", &self.path.0, message, e.to_string())
        })?;
        if behind > 0 {
            let message = format!("モデルの後に描いていたアクセサリ {behind} 個も、モデルの前に描くようになりました。accessory.order で直せます");
            draft.warn("ORDER_CHANGED", &message, Some("before_models"));
        }
        let dir = draft.tx.dir().to_owned();
        let missing = scene::accessory(&dir, &stored);
        let missing = missing.map(|mesh| names_of(mesh.missing_textures()));
        let missing = not_there(draft, missing.unwrap_or_default());
        if !missing.is_empty() {
            let shown = missing.iter().take(10);
            let shown = shown.map(String::as_str).collect::<Vec<_>>().join("、");
            let message = format!("テクスチャ {} 個が見つかりません: {shown}", missing.len());
            draft.warn("MISSING_TEXTURES", &message, None);
        }
        let doc = draft.tx.doc();
        let slot = doc.pmm.selected_accessory_slot;
        let id = draft
            .handles
            .add_accessory(doc, slot, self.r#as.as_deref())?;
        let i = doc.pmm.accessories.iter().position(|a| a.slot == slot);
        let i = i.ok_or_else(|| refused("no accessory in the slot".into()))?;
        let a = &doc.pmm.accessories[i];
        let mut out = json!({
            "accessory": id,
            "name": a.name.text,
            "order": a.order,
            "before_models": i32::from(a.order) < doc.pmm.physics.accessory_render_order,
            // It has no parent yet.
            "value": accessory::value(&accessory::state(slot, &a.state), Value::Null),
        });
        let given = &draft.tx.mapping(doc).assignments[doc.pmm.models.len() + i];
        if !given.effect.is_empty() {
            out["effect"] = values::path(Path::new(&given.effect));
        }
        Ok(out)
    }
}

impl Step for AccessoryDelete {
    const NAME: &'static str = "accessory.delete";
    const RETURNS: &'static str = "{deleted:{accessory:Acc, name:str, keys:int}}";
    fn outputs(types: &mut Types) {
        shared!(types: Acc);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let doc = draft.tx.doc();
        let i = draft.handles.find_accessory(doc, &self.accessory);
        let i = i.map_err(|mut e| {
            e.at = "accessory".into();
            e
        })?;
        let a = &doc.pmm.accessories[i];
        let slot = a.slot;
        let deleted = json!({
            "accessory": draft.handles.accessory(slot),
            "name": a.name.text,
            "keys": a.keys.track(0).count(),
        });
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        let gone = draft.tx.run(Command::DeleteAccessory(slot));
        gone.map_err(|e| refused(e.to_string()))?;
        draft.handles.sync(draft.tx.doc());
        Ok(json!({ "deleted": deleted }))
    }
}

/// What the GPU draws of the background `kind`, which was just loaded, is one texture.
fn check_size(draft: &Draft, kind: &str, path: &str, state: &Value) -> Result<(), Fail> {
    let limit = draft.beside.gpu().map(|gpu| gpu.max_texture_size);
    let Some(limit) = limit else {
        return Ok(());
    };
    let size = &state[kind]["size"];
    let over = |side: &Value| side.as_u64().is_some_and(|n| n > u64::from(limit));
    if !size.as_array().is_some_and(|sides| sides.iter().any(over)) {
        return Ok(());
    }
    let message = format!("この GPU で描ける大きさを超えています。縦横とも {limit} px までです");
    let mut e = fail(Code::Limit, kind, &message);
    *e = e.got(&json!({ "path": path, "size": size }));
    Err(e)
}

impl Step for BackgroundSet {
    const NAME: &'static str = "background.set";
    const RETURNS: &'static str = "{changed:bool, state:BackgroundState}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        background_types(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        let settings = &draft.tx.doc().pmm.settings;
        let size = [settings.render_width, settings.render_height];
        let view = viewport::media_viewport([0, 0, size[0], size[1]]);
        draft.tx.fit_media(view);
        for (at, path, command) in [
            (
                "movie",
                &self.movie,
                load::movie as fn(&Path) -> Result<Command, Unread>,
            ),
            ("picture", &self.picture, load::picture),
        ] {
            let Some(ReadPath(path)) = path else {
                continue;
            };
            at_rest(draft, at)?;
            keeps(draft, at, &load::stored(Path::new(path)))?;
            let command = command(Path::new(path)).map_err(|e| unread(at, e))?;
            draft.tx.run(command).map_err(|e| {
                let message = match at {
                    "movie" => "背景の動画として読めません",
                    _ => "画像として読めません",
                };
                unusable(at, path, message, e.to_string())
            })?;
        }
        let p = &draft.tx.doc().pmm;
        for (at, on, b) in [
            ("movie_visible", self.movie_visible, &p.avi),
            ("picture_visible", self.picture_visible, &p.picture),
        ] {
            if on == Some(true) && b.path.text.is_empty() {
                let message = "表示する背景を、まだ読み込んでいません";
                return Err(fail(Code::NotFound, at, message));
            }
        }
        let mut commands = Vec::new();
        commands.extend(self.movie_visible.map(Command::ShowBackgroundMovie));
        commands.extend(self.picture_visible.map(Command::ShowBackgroundPicture));
        commands.extend(self.black.map(|on| Command::SetViewOption {
            option: ViewOption::BlackBackground,
            on,
        }));
        commands.extend(
            self.screen_capture
                .map(|c| Command::SetCaptureMode(c as i32)),
        );
        for command in commands {
            let done = draft.tx.run(command);
            done.map_err(|e| refused(e.to_string()))?;
        }
        let state = background(draft.tx.doc(), draft.tx.dir());
        for (kind, path) in [("movie", &self.movie), ("picture", &self.picture)] {
            if let Some(ReadPath(path)) = path {
                check_size(draft, kind, path, &state)?;
            }
        }
        Ok(json!({ "state": state }))
    }
}

impl Step for AudioSet {
    const NAME: &'static str = "audio.set";
    const RETURNS: &'static str = "{changed:bool, state:AudioState}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        audio_type(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        if let Some(ReadPath(path)) = &self.path {
            at_rest(draft, "path")?;
            keeps(draft, "path", path)?;
            let command = load::wave(Path::new(path)).map_err(|e| unread("path", e))?;
            // The document takes any file, and one that is no sound takes away the one before.
            let Command::LoadWave { data, .. } = &command else {
                unreachable!("made above");
            };
            let wave = Wave::from_bytes(data.clone()).map_err(|e| {
                let message = "使える WAV ではありません。PCM の WAV を渡します";
                unusable("path", path, message, format!("{e:?}"))
            })?;
            let bits = wave.format.bits_per_sample;
            if !matches!(bits, 8 | 16) {
                let message =
                    format!("{bits} bit の音は、動画に入れられません。8 か 16 bit にします");
                draft.warn("NOT_RECORDED", &message, Some("path"));
            }
            let done = draft.tx.run(command);
            done.map_err(|e| refused(e.to_string()))?;
            draft.beside.wave = Some(Arc::new(wave));
        }
        let sound = &mut draft.beside.sound;
        sound.muted = self.muted.unwrap_or(sound.muted);
        sound.play_on_seek = self.play_on_seek.unwrap_or(sound.play_on_seek);
        sound.volume = self.volume.map_or(sound.volume, |v| v as u8);
        let beside = &draft.beside;
        let state = audio_state(
            draft.tx.doc(),
            draft.tx.dir(),
            beside.wave.as_deref(),
            beside.sound,
        );
        Ok(json!({ "state": state }))
    }
}
