//! The attacks on the local connection, none of which may run a request, and the files that lead
//! a client to it.

use mds_agent::endpoint::{running, Published};
use mds_agent::net::{serve, Client, Guest, Token, CLIENTS, HANDSHAKE, REQUEST_LINE, STRANGERS};
use mds_agent::rpc::listen;
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const SLACK: Duration = Duration::from_millis(1500);
/// "At once", as against waiting for the deadline.
const SOON: Duration = Duration::from_millis(500);

/// A server that answers each line with an echo, and how many it has answered.
fn server() -> (u16, Token, Arc<AtomicUsize>) {
    let (token, ran) = (Token::new().unwrap(), Arc::new(AtomicUsize::new(0)));
    let count = ran.clone();
    let listening = serve(token, move |guest: Guest| {
        let (incoming, mut outgoing, _line) = guest.split().unwrap();
        for request in BufReader::new(incoming).lines().map_while(Result::ok) {
            count.fetch_add(1, Ordering::SeqCst);
            let echo = format!("{{\"echo\":{request}}}\n");
            if outgoing.write_all(echo.as_bytes()).is_err() {
                break;
            }
        }
    });
    let listening = listening.unwrap();
    let port = listening.port;
    // For as long as the tests run.
    std::mem::forget(listening);
    (port, token, ran)
}

fn dial(port: u16) -> TcpStream {
    let s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(HANDSHAKE * 3)).unwrap();
    s
}

/// Reads to the end. A reset counts as closed; a timeout means the other side kept the connection.
fn drain(mut s: &TcpStream) -> Vec<u8> {
    let (mut got, mut chunk) = (Vec::new(), [0; 4096]);
    loop {
        match s.read(&mut chunk) {
            Ok(0) => return got,
            Ok(n) => got.extend_from_slice(&chunk[..n]),
            Err(e) => {
                let open = matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut);
                assert!(!open, "still open");
                return got;
            }
        }
    }
}

/// Sends `bytes`, then everything received until the server closes and how long that took.
fn send(port: u16, bytes: &[u8]) -> (Vec<u8>, Duration) {
    let start = Instant::now();
    let mut s = dial(port);
    let _ = s.write_all(bytes);
    (drain(&s), start.elapsed())
}

/// The next line without reading past it.
fn line(mut s: &TcpStream) -> String {
    let mut got = Vec::new();
    while got.last() != Some(&b'\n') {
        let mut byte = [0];
        s.read_exact(&mut byte).unwrap();
        got.push(byte[0]);
    }
    String::from_utf8(got).unwrap()
}

fn hello() -> String {
    format!("{}\n", json!({ "mds": 1, "nonce": "ab".repeat(32) }))
}

/// Everything that a client with one request sent to the server and got from it.
fn record(port: u16, token: &Token) -> (Vec<u8>, Vec<u8>) {
    fn copy(from: TcpStream, mut to: TcpStream) -> Vec<u8> {
        let mut seen = Vec::new();
        for byte in BufReader::new(from).bytes().map_while(Result::ok) {
            seen.push(byte);
            to.write_all(&[byte]).unwrap();
        }
        let _ = to.shutdown(Shutdown::Write);
        seen
    }
    let tap = TcpListener::bind("127.0.0.1:0").unwrap();
    let tapped = tap.local_addr().unwrap().port();
    thread::scope(|s| {
        let traffic = s.spawn(move || {
            let (client, _) = tap.accept().unwrap();
            let server = dial(port);
            let (c, d) = (client.try_clone().unwrap(), server.try_clone().unwrap());
            let up = thread::spawn(move || copy(client, server));
            let down = copy(d, c);
            (up.join().unwrap(), down)
        });
        let mut client = Client::connect(tapped, token).unwrap();
        assert_eq!(client.call("1".into()).unwrap(), "{\"echo\":1}");
        drop(client);
        traffic.join().unwrap()
    })
}

/// A program that is not the window: sends `reply` after the client's first line. Gives what the
/// client sent then, and what became of the client.
fn impostor(token: &Token, reply: &[u8]) -> (Vec<u8>, std::io::Result<Client>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::scope(|s| {
        let after = s.spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(HANDSHAKE * 3)).unwrap();
            line(&s);
            let _ = s.write_all(reply);
            drain(&s)
        });
        let client = Client::connect(port, token);
        // A client that was taken in would now send its request.
        let client = client.map(|mut c| {
            let _ = c.call("\"secret\"".into());
            c
        });
        (after.join().unwrap(), client)
    })
}

#[test]
fn a_recorded_client_does_not_get_in_again() {
    let (port, token, ran) = server();
    let (sent, _) = record(port, &token);
    assert_eq!(sent.iter().filter(|b| **b == b'\n').count(), 3);
    assert_eq!(ran.load(Ordering::SeqCst), 1);
    // The first line gets an answer with a new nonce, the recorded proof and request nothing.
    let first = sent.iter().position(|b| *b == b'\n').unwrap() + 1;
    let mut s = dial(port);
    s.write_all(&sent[..first]).unwrap();
    line(&s);
    let _ = s.write_all(&sent[first..]);
    assert_eq!(drain(&s), b"");
    assert_eq!(ran.load(Ordering::SeqCst), 1);
}

#[test]
fn a_recorded_server_does_not_convince_a_client() {
    let (port, token, _) = server();
    let (_, received) = record(port, &token);
    assert_eq!(received.iter().filter(|b| **b == b'\n').count(), 3);
    let (after, client) = impostor(&token, &received);
    assert_eq!(after, b"", "the client went on");
    assert_eq!(client.err().unwrap().kind(), ErrorKind::InvalidData);
}

#[test]
fn wrong_and_reflected_proofs() {
    let (port, token, ran) = server();
    assert!(Client::connect(port, &Token::new().unwrap()).is_err());

    // A request follows at once, in case the server reads on.
    let attempt = |proof: &dyn Fn(&Value) -> Value| {
        let mut s = dial(port);
        s.write_all(hello().as_bytes()).unwrap();
        let answer = serde_json::from_str(&line(&s)).unwrap();
        let _ = s.write_all(format!("{}\n{{\"id\":1}}\n", proof(&answer)).as_bytes());
        assert_eq!(drain(&s), b"");
    };
    attempt(&|a| json!({ "proof": a["proof"] }));
    attempt(&|a| json!({ "proof": a["nonce"] }));
    attempt(&|_| json!({ "proof": "00".repeat(32) }));
    attempt(&|_| json!({ "proof": "é".repeat(32) }));
    attempt(&|_| json!({}));
    assert_eq!(ran.load(Ordering::SeqCst), 0);
    let mut client = Client::connect(port, &token).unwrap();
    assert_eq!(client.call("1".into()).unwrap(), "{\"echo\":1}");
}

#[test]
fn a_proof_with_one_wrong_digit() {
    let (port, token, ran) = server();
    for from_end in [1, 64] {
        // A real client's proof, changed on its way.
        let tap = TcpListener::bind("127.0.0.1:0").unwrap();
        let tapped = tap.local_addr().unwrap().port();
        let client = thread::spawn(move || Client::connect(tapped, &token).map(drop));
        let (mut c, _) = tap.accept().unwrap();
        let mut s = dial(port);
        s.write_all(line(&c).as_bytes()).unwrap();
        c.write_all(line(&s).as_bytes()).unwrap();
        let mut proof = line(&c).into_bytes();
        let digit = proof.len() - "\"}\n".len() - from_end;
        proof[digit] = if proof[digit] == b'0' { b'1' } else { b'0' };
        let _ = s.write_all(&[&proof[..], b"1\n"].concat());
        assert_eq!(drain(&s), b"", "digit {from_end} from the end");
        drop(c);
        assert!(client.join().unwrap().is_err());
    }
    assert_eq!(ran.load(Ordering::SeqCst), 0);
}

#[test]
fn only_the_loopback_address_listens() {
    let (port, _, _) = server();
    dial(port);
    // Reaches a server that listens on every address. macOS has no such address by default.
    let other = SocketAddr::from(([127, 0, 0, 2], port));
    assert!(TcpStream::connect_timeout(&other, SOON).is_err());
}

#[test]
fn a_client_tells_another_program_nothing() {
    let token = Token::new().unwrap();
    let made_up = json!({ "mds": 1, "nonce": "cd".repeat(32), "proof": "ef".repeat(32) });
    for reply in [
        format!("{made_up}\n"),
        "{\"ready\":true}\n".into(),
        "HTTP/1.1 400 Bad Request\r\n\r\n".into(),
        "x".repeat(1 << 20),
    ] {
        let (after, client) = impostor(&token, reply.as_bytes());
        assert_eq!(after, b"", "{:.40}", reply);
        assert!(client.is_err(), "{:.40}", reply);
    }
    // One that keeps silent does not hold the client.
    let start = Instant::now();
    let (after, client) = impostor(&token, b"");
    assert!(after.is_empty());
    assert_eq!(client.err().unwrap().kind(), ErrorKind::TimedOut);
    assert!(start.elapsed() < HANDSHAKE + SLACK);
}

#[test]
fn http_and_unauthenticated_requests() {
    let (port, _, ran) = server();
    for bytes in [
        "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: https://evil.example\r\n\r\n{\"mds\":1}\n{\"id\":1}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"project.save\"}\n",
        "{\"mds\":1,\"nonce\":\"short\"}\n",
        "[]\n",
        "\n",
    ] {
        let (got, took) = send(port, bytes.as_bytes());
        assert!(got.is_empty(), "{bytes:?} got {got:?}");
        assert!(took < SOON, "{bytes:?} took {took:?}");
    }
    assert!(send(port, b"\xff\xfe\n").0.is_empty());
    assert_eq!(ran.load(Ordering::SeqCst), 0);
}

#[test]
fn oversized_first_line() {
    let (port, _, ran) = server();
    let (got, took) = send(port, &vec![b'{'; 10 << 20]);
    assert!(got.is_empty() && took < SOON, "{took:?}");
    assert_eq!(ran.load(Ordering::SeqCst), 0);
}

#[test]
fn silent_and_slow_strangers() {
    let (port, _, _) = server();
    let (got, took) = send(port, b"");
    assert!(got.is_empty() && took > HANDSHAKE / 2 && took < HANDSHAKE + SLACK);
    // A byte every 100 ms does not extend the time.
    let start = Instant::now();
    let mut s = dial(port);
    while s.write_all(b"{").is_ok() {
        assert!(start.elapsed() < HANDSHAKE + SLACK, "still open");
        thread::sleep(Duration::from_millis(100));
    }
    assert!(start.elapsed() > HANDSHAKE / 2);
    // Nor does a first line that comes late: the proof has only the rest.
    let start = Instant::now();
    let mut s = dial(port);
    let pause = HANDSHAKE * 3 / 4;
    thread::sleep(pause);
    s.write_all(hello().as_bytes()).unwrap();
    line(&s);
    assert_eq!(drain(&s), b"");
    assert!(start.elapsed() < pause + HANDSHAKE);
}

#[test]
fn half_closed_connections() {
    let (port, token, ran) = server();
    let s = dial(port);
    s.shutdown(Shutdown::Write).unwrap();
    let start = Instant::now();
    assert!(drain(&s).is_empty() && start.elapsed() < SOON);

    // A complete request before the close is answered; a cut one is not run.
    let c = Client::connect(port, &token).unwrap();
    c.stream().write_all(b"7\n{\"id\":8").unwrap();
    c.stream().shutdown(Shutdown::Write).unwrap();
    assert_eq!(drain(c.stream()), b"{\"echo\":7}\n");
    assert_eq!(ran.load(Ordering::SeqCst), 1);
}

#[test]
fn eight_clients_in_parallel_and_a_ninth() {
    let (port, token, ran) = server();
    let mut clients: Vec<_> = (0..CLIENTS)
        .map(|_| Client::connect(port, &token).unwrap())
        .collect();
    let ninth = Client::connect(port, &token).err().expect("it got in");
    assert_eq!(ninth.kind(), ErrorKind::ResourceBusy);
    thread::scope(|s| {
        for (i, c) in clients.iter_mut().enumerate() {
            s.spawn(move || {
                for id in i * 1000..(i + 1) * 1000 {
                    let reply = c.call(id.to_string()).unwrap();
                    assert_eq!(reply, format!("{{\"echo\":{id}}}"));
                }
            });
        }
    });
    assert_eq!(ran.load(Ordering::SeqCst), 8000);
    clients.pop();
    let start = Instant::now();
    while Client::connect(port, &token).is_err() {
        assert!(start.elapsed() < SLACK, "the place was not given back");
    }
}

#[test]
fn silent_strangers_do_not_hold_client_places() {
    let (port, token, _) = server();
    let mut client = Client::connect(port, &token).unwrap();
    let some: Vec<_> = (0..STRANGERS / 2).map(|_| dial(port)).collect();
    assert!(Client::connect(port, &token).is_ok());
    let many: Vec<_> = (0..STRANGERS * 4).map(|_| dial(port)).collect();
    assert_eq!(client.call("1".into()).unwrap(), "{\"echo\":1}");
    let start = Instant::now();
    while Client::connect(port, &token).is_err() {
        assert!(start.elapsed() < HANDSHAKE + SLACK, "no way in");
        thread::sleep(Duration::from_millis(20));
    }
    drop((some, many));
}

#[test]
fn one_stranger_too_many_is_cut_at_once() {
    let (port, _, _) = server();
    let silent: Vec<_> = (0..STRANGERS).map(|_| dial(port)).collect();
    let (got, took) = send(port, b"");
    assert!(got.is_empty() && took < SOON, "{took:?}");
    drop(silent);
}

#[test]
fn a_line_break_does_not_shift_the_replies() {
    let (port, token, ran) = server();
    let mut c = Client::connect(port, &token).unwrap();
    for request in ["1\n", "[\n1]"] {
        let refused = c.call(request.into()).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::InvalidInput);
    }
    assert_eq!(c.call("2".into()).unwrap(), "{\"echo\":2}");
    assert_eq!(ran.load(Ordering::SeqCst), 1);
}

#[test]
fn oversized_request_after_the_proof() {
    let (port, token, ran) = server();
    let mut c = Client::connect(port, &token).unwrap();
    let _ = c.stream().write_all(&vec![b'1'; REQUEST_LINE + 2]);
    assert!(c.call("1".into()).is_err());
    assert_eq!(ran.load(Ordering::SeqCst), 0);
    // The client does not send one, and stays connected. The largest allowed one passes.
    let big = format!("\"{}\"", "a".repeat(REQUEST_LINE - 2));
    let mut c = Client::connect(port, &token).unwrap();
    let refused = c.call(format!("{big} ")).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::FileTooLarge);
    assert_eq!(c.call(big).unwrap().len(), REQUEST_LINE + 9);
}

/// An empty place for the files of one test.
struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let name = format!("mds-agent-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).unwrap();
    entries.map(|e| e.unwrap().path()).collect()
}

#[test]
fn a_client_finds_the_running_window_and_the_token_stays_in_its_file() {
    let scratch = Scratch::new("find");
    let folder = scratch.0.join("new/sessions");
    assert!(running(&folder).unwrap().is_empty());

    let (port, token, _) = server();
    let published = Published::new(&folder, port, &token).unwrap();
    let found = running(&folder).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].pid, found[0].port), (std::process::id(), port));
    let (sent, received) = record(found[0].port, &found[0].token);

    let text = files(&folder)
        .into_iter()
        .filter(|f| f.extension().unwrap() == "json")
        .map(|f| fs::read_to_string(f).unwrap())
        .collect::<String>();
    let file: Value = serde_json::from_str(&text).unwrap();
    let secret = file["token"].as_str().unwrap();
    assert_eq!(secret.len(), 64);
    for traffic in [sent, received] {
        assert!(!String::from_utf8(traffic).unwrap().contains(secret));
    }

    drop(published);
    assert!(files(&folder).is_empty() && running(&folder).unwrap().is_empty());
}

#[test]
fn what_a_killed_window_left_is_removed() {
    let scratch = Scratch::new("killed");
    let folder = &scratch.0;
    let (port, token, _) = server();
    let published = Published::new(folder, port, &token).unwrap();
    // Nobody holds this lock any more.
    let text = json!({ "pid": 1, "port": port, "token": "ab".repeat(32) });
    fs::write(folder.join("killed.json"), text.to_string()).unwrap();
    fs::write(folder.join("killed.lock"), "").unwrap();
    fs::write(folder.join("half-removed.json"), text.to_string()).unwrap();
    // Another client that looks at the same moment does not make it look alive.
    let other = fs::File::open(folder.join("killed.lock")).unwrap();
    other.lock_shared().unwrap();
    assert_eq!(running(folder).unwrap().len(), 1);
    drop(other);
    assert_eq!(files(folder).len(), 2, "only the running one's files stay");
    drop(published);
}

#[cfg(unix)]
#[test]
fn only_the_user_can_read_the_files() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let scratch = Scratch::new("private");
    let folder = scratch.0.join("made/sessions");
    let token = Token::new().unwrap();
    let published = Published::new(&folder, 1, &token).unwrap();
    assert_eq!(mode(&folder), 0o700);
    assert_eq!(files(&folder).len(), 2);
    for file in files(&folder) {
        assert_eq!(mode(&file), 0o600);
    }
    drop(published);

    // A folder that others can enter is closed first, by either side.
    let open = || fs::set_permissions(&folder, fs::Permissions::from_mode(0o777)).unwrap();
    open();
    running(&folder).unwrap();
    assert_eq!(mode(&folder), 0o700);
    open();
    drop(Published::new(&folder, 1, &token).unwrap());
    assert_eq!(mode(&folder), 0o700);

    let link = scratch.0.join("link");
    symlink(&folder, &link).unwrap();
    assert!(running(&link).is_err() && Published::new(&link, 1, &token).is_err());
}

/// Both directions apart: requests of many clients at once, and a cut from outside. A client that
/// does not read holds up neither the writer nor the others.
#[test]
fn a_split_connection_works_both_ways_and_can_be_cut() {
    let token = Token::new().unwrap();
    let (send, guests) = std::sync::mpsc::channel();
    let send = std::sync::Mutex::new(send);
    let listening = serve(token, move |guest: Guest| {
        let _ = send.lock().unwrap().send(guest.split().unwrap());
    });
    let listening = listening.unwrap();
    let port = listening.port;
    // A connection that stays open has to fail the test, not hold it.
    let connect = || {
        let client = Client::connect(port, &token).unwrap();
        let limit = Some(Duration::from_secs(30));
        client.stream().set_read_timeout(limit).unwrap();
        client
    };
    let mut c = connect();
    let (incoming, outgoing, cut) = guests.recv().unwrap();
    let mut requests = listen(incoming, outgoing, None);
    let ask = |id| json!({ "jsonrpc": "2.0", "id": id, "method": "job" }).to_string();
    c.stream()
        .write_all(format!("{}\n{}\n{}", ask(1), ask(2), ask(3)).as_bytes())
        .unwrap();
    // The second one first.
    let start = Instant::now();
    let second = loop {
        if let Some(r) = requests.pick(|all| (all.len() > 1).then_some(1)) {
            break r;
        }
        assert!(start.elapsed() < SLACK);
    };
    second.answer(json!("second"));
    requests.next().unwrap().answer(json!("first"));
    let replies = [line(c.stream()), line(c.stream())].map(|l| {
        let v: Value = serde_json::from_str(&l).unwrap();
        (v["id"].clone(), v["result"].clone())
    });
    assert_eq!(
        replies,
        [(json!(2), json!("second")), (json!(1), json!("first"))]
    );
    // The third one was cut off before its line ended.
    c.stream().shutdown(Shutdown::Write).unwrap();
    assert!(requests.next().is_none() && requests.are_over());

    let mute = connect();
    let (_incoming, mut outgoing, line) = guests.recv().unwrap();
    let start = Instant::now();
    outgoing.write_all(&vec![b'x'; 32 << 20]).unwrap();
    assert!(start.elapsed() < SOON && !line.is_sent());
    line.cut();
    let start = Instant::now();
    while !line.is_sent() {
        assert!(start.elapsed() < SLACK);
        thread::yield_now();
    }
    drain(mute.stream());
    cut.cut();
    drain(c.stream());
    assert!(c.call("4".into()).is_err());
}

/// Nobody gets in any more, not even one who knows the token, and those who are in stay.
#[test]
fn a_port_closes_with_its_handle() {
    let token = Token::new().unwrap();
    let echo = |guest: Guest| {
        let (incoming, mut outgoing, _line) = guest.split().unwrap();
        for line in BufReader::new(incoming).lines().map_while(Result::ok) {
            let _ = writeln!(outgoing, "{line}");
        }
    };
    for round in 0..50 {
        let listening = serve(token, echo).unwrap();
        let port = listening.port;
        let mut inside = Client::connect(port, &token).unwrap();
        let start = Instant::now();
        drop(listening);
        assert!(start.elapsed() < SOON);
        // Windows takes its time to refuse.
        if round < 3 {
            assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
        }
        assert_eq!(inside.call("1".into()).unwrap(), "1");
    }
}
