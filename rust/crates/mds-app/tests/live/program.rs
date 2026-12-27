//! The program from outside: `--agent … --live`, `sessions`, and what `api` and `mcp` pass on.

use super::*;
use std::process::{Child, ChildStdin, Command, Stdio};

/// `mds-app --agent` with these arguments, for one who lives in the folder of the scene.
fn program(rig: &Rig, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mds-app"));
    command
        .arg("--agent")
        .args(args)
        .env("HOME", &rig.scratch.0)
        .env("LOCALAPPDATA", &rig.scratch.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// What it says when it is done, and its exit status.
fn run(rig: &mut Rig, args: &[&str]) -> (Value, i32) {
    let child = program(rig, args).spawn().unwrap();
    let (send, done) = channel();
    std::thread::spawn(move || send.send(child.wait_with_output().unwrap()));
    let end = Instant::now() + SOON;
    let output = loop {
        rig.pass(&[]);
        match done.recv_timeout(Duration::from_millis(2)) {
            Ok(output) => break output,
            Err(_) => assert!(Instant::now() < end, "{args:?} does not end"),
        }
    };
    let text = String::from_utf8(output.stdout).unwrap();
    let answer = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{args:?}: {e}: {text}{output:?}", output = output.stderr));
    (answer, output.status.code().unwrap())
}

/// One that goes on, with its lines.
struct Talk {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<Value>,
}

impl Talk {
    fn new(rig: &Rig, args: &[&str]) -> Talk {
        let mut child = program(rig, args).stderr(Stdio::null()).spawn().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in from.lines().map_while(Result::ok) {
                let _ = send.send(serde_json::from_str(&line).unwrap());
            }
        });
        Talk {
            input: child.stdin.take(),
            child,
            lines,
        }
    }

    fn say(&mut self, message: &Value) {
        writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
    }

    /// The next line, while `rig` makes its passes, if there is a window.
    fn hear(&mut self, mut rig: Option<&mut Rig>) -> Value {
        let end = Instant::now() + SOON;
        loop {
            if let Some(rig) = &mut rig {
                rig.pass(&[]);
            }
            match self.lines.recv_timeout(Duration::from_millis(2)) {
                Ok(line) => return line,
                Err(_) => assert!(Instant::now() < end, "it says nothing"),
            }
        }
    }

    fn ask(&mut self, rig: Option<&mut Rig>, method: &str, params: Value) -> Value {
        self.say(&json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }));
        self.hear(rig)["result"].take()
    }

    /// What a tool of `mcp` answers.
    fn tool(&mut self, rig: Option<&mut Rig>, name: &str, arguments: Value) -> Value {
        let call = json!({ "name": name, "arguments": arguments });
        let answer = self.ask(rig, "tools/call", call);
        let text = answer["content"][0]["text"].as_str();
        serde_json::from_str(text.unwrap_or_else(|| panic!("{answer}"))).unwrap()
    }
}

impl Drop for Talk {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn one_call_after_the_other() {
    let mut rig = Rig::new("calls");
    rig.pass(&[]);
    let pid = std::process::id().to_string();
    let (all, _) = run(&mut rig, &["sessions"]);
    let path = rig.scratch.0.join("swing600.pmm");
    assert_eq!(
        all,
        json!({ "ok": true, "sessions": [{ "pid": std::process::id(), "project": path,
            "unsaved": false }] })
    );
    let (read, status) = run(&mut rig, &["read", "--live", &pid]);
    assert_eq!((code(&read), status), ("ok", 0), "{read}");
    assert_eq!(read["results"][0]["can"]["live"], true);
    let edit = |value: f64, base: &Value| {
        let mut args = json!({ "ops": [red(value)] });
        if !base.is_null() {
            args["base"] = base.clone();
        }
        args.to_string()
    };
    // Without it, nobody knows what it goes by.
    let args = edit(0.25, &Value::Null);
    let (answer, status) = run(&mut rig, &["edit", "--live", "--args", &args]);
    assert_eq!((code(&answer), status), ("BAD_ARGS", 2), "{answer}");
    let args = edit(0.25, &read["base"]);
    let (answer, _) = run(&mut rig, &["edit", "--live", "--args", &args]);
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(rig.light()[0], 0.25);
    // The person changes the same.
    let command = mds_doc::Command::SetLight {
        color: [0.75; 3],
        direction: [0.0, -1.0, 0.0],
    };
    rig.editor.apply(command).unwrap();
    for base in [&read["base"], &answer["base"]] {
        let args = edit(0.5, base);
        let (answer, status) = run(&mut rig, &["edit", "--live", "--args", &args]);
        assert_eq!((code(&answer), status), ("CONFLICT", 3), "{answer}");
        assert_eq!(rig.light()[0], 0.75);
    }
    // It gets less than the window may, never more.
    let (read, _) = run(&mut rig, &["read", "--live"]);
    let file = rig.scratch.0.join("morph4.pmx");
    let load = json!({ "ops": [{ "op": "model.load", "path": file }], "base": read["base"] });
    let load = load.to_string();
    let here = env!("CARGO_MANIFEST_DIR");
    let narrow = ["edit", "--live", "--read-root", here, "--args", &load];
    let (answer, _) = run(&mut rig, &narrow);
    assert_eq!(code(&answer), "PATH_DENIED", "{answer}");
    for flag in ["--allow-overwrite", "--allow-discard", "--allow-device"] {
        let (answer, status) = run(&mut rig, &["read", "--live", flag]);
        assert_eq!((code(&answer), status), ("BAD_ARGS", 2), "{answer}");
    }
}

#[test]
fn there_is_not_always_one_window() {
    let mut rig = Rig::new("windows");
    rig.pass(&[]);
    let (answer, _) = run(&mut rig, &["read", "--live", "1"]);
    assert_eq!(code(&answer), "NOT_FOUND", "{answer}");
    let pid = std::process::id().to_string();
    assert_eq!(answer["errors"][0]["candidates"], json!([pid]));
    let home = Scratch(rig.scratch.0.clone());
    let second = Rig::at(home, NOTHING_MORE);
    let (answer, _) = run(&mut rig, &["read", "--live"]);
    assert_eq!(code(&answer), "AMBIGUOUS", "{answer}");
    rig.with(|live, ctx| live.disconnect(ctx));
    std::mem::forget(second.scratch);
    drop(second.live);
    let (answer, _) = run(&mut rig, &["read", "--live"]);
    assert_eq!(code(&answer), "NOT_FOUND", "{answer}");
    let (all, _) = run(&mut rig, &["sessions"]);
    assert_eq!(all, json!({ "ok": true, "sessions": [] }));
}

#[test]
fn a_line_goes_through_as_it_is() {
    let mut rig = Rig::new("lines");
    rig.pass(&[]);
    let mut talk = Talk::new(&rig, &["api", "--live"]);
    let answer = talk.ask(Some(&mut rig), "read", json!({}));
    assert_eq!(code(&answer), "ok", "{answer}");
    let answer = talk.ask(Some(&mut rig), "edit", json!({ "ops": [red(0.25)] }));
    assert_eq!(code(&answer), "ok", "{answer}");
    let long = json!({ "ops": [], "base": "x".repeat(mds_agent::net::REQUEST_LINE) });
    let answer = talk.ask(Some(&mut rig), "edit", long);
    assert_eq!(code(&answer), "LIMIT", "{answer}");
    // What was asked before the end is answered.
    talk.say(&json!({ "jsonrpc": "2.0", "id": 7, "method": "read", "params": {} }));
    drop(talk.input.take());
    assert_eq!(talk.hear(Some(&mut rig))["id"], 7);
    let end = Instant::now() + SOON;
    while talk.child.try_wait().unwrap().is_none() {
        rig.pass(&[]);
        assert!(Instant::now() < end, "it does not end");
    }
}

#[test]
fn a_conversation_outlives_the_window() {
    let mut rig = Rig::new("mcp");
    rig.pass(&[]);
    let mut talk = Talk::new(&rig, &["mcp", "--live"]);
    let hello = json!({ "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": { "name": "test", "version": "1" } });
    let hello = talk.ask(None, "initialize", hello);
    assert!(hello["instructions"].as_str().unwrap().contains("mmd_read"));
    let edit = |value: f64| json!({ "ops": [red(value)] });
    // It has not looked at it yet.
    let answer = talk.tool(Some(&mut rig), "mmd_edit", edit(0.25));
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    let answer = talk.tool(Some(&mut rig), "mmd_read", json!({}));
    assert_eq!(code(&answer), "ok", "{answer}");
    let answer = talk.tool(Some(&mut rig), "mmd_edit", edit(0.25));
    assert_eq!(code(&answer), "ok", "{answer}");

    // The person ends the program and opens it again, with another project.
    let Rig {
        scratch,
        live,
        mut editor,
        ..
    } = rig;
    let mut live = live;
    live.close(&mut editor);
    drop((live, editor));
    let mut said = Vec::new();
    for _ in 0..2 {
        said.push(talk.tool(None, "mmd_read", json!({})));
    }
    let codes: Vec<_> = said.iter().map(code).collect();
    assert_eq!(codes, ["SESSION_LOST", "NOT_FOUND"], "{said:?}");
    assert!(message(&said[0]).contains("mmd_read"), "{said:?}");
    let mut rig = Rig::at(scratch, NOTHING_MORE);
    let another = Editor::open(&rig.scratch.0.join("camera3.pmm")).unwrap();
    rig.editor.adopt(another).unwrap();
    let before = rig.light();
    let answer = talk.tool(Some(&mut rig), "mmd_edit", edit(0.5));
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    assert_eq!(rig.light(), before);
    let answer = talk.tool(Some(&mut rig), "mmd_read", json!({}));
    assert_eq!(code(&answer), "ok", "{answer}");
    let answer = talk.tool(Some(&mut rig), "mmd_edit", edit(0.5));
    assert_eq!(code(&answer), "ok", "{answer}");
}

/// The port and the token are new then.
#[test]
fn a_conversation_goes_on_when_the_person_lets_agents_in_again() {
    let mut rig = Rig::new("again");
    rig.pass(&[]);
    let mut talk = Talk::new(&rig, &["mcp", "--live"]);
    let hello = json!({ "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": { "name": "test", "version": "1" } });
    talk.ask(None, "initialize", hello);
    let answer = talk.tool(Some(&mut rig), "mmd_read", json!({}));
    assert_eq!(code(&answer), "ok", "{answer}");
    rig.with(|live, ctx| live.disconnect(ctx));
    let said = [0, 1].map(|_| talk.tool(None, "mmd_read", json!({})));
    assert_eq!(said.each_ref().map(code), ["SESSION_LOST", "NOT_FOUND"]);
    // The button waits for the end of a double click.
    std::thread::sleep(Duration::from_secs(1));
    let at = rig.find("接続を受け付ける").unwrap();
    rig.click(at, 1);
    let answer = talk.tool(Some(&mut rig), "mmd_read", json!({}));
    assert_eq!(code(&answer), "ok", "{answer}");
}

#[test]
fn a_project_is_known_by_its_whole_path() {
    let listening = |file: &str| mds_app::agent::cli::listening(&[file.into()]).unwrap().0;
    let here = std::env::current_dir().unwrap();
    assert_eq!(listening("a/work.pmm"), Some(here.join("a/work.pmm")));
    let whole = here.join("work.pmm");
    assert_eq!(listening(whole.to_str().unwrap()), Some(whole));
}
