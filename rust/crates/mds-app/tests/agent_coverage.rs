//! That an agent can do everything a person can: gates A to I of `docs/AGENT_CONTROL_PLAN.md`
//! (3.9). What exists comes from the sources and from `tools/ui_inventory/inventory.tsv`, what
//! an operation is for from `docs/AGENT_CONTROL_OPERATIONS.md`, and what works from running the
//! cases in `agent_cases`.
//!
//! Every gate is a function of its data that returns what is wrong, so that
//! [`every_gate_finds_a_fault`] can show it a fault.

mod agent_cases;

use agent_cases::{commands, extras, Case, Elsewhere, Extra, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::{self, Grants, Session};
use mds_app::audio;
use mds_app::editor::Editor;
use mds_app::ui::{physics, view};
use mds_formats::path::Access;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// ---- what there is ------------------------------------------------------------------------------

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn text(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

/// The ids of the GUI inventory.
fn inventory() -> Vec<String> {
    let table = text("tools/ui_inventory/inventory.tsv");
    let ids = table.lines().skip(1).map(|line| line.split('\t').next());
    ids.map(|id| id.unwrap().into()).collect()
}

/// The input controls of the dialogs, and the two of the MME mapping dialog, which this port
/// draws itself.
fn dialog_fields() -> Vec<String> {
    let rc = std::fs::read(root().join("res/templates/dialog/dialogs.rc")).unwrap();
    let units = rc.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let rc: String = char::decode_utf16(units).map(|c| c.unwrap()).collect();
    let mut dialog = "";
    let mut fields = Vec::new();
    for line in rc.lines() {
        if let Some((name, _)) = line.split_once(" DIALOGEX") {
            let name = name.trim().trim_start_matches("MDS_DLG_");
            // The English templates have the same controls.
            dialog = name.strip_suffix("_JP").unwrap_or_default();
        }
        let Some(control) = line
            .trim()
            .strip_prefix("CONTROL")
            .filter(|_| !dialog.is_empty())
        else {
            continue;
        };
        // The text can hold commas; nothing after it does.
        let quoted = control.trim().strip_prefix('"').unwrap();
        let after_text = quoted.split_once("\",").unwrap().1;
        let mut parts = after_text.split(',').map(str::trim);
        let id = parts.next().unwrap();
        let class = parts.next().unwrap().trim_matches('"');
        let style = parts.next().unwrap().trim_start_matches("0x");
        let style = u32::from_str_radix(style, 16).unwrap();
        // Push buttons and group boxes hold no value.
        let idle = class == "Static" || class == "Button" && [0, 1, 7].contains(&(style & 15));
        if !idle {
            fields.push(format!("IDD_{dialog}:{id}"));
        }
    }
    fields.extend(["IDD_MME_MAPPING:1002".into(), "IDD_MME_MAPPING:1003".into()]);
    fields
}

/// One operation of the document.
#[derive(Clone)]
struct Planned {
    name: String,
    /// `AC-10`: the pull request that makes it.
    pr: String,
    rows: Vec<String>,
}

#[derive(Clone)]
struct Plan {
    ops: Vec<Planned>,
    /// Rows without an operation, with the reason.
    excluded: Vec<String>,
    /// Dialog controls and the operation of each.
    fields: Vec<(String, String)>,
    /// Dialog controls without an operation.
    idle_fields: Vec<String>,
}

/// The backticked texts of the first column of a table.
fn first_column(section: &str) -> Vec<Vec<String>> {
    let lines = section.lines().filter_map(|line| line.strip_prefix("| `"));
    lines
        .map(|line| {
            let line = format!("`{line}");
            let cell = line.split(" |").next().unwrap();
            let quoted = cell.split('`').skip(1).step_by(2);
            quoted.map(str::to_owned).collect()
        })
        .collect()
}

fn plan(document: &str) -> Plan {
    let part = |from: &str, to: &str| {
        let rest = document
            .split_once(from)
            .unwrap_or_else(|| panic!("no {from}"))
            .1;
        rest.split_once(to)
            .map_or(rest, |(part, _)| part)
            .to_owned()
    };
    let sections = part("\n## 操作\n", "\n## ");
    let sections = sections.split("\n### `").skip(1);
    let ops = sections.map(|section| {
        let (name, rest) = section.split_once('`').unwrap();
        let about = rest.trim_start().lines().next().unwrap();
        let number = about.split_once("AC-").unwrap().1;
        let number: String = number.chars().take_while(char::is_ascii_digit).collect();
        let rows = rest
            .split_once("| GUI の行 |")
            .map(|(_, table)| first_column(table));
        Planned {
            name: name.into(),
            pr: format!("AC-{number}"),
            rows: rows.unwrap_or_default().concat(),
        }
    });
    let table = part("\n## ダイアログの欄\n", "\n機能のない欄と押しボタン");
    let fields = table.lines().filter_map(|line| {
        let mut quoted = line.strip_prefix("| `")?.split('`');
        Some((quoted.next()?.to_owned(), quoted.nth(1)?.to_owned()))
    });
    Plan {
        ops: ops.collect(),
        excluded: first_column(&part("\n## 除外する", "\n## ")).concat(),
        fields: fields.collect(),
        idle_fields: first_column(&part("\n機能のない欄と押しボタン", "\n## ")).concat(),
    }
}

/// The rows that the verb `job` has.
const JOB_ROWS: &[&str] = &["key:Esc@recording"];

// ---- what works ---------------------------------------------------------------------------------

/// What came of one case.
#[derive(Clone)]
struct Outcome {
    op: String,
    rows: Vec<String>,
    fields: Vec<String>,
    edits: bool,
    /// Why it did not succeed.
    fault: Option<String>,
    changed: bool,
}

fn sha256(path: &Path) -> String {
    let digest = Sha256::digest(std::fs::read(path).unwrap());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The files under `dir` with their contents.
fn files(dir: &Path) -> BTreeMap<PathBuf, String> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        match path.is_dir() {
            true => found.extend(files(&path)),
            false => {
                found.insert(path.clone(), sha256(&path));
            }
        }
    }
    found
}

/// All that an edit can change: the document, the effects, what the editor and the window keep
/// beside it, the pictures that the models got, and the files.
fn state(session: &Session, dir: &Path) -> Vec<String> {
    let Some((editor, egui)) = session.scene() else {
        return vec!["no scene".into()];
    };
    let saved = Sha256::digest(editor.doc.save().unwrap());
    let (world, effects) = (&editor.physics, &editor.mme);
    let meshes = editor.assets.meshes.iter();
    let pictures: Vec<_> = meshes.map(|m| m.loaded_textures()).collect();
    vec![
        format!("{saved:?}"),
        format!("{:?}", editor.doc.edit),
        format!("{:?} {:?}", editor.path, editor.modified),
        format!("{:?} {:?}", effects.switches, effects.default),
        format!("{:?} {:?}", effects.assignments, effects.offscreen),
        format!("{:?} {:?}", editor.options, editor.playback),
        format!(
            "{} {}",
            editor.shadow_map.texels(),
            editor.shadow_map_display
        ),
        format!("{} {}", world.always_on_off, world.settling()),
        format!("{pictures:?}"),
        format!("{} {:?}", world.floor(), world.body_poses()),
        format!("{:?}", view::options(egui, editor)),
        format!("{}", physics::bodies_shown(egui, editor)),
        format!("{} {}", audio::muted(), audio::on_frame_move()),
        format!("{:?}", mds_app::ui::mocap::state(egui)),
        format!("{:?}", files(dir)),
    ]
}

/// Runs a case the way a caller would: from JSON text to JSON text.
fn run(case: &Case) -> Outcome {
    let scratch = Scratch::new("case", case.files);
    let access = Access::within([&scratch.0]).unwrap();
    let grants = Grants {
        read: access.clone(),
        write: access,
        overwrite: case.overwrite,
    };
    let project = case.project.map(|name| scratch.0.join(name));
    let mut session = match (case.person, &project) {
        (Some(person), Some(path)) => {
            let mut editor = Editor::open(path).unwrap();
            person(&mut editor);
            Session::over(editor, grants)
        }
        _ => Session::open(project.as_deref(), grants),
    };
    for step in case.before {
        let step: Value = serde_json::from_str(&scratch.fill(step)).unwrap();
        let answer = session.call(Verb::Edit, &json!({ "ops": [step] }));
        assert_eq!(answer["ok"], true, "{answer}");
    }
    let step: Value = serde_json::from_str(&scratch.fill(case.args)).unwrap();
    let list = if case.edits { "ops" } else { "reads" };
    let params = json!({ list: [step] }).to_string();
    let before = state(&session, &scratch.0);
    let mut answer = session.call(case.verb, &serde_json::from_str(&params).unwrap());
    // What it does is done at the end of its job.
    while answer["results"][0]["state"] == "running" {
        let job = session.call(Verb::Job, &json!({ "wait_s": 25 }));
        if let Some(error) = job.get("error") {
            answer = json!({ "ok": false, "errors": [error] });
        } else if job["state"] != "running" {
            answer["results"][0] = job["result"].clone();
        }
    }
    let changed = state(&session, &scratch.0) != before;
    let fault = match answer["ok"] == true {
        false => Some(answer.to_string()),
        true => std::panic::catch_unwind(|| (case.check)(&answer["results"][0]))
            .err()
            .map(|_| format!("the check of its answer failed: {answer}")),
    };
    let strings = |all: &[&str]| all.iter().map(|s| s.to_string()).collect();
    Outcome {
        op: step["op"].as_str().unwrap().into(),
        rows: strings(case.rows),
        fields: strings(case.fields),
        edits: case.edits,
        fault,
        changed,
    }
}

// ---- the gates ----------------------------------------------------------------------------------

type Faults = Vec<String>;
/// The files of `agent_cases/pending`: the operations that each later pull request makes.
type Pending = BTreeMap<String, BTreeSet<String>>;

fn pending() -> Pending {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/agent_cases/pending");
    // The last pull request removes the folder.
    let files = std::fs::read_dir(dir).into_iter().flatten();
    files
        .map(|file| {
            let path = file.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap().to_uppercase();
            let ops = std::fs::read_to_string(&path).unwrap();
            (name, ops.lines().map(str::to_owned).collect())
        })
        .collect()
}

/// A: every row of the GUI has an operation, the verb `job`, or a reason.
fn gate_a(inventory: &[String], plan: &Plan) -> Faults {
    let mut faults = Vec::new();
    let of_ops: BTreeSet<&str> = plan
        .ops
        .iter()
        .flat_map(|op| &op.rows)
        .map(|r| &**r)
        .collect();
    let excluded: BTreeSet<&str> = plan.excluded.iter().map(|r| &**r).collect();
    let jobs = BTreeSet::from_iter(JOB_ROWS.iter().copied());
    for row in inventory {
        let places = [&of_ops, &excluded, &jobs];
        match places.iter().filter(|p| p.contains(&**row)).count() {
            1 => {}
            0 => faults.push(format!("{row}: no operation and no reason")),
            _ => faults.push(format!("{row}: both mapped and excluded")),
        }
    }
    let known: BTreeSet<&str> = inventory.iter().map(|r| &**r).collect();
    for row in of_ops.union(&excluded).filter(|row| !known.contains(**row)) {
        faults.push(format!("{row}: not in the inventory"));
    }
    faults
}

/// A, too: an operation of the document exists, or its whole pull request is still to come.
fn gate_pending(plan: &Plan, registered: &BTreeSet<String>, pending: &Pending) -> Faults {
    let mut faults = Vec::new();
    let mut by_pr = Pending::new();
    for op in &plan.ops {
        by_pr
            .entry(op.pr.clone())
            .or_default()
            .insert(op.name.clone());
    }
    for (pr, ops) in &by_pr {
        let done: Vec<_> = ops.intersection(registered).collect();
        match pending.get(pr) {
            None if done.len() == ops.len() => {}
            None => {
                let missing: Vec<_> = ops.difference(registered).collect();
                faults.push(format!("{pr}: neither made nor pending: {missing:?}"));
            }
            Some(_) if !done.is_empty() => {
                faults.push(format!("{pr}: made, but still in pending: {done:?}"));
            }
            Some(listed) if listed != ops => {
                faults.push(format!(
                    "{pr}: pending lists other operations than the document"
                ));
            }
            Some(_) => {}
        }
    }
    let known: BTreeSet<_> = plan.ops.iter().map(|op| op.name.clone()).collect();
    for op in registered.difference(&known) {
        faults.push(format!("{op}: not in the document"));
    }
    for pr in pending.keys().filter(|pr| !by_pr.contains_key(*pr)) {
        faults.push(format!("{pr}: pending, but has no operation"));
    }
    faults
}

/// B: every operation that exists succeeded, for each of its rows.
fn gate_b(
    plan: &Plan,
    registered: &BTreeSet<String>,
    outcomes: &[Outcome],
    elsewhere: &[Elsewhere],
) -> Faults {
    let mut faults = Vec::new();
    for outcome in outcomes {
        if let Some(fault) = &outcome.fault {
            faults.push(format!("{} {:?}: {fault}", outcome.op, outcome.rows));
        }
    }
    let worked: Vec<_> = outcomes.iter().filter(|o| o.fault.is_none()).collect();
    for op in plan.ops.iter().filter(|op| registered.contains(&op.name)) {
        let here = || worked.iter().filter(|o| o.op == op.name);
        let other = |row: &str| elsewhere.iter().any(|e| e.op == op.name && e.row == row);
        if here().next().is_none() && !other("") {
            faults.push(format!("{}: no case succeeded", op.name));
        }
        for row in &op.rows {
            if !here().any(|o| o.rows.contains(row)) && !other(row) {
                faults.push(format!("{} for {row}: no case succeeded", op.name));
            }
        }
    }
    for e in elsewhere.iter().filter(|e| e.why.is_empty()) {
        faults.push(format!("{} for {}: no case and no reason", e.op, e.row));
    }
    let mapped = |op: &str, row: &str| {
        let mut ops = plan.ops.iter();
        ops.any(|o| o.name == op && (row.is_empty() || o.rows.iter().any(|r| r == row)))
    };
    let of_cases = outcomes.iter();
    let of_cases = of_cases.flat_map(|o| o.rows.iter().map(|row| (&*o.op, &**row)));
    for (op, row) in of_cases.chain(elsewhere.iter().map(|e| (e.op, e.row))) {
        if !mapped(op, row) {
            faults.push(format!("{op} for {row}: the document has no such pair"));
        }
    }
    faults
}

/// C: an edit changes something, a reading nothing.
fn gate_c(outcomes: &[Outcome]) -> Faults {
    let wrong = outcomes.iter();
    let wrong = wrong.filter(|o| o.fault.is_none() && o.edits != o.changed);
    wrong
        .map(|o| match o.changed {
            true => format!("{}: a reading that changes the scene", o.op),
            false => format!("{} {:?}: an edit that changes nothing", o.op, o.rows),
        })
        .collect()
}

/// D: every control of a dialog has an argument, and the argument works.
fn gate_d(
    fields: &[String],
    plan: &Plan,
    registered: &BTreeSet<String>,
    outcomes: &[Outcome],
    without_effect: &[Elsewhere],
) -> Faults {
    let mut faults = Vec::new();
    for field in fields {
        let ops: Vec<_> = plan.fields.iter().filter(|(f, _)| f == field).collect();
        if ops.is_empty() && !plan.idle_fields.contains(field) {
            faults.push(format!("{field}: no argument and no reason"));
        }
    }
    for (field, op) in plan.fields.iter().filter(|(_, op)| registered.contains(op)) {
        let works = outcomes.iter().any(|o| {
            o.op == *op && o.fields.contains(field) && o.fault.is_none() && o.changed == o.edits
        });
        let excused = without_effect.iter().any(|e| e.row == field && e.op == op);
        if !works && !excused {
            faults.push(format!("{field}: no case shows that {op} takes it"));
        }
    }
    let known: BTreeSet<_> = plan.ops.iter().map(|op| &op.name).collect();
    for (field, op) in &plan.fields {
        if !known.contains(op) {
            faults.push(format!("{field}: {op} is no operation"));
        }
    }
    faults
}

/// E and F: what the sources can do has operations that exist, or a reason. That no `Command`
/// is missing is for the compiler to say.
fn gate_e_f(there: &BTreeSet<String>, table: &[Extra], plan: &Plan) -> Faults {
    let mut faults = Vec::new();
    let listed: BTreeSet<String> = table.iter().map(|e| e.what.to_owned()).collect();
    for what in there.difference(&listed) {
        faults.push(format!("{what}: no operation and no reason"));
    }
    for extra in table {
        if extra.ops.is_empty() && extra.why.is_empty() {
            faults.push(format!("{}: no operation and no reason", extra.what));
        }
        for op in extra.ops {
            if !plan.ops.iter().any(|o| o.name == *op) {
                faults.push(format!("{}: {op} is no operation", extra.what));
            }
        }
    }
    faults
}

/// G: the ways in offer the same operations.
fn gate_g(ways: &[(&str, BTreeSet<String>)]) -> Faults {
    let mut faults = Vec::new();
    for (name, ops) in &ways[1..] {
        let other: Vec<_> = ops.symmetric_difference(&ways[0].1).collect();
        if !other.is_empty() {
            faults.push(format!("{name} and {} differ in {other:?}", ways[0].0));
        }
    }
    faults
}

/// I: the fixtures are what they were.
fn gate_i(before: &BTreeMap<PathBuf, String>, after: &BTreeMap<PathBuf, String>) -> Faults {
    let paths: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let changed = paths
        .into_iter()
        .filter(|p| before.get(*p) != after.get(*p));
    changed
        .map(|p| format!("{} changed", p.display()))
        .collect()
}

// ---- the ways in --------------------------------------------------------------------------------

fn names(help: &Value) -> BTreeSet<String> {
    let ops = help["ops"].as_array().unwrap_or_else(|| panic!("{help}"));
    ops.iter()
        .map(|op| op["op"].as_str().unwrap().to_owned())
        .collect()
}

/// Runs the program with `lines` on its stdin and returns the lines on its stdout.
fn program(args: &[&str], lines: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mds-app"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for line in lines {
        writeln!(stdin, "{line}").unwrap();
    }
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let out = String::from_utf8(out.stdout).unwrap();
    out.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn ways_in() -> Vec<(&'static str, BTreeSet<String>)> {
    let cli = names(&program(&["--agent", "help"], &[])[0]);
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "help", "params": {} });
    let api = names(&program(&["--agent", "api"], &[call])[0]["result"]);
    let version = json!({ "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": { "name": "test", "version": "0" } });
    let answers = program(
        &["--agent", "mcp"],
        &[
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": version }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": { "name": "mmd_help", "arguments": {} } }),
        ],
    );
    let answer = |id: i64| &answers.iter().find(|a| a["id"] == id).unwrap()["result"];
    let help = answer(3)["content"][0]["text"].as_str().unwrap();
    let mcp = names(&serde_json::from_str(help).unwrap());
    // The descriptions name the operations of each tool.
    let tools = answer(2)["tools"].to_string();
    let every = agent::ops().map(|op| op.name.to_owned());
    let described = every.filter(|op| tools.contains(op.as_str())).collect();
    vec![
        ("cli", cli),
        ("api", api),
        ("mcp", mcp),
        ("tools/list", described),
    ]
}

// ---- the tests ----------------------------------------------------------------------------------

fn registered() -> BTreeSet<String> {
    agent::ops().map(|op| op.name.to_owned()).collect()
}

fn document() -> String {
    text("docs/AGENT_CONTROL_OPERATIONS.md")
}

#[test]
fn an_agent_can_do_everything_a_person_can() {
    let fixtures = root().join("tests/fixtures");
    let before = files(&fixtures);
    let (plan, registered) = (plan(&document()), registered());
    let outcomes: Vec<_> = agent_cases::cases().map(run).collect();
    let elsewhere: Vec<_> = agent_cases::elsewhere().copied().collect();
    let fields = dialog_fields();
    let rows = inventory();
    // Two of the controls only turn the page of their dialog.
    let values = fields.iter().filter(|f| !plan.idle_fields.contains(f));
    let counts = (rows.len(), values.count(), commands::TABLE.len());
    assert_eq!(counts, (431, 168, 124));

    let commands = commands::TABLE.iter().map(|c| c.what.to_owned()).collect();
    let gates = [
        ("A", gate_a(&rows, &plan)),
        ("A, pending", gate_pending(&plan, &registered, &pending())),
        ("B", gate_b(&plan, &registered, &outcomes, &elsewhere)),
        ("C", gate_c(&outcomes)),
        (
            "D",
            gate_d(
                &fields,
                &plan,
                &registered,
                &outcomes,
                agent_cases::WITHOUT_EFFECT,
            ),
        ),
        ("E", gate_e_f(&commands, commands::TABLE, &plan)),
        (
            "F",
            gate_e_f(&extras::in_sources(&text), extras::TABLE, &plan),
        ),
        ("G", gate_g(&ways_in())),
        ("I", gate_i(&before, &files(&fixtures))),
    ];
    let failed: Vec<_> = gates
        .iter()
        .filter(|(_, faults)| !faults.is_empty())
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}

/// H, and the same for the other gates: on data with one fault, each gate finds that fault.
#[test]
fn every_gate_finds_a_fault() {
    let (rows, plan, fields) = (inventory(), plan(&document()), dialog_fields());
    let registered = registered();
    let worked = |op: &str, rows: &[&str], edits: bool| Outcome {
        op: op.into(),
        rows: rows.iter().map(|r| r.to_string()).collect(),
        fields: Vec::new(),
        edits,
        fault: None,
        changed: edits,
    };
    let finds = |faults: Faults, what: &str| {
        assert!(
            faults.iter().any(|f| f.contains(what)),
            "{what}: {faults:?}"
        );
    };

    // A: a row less, a new row, a row twice, a row that is not there.
    assert_eq!(gate_a(&rows, &plan), Faults::new());
    let mut less = plan.clone();
    let model = less
        .ops
        .iter_mut()
        .find(|op| op.name == "model.get")
        .unwrap();
    assert_eq!(model.rows, ["ctl:443"]);
    model.rows[0] = "ctl:444444".into();
    finds(gate_a(&rows, &less), "ctl:443: no operation");
    finds(gate_a(&rows, &less), "ctl:444444: not in the inventory");
    let mut more = rows.clone();
    more.push("menu:99999".into());
    finds(gate_a(&more, &plan), "menu:99999: no operation");
    let mut twice = plan.clone();
    twice.excluded.push("ctl:443".into());
    finds(gate_a(&rows, &twice), "ctl:443: both");

    // Pending: an operation without its case file, a file too much, a file that grew.
    let waiting = pending();
    assert_eq!(gate_pending(&plan, &registered, &waiting), Faults::new());
    let mut gone = registered.clone();
    gone.remove("pose.get");
    finds(gate_pending(&plan, &gone, &waiting), "AC-10: neither");
    let mut left = waiting.clone();
    left.insert("AC-10".into(), registered.clone());
    finds(gate_pending(&plan, &registered, &left), "AC-10: made, but");
    let ops = plan.ops.iter().filter(|op| op.pr == "AC-10");
    let mut grown: BTreeSet<_> = ops.map(|op| op.name.clone()).collect();
    let unmade = registered.difference(&grown).cloned().collect();
    let mut late = BTreeMap::from([("AC-10".to_owned(), grown.clone())]);
    assert_eq!(gate_pending(&plan, &unmade, &late), Faults::new());
    grown.insert("model.load".into());
    late.insert("AC-10".into(), grown);
    finds(gate_pending(&plan, &unmade, &late), "pending lists other");
    let mut extra = registered.clone();
    extra.insert("test.op".into());
    finds(
        gate_pending(&plan, &extra, &waiting),
        "test.op: not in the document",
    );

    // B: no case, a case for another row, a case that fails.
    let one = BTreeSet::from(["model.get".to_owned()]);
    let b = |outcomes: &[Outcome]| gate_b(&plan, &one, outcomes, &[]);
    assert_eq!(
        b(&[worked("model.get", &["ctl:443"], false)]),
        Faults::new()
    );
    finds(b(&[]), "model.get: no case");
    finds(
        b(&[worked("model.get", &[], false)]),
        "model.get for ctl:443",
    );
    finds(
        b(&[worked("model.get", &["menu:201"], false)]),
        "no such pair",
    );
    let mut failing = worked("model.get", &["ctl:443"], false);
    failing.fault = Some("BAD_ARGS".into());
    finds(b(&[failing]), "BAD_ARGS");
    let there = |why| {
        [Elsewhere {
            row: "ctl:443",
            op: "model.get",
            why,
        }]
    };
    let there = |why| gate_b(&plan, &one, &[worked("model.get", &[], false)], &there(why));
    assert_eq!(there("実機が要る"), Faults::new());
    finds(there(""), "no case and no reason");

    // C: an edit made empty, a reading that writes.
    assert_eq!(
        gate_c(&[worked("a", &[], true), worked("b", &[], false)]),
        Faults::new()
    );
    let mut empty = worked("model.set", &["ctl:443"], true);
    empty.changed = false;
    finds(gate_c(&[empty.clone()]), "an edit that changes nothing");
    empty.edits = false;
    empty.changed = true;
    finds(gate_c(&[empty]), "a reading that changes");

    // D: a control that nothing takes, one whose argument does nothing.
    let (field, op) = plan
        .fields
        .iter()
        .find(|(_, op)| op == "accessory.set")
        .unwrap();
    let one = BTreeSet::from([op.clone()]);
    // Before any operation is made, only the arguments are asked for.
    let none = BTreeSet::new();
    assert_eq!(gate_d(&fields, &plan, &none, &[], &[]), Faults::new());
    finds(
        gate_d(&fields, &plan, &one, &[], &[]),
        &format!("{field}: no case"),
    );
    let mut idle = worked(op, &[], true);
    idle.fields.push(field.clone());
    let excuses = |f: Faults| f.iter().any(|f| f.starts_with(&format!("{field}:")));
    assert!(!excuses(gate_d(&fields, &plan, &one, &[idle.clone()], &[])));
    idle.changed = false;
    assert!(excuses(gate_d(&fields, &plan, &one, &[idle], &[])));
    let mut less = plan.clone();
    less.fields.retain(|(f, _)| f != field);
    finds(
        gate_d(&fields, &less, &none, &[], &[]),
        &format!("{field}: no argument"),
    );

    // E and F: a new thing in the sources, one without a reason, an operation with a typo.
    let there = |what: &str| BTreeSet::from([what.to_owned()]);
    let entry = |ops: &'static [&'static str], why| Extra {
        what: "--new",
        ops,
        why,
    };
    let e_f = |table: &[Extra]| gate_e_f(&there("--new"), table, &plan);
    assert_eq!(e_f(&[entry(&["model.get"], "")]), Faults::new());
    assert_eq!(e_f(&[entry(&[], "開発用")]), Faults::new());
    finds(e_f(&[]), "--new: no operation");
    finds(e_f(&[entry(&[], "")]), "--new: no operation");
    finds(
        e_f(&[entry(&["model.gett"], "")]),
        "model.gett is no operation",
    );
    let with_new = |path: &str| {
        let more = "Some(\"--brand-new\") => x,\n| \"--fresh\"\n";
        text(path).replace("\"emm\" =>", "\"zip\" | \"emm\" =>") + more
    };
    let found = extras::in_sources(&with_new);
    for new in ["--brand-new", "--interop --fresh", "drop:zip"] {
        assert!(found.contains(new), "{found:?}");
    }

    // G: an operation on one way less.
    let all = || registered.clone();
    assert_eq!(gate_g(&[("cli", all()), ("api", all())]), Faults::new());
    let mut less = all();
    less.remove("pose.get");
    finds(
        gate_g(&[("cli", all()), ("api", all()), ("mcp", less)]),
        "mcp and cli",
    );

    // I: a file with other contents, one more, one less.
    let scratch = Scratch::new("fixtures", &["morph4.pmx"]);
    let before = files(&scratch.0);
    assert_eq!(gate_i(&before, &files(&scratch.0)), Faults::new());
    std::fs::write(scratch.0.join("new.pmm"), "x").unwrap();
    finds(gate_i(&before, &files(&scratch.0)), "new.pmm changed");
    std::fs::remove_file(scratch.0.join("new.pmm")).unwrap();
    std::fs::write(scratch.0.join("morph4.pmx"), "x").unwrap();
    finds(gate_i(&before, &files(&scratch.0)), "morph4.pmx changed");
    std::fs::remove_file(scratch.0.join("morph4.pmx")).unwrap();
    finds(gate_i(&before, &files(&scratch.0)), "morph4.pmx changed");
}

/// The words in a form that must be types: everything that starts like one.
fn type_names(form: &str) -> BTreeSet<&str> {
    let form = form.split(" — ").next().unwrap();
    let words = form.split(|c: char| !c.is_alphanumeric() && c != '_');
    words
        .filter(|w| w.starts_with(|c: char| c.is_ascii_uppercase()))
        .collect()
}

/// The schemas and one-line forms of every operation, all in one table of types. Making them
/// panics for a default of the wrong type, a rule about a word that the field does not have,
/// and two types of one name.
#[test]
fn every_operation_explains_itself() {
    let mut types = mds_agent::args::Types::new();
    let mut forms = Vec::new();
    for op in agent::ops() {
        (op.outputs)(&mut types);
        forms.extend([(op.usage)(&mut types), op.returns.into()]);
        assert!(!op.about().is_empty(), "{}", op.name);
    }
    forms.extend(types.values().cloned());
    let known: BTreeSet<&str> = types.keys().copied().collect();
    for form in &forms {
        let unknown: Vec<_> = type_names(form)
            .into_iter()
            .filter(|t| !known.contains(t))
            .collect();
        assert!(unknown.is_empty(), "{unknown:?} in {form}");
    }
    for op in agent::ops() {
        let schema = (op.schema)();
        assert_eq!(schema["type"], "object", "{}", op.name);
        assert_eq!(schema["additionalProperties"], false, "{}", op.name);
    }
    // As the document says, spaces aside.
    let document: String = document().split_whitespace().collect();
    for op in agent::ops() {
        let returns: String = format!("→{}", op.returns).split_whitespace().collect();
        assert!(document.contains(&returns), "{}: {}", op.name, op.returns);
    }
}

/// The calls that the descriptions of the tools show.
#[test]
fn the_examples_work() {
    let scratch = Scratch::new(
        "examples",
        &["swing600-golden.pmm", "chain8*", "morph4.pmx"],
    );
    let access = || Access::within([&scratch.0]).unwrap();
    let project = scratch.0.join("swing600-golden.pmm");
    for (verb, does, args) in agent::EXAMPLES {
        let args: Value = serde_json::from_str(args).unwrap();
        // With several models, so that none leaves out which one it means.
        let mut session = Session::open(Some(&project), access());
        let answer = session.call(*verb, &args);
        assert_eq!(answer["ok"], true, "{does}: {answer}");
    }
}
