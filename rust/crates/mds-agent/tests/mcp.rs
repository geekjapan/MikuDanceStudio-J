//! What an MCP client sees.

#[path = "fake/client.rs"]
mod client;

use client::{said, Client};
use rmcp::model::{CallToolRequestParams, ClientConfig, ContentBlock, ProtocolVersion};
use rmcp::service::{serve_client_with_lifecycle, ClientLifecycleMode};
use serde_json::{json, Value};
use std::process::Stdio;
use std::time::{Duration, Instant};

fn client() -> Client {
    Client::start(&["mcp"], Stdio::null())
}
const TOOLS: [&str; 6] = [
    "mmd_read",
    "mmd_edit",
    "mmd_render",
    "mmd_export",
    "mmd_job",
    "mmd_help",
];
fn names(tools: &Value) -> Vec<&str> {
    let tools = tools.as_array().unwrap();
    tools.iter().map(|t| t["name"].as_str().unwrap()).collect()
}
/// What Claude Code 2.1.357 and Codex 0.180.0 send with every request.
fn meta() -> Value {
    json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": { "name": "codex-mcp-client", "title": "Codex", "version": "0.180.0" },
        "io.modelcontextprotocol/clientCapabilities": { "elicitation": { "form": {}, "url": {} } },
        "progressToken": 0 })
}

#[test]
fn a_conversation_of_2026_07_28() {
    let mut c = client();
    // Recorded from Claude Code, whose first id is a string.
    c.send(json!({ "jsonrpc": "2.0", "id": "server-discover-probe-1", "method": "server/discover", "params": { "_meta": meta() } }));
    let found = c.receive();
    assert_eq!(found["id"], "server-discover-probe-1");
    let found = &found["result"];
    assert_eq!(found["supportedVersions"][0], "2026-07-28");
    assert_eq!(found["capabilities"], json!({ "tools": {} }));
    assert!(found["instructions"].as_str().unwrap().contains("mmd_edit"));

    let list = &c.ask("tools/list", json!({ "_meta": meta() }))["result"];
    assert_eq!(names(&list["tools"]), TOOLS);
    let call = json!({ "_meta": meta(), "name": "mmd_read", "arguments": {} });
    let read = &c.ask("tools/call", call)["result"];
    assert_eq!(said(read)["ok"], true);
    for (result, cached) in [(found, true), (list, true), (read, false)] {
        assert_eq!(result["resultType"], "complete");
        assert_eq!(
            result["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
            "MikuDanceStudio"
        );
        assert_eq!(
            result["ttlMs"].is_u64() && result["cacheScope"] == "private",
            cached,
            "{result:.300}"
        );
    }
    // Codex asks for these although the server does not offer them.
    let none = c.ask("resources/templates/list", json!({ "_meta": meta() }));
    assert_eq!(none["error"]["code"], -32601);

    let mut old = meta();
    old["io.modelcontextprotocol/protocolVersion"] = "1900-01-01".into();
    let refused = &c.ask("tools/list", json!({ "_meta": old }))["error"];
    assert_eq!(refused["code"], -32022);
    assert_eq!(refused["data"]["requested"], "1900-01-01");
    assert_eq!(refused["data"]["supported"][0], "2026-07-28");

    // Both keys belong to every request.
    for capabilities in [None, Some(json!(null)), Some(json!([]))] {
        let mut without = meta();
        let keys = without.as_object_mut().unwrap();
        keys.remove("io.modelcontextprotocol/clientCapabilities");
        let key = "io.modelcontextprotocol/clientCapabilities".to_string();
        keys.extend(capabilities.map(|value| (key, value)));
        for method in ["server/discover", "tools/list", "tools/call"] {
            let params = json!({ "_meta": without, "name": "mmd_read" });
            let refused = c.ask(method, params);
            assert_eq!(refused["error"]["code"], -32602, "{method}: {refused}");
        }
    }
}

#[test]
fn a_conversation_that_begins_with_initialize() {
    for (asked, answered) in [
        ("2025-03-26", "2025-03-26"),
        ("2025-06-18", "2025-06-18"),
        ("2025-11-25", "2025-11-25"),
        ("2024-11-05", "2025-11-25"),
        ("2026-07-28", "2025-11-25"),
    ] {
        let mut c = client();
        let hello = c.ask("initialize", json!({ "protocolVersion": asked, "capabilities": {}, "clientInfo": { "name": "old", "version": "1" } }));
        let hello = &hello["result"];
        assert_eq!(hello["protocolVersion"], answered);
        assert_eq!(hello["serverInfo"]["name"], "MikuDanceStudio");
        assert_eq!(hello["capabilities"], json!({ "tools": {} }));
        c.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        assert_eq!(c.ask("ping", json!({})), json!({ "result": {} }));
        let list = c.ask("tools/list", json!({}));
        assert_eq!(names(&list["result"]["tools"]), TOOLS);
        let read = c.ask("tools/call", json!({ "name": "mmd_read" }));
        let keys: Vec<_> = read["result"].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["content", "isError"]);
    }
}

#[test]
fn the_official_client_understands_every_answer() {
    let newest = vec![ProtocolVersion::V_2026_07_28];
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    for lifecycle in [
        ClientLifecycleMode::Initialize,
        ClientLifecycleMode::Discover {
            preferred_versions: newest.clone(),
        },
        ClientLifecycleMode::Auto {
            preferred_versions: newest.clone(),
            legacy_version: None,
        },
    ] {
        runtime.block_on(async {
            let mut server = tokio::process::Command::new(env!("CARGO_BIN_EXE_mds-agent-fake"))
                .arg("mcp")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .unwrap();
            let pipes = (server.stdout.take().unwrap(), server.stdin.take().unwrap());
            let client = serve_client_with_lifecycle(ClientConfig::default(), pipes, lifecycle)
                .await
                .unwrap();

            let tools = client.list_all_tools().await.unwrap();
            assert_eq!(tools.iter().map(|t| &*t.name).collect::<Vec<_>>(), TOOLS);
            assert!(tools[0]
                .annotations
                .as_ref()
                .unwrap()
                .read_only_hint
                .unwrap());

            let args = json!({ "ops": [{ "op": "keys.set" }] })
                .as_object()
                .cloned()
                .unwrap();
            let edit = CallToolRequestParams::new("mmd_edit").with_arguments(args);
            assert_eq!(client.call_tool(edit).await.unwrap().is_error, Some(false));

            let drawn = client
                .call_tool(CallToolRequestParams::new("mmd_render"))
                .await
                .unwrap();
            assert!(drawn.structured_content.is_none());
            let [ContentBlock::Text(text), ContentBlock::Image(image)] = drawn.content.as_slice()
            else {
                panic!("{drawn:?}");
            };
            assert_eq!(text.text, r#"{"ok":true}"#);
            assert_eq!(
                (image.mime_type.as_str(), &image.data[..8]),
                ("image/png", "iVBORw0K")
            );

            let args = json!({ "ops": 1 }).as_object().cloned().unwrap();
            let wrong = CallToolRequestParams::new("mmd_export").with_arguments(args);
            let wrong = client.call_tool(wrong).await.unwrap();
            assert_eq!(wrong.is_error, Some(true));
            assert!(wrong.content[0]
                .as_text()
                .unwrap()
                .text
                .contains("BAD_ARGS"));

            assert!(client
                .call_tool(CallToolRequestParams::new("mmd_nothing"))
                .await
                .is_err());
            client.cancel().await.unwrap();
            let ended = tokio::time::timeout(Duration::from_secs(10), server.wait()).await;
            assert!(ended.unwrap().unwrap().success());
        });
    }
}

#[test]
fn a_broken_line_does_not_end_the_conversation() {
    let mut c = client();
    for (line, code, id) in [
        (&b"{\"jsonrpc\":\"2.0\",\"id\":1,\n"[..], -32700, Value::Null),
        (b"hello\n", -32700, Value::Null),
        (b"\xff\xfe\x00\n", -32700, Value::Null),
        (b"[]\n", -32600, Value::Null),
        (b"5\n", -32600, Value::Null),
        (b"{\"id\":7}\n", -32600, json!(7)),
        (b"{\"id\":7,\"method\":\"ping\"}\n", -32600, json!(7)),
        (b"{\"jsonrpc\":\"2.0\",\"id\":null,\"method\":\"ping\"}\n", -32600, Value::Null),
        (b"{\"jsonrpc\":\"2.0\",\"id\":\"a\",\"method\":\"ping\",\"params\":[1]}\n", -32602, json!("a")),
        (b"{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"tools/call\",\"params\":{\"name\":\"mmd_read\",\"arguments\":[]}}\n", -32602, json!(8)),
        (b"{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"tools/call\"}\n", -32602, json!(8)),
        (b"{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"read\"}\n", -32601, json!(8)),
    ] {
        c.raw(line);
        let answer = c.receive();
        let line = String::from_utf8_lossy(line);
        assert_eq!((&answer["error"]["code"], &answer["id"]), (&json!(code), &id), "{line}");
    }
    // Neither of these gets an answer.
    c.raw(b"\n  \r\n");
    c.send(json!({ "jsonrpc": "2.0", "id": 1, "result": {} }));
    c.send(json!({ "jsonrpc": "2.0", "method": "notifications/unheard_of", "params": [1] }));
    c.send(json!({ "jsonrpc": "2.0", "method": "notifications/cancelled" }));
    assert_eq!(c.ask("ping", json!({}))["result"], json!({}));
    assert_eq!(c.call("mmd_read", json!({}))["ok"], true);
    // 2025-03-26 has lists of requests. The answers come as one list.
    let ping = |id: Value| json!({ "jsonrpc": "2.0", "id": id, "method": "ping" });
    let read = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "mmd_read" } });
    c.send(json!([ping(json!("a")), read, { "jsonrpc": "2.0", "method": "notifications/x" }, 5]));
    let answers = c.receive();
    let mut ids: Vec<_> = answers
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].to_string())
        .collect();
    ids.sort();
    assert_eq!(ids, ["\"a\"", "2", "null"]);
}

#[test]
fn the_server_ends_with_its_input_after_the_last_answer() {
    let begun = Instant::now();
    let (rest, status) = client().finish();
    assert!(rest.is_empty() && status.success());
    // Without a call there is nothing to wait for.
    assert!(
        begun.elapsed() < Duration::from_secs(3),
        "{:?}",
        begun.elapsed()
    );

    let mut c = client();
    for id in 0..3 {
        let sleep = json!({ "ops": [{ "op": "test.sleep", "ms": 200 }] });
        c.send(json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": "mmd_edit", "arguments": sleep } }));
    }
    // The last line has no end.
    c.raw(br#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#);
    let (rest, status) = c.finish();
    assert!(status.success());
    let ids: Vec<_> = rest.iter().map(|a| a["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, [3, 0, 1, 2]);
    assert!(rest[1..].iter().all(|a| said(&a["result"])["ok"] == true));
}

#[test]
fn a_cancelled_call_gets_no_answer_and_does_not_begin() {
    let mut c = Client::start(&["mcp"], Stdio::piped());
    let edit = json!({ "op": "keys.set" });
    let slow = json!({ "ops": [{ "op": "test.sleep", "ms": 500 }, edit] });
    c.send_call("under way", "mmd_edit", slow);
    c.wait_for_print("asleep");
    c.send_call("waiting", "mmd_edit", json!({ "ops": [edit, edit] }));
    c.cancel("waiting");
    c.cancel("under way");
    // Answered before the first call is over, and the read after it.
    assert_eq!(c.ask("ping", json!({}))["result"], json!({}));
    assert_eq!(c.call("mmd_read", json!({}))["edits"], 1);

    // What is left of a list leaves without the cancelled call.
    let call = |id: &str| {
        json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
        "name": "mmd_edit", "arguments": { "ops": [{ "op": "test.sleep", "ms": 500 }] } } })
    };
    c.send(json!([call("a"), call("b")]));
    c.cancel("b");
    let answers = c.receive();
    let ids: Vec<_> = answers
        .as_array()
        .unwrap()
        .iter()
        .map(|a| &a["id"])
        .collect();
    assert_eq!(ids, ["a"]);
}

#[test]
fn the_tools_fit_into_the_limits_of_the_clients() {
    let mut c = client();
    let answer = c.ask("tools/list", json!({ "_meta": meta() }));
    let size = answer.to_string().chars().count();
    println!("tools/list: {size} characters");
    assert!(size <= 14_000, "{size}");

    let mut described = String::new();
    for tool in answer["result"]["tools"].as_array().unwrap() {
        let about = tool["description"].as_str().unwrap();
        // Claude Code cuts the description of a tool that it loads at the start.
        assert!(
            about.chars().count() <= 4096,
            "{}: {}",
            tool["name"],
            about.chars().count()
        );
        described += &format!("{about}\n");
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object");
        for refused in ["allOf", "anyOf", "oneOf"] {
            assert!(
                schema.get(refused).is_none(),
                "{} has {refused}",
                tool["name"]
            );
        }
    }
    let hints = |hint: &str| {
        let tools = answer["result"]["tools"].as_array().unwrap().iter();
        tools
            .filter(|t| t["annotations"][hint] == true)
            .map(|t| t["name"].as_str().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        hints("readOnlyHint"),
        ["mmd_read", "mmd_render", "mmd_help"]
    );
    assert_eq!(hints("destructiveHint"), ["mmd_export"]);

    let list = include_str!("../../../../docs/AGENT_CONTROL_OPERATIONS.md");
    let ops: Vec<_> = list
        .lines()
        .filter_map(|l| l.strip_prefix("### `")?.strip_suffix('`'))
        .collect();
    assert_eq!(ops.len(), 93);
    let words: Vec<_> = described.split([' ', '\n']).collect();
    let missing: Vec<_> = ops.iter().filter(|op| !words.contains(op)).collect();
    assert!(missing.is_empty(), "{missing:?}");

    let hello = c.ask("server/discover", json!({ "_meta": meta() }));
    let instructions = hello["result"]["instructions"]
        .as_str()
        .unwrap()
        .chars()
        .count();
    assert!(instructions <= 4096, "{instructions}");
}
