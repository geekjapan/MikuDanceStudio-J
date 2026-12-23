//! `mds-app --agent …`: one call or a list of them on the command line, or a session for a
//! client that speaks MCP or the API.

use super::{ops, values, Session, EXAMPLES};
use mds_agent::error::{At, Code, Errors, OpError};
use mds_agent::rpc::{self, Verb};
use mds_agent::{child, mcp};
use mds_formats::path::Access;
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "使い方:
  mds-app --agent read|help [--project <pmm>] [--args <JSON>]
  mds-app --agent run <steps.json|-> [--project <pmm>]
  mds-app --agent mcp|api [--project <pmm>]
--read-root <dir>: 読取りを許可するフォルダー。繰り返せる。省略はカレントフォルダー
手順の形: {\"steps\":[{\"read\":{…}},…]}";

/// The verbs of the steps of `run`.
const STEPS: [Verb; 4] = [Verb::Read, Verb::Edit, Verb::Render, Verb::Export];

/// The flag between the MCP server and its session.
const CHILD: &str = "--child-of-mcp";

#[derive(Default)]
struct Options {
    project: Option<PathBuf>,
    roots: Vec<PathBuf>,
    args: Option<String>,
    child: bool,
    /// What is no flag.
    file: Option<OsString>,
}

/// Runs what follows `--agent`.
pub fn main(args: &[OsString]) -> ExitCode {
    let Some((mode, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return Code::BadArgs.exit().into();
    };
    let mode = &*mode.to_string_lossy();
    let started = options(mode, rest).and_then(|options| {
        let roots = match &options.roots[..] {
            [] => vec![PathBuf::from(".")],
            roots => roots.to_vec(),
        };
        let access = Access::within(&roots);
        let access = access.map_err(|e| format!("--read-root: {e}"))?;
        Ok((options, roots, access))
    });
    let (options, roots, access) = match started {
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
    match mode {
        "mcp" => {
            serve(project, &roots);
            ExitCode::SUCCESS
        }
        "api" => match api(project, access, options.child) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("mds-app: {e}");
                ExitCode::FAILURE
            }
        },
        "run" => run(
            options.file.as_deref().unwrap_or(OsStr::new("-")),
            project,
            access,
        ),
        verb => {
            let params = match parse(options.args.as_deref().unwrap_or("{}")) {
                Ok(params) => params,
                Err(answer) => return print(&answer),
            };
            let verb = Verb::of(verb).unwrap_or(Verb::Help);
            print(&Session::open(project, access).call(verb, &params))
        }
    }
}

fn options(mode: &str, args: &[OsString]) -> Result<Options, String> {
    let one = ["read", "help"].contains(&mode);
    if !one && !["run", "mcp", "api"].contains(&mode) {
        return Err(format!("--agent {mode} はありません"));
    }
    let mut options = Options::default();
    let mut args = args.iter();
    while let Some(given) = args.next() {
        let arg = &*given.to_string_lossy();
        let mut value = || args.next().ok_or(format!("{arg} の値がありません"));
        match arg {
            "--project" => {
                let path = std::path::absolute(value()?).map_err(|e| format!("{arg}: {e}"))?;
                options.project = Some(path);
            }
            "--read-root" => options.roots.push(value()?.into()),
            "--args" if one => {
                let text = value()?
                    .to_str()
                    .ok_or(format!("{arg} が UTF-8 ではありません"))?;
                options.args = Some(text.into());
            }
            CHILD if mode == "api" => options.child = true,
            file if mode == "run"
                && options.file.is_none()
                && (file == "-" || !file.starts_with('-')) =>
            {
                options.file = Some(given.clone());
            }
            _ => return Err(format!("{arg} は使えません")),
        }
    }
    if mode == "run" && options.file.is_none() {
        return Err("手順のファイルがありません".into());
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

fn failed(e: OpError) -> Value {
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

/// Runs the steps in `file` on one scene until one fails, with a line for each.
fn run(file: &OsStr, project: Option<&Path>, access: Access) -> ExitCode {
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
    let mut session = Session::open(project, access);
    for (verb, params) in steps {
        let answer = session.call(verb, &params);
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

fn api(project: Option<&Path>, access: Access, child: bool) -> std::io::Result<()> {
    let stdin = std::io::stdin();
    // Before the scene opens: it can take longer than a client is there.
    let requests = match child {
        true => rpc::listen(stdin, child::answers()?, Some(rpc::GRACE)),
        false => rpc::listen(stdin, std::io::stdout(), None),
    };
    let mut session = Session::open(project, access);
    for request in requests {
        let answer = session.call(request.verb, &request.params);
        request.answer(answer);
    }
    Ok(())
}

fn serve(project: Option<&Path>, roots: &[PathBuf]) {
    let ops: Vec<_> = ops().map(|op| (op.verb, op.name)).collect();
    let session = |again: bool| {
        let program = child::this_program().unwrap_or_else(|_| "mds-app".into());
        let mut command = Command::new(program);
        command.args(["--agent", "api", CHILD]);
        // After a crash the file may be what broke it, and the client was told that the scene
        // is gone.
        if let Some(project) = project.filter(|_| !again) {
            command.arg("--project").arg(project);
        }
        for root in roots {
            command.arg("--read-root").arg(root);
        }
        command
    };
    let (ops, examples) = (&ops[..], EXAMPLES);
    mcp::serve(mcp::Catalog { ops, examples }, session);
}
