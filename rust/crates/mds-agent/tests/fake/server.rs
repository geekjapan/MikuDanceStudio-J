//! A session without an editor, for the tests and for a look at the tools with a real client:
//! `mds-agent-fake mcp` is the MCP server, `mds-agent-fake api` the session on stdio.
//!
//! The scene is the path of a project and a number of edits. Operations called `test.…` do what
//! a broken session might do. They are in no list of tools.

use mds_agent::args::{read, Arg};
use mds_agent::child::{answers, this_program};
use mds_agent::error::{At, Code, Errors, OpError};
use mds_agent::mcp::{serve, Catalog};
use mds_agent::rpc::{listen, Cancelled, Requests, Verb, GRACE};
use mds_agent::spec::{self, Step};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

/// Every operation of the document, so that the size of the tool list is the real one.
fn ops() -> Vec<(Verb, &'static str)> {
    let list = include_str!("../../../../../docs/AGENT_API.md");
    let sections = list.split("\n### `").skip(1);
    sections
        .map(|section| {
            let (name, rest) = section.split_once('`').unwrap();
            let about = rest.trim_start().lines().next().unwrap();
            let kinds = [
                ("読取り、", Verb::Read),
                ("編集、", Verb::Edit),
                ("書出し、", Verb::Export),
            ];
            let kind = kinds
                .iter()
                .find(|(kind, _)| about.contains(&format!("。{kind}")));
            (kind.unwrap_or_else(|| panic!("{name}: {about}")).1, name)
        })
        .collect()
}
const EXAMPLES: [(Verb, &str, &str); 5] = [
    (
        Verb::Read,
        "カメラのキー",
        r#"{"reads":[{"op":"keys.get","tracks":["camera"]}]}"#,
    ),
    (
        Verb::Edit,
        "モデルと動きを読み込み、カメラを置いて、見る",
        r#"{"ops":[{"op":"model.load","path":"/mmd/miku.pmx","as":"miku"},{"op":"motion.load","path":"/mmd/dance.vmd","model":"miku"},{"op":"keys.set","track":"camera","keys":[{"frame":0,"position":[0,10,0],"rotation_deg":[0,0,0],"distance":45,"fov_deg":30}]}],"preview":{"frames":[0,60]}}"#,
    ),
    (
        Verb::Edit,
        "口の形を付ける。同名のモーフは morph.list の track で指す",
        r#"{"ops":[{"op":"keys.set","model":"miku","track":"morph:あ","keys":[{"frame":10,"value":0},{"frame":13,"value":0.8}]}]}"#,
    ),
    (
        Verb::Export,
        "保存",
        r#"{"ops":[{"op":"project.save","path":"/mmd/out/dance.pmm"}]}"#,
    ),
    (
        Verb::Help,
        "引数を調べる",
        r#"{"ops":["keys.set","effect.assign"]}"#,
    ),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let project = args.iter().skip_while(|a| *a != "--project").nth(1);
    match args.first().map(String::as_str) {
        Some("mcp") => {
            let session = |again: bool| {
                let mut command = Command::new(this_program().unwrap());
                command.args(["api", "--exit-with-parent"]);
                command.args(args.iter().filter(|a| *a == "--stuck"));
                if let Some(project) = project.filter(|_| !again) {
                    command.args(["--project", project]);
                }
                command
            };
            let (ops, examples) = (&ops(), &EXAMPLES);
            let patience = args.iter().skip_while(|a| *a != "--patience-ms").nth(1);
            let patience = patience.map_or(600_000, |ms| ms.parse().unwrap());
            let patience = Duration::from_millis(patience);
            serve(Catalog { ops, examples }, patience, false, session);
        }
        Some("api") => {
            if args.iter().any(|a| a == "--stuck") {
                // Forever, and before it can notice that its input ends.
                std::thread::park();
            }
            let stdin = std::io::stdin();
            let requests = if args.iter().any(|a| a == "--exit-with-parent") {
                let answers = answers().unwrap();
                listen(stdin, answers, Some(GRACE))
            } else {
                listen(stdin, std::io::stdout(), None)
            };
            run(requests, project.cloned());
        }
        Some("shout") => noise(),
        // Until the server lets go of the other end.
        Some("inherit") => {
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        }
        _ => panic!("usage: mds-agent-fake {{mcp|api}} [--project <pmm>]"),
    }
}

struct Scene {
    path: Option<String>,
    edits: usize,
}
fn run(requests: Requests, path: Option<String>) {
    assert_ne!(path.as_deref(), Some("/a/broken.pmm"));
    let mut scene = Scene { path, edits: 0 };
    for request in requests {
        let answer = scene.call(request.verb, &request.params, &request.cancelled);
        match answer.unwrap_or_else(|errors| Some(errors.to_json())) {
            Some(answer) => request.answer(answer),
            None => request.give_up(),
        }
    }
}

fn args<T: Arg>(verb: Verb, params: &Value) -> Result<T::Out, Errors> {
    let mut errors = Errors::default();
    read::<T>(verb.name(), params, &At::Root, &mut errors).ok_or(errors)
}

impl Scene {
    /// `None`: cancelled between two operations of an export.
    fn call(
        &mut self,
        verb: Verb,
        params: &Value,
        cancelled: &Cancelled,
    ) -> Result<Option<Value>, Errors> {
        let steps = match verb {
            Verb::Read => args::<spec::Read>(verb, params)?.reads.unwrap_or_default(),
            Verb::Edit => args::<spec::Edit>(verb, params)?.ops,
            Verb::Export => args::<spec::Export>(verb, params)?.ops,
            Verb::Render => {
                args::<spec::Render>(verb, params)?;
                return Ok(Some(json!({ "ok": true, "images": [
                    { "mime_type": "image/png", "data": PIXEL }] })));
            }
            Verb::Job => {
                args::<spec::Job>(verb, params)?;
                return Ok(Some(json!({ "ok": true, "job": null })));
            }
            Verb::Help => {
                args::<spec::Help>(verb, params)?;
                return Ok(Some(json!({ "ok": true, "ops": [] })));
            }
        };
        let mut errors = Errors::default();
        let dry = params["dry_run"] == true;
        let mut results = Vec::new();
        for (i, step) in steps.iter().enumerate() {
            if verb == Verb::Export && cancelled.get() {
                return Ok(None);
            }
            match self.step(step, dry) {
                Ok(result) => results.push(result),
                Err(e) => errors.add(&At::Index(&At::Key(&At::Root, "ops"), i), || *e),
            }
        }
        if errors.total() > 0 {
            return Err(errors);
        }
        Ok(Some(
            json!({ "ok": true, "pid": std::process::id(), "path": self.path,
            "edits": self.edits, "results": results }),
        ))
    }

    fn step(&mut self, step: &Step, dry: bool) -> Result<Value, Box<OpError>> {
        let number = |key: &str| step.args[key].as_u64().unwrap_or(0);
        match step.op.as_str() {
            "project.get" | "project.save" => {}
            "project.open" => {
                let path = step.args["path"].as_str().unwrap_or_default();
                if !path.ends_with(".pmm") {
                    return Err(OpError::new(Code::File, "開けません").into());
                }
                if !dry {
                    self.path = Some(path.into());
                    self.edits = 0;
                }
            }
            "project.new" => (self.path, self.edits) = (None, 0),
            "keys.set" => self.edits += 1,
            "test.big" => return Ok("あ".repeat(number("bytes") as usize / 3).into()),
            "test.sleep" => {
                let ms = number("ms");
                eprintln!("asleep {ms} ms");
                std::thread::sleep(Duration::from_millis(ms));
            }
            "test.heir" => {
                // It has a copy of our stdin.
                let mut heir = Command::new(this_program().unwrap());
                let mut heir = heir.arg("inherit").spawn().unwrap();
                std::thread::spawn(move || heir.wait());
            }
            "test.noise" => {
                noise();
                // Another process with the same stdout.
                let mut other = Command::new(this_program().unwrap());
                let status = other.arg("shout").stdin(Stdio::null()).status();
                assert!(status.unwrap().success());
            }
            "test.panic" => panic!("asked to"),
            "test.abort" => std::process::abort(),
            _ => {
                let error = OpError::new(Code::BadArgs, "知らない操作です");
                return Err(error.got(&step.op.as_str().into()).into());
            }
        }
        Ok(json!({}))
    }
}

/// Everything that could be taken for an answer or cut one in two.
fn noise() {
    println!("a line");
    println!(
        "{}",
        json!({ "jsonrpc": "2.0", "id": 1, "result": { "ok": true, "fake": true } })
    );
    print!("no end of line");
    println!("{}", "x".repeat(18_000));
    eprint!("{}", "y".repeat(18_000));
    std::io::stdout()
        .write_all(b"\xff\x00{\"jsonrpc\":")
        .unwrap();
    std::io::stdout().flush().unwrap();
}

/// One pixel.
const PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==";
