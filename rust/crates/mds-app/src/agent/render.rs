//! The pictures of `render`, of the `preview` of an edit and of `image.save`. They are drawn from
//! copies of the editor on a thread that keeps its device between the calls, so that nothing of
//! the scene moves.

mod sheet;

use super::edit::warning;
use super::export::Halt;
use super::handles::{fail, Handles, Names};
use super::job::Progress;
use super::open::missing_files;
use super::read::{has_unregistered, name_blocked, size, unseen, Source};
use super::values::radians;
use super::Fail;
use crate::editor::{Editor, Fixed, Step};
use crate::scene::{self, output_frame};
use base64::{engine::general_purpose::STANDARD, Engine};
use mds_agent::error::Code;
use mds_agent::spec::{self, Located, RenderDisplay, RenderPhysics, ShotCamera};
use mds_doc::{CameraAnchors, CameraControls, CameraViewPreset, Command, Document};
use mds_formats::path::Access;
use mds_mmert::{Gpu, Shaders};
use mds_render::{Renderer, Stage, PIXEL_OFFSET_D3D9};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Of the frame steps, as a recording at this rate makes them.
const FPS: f32 = 30.0;
/// One pump of a window.
pub const PUMP: f32 = 1.0 / 60.0;
/// The pumps after which the bodies hang still.
const SETTLE: u32 = 30;
/// How many frames before the picture `preroll` starts.
pub const PREROLL: u32 = 300;
/// The longest side of an answer's picture, and of its file in bytes.
const SHEET: u32 = 1536;
const BYTES: usize = 250_000;
/// An edit whose preview would take longer than the first does with less physics, one that would
/// take longer than the second does without the preview. A `render` has the second only: then a job
/// goes on with it.
const HURRY: Duration = Duration::from_secs(10);
const PATIENCE: Duration = Duration::from_secs(20);
/// The first steps say little about the rest.
const TRUST: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, PartialEq)]
pub enum Physics {
    /// As the bones of the scene are now.
    Live,
    Settled,
    None,
    FromStart,
    Preroll,
}

impl Physics {
    pub fn text(self) -> &'static str {
        match self {
            Physics::Live => "live",
            Physics::Settled => "settled",
            Physics::None => "none",
            Physics::FromStart => "from_start",
            Physics::Preroll => "preroll",
        }
    }
}

impl From<RenderPhysics> for Physics {
    fn from(physics: RenderPhysics) -> Physics {
        match physics {
            RenderPhysics::FromStart => Physics::FromStart,
            RenderPhysics::Preroll => Physics::Preroll,
            RenderPhysics::Settled => Physics::Settled,
            RenderPhysics::None => Physics::None,
        }
    }
}

/// What to draw.
#[derive(Clone)]
pub struct Take {
    /// Ascending.
    pub frames: Vec<u32>,
    /// The frame among them that is drawn without moving to it, because it shows values that no
    /// key holds.
    pub unmoved: Option<u32>,
    pub from: u32,
    pub physics: Physics,
    pub camera: ShotCamera,
    pub effects: bool,
    pub size: [u32; 2],
    /// Without the background, where the format can leave it out.
    pub clear: bool,
    /// Keep the effect target's alpha for a still PNG.
    pub preserve_effect_alpha: bool,
    pub display: Option<RenderDisplay>,
    /// Slots of models and their bones.
    pub locate: Vec<(u8, usize)>,
    /// Rather an answer soon than each frame that an effect would have seen.
    pub hurry: bool,
}

pub struct Shot {
    pub frame: u32,
    pub rgba: Vec<u8>,
    points: Vec<Point>,
}

/// Where a bone is: pixels from the top left, where the center of the first pixel is (0.5, 0.5).
struct Point {
    at: [f32; 2],
    behind: bool,
}

/// What came of a [`Take`].
pub struct Film {
    pub shots: Vec<Shot>,
    /// Not the one that was asked for when no frame was moved to, or in a hurry.
    pub physics: Physics,
    pub effects: bool,
    pub warnings: Vec<Value>,
    pub blocked: Vec<PathBuf>,
    /// The frames that show another in part ([`Step::frame`]).
    behind: Vec<u32>,
}

/// Why there is no [`Film`].
enum Missed {
    /// It would take too long for one call.
    Slow(Fail),
    Fault(Fail),
    /// The job was told to stop.
    Stopped,
}

impl From<Fail> for Missed {
    fn from(e: Fail) -> Missed {
        Missed::Fault(e)
    }
}

impl Missed {
    fn fault(self) -> Fail {
        match self {
            Missed::Slow(e) | Missed::Fault(e) => e,
            Missed::Stopped => broken("止められました".into()),
        }
    }
}

/// The same for a caller, who may have a job that draws it when it only takes too long.
pub struct Undrawn {
    pub why: Fail,
    pub later: Option<Later>,
}

impl From<Fail> for Undrawn {
    fn from(why: Fail) -> Undrawn {
        Undrawn { why, later: None }
    }
}

/// What a job does to come by a `T`.
pub type Slow<T> = Box<dyn FnOnce(&Progress) -> Result<T, Halt> + Send>;

type Task = Box<dyn FnOnce(&mut Kept) + Send>;

/// The thread that draws. It starts with the first picture.
pub struct Studio {
    thread: RefCell<Option<(Sender<Task>, JoinHandle<()>)>>,
    /// The effects that were compiled, for the jobs, too.
    pub shaders: Shaders,
    /// What a call may take: [`PATIENCE`], but in tests.
    pub patience: Duration,
}

impl Default for Studio {
    fn default() -> Studio {
        Studio {
            thread: RefCell::default(),
            shaders: Shaders::default(),
            patience: PATIENCE,
        }
    }
}

impl Drop for Studio {
    /// The driver must not run on while the process ends.
    fn drop(&mut self) {
        if let Some((tasks, thread)) = self.thread.take() {
            drop(tasks);
            let _ = thread.join();
        }
    }
}

impl Studio {
    /// Draws `take` from `editor` as it stands.
    pub fn draw(&self, editor: &Editor, take: Take) -> Result<Film, Undrawn> {
        let film = self.begin(editor, take, |film| film)?;
        film.recv().unwrap_or_else(|_| Err(gone().into()))
    }

    /// Begins to draw `take` from `editor` as it stands, and sends what `then` makes of it on the
    /// thread that draws.
    pub fn begin<T: Send + 'static>(
        &self,
        editor: &Editor,
        take: Take,
        then: impl FnOnce(Result<Film, Undrawn>) -> T + Send + 'static,
    ) -> Result<Receiver<T>, Fail> {
        let base = Base::of(editor, &take).map_err(broken)?;
        let access = Access::current();
        let (done, film) = channel();
        let (patience, shaders) = (self.patience, self.shaders.clone());
        let task: Task = Box::new(move |kept| {
            let mut draw = || {
                let film = || kept.film(&base, &take, patience, None);
                let drawn = access.enter(|| catch_unwind(AssertUnwindSafe(film)));
                let drawn = drawn
                    .unwrap_or_else(|_| Err(broken("描画の途中で異常が起きました".into()).into()));
                // Not from the look at the files beside the scene that came before.
                let refused = access.take_refused().into_iter();
                let blocked = refused.map(|r| r.path).collect();
                let failed = matches!(&drawn, Err(Missed::Fault(e)) if e.code == Code::Internal);
                // The device may be lost, and then it draws nothing any more.
                let old = failed && kept.device.take().is_some_and(|device| device.used);
                (drawn.map(|film| Film { blocked, ..film }), old)
            };
            let drawn = match draw() {
                // It was lost between the calls, if a new one can draw this.
                (Err(_), true) => draw().0,
                (drawn, _) => drawn,
            };
            let drawn = drawn.map_err(|e| match e {
                Missed::Slow(why) => Undrawn {
                    why,
                    later: Some(Later::of(base, take, &shaders)),
                },
                e => e.fault().into(),
            });
            let _ = done.send(then(drawn));
        });
        let mut thread = self.thread.borrow_mut();
        let (tasks, _) = match &mut *thread {
            Some(running) => running,
            none => none.insert(start(&self.shaders).map_err(|e| broken(e.to_string()))?),
        };
        let _ = tasks.send(task);
        Ok(film)
    }

    /// The same for a job, which takes as long as it takes.
    pub fn later(&self, editor: &Editor, take: Take) -> Result<Later, Fail> {
        let base = Base::of(editor, &take).map_err(broken)?;
        Ok(Later::of(base, take, &self.shaders))
    }
}

impl Later {
    fn of(base: Base, take: Take, shaders: &Shaders) -> Later {
        let runs = runs(&take, take.physics);
        let every = base.looks_back();
        let passes = |run: &Run| run.steps() + run.draws(every);
        let mut kept = Kept::new(shaders);
        Later {
            total: runs.iter().map(passes).sum(),
            film: Box::new(move |progress| {
                let film = kept.film(&base, &take, PATIENCE, Some(progress));
                let film = film.map_err(|e| match e {
                    Missed::Stopped => Halt::Stopped,
                    e => Halt::Failed(e.fault()),
                })?;
                let refused = Access::current().take_refused().into_iter();
                let blocked = refused.map(|r| r.path).collect();
                Ok(Film { blocked, ..film })
            }),
        }
    }
}

/// A [`Film`] that a job draws.
pub struct Later {
    /// The passes of the physics and the pictures.
    pub total: u32,
    pub film: Slow<Film>,
}

#[cfg(test)]
impl Studio {
    /// As a driver that starts again leaves the device.
    pub fn lose_device(&self) {
        let thread = self.thread.borrow();
        let (tasks, _) = thread.as_ref().expect("it has drawn");
        let lose = |kept: &mut Kept| kept.device.as_ref().unwrap().gpu.device.destroy();
        tasks.send(Box::new(lose)).unwrap();
    }

    /// How often it has compiled an effect.
    fn compiled(&self) -> usize {
        self.shaders.added()
    }
}

fn start(shaders: &Shaders) -> std::io::Result<(Sender<Task>, JoinHandle<()>)> {
    let (tasks, inbox) = channel::<Task>();
    let mut kept = Kept::new(shaders);
    let thread = std::thread::Builder::new()
        .name("agent-render".into())
        // As much as the main thread has: the effects are read by recursion.
        .stack_size(8 << 20)
        .spawn(move || {
            for task in inbox {
                task(&mut kept);
            }
        })?;
    Ok((tasks, thread))
}

/// Instead of what [`Studio::begin`] was to send.
pub fn gone() -> Fail {
    broken("描画のスレッドが終わりました".into())
}

fn broken(detail: String) -> Fail {
    let mut e = fail(Code::Internal, "", "描けませんでした");
    e.detail = Some(detail);
    e
}

pub fn no_gpu() -> Fail {
    let message = "描画に使える GPU がありません。編集と保存はできます";
    fail(Code::NoGpu, "", message)
}

/// `take` with `physics` would take `whole`: what makes it shorter.
fn too_slow(whole: Duration, take: &Take, physics: Physics, effects: bool) -> Fail {
    let mut ways = Vec::new();
    let last = take.frames.last().copied().unwrap_or(take.from);
    if physics == Physics::FromStart && take.from < last {
        ways.push("from を遅らせる");
    }
    if take.frames.len() > 1 {
        ways.push("frames を減らす");
    }
    ways.extend(match physics {
        Physics::FromStart => Some("physics を \"preroll\" か \"settled\" にする"),
        Physics::Preroll => Some("physics を \"settled\" にする"),
        Physics::Settled => Some("physics を \"none\" にする"),
        Physics::Live | Physics::None => None,
    });
    if effects {
        ways.push("effects:false にする");
    }
    ways.push("size を小さくする");
    let message = format!(
        "描き終わるまで {} 秒ほどかかりそうです。20 秒までにします。次のどれかで短くなります: {}",
        whole.as_secs(),
        ways.join("、")
    );
    let at = match physics {
        Physics::FromStart => "from",
        Physics::Preroll | Physics::Settled => "physics",
        Physics::Live | Physics::None => "frames",
    };
    fail(Code::Limit, at, &message)
}

/// The copy that every run of frames starts from.
struct Base {
    editor: Editor,
    fixed: Option<Fixed>,
}

impl Base {
    fn of(editor: &Editor, take: &Take) -> Result<Base, String> {
        let mut copy = editor.fork()?;
        copy.mme.switches.enabled &= take.effects;
        let fixed = match &take.camera {
            ShotCamera::Track => None,
            ShotCamera::Live => Some(Fixed {
                camera: *editor.camera_frame(),
                offset: editor.camera_offset(),
                target: scene::state_camera(&editor.doc).target,
                light: Some(editor.light(editor.shown_frame())?),
            }),
            preset => Some(view_of(preset)?),
        };
        if take.camera != ShotCamera::Live {
            copy.apply(Command::SelectCameraMode)?;
        }
        if take.physics == Physics::Live {
            match editor.physics.settling() {
                true => copy.physics.tick(0.0)?,
                false => {
                    let shown = &editor.physics.scene.models;
                    copy.physics.scene.models.clone_from(shown);
                }
            }
        }
        Ok(Base {
            editor: copy,
            fixed,
        })
    }

    /// Whether a picture depends on the ones before it.
    fn looks_back(&self) -> bool {
        self.editor.mme.draws_effects() || matches!(self.editor.doc.pmm.view.capture_mode, 1 | 2)
    }
}

/// The view that a preset or the caller's numbers mean, whatever the camera of the scene does.
fn view_of(camera: &ShotCamera) -> Result<Fixed, String> {
    let mut controls = CameraControls {
        target: [0.0; 3],
        rotation: [0.0; 3],
        distance: -45.0,
        fov_deg: 30.0,
        orthographic: false,
    };
    let mut offset = [0.0; 2];
    let mut preset = |preset: CameraViewPreset, height: f32| {
        preset.apply(&mut controls);
        offset[1] = height;
    };
    match camera {
        ShotCamera::Front => preset(CameraViewPreset::Front, 10.0),
        ShotCamera::Back => preset(CameraViewPreset::Back, 10.0),
        ShotCamera::Left => preset(CameraViewPreset::Left, 10.0),
        ShotCamera::Right => preset(CameraViewPreset::Right, 10.0),
        ShotCamera::Top => preset(CameraViewPreset::Top, 0.0),
        ShotCamera::Bottom => preset(CameraViewPreset::Bottom, 0.0),
        ShotCamera::NearGround => {
            preset(CameraViewPreset::Bottom, 0.0);
            controls.distance = -30.0;
        }
        ShotCamera::View(view) => {
            // The signs of the camera panel.
            let [x, y, z] = view.rotation_deg.map(|degrees| radians(degrees, 0.0));
            controls = CameraControls {
                target: view.position,
                rotation: [-x, y, z],
                distance: -view.distance,
                fov_deg: view.fov_deg as f32,
                orthographic: view.orthographic,
            };
        }
        ShotCamera::Track | ShotCamera::Live => unreachable!("they have no fixed numbers"),
    }
    let mut doc = Document::startup();
    let mut apply = |command: Command| doc.apply(command).map_err(|e| e.to_string());
    apply(Command::SelectCameraMode)?;
    apply(controls.into())?;
    let frame = doc.prepare_camera_frame(CameraAnchors::default(), false);
    Ok(Fixed {
        camera: scene::camera_frame(frame),
        offset,
        target: controls.target,
        light: None,
    })
}

/// Frames that one copy of the scene reaches one after the other.
struct Run {
    /// Without moving to the frame.
    stays: bool,
    physics: Physics,
    start: u32,
    frames: Vec<u32>,
}

impl Run {
    /// Passes of the physics.
    fn steps(&self) -> u32 {
        match self.physics {
            Physics::Live => 0,
            Physics::None => 1,
            Physics::Settled => SETTLE,
            Physics::FromStart | Physics::Preroll => self.last() - self.start,
        }
    }

    /// Pictures. With `every` the ones between the frames count, too.
    fn draws(&self, every: bool) -> u32 {
        match self.physics {
            Physics::FromStart | Physics::Preroll if every => self.steps() + 1,
            _ => self.frames.len() as u32,
        }
    }

    fn last(&self) -> u32 {
        self.frames.last().copied().unwrap_or(self.start)
    }
}

/// How `take` is drawn with `physics`. A picture must not depend on the others that were asked
/// for, except in a hurry.
fn runs(take: &Take, physics: Physics) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for &frame in &take.frames {
        let stays = take.unmoved == Some(frame) || physics == Physics::Live;
        let start = match physics {
            _ if stays => frame,
            Physics::FromStart => take.from,
            Physics::Preroll => take.from.max(frame.saturating_sub(PREROLL)),
            _ => frame,
        };
        let goes_on = match physics {
            _ if stays => None,
            Physics::FromStart => runs.iter_mut().find(|run| !run.stays),
            Physics::Preroll if take.hurry => {
                let last = runs.iter_mut().rfind(|run| !run.stays);
                last.filter(|run| start <= run.last())
            }
            _ => None,
        };
        match goes_on {
            Some(run) => run.frames.push(frame),
            None => runs.push(Run {
                stays,
                physics: match physics {
                    Physics::FromStart | Physics::Preroll if stays => Physics::Settled,
                    physics => physics,
                },
                start,
                frames: vec![frame],
            }),
        }
    }
    runs
}

/// How long the pictures of a take may take.
struct Pace<'a> {
    /// The job that draws them takes as long as it takes.
    job: Option<&'a Progress>,
    passes: u32,
    limit: Duration,
    steps: Part,
    /// The first picture of each run, with which its effects load.
    firsts: Part,
    draws: Part,
    /// Whether the next picture is the first of a run.
    starts: bool,
}

/// One kind of work.
struct Part {
    /// What is counted.
    total: u32,
    done: u32,
    spent: Duration,
    /// Whether the next one is not.
    skips: bool,
}

impl Part {
    fn new(passes: u32, skips: bool) -> Part {
        Part {
            total: passes.saturating_sub(skips.into()),
            done: 0,
            spent: Duration::ZERO,
            skips,
        }
    }

    fn whole(&self) -> Duration {
        match self.done {
            0 => Duration::ZERO,
            done => self.spent.mul_f64(f64::from(self.total) / f64::from(done)),
        }
    }
}

enum Stop {
    /// All of it would take this long.
    Slow(Duration),
    /// The job was told to.
    Halted,
    Broken(String),
}

impl From<String> for Stop {
    fn from(e: String) -> Stop {
        Stop::Broken(e)
    }
}

impl<'a> Pace<'a> {
    /// The first step and the first picture of all are not counted: they say little of the rest.
    fn new(limit: Duration, runs: &[Run], every: bool, job: Option<&'a Progress>) -> Pace<'a> {
        let firsts = runs.len() as u32;
        let draws: u32 = runs.iter().map(|run| run.draws(every)).sum();
        Pace {
            job,
            passes: 0,
            limit,
            steps: Part::new(runs.iter().map(Run::steps).sum(), true),
            firsts: Part::new(firsts, true),
            draws: Part::new(draws - firsts, false),
            starts: true,
        }
    }

    fn step(&mut self, work: impl FnOnce() -> Result<(), String>) -> Result<(), Stop> {
        let work = || work().map(|()| ((), false));
        self.pass(|pace| &mut pace.steps, work)
    }

    /// `work` tells with the picture whether an effect was compiled for it. Then it is not
    /// counted: ray-mmd takes two minutes on a processor, and no shorter for fewer frames.
    fn draw<T>(&mut self, work: impl FnOnce() -> Result<(T, bool), String>) -> Result<T, Stop> {
        match std::mem::take(&mut self.starts) {
            true => self.pass(|pace| &mut pace.firsts, work),
            false => self.pass(|pace| &mut pace.draws, work),
        }
    }

    fn pass<T>(
        &mut self,
        part: fn(&mut Self) -> &mut Part,
        work: impl FnOnce() -> Result<(T, bool), String>,
    ) -> Result<T, Stop> {
        let began = Instant::now();
        let (done, compiled) = work()?;
        self.passes += 1;
        if let Some(job) = self.job {
            return job
                .tell(self.passes)
                .map_or(Ok(done), |_| Err(Stop::Halted));
        }
        let part = part(self);
        match (std::mem::take(&mut part.skips), compiled) {
            (true, _) => {}
            (false, true) => part.total -= 1,
            (false, false) => {
                part.spent += began.elapsed();
                part.done += 1;
            }
        }
        let parts = [&self.steps, &self.firsts, &self.draws];
        let spent: Duration = parts.iter().map(|part| part.spent).sum();
        let whole = parts.iter().map(|part| part.whole()).sum();
        match spent > TRUST.min(self.limit) && whole > self.limit {
            true => Err(Stop::Slow(whole)),
            false => Ok(done),
        }
    }
}

/// What stays between the pictures.
struct Kept {
    device: Option<Device>,
    shaders: Shaders,
}

struct Device {
    gpu: Gpu,
    renderer: Renderer,
    /// Those of [`Kept`].
    shaders: Shaders,
    /// Whether it has drawn for a call before this one.
    used: bool,
}

impl Kept {
    fn new(shaders: &Shaders) -> Kept {
        Kept {
            device: None,
            shaders: shaders.clone(),
        }
    }

    fn film(
        &mut self,
        base: &Base,
        take: &Take,
        patience: Duration,
        job: Option<&Progress>,
    ) -> Result<Film, Missed> {
        let device = match &mut self.device {
            Some(device) => device,
            none => {
                let gpu = Gpu::new().map_err(broken)?.ok_or_else(no_gpu)?;
                none.insert(Device {
                    renderer: Renderer::new(&gpu.device, &gpu.queue).map_err(broken)?,
                    gpu,
                    shaders: self.shaders.clone(),
                    used: false,
                })
            }
        };
        let film = device.film(base, take, patience, job)?;
        device.used = true;
        // Not when it fails: the device may be lost, and a new one draws this again.
        if film.effects {
            self.shaders.sweep();
        }
        Ok(film)
    }
}

impl Device {
    fn film(
        &mut self,
        base: &Base,
        take: &Take,
        patience: Duration,
        job: Option<&Progress>,
    ) -> Result<Film, Missed> {
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        if take.size.iter().any(|&side| side > limit) {
            let message = format!("この GPU で描ける大きさは 1 辺 {limit} 画素までです");
            return Err(fail(Code::Limit, "size", &message).into());
        }
        let mut warnings = Vec::new();
        let mut effects = base.editor.mme.active();
        if base.editor.mme.draws_effects() && base.editor.mme.compiler().is_err() {
            let message = "この環境ではエフェクトを使えません";
            if !take.hurry {
                let message = format!("{message}。effects:false なら描けます");
                return Err(fail(Code::NoEffects, "effects", &message).into());
            }
            let message = format!("{message}。エフェクトなしで描きました");
            warnings.push(warning("NO_EFFECTS", &message, None));
            effects = false;
        }
        let mut physics = take.physics;
        let mut limit = patience;
        if take.hurry && physics == Physics::FromStart {
            limit = HURRY;
        }
        loop {
            let runs = runs(take, physics);
            let mut film = Film {
                shots: Vec::new(),
                physics: runs
                    .iter()
                    .find(|run| !run.stays)
                    .unwrap_or(&runs[0])
                    .physics,
                effects,
                warnings: warnings.clone(),
                blocked: Vec::new(),
                behind: Vec::new(),
            };
            let looks_back = effects && base.editor.mme.has_effect()
                || matches!(base.editor.doc.pmm.view.capture_mode, 1 | 2);
            let every = looks_back && !take.hurry;
            let mut pace = Pace::new(limit, &runs, every, job);
            let mut skipped = 0;
            let mut told = BTreeSet::new();
            let drawn = runs.iter().try_for_each(|run| {
                let mut e = base.editor.fork()?;
                e.mme.switches.enabled &= effects;
                e.mme.draw_on(self.gpu.clone(), self.shaders.clone());
                if looks_back {
                    // The last picture of the device is part of the next.
                    self.renderer = Renderer::new(&self.gpu.device, &self.gpu.queue)?;
                }
                if take.hurry && looks_back {
                    skipped += run.draws(true) - run.draws(false);
                }
                let done = self.run(&mut e, base, take, run, every, &mut pace, &mut film);
                told.extend(e.mme.warnings.take());
                done
            });
            match drawn {
                Ok(()) => {}
                Err(Stop::Halted) => return Err(Missed::Stopped),
                Err(Stop::Broken(detail)) => return Err(broken(detail).into()),
                Err(Stop::Slow(_)) if limit == HURRY => {
                    (physics, limit) = (Physics::Preroll, patience);
                    let message = format!("from から順に進めると 10 秒を超えそうなので、直前の {PREROLL} フレームだけ進めました。揺れは書き出したものと違います");
                    warnings.push(warning("PREROLL", &message, None));
                    continue;
                }
                Err(Stop::Slow(whole)) => {
                    return Err(Missed::Slow(too_slow(whole, take, physics, effects)));
                }
            }
            film.shots.sort_by_key(|shot| shot.frame);
            if skipped > 0 {
                let message = "前のフレームの絵を使う効果のために途中を描くことを省きました。render では省きません";
                film.warnings.push(warning("FRAMES_SKIPPED", message, None));
            }
            if !film.behind.is_empty() {
                let frames: Vec<_> = film.behind.iter().map(u32::to_string).collect();
                let message = format!("フレーム {} の照明、アクセサリ、セルフ影は、1 つ前のフレームの値です。録画も時刻の丸めで同じ絵になります。そのフレームの値は physics:\"settled\" か \"none\" で見られます", frames.join("、"));
                film.warnings.push(warning("FRAME_BEFORE", &message, None));
            }
            for text in told.into_iter().take(10) {
                let mut told = warning("EFFECT", "エフェクトの警告です", None);
                told["detail"] = text.chars().take(400).collect::<String>().into();
                film.warnings.push(told);
            }
            return Ok(film);
        }
    }

    /// Takes the frames of `run` from `e`, and with `every` draws the ones between them, too.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        e: &mut Editor,
        base: &Base,
        take: &Take,
        run: &Run,
        every: bool,
        pace: &mut Pace<'_>,
        film: &mut Film,
    ) -> Result<(), Stop> {
        let fixed = base.fixed.as_ref();
        let steps = run.steps();
        pace.starts = true;
        if !matches!(run.physics, Physics::FromStart | Physics::Preroll) {
            match run.physics {
                Physics::Live => {
                    let shown = &base.editor.physics.scene.models;
                    e.physics.scene.models.clone_from(shown);
                }
                Physics::None => e.physics.scene.physics_mode = 0,
                _ => {}
            }
            if !run.stays {
                e.seek(run.start)?;
            }
            for _ in 0..steps {
                pace.step(|| e.physics.tick(PUMP))?;
            }
            let rgba = pace.draw(|| self.shoot(e, None, take, fixed))?;
            film.shots.push(shot(e, run.start, rgba, take));
            return Ok(());
        }
        e.seek(run.start)?;
        e.arm_steps(run.start as i32, PUMP)?;
        for n in 0..=steps {
            let step = Step::new(n, run.start as i32, FPS);
            if n > 0 {
                pace.step(|| e.take_step(step))?;
            }
            let frame = run.start + n;
            let wanted = run.frames.contains(&frame);
            if wanted || every {
                let rgba = pace.draw(|| self.shoot(e, Some(step), take, fixed))?;
                if wanted {
                    film.shots.push(shot(e, frame, rgba, take));
                    if step.frame() != frame {
                        film.behind.push(frame);
                    }
                }
            }
        }
        Ok(())
    }

    /// The picture, and whether an effect was compiled for it.
    fn shoot(
        &mut self,
        e: &mut Editor,
        step: Option<Step>,
        take: &Take,
        fixed: Option<&Fixed>,
    ) -> Result<(Vec<u8>, bool), String> {
        let added = self.shaders.added();
        let renderer = &mut self.renderer;
        let draw = |e: &Editor, f: &mds_render::Frame, stage: &Stage, view: &crate::mme::View| {
            let mut stage = *stage;
            if let Some(display) = &take.display {
                stage.hide_models |= display.hide_models == Some(true);
                stage.transparent_models |= display.transparent_models == Some(true);
                stage.wireframe |= display.wireframe == Some(true);
            }
            if e.mme.active() {
                let (doc, physics) = (&e.doc, &e.physics);
                if take.preserve_effect_alpha {
                    return e
                        .mme
                        .render_in_viewport(doc, physics, view, stage, false, None);
                }
                return e.mme.render_with_stage(doc, physics, view, stage, false);
            }
            renderer.render_frame_with(&output_frame(f, take.clear), &stage)
        };
        let rgba = match step {
            Some(step) => e.draw_step(step, take.size, fixed, draw)?,
            None => e.draw_still(take.size, fixed, draw)?,
        }?;
        Ok((rgba, self.shaders.added() != added))
    }
}

/// The picture that `e` was just drawn as, with what is only looked up in it.
fn shot(e: &Editor, frame: u32, mut rgba: Vec<u8>, take: &Take) -> Shot {
    let display = take.display.as_ref();
    if display.is_some_and(|display| display.rigid_bodies == Some(true)) {
        let size = take.size.map(|side| side as i32);
        for line in crate::ui::physics::segments(e, size) {
            let color = if line.dynamic {
                [255, 0, 0]
            } else {
                [173, 255, 47]
            };
            sheet::line(&mut rgba, take.size, line.from, line.to, color);
        }
    }
    Shot {
        frame,
        rgba,
        points: take
            .locate
            .iter()
            .filter_map(|&bone| locate(e, take.size, bone))
            .collect(),
    }
}

fn locate(e: &Editor, size: [u32; 2], (slot, bone): (u8, usize)) -> Option<Point> {
    let mut models = e.physics.scene.models.iter();
    let bone = models.find(|m| m.slot == slot)?.bones.get(bone)?;
    let bone = mds_doc::CameraBone {
        mat_init: bone.mat_init,
        position: bone.position,
    };
    let [x, y, z, w] = e.camera_view(size).clip(bone.point());
    let [width, height] = size.map(|side| side as f32);
    Some(Point {
        at: [
            (x / w * 0.5 + 0.5) * width + PIXEL_OFFSET_D3D9[0],
            (0.5 - y / w * 0.5) * height + PIXEL_OFFSET_D3D9[1],
        ],
        // `w` is 1 on both sides of a camera without perspective.
        behind: w <= 0.0 || z < 0.0,
    })
}

/// The arguments of a `render` or a `preview` in the scene that it draws.
struct Asked {
    take: Take,
    /// The model and the bone of each of [`Take::locate`].
    names: Vec<(String, String)>,
    warnings: Vec<Value>,
}

/// The size of a picture whose longer side is `long`, in the shape of what is recorded.
fn fitted(editor: &Editor, long: u32) -> [u32; 2] {
    let shape = editor.output_size();
    let longest = u64::from(shape[0].max(shape[1]));
    shape.map(|side| {
        let side = (u64::from(side) * u64::from(long) + longest / 2) / longest;
        side.max(1) as u32
    })
}

fn asked(
    editor: &Editor,
    handles: &Handles,
    render: &spec::Render,
    hurry: bool,
) -> Result<Asked, Fail> {
    let now = editor.current_frame();
    let frames = render.frames.as_deref().unwrap_or_default();
    let mut frames: BTreeSet<u32> = frames.iter().map(|f| *f as u32).collect();
    if frames.is_empty() {
        frames.insert(now);
    }
    let from = render.from as u32;
    let first = frames.first().copied().unwrap_or(now);
    if from > first {
        let message = format!("from は、描く最初のフレーム（{first}）以下にします");
        let mut e = fail(Code::BadArgs, "from", &message);
        *e = e.got(&json!(from));
        return Err(e);
    }
    let mut warnings = Vec::new();
    let mut unmoved = None;
    if has_unregistered(editor) {
        let message = match frames.contains(&now) {
            true => {
                unmoved = Some(now);
                format!("フレーム {now} は、キーに登録していない値があるので、移動せずに今の値で描きました。物理は settled です")
            }
            false => format!("フレーム {now} の、キーに登録していない値は写っていません"),
        };
        warnings.push(warning("UNREGISTERED", &message, None));
    }
    warnings.extend(unseen_warning(editor, handles, &render.camera));
    let doc = &editor.doc;
    let (mut locate, mut names) = (Vec::new(), Vec::new());
    for (i, Located { model, bone }) in render.locate.iter().flatten().enumerate() {
        let at = |mut e: Fail| {
            e.at = match e.at.as_str() {
                "" => format!("locate[{i}].bone"),
                inner => format!("locate[{i}].{inner}"),
            };
            e
        };
        let m = handles.find_model(doc, model).map_err(at)?;
        let bones = Names::bones(doc, m);
        let b = bones.find(&bone.0, bone.number()).map_err(at)?;
        let slot = doc.pmm.models[m].slot;
        names.push((handles.model(slot).unwrap_or_default(), bones.label(b)));
        locate.push((slot, b));
    }
    let long = (render.size as u32).min(SHEET / sheet::columns(frames.len()));
    Ok(Asked {
        take: Take {
            frames: frames.into_iter().collect(),
            unmoved,
            from,
            physics: render.physics.into(),
            camera: render.camera.clone(),
            effects: render.effects,
            size: fitted(editor, long),
            clear: false,
            preserve_effect_alpha: false,
            display: render.display.clone(),
            locate,
            hurry,
        },
        names,
        warnings,
    })
}

/// Of the values that no key holds and that a picture with `camera` does not show, whatever its
/// frame.
pub fn unseen_warning(editor: &Editor, handles: &Handles, camera: &ShotCamera) -> Option<Value> {
    let unseen = unseen(editor, handles, *camera == ShotCamera::Live);
    let message = format!(
        "{}は、登録したキーの値で描きました。キーに登録していない値は写っていません",
        unseen.join("、")
    );
    (!unseen.is_empty()).then(|| warning("UNREGISTERED", &message, None))
}

/// Of the files that the scene names and the picture does without.
fn missing_warning(editor: &Editor, source: &Source) -> Option<Value> {
    let mut missing = missing_files(editor, source);
    missing.retain(|file| file["kind"] != "wave");
    let named = missing.iter().filter_map(|file| file["file"].as_str());
    let named = named.take(10).collect::<Vec<_>>().join("、");
    let message = format!(
        "見つからない素材 {} 個なしで描きました: {named}",
        missing.len()
    );
    (!missing.is_empty()).then(|| warning("MISSING_FILES", &message, None))
}

/// `camera` as a caller writes it.
pub fn camera_value(camera: &ShotCamera) -> Value {
    <ShotCamera as mds_agent::args::Arg>::json(camera)
}

/// What a `render` returns besides `ok` and `base`, and its picture.
pub type Pictured = Result<(Value, Value), Fail>;

/// Begins the preview of an edit. `room`: the characters that the answer has left.
pub fn preview(
    studio: &Studio,
    editor: &Editor,
    handles: &Handles,
    render: &spec::Render,
    room: usize,
) -> Result<Receiver<Pictured>, Fail> {
    let asked = asked(editor, handles, render, true)?;
    let take = asked.take.clone();
    studio.begin(editor, take, move |film| {
        asked.told(film.map_err(|e| e.why)?, room)
    })
}

/// The picture of a `render`, or what a job that draws it counts to and does.
pub enum Picture {
    Drawn((Value, Value)),
    Later(u32, Slow<(Value, Value)>),
}

/// Begins the picture of a `render`.
pub fn picture(
    studio: &Studio,
    editor: &Editor,
    source: &Source,
    handles: &Handles,
    render: &spec::Render,
    room: usize,
) -> Result<Receiver<Result<Picture, Fail>>, Fail> {
    let mut asked = asked(editor, handles, render, false)?;
    asked.warnings.extend(missing_warning(editor, source));
    let take = asked.take.clone();
    studio.begin(editor, take, move |film| match film {
        Ok(film) => asked.told(film, room).map(Picture::Drawn),
        Err(Undrawn { later, why }) => {
            let Later { total, film } = later.ok_or(why)?;
            let draw = move |progress: &Progress| Ok(asked.told(film(progress)?, room)?);
            Ok(Picture::Later(total, Box::new(draw)))
        }
    })
}

impl Asked {
    fn told(self, film: Film, room: usize) -> Pictured {
        let drawn = self.take.size;
        let (sheet, bytes) = sheet::fitted(&film.shots, drawn, BYTES).map_err(broken)?;
        let tile = sheet.tile;

        let mut warnings = self.warnings;
        warnings.extend(film.warnings);
        if tile != drawn {
            let message = "絵が細かくてファイルが大きくなりすぎるので、縮めました。細部は、カメラを寄せるか frames を減らして見ます";
            warnings.push(warning("SHRUNK", message, Some("size".into())));
        }
        let mut out = json!({
            "frames": self.take.frames,
            "size": sheet.size,
            "tile": tile,
            "columns": sheet.columns,
            "camera": camera_value(&self.take.camera),
            "physics": film.physics.text(),
            "effects": film.effects,
            "warnings": warnings,
        });
        if matches!(film.physics, Physics::FromStart | Physics::Preroll) {
            out["from"] = self.take.from.into();
        }
        if !film.blocked.is_empty() {
            let (named, cut) = name_blocked(film.blocked);
            out["blocked"] = named;
            if let Some(message) = cut {
                let warnings = out["warnings"].as_array_mut().expect("just made");
                warnings.push(warning("TRUNCATED", &message, Some("blocked".into())));
            }
        }
        if !self.names.is_empty() {
            let scale = [0, 1].map(|k| tile[k] as f32 / drawn[k] as f32);
            let mut room = room.saturating_sub(size(&out));
            let mut located = Vec::new();
            'shots: for (i, shot) in film.shots.iter().enumerate() {
                let [left, top] = sheet.place(i);
                for (point, (model, bone)) in shot.points.iter().zip(&self.names) {
                    let [x, y] = [0, 1].map(|k| point.at[k] * scale[k]);
                    let inside =
                        (0.0..tile[0] as f32).contains(&x) && (0.0..tile[1] as f32).contains(&y);
                    let (place, at) = match (point.behind, inside) {
                        (true, _) => ("behind", Value::Null),
                        (_, false) => ("outside", Value::Null),
                        _ => {
                            let at = [x + left as f32, y + top as f32];
                            (
                                "inside",
                                json!(at.map(|v| (f64::from(v) * 10.0).round() / 10.0)),
                            )
                        }
                    };
                    let item = json!({ "frame": shot.frame, "model": model, "bone": bone,
                    "place": place, "at": at });
                    let Some(left) = room.checked_sub(size(&item) + 1) else {
                        break 'shots;
                    };
                    room = left;
                    located.push(item);
                }
            }
            let all: usize = film.shots.iter().map(|shot| shot.points.len()).sum();
            if located.len() < all {
                let message = format!(
                    "全部で {all} 件のうち、先頭の {} 件だけです。locate か frames を減らします",
                    located.len()
                );
                let warnings = out["warnings"].as_array_mut().expect("just made");
                warnings.push(warning("TRUNCATED", &message, Some("located".into())));
            }
            out["located"] = located.into();
        }
        let data = STANDARD.encode(bytes);
        Ok((out, json!([{ "mime_type": "image/jpeg", "data": data }])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(frames: &[u32], physics: Physics) -> Take {
        Take {
            frames: frames.to_vec(),
            unmoved: None,
            from: 0,
            physics,
            camera: ShotCamera::Track,
            effects: true,
            size: [64, 36],
            clear: false,
            preserve_effect_alpha: false,
            display: None,
            locate: Vec::new(),
            hurry: false,
        }
    }

    /// The physics passes, the pictures with which a run starts and the others that are counted.
    fn counted(pace: &Pace) -> [u32; 3] {
        [&pace.steps, &pace.firsts, &pace.draws].map(|part| part.total)
    }

    /// What is really done, without the first of all.
    #[test]
    fn the_time_goes_by_what_is_drawn() {
        for (physics, every, wanted) in [
            (Physics::FromStart, true, [59, 0, 60]),
            (Physics::FromStart, false, [59, 0, 2]),
            (Physics::Preroll, true, [89, 2, 90]),
            (Physics::Settled, true, [89, 2, 0]),
            (Physics::None, true, [2, 2, 0]),
            (Physics::Live, true, [0, 2, 0]),
        ] {
            let runs = runs(&take(&[0, 30, 60], physics), physics);
            let pace = Pace::new(PATIENCE, &runs, every, None);
            assert_eq!(counted(&pace), wanted, "{}", physics.text());
        }
    }

    /// Draws the first picture of a run, slowly.
    fn start(pace: &mut Pace, compiled: bool) -> bool {
        pace.starts = true;
        let slow = || {
            std::thread::sleep(TRUST * 6 / 5);
            Ok(((), compiled))
        };
        pace.draw(slow).is_ok()
    }

    #[test]
    fn a_picture_that_waits_for_the_compiler_is_not_counted() {
        let runs = runs(&take(&[0, 30, 60], Physics::Settled), Physics::Settled);
        for (compiled, wanted) in [
            ([true, true, true], 3),
            ([true, true, false], 2),
            ([true, false, false], 1),
            ([false, false, false], 1),
        ] {
            let mut pace = Pace::new(TRUST, &runs, true, None);
            let drawn = compiled.iter().take_while(|one| start(&mut pace, **one));
            assert_eq!(drawn.count(), wanted, "{compiled:?}");
        }
    }

    /// The limits of a call are longer than what the first pictures are not trusted for.
    #[test]
    fn the_first_pictures_end_a_call_only_with_a_shorter_limit() {
        let take = take(&[0, 9000], Physics::FromStart);
        let runs = runs(&take, Physics::FromStart);
        let nap = TRUST / 25;
        for (limit, goes_on) in [(HURRY, true), (PATIENCE, true), (nap / 2, false)] {
            let mut pace = Pace::new(limit, &runs, true, None);
            pace.starts = false;
            let drawn = pace.draw(|| {
                std::thread::sleep(nap);
                Ok(((), false))
            });
            assert!(pace.draws.whole() > limit);
            assert_eq!(drawn.is_ok(), goes_on, "{limit:?}");
        }
    }

    /// The first picture of a run loads the effects; the others do not take as long.
    #[test]
    fn the_start_of_a_run_says_nothing_of_its_other_pictures() {
        let mut take = take(&[0, 99], Physics::FromStart);
        take.unmoved = Some(0);
        let runs = runs(&take, Physics::FromStart);
        let mut pace = Pace::new(TRUST * 4, &runs, true, None);
        assert!(start(&mut pace, false) && start(&mut pace, false));
        assert!(pace.draw(|| Ok(((), false))).is_ok());
        assert_eq!(counted(&pace), [128, 1, 99]);
    }

    /// A model with an effect in a new folder.
    fn with_effect(name: &str) -> (PathBuf, Editor) {
        let dir = std::env::temp_dir().join(format!("mds-agent-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for (from, to) in [
            ("mds-mmert/tests/data/draw.fx", "chain8.fx"),
            ("../../tests/fixtures/rust/chain8.pmx", "chain8.pmx"),
        ] {
            std::fs::copy(crates.join(from), dir.join(to)).unwrap();
        }
        let mut editor = Editor::empty();
        editor.apply(Command::NewScene).unwrap();
        editor.load_model(&dir.join("chain8.pmx")).unwrap();
        assert!(editor.mme.active());
        (dir, editor)
    }

    #[test]
    fn a_run_is_not_counted_only_when_it_compiles() {
        let (dir, editor) = with_effect("counted");
        let take = take(&[0, 30, 60], Physics::Settled);
        let base = Base::of(&editor, &take).unwrap();
        let mut kept = Kept::new(&Shaders::default());
        let mut film = kept
            .film(&base, &take, PATIENCE, None)
            .unwrap_or_else(|e| panic!("{:?}", e.fault()));
        let device = kept.device.as_mut().unwrap();
        for (forgets, wanted) in [(false, 2), (true, 1)] {
            let runs = runs(&take, take.physics);
            let mut pace = Pace::new(PATIENCE, &runs, false, None);
            for (i, run) in runs.iter().enumerate() {
                if forgets && i == 1 {
                    device.shaders = Shaders::default();
                }
                let mut e = base.editor.fork().unwrap();
                e.mme.draw_on(device.gpu.clone(), device.shaders.clone());
                let done = device.run(&mut e, &base, &take, run, false, &mut pace, &mut film);
                assert!(done.is_ok());
            }
            let firsts = &pace.firsts;
            assert_eq!((firsts.done, firsts.total), (wanted, wanted), "{forgets}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_lost_device_does_not_take_the_shaders_with_it() {
        let (dir, editor) = with_effect("lost");
        let studio = Studio::default();
        let mut pictures = Vec::new();
        for loses in [false, false, true, true, false] {
            if loses {
                studio.lose_device();
            }
            let film = studio.draw(&editor, take(&[0, 3], Physics::Settled));
            let film = film.unwrap_or_else(|e| panic!("{:?}", e.why));
            assert_eq!(film.warnings, [] as [Value; 0]);
            pictures.push(
                film.shots
                    .into_iter()
                    .map(|shot| shot.rgba)
                    .collect::<Vec<_>>(),
            );
            assert_eq!(studio.compiled(), 1, "{loses}");
        }
        assert!(pictures.iter().all(|one| *one == pictures[0]));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_slow_picture_is_not_told_to_be_as_it_is() {
        for physics in [
            Physics::FromStart,
            Physics::Preroll,
            Physics::Settled,
            Physics::None,
        ] {
            let e = too_slow(PATIENCE * 2, &take(&[9, 30], physics), physics, true);
            let own = format!("\"{}\"", physics.text());
            assert!(!e.message.contains(&own), "{}", e.message);
            assert!(e.message.contains("frames を減らす"));
            let from = e.message.contains("from を遅らせる");
            assert_eq!(from, physics == Physics::FromStart);
        }
        let one = too_slow(
            PATIENCE * 2,
            &take(&[9], Physics::Settled),
            Physics::Settled,
            false,
        );
        assert!(!one.message.contains("frames"), "{}", one.message);
        assert!(!one.message.contains("effects"), "{}", one.message);
    }
}
