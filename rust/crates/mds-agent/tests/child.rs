//! What happens around the process of the session: noise, death, and a client that is gone.

#[path = "fake/client.rs"]
mod client;

use client::{said, Client};
use serde_json::{json, Value};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn step(op: Value) -> Value {
    json!({ "ops": [op] })
}
fn code(answer: &Value) -> &str {
    answer["errors"][0]["code"].as_str().unwrap_or("none")
}
fn kill(pid: &Value) {
    let pid = pid.to_string();
    let done = if cfg!(windows) {
        Command::new("taskkill").args(["/F", "/PID", &pid]).output()
    } else {
        Command::new("kill").args(["-9", &pid]).output()
    };
    assert!(done.unwrap().status.success());
}
fn lives(pid: &Value) -> bool {
    let pid = pid.to_string();
    if cfg!(windows) {
        let found = Command::new("tasklist")
            .args(["/NH", "/FI", &format!("PID eq {pid}")])
            .output();
        return String::from_utf8_lossy(&found.unwrap().stdout).contains(&pid);
    }
    Command::new("kill")
        .args(["-0", &pid])
        .output()
        .unwrap()
        .status
        .success()
}
/// How long the process still lived.
fn ends_within(pid: &Value, limit: Duration) -> Duration {
    let begun = Instant::now();
    while lives(pid) {
        assert!(begun.elapsed() < limit, "{pid} still lives after {limit:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
    begun.elapsed()
}

#[test]
fn output_of_the_session_never_reaches_the_client() {
    let mut c = Client::start(&["mcp"], Stdio::null());
    for i in 0..20 {
        // An answer of 200 KB right behind the noise, and more noise behind that.
        let noisy =
            json!({ "ops": [{ "op": "test.noise" }, { "op": "test.big", "bytes": 200_000 }] });
        let answer = c.call("mmd_edit", noisy);
        assert_eq!(answer["ok"], true, "{i}");
        assert_eq!(answer["results"][1].as_str().unwrap().len(), 199_998);
    }
}

#[test]
fn nobody_has_to_read_the_stderr_of_the_server() {
    let mut c = Client::start(&["mcp"], Stdio::piped());
    let begun = Instant::now();
    for i in 0..100 {
        let noisy =
            json!({ "ops": [{ "op": "test.big", "bytes": 200_000 }, { "op": "test.noise" }] });
        let answer = c.call("mmd_edit", noisy);
        assert_eq!(
            answer["results"][0].as_str().map(str::len),
            Some(199_998),
            "{i}"
        );
    }
    println!("100 answers of 200 KB: {:?}", begun.elapsed());
    // The pipe that nobody reads does not keep the process alive either.
    let stderr = c.server.stderr.take();
    let (_, status) = c.finish();
    assert!(status.success());
    drop(stderr);
}

#[test]
fn what_the_session_prints_reaches_the_stderr_of_the_server() {
    let mut c = Client::start(&["mcp"], Stdio::piped());
    let answer = c.call("mmd_edit", step(json!({ "op": "test.panic" })));
    assert_eq!(code(&answer), "SESSION_LOST");
    c.wait_for_print("asked to");
}

#[test]
fn a_lost_session_stays_lost_until_a_project_is_open() {
    let mut c = Client::start(&["mcp", "--project", "/a/first.pmm"], Stdio::null());
    c.call("mmd_edit", step(json!({ "op": "keys.set" })));
    let before = c.call("mmd_read", json!({}));
    assert_eq!(
        (&before["path"], &before["edits"]),
        (&json!("/a/first.pmm"), &json!(1))
    );

    kill(&before["pid"]);
    let save = || step(json!({ "op": "project.save", "path": "/a/first.pmm", "overwrite": true }));
    let open = |path: &str| step(json!({ "op": "project.open", "path": path }));
    let mut rehearsed = open("/a/b.pmm");
    rehearsed["dry_run"] = true.into();
    let mut mixed = open("/a/b.pmm");
    mixed["ops"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "op": "keys.set" }));
    // The first call may be on its way when the process ends. All others are refused.
    for (tool, args) in [
        ("mmd_read", json!({})),
        ("mmd_edit", step(json!({ "op": "keys.set" }))),
        ("mmd_export", save()),
        ("mmd_render", json!({})),
        ("mmd_job", json!({})),
        ("mmd_help", json!({})),
        ("mmd_edit", rehearsed),
        ("mmd_edit", mixed),
    ] {
        let answer = c.call(tool, args);
        assert_eq!(code(&answer), "SESSION_LOST", "{tool}: {answer}");
        assert_eq!(answer["errors"][0]["retry"], "read_then_retry");
        assert_eq!(c.ask("ping", json!({})), json!({ "result": {} }));
    }
    // A project that does not open leaves an empty scene. Saving that would destroy the file.
    assert_eq!(code(&c.call("mmd_edit", open("/a/missing"))), "FILE");
    assert_eq!(code(&c.call("mmd_export", save())), "SESSION_LOST");
    assert_eq!(code(&c.call("mmd_read", json!({}))), "SESSION_LOST");
    // Neither does a save that is sent together with the open.
    for (id, tool, args) in [
        (900, "mmd_edit", open("/a/missing")),
        (901, "mmd_export", save()),
    ] {
        c.send(json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": args } }));
    }
    let mut both = [c.receive(), c.receive()];
    both.sort_by_key(|a| a["id"].as_u64());
    assert_eq!(
        both.map(|a| code(&said(&a["result"])).to_string()),
        ["FILE", "SESSION_LOST"]
    );

    let opened = c.call("mmd_edit", open("/a/second.pmm"));
    assert_eq!(
        (&opened["ok"], &opened["path"]),
        (&json!(true), &json!("/a/second.pmm"))
    );
    let after = c.call("mmd_read", json!({}));
    assert_eq!(
        (&after["path"], &after["edits"]),
        (&json!("/a/second.pmm"), &json!(0))
    );
    assert_ne!(after["pid"], before["pid"]);
    assert_eq!(c.call("mmd_export", save())["ok"], true);
    // It can happen again. An open that comes next must not hide that edits are gone.
    kill(&after["pid"]);
    ends_within(&after["pid"], Duration::from_secs(5));
    assert_eq!(code(&c.call("mmd_edit", open("/a/b.pmm"))), "SESSION_LOST");
    // A new scene is as good as a project.
    assert_eq!(
        c.call("mmd_edit", step(json!({ "op": "project.new" })))["ok"],
        true
    );
    assert_eq!(c.call("mmd_read", json!({}))["path"], Value::Null);
}

#[test]
fn a_project_that_ends_the_session_does_not_end_the_next_one() {
    let mut c = Client::start(&["mcp", "--project", "/a/broken.pmm"], Stdio::null());
    assert_eq!(code(&c.call("mmd_read", json!({}))), "SESSION_LOST");
    let open = json!({ "op": "project.open", "path": "/a/b.pmm" });
    // The first one may still meet the process that is about to end.
    let first = c.call("mmd_edit", step(open.clone()));
    if first["ok"] != true {
        assert_eq!(c.call("mmd_edit", step(open))["ok"], true, "{first}");
    }
}

#[test]
fn calls_under_way_learn_that_the_session_ended() {
    let mut c = Client::start(&["mcp"], Stdio::null());
    let pid = c.call("mmd_read", json!({}))["pid"].clone();
    for id in ["a", "b"] {
        let sleep = step(json!({ "op": "test.sleep", "ms": 60_000 }));
        c.send(json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": "mmd_edit", "arguments": sleep } }));
    }
    // A session that is busy does not delay this.
    let begun = Instant::now();
    assert_eq!(c.ask("ping", json!({}))["result"], json!({}));
    assert!(
        begun.elapsed() < Duration::from_secs(1),
        "{:?}",
        begun.elapsed()
    );
    kill(&pid);
    let mut ids = Vec::new();
    for _ in 0..2 {
        let answer = c.receive();
        assert_eq!(code(&said(&answer["result"])), "SESSION_LOST");
        ids.push(answer["id"].as_str().unwrap().to_string());
    }
    ids.sort();
    assert_eq!(ids, ["a", "b"]);
    for end in ["test.abort", "test.panic"] {
        assert_eq!(
            c.call("mmd_edit", step(json!({ "op": "project.new" })))["ok"],
            true
        );
        assert_eq!(
            code(&c.call("mmd_edit", step(json!({ "op": end })))),
            "SESSION_LOST"
        );
    }
}

#[test]
fn a_loss_that_only_a_cancelled_call_met_is_still_told() {
    let mut c = Client::start(&["mcp"], Stdio::piped());
    let edit = json!({ "op": "keys.set" });
    let pid = c.call("mmd_edit", step(edit))["pid"].clone();
    let sleep = step(json!({ "op": "test.sleep", "ms": 60_000 }));
    c.send_call("x", "mmd_edit", sleep);
    // Cancelled any earlier, the call would not begin and nothing would be waiting.
    c.wait_for_print("asleep");
    c.cancel("x");
    assert_eq!(c.ask("ping", json!({}))["result"], json!({}));
    kill(&pid);
    ends_within(&pid, Duration::from_secs(5));
    let open = || step(json!({ "op": "project.open", "path": "/a/b.pmm" }));
    assert_eq!(code(&c.call("mmd_edit", open())), "SESSION_LOST");
    assert_eq!(c.call("mmd_edit", open())["ok"], true);
}

/// Only a call that nobody waits for any more ends the session, however long another takes.
#[test]
fn a_session_that_goes_on_with_a_cancelled_call_is_ended() {
    let mut c = Client::start(&["mcp", "--patience-ms", "700"], Stdio::piped());
    let sleep = |ms: u64| step(json!({ "op": "test.sleep", "ms": ms }));
    let edit = json!({ "op": "keys.set" });
    let pid = c.call("mmd_edit", step(edit))["pid"].clone();
    // Slow, with a cancelled call behind it that never begins.
    c.send_call("slow", "mmd_edit", sleep(2_000));
    c.send_call("behind", "mmd_edit", sleep(60_000));
    c.cancel("behind");
    assert_eq!(said(&c.receive()["result"])["ok"], true);
    // Cancelled, and over in time.
    c.send_call("quick", "mmd_edit", sleep(300));
    std::thread::sleep(Duration::from_millis(100));
    c.cancel("quick");
    std::thread::sleep(Duration::from_secs(1));
    let after = c.call("mmd_read", json!({}));
    assert_eq!((&after["pid"], &after["edits"]), (&pid, &json!(1)));

    // One that would go on for longer, but stops where it can.
    let naps = vec![json!({ "op": "test.sleep", "ms": 300 }); 20];
    c.send_call("long", "mmd_export", json!({ "ops": naps }));
    std::thread::sleep(Duration::from_millis(100));
    c.cancel("long");
    std::thread::sleep(Duration::from_secs(1));
    let after = c.call("mmd_read", json!({}));
    assert_eq!((&after["pid"], &after["edits"]), (&pid, &json!(1)));

    c.send_call("stuck", "mmd_edit", sleep(60_000));
    // Earlier, shorter calls have also printed "asleep".
    c.wait_for_print("asleep 60000 ms");
    c.cancel("stuck");
    let begun = Instant::now();
    assert_eq!(code(&c.call("mmd_read", json!({}))), "SESSION_LOST");
    let took = begun.elapsed();
    assert!(took > Duration::from_millis(500), "{took:?}");
    assert!(took < Duration::from_secs(5), "{took:?}");
    ends_within(&pid, Duration::from_secs(5));
    let new = step(json!({ "op": "project.new" }));
    assert_eq!(c.call("mmd_edit", new)["ok"], true);
}

#[test]
fn a_program_that_the_session_started_does_not_hide_its_end() {
    let mut c = Client::start(&["mcp"], Stdio::null());
    let started = c.call("mmd_edit", step(json!({ "op": "test.heir" })));
    assert_eq!(started["ok"], true);
    kill(&started["pid"]);
    let begun = Instant::now();
    assert_eq!(code(&c.call("mmd_read", json!({}))), "SESSION_LOST");
    let took = begun.elapsed();
    assert!(took < Duration::from_secs(5), "{took:?}");
    let new = step(json!({ "op": "project.new" }));
    assert_eq!(c.call("mmd_edit", new)["ok"], true);
}

#[test]
fn both_processes_end_with_the_client() {
    for busy in [false, true] {
        let mut c = Client::start(&["mcp"], Stdio::null());
        let session = c.call("mmd_read", json!({}))["pid"].clone();
        if busy {
            let sleep = step(json!({ "op": "test.sleep", "ms": 60_000 }));
            c.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "mmd_edit", "arguments": sleep } }));
        }
        let begun = Instant::now();
        // What the end of the client does to its pipes.
        let (rest, status) = c.finish();
        assert!(status.success());
        assert_eq!(rest.len(), usize::from(busy));
        ends_within(&session, Duration::from_secs(1));
        println!("busy {busy}: {:?}", begun.elapsed());
        assert!(
            begun.elapsed() < Duration::from_secs(10),
            "{:?}",
            begun.elapsed()
        );
    }
}

#[test]
fn a_session_that_does_not_even_listen_is_ended() {
    let mut c = Client::start(&["mcp", "--stuck"], Stdio::null());
    // More than any pipe holds.
    let big =
        json!({ "name": "mmd_edit", "arguments": step(json!({ "op": "x".repeat(4_000_000) })) });
    c.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": big }));
    assert_eq!(c.ask("ping", json!({}))["result"], json!({}));
    let begun = Instant::now();
    let (rest, status) = c.finish();
    assert!(status.success());
    assert_eq!(code(&said(&rest[0]["result"])), "SESSION_LOST");
    assert!(
        begun.elapsed() < Duration::from_secs(10),
        "{:?}",
        begun.elapsed()
    );
}

#[test]
fn the_session_ends_when_the_server_is_killed() {
    let mut c = Client::start(&["mcp"], Stdio::null());
    let session = c.call("mmd_read", json!({}))["pid"].clone();
    let sleep = step(json!({ "op": "test.sleep", "ms": 60_000 }));
    c.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "mmd_edit", "arguments": sleep } }));
    std::thread::sleep(Duration::from_millis(200));
    c.server.kill().unwrap();
    println!("{:?}", ends_within(&session, Duration::from_secs(10)));
}

#[test]
fn a_session_alone_answers_everything_before_it_ends() {
    let mut c = Client::start(&["api"], Stdio::null());
    c.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "edit", "params": step(json!({ "op": "test.sleep", "ms": 6_000 })) }));
    c.send(json!({ "jsonrpc": "2.0", "id": 2, "method": "read" }));
    c.send(json!({ "jsonrpc": "2.0", "id": 3, "method": "mmd_read" }));
    c.send(json!({ "jsonrpc": "2.0", "id": 4, "method": "read" }));
    c.cancel(4);
    c.raw(b"broken\n");
    let (rest, status) = c.finish();
    assert!(status.success());
    let ids: Vec<_> = rest.iter().map(|a| &a["id"]).collect();
    assert_eq!(
        ids,
        [&json!(3), &json!(4), &Value::Null, &json!(1), &json!(2)]
    );
    assert_eq!(rest[0]["error"]["code"], -32601);
    assert_eq!(rest[1]["error"]["code"], -32800);
    assert_eq!(rest[2]["error"]["code"], -32700);
    assert_eq!(
        (&rest[3]["result"]["ok"], &rest[4]["result"]["ok"]),
        (&json!(true), &json!(true))
    );
}
