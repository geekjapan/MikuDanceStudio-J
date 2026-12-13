use std::collections::{BTreeMap, HashMap};
use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitCode;

const HEADER: &str = "id\tkind\tlabel_ja\tlabel_en\tcpp_handler\tarea\trust";
const AREAS: &[&str] = &[
    "file",
    "edit",
    "view",
    "background",
    "expression",
    "physics",
    "mocap",
    "help",
    "timeline",
    "play",
    "model-panel",
    "camera-panel",
    "light-panel",
    "accessory-panel",
    "bone-panel",
    "morph-panel",
    "shadow-panel",
    "viewport",
    "dialog",
    "mme",
    "mme-dialog",
];
const BEGIN: &str = "<!-- counts:begin -->";
const END: &str = "<!-- counts:end -->";

fn counts(rows: &[&str]) -> String {
    let mut kinds = BTreeMap::new();
    let mut areas = HashMap::new();
    for row in rows {
        let mut fields = row.split('\t');
        *kinds.entry(fields.nth(1).unwrap()).or_insert(0) += 1;
        *areas.entry(fields.next_back().unwrap()).or_insert(0) += 1;
    }
    let mut out = format!("{BEGIN}\n\n| kind | rows |\n|---|---|\n");
    for (kind, n) in kinds {
        out.push_str(&format!("| {kind} | {n} |\n"));
    }
    out.push_str(&format!(
        "| **total** | **{}** |\n\n| area | rows |\n|---|---|\n",
        rows.len()
    ));
    for area in AREAS {
        if let Some(n) = areas.get(area) {
            out.push_str(&format!("| {area} | {n} |\n"));
        }
    }
    format!("{out}\n{END}")
}

fn run(mode: &str, tsv: &Path, readme: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let old = match fs::read_to_string(tsv) {
        Err(e) if e.kind() == io::ErrorKind::NotFound && mode.is_empty() => String::new(),
        other => other?,
    };
    let mut lines = old.lines();
    if !old.is_empty() && lines.next() != Some(HEADER) {
        return Err("inventory.tsv のヘッダーが不正です".into());
    }
    let mut rust = HashMap::new();
    let mut actual = Vec::new();
    let mut progress = HashMap::new();
    for line in lines {
        let (row, action) = line.rsplit_once('\t').ok_or("列が不足しています")?;
        if row.split('\t').count() != 6 {
            return Err("inventory.tsv は 7 列必要です".into());
        }
        if mode == "--progress" {
            let area = row.rsplit('\t').next().unwrap();
            let (done, total) = progress.entry(area).or_insert((0, 0));
            *done += usize::from(!action.is_empty());
            *total += 1;
        }
        rust.insert(row.split('\t').next().unwrap(), action);
        actual.push(row);
    }
    if mode == "--progress" {
        for area in AREAS {
            if let Some((done, total)) = progress.get(area) {
                println!("{area:16} {done}/{total}");
            }
        }
        return Ok(());
    }
    let reference = io::read_to_string(io::stdin())?;
    let rows: Vec<_> = reference.lines().collect();
    if mode == "--check" && actual != rows {
        let i = actual
            .iter()
            .zip(&rows)
            .position(|(a, b)| a != b)
            .unwrap_or(actual.len().min(rows.len()));
        return Err(format!(
            "inventory.tsv の {} 行目が異なります\n  現在 {:?}\n  基準 {:?}",
            i + 2,
            actual.get(i),
            rows.get(i)
        )
        .into());
    }
    let text = fs::read_to_string(readme)?.replace("\r\n", "\n");
    let (before, rest) = text
        .split_once(BEGIN)
        .ok_or("README.md に集計開始位置がありません")?;
    let (_, after) = rest
        .split_once(END)
        .ok_or("README.md に集計終了位置がありません")?;
    let updated = format!("{before}{}{after}", counts(&rows));
    if mode == "--check" {
        if updated != text {
            return Err("README.md の集計が異なります".into());
        }
        println!("ok: {} rows", rows.len());
        return Ok(());
    }
    let mut output = format!("{HEADER}\n");
    for row in &rows {
        let id = row.split('\t').next().unwrap();
        let action = rust.remove(id).unwrap_or_default();
        output.push_str(&format!("{row}\t{action}\n"));
    }
    for (id, action) in rust {
        if !action.is_empty() {
            eprintln!("基準にない {id} の rust 値を削除します");
        }
    }
    fs::write(tsv, output)?;
    fs::write(readme, updated)?;
    println!("wrote {} rows", rows.len());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 4 || !matches!(args[1].to_str(), Some("" | "--progress" | "--check")) {
        eprintln!("使い方: generate.py [--check|--progress]");
        return ExitCode::from(2);
    }
    match run(
        args[1].to_str().unwrap(),
        Path::new(&args[2]),
        Path::new(&args[3]),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("generate.py: {e}");
            ExitCode::FAILURE
        }
    }
}
