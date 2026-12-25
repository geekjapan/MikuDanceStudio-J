//! JSON-RPC 2.0 with one message per line, and the session at the end of it: one method for
//! each [`Verb`]. The answer to a verb is always a result, `{"ok":true,…}` or the errors of
//! [`Errors::to_json`](crate::error::Errors::to_json). Pictures are in
//! `images:[{"mime_type":…,"data":<base64>}]`.

use serde_json::{json, Map, Value};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

/// How long a session outlives its closed input while a request still runs.
pub const GRACE: Duration = Duration::from_secs(5);

/// What a caller can ask of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Read,
    Edit,
    Render,
    Export,
    Job,
    Help,
}
impl Verb {
    pub const ALL: [Verb; 6] = [
        Verb::Read,
        Verb::Edit,
        Verb::Render,
        Verb::Export,
        Verb::Job,
        Verb::Help,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Verb::Read => "read",
            Verb::Edit => "edit",
            Verb::Render => "render",
            Verb::Export => "export",
            Verb::Job => "job",
            Verb::Help => "help",
        }
    }
    pub fn of(name: &str) -> Option<Verb> {
        Verb::ALL.into_iter().find(|v| v.name() == name)
    }
}

pub(crate) const PARSE: i64 = -32700;
pub(crate) const INVALID: i64 = -32600;
pub(crate) const NO_METHOD: i64 = -32601;
pub(crate) const BAD_PARAMS: i64 = -32602;
const CANCELLED: i64 = -32800;
/// The notification of MCP. A session takes it too.
pub(crate) const CANCEL: &str = "notifications/cancelled";

/// The one place that messages leave from, so that no two of them mix.
#[derive(Clone)]
pub(crate) struct Out(Arc<Mutex<dyn Write + Send>>);
impl Out {
    pub(crate) fn new(to: impl Write + Send + 'static) -> Self {
        Out(Arc::new(Mutex::new(to)))
    }
    fn send(&self, message: &Value) {
        let mut to = self.0.lock().unwrap();
        // Nobody is left to read it. The input ends too, and that stops the process.
        let _ = to
            .write_all(format!("{message}\n").as_bytes())
            .and_then(|()| to.flush());
    }
}

/// Answers to a list of requests leave together, when the last one is there.
struct Batch {
    out: Out,
    answers: Mutex<Vec<Value>>,
}
impl Drop for Batch {
    fn drop(&mut self) {
        let answers = std::mem::take(self.answers.get_mut().unwrap());
        if !answers.is_empty() {
            self.out.send(&answers.into());
        }
    }
}
#[derive(Clone)]
enum To {
    Line(Out),
    Batch(Arc<Batch>),
}

/// The answer that a request waits for.
pub(crate) struct Reply {
    pub(crate) id: Value,
    to: To,
}
impl Reply {
    fn send(self, mut message: Value) {
        message["jsonrpc"] = "2.0".into();
        message["id"] = self.id;
        match self.to {
            To::Line(out) => out.send(&message),
            To::Batch(batch) => batch.answers.lock().unwrap().push(message),
        }
    }
    pub(crate) fn result(self, result: Value) {
        self.send(json!({ "result": result }));
    }
    pub(crate) fn error(self, code: i64, message: impl Into<String>) {
        self.send(json!({ "error": { "code": code, "message": message.into() } }));
    }
    pub(crate) fn error_with(self, code: i64, message: &str, data: Value) {
        self.send(json!({ "error": { "code": code, "message": message, "data": data } }));
    }
}

/// A request, or a notification if `reply` is `None`.
pub(crate) struct Message {
    pub(crate) method: String,
    pub(crate) params: Map<String, Value>,
    pub(crate) reply: Option<Reply>,
}
impl Message {
    /// `None` if the message is answered already or needs nothing.
    fn of(mut v: Value, to: To) -> Option<Message> {
        let id = v.get("id").filter(|id| id.is_string() || id.is_number());
        let reply = Reply {
            id: id.cloned().unwrap_or_default(),
            to,
        };
        let method = v["method"].as_str().map(String::from);
        let has = |key| v.get(key).is_some();
        if method.is_none() && (has("result") || has("error")) {
            // A response, but nothing was asked.
            return None;
        }
        let Some(method) =
            method.filter(|_| v["jsonrpc"] == "2.0" && has("id") != reply.id.is_null())
        else {
            reply.error(INVALID, "Not a JSON-RPC 2.0 request");
            return None;
        };
        let reply = Some(reply).filter(|r| !r.id.is_null());
        let params = match v.get_mut("params").map(Value::take) {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(params)) => params,
            Some(_) => {
                reply?.error(BAD_PARAMS, "Invalid params: must be an object");
                return None;
            }
        };
        Some(Message {
            method,
            params,
            reply,
        })
    }
}

/// Calls `each` for every line that is not blank, until the input ends.
pub(crate) fn lines(input: impl Read, mut each: impl FnMut(&[u8])) {
    let mut input = BufReader::new(input);
    let mut line = Vec::new();
    while input.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
        if !line.trim_ascii().is_empty() {
            each(&line);
        }
        line.clear();
    }
}

/// Reads messages until the input ends. A broken line gets an error and nothing else happens.
pub(crate) fn messages(input: impl Read, out: Out, mut each: impl FnMut(Message)) {
    lines(input, |line| {
        let to = To::Line(out.clone());
        match serde_json::from_slice(line) {
            Ok(Value::Array(list)) if !list.is_empty() => {
                let batch = To::Batch(Arc::new(Batch {
                    out: out.clone(),
                    answers: Mutex::default(),
                }));
                for v in list {
                    Message::of(v, batch.clone())
                        .into_iter()
                        .for_each(&mut each);
                }
            }
            Ok(v) => Message::of(v, to).into_iter().for_each(&mut each),
            Err(_) => {
                let id = Value::Null;
                Reply { id, to }.error(PARSE, "Not JSON");
            }
        }
    });
}

/// Whether nobody waits for the answer to a request any more.
#[derive(Clone, Default)]
pub struct Cancelled {
    set: Arc<AtomicBool>,
    /// The other side is gone, and with it soon the process.
    gone: Arc<AtomicBool>,
    /// The requests that come after this one.
    behind: Arc<AtomicUsize>,
}
impl Cancelled {
    pub fn get(&self) -> bool {
        self.set.load(Relaxed)
    }
    pub fn set(&self) {
        self.set.store(true, Relaxed);
    }
    /// Whether the answer is of no more use: it is cancelled, or nobody is there to get it.
    pub fn is_over(&self) -> bool {
        self.get() || self.gone.load(Relaxed)
    }
    /// Whether one that only waits is to make way: it is over, or another request waits behind.
    pub fn hurries(&self) -> bool {
        self.is_over() || self.behind.load(Relaxed) > 0
    }
}

/// A verb with its arguments, still to be checked.
pub struct Request {
    pub verb: Verb,
    pub params: Value,
    pub cancelled: Cancelled,
    pub came: Instant,
    reply: Reply,
}
impl Request {
    pub fn answer(self, result: Value) {
        self.reply.result(result);
    }
    /// The answer to one that stopped because it was cancelled.
    pub fn give_up(self) {
        self.reply.error(CANCELLED, "Request cancelled");
    }
}

#[derive(Default)]
struct Queue {
    requests: VecDeque<Request>,
    /// Those that the caller took and still has.
    begun: Vec<(Value, Weak<AtomicBool>)>,
    ended: bool,
    /// [`Cancelled::gone`] of them all.
    gone: Arc<AtomicBool>,
    /// The length of `requests`, for [`Cancelled::hurries`].
    length: Arc<AtomicUsize>,
}
impl Queue {
    fn count(&self) {
        self.length.store(self.requests.len(), Relaxed);
    }
    fn take(&mut self, place: usize) -> Option<Request> {
        let request = self.requests.remove(place)?;
        self.count();
        self.begun.retain(|(_, set)| set.strong_count() > 0);
        let set = Arc::downgrade(&request.cancelled.set);
        self.begun.push((request.reply.id.clone(), set));
        Some(request)
    }
}
/// The requests in their order. Waits for the next one until the input has ended.
pub struct Requests(Arc<(Mutex<Queue>, Condvar)>);
impl Iterator for Requests {
    type Item = Request;
    fn next(&mut self) -> Option<Request> {
        let (queue, news) = &*self.0;
        let wait = |queue: &mut Queue| queue.requests.is_empty() && !queue.ended;
        let mut queue = news.wait_while(queue.lock().unwrap(), wait).unwrap();
        queue.take(0)
    }
}

impl Requests {
    /// The next request that came before `end`, however late it is now, or comes until then.
    pub fn next_before(&mut self, end: Instant) -> Option<Request> {
        let (queue, news) = &*self.0;
        let wait = |queue: &mut Queue| queue.requests.is_empty() && !queue.ended;
        let queue = queue.lock().unwrap();
        let left = end.saturating_duration_since(Instant::now());
        let (queue, _) = news.wait_timeout_while(queue, left, wait).unwrap();
        let some = queue.requests.front().is_some_and(|r| r.came < end);
        drop(queue);
        some.then(|| self.next()).flatten()
    }

    /// The one that `choose` picks of those that are there, by its place. While it chooses nobody
    /// else gets one, so that each request is either run or given up, and never both.
    pub fn pick(
        &self,
        choose: impl FnOnce(&VecDeque<Request>) -> Option<usize>,
    ) -> Option<Request> {
        let mut queue = self.0 .0.lock().unwrap();
        let place = choose(&queue.requests)?;
        queue.take(place)
    }

    /// Whether the input has ended and there is nothing left of it.
    pub fn are_over(&self) -> bool {
        let queue = self.0 .0.lock().unwrap();
        queue.ended && queue.requests.is_empty()
    }
}

/// Reads requests on another thread, so that the caller can run them on its own. A request that
/// is cancelled before the caller takes it gets an error for an answer; later it is only marked as
/// [`Cancelled`], for an edit cannot be stopped halfway.
///
/// With `until`, the process also ends that long after its input, even in the middle of a
/// request: the other side is gone. Call this before anything slow for that to hold.
pub fn listen(
    input: impl Read + Send + 'static,
    output: impl Write + Send + 'static,
    until: Option<Duration>,
) -> Requests {
    listen_with(input, output, until, || ())
}

/// [`listen`] for a caller that does not wait: `wake` tells it of each request and of the end.
pub fn listen_with(
    input: impl Read + Send + 'static,
    output: impl Write + Send + 'static,
    until: Option<Duration>,
    wake: impl Fn() + Send + 'static,
) -> Requests {
    let shared = Arc::<(Mutex<Queue>, Condvar)>::default();
    let requests = Requests(shared.clone());
    std::thread::spawn(move || {
        let (queue, news) = &*shared;
        messages(input, Out::new(output), |m| {
            let Some(reply) = m.reply else {
                if m.method == CANCEL {
                    let mut queue = queue.lock().unwrap();
                    let id = m.params.get("requestId");
                    let place = queue.requests.iter().position(|r| Some(&r.reply.id) == id);
                    let request = place.and_then(|i| queue.requests.remove(i));
                    queue.count();
                    let begun = queue.begun.iter().filter(|(begun, _)| Some(begun) == id);
                    for set in begun.filter_map(|(_, set)| set.upgrade()) {
                        set.store(true, Relaxed);
                    }
                    drop(queue);
                    if let Some(request) = request {
                        request.give_up();
                    }
                }
                return;
            };
            let Some(verb) = Verb::of(&m.method) else {
                return reply.error(NO_METHOD, format!("Method not found: {}", m.method));
            };
            let params = m.params.into();
            let mut queue = queue.lock().unwrap();
            let cancelled = Cancelled {
                gone: queue.gone.clone(),
                behind: queue.length.clone(),
                ..Cancelled::default()
            };
            queue.requests.push_back(Request {
                verb,
                params,
                cancelled,
                reply,
                came: Instant::now(),
            });
            queue.count();
            drop(queue);
            news.notify_one();
            wake();
        });
        let mut last = queue.lock().unwrap();
        last.ended = true;
        last.gone.store(until.is_some(), Relaxed);
        drop(last);
        news.notify_one();
        wake();
        if let Some(until) = until {
            std::thread::sleep(until);
            std::process::exit(3);
        }
    });
    requests
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn soon(what: impl Fn() -> bool) -> bool {
        let start = Instant::now();
        while !what() && start.elapsed() < Duration::from_secs(5) {
            std::thread::yield_now();
        }
        what()
    }

    /// A request that only waits makes way for the next one, and every one for the end of the
    /// process.
    #[test]
    fn a_request_hurries_when_there_is_no_reason_to_wait() {
        let line = |id| json!({ "jsonrpc": "2.0", "id": id, "method": "job" }).to_string();
        let input = || Cursor::new([line(1), line(2), String::new()].join("\n"));
        for (until, over) in [(None, false), (Some(Duration::from_secs(3600)), true)] {
            let mut requests = listen(input(), std::io::sink(), until);
            let first = requests.next().unwrap();
            assert!(soon(|| first.cancelled.hurries()));
            let ended = || requests.0 .0.lock().unwrap().ended;
            assert!(soon(ended));
            assert_eq!(first.cancelled.is_over(), over);
            let second = requests.next().unwrap();
            assert!(!second.cancelled.get());
            let second = &second.cancelled;
            assert_eq!((second.is_over(), second.hurries()), (over, over));
        }
    }
}
