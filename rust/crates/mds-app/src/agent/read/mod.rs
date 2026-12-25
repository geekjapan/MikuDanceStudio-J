//! The operations that only read. Each family has a file with its [`Reading`]s and their table
//! `OPS`; [`FAMILIES`] is all there is to add besides the file.
//!
//! An operation gets a [`View`], which has no way to change the scene.

pub mod accessory;
mod app;
mod bone;
pub mod camera;
pub mod effect;
mod file;
mod history;
mod keys;
pub mod model;
mod morph;
pub mod physics;
mod pose;
mod project;
pub mod scene;
pub mod selection;
mod track;

pub(super) const FAMILIES: &[&[Op]] = &[
    accessory::OPS,
    app::OPS,
    bone::OPS,
    camera::OPS,
    effect::OPS,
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

use super::handles::{fail, Handles};
use super::job::Job;
use super::sight::{broken_track, differs, turned, Sight};
use super::values;
use super::{Fail, Op, Prepared, When};
use crate::editor::Editor;
use mds_agent::args::{self, Arg, Types};
use mds_agent::error::{Code, OpError};
use mds_agent::rpc::Verb;
use mds_doc::scope::Scope;
use mds_doc::Document;
use mds_formats::path::{is_refusal, Access, Reason};
use mds_formats::pmm;
use mds_pose::model::Model as Posed;
use mds_scene::frame::evaluate_model;
use serde_json::{json, Value};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::ops::Deref;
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
    /// The last one of the session.
    pub job: Option<&'a Job>,
    sight: Sight<'a>,
    /// What is left of [`ROOM`]; below zero, of [`SPARE`].
    room: Cell<isize>,
    query: Cell<u64>,
    warnings: RefCell<Vec<Value>>,
    /// Goes into `blocked`, besides what the operation itself was refused.
    blocked: RefCell<Vec<PathBuf>>,
    /// The scene is that of a window.
    pub live: bool,
    seen: RefCell<Vec<Scope>>,
}

/// The device that would draw.
pub struct Gpu {
    pub name: String,
    pub max_texture_size: u32,
    pub max_buffer_size: u64,
    /// Whether the window can smooth its picture.
    pub antialias: bool,
}

impl Gpu {
    /// Refuses the model file `at` whose mesh the device cannot draw.
    pub fn check(&self, mesh: &mds_render::Mesh, at: &str) -> Result<(), Fail> {
        let (bytes, side) = mds_render::Renderer::needs(mesh);
        if bytes <= self.max_buffer_size && side <= self.max_texture_size {
            return Ok(());
        }
        let message = "モデルが大きすぎて、この画面の GPU では描けません";
        let mut e = fail(Code::Limit, at, message);
        e.detail = Some(format!(
            "buffer {bytes} of {} bytes, texture {side} of {} pixels",
            self.max_buffer_size, self.max_texture_size
        ));
        Err(e)
    }
}

pub struct Page {
    /// The place of the first one in the list that was asked for.
    pub start: usize,
    pub items: Vec<Value>,
    pub next: Option<String>,
}

impl<'a> Deref for View<'a> {
    type Target = Sight<'a>;
    fn deref(&self) -> &Sight<'a> {
        &self.sight
    }
}

impl<'a> View<'a> {
    pub fn new(
        editor: &'a Editor,
        egui: &'a egui::Context,
        opened: &'a Opened,
        access: &'a Access,
        gpu: &'a OnceCell<Option<Gpu>>,
        job: Option<&'a Job>,
        live: bool,
    ) -> View<'a> {
        View {
            editor,
            egui,
            opened,
            access,
            gpu,
            job,
            sight: Sight::new(&editor.doc, &opened.handles),
            room: Cell::new(ROOM as isize),
            query: Cell::default(),
            warnings: RefCell::default(),
            blocked: RefCell::default(),
            live,
            seen: RefCell::default(),
        }
    }

    /// The caller sees all of `scopes` in this result, and an edit of them is no longer in the way
    /// of what others did there before.
    pub fn sees(&self, scopes: impl IntoIterator<Item = Scope>) {
        self.seen.borrow_mut().extend(scopes);
    }

    /// All that the caller saw.
    pub fn seen(&self) -> Vec<Scope> {
        self.seen.take()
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
        let start = self.start(items.len(), cursor)?;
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
            next: self.next(next, items.len()),
        })
    }

    /// Where the page after `cursor` begins in a list of `count`.
    fn start(&self, count: usize, cursor: &Option<String>) -> Result<usize, Fail> {
        let query = self.query.get();
        match cursor {
            None => Ok(0),
            Some(cursor) => (cursor.split_once('.'))
                .filter(|(q, _)| u64::from_str_radix(q, 16) == Ok(query))
                .and_then(|(_, start)| start.parse().ok())
                .filter(|start| *start < count)
                .ok_or_else(|| {
                    let message = "続きの位置が、この読取りか今の場面のものではありません。cursor なしで読み直します";
                    fail(Code::StaleCursor, "cursor", message)
                }),
        }
    }

    /// The cursor of the page that begins at `next`.
    fn next(&self, next: usize, count: usize) -> Option<String> {
        let query = self.query.get();
        (next < count).then(|| format!("{query:016x}.{next}"))
    }

    /// The model as the physics last left it on screen.
    pub fn posed(&self, model: usize) -> Result<&'a Posed, Fail> {
        let slot = self.doc().pmm.models[model].slot;
        let mut all = self.editor.physics.scene.models.iter();
        all.find(|m| m.slot == slot)
            .ok_or_else(|| fail(Code::Internal, "", "モデルの姿勢がありません"))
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
            "kinect": self.live && cfg!(all(windows, feature = "dxopenni")),
            "live": self.live,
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

/// Where the file of the model at `m` is. One that was written where it may not be read counts as
/// refused, and no other file of its name stands for it.
pub fn model_file(doc: &Document, dir: &Path, m: usize) -> PathBuf {
    let Some(path) = doc.saved_to(m) else {
        return asset(dir, &doc.pmm.models[m].path.text).0;
    };
    mds_formats::path::is_file(path);
    path.to_owned()
}

pub fn gpu(cell: &OnceCell<Option<Gpu>>) -> Option<&Gpu> {
    let gpu = cell.get_or_init(|| {
        let gpu = mds_render::Gpu::new().ok().flatten()?;
        let limits = gpu.device().limits();
        Some(Gpu {
            name: gpu.adapter.clone(),
            max_texture_size: limits.max_texture_dimension_2d,
            max_buffer_size: limits.max_buffer_size,
            antialias: true,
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

/// Whether the models, or the camera in camera mode, show a value at the current frame that their
/// keys do not give. The pose of a bone that the physics moves is not one.
pub fn has_unregistered(editor: &Editor) -> bool {
    let frame = editor.current_frame();
    let camera_mode = editor.doc.pmm.settings.options[0] != 0;
    let mut models = editor.doc.pmm.models.iter();
    models.any(|m| is_model_unregistered(editor, m))
        || camera_mode && camera::is_unregistered(&editor.doc, frame).unwrap_or(false)
}

/// The same for the model `m` of the scene.
pub fn is_model_unregistered(editor: &Editor, m: &pmm::Model) -> bool {
    let Some(keyed) = evaluate_model(m, editor.current_frame()) else {
        return false;
    };
    let mut posed = editor.physics.scene.models.iter();
    let posed = posed.find(|p| p.slot == m.slot);
    let physical = |i: usize| {
        let bone = posed.and_then(|p| p.bones.get(i));
        bone.is_some_and(|b| b.has_rigid_body != 0)
    };
    let mut bones = m.bone_pose.iter().zip(&keyed.bones).enumerate();
    let mut parents = m.selector_pose.iter().zip(&keyed.selectors);
    bones.any(|(i, (now, key))| {
        let moved =
            differs(&now.translation, &key.translation) || turned(now.rotation, key.rotation);
        moved && !physical(i)
    }) || differs(&m.morph_pose, &keyed.morph_values)
        || m.ik_pose.iter().zip(&keyed.ik_enabled).any(|(a, b)| a != b)
        || parents.any(|(now, key)| now[2..] != [key.linked_model, key.linked_bone])
        || posed.is_some_and(|p| (p.visible != 0) != (keyed.visible != 0))
}

/// What has a value that no key holds at the current frame and that no picture shows, for a
/// warning: the light, the accessories and the self-shadow are always drawn from their keys. With
/// `live`, the view of the window, the light is that of the window.
pub fn unseen(editor: &Editor, handles: &Handles, live: bool) -> Vec<String> {
    let (doc, frame) = (&editor.doc, editor.current_frame());
    let mut unseen = Vec::new();
    let panel_light = live && doc.pmm.settings.options[0] == 0;
    if !panel_light && scene::is_light_unregistered(&doc.pmm, frame).unwrap_or(false) {
        unseen.push("照明".into());
    }
    let accessories = doc.pmm.accessories.iter();
    let moved: Vec<_> = accessories
        .filter(|a| accessory::is_unregistered(a, frame).unwrap_or(false))
        .filter_map(|a| handles.accessory(a.slot))
        .collect();
    if !moved.is_empty() {
        let rest = match moved.len() {
            0..=10 => String::new(),
            all => format!(" など {all} 個"),
        };
        let named = moved[..moved.len().min(10)].join(" ");
        unseen.push(format!("アクセサリ {named}{rest}"));
    }
    if scene::is_shadow_unregistered(doc, frame).unwrap_or(false) {
        unseen.push("セルフ影".into());
    }
    unseen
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
