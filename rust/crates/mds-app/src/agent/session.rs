//! One open scene, and the verbs a caller can use on it.

use super::edit::{self, busy, warning, Stage};
use super::export::Halt;
use super::export::{self, Plan};
use super::grants::{Grants, Writing};
use super::handles::{fail, Handles};
use super::job::{End, Job, Jobs, Progress, Stop};
use super::open;
use super::read::{gpu, hash, size, Gpu, Opened, Source, View, ROOM};
use super::render::{self, Picture, Studio};
use super::{ops, values, Fail, Op, Prepared, When};
use crate::editor::Editor;
use crate::revision::{Conn, Revisions};
use crate::transact;
use mds_agent::args::{self, Types};
use mds_agent::error::{At, Code, Errors, OpError, Retry};
use mds_agent::rpc::{Cancelled, Verb};
use mds_agent::spec::{self, Step};
use mds_doc::Command;
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::cell::{Cell, OnceCell};
use std::collections::BTreeSet;
use std::hash::{BuildHasher, RandomState};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A scene without a window, or the side of a window that its guests ask. The window lends its
/// editor for each call, with [`Session::lend`].
pub struct Session {
    /// Why there is none: it could not be made, or the session has ended.
    scene: Result<Scene, Fail>,
    gpu: OnceCell<Option<Gpu>>,
    studio: Studio,
    jobs: Jobs,
    /// `app.quit` was asked of a window, which was at this [`Editor::clock`].
    closing: Option<u64>,
}

/// How long a call waits for a job that it stopped. The first frame with a large effect takes
/// longer; then the job stops after it.
const STOPS: Duration = Duration::from_secs(25);

/// One who calls: what it may do, and what it knows of the scene.
pub(super) struct Caller {
    access: Access,
    writing: Writing,
    conn: Conn,
    /// It shares the scene with a person.
    visitor: Option<Visitor>,
}

pub struct Visitor {
    /// It may drop what the person did not save.
    pub discard: bool,
    /// It may open the sensor.
    pub device: bool,
    /// Which project it has looked at, by [`Editor::project_since`]. It edits no other: its orders
    /// may be for the one of another window, or for the one before.
    pub knows: Option<u64>,
}

/// A call that waits for what runs beside it.
pub(super) enum Wait {
    Render {
        base: String,
        picture: Receiver<Result<Picture, Fail>>,
    },
    /// The edit is done, with this answer.
    Preview {
        answer: Value,
        picture: Receiver<render::Pictured>,
    },
    Job {
        job: Arc<Job>,
        until: Instant,
        /// It told the job to stop.
        stops: bool,
    },
    /// Its job is the export itself, which is mostly soon done.
    Export {
        job: Arc<Job>,
        answer: Value,
        until: Instant,
    },
}

/// What came of a call so far.
pub(super) enum Begun {
    /// `None` when it was cancelled in time.
    Done(Option<Value>),
    Waits(Wait),
}

impl Begun {
    /// What is there of the answer already, if it did something.
    pub(super) fn answer(&self) -> Option<&Value> {
        match self {
            Begun::Done(answer) => answer.as_ref(),
            Begun::Waits(Wait::Preview { answer, .. } | Wait::Export { answer, .. }) => {
                Some(answer)
            }
            Begun::Waits(_) => None,
        }
    }
}

/// How long an export with a job of one picture waits for it.
const SOON: Duration = Duration::from_secs(20);

struct Scene {
    editor: Editor,
    egui: egui::Context,
    by: Caller,
    /// [`Stage::late`].
    late: f64,
    /// Tells it from the scenes of other sessions.
    nonce: u64,
    opened: Opened,
    /// [`Editor::clock`] when only the file of [`Opened::source`] was in it.
    untouched: u64,
    /// [`Editor::project_since`] of the project that [`Opened::source`] is of.
    project: u64,
    /// What came from which file, each from its revision on.
    sources: Vec<(u64, Source)>,
    /// Why the project it was started with did not open. Until another one does, that is the
    /// answer to everything else: the empty scene must not be taken for it.
    fault: Option<Fail>,
}

impl Session {
    /// Opens `project`, or a new scene. One that does not open answers every call with why, until
    /// an edit opens another.
    pub fn open(project: Option<&Path>, grants: impl Into<Grants>) -> Session {
        let grants = grants.into();
        let access = grants.read.clone();
        let opened = project.map(|path| {
            let opened = guarded(|| access.enter(|| open::plain(path, &access)));
            opened.unwrap_or_else(|mut e| {
                *e = e.got(&values::path(path));
                Err(e)
            })
        });
        let (fault, found) = match opened {
            None => (None, None),
            Some(Ok(found)) => (None, Some(found)),
            Some(Err(e)) => (Some(e), None),
        };
        let found = found.map_or_else(|| guarded(new_scene).and_then(|new| new), Ok);
        let scene = found.map(|(mut editor, source)| {
            editor.revisions = Revisions::first();
            Scene {
                fault,
                ..Scene::new(editor, source, grants)
            }
        });
        Session::with(scene)
    }

    /// A session on `editor` as it is, with what a person did in it.
    pub fn over(editor: Editor, grants: impl Into<Grants>) -> Session {
        let source = Source::default();
        Session::with(Ok(Scene::new(editor, source, grants.into())))
    }

    fn with(scene: Result<Scene, Fail>) -> Session {
        Session {
            scene,
            gpu: OnceCell::new(),
            studio: Studio::default(),
            jobs: Jobs::default(),
            closing: None,
        }
    }

    /// The session of the window of `editor` and `egui`, whose device is `gpu`.
    /// `overwrite`: [`Grants::overwrite`] of all who call.
    pub(super) fn of_window(
        editor: &mut Editor,
        egui: &egui::Context,
        gpu: Gpu,
        overwrite: bool,
    ) -> Session {
        // Nobody calls yet, so nobody may do anything.
        let nothing = || Access::within(std::iter::empty::<PathBuf>()).unwrap_or_default();
        let grants = Grants {
            read: nothing(),
            write: nothing(),
            overwrite,
        };
        let mut scene = Scene::new(Editor::empty(), Source::default(), grants);
        scene.egui = egui.clone();
        scene.project = editor.project_since();
        scene.untouched = u64::MAX;
        scene.sources = vec![(editor.revision(), Source::default())];
        let session = Session::with(Ok(scene));
        _ = session.gpu.set(Some(gpu));
        session
    }

    /// Someone from outside, who reads and writes in these folders. One may replace the files of
    /// another: the program that is called again and again is another one each time.
    pub(super) fn guest(
        &self,
        read: Access,
        write: Access,
        conn: Conn,
        visitor: Visitor,
    ) -> Result<Caller, Fail> {
        let scene = self.scene.as_ref().map_err(Clone::clone)?;
        Ok(Caller {
            access: read,
            writing: scene.by.writing.within(write),
            conn,
            visitor: Some(visitor),
        })
    }

    /// Runs `f` on `editor` for `caller`.
    pub(super) fn lend<R>(
        &mut self,
        editor: &mut Editor,
        caller: &mut Caller,
        f: impl FnOnce(&mut Session) -> R,
    ) -> R {
        let mut swap = |session: &mut Session| {
            if let Ok(scene) = &mut session.scene {
                std::mem::swap(&mut scene.editor, editor);
                std::mem::swap(&mut scene.by, caller);
            }
        };
        swap(self);
        let r = f(self);
        swap(self);
        r
    }

    pub(super) fn jobs(&self) -> &Jobs {
        &self.jobs
    }

    /// [`Session::land`] in the `editor` of the window, whoever calls next.
    pub(super) fn land_in(&mut self, editor: &mut Editor) {
        if self.jobs.running().is_none() || busy(editor).is_some() {
            return;
        }
        let mut swap = |session: &mut Session| {
            if let Ok(scene) = &mut session.scene {
                std::mem::swap(&mut scene.editor, editor);
            }
        };
        swap(self);
        self.land();
        swap(self);
    }

    /// Nobody is there any more to ask for the job.
    pub(super) fn give_up(&mut self) {
        if let Some(job) = self.jobs.last() {
            job.stop(Stop::Discard);
        }
    }

    /// The [`Editor::clock`] that the window may close at without a question, once for each
    /// `app.quit`.
    pub(super) fn take_closing(&mut self) -> Option<u64> {
        self.closing.take()
    }

    /// The editor, and the context that holds the display switches of a window.
    pub fn scene(&self) -> Option<(&Editor, &egui::Context)> {
        let scene = self.scene.as_ref().ok()?;
        let open = scene.fault.is_none();
        open.then_some((&scene.editor, &scene.egui))
    }

    /// Whether `app.quit` has ended it.
    pub fn is_over(&self) -> bool {
        (self.scene.as_ref()).is_err_and(|e| e.code == Code::SessionLost)
    }

    /// Answers `verb` with `{"ok":true,…}` or with the errors.
    pub fn call(&mut self, verb: Verb, params: &Value) -> Value {
        let answer = self.call_until(verb, params, &Cancelled::default());
        answer.expect("nobody cancels it")
    }

    /// [`Session::call`] for a caller who can cancel it: then an export that has not written
    /// anything yet stops, without an answer, and a wait for a job ends. The other verbs go on to
    /// their end.
    pub fn call_until(
        &mut self,
        verb: Verb,
        params: &Value,
        cancelled: &Cancelled,
    ) -> Option<Value> {
        match self.begin(verb, params, cancelled) {
            Begun::Done(answer) => answer,
            Begun::Waits(wait) => Some(self.wait(wait, cancelled)),
        }
    }

    /// [`Session::call_until`] up to where it waits.
    pub(super) fn begin(&mut self, verb: Verb, params: &Value, cancelled: &Cancelled) -> Begun {
        self.land();
        let done = |answer| Begun::Done(Some(answer));
        let begun = guarded(|| match verb {
            Verb::Read => self.read(params).map(done),
            Verb::Edit => self.edit(params),
            Verb::Render => self.render(params),
            Verb::Export => self.export(params, cancelled),
            Verb::Help => help(params, ROOM).map(done),
            Verb::Job => self.job(params),
        });
        let begun = begun.unwrap_or_else(|e| Err(only(e)));
        begun.unwrap_or_else(|errors| done(errors.to_json()))
    }

    /// The answer to a call that waits.
    fn wait(&mut self, wait: Wait, cancelled: &Cancelled) -> Value {
        let answer = guarded(|| match wait {
            Wait::Render { base, picture } => {
                self.rendered(base, picture.recv().unwrap_or_else(|_| Err(render::gone())))
            }
            Wait::Preview { answer, picture } => Ok(previewed(
                answer,
                picture.recv().unwrap_or_else(|_| Err(render::gone())),
            )),
            Wait::Job { job, until, stops } => {
                let left = until.saturating_duration_since(Instant::now());
                job.wait(Some(left), || enough(stops, cancelled));
                Ok(self.job_told(&job))
            }
            Wait::Export { job, answer, .. } => Ok(self.finished(&job, answer)),
        });
        let answer = answer.unwrap_or_else(|e| Err(only(e)));
        answer.unwrap_or_else(|errors| errors.to_json())
    }

    /// The answer to a call that waits, if it is there. Nothing here takes long.
    pub(super) fn poll(&mut self, wait: Wait, cancelled: &Cancelled) -> Result<Value, Wait> {
        let answer = guarded(|| match wait {
            Wait::Render { base, picture } => match picture.try_recv() {
                Err(TryRecvError::Empty) => Err(Wait::Render { base, picture }),
                drawn => Ok(self.rendered(base, drawn.unwrap_or_else(|_| Err(render::gone())))),
            },
            Wait::Preview { answer, picture } => match picture.try_recv() {
                Err(TryRecvError::Empty) => Err(Wait::Preview { answer, picture }),
                drawn => {
                    let drawn = drawn.unwrap_or_else(|_| Err(render::gone()));
                    Ok(Ok(previewed(answer, drawn)))
                }
            },
            Wait::Job { job, until, stops }
                if job.is_running() && Instant::now() < until && !enough(stops, cancelled) =>
            {
                Err(Wait::Job { job, until, stops })
            }
            Wait::Job { job, .. } => Ok(Ok(self.job_told(&job))),
            Wait::Export { job, answer, until } if job.is_running() => {
                match Instant::now() < until {
                    true => Err(Wait::Export { job, answer, until }),
                    false => Ok(Ok(answer)),
                }
            }
            Wait::Export { job, answer, .. } => Ok(Ok(self.finished(&job, answer))),
        });
        let answer = answer.unwrap_or_else(|e| Ok(Err(only(e))))?;
        Ok(answer.unwrap_or_else(|errors| errors.to_json()))
    }

    /// Brings what an ended job left to do into the scene.
    pub(super) fn land(&mut self) {
        if let (Some(job), Ok(scene)) = (self.jobs.last(), &mut self.scene) {
            // The person goes on first.
            let now = scene.by.visitor.is_none() || busy(&scene.editor).is_none();
            if now && job.land(&mut scene.editor) {
                // The result is out; a pose that cannot be shown shows in the next edit.
                let _ = scene.show();
                scene.look();
            }
        }
    }

    fn read(&mut self, params: &Value) -> Result<Value, Errors> {
        let mut errors = Errors::default();
        let read = args::read::<spec::Read>("read", params, &At::Root, &mut errors);
        let summary = || Step {
            op: "project.get".into(),
            args: json!({}),
        };
        let steps = read.map(|r| r.reads.unwrap_or_else(|| vec![summary()]));
        let steps = steps.unwrap_or_default();
        let prepared = prepare(Verb::Read, &steps, errors)?;
        let scene = self.scene.as_mut().map_err(|e| only(e.clone()))?;
        if let Some(fault) = &scene.fault {
            return Err(only(fault.clone()));
        }
        scene.look();
        let view = View::new(
            &scene.editor,
            &scene.egui,
            &scene.opened,
            &scene.by.access,
            &self.gpu,
            self.jobs.last().map(Arc::as_ref),
            scene.by.visitor.is_some(),
        );
        let mut results = Vec::new();
        let mut errors = Errors::default();
        scene.by.access.enter(|| {
            for (i, (step, prepared)) in steps.iter().zip(prepared).enumerate() {
                let Prepared::Read(read) = prepared else {
                    unreachable!("`prepare` checked the verb");
                };
                match view.run(&step.op, &step.args, read) {
                    Ok(result) => results.push(result),
                    Err(e) => errors.add(&At::Root, || placed(*e, Verb::Read, i, &step.op)),
                }
            }
        });
        let seen = view.seen();
        if errors.total() > 0 {
            return Err(errors);
        }
        scene.knows_project();
        scene.editor.saw(&mut scene.by.conn, &seen);
        Ok(json!({ "ok": true, "base": scene.opened.base, "results": results }))
    }

    fn edit(&mut self, params: &Value) -> Result<Begun, Errors> {
        let mut errors = Errors::default();
        let edit = args::read::<spec::Edit>("edit", params, &At::Root, &mut errors);
        if (edit.as_ref()).is_some_and(|edit| edit.dry_run && edit.preview.is_some()) {
            errors.add(&At::Key(&At::Root, "preview"), || {
                let message = "dry_run:true では場面が変わらないので、試写を付けられません";
                OpError::new(Code::BadArgs, message)
            });
        }
        let edit = edit.unwrap_or(spec::Edit {
            ops: Vec::new(),
            dry_run: true,
            preview: None,
            base: None,
        });
        let prepared = prepare(Verb::Edit, &edit.ops, errors)?;
        if edit.ops.len() > 1 {
            let mut errors = Errors::default();
            for (i, op) in prepared.iter().enumerate() {
                if matches!(op, Prepared::Alone(_)) {
                    errors.add(&At::Key(&item(Verb::Edit, i), "op"), || {
                        let message = "ほかの操作と混ぜられません。この操作だけの edit にします";
                        OpError::new(Code::BadArgs, message).got(&json!(edit.ops[i].op))
                    });
                }
            }
            if errors.total() > 0 {
                return Err(errors);
            }
        }
        let scene = self.scene.as_mut().map_err(|e| only(e.clone()))?;
        let opens = matches!(&prepared[..], [Prepared::Alone(op)] if op.opens);
        if let Some(fault) = scene.fault.as_ref().filter(|_| !opens) {
            return Err(only(fault.clone()));
        }
        let beside = matches!(&prepared[..], [Prepared::Alone(op)] if op.beside_job);
        if !beside || edit.preview.is_some() {
            idle(&self.jobs)?;
        }
        scene.is_ready(Verb::Edit, &edit.ops)?;
        scene.is_known(edit.base.as_deref())?;
        let access = scene.by.access.clone();
        let done = access.enter(|| scene.edit(&edit, prepared, &self.gpu, &mut self.jobs));
        access.take_refused();
        let (closing, base, results) = done?;
        if !edit.dry_run {
            scene.knows_project();
        }
        let mut answer = json!({
            "ok": true,
            "applied": !edit.dry_run,
            "revision": scene.opened.revision,
            "base": base,
            "results": results,
        });
        let mut begun = None;
        if let Some(preview) = &edit.preview {
            let drawn = match closing {
                true => Err(fail(
                    Code::SessionLost,
                    "",
                    "セッションを終えたので描けません",
                )),
                false => {
                    let room = ROOM.saturating_sub(size(&answer));
                    drawn(scene, &self.gpu, |handles| {
                        render::preview(&self.studio, &scene.editor, handles, preview, room)
                    })
                }
            };
            match drawn {
                Ok(picture) => begun = Some(picture),
                Err(e) => answer = previewed(answer, Err(e)),
            }
        }
        if closing {
            match scene.by.visitor {
                Some(_) => self.closing = Some(scene.editor.clock()),
                None => {
                    let message = "app.quit で終えたセッションです。新しく始めます";
                    self.scene = Err(fail(Code::SessionLost, "", message));
                }
            }
        }
        Ok(match begun {
            Some(picture) => Begun::Waits(Wait::Preview { answer, picture }),
            None => Begun::Done(Some(answer)),
        })
    }

    fn render(&mut self, params: &Value) -> Result<Begun, Errors> {
        let mut errors = Errors::default();
        let render = args::read::<spec::Render>("render", params, &At::Root, &mut errors);
        let Some(render) = render else {
            return Err(errors);
        };
        let scene = self.scene.as_mut().map_err(|e| only(e.clone()))?;
        if let Some(fault) = &scene.fault {
            return Err(only(fault.clone()));
        }
        idle(&self.jobs)?;
        scene.look();
        let picture = drawn(scene, &self.gpu, |handles| {
            let source = &scene.opened.source;
            render::picture(&self.studio, &scene.editor, source, handles, &render, ROOM)
        });
        let base = scene.opened.base.clone();
        let picture = picture.map_err(only)?;
        Ok(Begun::Waits(Wait::Render { base, picture }))
    }

    /// The answer to a `render` of the scene at `base`.
    fn rendered(&mut self, base: String, picture: Result<Picture, Fail>) -> Result<Value, Errors> {
        let whole = move |(mut answer, images): (Value, Value)| {
            answer["base"] = base.into();
            answer["images"] = images;
            answer
        };
        let mut answer = match picture.map_err(only)? {
            Picture::Drawn(drawn) => whole(drawn),
            Picture::Later(total, draw) => {
                // Someone else may have begun one meanwhile.
                idle(&self.jobs)?;
                let scene = self.scene.as_ref().map_err(|e| only(e.clone()))?;
                let work = move |progress: &Progress| match draw(progress) {
                    Ok(drawn) => End::Done(whole(drawn)),
                    Err(Halt::Stopped) => End::Cancelled(None),
                    Err(Halt::Failed(e)) => End::Failed(e),
                };
                let id = self.jobs.next();
                let job = scene.by.access.enter(|| Job::start(id, total, false, work));
                let job = job.map_err(|e| {
                    let mut fault = fail(Code::Internal, "", "仕事を始められません");
                    fault.detail = Some(e.to_string());
                    only(fault)
                })?;
                let status = job.status();
                self.jobs.begin(job);
                status
            }
        };
        answer["ok"] = true.into();
        Ok(answer)
    }

    fn job(&mut self, params: &Value) -> Result<Begun, Errors> {
        let mut errors = Errors::default();
        let asked = args::read::<spec::Job>("job", params, &At::Root, &mut errors);
        let Some(asked) = asked else {
            return Err(errors);
        };
        let job = match (self.jobs.last(), &asked.job) {
            (last, Some(id)) => {
                let named = last.filter(|job| job.id == *id);
                named.ok_or_else(|| {
                    let message = "この番号の仕事はありません。残っているのは、最後の 1 件だけです";
                    let mut e = fail(Code::NotFound, "job", message);
                    *e = e
                        .got(&json!(id))
                        .candidates(last.map(|job| job.id.as_str()));
                    only(e)
                })?
            }
            (Some(last), None) => last,
            (None, None) => {
                return Ok(Begun::Done(Some(json!({ "ok": true, "job": null }))));
            }
        };
        let mut wait = Duration::from_secs(asked.wait_s as u64);
        let stops = asked.cancel && job.is_running();
        if stops {
            if asked.keep_partial && !job.keeps {
                let message = "この仕事は、途中までの結果を残せません。keep_partial なしで止めます";
                return Err(only(fail(Code::BadArgs, "keep_partial", message)));
            }
            job.stop(match asked.keep_partial {
                true => Stop::Keep,
                false => Stop::Discard,
            });
            wait = STOPS;
        }
        let until = Instant::now() + wait;
        let job = job.clone();
        Ok(Begun::Waits(Wait::Job { job, until, stops }))
    }

    fn job_told(&mut self, job: &Job) -> Value {
        self.land();
        let mut answer = job.report();
        answer["ok"] = true.into();
        answer
    }

    /// `answer` of this session, once the job that it began has ended: with what came of that.
    pub fn finish(&mut self, answer: Value) -> Value {
        match self.jobs.last().cloned() {
            Some(job) => self.finished(&job, answer),
            None => answer,
        }
    }

    fn finished(&mut self, job: &Job, mut answer: Value) -> Value {
        let began = |v: &Value| v["state"] == "running" && v["job"] == job.id.as_str();
        let results = answer["results"].as_array();
        let place = results.and_then(|results| results.iter().position(began));
        if place.is_none() && !began(&answer) {
            return answer;
        }
        job.wait(None, || false);
        self.land();
        if let (Ok(scene), Some(_)) = (&self.scene, answer.get("revision")) {
            answer["revision"] = scene.opened.revision.into();
            answer["base"] = scene.opened.base.as_str().into();
        }
        match (job.outcome(), place) {
            (Some(Ok(result)), Some(i)) => {
                let began = std::mem::replace(&mut answer["results"][i], result);
                // What was said at the beginning, unless the job says it itself.
                for name in ["changed", "warnings"] {
                    if let (Some(said), None) = (began.get(name), answer["results"][i].get(name)) {
                        answer["results"][i][name] = said.clone();
                    }
                }
            }
            (Some(Ok(result)), None) => {
                answer = result;
                answer["ok"] = true.into();
            }
            (Some(Err(mut e)), Some(i)) => {
                let at = item(Verb::Export, i);
                e.at = match e.at.as_str() {
                    "" => at.to_string(),
                    inner => format!("{at}.{inner}"),
                };
                let mut errors = vec![e.to_json()];
                // An operation after it can have failed before it did.
                errors.extend(answer["errors"].as_array().into_iter().flatten().cloned());
                answer["errors"] = errors.into();
                answer["ok"] = false.into();
                // The files of the others stay.
                let others = answer["results"]
                    .as_array()
                    .is_some_and(|all| all.len() > 1);
                answer["applied"] = others.into();
                answer["results"][i] = job.status();
            }
            (Some(Err(e)), None) => answer = only(e).to_json(),
            // Nobody else is there to stop it.
            (None, _) => {}
        }
        answer
    }

    /// Waits for the job that still runs, and says why one failed.
    pub fn settle(&mut self) -> Result<(), Fail> {
        let Some(job) = self.jobs.last() else {
            return Ok(());
        };
        job.wait(None, || false);
        self.land();
        match self.jobs.last().and_then(|job| job.outcome()) {
            Some(Err(e)) => Err(e),
            _ => Ok(()),
        }
    }

    fn export(&mut self, params: &Value, cancelled: &Cancelled) -> Result<Begun, Errors> {
        let mut errors = Errors::default();
        let export = args::read::<spec::Export>("export", params, &At::Root, &mut errors);
        let (steps, base) = export.map_or((Vec::new(), None), |export| (export.ops, export.base));
        let prepared = prepare(Verb::Export, &steps, errors)?;
        let scene = self.scene.as_mut().map_err(|e| only(e.clone()))?;
        if let Some(fault) = &scene.fault {
            return Err(only(fault.clone()));
        }
        idle(&self.jobs)?;
        scene.is_ready(Verb::Export, &steps)?;
        scene.look();
        if let Some(base) = &base {
            scene.time_of(base).map_err(only)?;
        }
        scene.is_known(base.as_deref())?;
        let access = scene.by.access.clone();
        let (gpu, studio, jobs) = (&self.gpu, &self.studio, &mut self.jobs);
        let export = || scene.export(&steps, prepared, gpu, studio, jobs, cancelled);
        let done = access.enter(export);
        access.take_refused();
        let done = done?;
        // A picture is there soon, and its caller would only ask for it.
        let pictures = steps.iter().all(|step| step.op == "image.save");
        let began = self.jobs.running().filter(|_| pictures);
        Ok(match (done, began) {
            (Some(answer), Some(job)) => Begun::Waits(Wait::Export {
                job: job.clone(),
                answer,
                until: Instant::now() + SOON,
            }),
            (done, _) => Begun::Done(done),
        })
    }
}

impl Scene {
    fn new(mut editor: Editor, source: Source, grants: Grants) -> Scene {
        let conn = editor.connect();
        let from = editor.revision();
        let mut scene = Scene {
            untouched: editor.clock(),
            project: editor.project_since(),
            editor,
            egui: egui::Context::default(),
            by: Caller {
                access: grants.read,
                writing: Writing::new(grants.write, grants.overwrite),
                conn,
                visitor: None,
            },
            late: 0.0,
            nonce: RandomState::new().hash_one(()),
            opened: Opened {
                handles: Handles::default(),
                revision: 0,
                base: String::new(),
                stamp: 0,
                source: source.clone(),
            },
            sources: vec![(from, source)],
            fault: None,
        };
        scene.look();
        scene
    }

    /// Brings what the callers are told up to what the editor holds now.
    fn look(&mut self) {
        let clock = self.editor.clock();
        if self.editor.project_since() != self.project {
            // The person opened it.
            self.came_from(Source::default());
        }
        self.opened.base = self.base(clock);
        let opened = &mut self.opened;
        opened.handles.sync(&self.editor.doc);
        opened.revision = self.editor.revision();
        opened.stamp = match clock == self.untouched {
            true => opened.source.stamp,
            false => hash((self.nonce, clock)),
        };
    }

    fn base(&self, clock: u64) -> String {
        format!("{:016x}.{clock}", self.nonce)
    }

    /// The project that is here now came from `source`.
    fn came_from(&mut self, source: Source) {
        self.project = self.editor.project_since();
        self.sources.push((self.editor.revision(), source.clone()));
        self.opened.source = source;
    }

    /// The caller has looked at the project that is here.
    fn knows_project(&mut self) {
        if let Some(visitor) = &mut self.by.visitor {
            visitor.knows = Some(self.editor.project_since());
        }
    }

    /// Refuses a visitor who has not looked at this project, unless `base` shows that it has.
    fn is_known(&mut self, base: Option<&str>) -> Result<(), Errors> {
        let time = base.and_then(|base| self.time_of(base).ok());
        let since = self.editor.project_since();
        let known = time.is_some_and(|time| time >= since);
        match &self.by.visitor {
            Some(visitor) if !known && visitor.knows != Some(since) => {
                let message = "この画面の今のプロジェクトを、まだ読んでいません。read で確かめてから、もう一度頼みます";
                Err(only(fail(Code::Conflict, "", message)))
            }
            _ => Ok(()),
        }
    }

    /// Refuses the operations that do not run while the scene plays.
    fn is_ready(&self, verb: Verb, steps: &[Step]) -> Result<(), Errors> {
        let Some(why) = busy(&self.editor) else {
            return Ok(());
        };
        let mut errors = Errors::default();
        for (i, step) in steps.iter().enumerate() {
            if find(&step.op).is_some_and(|op| op.when == When::Stopped) {
                errors.add(&item(verb, i), || (*why).clone());
            }
        }
        match errors.total() {
            0 => Ok(()),
            _ => Err(errors),
        }
    }

    /// The time that `base` stands for, if it is of this scene.
    fn time_of(&mut self, base: &str) -> Result<u64, Fail> {
        let time = base.split_once('.').and_then(|(nonce, clock)| {
            let nonce = u64::from_str_radix(nonce, 16).ok()?;
            (nonce == self.nonce).then_some(clock.parse().ok()?)
        });
        let now = self.editor.clock();
        time.filter(|time| *time <= now).ok_or_else(|| {
            let message = "この base は、今の場面のものではありません。読み直します";
            let mut e = fail(Code::Conflict, "base", message);
            *e = e.got(&json!(base));
            e
        })
    }

    /// Whether the session ends, the time to go by next, and the results.
    fn edit(
        &mut self,
        edit: &spec::Edit,
        prepared: Vec<Prepared>,
        gpu: &OnceCell<Option<Gpu>>,
        jobs: &mut Jobs,
    ) -> Result<(bool, String, Vec<Value>), Errors> {
        let base = edit.base.as_deref().map(|base| self.time_of(base));
        let base = base.transpose().map_err(only)?;
        self.look();
        let mut conn = match base {
            Some(time) => self.by.conn.as_of(time),
            None => self.by.conn.clone(),
        };
        let mut names = BTreeSet::new();
        let ops = edit.ops.iter().filter_map(|step| find(&step.op));
        conn.ops = ops
            .map(|op| op.name)
            .filter(|name| names.insert(*name))
            .collect();
        conn.dry_run = edit.dry_run;
        // `is_ready` let only those through that may.
        conn.while_playing = true;

        let mut stage = Stage {
            handles: self.opened.handles.clone(),
            editor: &mut self.editor,
            egui: &self.egui,
            gpu,
            conn: &mut conn,
            access: &self.by.access,
            sources: &self.sources,
            source: None,
            closing: false,
            passed: false,
            late: &mut self.late,
            jobs,
            warnings: Vec::new(),
            visitor: self.by.visitor.as_ref(),
        };
        let mut steps = Vec::new();
        let mut alone = None;
        for op in prepared {
            match op {
                Prepared::Step(step) => steps.push(step),
                Prepared::Alone(op) => alone = Some(op.run),
                _ => unreachable!("`prepare` checked the verb"),
            }
        }
        let place = |i: Option<usize>, e: Fail| match i {
            Some(i) => {
                let mut errors = Errors::default();
                errors.add(&At::Root, || placed(*e, Verb::Edit, i, &edit.ops[i].op));
                errors
            }
            None => only(e),
        };
        let mut results = match alone {
            Some(run) => {
                let mut result = run(&mut stage).map_err(|e| place(Some(0), e))?;
                result["warnings"] = std::mem::take(&mut stage.warnings).into();
                vec![result]
            }
            None => edit::steps(&mut stage, steps).map_err(|(i, e)| place(i, e))?,
        };
        let Stage {
            handles,
            source,
            closing,
            passed,
            ..
        } = stage;
        if edit.dry_run {
            return Ok((false, self.opened.base.clone(), results));
        }
        // What the person did meanwhile is not read, and must not count as that with the next edit.
        let known = self.by.visitor.as_ref().map(|_| self.editor.known(&conn));
        let known = known.filter(|known| *known < self.editor.clock());
        match base {
            Some(time) => self.by.conn.join(conn, time),
            None => self.by.conn = conn,
        }
        self.opened.handles = handles;
        self.fault = None;
        let shown = if passed { Ok(()) } else { self.show() };
        if let (Err(_), Some(last)) = (shown, results.last_mut()) {
            let message = "変更は残りましたが、画面上の姿勢を計算し直せませんでした";
            let warnings = last["warnings"].as_array_mut();
            warnings
                .expect("just made")
                .push(warning("NOT_SHOWN", message, None));
        }
        if let Some(source) = source {
            self.came_from(source);
        }
        self.look();
        let base = known.map_or_else(|| self.opened.base.clone(), |known| self.base(known));
        Ok((closing, base, results))
    }

    /// The bones stand where the keys and the edit put them, as after the next pass of a window.
    /// No time goes by. While playing they stand at the playhead already, and what may be edited
    /// then moves none.
    fn show(&mut self) -> Result<(), transact::Refused> {
        let settle = |e: &mut Editor| match e.playing() {
            true => Ok(()),
            false => transact::guarded(|| e.pump(e.last_pump_ms.unwrap_or(0))),
        };
        self.editor.look(&mut self.by.conn, settle)
    }

    fn export(
        &mut self,
        steps: &[Step],
        prepared: Vec<Prepared>,
        gpu: &OnceCell<Option<Gpu>>,
        studio: &Studio,
        jobs: &mut Jobs,
        cancelled: &Cancelled,
    ) -> Result<Option<Value>, Errors> {
        let mut errors = Errors::default();
        let mut plan = Plan {
            editor: &self.editor,
            handles: &self.opened.handles,
            path: self.editor.path.clone(),
            source: &self.opened.source,
            gpu,
            studio,
            writing: &self.by.writing,
            job: Cell::new(false),
            shared: self.by.visitor.is_some(),
        };
        let mut taken = BTreeSet::new();
        let mut ready = Vec::new();
        for (i, op) in prepared.into_iter().enumerate() {
            let Prepared::Write(op) = op else {
                unreachable!("`prepare` checked the verb");
            };
            let checked = op(&plan).and_then(|output| {
                plan.path = output.project.clone().or(plan.path.take());
                export::check(output, &self.by.writing, &mut taken)
            });
            match checked {
                Ok(checked) => ready.push(checked),
                Err(e) => errors.add(&At::Root, || placed(*e, Verb::Export, i, &steps[i].op)),
            }
        }
        if errors.total() > 0 {
            return Err(errors);
        }
        let mut made = Vec::new();
        for (i, op) in ready.into_iter().enumerate() {
            if cancelled.get() {
                return Ok(None);
            }
            made.push(export::make(op, &plan).map_err(|e| {
                let mut errors = Errors::default();
                errors.add(&At::Root, || placed(*e, Verb::Export, i, &steps[i].op));
                errors
            })?);
        }
        if cancelled.get() {
            return Ok(None);
        }
        let (mut results, mut failed) = (Vec::new(), None);
        for (i, op) in made.into_iter().enumerate() {
            self.by.conn.ops = find(&steps[i].op).map(|op| op.name).into_iter().collect();
            let (editor, conn) = (&mut self.editor, &mut self.by.conn);
            let done = guarded(|| export::write(op, editor, conn, &self.by.writing, jobs));
            match done.and_then(|done| done) {
                Ok(result) => results.push(result),
                Err(e) => {
                    let mut errors = Errors::default();
                    errors.add(&At::Root, || placed(*e, Verb::Export, i, &steps[i].op));
                    failed = Some(errors.to_json());
                    break;
                }
            }
        }
        self.look();
        if let Some(mut answer) = failed {
            // The files of the ones before stay.
            answer["applied"] = (!results.is_empty()).into();
            answer["results"] = results.into();
            return Ok(Some(answer));
        }
        Ok(Some(
            json!({ "ok": true, "applied": true, "base": self.opened.base, "results": results }),
        ))
    }
}

/// Whether a caller that waits for a job waits no more. The requests behind one that stops the job
/// need it stopped.
fn enough(stops: bool, caller: &Cancelled) -> bool {
    match stops {
        true => caller.is_over(),
        false => caller.hurries(),
    }
}

/// `answer` of an edit with its preview. The edit is done and stays, whatever came of that.
fn previewed(mut answer: Value, picture: render::Pictured) -> Value {
    match picture {
        Ok((preview, images)) => {
            answer["preview"] = preview;
            answer["images"] = images;
        }
        Err(mut e) => {
            e.at = ["preview", &e.at].join(".").trim_end_matches('.').into();
            answer["preview"] = Value::Null;
            answer["preview_error"] = e.to_json();
        }
    }
    answer
}

/// Refuses everything that would change the scene, or begin a second job, while one runs.
fn idle(jobs: &Jobs) -> Result<(), Errors> {
    let Some(job) = jobs.running() else {
        return Ok(());
    };
    let message = format!(
        "仕事 {} が終わるまで待ちます。job で調べ、cancel:true で止められます",
        job.id
    );
    Err(only(fail(Code::Recording, "", &message)))
}

/// What `draw` makes of the scene, if there is something to draw with.
fn drawn<T>(
    scene: &Scene,
    device: &OnceCell<Option<Gpu>>,
    draw: impl FnOnce(&Handles) -> Result<T, Fail>,
) -> Result<T, Fail> {
    // The picture is made of a copy, so what a person holds goes on.
    let beside = scene.by.visitor.is_some() && !scene.editor.playing();
    let why = busy(&scene.editor).filter(|why| !beside || why.code != Code::UiBusy);
    if let Some(why) = why {
        return Err(why);
    }
    gpu(device).ok_or_else(render::no_gpu)?;
    guarded(|| scene.by.access.enter(|| draw(&scene.opened.handles)))?
}

/// The place of item `i` in the list of `verb`.
fn item(verb: Verb, i: usize) -> At<'static> {
    const READS: At = At::Key(&At::Root, "reads");
    const OPS: At = At::Key(&At::Root, "ops");
    At::Index(if verb == Verb::Read { &READS } else { &OPS }, i)
}

fn find(name: &str) -> Option<&'static Op> {
    ops().find(|op| op.name == name)
}

/// The operations of `steps` with their arguments, or every fault in them and in `errors`.
fn prepare(verb: Verb, steps: &[Step], mut errors: Errors) -> Result<Vec<Prepared>, Errors> {
    let mut prepared = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        let at = item(verb, i);
        match find(&step.op) {
            Some(op) if op.verb == verb => {
                prepared.extend((op.prepare)(&step.args, &at, &mut errors));
            }
            Some(op) => errors.add(&At::Key(&at, "op"), || {
                let message = format!("{} の操作です。{0} で呼びます", op.verb.name());
                OpError::new(Code::BadArgs, message).got(&json!(op.name))
            }),
            None => errors.add(&At::Key(&at, "op"), || unknown(&step.op, Some(verb))),
        }
    }
    match errors.total() {
        0 => Ok(prepared),
        _ => Err(errors),
    }
}

/// `f`, or the fault that a panic in it is. The process goes on, with the edits that nobody saved.
pub(super) fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, Fail> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|panic| {
        let mut e = fail(
            Code::Internal,
            "",
            "処理の途中で異常が起きました。同じ呼出しは、また失敗します",
        );
        let text = panic.downcast_ref::<String>().map(String::as_str);
        let text = text.or(panic.downcast_ref::<&str>().copied());
        e.detail = text.map(Into::into);
        e
    })
}

/// `e` of the operation `op`, number `i` in the list of `verb`.
fn placed(mut e: OpError, verb: Verb, i: usize, op: &str) -> OpError {
    let at = item(verb, i);
    e.at = match e.at.as_str() {
        "" => at.to_string(),
        inner => format!("{at}.{inner}"),
    };
    if e.code.retry() == Retry::FixArgs {
        e.usage = find(op).map(|op| (op.usage)(&mut Types::new()));
    }
    e
}

fn only(e: Fail) -> Errors {
    let mut errors = Errors::default();
    errors.add(&At::Root, || *e);
    errors
}

/// The candidates are those that `verb` takes, if there are any.
fn unknown(name: &str, verb: Option<Verb>) -> OpError {
    let word = name.split_once('.').map_or(name, |(family, _)| family);
    let near = ops().filter(|op| op.name.split('.').any(|part| part == word));
    let mut near: Vec<_> = near.collect();
    if near.iter().any(|op| Some(op.verb) == verb) {
        near.retain(|op| Some(op.verb) == verb);
    }
    let near = near.into_iter();
    let e = OpError::new(Code::BadArgs, "ない操作です。help で一覧を見られます");
    e.got(&json!(name)).candidates(near.map(|op| op.name))
}

/// The scene of a session that starts without a project.
fn new_scene() -> Result<(Editor, Source), Fail> {
    let new = || {
        let mut editor = Editor::empty();
        editor.physics.links_at_once = true;
        // `Document::startup` alone has no light: every model would be black.
        editor.apply(Command::NewScene)?;
        editor.modified = false;
        editor.pump(0)?;
        Ok(editor)
    };
    let editor = new().map_err(|detail: String| {
        let mut e = fail(Code::Internal, "", "新しい場面を作れません");
        e.detail = Some(detail);
        e
    })?;
    Ok((editor, Source::default()))
}

/// The arguments of the verbs that work, for a caller without the descriptions of the MCP tools.
fn verbs() -> Value {
    let types = &mut Types::new();
    json!({
        "read": args::usage::<spec::Read>("read", types),
        "edit": args::usage::<spec::Edit>("edit", types),
        "render": args::usage::<spec::Render>("render", types),
        "export": args::usage::<spec::Export>("export", types),
        "job": args::usage::<spec::Job>("job", types),
        "help": args::usage::<spec::Help>("help", types),
    })
}

/// The operations asked for, in full as far as they go into `room`.
fn help(params: &Value, room: usize) -> Result<Value, Errors> {
    let mut errors = Errors::default();
    let help = args::read::<spec::Help>("help", params, &At::Root, &mut errors).ok_or(errors)?;
    if help
        == (spec::Help {
            ops: None,
            search: None,
        })
    {
        let list: Vec<_> = ops().map(short).collect();
        return Ok(json!({ "ok": true, "verbs": verbs(), "ops": list }));
    }
    let mut errors = Errors::default();
    let names = help.ops.unwrap_or_default();
    let list = At::Key(&At::Root, "ops");
    for (i, name) in names.iter().enumerate() {
        if !ops().any(|op| op.name == name) {
            errors.add(&At::Index(&list, i), || OpError {
                code: Code::NotFound,
                ..unknown(name, None)
            });
        }
    }
    if errors.total() > 0 {
        return Err(errors);
    }
    let word = help.search.map(|word| word.to_lowercase());
    let found = |op: &&Op| {
        let text = || {
            let usage = (op.usage)(&mut Types::new());
            format!("{} {} {usage} {}", op.name, op.about(), op.returns).to_lowercase()
        };
        names.iter().any(|name| name == op.name)
            || word.as_ref().is_some_and(|word| text().contains(word))
    };
    let found: Vec<_> = ops().filter(found).collect();
    if found.is_empty() {
        let list: Vec<_> = ops().map(short).collect();
        let message = "当てはまる操作がないので、全部の操作の一覧を返しました。引数は ops に名前を渡して調べます";
        let warnings = [warning("NO_MATCH", message, Some("search".into()))];
        return Ok(json!({ "ok": true, "ops": list, "types": {}, "warnings": warnings }));
    }
    let mut shown: Vec<_> = found.iter().map(|op| short(op)).collect();
    let mut types = Types::new();
    let mut length = size(&json!(shown));
    let mut out = json!({ "ok": true });
    for (op, shown) in found.iter().zip(&mut shown) {
        let mut known = types.clone();
        (op.outputs)(&mut known);
        let mut whole = shown.clone();
        whole["usage"] = (op.usage)(&mut known).into();
        whole["returns"] = op.returns.into();
        whole["when"] = match op.when {
            When::Always => "いつでも",
            When::Stopped => "停止中",
        }
        .into();
        length += size(&whole) - size(shown) + size(&json!(known)) - size(&json!(types));
        if length > room {
            let message = "長いので、usage と returns は途中の操作までです。残りは、ops に名前を渡して調べます";
            out["warnings"] = json!([{ "code": "TRUNCATED", "message": message, "at": "ops" }]);
            break;
        }
        (*shown, types) = (whole, known);
    }
    out["ops"] = shown.into();
    out["types"] = json!(types);
    Ok(out)
}

/// What a list of operations says of one.
fn short(op: &Op) -> Value {
    json!({ "op": op.name, "verb": op.verb.name(), "about": op.about() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn help_leaves_out_the_forms_that_do_not_fit() {
        // A word of a few operations: the names of all of them alone fill the room below.
        let look = json!({ "search": "bone" });
        let whole = help(&look, usize::MAX).unwrap();
        assert!(whole.get("warnings").is_none());
        // The names of all operations, and the forms of some.
        let names: Vec<_> = ops().map(short).collect();
        let room = size(&json!(names)) + 2000;
        let some = help(&look, room).unwrap();
        // The warning comes on top.
        assert!(size(&some) < room + 400, "{}", size(&some));
        assert_eq!(some["warnings"][0]["code"], "TRUNCATED");
        let (some, whole) = [&some, &whole].map(|v| v["ops"].as_array().unwrap()).into();
        assert_eq!(some.len(), whole.len());
        let full = some.iter().zip(whole).take_while(|(a, b)| a == b).count();
        assert!((1..some.len()).contains(&full), "{full}");
        for (some, whole) in some.iter().zip(whole).skip(full) {
            assert_eq!(
                (&some["op"], &some["about"]),
                (&whole["op"], &whole["about"])
            );
            assert!(some.get("usage").is_none());
        }
    }

    /// A scene with two models, of which the first is selected.
    fn session() -> Session {
        let mut editor = Editor::empty();
        editor.apply(Command::NewScene).unwrap();
        for file in ["chain8.pmx", "morph4.pmx"] {
            editor.load_model(&fixture(file)).unwrap();
        }
        Session::over(editor, Access::default())
    }

    fn fixture(name: &str) -> PathBuf {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        fixtures.join(name)
    }

    fn editor(session: &mut Session) -> &mut Editor {
        &mut session.scene.as_mut().unwrap().editor
    }

    fn edit(session: &mut Session, params: Value) -> Value {
        session.call(Verb::Edit, &params)
    }

    fn all(session: &Session) -> (Vec<u8>, String, bool) {
        let (editor, _) = session.scene().unwrap();
        let doc = &editor.doc;
        (
            doc.save().unwrap(),
            format!("{:?}", doc.edit),
            editor.modified,
        )
    }

    /// What the playback of the person moves is nobody's work, and what they set is.
    #[test]
    fn the_view_moves_while_the_person_plays() {
        let modes = [(true, false), (true, true), (false, false), (false, true)];
        for (camera_mode, follow) in modes {
            for theirs in [false, true] {
                let mut person = session();
                let e = editor(&mut person);
                e.apply(Command::SelectCameraMode).unwrap();
                for (frame, distance) in [(0, -20.0), (60, -80.0)] {
                    e.seek(frame).unwrap();
                    e.edit_camera_controls(|c| c.distance = distance).unwrap();
                    let tracks = vec![mds_doc::GlobalTrack::Camera];
                    e.apply(Command::RegisterGlobalKeys(tracks)).unwrap();
                }
                e.seek(0).unwrap();
                e.apply(Command::SetCameraReference(0)).unwrap();
                e.apply(Command::SetFollowCamera(follow)).unwrap();
                if !camera_mode {
                    let slot = e.doc.pmm.models[0].slot;
                    e.apply(Command::SelectModel(slot)).unwrap();
                }
                let session =
                    &mut Session::over(std::mem::replace(e, Editor::empty()), Access::default());
                let e = editor(session);
                if theirs {
                    e.apply(Command::SetCameraReference(1)).unwrap();
                }
                e.toggle_play(0).unwrap();
                (1..=10).for_each(|n| e.pump(n * 33).unwrap());
                let view =
                    json!({ "op": "view.set", "rotation_deg": [0, 30, 0], "reference": "bone" });
                let answer = edit(session, json!({ "ops": [view] }));
                let name = format!("{camera_mode} {follow} {theirs}: {answer}");
                assert!(editor(session).playing(), "{name}");
                match theirs {
                    true => {
                        assert_eq!(answer["errors"][0]["code"], "CONFLICT", "{name}");
                        let names = &answer["errors"][0]["candidates"];
                        assert_eq!(names, &json!(["view"]), "{name}");
                    }
                    false => assert_eq!(answer["ok"], true, "{name}"),
                }
            }
        }
    }

    fn key(frame: u32) -> Value {
        json!({ "op": "trial.key", "frame": frame })
    }

    fn base(session: &mut Session) -> Value {
        session.call(Verb::Read, &json!({}))["base"].clone()
    }

    #[test]
    fn an_edit_that_fails_at_its_end_leaves_nothing() {
        let session = &mut session();
        for (last, code) in [
            (json!({ "op": "trial.fail", "model": "m9" }), "NOT_FOUND"),
            (json!({ "op": "trial.panic" }), "INTERNAL"),
        ] {
            let before = (all(session), base(session));
            let answer = edit(session, json!({ "ops": [key(30), key(40), last] }));
            let error = &answer["errors"][0];
            assert_eq!(
                (&answer["applied"], &error["code"]),
                (&json!(false), &json!(code)),
                "{answer}"
            );
            if code == "NOT_FOUND" {
                assert_eq!(error["at"], "ops[2].model");
                assert_eq!(error["candidates"], json!(["m1", "m2"]));
            }
            assert_eq!((all(session), base(session)), before, "{code}");
        }
        let answer = edit(session, json!({ "ops": [key(30), key(30), key(40)] }));
        assert_eq!(answer["ok"], true, "{answer}");
        let changed: Vec<_> = (0..3)
            .map(|i| answer["results"][i]["changed"].clone())
            .collect();
        assert_eq!(changed, [true, false, true]);
        let track = editor(session).doc.pmm.light.track(0);
        assert_eq!(track.map(|k| k.frame).collect::<Vec<_>>(), [0, 30, 40]);
    }

    #[test]
    fn a_dry_run_says_what_would_change_and_changes_nothing() {
        let session = &mut session();
        let before = (all(session), base(session));
        for ops in [
            json!([key(30), { "op": "trial.loose" }]),
            json!([{ "op": "project.new", "discard_unsaved": true }]),
            json!([{ "op": "app.quit", "discard_unsaved": true }]),
        ] {
            let answer = edit(session, json!({ "ops": ops, "dry_run": true }));
            let seen = (&answer["ok"], &answer["applied"]);
            assert_eq!(seen, (&json!(true), &json!(false)), "{answer}");
            assert_eq!(answer["base"], before.1);
            assert_eq!((all(session), base(session)), before);
        }
        let failing = json!({ "ops": [key(30), { "op": "trial.panic" }], "dry_run": true });
        assert_eq!(edit(session, failing)["errors"][0]["code"], "INTERNAL");
        // What it did not do is not in the way of the edit.
        let answer = edit(session, json!({ "ops": [key(30)], "base": before.1 }));
        assert_eq!(answer["results"][0]["changed"], true, "{answer}");
    }

    #[test]
    fn a_value_that_no_key_holds_is_warned_of() {
        let session = &mut session();
        let answer = edit(
            session,
            json!({ "ops": [key(5), { "op": "trial.loose" }, key(5)] }),
        );
        let warnings = |i: usize| answer["results"][i]["warnings"].as_array().unwrap();
        assert_eq!([0, 1, 2].map(|i| warnings(i).len()), [0, 1, 0], "{answer}");
        assert_eq!(warnings(1)[0]["code"], "NOT_KEPT");
        assert_eq!(answer["results"][1]["changed"], false);
    }

    fn image(answer: &Value) -> &str {
        answer["images"][0]["data"].as_str().expect("a picture")
    }

    /// What would take too long for one call goes on as a job, with the same picture in the end.
    #[test]
    fn a_slow_picture_becomes_a_job() {
        let dir = std::env::temp_dir().join(format!("mds-agent-slow-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (session, quick) = (&mut session(), &mut session());
        session.studio.patience = Duration::ZERO;
        quick.studio.patience = Duration::MAX;
        let render = json!({ "frames": [1500], "size": 128 });
        let wanted = quick.call(Verb::Render, &render);
        let began = session.call(Verb::Render, &render);
        assert_eq!(
            (&began["ok"], &began["job"], &began["state"]),
            (&json!(true), &json!("j1"), &json!("running")),
            "{began}"
        );
        let edited = edit(session, json!({ "ops": [key(3)] }));
        assert_eq!(edited["errors"][0]["code"], "RECORDING", "{edited}");
        let told = session.call(Verb::Job, &json!({ "wait_s": 25 }));
        assert_eq!(told["done"], began["total"], "{told}");
        assert_eq!(image(&told), image(&wanted));
        assert_eq!(told["result"]["frames"], json!([1500]));
        // The command line waits, and says it as if it had not taken long.
        let began = session.call(Verb::Render, &render);
        let mut whole = session.finish(began);
        whole["base"] = wanted["base"].clone();
        assert_eq!(whole, wanted);

        let save = |name: &str| {
            let op = json!({ "op": "image.save", "path": dir.join(name), "frame": 1500,
                "size": [128, 72], "allow_missing": true });
            json!({ "ops": [op, { "op": "trial.write", "path": dir.join("x") }] })
        };
        let wanted = quick.call(Verb::Export, &save("quick.png"));
        std::fs::remove_file(dir.join("x")).unwrap();
        let began = session.call(Verb::Export, &save("slow.png"));
        assert_eq!(began["results"][0]["state"], "running", "{began}");
        assert!(!dir.join("slow.png").exists() && dir.join("x").exists());
        let done = session.finish(began);
        assert_eq!(
            done["results"][0]["warnings"],
            wanted["results"][0]["warnings"]
        );
        assert_eq!(done["results"][0]["state"], "done", "{done}");
        let [slow, quick] = ["slow.png", "quick.png"].map(|n| std::fs::read(dir.join(n)).unwrap());
        assert!(slow == quick);

        session.call(Verb::Render, &json!({ "frames": [900_000] }));
        let keep = json!({ "cancel": true, "keep_partial": true });
        let refused = session.call(Verb::Job, &keep);
        assert_eq!(refused["errors"][0]["at"], "keep_partial", "{refused}");
        let stopped = session.call(Verb::Job, &json!({ "cancel": true }));
        assert_eq!(stopped["state"], "cancelled", "{stopped}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `mocap.stop` finds a recording that is over, but whose keys are not in the scene yet: no
    /// call came between, whose first deed that is.
    #[test]
    fn a_recording_is_stopped_before_its_keys_are_there() {
        for (discard, state) in [(false, "done"), (true, "cancelled")] {
            let session = &mut session();
            for op in [
                json!({ "op": "mocap.start", "source": "virtual", "model": "m1",
                    "sample_fps": 300 }),
                json!({ "op": "mocap.record", "start_frame": 10, "countdown_ms": 0,
                    "max_samples": 5 }),
            ] {
                let answer = edit(session, json!({ "ops": [op] }));
                assert_eq!(answer["ok"], true, "{answer}");
            }
            let before = all(session);
            session.jobs.last().unwrap().wait(None, || false);
            let stop = json!({ "ops": [{ "op": "mocap.stop", "discard": discard }] });
            let Ok(Begun::Done(Some(answer))) = session.edit(&stop) else {
                panic!("it does not stop");
            };
            let out = &answer["results"][0];
            assert_eq!(out["stopped"], true, "{out}");
            let kept = json!({ "model": "m1", "from": 10, "to": 14, "samples": 5, "keys": 15,
                "stopped_by": "limit" });
            let (registered, discarded) = match discard {
                true => (None, Some(json!(5))),
                false => (Some(kept), None),
            };
            assert_eq!(out.get("registered"), registered.as_ref(), "{out}");
            assert_eq!(out.get("discarded_samples"), discarded.as_ref(), "{out}");
            assert_eq!(session.call(Verb::Job, &json!({}))["state"], state);
            assert_eq!(all(session).0 == before.0, discard);
        }
    }

    /// The preview shows the pose that the edit left on screen, which moving to the frame would
    /// take back.
    #[test]
    fn a_preview_shows_a_pose_that_no_key_holds() {
        let session = &mut session();
        let before = edit(session, json!({ "ops": [key(30)], "preview": {} }));
        assert_eq!(before["preview"]["warnings"], json!([]), "{before}");
        let bones = json!([{ "bone": "#1", "rotation_quat": [0.0, 0.0, 0.6, 0.8] }]);
        let bow = json!([{ "op": "pose.set", "model": "m1", "bones": bones }]);
        let after = edit(session, json!({ "ops": bow, "preview": {} }));
        let preview = &after["preview"];
        assert_eq!(preview["warnings"][0]["code"], "UNREGISTERED", "{after}");
        assert_eq!(
            (&preview["physics"], &preview["frames"]),
            (&json!("settled"), &json!([0]))
        );
        assert_ne!(image(&before), image(&after));
        // An edit of something else goes on showing it, and so does `render`.
        let later = edit(session, json!({ "ops": [key(40)], "preview": {} }));
        let render = session.call(Verb::Render, &json!({}));
        assert_eq!([image(&later), image(&render)], [image(&after); 2]);
        // Another frame does not have it.
        let other = json!({ "frames": [1], "physics": "settled" });
        let other = session.call(Verb::Render, &other);
        assert_eq!(other["warnings"][0]["code"], "UNREGISTERED", "{other}");
        assert_ne!(image(&other), image(&after));
    }

    /// Its pose is that of the playhead, at which none of the frames that a picture can have is.
    #[test]
    fn a_playing_scene_is_not_drawn() {
        let session = &mut session();
        let play = json!([{ "op": "playback.set", "playing": true }]);
        let answer = edit(session, json!({ "ops": play, "preview": {} }));
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["preview"], Value::Null);
        assert_eq!(answer["preview_error"]["code"], "PLAYING");
        assert!(editor(session).playing());
        let save = json!({ "op": "image.save", "path": "/tmp/none.png", "allow_missing": true });
        for (verb, params) in [
            (Verb::Render, json!({})),
            (Verb::Export, json!({ "ops": [save] })),
        ] {
            let answer = session.call(verb, &params);
            assert_eq!(answer["errors"][0]["code"], "PLAYING", "{answer}");
        }
        let stop = json!([{ "op": "playback.set", "playing": false }]);
        let answer = edit(session, json!({ "ops": stop, "preview": {} }));
        assert_eq!(answer["preview"]["frames"], json!([0]), "{answer}");
    }

    #[test]
    fn without_a_gpu_the_edit_is_done_and_nothing_is_drawn() {
        let session = &mut session();
        assert!(session.gpu.set(None).is_ok());
        let answer = edit(session, json!({ "ops": [key(30)], "preview": {} }));
        assert_eq!(
            (&answer["ok"], &answer["applied"], &answer["preview"]),
            (&json!(true), &json!(true), &Value::Null),
            "{answer}"
        );
        assert_eq!(answer["preview_error"]["code"], "NO_GPU");
        assert_eq!(editor(session).doc.pmm.light.track(0).count(), 2);
        let save = json!({ "op": "image.save", "path": "/tmp/none.png", "allow_missing": true });
        for (verb, params) in [
            (Verb::Render, json!({})),
            (Verb::Export, json!({ "ops": [save] })),
        ] {
            let answer = session.call(verb, &params);
            assert_eq!(answer["errors"][0]["code"], "NO_GPU", "{answer}");
        }
        assert!(!Path::new("/tmp/none.png").exists());
    }

    #[test]
    fn a_lost_device_is_replaced() {
        let session = &mut session();
        let whole = session.call(Verb::Render, &json!({}));
        for _ in 0..2 {
            session.studio.lose_device();
            let again = session.call(Verb::Render, &json!({}));
            assert_eq!(again["ok"], true, "{again}");
            assert_eq!(image(&again), image(&whole));
        }
    }

    /// What a name or its folder is refused for is told before anything is made: a picture can
    /// take minutes. Nor is more made for somebody who does not wait any longer.
    #[test]
    fn nothing_is_made_in_vain() {
        let dir = std::env::temp_dir().join(format!("mds-agent-vain-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let session = &mut session();
        std::fs::write(dir.join("taken"), "x").unwrap();
        let write = |name: &str, mark: &str| json!({ "op": "trial.write", "path": dir.join(name), "makes": dir.join(mark) });
        let there = |name: &str| dir.join(name).exists();
        for (name, code) in [("taken", "OVERWRITE_DENIED"), ("none/b", "FILE")] {
            let ops = [write("a", "mark"), write(name, "mark2")];
            let answer = session.call(Verb::Export, &json!({ "ops": ops }));
            let error = &answer["errors"][0];
            assert_eq!(
                (&error["code"], &error["at"]),
                (&json!(code), &json!("ops[1]")),
                "{answer}"
            );
            assert!(!there("mark") && !there("a"), "{name}");
        }

        let ops = json!({ "ops": [write("a", "mark"), write("b", "mark2")] });
        let cancelled = Cancelled::default();
        cancelled.set();
        let answer = session.call_until(Verb::Export, &ops, &cancelled);
        assert_eq!(answer, None);
        assert!(!there("mark") && !there("a"));
        let answer = session.call(Verb::Export, &ops);
        assert_eq!(answer["ok"], true, "{answer}");
        assert!(there("mark2") && there("a") && there("b"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// To write a model is not to read what the person changed in it, whether that is refused then
    /// or not.
    #[test]
    fn a_saved_model_is_not_read_by_that() {
        let dir = std::env::temp_dir().join(format!("mds-agent-unread-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut scene = Editor::empty();
        scene.apply(Command::NewScene).unwrap();
        scene.load_model(&fixture("chain8.pmd")).unwrap();
        let session = &mut Session::over(scene, Access::default());
        let rename = |by: &str| json!({ "op": "model.edit_file", "english": { "name": by } });
        let person = |session: &mut Session| {
            let command = Command::SetEnglishName {
                name: mds_doc::EnglishName::Model,
                text: "person".into(),
            };
            editor(session).apply(command).unwrap();
        };
        let name = |session: &mut Session| editor(session).doc.pmm.models[0].name_en.text.clone();
        for (i, save) in [false, true].into_iter().enumerate() {
            let ops = [rename(&format!("own {i}"))];
            let read = base(session);
            let own = edit(session, json!({ "ops": ops, "base": read }));
            assert_eq!(own["ok"], true, "{own}");
            person(session);
            if save {
                let ops = json!([{ "op": "model.save", "path": dir.join("a.pmd") }]);
                let answer = session.call(Verb::Export, &json!({ "ops": ops }));
                assert_eq!(answer["ok"], true, "{answer}");
            }
            // Nor with what was read before the person came.
            for edited in [
                json!({ "ops": [rename("agent")] }),
                json!({ "ops": [rename("agent")], "base": own["base"] }),
            ] {
                let answer = edit(session, edited);
                assert_eq!(answer["errors"][0]["code"], "CONFLICT", "{answer}");
                assert_eq!(name(session), "person", "{save}");
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Also when it comes back beside a change of the person, after which it is not the scene of
    /// back then as a whole.
    #[test]
    fn an_edit_of_a_file_that_comes_back_is_unsaved_again() {
        let session = &mut session();
        let unsaved = |session: &mut Session| {
            let answer = session.call(Verb::Read, &json!({ "reads": [{ "op": "project.get" }] }));
            answer["results"][0]["unsaved_model_files"].clone()
        };
        let back = |session: &mut Session, revision: &Value| {
            let restore = json!({ "op": "history.restore", "revision": revision });
            let answer = edit(session, json!({ "ops": [restore] }));
            assert_eq!(answer["ok"], true, "{answer}");
        };
        let rename = json!({ "op": "model.edit_file", "model": "m2", "english": { "name": "x" } });
        let edited = edit(session, json!({ "ops": [rename] }))["revision"].clone();
        assert_eq!(unsaved(session), json!(["m2"]));
        back(session, &json!(1));
        assert_eq!(unsaved(session), json!([]));
        editor(session).options.stop_frame = 90;
        back(session, &edited);
        assert_eq!(unsaved(session), json!(["m2"]));
    }

    /// Those that stand alone, a wrong verb and wrong arguments: all of it is told at once, before
    /// anything runs.
    #[test]
    fn an_operation_that_stands_alone_is_not_mixed() {
        let session = &mut session();
        let before = all(session);
        for alone in [
            json!({ "op": "project.new", "discard_unsaved": true }),
            json!({ "op": "project.open", "path": "/none.pmm", "discard_unsaved": true }),
            json!({ "op": "app.quit", "discard_unsaved": true }),
            json!({ "op": "history.undo", "model": "m1" }),
            json!({ "op": "history.redo", "model": "m1" }),
            json!({ "op": "history.restore", "revision": 0 }),
        ] {
            for (ops, at) in [
                (json!([key(30), alone]), "ops[1].op"),
                (json!([alone, key(30)]), "ops[0].op"),
            ] {
                let answer = edit(session, json!({ "ops": ops }));
                let errors = answer["errors"].as_array().unwrap();
                assert_eq!(errors.len(), 1, "{answer}");
                assert_eq!(
                    (&errors[0]["code"], &errors[0]["at"]),
                    (&json!("BAD_ARGS"), &json!(at))
                );
            }
        }
        let wrong = json!({ "ops": [{ "op": "project.get" }, { "op": "project.save" },
            { "op": "trial.key" }, { "op": "none" }], "preview": {}, "dry_run": true });
        let answer = edit(session, wrong);
        let at = answer["errors"].as_array().unwrap().iter();
        let at: Vec<_> = at.map(|e| e["at"].as_str().unwrap()).collect();
        assert_eq!(
            at,
            [
                "preview",
                "ops[0].op",
                "ops[1].op",
                "ops[2].frame",
                "ops[3].op"
            ]
        );
        assert_eq!(all(session), before);
    }

    /// A range that the person changed is refused before the scene starts to play.
    #[test]
    fn a_range_in_conflict_starts_no_playback() {
        let session = &mut session();
        editor(session).options.stop_frame = 90;
        let op = json!({ "op": "playback.set", "playing": true, "start_frame": 3 });
        let answer = edit(session, json!({ "ops": [op] }));
        let error = &answer["errors"][0];
        assert_eq!(error["code"], "CONFLICT", "{answer}");
        assert_eq!(error["candidates"], json!(["playback"]));
        let editor = editor(session);
        assert!(!editor.playing());
        let options = editor.options;
        assert_eq!((options.start_frame, options.stop_frame), (0, 90));
    }

    /// The person moves the view after the agent read it, by the shift or by what it goes around.
    #[test]
    fn a_view_that_a_person_moved_since_is_a_conflict() {
        for command in [
            Command::SetViewOffset([2.0, 3.0]),
            Command::SetCameraReference(1),
        ] {
            let session = &mut session();
            base(session);
            editor(session).apply(command).unwrap();
            let left = all(session);
            let mut turn = json!({ "ops": [{ "op": "view.set", "offset": [5, 6] }] });
            let answer = edit(session, turn.clone());
            assert_eq!(answer["errors"][0]["code"], "CONFLICT", "{answer}");
            assert_eq!(answer["errors"][0]["candidates"], json!(["view"]));
            assert_eq!(all(session), left);
            turn["base"] = base(session);
            let answer = edit(session, turn);
            assert_eq!(answer["ok"], true, "{answer}");
        }
    }

    /// The person changes something after the agent read it.
    #[test]
    fn what_a_person_changed_since_is_a_conflict() {
        let session = &mut session();
        let old = base(session);
        let light = [
            Command::SetLight {
                color: [0.5; 3],
                direction: [0.0, -1.0, 0.0],
            },
            Command::RegisterGlobalKeys(vec![mds_doc::GlobalTrack::Light]),
        ];
        for command in light {
            editor(session).apply(command).unwrap();
        }
        let before = all(session);
        for params in [
            json!({ "ops": [key(30)] }),
            json!({ "ops": [key(30)], "base": old }),
        ] {
            let answer = edit(session, params);
            assert_eq!(answer["errors"][0]["code"], "CONFLICT", "{answer}");
            assert_eq!(answer["errors"][0]["candidates"], json!(["light"]));
            assert_eq!(all(session), before);
        }
        // Another project would take the change with it. A dry run says so, too.
        for op in ["project.new", "project.open"] {
            for dry_run in [true, false] {
                let mut op = json!({ "op": op, "discard_unsaved": true });
                if op["op"] == "project.open" {
                    op["path"] = fixture("swing600.pmm").to_str().unwrap().into();
                }
                let params = json!({ "ops": [op], "base": old, "dry_run": dry_run });
                let answer = edit(session, params);
                assert_eq!(answer["errors"][0]["code"], "CONFLICT", "{answer}");
                assert_eq!(all(session), before);
            }
        }
        for wrong in [
            "",
            "x.1",
            "0000000000000000.0",
            &format!("{}9", old.as_str().unwrap()),
        ] {
            let answer = edit(session, json!({ "ops": [key(30)], "base": wrong }));
            let error = &answer["errors"][0];
            assert_eq!(
                (&error["code"], &error["at"]),
                (&json!("CONFLICT"), &json!("base"))
            );
        }
        // It has read the change now, and knows its own edits from then on.
        let new = base(session);
        for frame in [30, 40] {
            let answer = edit(session, json!({ "ops": [key(frame)], "base": new }));
            assert_eq!(answer["ok"], true, "{answer}");
        }
        let answer = edit(session, json!({ "ops": [key(50)] }));
        assert_eq!(answer["ok"], true, "{answer}");
    }

    /// The models in a conflict are those of the scene that stays, not of the one that did not come.
    #[test]
    fn a_conflict_names_the_models_that_are_there() {
        let session = &mut session();
        let old = base(session);
        editor(session).seek(9).unwrap();
        for command in [
            Command::SelectModel(0),
            Command::SelectBones(vec![1]),
            Command::RegisterBoneKeys,
        ] {
            editor(session).apply(command).unwrap();
        }
        for mut op in [
            json!({ "op": "project.new" }),
            json!({ "op": "project.open", "path": fixture("swing600.pmm") }),
        ] {
            op["discard_unsaved"] = true.into();
            let answer = edit(session, json!({ "ops": [op], "base": old }));
            assert_eq!(answer["errors"][0]["candidates"], json!(["m1"]), "{answer}");
        }
        // None of the names is used up by it.
        let op = json!({ "op": "project.open", "path": fixture("swing600.pmm"),
            "discard_unsaved": true });
        let now = base(session);
        let answer = edit(session, json!({ "ops": [op], "base": now }));
        assert_eq!(answer["results"][0]["models"][0]["model"], "m3", "{answer}");
    }

    /// What was done before something went wrong stays, and the answer says so.
    #[test]
    fn a_panic_does_not_hide_what_is_done() {
        let dir = std::env::temp_dir().join(format!("mds-agent-panic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let session = &mut session();
        let write = |name: &str, panics: bool| json!({ "op": "trial.write", "path": dir.join(name), "panics": panics });
        let ops = [write("a", false), write("b", true), write("c", false)];
        let answer = session.call(Verb::Export, &json!({ "ops": ops }));
        let there: Vec<_> = ["a", "b", "c"].map(|name| dir.join(name).exists()).into();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(there, [true, false, false]);
        assert_eq!(
            (&answer["ok"], &answer["applied"]),
            (&json!(false), &json!(true))
        );
        assert_eq!(answer["results"].as_array().unwrap().len(), 1, "{answer}");
        let error = &answer["errors"][0];
        assert_eq!(
            (&error["code"], &error["at"]),
            (&json!("INTERNAL"), &json!("ops[1]"))
        );

        // No scene is known to do this: the bodies follow a bone that is not there.
        editor(session).physics.scene.models[0].bones.truncate(1);
        let answer = edit(session, json!({ "ops": [key(30)] }));
        assert_eq!(
            (&answer["ok"], &answer["applied"]),
            (&json!(true), &json!(true)),
            "{answer}"
        );
        assert_eq!(answer["results"][0]["warnings"][0]["code"], "NOT_SHOWN");
        let track = editor(session).doc.pmm.light.track(0);
        assert_eq!(track.map(|k| k.frame).collect::<Vec<_>>(), [0, 30]);
    }

    #[test]
    fn a_page_is_not_turned_after_an_edit() {
        let session = &mut session();
        let page = |cursor: Option<&Value>| {
            let mut read = json!({ "op": "bone.list", "model": "m1", "limit": 2 });
            if let Some(cursor) = cursor {
                read["cursor"] = cursor.clone();
            }
            json!({ "reads": [read] })
        };
        let first = session.call(Verb::Read, &page(None));
        let next = &first["results"][0]["next"];
        assert!(next.is_string(), "{first}");
        assert_eq!(session.call(Verb::Read, &page(Some(next)))["ok"], true);
        let answer = edit(session, json!({ "ops": [key(30)] }));
        assert_eq!(answer["ok"], true);
        let late = session.call(Verb::Read, &page(Some(next)));
        assert_eq!(late["errors"][0]["code"], "STALE_CURSOR", "{late}");
        // Nor is one from after the edit once that is taken back.
        let next = session.call(Verb::Read, &page(None))["results"][0]["next"].clone();
        let back = json!({ "op": "history.restore", "revision": 1 });
        let back = edit(session, json!({ "ops": [back] }));
        assert_eq!(back["ok"], true, "{back}");
        let late = session.call(Verb::Read, &page(Some(&next)));
        assert_eq!(late["errors"][0]["code"], "STALE_CURSOR", "{late}");
    }

    #[test]
    fn nothing_is_edited_while_the_scene_plays() {
        let session = &mut session();
        editor(session).toggle_play(0).unwrap();
        let answer = edit(
            session,
            json!({ "ops": [{ "op": "history.undo", "model": "m1" }] }),
        );
        assert_eq!(answer["errors"][0]["code"], "PLAYING", "{answer}");
        assert_eq!(answer["errors"][0]["at"], "ops[0]");
        assert_eq!(session.call(Verb::Read, &json!({}))["ok"], true);
    }

    /// What moves on screen while an agent plays is no change of somebody else.
    #[test]
    fn an_agent_may_write_what_its_own_playing_moved() {
        let camera = |x: f32| Command::SetCamera {
            position: [x, 10.0, 0.0],
            rotation: [0.0; 3],
            distance: -45.0,
            fov: 30.0,
            perspective: true,
        };
        let session = &mut session();
        let e = editor(session);
        for command in [
            Command::SelectCameraMode,
            Command::SetFrame(30),
            camera(30.0),
            Command::RegisterGlobalKeys(vec![mds_doc::GlobalTrack::Camera]),
            Command::SetFrame(0),
        ] {
            e.apply(command).unwrap();
        }
        base(session);
        for op in [
            json!({ "op": "playback.set", "playing": true, "stop_at_playhead": true }),
            json!({ "op": "playback.advance", "frames": 10 }),
            json!({ "op": "playback.set", "playing": false }),
            json!({ "op": "playback.set", "playing": true, "stop_frame": 20, "loop": false }),
            json!({ "op": "playback.advance", "frames": 30 }),
        ] {
            let before = base(session);
            let answer = edit(session, json!({ "ops": [op], "base": before }));
            assert_eq!(answer["ok"], true, "{answer}");
            let scene = session.scene.as_mut().unwrap();
            scene.by.conn.while_playing = true;
            scene.by.conn.dry_run = true;
            let write = scene.editor.transact(&mut scene.by.conn, |tx| {
                tx.here(Some(mds_doc::retarget::Target::Scene))?;
                tx.run(camera(3.0)).map_err(|e| e.to_string())
            });
            // While playing, that is not for an edit.
            let busy = scene.editor.playing();
            assert_eq!(write.is_err(), busy, "{write:?}");
        }
    }

    /// The person goes on in the project that an agent brought: the one before comes back as long
    /// as nothing is lost by it, and the rest of what the agent did goes with it.
    #[test]
    fn a_person_who_went_on_keeps_the_new_project() {
        type Act = fn(&mut Editor);
        let nothing: Act = |_| {};
        let light: Act = |e| {
            e.apply(Command::SetLight {
                color: [0.5; 3],
                direction: [0.0, -1.0, 0.0],
            })
            .unwrap();
        };
        let key: Act = |e| {
            let tracks = vec![mds_doc::GlobalTrack::Gravity];
            e.seek(9).unwrap();
            e.apply(Command::RegisterGlobalKeys(tracks)).unwrap();
        };
        let another: Act = |e| {
            let mut other = e.connect();
            let steps = |tx: &mut crate::transact::Tx| {
                tx.at(mds_doc::retarget::Target::Scene, 7)?;
                let tracks = vec![mds_doc::GlobalTrack::Light];
                let edit = mds_doc::retarget::Edit::new(Command::RegisterGlobalKeys(tracks));
                tx.apply(edit.map_err(|e| e.to_string())?)
            };
            e.transact(&mut other, steps).unwrap();
        };
        let looks: Act = |e| e.seek(20).unwrap();
        for (i, (then, comes_back)) in [
            (nothing, true),
            (looks, true),
            (light, false),
            (key, false),
            (another, false),
        ]
        .into_iter()
        .enumerate()
        {
            let session = &mut session();
            let first = all(session);
            let start = session.call(Verb::Read, &json!({}))["results"][0]["revision"].clone();
            for op in [
                self::key(30),
                json!({ "op": "project.new", "discard_unsaved": true }),
                self::key(40),
            ] {
                let answer = edit(session, json!({ "ops": [op] }));
                assert_eq!(answer["ok"], true, "{answer}");
            }
            then(editor(session));
            let left = all(session);
            let back = json!({ "ops": [{ "op": "history.restore", "revision": start }] });
            let answer = edit(session, back.clone());
            assert_eq!(answer["ok"], comes_back, "{i}: {answer}");
            if comes_back {
                assert_eq!(answer["results"][0]["restored"], 3);
                assert_eq!(all(session).0, first.0, "{i}");
                continue;
            }
            assert_eq!(answer["errors"][0]["code"], "CONFLICT");
            assert!(answer["errors"][0]["candidates"].is_array(), "{answer}");
            assert_eq!(all(session), left, "{i}");
            // To have read the change does not make it the agent's.
            let mut back = back;
            back["base"] = base(session);
            assert_eq!(edit(session, back)["errors"][0]["code"], "CONFLICT");
        }
    }

    /// What the person did before the project went is there when it comes back, without the edits
    /// of the agent from before.
    #[test]
    fn a_project_comes_back_with_the_work_of_the_person() {
        let session = &mut session();
        let start = session.call(Verb::Read, &json!({}))["results"][0]["revision"].clone();
        assert_eq!(edit(session, json!({ "ops": [key(30)] }))["ok"], true);
        let gravity = Command::RegisterGlobalKeys(vec![mds_doc::GlobalTrack::Gravity]);
        editor(session).seek(9).unwrap();
        editor(session).apply(gravity).unwrap();
        let read = base(session);
        let new = json!({ "op": "project.new", "discard_unsaved": true });
        assert_eq!(
            edit(session, json!({ "ops": [new], "base": read }))["ok"],
            true
        );
        let back = json!({ "op": "history.restore", "revision": start });
        let answer = edit(session, json!({ "ops": [back] }));
        assert_eq!(answer["results"][0]["restored"], 2, "{answer}");
        let p = &editor(session).doc.pmm;
        assert!(p.light.track(0).all(|k| k.frame == 0));
        assert_eq!(p.gravity.track(0).last().unwrap().frame, 9);
        assert_eq!(p.models.len(), 2);
    }
}
