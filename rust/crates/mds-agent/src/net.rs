//! JSON lines over loopback TCP. Both sides prove that they hold the window's token before either
//! acts; the token itself is never sent. Each proof covers the nonces of both sides, so neither
//! direction of a recorded connection is worth anything in another one.
//!
//! ```text
//! client → {"mds":1,"nonce":"<64 hex>"}
//! server → {"mds":1,"nonce":"<64 hex>","proof":"<HMAC(token, "server" ‖ client nonce ‖ server nonce)>"}
//! client → {"proof":"<HMAC(token, "client" ‖ client nonce ‖ server nonce)>"}
//! server → {"ready":true} or {"error":"BUSY"}
//! ```

use crate::error::Code;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{self, Error, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// From the accept to the client's proof, in total.
pub const HANDSHAKE: Duration = Duration::from_secs(2);
const HANDSHAKE_LINE: usize = 256;
pub const REQUEST_LINE: usize = 4 << 20;
pub const CLIENTS: usize = 8;
/// Connections that have not proved anything. Apart from `CLIENTS`, so they cannot use those up.
pub const STRANGERS: usize = 32;
/// A client that does not read its replies is dropped after this.
const SEND: Duration = Duration::from_secs(30);

/// The secret of one window. Without `Debug`, so that it does not end up in a log.
#[derive(Clone, Copy)]
pub struct Token(pub(crate) [u8; 32]);
impl Token {
    pub fn new() -> io::Result<Self> {
        random().map(Self)
    }
}

pub(crate) fn random() -> io::Result<[u8; 32]> {
    let mut b = [0; 32];
    getrandom::fill(&mut b).map_err(|e| Error::other(e.to_string()))?;
    Ok(b)
}

/// HMAC-SHA-256 (RFC 2104) with a key of one digest.
fn hmac(key: &Token, parts: &[&[u8]]) -> [u8; 32] {
    let pad = |x: u8| {
        let mut block = [x; 64];
        block.iter_mut().zip(key.0).for_each(|(b, k)| *b ^= k);
        Sha256::new().chain_update(block)
    };
    let inner = parts
        .iter()
        .fold(pad(0x36), |h, p| h.chain_update(p))
        .finalize();
    pad(0x5c).chain_update(inner).finalize().into()
}

pub(crate) fn hex(b: &[u8; 32]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn unhex(v: &Value) -> Option<[u8; 32]> {
    let s = v
        .as_str()
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some(std::array::from_fn(|i| {
        u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()
    }))
}

/// In constant time.
fn same(a: &[u8; 32], b: &[u8; 32]) -> bool {
    std::hint::black_box(a.iter().zip(b).fold(0, |d, (a, b)| d | (a ^ b))) == 0
}

fn bad(what: &str) -> Error {
    Error::new(ErrorKind::InvalidData, what)
}

/// Unix reports a socket's timeout as `WouldBlock`, Windows as `TimedOut`.
fn timeout(e: Error) -> Error {
    match e.kind() {
        ErrorKind::WouldBlock => ErrorKind::TimedOut.into(),
        _ => e,
    }
}

/// One side of a connection.
struct Lines {
    stream: TcpStream,
    buffer: Vec<u8>,
}
impl Lines {
    fn new(stream: TcpStream) -> io::Result<Self> {
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(SEND))?;
        Ok(Self {
            stream,
            buffer: Vec::new(),
        })
    }

    /// The next complete line; `None` at the end of the stream. A last line without `\n` was cut
    /// off, so it is dropped and never run.
    fn read(&mut self, limit: usize, deadline: Option<Instant>) -> io::Result<Option<String>> {
        let mut seen = 0;
        let mut chunk = [0; 16 << 10];
        loop {
            if let Some(n) = self.buffer[seen..].iter().position(|b| *b == b'\n') {
                let rest = self.buffer.split_off(seen + n + 1);
                let mut line = std::mem::replace(&mut self.buffer, rest);
                line.pop();
                if line.len() > limit {
                    return Err(bad("line too long"));
                }
                return String::from_utf8(line)
                    .map(Some)
                    .map_err(|_| bad("not UTF-8"));
            }
            seen = self.buffer.len();
            if seen > limit {
                return Err(bad("line too long"));
            }
            let left = deadline.map(|d| d.saturating_duration_since(Instant::now()));
            if left == Some(Duration::ZERO) {
                return Err(ErrorKind::TimedOut.into());
            }
            self.stream.set_read_timeout(left)?;
            let room = chunk.len().min(limit + 1 - seen);
            match self.stream.read(&mut chunk[..room]) {
                Ok(0) => return Ok(None),
                Ok(n) => self.buffer.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(timeout(e)),
            }
        }
    }

    fn handshake_line(&mut self, deadline: Instant) -> io::Result<Value> {
        let line = self
            .read(HANDSHAKE_LINE, Some(deadline))?
            .ok_or(ErrorKind::UnexpectedEof)?;
        serde_json::from_str(&line).map_err(|_| bad("not JSON"))
    }

    /// Sends nothing if `line` is more than one: every later reply would answer the wrong request.
    fn write(&mut self, mut line: String) -> io::Result<()> {
        if line.contains('\n') {
            return Err(Error::new(ErrorKind::InvalidInput, "a line break inside"));
        }
        // One write, so that the line and its end leave in the same segment.
        line.push('\n');
        self.stream.write_all(line.as_bytes()).map_err(timeout)
    }
}

fn admit(lines: &mut Lines, token: &Token) -> io::Result<()> {
    let deadline = Instant::now() + HANDSHAKE;
    let hello = lines.handshake_line(deadline)?;
    if hello["mds"] != 1 {
        return Err(bad("not a client"));
    }
    let theirs = unhex(&hello["nonce"]).ok_or_else(|| bad("no nonce"))?;
    let ours = random()?;
    let proof = hmac(token, &[b"server", &theirs, &ours]);
    lines.write(json!({ "mds": 1, "nonce": hex(&ours), "proof": hex(&proof) }).to_string())?;
    let expected = hmac(token, &[b"client", &theirs, &ours]);
    match unhex(&lines.handshake_line(deadline)?["proof"]) {
        Some(answer) if same(&answer, &expected) => Ok(()),
        _ => Err(bad("wrong proof")),
    }
}

/// A counted place, given back on drop.
struct Place(Arc<AtomicUsize>);
impl Place {
    fn take(count: &Arc<AtomicUsize>, limit: usize) -> Option<Self> {
        count
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < limit).then_some(n + 1)
            })
            .ok()?;
        Some(Self(count.clone()))
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Listens on a free loopback port, returns it, and answers each request line with `answer`'s
/// line. A line break in that ends the connection. The threads live as long as the process.
pub fn serve(
    token: Token,
    answer: impl Fn(String) -> String + Send + Sync + 'static,
) -> io::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let answer = Arc::new(answer);
    let (strangers, clients) = (Arc::default(), Arc::<AtomicUsize>::default());
    std::thread::Builder::new()
        .name("agent-accept".into())
        .spawn(move || loop {
            let Ok((stream, _)) = listener.accept() else {
                // Out of descriptors, for example: wait instead of spinning.
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            let Some(stranger) = Place::take(&strangers, STRANGERS) else {
                continue;
            };
            let (answer, clients) = (answer.clone(), clients.clone());
            let _ = std::thread::Builder::new()
                .name("agent-client".into())
                .spawn(move || -> io::Result<()> {
                    let mut lines = Lines::new(stream)?;
                    admit(&mut lines, &token)?;
                    drop(stranger);
                    let Some(_client) = Place::take(&clients, CLIENTS) else {
                        return lines.write(json!({ "error": Code::Busy.text() }).to_string());
                    };
                    lines.write(json!({ "ready": true }).to_string())?;
                    while let Some(request) = lines.read(REQUEST_LINE, None)? {
                        lines.write(answer(request))?;
                    }
                    Ok(())
                });
        })?;
    Ok(port)
}

pub struct Client(Lines);
impl Client {
    /// `ResourceBusy` when the window already has all the clients it takes.
    pub fn connect(port: u16, token: &Token) -> io::Result<Self> {
        let deadline = Instant::now() + HANDSHAKE;
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let mut lines = Lines::new(TcpStream::connect_timeout(&address, HANDSHAKE)?)?;
        let ours = random()?;
        lines.write(json!({ "mds": 1, "nonce": hex(&ours) }).to_string())?;
        let hello = lines.handshake_line(deadline)?;
        // Before anything else is sent: another program may hold a dead window's port.
        let theirs = unhex(&hello["nonce"])
            .zip(unhex(&hello["proof"]))
            .filter(|(theirs, proof)| same(proof, &hmac(token, &[b"server", &ours, theirs])))
            .ok_or_else(|| bad("another program is on the window's port"))?
            .0;
        let proof = hmac(token, &[b"client", &ours, &theirs]);
        lines.write(json!({ "proof": hex(&proof) }).to_string())?;
        let last = lines.handshake_line(deadline)?;
        if last["ready"] == true {
            Ok(Self(lines))
        } else if last["error"] == Code::Busy.text() {
            Err(ErrorKind::ResourceBusy.into())
        } else {
            Err(bad("unexpected answer to the proof"))
        }
    }

    /// The reply to one line of at most `REQUEST_LINE` bytes. `InvalidInput` for a line break, even
    /// at the end, and `FileTooLarge` mean that nothing was sent and the connection still works.
    pub fn call(&mut self, request: String) -> io::Result<String> {
        if request.len() > REQUEST_LINE {
            return Err(ErrorKind::FileTooLarge.into());
        }
        self.0.write(request)?;
        self.0
            .read(usize::MAX - 1, None)?
            .ok_or_else(|| ErrorKind::UnexpectedEof.into())
    }

    /// The connection itself, for tests of what the server does with broken input.
    #[doc(hidden)]
    pub fn stream(&self) -> &TcpStream {
        &self.0.stream
    }
}

#[test]
fn hmac_matches_rfc_4231_case_2() {
    // Its key "Jefe", padded with zeros as HMAC does for a short key.
    let mut key = [0; 32];
    key[..4].copy_from_slice(b"Jefe");
    assert_eq!(
        hex(&hmac(&Token(key), &[b"what do ya want ", b"for nothing?"])),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
}
