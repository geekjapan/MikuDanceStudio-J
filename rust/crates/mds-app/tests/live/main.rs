//! What an agent and a person can do to the same open window: the table of 3.4 in
//! `docs/AGENT_CONTROL_PLAN.md`. The connection is a real one; the window is an egui context that
//! gets the passes that eframe would make.

mod effect;
mod program;
mod states;
mod together;
mod window;

use mds_agent::endpoint;
use mds_agent::net::Client;
use mds_app::agent::{Allowed, Gpu, Grants, Live};
use mds_app::editor::Editor;
use mds_app::ui::{self, file::Closing, Ctx, Place, AREAS};
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// How long anything may take that is to come.
const SOON: Duration = Duration::from_secs(30);
/// How long to look that something does not come.
const WHILE: Duration = Duration::from_millis(300);

/// A folder with copies of fixtures, removed at the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("mds-live-{}-{number}-{name}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        for file in [
            "swing600.pmm",
            "chain8.pmx",
            "chain8_ik.pmx",
            "chain8.pmd",
            "morph4.pmx",
            "camera3.pmm",
        ] {
            std::fs::copy(fixtures.join(file), dir.join(file)).unwrap();
        }
        Scratch(dir.canonicalize().unwrap())
    }
}

impl Scratch {
    /// Where a program with this folder as its home looks for windows.
    fn doors(&self) -> PathBuf {
        let home = match cfg!(any(windows, target_os = "macos")) {
            false => self.0.join(".local/state"),
            true if cfg!(windows) => self.0.clone(),
            true => self.0.join("Library/Application Support"),
        };
        home.join("MikuDanceStudio-J/sessions")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Rig {
    editor: Editor,
    egui: egui::Context,
    live: Live,
    status: String,
    clock: Instant,
    hidden: bool,
    closing: Closing,
    /// A close button was used, or the window told itself to close.
    closes: bool,
    /// How often the person was asked whether to close. They always cancel.
    asked: usize,
    closed: bool,
    /// What the last pass showed, and where.
    texts: Vec<(String, egui::Pos2)>,
    scratch: Scratch,
}

/// What the person allows the agents to do in these tests, inside of the folder of the scene.
struct Allows {
    overwrite: bool,
    discard: bool,
    device: bool,
}

const NOTHING_MORE: Allows = Allows {
    overwrite: false,
    discard: false,
    device: false,
};

impl Rig {
    fn new(name: &str) -> Rig {
        Rig::allowing(name, NOTHING_MORE)
    }

    fn allowing(name: &str, allows: Allows) -> Rig {
        Rig::at(Scratch::new(name), allows)
    }

    fn at(scratch: Scratch, allows: Allows) -> Rig {
        let mut editor = Editor::open(&scratch.0.join("swing600.pmm")).unwrap();
        let egui = egui::Context::default();
        let live = Rig::listen(&mut editor, &egui, &scratch, allows, 1 << 28);
        Rig {
            editor,
            egui,
            live,
            status: String::new(),
            clock: Instant::now(),
            hidden: false,
            closing: Closing::default(),
            closes: false,
            asked: 0,
            closed: false,
            texts: Vec::new(),
            scratch,
        }
    }

    /// With a device whose buffers hold no more than `buffer` bytes.
    fn listen(
        editor: &mut Editor,
        egui: &egui::Context,
        scratch: &Scratch,
        allows: Allows,
        buffer: u64,
    ) -> Live {
        let inside = || Access::within([&scratch.0]).unwrap();
        let allowed = Allowed {
            grants: Grants {
                read: inside(),
                write: inside(),
                overwrite: allows.overwrite,
            },
            discard: allows.discard,
            device: allows.device,
        };
        let gpu = Gpu {
            name: "none".into(),
            max_texture_size: 8192,
            max_buffer_size: buffer,
            antialias: false,
        };
        Live::listen(allowed, editor, egui, gpu, scratch.doors()).unwrap()
    }

    fn with<R>(&mut self, f: impl FnOnce(&mut Live, &mut Ctx) -> R) -> R {
        let mut ctx = Ctx {
            editor: &mut self.editor,
            now_ms: self.clock.elapsed().as_millis() as u64,
            egui: Some(self.egui.clone()),
            viewport: None,
            status: &mut self.status,
        };
        f(&mut self.live, &mut ctx)
    }

    /// The person uses a row of the inventory.
    fn person(&mut self, id: &str) {
        self.with(|_, ctx| mds_app::actions::run(ctx, id))
            .unwrap_or_else(|e| panic!("{id}: {e}"));
    }

    /// One pass of `App`, in which the person does `events`.
    fn pass(&mut self, events: &[egui::Event]) {
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            events: events.to_vec(),
            time: Some(self.clock.elapsed().as_secs_f64()),
            ..Default::default()
        };
        let window = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        window.occluded = Some(self.hidden);
        if std::mem::take(&mut self.closes) {
            window.events.push(egui::ViewportEvent::Close);
        }
        let asked = window.events.contains(&egui::ViewportEvent::Close);
        let egui = self.egui.clone();
        if self.hidden {
            // eframe makes no pass, so what egui knows of the input is that of the last one.
            self.with(Live::logic);
            return;
        }
        let mut shown = egui.run_ui(input, |ui| {
            self.with(Live::logic);
            if !self.with(|live, ctx| live.may_close(ctx.editor)) {
                self.close();
            }
            self.live.draws();
            self.editor.held = ui::button_down(ui.ctx());
            self.with(|live, ctx| {
                for area in &AREAS {
                    (area.pass)(ui, ctx);
                }
                ui::keys(ui, ctx);
                ctx.editor.pump(ctx.now_ms).unwrap();
                ui::timeline::sidebar(ui, ctx);
                live.show(ui, ctx);
                for area in AREAS.iter().filter(|a| a.place == Place::Dialog) {
                    (area.show)(ui, ctx);
                }
            });
        });
        // Nobody draws it.
        shown.textures_delta.clear();
        self.texts.clear();
        for shape in shown.shapes {
            if let egui::Shape::Text(text) = shape.shape {
                let middle = text.pos + text.galley.size() / 2.0;
                self.texts.push((text.galley.text().into(), middle));
            }
        }
        let root = &shown.viewport_output[&egui::ViewportId::ROOT];
        let told = |command| root.commands.contains(&command);
        self.closes = told(egui::ViewportCommand::Close);
        self.closed |= asked && !told(egui::ViewportCommand::CancelClose);
    }

    /// What `App` does of a request to close.
    fn close(&mut self) {
        let mut asked = 0;
        let mut closing = std::mem::take(&mut self.closing);
        self.with(|_, ctx| {
            closing.logic(ctx, |_| {
                asked += 1;
                false
            })
        });
        self.closing = closing;
        self.asked += asked;
    }

    /// Where the window shows a text that begins with `text`.
    fn find(&mut self, text: &str) -> Option<egui::Pos2> {
        self.pass(&[]);
        let mut texts = self.texts.iter();
        let found = texts.find(|(shown, _)| shown.starts_with(text));
        found.map(|(_, at)| *at)
    }

    /// The person presses the mouse at `at` and lets go, `times` times in a row.
    fn click(&mut self, at: egui::Pos2, times: usize) {
        for _ in 0..times {
            let press = |pressed| match button(pressed) {
                egui::Event::PointerButton {
                    button, modifiers, ..
                } => egui::Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers,
                },
                other => other,
            };
            self.pass(&[egui::Event::PointerMoved(at), press(true)]);
            self.pass(&[press(false)]);
        }
    }

    /// Passes until `agent` has the next answer.
    fn answer(&mut self, agent: &Agent) -> Value {
        let end = Instant::now() + SOON;
        loop {
            self.pass(&[]);
            match agent.answers.recv_timeout(Duration::from_millis(2)) {
                Ok(answer) => return answer,
                Err(_) => assert!(Instant::now() < end, "no answer"),
            }
        }
    }

    fn call(&mut self, agent: &mut Agent, verb: &str, params: Value) -> Value {
        agent.send(verb, params);
        self.answer(agent)
    }

    /// The summary, after which the agent knows the scene as it is.
    fn read(&mut self, agent: &mut Agent) -> Value {
        let answer = self.call(agent, "read", json!({}));
        assert_eq!(answer["ok"], true, "{answer}");
        answer["results"][0].clone()
    }

    fn edit(&mut self, agent: &mut Agent, op: Value) -> Value {
        self.call(agent, "edit", json!({ "ops": [op] }))
    }

    /// That `agent` gets nothing for a while.
    fn waits(&mut self, agent: &Agent) {
        let end = Instant::now() + WHILE;
        while Instant::now() < end {
            self.pass(&[]);
            let early = agent.answers.recv_timeout(Duration::from_millis(2));
            assert!(early.is_err(), "{early:?}");
        }
    }

    fn agent(&mut self) -> Agent {
        self.guest(json!({}))
    }

    /// One who begins with `said`.
    fn guest(&mut self, said: Value) -> Agent {
        Agent::connect(&self.scratch.doors(), &said)
    }

    fn light(&self) -> [f32; 3] {
        [0, 1, 2].map(|i| self.editor.doc.pmm.light_state[i])
    }
}

struct Agent {
    client: Client,
    answers: Receiver<Value>,
    next: u32,
}

impl Agent {
    fn connect(doors: &Path, said: &Value) -> Agent {
        let door = endpoint::running(doors).unwrap().pop().expect("no window");
        let client = Client::connect(door.port, &door.token).unwrap();
        writeln!(client.stream(), "{said}").unwrap();
        let (send, answers) = channel();
        let from = BufReader::new(client.stream().try_clone().unwrap());
        std::thread::spawn(move || {
            for line in from.lines().map_while(Result::ok) {
                let mut answer: Value = serde_json::from_str(&line).unwrap();
                let told = match answer["error"].is_null() {
                    true => answer["result"].take(),
                    false => answer,
                };
                let _ = send.send(told);
            }
        });
        Agent {
            client,
            answers,
            next: 1,
        }
    }

    fn send(&mut self, verb: &str, params: Value) {
        let id = self.next;
        self.next += 1;
        self.say(json!({ "jsonrpc": "2.0", "id": id, "method": verb, "params": params }));
    }

    fn say(&self, message: Value) {
        writeln!(self.client.stream(), "{message}").unwrap();
    }
}

impl Drop for Agent {
    /// The thread that reads holds the connection, too.
    fn drop(&mut self) {
        let _ = self.client.stream().shutdown(std::net::Shutdown::Both);
    }
}

fn button(pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: egui::pos2(900.0, 700.0),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// A key goes down and up.
fn key(key: egui::Key, modifiers: egui::Modifiers) -> [egui::Event; 2] {
    [true, false].map(|pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    })
}

/// An edit that shows in [`Rig::light`].
fn red(value: f64) -> Value {
    json!({ "op": "light.set", "color": [value, 0.0, 0.0] })
}

fn code(answer: &Value) -> &str {
    match answer["ok"] == true {
        true => "ok",
        false => (answer["errors"][0]["code"].as_str()).unwrap_or_else(|| panic!("{answer}")),
    }
}

fn message(answer: &Value) -> &str {
    answer["errors"][0]["message"].as_str().unwrap_or_default()
}
