//! The window's side of `--live`: agents that work on what a person has open.
//!
//! Each connection has a thread that reads its requests. They run on the thread of the window,
//! from [`Live::logic`], in the time that a pass has to spare. Those of one connection run one
//! after the other; only `job` with `cancel` overtakes the ones before it. An edit waits as long as
//! the person holds a button or a form is open, and is refused, never to run, when that takes too
//! long. Another thread does the refusing when the window itself stands still.

use super::edit::busy;
use super::grants::Allowed;
use super::handles::fail;
use super::ops::mocap;
use super::read::Gpu;
use super::session::{Begun, Caller, Session, Visitor, Wait};
use super::Fail;
use crate::editor::Editor;
use crate::ui::{self, help, Ctx};
use mds_agent::endpoint::Published;
use mds_agent::error::{At, Code, Errors};
use mds_agent::net::{self, Line, Listening, Token};
use mds_agent::rpc::{self, Request, Requests, Verb};
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// What a pass may spend on requests: half a frame at 60 fps, or most of what eframe leaves
/// between two calls while the window is hidden.
const SHOWN: Duration = Duration::from_millis(8);
const HIDDEN: Duration = Duration::from_millis(80);

/// How long a hidden window waits for the next request after an answer: eframe comes back only
/// after 100 ms.
const LINGER: Duration = Duration::from_millis(20);

/// How long an edit waits for the person.
const PATIENCE: Duration = Duration::from_secs(10);

/// How long a request waits for a window that stands still.
const STILL: Duration = Duration::from_secs(2);

/// How long the buttons do nothing after another one came to the place of the one that was pressed:
/// the second press of a double click was not for that.
const DOUBLE: Duration = Duration::from_millis(600);

/// How long the request to close may take that the window makes to itself, in passes of its own.
const LEAVES: Duration = Duration::from_secs(1);

/// How long the window stays for its last answers.
const LAST: Duration = Duration::from_millis(250);

/// The fields of the first line that a guest sends.
pub(super) mod hello {
    /// It makes one call and goes. The next one of its kind is the same agent to the editor.
    pub const ONCE: &str = "once";
    /// The folders that it wants to keep to, inside those of the window.
    pub const READ: &str = "read_roots";
    pub const WRITE: &str = "write_roots";
}

/// One that got in, on its way to the thread of the window.
struct Arrival {
    requests: Arc<Requests>,
    line: Line,
    once: bool,
    read: Access,
    write: Access,
}

/// What the other threads see of the window.
struct Door {
    egui: egui::Context,
    beat: Mutex<Beat>,
    guests: Mutex<Vec<Arc<Requests>>>,
    /// While the person lets agents in: where they find the window, and its port.
    open: Mutex<Option<(Published, Listening)>>,
}

struct Beat {
    /// When the window last looked for requests.
    at: Instant,
    /// It is at one of them, which takes as long as it takes.
    serving: bool,
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Guest {
    requests: Arc<Requests>,
    line: Line,
    caller: Caller,
    /// The call that waits, and one that stops the job behind it.
    waiting: Vec<(Request, Wait)>,
}

pub struct Live {
    session: Session,
    allowed: Allowed,
    door: Arc<Door>,
    arrivals: Receiver<Arrival>,
    /// The other end of `arrivals`, for each port that is opened.
    entrance: Sender<Arrival>,
    guests: Vec<Guest>,
    /// The [`Conn::id`] of all those who make one call each. To the editor they are one agent that
    /// calls the program again and again.
    once: u32,
    /// Where agents look for windows.
    folder: PathBuf,
    /// Set by each pass that draws.
    drew: bool,
    hidden: bool,
    /// The button went down before the window was hidden, and its release went elsewhere.
    stale: bool,
    /// What an agent did last.
    told: String,
    /// The window was told to close, and may at this [`Editor::clock`] without a question.
    leaves: Option<(u64, Instant)>,
    /// When the one button that ends or lets in took the place of the other.
    switched: Option<Instant>,
}

/// Why no edit runs now.
struct Hold {
    why: Fail,
    /// It is refused at once.
    now: bool,
}

impl Live {
    /// Lets agents into the window of `editor` and `egui`, whose device is `gpu`, as far as
    /// `allowed`. `folder`: where they look for windows.
    pub fn listen(
        allowed: Allowed,
        editor: &mut Editor,
        egui: &egui::Context,
        gpu: Gpu,
        folder: PathBuf,
    ) -> std::io::Result<Live> {
        crate::mme::compile_apart();
        let door = Arc::new(Door {
            egui: egui.clone(),
            beat: Mutex::new(Beat {
                at: Instant::now(),
                serving: false,
            }),
            guests: Mutex::default(),
            open: Mutex::default(),
        });
        let (entrance, arrivals) = channel();
        let watch = Arc::downgrade(&door);
        std::thread::Builder::new()
            .name("agent-watch".into())
            .spawn(move || {
                while let Some(door) = watch.upgrade() {
                    door.refuse_late();
                    drop(door);
                    std::thread::sleep(Duration::from_millis(100));
                }
            })?;
        let live = Live {
            session: Session::of_window(editor, egui, gpu, allowed.grants.overwrite),
            allowed,
            door,
            arrivals,
            entrance,
            guests: Vec::new(),
            once: editor.connect().id(),
            folder,
            drew: true,
            hidden: false,
            stale: false,
            told: String::new(),
            leaves: None,
            switched: None,
        };
        live.open()?;
        Ok(live)
    }

    /// Lets agents in from now on, by a port and a token that no one knows yet.
    fn open(&self) -> std::io::Result<()> {
        let token = Token::new()?;
        let grants = &self.allowed.grants;
        let roots = (grants.read.clone(), grants.write.clone());
        let (send, door) = (self.entrance.clone(), Arc::downgrade(&self.door));
        let listening = net::serve(token, move |guest| {
            if let Some(door) = door.upgrade() {
                // Nobody is there to tell of a connection that broke.
                let _ = admit(guest, &roots, &door, &send);
            }
        })?;
        let published = Published::new(&self.folder, listening.port, &token)?;
        *lock(&self.door.open) = Some((published, listening));
        Ok(())
    }

    /// Before every pass of the window, and alone while it is hidden.
    pub fn logic(&mut self, ctx: &mut Ctx) {
        let Some(egui) = ctx.egui.clone() else { return };
        let began = Instant::now();
        // Not every system says that a window is hidden, but then nothing is drawn.
        let shown = std::mem::take(&mut self.drew);
        self.hidden = !shown || egui.input(|i| i.viewport().visible()) == Some(false);
        self.door.beat(true);
        self.arrive(ctx.editor);
        let budget = if self.hidden { HIDDEN } else { SHOWN };
        // At every pass: only this thread can ask a sensor.
        let mut records = mocap::attend(&egui, ctx.editor) && self.hidden;
        records |= self.hidden && drive(ctx, ctx.now_ms);
        let mut served: Option<Instant> = None;
        loop {
            let hold = self.hold(ctx.editor, &egui);
            // An operation outside of an edit goes by it, too.
            ctx.editor.held = hold.is_some();
            ctx.editor.in_hand = ui::in_hand(&egui);
            let more = self.serve(ctx.editor, hold.as_ref());
            if more {
                served = Some(Instant::now());
            }
            let lingers = self.hidden && served.is_some_and(|at| at.elapsed() < LINGER);
            if began.elapsed() >= budget || !(more || records || lingers) {
                break;
            }
            if records {
                records = mocap::attend(&egui, ctx.editor);
                records |= drive(ctx, ctx.now_ms + began.elapsed().as_millis() as u64);
            } else if !more {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        for guest in std::mem::take(&mut self.guests) {
            let asks = !guest.waiting.is_empty() || !guest.requests.are_over();
            if asks || !guest.line.is_sent() {
                self.guests.push(guest);
                continue;
            }
            lock(&self.door.guests).retain(|r| !Arc::ptr_eq(r, &guest.requests));
        }
        let runs = self.session.jobs().running().is_some();
        let waits = self.guests.iter().any(|g| !g.waiting.is_empty());
        if self.hidden && (runs || waits || ctx.editor.playing()) {
            egui.request_repaint_after(Duration::from_millis(16));
        }
        let requested = egui.input(|i| i.viewport().close_requested());
        self.leaves
            .take_if(|(_, told)| !requested && told.elapsed() > LEAVES);
        if let Some(clock) = self.session.take_closing() {
            self.leaves = Some((clock, Instant::now()));
            egui.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.door.beat(false);
    }

    /// A pass that draws has begun.
    pub fn draws(&mut self) {
        self.drew = true;
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Whether the window, which is asked to close, does without a question: an agent asked for it
    /// that may drop what is in `editor`. If not, that agent has to ask again.
    pub fn may_close(&mut self, editor: &mut Editor) -> bool {
        let requested = (self.door.egui).input(|i| i.viewport().close_requested());
        let leaves = self.leaves.take_if(|_| requested);
        leaves.is_some_and(|(clock, _)| clock == editor.clock())
    }

    /// The last answers leave before the process ends, and nobody finds the window any more.
    pub fn close(&mut self, editor: &mut Editor) {
        lock(&self.door.open).take();
        let end = Instant::now() + LAST;
        while self.guests.iter().any(|g| !g.line.is_sent()) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
        }
        mocap::end(&self.door.egui, editor);
    }

    /// Those that got in since the last call.
    fn arrive(&mut self, editor: &mut Editor) {
        for arrival in self.arrivals.try_iter() {
            if lock(&self.door.open).is_none() {
                arrival.line.cut();
                lock(&self.door.guests).retain(|r| !Arc::ptr_eq(r, &arrival.requests));
                continue;
            }
            let conn = match arrival.once {
                true => editor.rejoin(self.once),
                false => editor.connect(),
            };
            let visitor = Visitor {
                discard: self.allowed.discard,
                device: self.allowed.device,
                knows: None,
            };
            let (read, write) = (arrival.read, arrival.write);
            if let Ok(caller) = self.session.guest(read, write, conn, visitor) {
                self.guests.push(Guest {
                    requests: arrival.requests,
                    line: arrival.line,
                    caller,
                    waiting: Vec::new(),
                });
            }
        }
    }

    fn hold(&mut self, editor: &mut Editor, egui: &egui::Context) -> Option<Hold> {
        let down = ui::button_down(egui);
        // While the window is hidden, its input is that of the last pass.
        let pressed = !self.hidden
            && egui.input(|i| {
                let presses = |e: &egui::Event| {
                    matches!(
                        e,
                        egui::Event::PointerButton { pressed: true, .. }
                            | egui::Event::Key { pressed: true, .. }
                    )
                };
                i.events.iter().any(presses)
            });
        self.stale = down && !pressed && (self.stale || self.hidden);
        // What the person does in this pass comes first.
        editor.held = pressed || down && !self.stale;
        if editor.recording.is_some() || editor.held {
            let now = editor.recording.is_some();
            return busy(editor).map(|why| Hold { why, now });
        }
        if ui::mocap::state(egui).stage != 0 {
            let message = "人がモーションキャプチャを録画しています。終わるまで編集できません";
            return Some(Hold {
                why: fail(Code::Recording, "", message),
                now: true,
            });
        }
        let form = ui::blocking(egui)?;
        let message = format!("「{form}」が開いています。閉じるまで編集できません");
        Some(Hold {
            why: fail(Code::UiBusy, "", &message),
            now: false,
        })
    }

    /// Runs what can run, at most one request of each guest. Whether there was any.
    fn serve(&mut self, editor: &mut Editor, hold: Option<&Hold>) -> bool {
        let mut worked = false;
        self.session.land_in(editor);
        for guest in &mut self.guests {
            for (request, wait) in std::mem::take(&mut guest.waiting) {
                let polled = (self.session).lend(editor, &mut guest.caller, |session| {
                    session.poll(wait, &request.cancelled)
                });
                match polled {
                    Ok(answer) => {
                        request.answer(answer);
                        worked = true;
                    }
                    Err(wait) => guest.waiting.push((request, wait)),
                }
            }
            let free = guest.waiting.is_empty();
            let request = guest.requests.pick(|queue| {
                let stops = queue.iter().enumerate().position(|(i, request)| {
                    let params = &request.params;
                    let begins = |r: &Request| matches!(r.verb, Verb::Edit | Verb::Export);
                    request.verb == Verb::Job
                        && params["cancel"] == true
                        // Without its name, it is the one that those before it begin.
                        && (params["job"].is_string() || !queue.iter().take(i).any(begins))
                });
                let first = queue.front().filter(|_| free);
                let first = first.filter(|first| {
                    let late = first.came.elapsed() >= PATIENCE;
                    holds(hold, first.verb).is_none_or(|hold| hold.now || late)
                });
                stops.or(first.map(|_| 0))
            });
            let Some(request) = request else { continue };
            worked = true;
            if let Some(hold) = holds(hold, request.verb) {
                request.answer(told(hold.why.clone()));
                continue;
            }
            let changes = matches!(request.verb, Verb::Edit | Verb::Export);
            if changes {
                // In the power saving mode the physics goes on only after a message.
                editor.message();
            }
            let begun = self.session.lend(editor, &mut guest.caller, |session| {
                session.begin(request.verb, &request.params, &request.cancelled)
            });
            if changes {
                editor.message();
                if let Some(done) = done(&begun, &request.params) {
                    self.told = done;
                }
            }
            match begun {
                Begun::Done(Some(answer)) => request.answer(answer),
                Begun::Done(None) => request.give_up(),
                Begun::Waits(wait) => guest.waiting.push((request, wait)),
            }
        }
        worked
    }

    /// The line at the bottom of the window.
    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &mut Ctx) {
        let egui = ui.ctx().clone();
        let tr = |ja: &'static str, en: &'static str| help::pick(&egui, ja, en);
        // The buttons come first: what agents do makes the rest longer and shorter, and no button may
        // move away from under a click.
        ui.horizontal(|ui| {
            if self.switched.is_some_and(|at| at.elapsed() < DOUBLE) {
                ui.disable();
            }
            if lock(&self.door.open).is_none() {
                if ui
                    .button(tr("接続を受け付ける", "accept connections"))
                    .clicked()
                {
                    match self.open() {
                        Ok(()) => self.switched = Some(Instant::now()),
                        Err(e) => *ctx.status = e.to_string(),
                    }
                }
                ui.label(tr("AI の接続を断っています", "AI connections are refused"));
                return;
            }
            if ui.button(tr("切断", "disconnect")).clicked() {
                self.disconnect(ctx);
                return;
            }
            let mut back = tr("AI の変更を戻す", "undo the AI's change").to_owned();
            let last = ctx.editor.last_of_an_agent();
            // It may be older than what is told below.
            if let Some((.., ops)) = last {
                back += &format!(": {}", named(ops.to_vec()));
            }
            let last = last.is_some();
            if ui.add_enabled(last, egui::Button::new(back)).clicked() {
                self.take_back(ctx);
            }
            match self.guests.len() {
                0 => ui.label(tr("AI の接続を待っています", "waiting for an AI")),
                n => ui.label(format!("{} ({n})", tr("AI 接続中", "AI connected"))),
            };
            if !self.told.is_empty() {
                ui.label(format!("{}: {}", tr("直前の操作", "last"), self.told));
            }
        });
    }

    /// Takes the last edit of an agent back that is still there, as that agent would do it.
    pub fn take_back(&mut self, ctx: &mut Ctx) {
        let Some((id, revision, ops)) = ctx.editor.last_of_an_agent() else {
            return;
        };
        let done = format!("AI の変更を 1 回分戻しました: {}", named(ops.to_vec()));
        let visitor = Visitor {
            discard: false,
            device: false,
            knows: Some(ctx.editor.project_since()),
        };
        // The person may read everything.
        let mut conn = ctx.editor.rejoin(id);
        conn.for_person = true;
        let all = Access::default;
        let Ok(mut caller) = self.session.guest(all(), all(), conn, visitor) else {
            return;
        };
        let step = json!({ "op": "history.restore", "revision": revision - 1 });
        let answer = self.session.lend(ctx.editor, &mut caller, |session| {
            session.call(Verb::Edit, &json!({ "ops": [step] }))
        });
        ctx.editor.message();
        let message = answer["errors"][0]["message"].as_str();
        *ctx.status = message.unwrap_or(&done).into();
    }

    /// Ends every connection and the job that one of them began. No other comes in.
    pub fn disconnect(&mut self, ctx: &mut Ctx) {
        lock(&self.door.open).take();
        for guest in self.guests.drain(..) {
            guest.line.cut();
        }
        lock(&self.door.guests).clear();
        self.told.clear();
        self.switched = Some(Instant::now());
        self.session.give_up();
        mocap::end(&self.door.egui, ctx.editor);
    }
}

/// What the passes of a shown window do, as far as somebody waits for it: the playback goes on, and
/// so does a recording of the person. Whether that has more to do at once.
fn drive(ctx: &mut Ctx, now_ms: u64) -> bool {
    let records = ctx.editor.recording.is_some();
    if records || ctx.editor.playing() {
        if let Err(e) = ctx.editor.pump(now_ms) {
            *ctx.status = e;
        }
    } else {
        // A playback that an agent begins counts its time from here.
        ctx.editor.last_pump_ms = Some(now_ms);
    }
    records && ctx.editor.recording.is_some()
}

impl Drop for Live {
    fn drop(&mut self) {
        for guest in &self.guests {
            guest.line.cut();
        }
    }
}

impl Door {
    fn beat(&self, serving: bool) {
        *lock(&self.beat) = Beat {
            at: Instant::now(),
            serving,
        };
    }

    /// Answers for a window that stands still: in a window of the system, or while it is moved.
    fn refuse_late(&self) {
        let beat = lock(&self.beat);
        if beat.serving || beat.at.elapsed() < STILL {
            return;
        }
        // The window does not begin before this is done.
        for requests in lock(&self.guests).iter() {
            let late = |r: &Request| r.came.elapsed() >= STILL;
            while let Some(request) = requests.pick(|queue| queue.iter().position(late)) {
                let message = match ui::native_window() {
                    Some(name) => format!("「{name}」が開いています。閉じるまで待ちます"),
                    None => "画面が応答しません。人が窓を動かしているか、重い処理の途中です".into(),
                };
                request.answer(told(fail(Code::UiBusy, "", &message)));
            }
        }
    }
}

/// Reads what the guest says of itself, and lets the window have it.
fn admit(
    mut guest: net::Guest,
    (read, write): &(Access, Access),
    door: &Arc<Door>,
    send: &Sender<Arrival>,
) -> std::io::Result<()> {
    let Some(said) = guest.read()? else {
        return Ok(());
    };
    let said: Value = serde_json::from_str(&said)?;
    // A guest can have less than the window allows, but not more.
    let narrowed = |given: &Value, allowed: &Access| match given.as_array() {
        None => Ok(allowed.apart()),
        Some(roots) => allowed.narrowed(roots.iter().filter_map(Value::as_str)),
    };
    let (read, write) = (
        narrowed(&said[hello::READ], read)?,
        narrowed(&said[hello::WRITE], write)?,
    );
    let (incoming, outgoing, line) = guest.split()?;
    let egui = door.egui.clone();
    let wake = move || egui.request_repaint();
    let requests = Arc::new(rpc::listen_with(incoming, outgoing, None, wake));
    // Before the window knows of it: it may stand still.
    lock(&door.guests).push(requests.clone());
    let _ = send.send(Arrival {
        requests,
        line,
        once: said[hello::ONCE] == true,
        read,
        write,
    });
    door.egui.request_repaint();
    Ok(())
}

fn told(e: Fail) -> Value {
    let mut errors = Errors::default();
    errors.add(&At::Root, || *e);
    errors.to_json()
}

fn holds(hold: Option<&Hold>, verb: Verb) -> Option<&Hold> {
    hold.filter(|_| matches!(verb, Verb::Edit | Verb::Export))
}

/// The operations of a call that did something, for the person.
fn done(begun: &Begun, params: &Value) -> Option<String> {
    let answer = begun.answer()?;
    if answer["ok"] != true || answer["applied"] != true {
        return None;
    }
    let ops = params["ops"].as_array()?;
    Some(named(
        ops.iter().filter_map(|op| op["op"].as_str()).collect(),
    ))
}

/// The operations `names` in a line that has not much room.
fn named(mut names: Vec<&str>) -> String {
    names.dedup();
    let more = names.len().saturating_sub(3);
    let mut text = names[..names.len() - more].join(", ");
    if more > 0 {
        text += &format!(" +{more}");
    }
    text
}
