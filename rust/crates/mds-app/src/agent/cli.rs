//! `mds-app --agent …`: one call or a list of them on the command line, or a session for a
//! client that speaks MCP or the API.

use super::{ops, values, visit, Allowed, Grants, Session, EXAMPLES};
use base64::{engine::general_purpose::STANDARD, Engine};
use mds_agent::error::{At, Code, Errors, OpError};
use mds_agent::rpc::{self, Request, Verb};
use mds_agent::{child, mcp};
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

const USAGE: &str = "使い方:
  mds-app --agent read|render|export|help [--project <pmm>] [--args <JSON>]
  mds-app --agent run <steps.json|-> [--project <pmm>]   編集はこれで行い、最後の手順の project.save で保存する
  mds-app --agent mcp|api [--project <pmm>|--live [<pid>]]
  mds-app --agent-listen [<pmm>]   接続を許可した編集画面を開く
  mds-app --agent sessions   接続できる編集画面の一覧
  mds-app --agent read|edit|render|export|job --live [<pid>] [--args <JSON>]   開いている画面に 1 回だけ頼む
--read-root <dir>: 読取りを許可するフォルダー。繰り返せる。省略はカレントフォルダー
--write-root <dir>: 書込みを許可するフォルダー。繰り返せる。省略はカレントフォルダー
  --live では、画面の許可を狭めるだけ。省略は画面の許可のまま
--out <dir>: render、export、run の画像を、このフォルダーの新しいファイルに書く。省略は JSON の中の base64
--allow-overwrite: このセッションが作っていないファイルの置換えを許可する。前の内容は .bak に残る
--allow-discard: 画面で、保存していない変更を捨てるのを許可する。--agent-listen だけ
--allow-device: 画面で、動きのセンサーを使うのを許可する。--agent-listen だけ
手順の形: {\"steps\":[{\"edit\":{…}},{\"export\":{…}},…]}";

/// The verbs of the steps of `run`.
const STEPS: [Verb; 4] = [Verb::Read, Verb::Edit, Verb::Render, Verb::Export];

/// The verbs that one call on a scene can be of. An edit would be gone with its scene.
const ALONE: [Verb; 4] = [Verb::Read, Verb::Render, Verb::Export, Verb::Help];

/// The verbs that one call on a window can be of. It says itself what it read before.
const ONCE: [Verb; 5] = [
    Verb::Read,
    Verb::Edit,
    Verb::Render,
    Verb::Export,
    Verb::Job,
];

/// How long the session may go on with a cancelled call. An export stops after the picture that it
/// is at, and the slowest that is known to end is the first one with ray-mmd: 130 s on one core. To
/// end it any earlier loses unsaved work.
const STUCK: Duration = Duration::from_secs(600);

/// How long after the answer to `app.quit` the requests behind it may take to arrive, all of them
/// together.
const LEFT: Duration = Duration::from_millis(200);

/// The flag between the MCP server and its session.
const CHILD: &str = "--child-of-mcp";

#[derive(Default)]
pub(super) struct Options {
    pub project: Option<PathBuf>,
    pub read_roots: Vec<PathBuf>,
    pub write_roots: Vec<PathBuf>,
    pub allow_overwrite: bool,
    pub allow_discard: bool,
    pub allow_device: bool,
    /// To work on a window, of this process if it says one.
    pub live: Option<Option<u32>>,
    pub args: Option<String>,
    pub child: bool,
    pub out: Option<PathBuf>,
    /// What is no flag.
    pub file: Option<OsString>,
}

/// Runs what follows `--agent`.
pub fn main(args: &[OsString]) -> ExitCode {
    let Some((mode, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return Code::BadArgs.exit().into();
    };
    let mode = &*mode.to_string_lossy();
    if ["--help", "-h"].contains(&mode) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let started = options(mode, rest).and_then(|mut options| {
        let grants = grants(&mut options)?;
        Ok((options, grants))
    });
    let (options, grants) = match started {
        Ok(started) => started,
        // An MCP client reads stdout as messages, and shows people stderr.
        Err(e) if ["mcp", "api"].contains(&mode) => {
            eprintln!("mds-app: {e}\n{USAGE}");
            return Code::BadArgs.exit().into();
        }
        Err(e) => {
            let mut fault = OpError::new(Code::BadArgs, "コマンドラインの引数が違います");
            fault.detail = Some(e);
            fault.usage = Some(USAGE.into());
            return print(&failed(fault));
        }
    };
    let project = options.project.as_deref();
    let live = options.live.is_some();
    match mode {
        "sessions" => print(&visit::sessions()),
        "mcp" => {
            serve(&options);
            ExitCode::SUCCESS
        }
        "api" => {
            let done = match live {
                true => visit::bridge(&options),
                false => api(project, grants, options.child),
            };
            match done {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("mds-app: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "run" => run(
            options.file.as_deref().unwrap_or(OsStr::new("-")),
            project,
            grants,
            options.out.as_deref(),
        ),
        verb => {
            let params = match parse(options.args.as_deref().unwrap_or("{}")) {
                Ok(params) => params,
                Err(answer) => return print(&answer),
            };
            let verb = Verb::of(verb).unwrap_or(Verb::Help);
            let answer = match live {
                true => visit::once(&options, verb, &params).unwrap_or_else(|e| failed(*e)),
                false => {
                    let mut session = Session::open(project, grants);
                    let answer = session.call(verb, &params);
                    session.finish(answer)
                }
            };
            print(&put(answer, verb, options.out.as_deref()))
        }
    }
}

/// What follows `--agent-listen`: the project to open, and what the agents may do in the window.
pub fn listening(args: &[OsString]) -> Result<(Option<PathBuf>, Allowed), String> {
    let mut options = options(LISTEN, args).map_err(|e| format!("{e}\n{USAGE}"))?;
    let allowed = Allowed {
        grants: grants(&mut options)?,
        discard: options.allow_discard,
        device: options.allow_device,
    };
    // Agents are told it, and they have another current folder.
    let file = options.file.map(std::path::absolute).transpose();
    Ok((file.map_err(|e| e.to_string())?, allowed))
}

fn grants(options: &mut Options) -> Result<Grants, String> {
    let live = options.live.is_some();
    let within = |flag: &str, roots: &mut Vec<PathBuf>| {
        if roots.is_empty() && !live {
            roots.push(".".into());
        }
        Access::within(roots).map_err(|e| format!("{flag}: {e}"))
    };
    Ok(Grants {
        read: within("--read-root", &mut options.read_roots)?,
        write: within("--write-root", &mut options.write_roots)?,
        overwrite: options.allow_overwrite,
    })
}

/// The mode of [`options`] for a window.
const LISTEN: &str = "--agent-listen";

fn options(mode: &str, args: &[OsString]) -> Result<Options, String> {
    let of = |verbs: &[Verb]| verbs.iter().any(|verb| verb.name() == mode);
    let (one, once) = (of(&ALONE), of(&ONCE));
    let listens = mode == LISTEN;
    if !(one || once || listens || ["run", "mcp", "api", "sessions"].contains(&mode)) {
        return Err(format!("--agent {mode} はありません"));
    }
    let mut options = Options::default();
    let mut args = args.iter().peekable();
    while let Some(given) = args.next() {
        let arg = &*given.to_string_lossy();
        if arg == "--live" && (once || ["mcp", "api"].contains(&mode)) {
            let pid = args.peek().and_then(|next| next.to_str()?.parse().ok());
            options.live = Some(pid);
            args.next_if(|_| pid.is_some());
            continue;
        }
        let mut value = || args.next().ok_or(format!("{arg} の値がありません"));
        match arg {
            _ if mode == "sessions" => return Err(format!("{arg} は使えません")),
            "--project" if !listens => {
                let path = std::path::absolute(value()?).map_err(|e| format!("{arg}: {e}"))?;
                options.project = Some(path);
            }
            "--read-root" => options.read_roots.push(value()?.into()),
            "--write-root" => options.write_roots.push(value()?.into()),
            "--allow-overwrite" => options.allow_overwrite = true,
            "--allow-discard" if listens => options.allow_discard = true,
            "--allow-device" if listens => options.allow_device = true,
            "--args" if one || once => {
                let text = value()?
                    .to_str()
                    .ok_or(format!("{arg} が UTF-8 ではありません"))?;
                options.args = Some(text.into());
            }
            "--out" if mode == "run" || one || once => {
                let dir = std::path::absolute(value()?).map_err(|e| format!("{arg}: {e}"))?;
                if !dir.is_dir() {
                    return Err(format!(
                        "{arg}: {} はフォルダーではありません",
                        dir.display()
                    ));
                }
                options.out = Some(dir);
            }
            CHILD if mode == "api" => options.child = true,
            file if (mode == "run" || listens)
                && options.file.is_none()
                && (file == "-" && !listens || !file.starts_with('-')) =>
            {
                options.file = Some(given.clone());
            }
            _ => return Err(format!("{arg} は使えません")),
        }
    }
    if mode == "run" && options.file.is_none() {
        return Err("手順のファイルがありません".into());
    }
    if options.live.is_some() && (options.project.is_some() || options.allow_overwrite) {
        let message = "--live と一緒に使えるのは --read-root と --write-root だけです。作品とほかの許可は、画面を開くときに決まります";
        return Err(message.into());
    }
    if once && !one && options.live.is_none() {
        let message =
            "は開いている画面でだけ使えます。--live を付けるか、画面なしの編集なら run を使います";
        return Err(format!("--agent {mode} {message}"));
    }
    Ok(options)
}

/// The JSON of the caller, or the answer that says why it is none.
fn parse(text: &str) -> Result<Value, Value> {
    serde_json::from_str(text).map_err(|e| {
        let mut fault = OpError::new(Code::BadArgs, "JSON として読めません");
        fault.detail = Some(e.to_string());
        failed(fault)
    })
}

pub(super) fn failed(e: OpError) -> Value {
    failed_at(&At::Root, e)
}

fn failed_at(at: &At, e: OpError) -> Value {
    let mut errors = Errors::default();
    errors.add(at, || e);
    errors.to_json()
}

/// Prints one answer as a line. The exit status is that of its first error.
fn print(answer: &Value) -> ExitCode {
    let code = answer["errors"][0]["code"].as_str();
    let code = Code::ALL.iter().find(|c| Some(c.text()) == code);
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{answer}")
        .and_then(|()| out.flush())
        .is_err()
    {
        return Code::Internal.exit().into();
    }
    code.map_or(0, |c| c.exit()).into()
}

/// `answer` with its pictures in new files of `out`, if there is one, and their places in it.
fn put(mut answer: Value, verb: Verb, out: Option<&Path>) -> Value {
    let images = answer.get_mut("images").and_then(Value::as_array_mut);
    let (Some(out), Some(images)) = (out, images) else {
        return answer;
    };
    for image in images {
        let data = image["data"].as_str().unwrap_or_default();
        let written = STANDARD.decode(data).map_err(std::io::Error::other);
        match written.and_then(|bytes| put_new(out, verb.name(), &bytes)) {
            Ok(path) => {
                *image = json!({ "mime_type": image["mime_type"], "path": values::path(&path) });
            }
            Err(e) => {
                let mut fault = OpError::new(Code::File, "--out のフォルダーに画像を書けません");
                fault.detail = Some(e.to_string());
                return failed(fault);
            }
        }
    }
    answer
}

/// Writes the first of `<name>-1.jpg`, `<name>-2.jpg` and so on that is not there.
fn put_new(out: &Path, name: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let mut number = 1;
    loop {
        let path = out.join(format!("{name}-{number}.jpg"));
        match File::create_new(&path) {
            Ok(mut file) => return file.write_all(bytes).map(|()| path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Runs the steps in `file` on one scene until one fails, with a line for each.
fn run(file: &OsStr, project: Option<&Path>, grants: Grants, out: Option<&Path>) -> ExitCode {
    let mut text = String::new();
    let read = match file.to_str() {
        Some("-") => std::io::stdin().read_to_string(&mut text).map(|_| ()),
        // The person who typed the name may read it, whatever the scene may read.
        _ => std::fs::read_to_string(file).map(|all| text = all),
    };
    if let Err(e) = read {
        let mut fault =
            OpError::new(Code::File, "手順を読めません").got(&values::path(Path::new(file)));
        fault.detail = Some(e.to_string());
        return print(&failed(fault));
    }
    let steps = parse(&text).and_then(|run| steps(&run));
    let steps = match steps {
        Ok(steps) => steps,
        Err(answer) => return print(&answer),
    };
    let mut session = Session::open(project, grants);
    for (verb, params) in steps {
        let answer = session.call(verb, &params);
        let answer = put(session.finish(answer), verb, out);
        let status = print(&answer);
        if answer["ok"] != true {
            return status;
        }
    }
    ExitCode::SUCCESS
}

/// The steps of `{"steps":[{"read":{…}},…]}`, or the answer that says what is wrong with it.
fn steps(run: &Value) -> Result<Vec<(Verb, Value)>, Value> {
    let bad = |message: &str, v: &Value| OpError::new(Code::BadArgs, message).got(v);
    let form = "手順の形は {\"steps\":[{\"read\":{…}},…]} です";
    let fields = run.as_object().filter(|fields| fields.len() == 1);
    let steps = fields.and_then(|fields| fields.get("steps")?.as_array());
    let steps = steps.ok_or_else(|| failed(bad(form, run)))?;
    let list = At::Key(&At::Root, "steps");
    let step = |(i, step): (usize, &Value)| {
        let mut fields = step.as_object().into_iter().flatten();
        match (fields.next(), fields.next()) {
            (Some((name, params)), None) if STEPS.iter().any(|verb| verb.name() == name) => {
                Ok((Verb::of(name).unwrap_or(Verb::Read), params.clone()))
            }
            _ => {
                let verbs = STEPS.iter().map(|verb| verb.name());
                let e = bad("手順には動詞を 1 つだけ書きます", step).candidates(verbs);
                Err(failed_at(&At::Index(&list, i), e))
            }
        }
    };
    steps.iter().enumerate().map(step).collect()
}

fn api(project: Option<&Path>, grants: Grants, child: bool) -> std::io::Result<()> {
    let stdin = std::io::stdin();
    // Before the scene opens: it can take longer than a client is there.
    let mut requests = match child {
        true => rpc::listen(stdin, child::answers()?, Some(rpc::GRACE)),
        false => rpc::listen(stdin, std::io::stdout(), None),
    };
    let mut session = Session::open(project, grants);
    let answer = |session: &mut Session, request: Request| match session.call_until(
        request.verb,
        &request.params,
        &request.cancelled,
    ) {
        Some(answer) => request.answer(answer),
        None => request.give_up(),
    };
    for request in requests.by_ref() {
        answer(&mut session, request);
        if session.is_over() {
            break;
        }
    }
    // Those that were sent before the answer to `app.quit` came. The MCP server answers them itself.
    let end = Instant::now() + LEFT;
    while let Some(request) = (!child).then(|| requests.next_before(end)).flatten() {
        answer(&mut session, request);
    }
    // The MCP server is there as long as its client is. Then nobody can ask for the job any more,
    // and dropping the session ends it. Others may leave it to its end.
    match child {
        true => Ok(()),
        false => session
            .settle()
            .map_err(|e| std::io::Error::other(e.to_json().to_string())),
    }
}

fn serve(options: &Options) {
    let ops: Vec<_> = ops().map(|op| (op.verb, op.name)).collect();
    let session = |again: bool| {
        let program = child::this_program().unwrap_or_else(|_| "mds-app".into());
        let mut command = Command::new(program);
        command.args(["--agent", "api", CHILD]);
        if let Some(pid) = options.live {
            command.arg("--live");
            command.args(pid.map(|pid| pid.to_string()));
        }
        // After a crash the file may be what broke it, and the client was told that the scene
        // is gone.
        if let Some(project) = options.project.as_ref().filter(|_| !again) {
            command.arg("--project").arg(project);
        }
        for (flag, roots) in [
            ("--read-root", &options.read_roots),
            ("--write-root", &options.write_roots),
        ] {
            for root in roots {
                command.arg(flag).arg(root);
            }
        }
        if options.allow_overwrite {
            command.arg("--allow-overwrite");
        }
        command
    };
    let (ops, examples) = (&ops[..], EXAMPLES);
    let live = options.live.is_some();
    mcp::serve(mcp::Catalog { ops, examples }, STUCK, live, session);
}
