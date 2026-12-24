//! The operations that only read. Each family has a file with its [`Reading`]s and their table
//! `OPS`; [`FAMILIES`] is all there is to add besides the file.
//!
//! An operation gets a [`View`], which has no way to change the scene.

pub mod accessory;
mod app;
mod bone;
mod camera;
mod file;
mod history;
mod keys;
mod model;
mod morph;
mod physics;
mod pose;
mod project;
pub mod scene;
mod selection;
mod track;

pub(super) const FAMILIES: &[&[Op]] = &[
    accessory::OPS,
    app::OPS,
    bone::OPS,
    camera::OPS,
    file::OPS,
    history::OPS,
    keys::OPS,
    model::OPS,
    morph::OPS,
    physics::OPS,
    pose::OPS,
    project::OPS,
    scene::OPS,
    selection::OPS,
    track::OPS,
];

use super::handles::{fail, Handles, Names};
use super::values;
use super::{Fail, Op, Prepared, When};
use crate::editor::Editor;
use mds_agent::args::{self, Arg, Types};
use mds_agent::error::{Code, OpError};
use mds_agent::rpc::Verb;
use mds_agent::spec::BoneSet;
use mds_doc::Document;
use mds_formats::path::{is_refusal, Access, Reason};
use mds_pose::model::{kind, Model as Posed};
use mds_scene::frame::{evaluate_model, ModelPose};
use serde_json::{json, Value};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

/// One reading operation: its arguments, and what it does with them.
trait Reading: Arg<Out = Self> + Sized + 'static {
    const NAME: &'static str;
    /// As in `docs/AGENT_CONTROL_OPERATIONS.md`.
    const RETURNS: &'static str;
    /// Adds the named types in `RETURNS`; [`shared!`] adds those of [`mds_agent::spec`].
    fn outputs(_: &mut Types) {}
    fn read(self, view: &View) -> Result<Value, Fail>;
}

const fn op<T: Reading>() -> Op {
    Op {
        name: T::NAME,
        verb: Verb::Read,
        returns: T::RETURNS,
        outputs: T::outputs,
        schema: T::schema,
        usage: |types| args::usage::<T>(T::NAME, types),
        when: When::Always,
        prepare: |v, at, errors| {
            let args = args::read::<T>(T::NAME, v, at, errors)?;
            Some(Prepared::Read(Box::new(move |view| args.read(view))))
        },
    }
}

/// What the scene is besides its editor.
pub struct Opened {
    pub handles: Handles,
    /// Grows by one with every change that a caller could see.
    pub revision: u64,
    /// Tells this scene, as it is now, from every other one.
    pub base: String,
    /// The same for the pages of a list. Equal in every process that opens the same file and
    /// changes nothing.
    pub stamp: u64,
    pub source: Source,
}

/// What a file that was opened says and the editor does not keep.
#[derive(Clone, Default)]
pub struct Source {
    /// Tells it from other files and from its later versions.
    pub stamp: u64,
    /// What the scene names outside the folders that may be read.
    pub blocked: Vec<PathBuf>,
    /// The sound that the project names. The editor forgets one that does not load.
    pub wave: Option<String>,
}

/// The characters that the pages of one answer fill.
pub(super) const ROOM: usize = 36_000;

/// The characters after them, for what no page counts. A client may refuse an answer of more
/// than 40,000, and the ones that are left are for what is around the results.
const SPARE: usize = 3_800;

/// How many files of `blocked` an answer names, and in how many characters.
const BLOCKED: (usize, usize) = (10, 800);

/// The characters of a comment that are returned.
const COMMENT: usize = 8000;

/// The scene as the operations of one request see it.
pub struct View<'a> {
    pub editor: &'a Editor,
    /// Where the window keeps its display switches. A session without one has a context too.
    pub egui: &'a egui::Context,
    pub opened: &'a Opened,
    access: &'a Access,
    gpu: &'a OnceCell<Option<Gpu>>,
    names: Vec<[OnceCell<Names<'a>>; 2]>,
    /// The last frame that [`View::keyed`] was asked for.
    keyed: RefCell<Option<(usize, u32, std::rc::Rc<ModelPose>)>>,
    /// What is left of [`ROOM`]; below zero, of [`SPARE`].
    room: Cell<isize>,
    query: Cell<u64>,
    warnings: RefCell<Vec<Value>>,
    /// Goes into `blocked`, besides what the operation itself was refused.
    blocked: RefCell<Vec<PathBuf>>,
}

/// The device that would draw.
pub struct Gpu {
    pub name: String,
    pub max_texture_size: u32,
}

pub struct Page {
    /// The place of the first one in the list that was asked for.
    pub start: usize,
    pub items: Vec<Value>,
    pub next: Option<String>,
}

impl<'a> View<'a> {
    pub fn new(
        editor: &'a Editor,
        egui: &'a egui::Context,
        opened: &'a Opened,
        access: &'a Access,
        gpu: &'a OnceCell<Option<Gpu>>,
    ) -> View<'a> {
        View {
            editor,
            egui,
            opened,
            access,
            gpu,
            names: editor
                .doc
                .models
                .iter()
                .map(|_| Default::default())
                .collect(),
            keyed: RefCell::default(),
            room: Cell::new(ROOM as isize),
            query: Cell::default(),
            warnings: RefCell::default(),
            blocked: RefCell::default(),
        }
    }

    /// Runs one operation of the request and adds to its result what it warns of and what it was
    /// not allowed to read.
    pub fn run(
        &self,
        name: &str,
        args: &Value,
        read: impl FnOnce(&View) -> Result<Value, Fail>,
    ) -> Result<Value, Fail> {
        let mut query = args.clone();
        if let Some(query) = query.as_object_mut() {
            // Another page size goes on from the same place.
            query.retain(|key, _| key != "cursor" && key != "limit");
        }
        self.query
            .set(hash((name, query.to_string(), self.opened.stamp)));
        let before = self.room.get();
        let result = read(self);
        // Taken from a failed reading, too: it is not for the next one.
        let mut blocked = self.blocked.take();
        blocked.extend(self.access.take_refused().into_iter().map(|r| r.path));
        let mut result = result?;
        if !blocked.is_empty() {
            let (named, cut) = name_blocked(blocked);
            result["blocked"] = named;
            if let Some(message) = cut {
                self.warn("TRUNCATED", &message, Some("blocked".into()));
            }
        }
        let warnings = self.warnings.take();
        if !warnings.is_empty() {
            result["warnings"] = warnings.into();
        }
        let left = before - size(&result) as isize - 1;
        if left < -(SPARE as isize) {
            let message = match before == ROOM as isize {
                true => "この読取りだけで 1 回の応答に入りきりません。返す部分や数を減らします",
                false => "1 回の応答に入りきりません。この読取りを別の read に分けます",
            };
            return Err(fail(Code::Limit, "", message));
        }
        self.room.set(left);
        Ok(result)
    }

    /// Names `files` in the `blocked` of this result.
    pub fn block(&self, files: &[PathBuf]) {
        self.blocked.borrow_mut().extend_from_slice(files);
    }

    pub fn doc(&self) -> &'a Document {
        &self.editor.doc
    }

    pub fn warn(&self, code: &str, message: &str, at: Option<String>) {
        let mut warning = json!({ "code": code, "message": message });
        if let Some(at) = at {
            warning["at"] = at.into();
        }
        self.spend(&warning);
        self.warnings.borrow_mut().push(warning);
    }

    /// For a result that depends on more than the scene: a later page needs the same `with`.
    pub fn bind_cursor(&self, with: impl Hash) {
        self.query.set(hash((self.query.get(), with)));
    }

    /// Counts what goes into the result besides the items of its page.
    pub fn spend(&self, v: &Value) {
        self.room.set(self.room.get() - size(v) as isize - 1);
    }

    /// Makes the results of up to `limit` items, from the first or from where `cursor` says.
    /// Stops earlier when the answer is full.
    pub fn page<T>(
        &self,
        items: &[T],
        limit: i64,
        cursor: &Option<String>,
        mut show: impl FnMut(&T) -> Result<Value, Fail>,
    ) -> Result<Page, Fail> {
        let query = self.query.get();
        let start = match cursor {
            None => 0,
            Some(cursor) => (cursor.split_once('.'))
                .filter(|(q, _)| u64::from_str_radix(q, 16) == Ok(query))
                .and_then(|(_, start)| start.parse().ok())
                .filter(|start| *start < items.len())
                .ok_or_else(|| {
                    let message = "続きの位置が、この読取りか今の場面のものではありません。cursor なしで読み直します";
                    fail(Code::StaleCursor, "cursor", message)
                })?,
        };
        let mut shown = Vec::new();
        for item in items[start..].iter().take(limit as usize) {
            let item = show(item)?;
            if size(&item) as isize >= self.room.get() && !shown.is_empty() {
                break;
            }
            self.spend(&item);
            shown.push(item);
        }
        let next = start + shown.len();
        Ok(Page {
            start,
            items: shown,
            next: (next < items.len()).then(|| format!("{query:016x}.{next}")),
        })
    }

    pub fn bones(&self, model: usize) -> &Names<'a> {
        self.names[model][0].get_or_init(|| Names::bones(self.doc(), model))
    }

    pub fn morphs(&self, model: usize) -> &Names<'a> {
        self.names[model][1].get_or_init(|| Names::morphs(self.doc(), model))
    }

    /// The ID of the model at `model` in `pmm.models`.
    pub fn model(&self, model: usize) -> String {
        let slot = self.doc().pmm.models[model].slot;
        self.opened.handles.model(slot).unwrap_or_default()
    }

    /// The ID of the accessory in `slot`.
    pub fn accessory(&self, slot: u8) -> String {
        self.opened.handles.accessory(slot).unwrap_or_default()
    }

    /// `BoneAt` of a bone as the document stores it, `null` without a model in the slot.
    pub fn bone_at(&self, slot: i32, bone: i32) -> Value {
        let models = &self.doc().pmm.models;
        let model = models.iter().position(|m| i32::from(m.slot) == slot);
        model.map_or(Value::Null, |m| {
            let bone = self.bones(m).label(bone.max(0) as usize);
            json!({ "model": self.model(m), "bone": bone })
        })
    }

    /// `OutsideParent` of a selector.
    pub fn outside_parent(&self, [model, bone]: [i32; 2]) -> Value {
        match model {
            -2 => "ground".into(),
            _ => self.bone_at(model, bone),
        }
    }

    /// The bone that a selector moves; -1 is the whole model.
    pub fn child_bone(&self, model: usize, bone: i32) -> String {
        match usize::try_from(bone) {
            Ok(bone) => self.bones(model).label(bone),
            Err(_) => "root".into(),
        }
    }

    /// The model as the physics last left it on screen.
    pub fn posed(&self, model: usize) -> Result<&'a Posed, Fail> {
        let slot = self.doc().pmm.models[model].slot;
        let mut all = self.editor.physics.scene.models.iter();
        all.find(|m| m.slot == slot)
            .ok_or_else(|| fail(Code::Internal, "", "モデルの姿勢がありません"))
    }

    /// The pose that the keys of a model give at `frame`.
    pub fn keyed(&self, model: usize, frame: u32) -> Result<std::rc::Rc<ModelPose>, Fail> {
        let mut last = self.keyed.borrow_mut();
        if let Some((m, f, pose)) = &*last {
            if (*m, *f) == (model, frame) {
                return Ok(pose.clone());
            }
        }
        let pose = evaluate_model(&self.doc().pmm.models[model], frame);
        let pose = std::rc::Rc::new(pose.ok_or_else(broken_track)?);
        *last = Some((model, frame, pose.clone()));
        Ok(pose)
    }

    /// Whether bone `i` was moved and not registered: its value is not that of its keys.
    pub fn is_unregistered(&self, model: usize, i: usize) -> Result<bool, Fail> {
        let keyed = self.keyed(model, self.editor.current_frame())?;
        let now = &self.doc().pmm.models[model].bone_pose[i];
        let key = &keyed.bones[i];
        Ok(differs(&now.translation, &key.translation) || turned(now.rotation, key.rotation))
    }

    /// Whether the bone can have others attached to it, and "select all" of the window takes it.
    pub fn is_operable(&self, model: usize, i: usize) -> bool {
        let bone = self.posed(model).ok().and_then(|m| m.bones.get(i));
        bone.is_some_and(|b| b.kind < kind::INERT_TIP || b.kind == kind::FIXED_AXIS)
    }

    /// Whether a rigid body that the physics moves is attached to the bone.
    pub fn is_physical(&self, model: usize, i: usize) -> bool {
        let bone = self.posed(model).ok().and_then(|m| m.bones.get(i));
        bone.is_some_and(|b| b.has_rigid_body != 0)
    }

    pub fn in_bone_set(&self, model: usize, i: usize, set: BoneSet) -> bool {
        match set {
            BoneSet::Physics => self.is_physical(model, i),
            BoneSet::Root => self
                .posed(model)
                .is_ok_and(|m| m.bones.get(i).is_some_and(|b| b.parent < 0)),
            BoneSet::Unregistered => self.is_unregistered(model, i).unwrap_or(false),
            BoneSet::Operable => self.is_operable(model, i),
        }
    }

    pub fn gpu(&self) -> Option<&'a Gpu> {
        gpu(self.gpu)
    }

    /// `Can`.
    pub fn can(&self) -> Value {
        json!({
            "gpu": self.gpu().is_some(),
            "effects": self.gpu().is_some() && self.editor.mme.compiler().is_ok(),
            "audio": cfg!(feature = "audio"),
            "kinect": cfg!(all(windows, feature = "dxopenni")),
            "live": false,
        })
    }

    /// Where a file of the scene is, and whether it can be read.
    pub fn asset(&self, stored: &str) -> (PathBuf, bool) {
        asset(self.editor.mme.dir(), stored)
    }
}

/// Where a file of the scene in the folder `dir` is, and whether it can be read.
pub fn asset(dir: &Path, stored: &str) -> (PathBuf, bool) {
    let path = crate::scene::resolve(dir, stored);
    // Without the `.` of `.\\name`.
    let path: PathBuf = path.components().collect();
    let found = mds_formats::path::is_file(&path);
    (path, found)
}

pub fn gpu(cell: &OnceCell<Option<Gpu>>) -> Option<&Gpu> {
    let gpu = cell.get_or_init(|| {
        let gpu = mds_render::Gpu::new().ok().flatten()?;
        Some(Gpu {
            name: gpu.adapter.clone(),
            max_texture_size: gpu.device().limits().max_texture_dimension_2d,
        })
    });
    gpu.as_ref()
}

/// The first of `files`, one of each folder before the second of any: a person allows folders.
/// With a message when that is not all of them.
pub fn name_blocked(files: Vec<PathBuf>) -> (Value, Option<String>) {
    let mut of_folder = HashMap::new();
    let files = BTreeSet::from_iter(files).into_iter().map(|file| {
        let count = of_folder.entry(file.parent().map(Path::to_owned));
        let count = count.or_insert(0);
        *count += 1;
        (*count, file)
    });
    let files: BTreeSet<_> = files.collect();
    let mut room = BLOCKED.1;
    let named = files.iter().take(BLOCKED.0);
    let named = named.map(|(_, file)| values::path(file));
    let named = named.take_while(|name| {
        let fits = size(name) < room;
        room = room.saturating_sub(size(name));
        fits
    });
    let named: Vec<_> = named.collect();
    let cut = (named.len() < files.len()).then(|| {
        format!(
            "読まなかったファイルは全部で {} 件です。blocked は、そのうちの {} 件です",
            files.len(),
            named.len()
        )
    });
    (named.into(), cut)
}

macro_rules! shared {
    ($types:ident: $($name:ident)+) => {$(
        <mds_agent::spec::$name as mds_agent::args::Arg>::label($types);
    )+};
}
pub(super) use shared;

fn can_type(types: &mut Types) {
    let form = "{gpu:bool, effects:bool, audio:bool, kinect:bool, live:bool} — 使える機能";
    types.insert("Can", form.into());
}

pub fn hash(v: impl Hash) -> u64 {
    // The same in every process, unlike a `RandomState`.
    let mut hasher = DefaultHasher::new();
    v.hash(&mut hasher);
    hasher.finish()
}

/// In characters, as the limits of the clients count.
pub fn size(v: &Value) -> usize {
    v.to_string().chars().count()
}

/// Two evaluations of the same keys differ by less than this.
const SAME: f32 = 1e-4;

fn differs(a: &[f32], b: &[f32]) -> bool {
    // Not `any(… > SAME)`: a value that is no number differs.
    !a.iter().zip(b).all(|(a, b)| (a - b).abs() <= SAME)
}

/// The opposite quaternion is the same rotation.
fn turned(a: [f32; 4], b: [f32; 4]) -> bool {
    differs(&a, &b) && differs(&a, &b.map(|v| -v))
}

fn broken_track() -> Fail {
    let message = "キーのつながりが壊れていて、値を求められません";
    fail(Code::UnsupportedFile, "", message)
}

/// The fault of a file that a caller named in `at`.
pub fn file_fault(at: &str, path: &Path, e: &io::Error) -> Fail {
    let reason = e.get_ref().and_then(|e| e.downcast_ref::<Reason>());
    let (code, message) = match reason {
        Some(Reason::Outside | Reason::Name) => (
            Code::PathDenied,
            "読取りを許可したフォルダーの外です。起動時の --read-root で許可します",
        ),
        _ if is_refusal(e) => (Code::Limit, "ファイルが大きすぎます"),
        _ => (Code::File, "ファイルを読めません"),
    };
    let mut fault = OpError::new(code, message).got(&values::path(path));
    fault.at = at.into();
    fault.detail = Some(e.to_string());
    Box::new(fault)
}

/// The start of a comment, with a warning about `at` when that is not all of it.
fn comment(view: &View, text: &str, at: &str) -> String {
    let text = text.replace("\r\n", "\n");
    match text.char_indices().nth(COMMENT) {
        Some((end, _)) => {
            let message = "コメントが長いので、先頭の 8000 文字だけです";
            view.warn("TRUNCATED", message, Some(at.into()));
            text[..end].into()
        }
        None => text,
    }
}

/// The last part of a path of either system.
pub fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// The parts of a request that are left out are the ones in `usual`.
fn parts<T: Copy>(asked: &Option<Vec<T>>, usual: &[T]) -> Vec<T> {
    asked.clone().unwrap_or_else(|| usual.to_vec())
}

/// `{"frame":…, "keyed":…, "value":…}`: the value of a track.
fn at_frame(frame: u32, keyed: bool, value: Value) -> Value {
    json!({ "frame": frame, "keyed": keyed, "value": value })
}

fn has_key<K: mds_formats::key_pool::Key>(
    pool: &mds_formats::key_pool::KeyPool<K>,
    frame: u32,
) -> bool {
    pool.track(0).any(|k| k.frame() == frame)
}
