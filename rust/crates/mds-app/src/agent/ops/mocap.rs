//! `mocap.set`, `mocap.start`, `mocap.record` and `mocap.stop`: motion from a sensor as keys.
//!
//! A sensor can be asked only from the thread of the window, and the recording runs on another. So
//! [`attend`] passes on what the sensor says at every pass, and the recording looks at that.
//!
//! Without a window no time goes by between the calls, so an input gives its samples only while it
//! is recorded. The same input makes the same keys every time.

use super::super::edit::why;
use super::super::handles::{fail, Handles};
use super::super::job::{End, Job, Landing, Progress, Stop};
use super::super::read::{file_fault, is_model_unregistered, shared};
use super::keys::{has_file, keys_fault};
use super::{alone, refused, Alone, Fail, Op, Stage, When, LAST_FRAME};
use crate::edit::load;
use crate::edit::mocap::{moves, Over, Take, Tracker};
use crate::editor::Editor;
use crate::revision::Conn;
use crate::ui::mocap::{self as window, State};
use mds_agent::args;
use mds_agent::args::{Arg, Int, Types};
use mds_agent::error::Code;
use mds_agent::spec::{Frame, FramesSource, MocapSource, Model, OniPath, ReadPath};
use mds_doc::retarget::Target;
use mds_doc::{Command, Document};
use mds_kinect::capture::TRACE_CAPACITY;
use mds_kinect::joints::{JOINT_COUNT, LOST};
use mds_kinect::session::CAPTURE_FPS_LIMIT;
use mds_kinect::virtual_sensor::Sample;
use mds_kinect::{KeyRegistration, Sensor, Session, Version, VirtualSensor};
use serde_json::{json, Value};
use std::ffi::CStr;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub(super) const OPS: &[Op] = &[
    alone::<MocapSet>(),
    alone::<MocapStart>(),
    alone::<MocapRecord>(),
    alone::<MocapStop>(),
];

args! {
    /// MoCap の左右反転、欠けたボーンの初期化、演者の表示を変える。録画中の変更は、次のサンプルから効く
    pub struct MocapSet {
        /// 左右反転。演者の左手をモデルの左手にする
        mirror: Option<bool>,
        /// 追えなくなった関節のボーンを初期化する
        reset_lost_bones: Option<bool>,
        /// 画面に演者を重ねて表示する。キーと絵には影響しない
        show_performer: Option<bool>,
    }
    /// 動きの追跡を始める。続けて mocap.record で録画する。virtual と {frames} はどこでも使える。device と {oni} は、センサーを使える Windows 版の、--allow-device で開いた画面だけ
    pub struct MocapStart {
        /// 動きの入力元。virtual は 120 サンプルで一周する見本
        source: MocapSource,
        /// 動きを付けるモデル
        model: Option<Model>,
        /// 1 秒あたりのサンプル数。平滑化の長さ(この 1/10 個の平均。10 未満はなし)と、秒読みの長さを決める。省略は 30。"device" と {oni} には渡せない
        sample_fps: Option<Int<1, 300>>,
        /// キーに登録していないモデルの値を捨てる
        discard_unregistered: bool = false,
    }
    /// 追跡中の動きを録画し、終わったら連続するフレームのボーンキーにする。1 サンプルが 1 フレームになる
    pub struct MocapRecord {
        /// 最初のサンプルのフレーム
        start_frame: Frame,
        /// 演者が見えてから録画を始めるまでのミリ秒。その間のサンプルはキーにならない。virtual と {frames} なら 0 でよい
        countdown_ms: Int<0, 60_000> = 4500,
        /// 録画を終えるサンプル数。省くと、入力が終わるか mocap.stop まで。最大 12600
        max_samples: Option<Int<1, { TRACE_CAPACITY as i64 }>>,
    }
    /// 録画と追跡を終える。録画した分はキーにする。人が画面で始めた追跡も終える
    pub struct MocapStop {
        /// 録画した分をキーにせずに捨てる
        discard: bool = false,
    }
}

/// The tracking that an agent started. That of the window is in [`window`], whose [`State`] says
/// for both whether there is one.
struct Tracking {
    tracker: Tracker,
    /// The slot of its model, and what tells that model from another one there.
    slot: u8,
    model: Arc<()>,
    source: Value,
    sample_fps: u32,
    /// How many samples are left of an input that is all there. The others come one by one.
    left: Option<u32>,
    /// What [`Take::state`] says while it is recorded, and the samples so far.
    recording: Option<(&'static str, u32)>,
}

/// Beside the state of the window. The thread that records has it, too.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Option<Tracking>>>);

/// The sensor behind a [`Relay`].
struct Device {
    sensor: Box<dyn Sensor>,
    relay: Relay,
    /// The limit of the display before it, if it changed that one.
    fps_limit: Option<f32>,
}

/// Only for the thread of the window.
fn device(egui: &egui::Context) -> Arc<Mutex<Option<Device>>> {
    let id = egui::Id::unique("mocap-agent-device");
    egui.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<Option<Device>>>>(id)
            .clone()
    })
}

/// A sensor as it was at the last pass of the window.
#[derive(Clone)]
struct Relay {
    version: Version,
    told: Arc<Mutex<Told>>,
}

struct Told {
    tracking: bool,
    ended: bool,
    joints: Sample,
    /// Nobody listens any more.
    stopped: bool,
}

impl Relay {
    fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Sensor for Relay {
    fn version(&self) -> Version {
        self.version
    }
    fn is_tracking(&mut self) -> bool {
        self.told().tracking
    }
    fn ended(&self) -> bool {
        self.told().ended
    }
    fn joint(&mut self, id: i32, slot: &mut [f32; 3]) {
        let told = self.told();
        let joint = usize::try_from(id).ok().and_then(|id| told.joints.get(id));
        *slot = joint.copied().unwrap_or(*slot);
    }
    fn draw_depth_map(&mut self, _: bool) {}
    fn stop(self: Box<Self>) {
        self.told().stopped = true;
    }
}

/// Lets a recording see `sensor` through what [`attend`] tells it.
fn relay(egui: &egui::Context, sensor: Box<dyn Sensor>, fps_limit: Option<f32>) -> Relay {
    let relay = Relay {
        version: sensor.version(),
        told: Arc::new(Mutex::new(Told {
            tracking: false,
            ended: false,
            joints: [[0.0, LOST, 0.0]; JOINT_COUNT],
            stopped: false,
        })),
    };
    let device = device(egui);
    *device.lock().unwrap_or_else(PoisonError::into_inner) = Some(Device {
        sensor,
        relay: relay.clone(),
        fps_limit,
    });
    relay
}

/// Asks the sensor of an agent, or ends it. Whether there is one: it is to be asked often.
pub(in crate::agent) fn attend(egui: &egui::Context, editor: &mut Editor) -> bool {
    let device = device(egui);
    let mut device = device.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(Device { sensor, relay, .. }) = device.as_mut() else {
        return false;
    };
    let mut told = relay.told();
    if !told.stopped {
        told.tracking = sensor.is_tracking();
        told.ended = sensor.ended();
        for (id, joint) in (0..).zip(&mut told.joints) {
            sensor.joint(id, joint);
        }
        return true;
    }
    drop(told);
    if let Some(ended) = device.take() {
        ended.sensor.stop();
        // Unless the person has chosen another one meanwhile.
        let limit = &mut editor.doc.pmm.view.fps_limit;
        *limit = ended
            .fps_limit
            .filter(|_| *limit == CAPTURE_FPS_LIMIT)
            .unwrap_or(*limit);
    }
    false
}

/// Ends the tracking of an agent.
pub(in crate::agent) fn end(egui: &egui::Context, editor: &mut Editor) {
    let shared = Shared::of(egui);
    let runs = shared.get().is_some();
    if runs {
        shared.end(egui);
    }
    attend(egui, editor);
}

impl Shared {
    fn of(egui: &egui::Context) -> Shared {
        let id = egui::Id::unique("mocap-agent");
        egui.data_mut(|d| d.get_temp_mut_or_default::<Shared>(id).clone())
    }

    fn get(&self) -> MutexGuard<'_, Option<Tracking>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn end(&self, egui: &egui::Context) {
        if let Some(tracking) = self.get().take() {
            tracking.tracker.sensor.stop();
        }
        window::update(egui, |s| (s.kinect, s.tracking) = (false, false));
    }
}

pub fn mocap_type(types: &mut Types) {
    shared!(types: Model MocapSource);
    types.insert("MocapState", "{running:bool, tracking:bool, source:MocapSource|null, model:Model|null, recording:null|{state:waiting|countdown|recording, samples:int}, mirror:bool, reset_lost_bones:bool, show_performer:bool} — running は追跡を始めてあること、tracking は最後のサンプルで人を追えたこと".into());
}

pub fn mocap_state(egui: &egui::Context, doc: &Document, handles: &Handles) -> Value {
    let shared = Shared::of(egui);
    let tracking = shared.get();
    form(&window::state(egui), tracking.as_ref(), doc, handles)
}

/// `MocapState`.
fn form(s: &State, tracking: Option<&Tracking>, doc: &Document, handles: &Handles) -> Value {
    let source = match (tracking, s.kinect) {
        (Some(t), _) => t.source.clone(),
        (None, true) if s.virtual_kinect => "virtual".into(),
        (None, true) => "device".into(),
        (None, false) => Value::Null,
    };
    let model = tracking.filter(|t| t.index(doc).is_some());
    let recording = tracking.and_then(|t| t.recording);
    json!({
        "running": s.kinect,
        "tracking": s.tracking,
        "source": source,
        "model": model.and_then(|t| handles.model(t.slot)),
        "recording": recording.map(|(state, samples)| json!({ "state": state, "samples": samples })),
        "mirror": s.mirror,
        "reset_lost_bones": s.lost_bone,
        "show_performer": s.red_man,
    })
}

impl Tracking {
    /// Where its model is, unless it is gone.
    fn index(&self, doc: &Document) -> Option<usize> {
        let index = doc.pmm.models.iter().position(|m| m.slot == self.slot)?;
        Arc::ptr_eq(doc.edit.models[index].identity(), &self.model).then_some(index)
    }
}

impl Alone for MocapSet {
    const NAME: &'static str = "mocap.set";
    const RETURNS: &'static str = "MocapState";
    const WHEN: When = When::Always;
    const BESIDE_JOB: bool = true;
    fn outputs(types: &mut Types) {
        mocap_type(types);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        let set = |s: &mut State| {
            let was = *s;
            s.mirror = self.mirror.unwrap_or(s.mirror);
            s.lost_bone = self.reset_lost_bones.unwrap_or(s.lost_bone);
            s.red_man = self.show_performer.unwrap_or(s.red_man);
            *s != was
        };
        let mut state = window::state(stage.egui);
        let changed = set(&mut state);
        if !stage.is_dry() {
            window::update(stage.egui, set);
        }
        let shared = Shared::of(stage.egui);
        let doc = &stage.editor.doc;
        let mut out = form(&state, shared.get().as_ref(), doc, &stage.handles);
        out["changed"] = changed.into();
        Ok(out)
    }
}

/// The samples of a file: `[[Vec3 × 23] | null]`.
fn samples(path: &Path) -> Result<Vec<Option<Sample>>, Fail> {
    const AT: &str = "source.frames";
    /// In mm. What is farther away is no performer, and its squares would not fit.
    const FARTHEST: f32 = 1e6;
    let data = load::read(path).map_err(|e| file_fault(AT, &e.path, &e.error))?;
    let unusable = |message: &str, detail: Option<String>| {
        let mut e = fail(Code::UnsupportedFile, AT, message);
        *e = e.got(&crate::agent::values::path(path));
        e.detail = detail;
        e
    };
    let samples: Vec<Option<Sample>> = serde_json::from_slice(&data).map_err(|e| {
        let message = "骨格の記録として読めません。形は [[[x,y,z] を 23 個] か null] の JSON です";
        unusable(message, Some(e.to_string()))
    })?;
    if samples.is_empty() {
        return Err(unusable("骨格の記録にサンプルがありません", None));
    }
    let far = |sample: &Option<Sample>| {
        let mut values = sample.iter().flatten().flatten();
        values.any(|v| v.abs() > FARTHEST)
    };
    if let Some(i) = samples.iter().position(far) {
        let message = "骨格の記録に、-1000000 から 1000000 mm の外の位置があります";
        return Err(unusable(message, Some(format!("sample {i}"))));
    }
    Ok(samples)
}

impl Alone for MocapStart {
    const NAME: &'static str = "mocap.start";
    const RETURNS: &'static str = "MocapState";
    fn outputs(types: &mut Types) {
        mocap_type(types);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        let shared = Shared::of(stage.egui);
        let mut state = window::state(stage.egui);
        if state.kinect {
            let message = "もう追跡しています。始め直すなら、先に mocap.stop で終えます";
            return Err(fail(Code::Recording, "", message));
        }
        let doc = &stage.editor.doc;
        let index = stage.handles.find_model(doc, &self.model)?;
        has_file(doc, index)?;
        let saved = &doc.pmm.models[index];
        let slot = saved.slot;
        let loose = is_model_unregistered(stage.editor, saved);
        if loose && !self.discard_unregistered {
            let message = "モデルに、キーに登録していない値があります。登録するか、捨ててよければ discard_unregistered:true を渡します";
            return Err(fail(Code::UnregisteredEdits, "", message));
        }
        let mut from_file = false;
        let (sensor, left): (Box<dyn Sensor>, _) = match &self.source {
            MocapSource::Virtual => (Box::new(VirtualSensor::demo()), None),
            MocapSource::Frames(FramesSource {
                frames: ReadPath(path),
            }) => {
                let samples = samples(Path::new(path))?;
                let left = samples.len() as u32;
                (
                    Box::new(VirtualSensor::replay(samples.into_iter())),
                    Some(left),
                )
            }
            MocapSource::Device => (self.open(stage, None)?, None),
            MocapSource::Oni(file) => {
                from_file = true;
                (self.open(stage, Some(&file.oni))?, None)
            }
        };
        let mut posed = stage.editor.physics.scene.models.iter();
        let posed = posed.find(|m| m.slot == slot);
        let version = sensor.version();
        let still = posed.is_some_and(|posed| !moves(version.code(), saved, posed));
        let limit = doc.pmm.view.fps_limit;
        let (session, shown) = Session::start(version, from_file, limit);
        let sensor = match self.source {
            MocapSource::Device | MocapSource::Oni(_) if !stage.is_dry() => {
                Box::new(relay(stage.egui, sensor, from_file.then_some(limit)))
            }
            _ => sensor,
        };
        let model = doc.edit.models[index].identity().clone();
        let tracking = Tracking {
            tracker: Tracker::new(sensor, session, Some(&model)),
            slot,
            model,
            source: MocapSource::json(&self.source),
            sample_fps: self.sample_fps.map_or(SAMPLE_FPS, |fps| fps as u32),
            left,
            recording: None,
        };
        (state.kinect, state.tracking) = (true, false);
        let mut out = form(&state, Some(&tracking), doc, &stage.handles);
        out["changed"] = true.into();
        if still {
            let message = "センター、上半身、左腕などの標準の名前のボーンがないので、録画してもキーはできません";
            stage.warn("NO_STANDARD_BONES", message, "model");
        }
        if !stage.is_dry() {
            if from_file {
                let limit = |e: &mut Editor| e.doc.pmm.view.fps_limit = shown;
                stage.editor.look(stage.conn, limit);
            }
            if loose {
                stage.editor.look(stage.conn, |e| {
                    e.doc.seek_posed(index, &mut e.physics.scene.models);
                    e.physics.reset_models(&[slot]);
                });
            }
            *shared.get() = Some(tracking);
            window::update(stage.egui, |s| (s.kinect, s.tracking) = (true, false));
        }
        Ok(out)
    }
}

/// The samples in a second of a sensor, and of the others if nobody says how many.
const SAMPLE_FPS: u32 = 30;

impl MocapStart {
    /// The sensor of this machine, or what `oni` holds.
    fn open(&self, stage: &Stage, oni: Option<&OniPath>) -> Result<Box<dyn Sensor>, Fail> {
        let Some(visitor) = stage.visitor else {
            let message = "実機と .oni は、開いている画面でだけ使えます。画面なしでは virtual か {frames} を使います";
            return Err(fail(Code::LiveOnly, "source", message));
        };
        if self.sample_fps.is_some() {
            let message = "実機と .oni のサンプルは 30 fps と決まっています。sample_fps を外します";
            return Err(fail(Code::BadArgs, "sample_fps", message));
        }
        let path = oni.map(|OniPath(path)| {
            // What the driver takes is the code page of Windows.
            let raw = mds_doc::fixed_path(path).raw;
            let text = CStr::from_bytes_until_nul(&raw).unwrap_or_default();
            if mds_formats::text::decode_sjis(text.to_bytes()) != *path {
                let message =
                    "センサーのドライバーが読めるパスは、Shift_JIS で表せる 255 バイトまでです";
                return Err(fail(Code::BadArgs, "source.oni", message));
            }
            let path = Path::new(path);
            mds_formats::path::open(path).map_err(|e| file_fault("source.oni", path, &e))?;
            Ok(text.to_owned())
        });
        let path = path.transpose()?;
        if !visitor.device {
            let message = "この画面では、センサーの利用が許可されていません。画面を --allow-device で起動してもらいます";
            return Err(fail(Code::DeviceDenied, "source", message));
        }
        if !cfg!(all(windows, feature = "dxopenni")) {
            let message =
                "この版のアプリは、センサーと .oni を使えません。virtual か {frames} を使います";
            return Err(fail(Code::LiveOnly, "source", message));
        }
        if stage.is_dry() {
            // To open it is what could fail, but its lamp goes on then.
            return Ok(Box::new(VirtualSensor::demo()));
        }
        window::open(stage.egui, path.as_deref()).map_err(|e| {
            let mut fault = fail(Code::Internal, "source", "センサーを始められません");
            fault.detail = Some(e);
            fault
        })
    }
}

/// `MocapResult`.
fn result(model: &str, from: u32, samples: u32, keys: usize, stopped_by: &str) -> Value {
    json!({
        "model": model,
        "from": from,
        "to": (samples > 0).then(|| from + samples - 1),
        "samples": samples,
        "keys": keys,
        "stopped_by": stopped_by,
    })
}

fn result_type(types: &mut Types) {
    shared!(types: Model Frame);
    types.insert("MocapResult", "{model:Model, from:Frame, to:Frame|null, samples:int, keys:int, stopped_by:limit|stop|end_of_input|lost_tracking} — to は、録画できたサンプルがなければ null".into());
}

impl Alone for MocapRecord {
    const NAME: &'static str = "mocap.record";
    const RETURNS: &'static str = "{job:str|null, state:running|null, total:int}";
    fn outputs(types: &mut Types) {
        // What `job` returns in the end.
        result_type(types);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        let shared = Shared::of(stage.egui);
        let room = (LAST_FRAME + 1 - self.start_frame) as u32;
        let start = self.start_frame as u32;
        let asked = self.max_samples.map(|n| n as u32);
        if asked.is_some_and(|n| n > room) {
            let message = format!("start_frame から最後のフレームまでは {room} サンプルです");
            return Err(fail(Code::BadArgs, "max_samples", &message));
        }
        let longest = asked.unwrap_or(TRACE_CAPACITY as u32).min(room);
        let doc = &stage.editor.doc;
        let (slot, index, fps, left) = {
            let tracking = shared.get();
            let Some(t) = tracking.as_ref() else {
                let message = "追跡していません。先に mocap.start を呼びます";
                return Err(fail(Code::BadArgs, "", message));
            };
            let Some(index) = t.index(doc) else {
                let message = "追跡を始めたときのモデルがありません。mocap.stop で終えてから、mocap.start で選び直します";
                return Err(fail(Code::NotFound, "", message));
            };
            (t.slot, index, t.sample_fps, t.left)
        };
        let wait = (self.countdown_ms as u32 * fps).div_ceil(1000);
        if left.is_some() && wait > 0 {
            let message = format!(
                "人が見えてから {wait} サンプルは、秒読みに使うのでキーになりません。初めからキーにするなら countdown_ms:0 を渡します"
            );
            stage.warn("SAMPLES_SKIPPED", &message, "countdown_ms");
        }
        let total = left.map_or(longest, |left| longest.min(left.saturating_sub(wait)));
        if stage.is_dry() {
            return Ok(json!({ "changed": true, "job": null, "state": null, "total": total }));
        }

        // Where the ankle is lost, the pose of the first frame stays.
        let mut copy = stage.editor.doc.clone();
        copy.pmm.timeline.current_frame = start as i32;
        let mut posed = stage.editor.physics.scene.models.clone();
        copy.seek_posed(index, &mut posed);
        let posed = posed.into_iter().find(|m| m.slot == slot);
        let posed = posed.ok_or_else(|| refused("no pose of the model".into()))?;
        let film = Film {
            take: Take::new(
                copy.edit.models[index].identity().clone(),
                copy.pmm.models.swap_remove(index),
                posed,
                fps,
                wait,
                longest,
            ),
            shared: shared.clone(),
            egui: stage.egui.clone(),
            pace: left.is_none().then_some(fps),
            slot,
            model: stage.handles.model(slot).unwrap_or_default(),
            handles: stage.handles.clone(),
            start,
            conn: stage.conn.clone(),
        };
        // At once: `mocap.stop` may come before the first sample.
        let tell = |recording| {
            if let Some(t) = shared.get().as_mut() {
                t.recording = recording;
            }
        };
        tell(Some(("waiting", 0)));
        let id = stage.jobs.next();
        let job = Job::start(id, total, true, move |progress| film.run(progress));
        let mut job = job.map_err(|e| {
            tell(None);
            let mut fault = fail(Code::Internal, "", "録画を始められません");
            fault.detail = Some(e.to_string());
            fault
        })?;
        job.is_mocap = true;
        let mut out = job.status();
        stage.jobs.begin(job);
        if let Some(out) = out.as_object_mut() {
            out.remove("done");
        }
        // It is over when `job` says so, however soon that is.
        (out["changed"], out["state"]) = (true.into(), "running".into());
        Ok(out)
    }
}

/// A recording on its way to the thread that makes it.
struct Film {
    take: Take,
    shared: Shared,
    egui: egui::Context,
    /// The samples in a second, for an input that has no end: someone is to stop it in time.
    pace: Option<u32>,
    slot: u8,
    model: String,
    handles: Handles,
    start: u32,
    /// Its agent, with what that one knew when it began. Whatever it reads until the end, the keys
    /// are none that go by it.
    conn: Conn,
}

impl Film {
    fn run(mut self, progress: &Progress) -> End {
        let stopped_by = match self.film(progress) {
            Ok(over) => over,
            Err(Stop::Keep) => "stop",
            Err(Stop::Discard) => {
                self.shared.end(&self.egui);
                return End::Cancelled(None);
            }
        };
        let (samples, keys) = {
            let mut tracking = self.shared.get();
            let Some(t) = tracking.as_mut() else {
                return End::Cancelled(None);
            };
            t.recording = None;
            let samples = t.tracker.samples(&t.model);
            (samples, self.take.keys(&t.tracker, self.start))
        };
        // As in the window, who is lost in the countdown can come back for the next one.
        if samples > 0 || stopped_by != "lost_tracking" {
            self.shared.end(&self.egui);
        }
        // A leg without a length has no scale, and no PMM is to hold what comes of that.
        let mut values = keys
            .iter()
            .flat_map(|k| k.position.iter().chain(&k.rotation));
        if values.any(|v| !v.is_finite()) {
            let message = "関節が 1 点に重なっていて動きを計算できないので、キーにしませんでした。骨格の記録の座標を確かめます";
            return End::Failed(fail(Code::UnsupportedFile, "", message));
        }
        let result = result(&self.model, self.start, samples, keys.len(), stopped_by);
        match keys.is_empty() {
            true => End::Done(result),
            false => End::Lands(self.register(samples, keys, result)),
        }
    }

    /// Records until it is over or somebody stops it.
    fn film(&mut self, progress: &Progress) -> Result<&'static str, Stop> {
        let began = Instant::now();
        for n in 0u32.. {
            let due = self.pace.map(|fps| {
                let after = Duration::from_secs(1) * n / fps;
                began + after
            });
            wait(progress, due)?;
            let options = window::state(&self.egui);
            let mut tracking = self.shared.get();
            let Some(t) = tracking.as_mut() else {
                break;
            };
            let over = self
                .take
                .sample(&mut t.tracker, options.mirror, options.lost_bone);
            t.left = t.left.map(|left| left.saturating_sub(1));
            let samples = t.tracker.samples(&t.model);
            t.recording = Some((self.take.state(), samples));
            drop(tracking);
            let seen = self.take.tracking;
            window::update(&self.egui, |s| s.tracking = seen);
            progress.tell(samples);
            match over {
                Some(Over::Limit) => return Ok("limit"),
                Some(Over::EndOfInput) => return Ok("end_of_input"),
                Some(Over::LostTracking) => return Ok("lost_tracking"),
                None => {}
            }
        }
        Err(Stop::Discard)
    }

    /// The keys as one edit of the caller. The frame and the selection of the person stay.
    fn register(self, samples: u32, keys: Vec<KeyRegistration>, result: Value) -> Landing {
        let Film {
            slot,
            handles,
            start,
            mut conn,
            ..
        } = self;
        Box::new(move |editor| {
            conn.ops = vec![MocapRecord::NAME];
            let mut fault = None;
            let command = Command::RegisterKinectCapture {
                frame: start,
                samples,
                keys,
            };
            let done = editor.transact(&mut conn, |tx| {
                tx.at(Target::Model(slot), start)?;
                tx.run(command).map_err(|e| {
                    let detail = e.to_string();
                    fault = Some(keys_fault(e));
                    detail
                })
            });
            match done {
                Ok(()) => Ok(result),
                Err(e) => Err(fault.unwrap_or_else(|| why(e, editor, &handles))),
            }
        })
    }
}

/// Until `due`, unless somebody stops the job.
fn wait(progress: &Progress, due: Option<Instant>) -> Result<(), Stop> {
    const LOOK: Duration = Duration::from_millis(20);
    loop {
        if let Some(stop) = progress.stop() {
            return Err(stop);
        }
        let left = due.map_or(Duration::ZERO, |due| due.duration_since(Instant::now()));
        if left.is_zero() {
            return Ok(());
        }
        std::thread::sleep(left.min(LOOK));
    }
}

impl Alone for MocapStop {
    const NAME: &'static str = "mocap.stop";
    const RETURNS: &'static str = "{stopped:bool, registered?:MocapResult, discarded_samples?:int}";
    const WHEN: When = When::Always;
    const BESIDE_JOB: bool = true;
    fn outputs(types: &mut Types) {
        result_type(types);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        // The tracking ends before the job does, whose keys are still to come then.
        let recording = stage.jobs.running().filter(|job| job.is_mocap);
        let running = recording.is_some() || window::state(stage.egui).kinect;
        let mut out = json!({ "changed": running, "stopped": running });
        if !running || stage.is_dry() {
            return Ok(out);
        }
        let shared = Shared::of(stage.egui);
        if window::is_of_person(stage.egui) {
            stage
                .editor
                .look(stage.conn, |e| window::stop(e, stage.egui));
            return Ok(out);
        }
        if let Some(job) = recording {
            job.stop(match self.discard {
                true => Stop::Discard,
                false => Stop::Keep,
            });
            job.wait(None, || false);
            job.land(stage.editor);
            match job.outcome().filter(|_| !self.discard) {
                Some(Ok(result)) => out["registered"] = result,
                Some(Err(e)) => {
                    shared.end(stage.egui);
                    return Err(e);
                }
                None => out["discarded_samples"] = job.status()["done"].clone(),
            }
        }
        shared.end(stage.egui);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mds_kinect::Fake;

    /// A driver answers only the thread that opened it, and takes the limit of the display along.
    #[test]
    fn a_sensor_is_asked_and_ended_by_its_own_thread() {
        let egui = egui::Context::default();
        let mut editor = Editor::empty();
        editor.doc.pmm.view.fps_limit = CAPTURE_FPS_LIMIT;
        let (sensor, handle) = Fake::start(Version::V150);
        let mut far = relay(&egui, sensor, Some(60.0));
        assert!(!far.is_tracking());
        handle.state().joints[3] = [1.0, 2.0, 3.0];
        assert!(attend(&egui, &mut editor));
        handle.take_reads();
        let far = std::thread::spawn(move || {
            let mut slot = [0.0; 3];
            far.joint(3, &mut slot);
            assert!(far.is_tracking());
            Box::new(far).stop();
            slot
        });
        assert_eq!(far.join().unwrap(), [1.0, 2.0, 3.0]);
        assert!(handle.take_reads().is_empty());
        assert!(!handle.state().stopped);
        assert!(!attend(&egui, &mut editor));
        assert!(handle.state().stopped);
        assert_eq!(editor.doc.pmm.view.fps_limit, 60.0);
        // Nor is there anything left to end.
        end(&egui, &mut editor);
    }
}
