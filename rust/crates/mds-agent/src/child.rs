//! A session in a process of its own, watched by the one that serves the client.
//!
//! Nothing that the child prints can damage the conversation: its stdout and stderr are both one
//! pipe that the parent always empties, and its answers come another way. On Unix that is stdin,
//! a socket that works in both directions. Windows has no such thing to give to a child, which
//! therefore connects back to a port of 127.0.0.1 and proves itself with a secret from its stdin.

use crate::rpc::{self, Verb, CANCEL, GRACE};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long a child may take to end by itself after its last answer.
const LAST_STEPS: Duration = Duration::from_secs(1);

/// The program that is running, for a child of the same version.
pub fn this_program() -> io::Result<PathBuf> {
    // Still this program after an update has replaced the file.
    if cfg!(target_os = "linux") {
        return Ok("/proc/self/exe".into());
    }
    std::env::current_exe()
}

/// In the child: where its answers go. The requests are its stdin. Call this once and before
/// anything reads stdin. Programs that the child starts need a stdin of their own: with a copy
/// of this one they could take requests away.
pub fn answers() -> io::Result<impl Write + Send + 'static> {
    #[cfg(unix)]
    {
        use std::os::fd::AsFd;
        let both = io::stdin().as_fd().try_clone_to_owned()?;
        Ok(std::os::unix::net::UnixStream::from(both))
    }
    #[cfg(windows)]
    {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        door::knock(&line)
    }
}

/// Waits for the child if it has to connect first.
type Connect = Box<dyn FnOnce(Arc<Mutex<Child>>) -> io::Result<Box<dyn Read>> + Send>;
/// What the parent holds of a child.
struct Ends {
    child: Child,
    /// The input of the child ends when this is dropped.
    requests: Box<dyn Write + Send>,
    answers: Connect,
    noise: io::PipeReader,
}

#[cfg(unix)]
fn start(command: Command) -> io::Result<Ends> {
    use std::os::{fd::OwnedFd, unix::net::UnixStream};
    let (ours, theirs) = UnixStream::pair()?;
    ours.set_read_timeout(Some(Duration::from_millis(200)))?;
    let (child, noise) = spawn(command, OwnedFd::from(theirs).into())?;
    /// Dropping one of two handles to a socket does not end anything by itself.
    struct Requests(UnixStream);
    impl Write for Requests {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }
    impl Drop for Requests {
        fn drop(&mut self) {
            let _ = self.0.shutdown(std::net::Shutdown::Write);
        }
    }
    /// Ends with the child, even if a program that the child started has a copy of its socket.
    struct Answers {
        socket: UnixStream,
        child: Arc<Mutex<Child>>,
        ended: bool,
    }
    impl Read for Answers {
        fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
            loop {
                match self.socket.read(bytes) {
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                    done => return done,
                }
                if self.ended {
                    // Nor may a write wait for that program.
                    let _ = self.socket.shutdown(std::net::Shutdown::Both);
                    return Ok(0);
                }
                // The last answer may have come in between, so read once more.
                self.ended = !matches!(self.child.lock().unwrap().try_wait(), Ok(None));
            }
        }
    }
    Ok(Ends {
        child,
        requests: Box::new(Requests(ours.try_clone()?)),
        answers: Box::new(|child| {
            Ok(Box::new(Answers {
                socket: ours,
                child,
                ended: false,
            }))
        }),
        noise,
    })
}

#[cfg(windows)]
fn start(mut command: Command) -> io::Result<Ends> {
    use std::os::windows::process::CommandExt;
    // CREATE_NO_WINDOW: no black window when the client has no console.
    command.creation_flags(0x0800_0000);
    let door = door::Door::open()?;
    let (mut child, noise) = spawn(command, std::process::Stdio::piped())?;
    let mut requests = child.stdin.take().expect("stdin is a pipe");
    requests.write_all(door.invitation().as_bytes())?;
    Ok(Ends {
        child,
        requests: Box::new(requests),
        answers: Box::new(move |child| {
            let alive = || matches!(child.lock().unwrap().try_wait(), Ok(None));
            Ok(Box::new(door.answer(alive)?))
        }),
        noise,
    })
}

fn spawn(mut command: Command, stdin: std::process::Stdio) -> io::Result<(Child, io::PipeReader)> {
    let (noise, theirs) = io::pipe()?;
    let command = command
        .stdin(stdin)
        .stdout(theirs.try_clone()?)
        .stderr(theirs);
    Ok((command.spawn()?, noise))
}

/// How the Windows child gets its connection for answers.
#[cfg(any(windows, test))]
mod door {
    use std::io::{self, ErrorKind, Read, Write};
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::time::Duration;

    pub struct Door {
        port: TcpListener,
        secret: String,
    }
    impl Door {
        pub fn open() -> io::Result<Door> {
            let mut secret = [0; 32];
            getrandom::fill(&mut secret).map_err(|e| io::Error::other(e.to_string()))?;
            Ok(Door {
                port: TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?,
                secret: secret.iter().map(|b| format!("{b:02x}")).collect(),
            })
        }
        /// The first line of the child's stdin, which nobody else can read.
        pub fn invitation(&self) -> String {
            let port = self.port.local_addr().map_or(0, |a| a.port());
            format!("{port} {}\n", self.secret)
        }
        /// Takes the first connection that knows the secret, as long as the child is `alive`.
        pub fn answer(self, mut alive: impl FnMut() -> bool) -> io::Result<TcpStream> {
            self.port.set_nonblocking(true)?;
            while alive() {
                match self.port.accept() {
                    Ok((guest, _)) => {
                        if self.knows(&guest).unwrap_or(false) {
                            guest.set_read_timeout(None)?;
                            return Ok(guest);
                        }
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    // A guest that left before it was let in.
                    Err(_) => {}
                }
            }
            Err(ErrorKind::ConnectionAborted.into())
        }
        fn knows(&self, guest: &TcpStream) -> io::Result<bool> {
            // Windows hands the listener's mode on to the connection.
            guest.set_nonblocking(false)?;
            guest.set_read_timeout(Some(Duration::from_millis(500)))?;
            let mut said = vec![0; self.secret.len()];
            let mut guest = guest;
            guest.read_exact(&mut said)?;
            Ok(said == self.secret.as_bytes())
        }
    }

    /// In the child, with the first line of its stdin.
    pub fn knock(invitation: &str) -> io::Result<TcpStream> {
        let (port, secret) = invitation
            .trim()
            .split_once(' ')
            .and_then(|(port, secret)| Some((port.parse::<u16>().ok()?, secret)))
            .ok_or(ErrorKind::InvalidInput)?;
        let mut to = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
        to.set_nodelay(true)?;
        to.write_all(secret.as_bytes())?;
        Ok(to)
    }

    #[test]
    fn only_the_child_gets_in() {
        let door = Door::open().unwrap();
        let line = door.invitation();
        let (port, secret) = line.trim().split_once(' ').unwrap();
        assert_eq!(secret.len(), 64);
        let guest = || TcpStream::connect((Ipv4Addr::LOCALHOST, port.parse::<u16>().unwrap()));
        let _silent = guest().unwrap();
        let mut wrong = guest().unwrap();
        wrong.write_all(&[b'0'; 64]).unwrap();
        drop(guest().unwrap());
        let mut child = knock(&line).unwrap();
        let taken = door.answer(|| true).unwrap();
        child.write_all(b"hello\n").unwrap();
        drop(child);
        let said = io::read_to_string(taken).unwrap();
        assert_eq!(said, "hello\n");
        // The stranger is turned away without a word.
        let mut told = Vec::new();
        let _ = wrong.read_to_end(&mut told);
        assert!(told.is_empty());

        let mut looks = 0;
        let gone = Door::open().unwrap().answer(|| {
            looks += 1;
            looks < 3
        });
        assert!(gone.is_err());
    }
}

/// Copies what the children print to our stderr. What does not fit is lost: a client that never
/// reads our stderr must not stop anything. Nothing else may write to stderr, it would block.
#[derive(Clone)]
pub(crate) struct Log(SyncSender<Vec<u8>>);
impl Log {
    pub(crate) fn new() -> Self {
        let (send, bytes) = sync_channel::<Vec<u8>>(64);
        std::thread::spawn(move || {
            for bytes in bytes {
                let _ = io::stderr().write_all(&bytes);
            }
        });
        Log(send)
    }
    fn follow(&self, mut noise: impl Read) {
        let mut bytes = [0; 8192];
        while let Ok(n @ 1..) = noise.read(&mut bytes) {
            let _ = self.0.try_send(bytes[..n].to_vec());
        }
    }
}

/// Why a call has no answer.
#[derive(Clone, Copy)]
pub(crate) enum Lost {
    /// It was not made: the caller has to open a project first.
    Before,
    /// The child ended before it answered.
    During,
}
type Answer = Box<dyn FnOnce(Result<Value, Lost>) + Send>;
struct Call {
    /// What the caller calls it.
    id: Value,
    /// Whether success gives the session a project that the caller knows.
    opens: bool,
    /// `None` once the caller has cancelled it.
    answer: Option<Answer>,
}
struct State {
    waiting: HashMap<u64, Call>,
    next: u64,
    ended: bool,
    /// Whether a call has had [`Lost`] for an answer.
    told: bool,
    open: bool,
}

pub(crate) struct Session {
    state: Arc<Mutex<State>>,
    lines: Sender<String>,
    child: Arc<Mutex<Child>>,
    gone: Receiver<()>,
}
impl Session {
    /// `open` tells whether the caller may use the project that the session starts with.
    pub(crate) fn start(command: Command, log: &Log, open: bool) -> io::Result<Session> {
        let ends = start(command)?;
        let state = Arc::new(Mutex::new(State {
            waiting: HashMap::new(),
            next: 0,
            ended: false,
            told: false,
            open,
        }));
        let child = Arc::new(Mutex::new(ends.child));
        let (lines, to_write) = channel::<String>();
        let (still_here, gone) = channel();

        let log = log.clone();
        std::thread::spawn(move || log.follow(ends.noise));
        // On its own thread: a child that does not read must not stop `ping`.
        let mut requests = ends.requests;
        std::thread::spawn(move || {
            // A failure means that the child ended, which the thread below notices.
            while let Ok(line) = to_write.recv() {
                let _ = requests.write_all(line.as_bytes());
            }
        });
        let (answers, seen, reaped) = (ends.answers, state.clone(), child.clone());
        std::thread::spawn(move || {
            if let Ok(answers) = answers(reaped.clone()) {
                rpc::lines(answers, |line| take(&seen, line));
            }
            let lost: Vec<_> = {
                let mut state = seen.lock().unwrap();
                state.ended = true;
                let waiting = std::mem::take(&mut state.waiting).into_values();
                let lost: Vec<_> = waiting.filter_map(|call| call.answer).collect();
                state.told = !lost.is_empty();
                lost
            };
            lost.into_iter()
                .for_each(|answer| answer(Err(Lost::During)));
            reap(&reaped, LAST_STEPS);
            drop(still_here);
        });
        Ok(Session {
            state,
            lines,
            child,
            gone,
        })
    }

    /// Whether another session may take its place: this one ended, and the caller knows that its
    /// edits are gone.
    pub(crate) fn is_over(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.ended && state.told
    }

    /// Runs the call, unless it needs a project that the session does not have.
    pub(crate) fn call(
        &self,
        id: Value,
        verb: Verb,
        params: Map<String, Value>,
        opens: bool,
        answer: impl FnOnce(Result<Value, Lost>) + Send + 'static,
    ) {
        let mut state = self.state.lock().unwrap();
        if state.ended || !(state.open || opens) {
            state.told = true;
            drop(state);
            return answer(Err(Lost::Before));
        }
        state.next += 1;
        let number = state.next;
        let answer: Option<Answer> = Some(Box::new(answer));
        state.waiting.insert(number, Call { id, opens, answer });
        let call =
            json!({ "jsonrpc": "2.0", "id": number, "method": verb.name(), "params": params });
        // Under the lock, so that the requests keep their order.
        let _ = self.lines.send(format!("{call}\n"));
    }

    /// The call gets no answer any more. The child leaves it out if it has not begun, and is ended
    /// if it goes on with it for longer than `patience`: no other call would have an answer.
    pub(crate) fn cancel(&self, id: &Value, patience: Duration) {
        let mut state = self.state.lock().unwrap();
        let mut calls = state.waiting.iter_mut();
        let Some((number, call)) = calls.find(|(_, call)| call.id == *id) else {
            return;
        };
        let cancel =
            json!({ "jsonrpc": "2.0", "method": CANCEL, "params": { "requestId": number } });
        let _ = self.lines.send(format!("{cancel}\n"));
        let answer = call.answer.take();
        let (number, waits, child) = (*number, Arc::downgrade(&self.state), self.child.clone());
        std::thread::spawn(move || {
            std::thread::sleep(patience);
            let stuck = |state: Arc<Mutex<State>>| {
                let state = state.lock().unwrap();
                state.waiting.contains_key(&number)
            };
            if waits.upgrade().is_some_and(stuck) {
                // The thread that waits for the answers tells the callers.
                let _ = child.lock().unwrap().kill();
            }
        });
        // It may be the last of a list, whose answers leave now. That can block.
        drop(state);
        drop(answer);
    }

    /// Lets the child finish what it has for a while, then ends it.
    pub(crate) fn close(self) {
        drop(self.lines);
        let _ = self.gone.recv_timeout(GRACE + 2 * LAST_STEPS);
        reap(&self.child, Duration::ZERO);
        // The calls that it leaves behind still get their answer.
        let _ = self.gone.recv_timeout(LAST_STEPS);
    }
}

fn take(state: &Mutex<State>, line: &[u8]) {
    let Ok(mut message) = serde_json::from_slice::<Value>(line) else {
        return;
    };
    let mut state = state.lock().unwrap();
    let Some(call) = message["id"]
        .as_u64()
        .and_then(|id| state.waiting.remove(&id))
    else {
        return;
    };
    let result = message["result"].take();
    // Only now: a project that failed to open must not make the empty scene behind it writable.
    state.open |= call.opens && result["ok"] == true;
    drop(state);
    if let Some(answer) = call.answer {
        answer(Ok(result));
    }
}

/// Waits for the child, but not for longer than `patience`.
fn reap(child: &Mutex<Child>, patience: Duration) {
    let nap = Duration::from_millis(5);
    for _ in 0..patience.as_millis() / nap.as_millis() {
        if !matches!(child.lock().unwrap().try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(nap);
    }
    let mut child = child.lock().unwrap();
    let _ = child.kill();
    let _ = child.wait();
}
