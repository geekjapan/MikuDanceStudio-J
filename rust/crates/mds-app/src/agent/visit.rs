//! The other side of [`live`](super::live): how one goes to a window, for one call or for all that
//! a client says.

use super::cli::{failed, Options};
use super::handles::fail;
use super::live::hello;
use super::Fail;
use mds_agent::error::Code;
use mds_agent::rpc::{self, Verb};
use mds_agent::{child, endpoint, net};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Cursor, ErrorKind, Write};
use std::net::Shutdown;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, PoisonError};

fn broken(e: std::io::Error) -> Fail {
    let mut fault = fail(Code::Internal, "", "画面に接続できません");
    fault.detail = Some(e.to_string());
    fault
}

/// Goes to the window that `options` name, and says what it keeps to.
fn connect(options: &Options, once: bool) -> Result<net::Client, Fail> {
    let asked = options.live.flatten();
    let folder = endpoint::folder().map_err(broken)?;
    let mut all = endpoint::running(&folder).map_err(broken)?;
    let pids: Vec<_> = all.iter().map(|window| window.pid.to_string()).collect();
    all.retain(|window| asked.is_none_or(|pid| pid == window.pid));
    let window = match &all[..] {
        [window] => window,
        none_or_many => {
            let (code, message) = match none_or_many {
                [] => (Code::NotFound, "接続を許可した画面が開いていません。人に mds-app --agent-listen で開いてもらいます"),
                _ => (Code::Ambiguous, "接続できる画面が複数あります。--live <pid> で選びます"),
            };
            let mut e = fail(code, "", message);
            *e = e.candidates(pids);
            return Err(e);
        }
    };
    let client = net::Client::connect(window.port, &window.token).map_err(|e| match e.kind() {
        ErrorKind::ResourceBusy => {
            let message = "この画面への接続が多すぎます。ほかの接続が終わるまで待ちます";
            fail(Code::Busy, "", message)
        }
        _ => broken(e),
    })?;
    let mut said = json!({ hello::ONCE: once });
    for (name, roots) in [
        (hello::READ, &options.read_roots),
        (hello::WRITE, &options.write_roots),
    ] {
        if !roots.is_empty() {
            let roots = roots.iter().map(|root| {
                // The window has another current folder.
                let root = std::path::absolute(root)?;
                let text = root.to_str().map(str::to_owned);
                text.ok_or_else(|| std::io::Error::other("a folder whose name is not UTF-8"))
            });
            let roots: std::io::Result<Vec<_>> = roots.collect();
            said[name] = roots.map_err(broken)?.into();
        }
    }
    let mut stream = client.stream();
    stream
        .write_all(format!("{said}\n").as_bytes())
        .map_err(broken)?;
    Ok(client)
}

/// One call on a window.
pub(super) fn once(options: &Options, verb: Verb, params: &Value) -> Result<Value, Fail> {
    if matches!(verb, Verb::Edit | Verb::Export) && !params["base"].is_string() {
        let message = "--live の edit と export には、先の read の応答にある base が要ります";
        return Err(fail(Code::BadArgs, "base", message));
    }
    let mut client = connect(options, true)?;
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": verb.name(), "params": params });
    let answer = client.call(call.to_string()).map_err(|e| {
        let (code, message) = match e.kind() {
            ErrorKind::FileTooLarge => (Code::Limit, "引数が長すぎます"),
            _ => (
                Code::SessionLost,
                "画面が閉じたか、人が接続を切りました。頼んだことは終わっているかもしれないので、read で確かめます",
            ),
        };
        let mut fault = fail(code, "", message);
        fault.detail = Some(e.to_string());
        fault
    })?;
    let mut answer: Value = serde_json::from_str(&answer).unwrap_or_default();
    match answer["result"].take() {
        Value::Null => {
            let mut e = fail(Code::Internal, "", "画面の応答が正しくありません");
            *e = e.got(&answer);
            Err(e)
        }
        result => Ok(result),
    }
}

/// The windows that take guests, with what is open in each.
pub(super) fn sessions() -> Value {
    let windows = endpoint::folder().and_then(|folder| endpoint::running(&folder));
    let windows = match windows {
        Ok(windows) => windows,
        Err(e) => {
            let mut fault = fail(Code::File, "", "画面の一覧を読めません");
            fault.detail = Some(e.to_string());
            return failed(*fault);
        }
    };
    let told = windows.iter().map(|window| {
        let options = Options {
            live: Some(Some(window.pid)),
            ..Options::default()
        };
        let answer = once(&options, Verb::Read, &json!({})).unwrap_or_else(|e| failed(*e));
        let project = &answer["results"][0];
        match answer["ok"] == true {
            true => json!({ "pid": window.pid, "project": project["path"],
                "unsaved": project["unsaved"] }),
            false => json!({ "pid": window.pid, "error": answer["errors"][0]["code"] }),
        }
    });
    json!({ "ok": true, "sessions": told.collect::<Vec<_>>() })
}

/// Where the answers of the window and those about it go, line by line.
#[derive(Clone)]
struct Output(Arc<Mutex<dyn Write + Send>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let mut to = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        to.write_all(bytes)?;
        to.flush()?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// `api` for a window: passes on what the client says and what the window answers, and ends with
/// either. As long as there is no window, that is the answer to each request.
pub(super) fn bridge(options: &Options) -> std::io::Result<()> {
    let output = match options.child {
        true => Output(Arc::new(Mutex::new(child::answers()?))),
        false => Output(Arc::new(Mutex::new(std::io::stdout()))),
    };
    let mut input = BufReader::new(std::io::stdin());
    let mut window: Option<net::Client> = None;
    let (over, mut answers) = (Arc::new(AtomicBool::new(false)), None);
    loop {
        let mut line = Vec::new();
        if input.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if line.trim_ascii().is_empty() {
            continue;
        }
        if !line.ends_with(b"\n") {
            line.push(b'\n');
        }
        let ready = match &window {
            Some(_) => Ok(()),
            None => connect(options, false).and_then(|client| {
                let from = client.stream().try_clone();
                let from = from.map_err(broken)?;
                let (output, over) = (output.clone(), over.clone());
                answers = Some(std::thread::spawn(move || pass_on(from, output, &over)));
                window = Some(client);
                Ok(())
            }),
        };
        let ready = ready.and_then(|()| match line.len() > net::REQUEST_LINE {
            true => Err(fail(Code::Limit, "", "要求が長すぎます")),
            false => Ok(()),
        });
        match (ready, &window) {
            (Err(fault), _) => {
                let answer = failed(*fault);
                for request in rpc::listen(Cursor::new(line), output.clone(), None) {
                    request.answer(answer.clone());
                }
            }
            // If that fails, the answers end, and with them all of this.
            (Ok(()), Some(window)) => _ = window.stream().write_all(&line),
            (Ok(()), None) => unreachable!("it is connected"),
        }
    }
    over.store(true, SeqCst);
    if let Some(window) = window {
        let _ = window.stream().shutdown(Shutdown::Write);
    }
    match options.child {
        // The answers go nowhere any more.
        true => std::thread::sleep(rpc::GRACE),
        false => _ = answers.map(std::thread::JoinHandle::join),
    }
    Ok(())
}

/// Passes on the answers of the window until it ends them, and then ends this program.
fn pass_on(from: std::net::TcpStream, mut output: Output, over: &AtomicBool) {
    // By whole lines, so that nothing comes between the parts of one.
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    while from.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
        if output.write_all(&line).is_err() {
            break;
        }
        line.clear();
    }
    if !over.load(SeqCst) {
        eprintln!("mds-app: 画面との接続が切れました");
        std::process::exit(Code::SessionLost.exit().into());
    }
}
