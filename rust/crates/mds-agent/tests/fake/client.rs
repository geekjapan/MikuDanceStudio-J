//! A client that speaks to `mds-agent-fake` line by line.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Longer than anything here takes. A test that waits this long has failed.
const PATIENCE: Duration = Duration::from_secs(30);

pub struct Client {
    pub server: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    next: u64,
}
impl Client {
    pub fn start(args: &[&str], stderr: Stdio) -> Client {
        let mut server = Command::new(env!("CARGO_BIN_EXE_mds-agent-fake"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr)
            .spawn()
            .unwrap();
        let stdout = BufReader::new(server.stdout.take().unwrap());
        let (send, lines) = channel();
        std::thread::spawn(move || {
            let mut lines = stdout.lines().map_while(Result::ok);
            while lines.next().is_some_and(|line| send.send(line).is_ok()) {}
        });
        let stdin = server.stdin.take();
        Client {
            server,
            stdin,
            lines,
            next: 0,
        }
    }

    pub fn raw(&mut self, bytes: &[u8]) {
        let stdin = self.stdin.as_mut().unwrap();
        stdin.write_all(bytes).unwrap();
        stdin.flush().unwrap();
    }
    pub fn send(&mut self, message: Value) {
        self.raw(format!("{message}\n").as_bytes());
    }
    /// The next message. Anything else on stdout fails the test.
    pub fn receive(&mut self) -> Value {
        let line = self.lines.recv_timeout(PATIENCE).expect("a message");
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e} in {line:.200}"))
    }
    /// The answer to a request without its `jsonrpc` and `id`.
    pub fn ask(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        self.send(json!({ "jsonrpc": "2.0", "id": self.next, "method": method, "params": params }));
        let mut answer = self.receive();
        assert_eq!(
            (&answer["jsonrpc"], &answer["id"]),
            (&json!("2.0"), &json!(self.next))
        );
        answer
            .as_object_mut()
            .unwrap()
            .retain(|k, _| k != "jsonrpc" && k != "id");
        answer
    }
    /// The JSON that a tool answers with.
    pub fn call(&mut self, tool: &str, args: Value) -> Value {
        let answer = self.ask("tools/call", json!({ "name": tool, "arguments": args }));
        said(&answer["result"])
    }

    pub fn send_call(&mut self, id: &str, tool: &str, args: Value) {
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": args } }));
    }
    pub fn cancel(&mut self, id: impl Into<Value>) {
        self.send(json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": id.into() } }));
    }
    /// Waits until the session prints a line with `word`. The server needs a pipe as stderr.
    pub fn wait_for_print(&mut self, word: &'static str) {
        let stderr = BufReader::new(self.server.stderr.take().unwrap());
        let (found, wait) = channel();
        std::thread::spawn(move || {
            let mut lines = stderr.lines().map_while(Result::ok);
            let _ = found.send(lines.any(|line| line.contains(word)));
        });
        assert_eq!(wait.recv_timeout(PATIENCE), Ok(true), "{word}");
    }

    /// Ends the input and returns what was still to come.
    pub fn finish(mut self) -> (Vec<Value>, ExitStatus) {
        drop(self.stdin.take());
        let end = Instant::now() + PATIENCE;
        let mut rest = Vec::new();
        while let Ok(line) = self.lines.recv_timeout(end - Instant::now()) {
            rest.push(serde_json::from_str(&line).unwrap());
        }
        (rest, self.server.wait().unwrap())
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

/// The JSON in the first block of a tool result.
pub fn said(result: &Value) -> Value {
    let said: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(result["isError"], json!(said["ok"] != true));
    said
}
