//! ボーン、モーフ、表示キーを編集するコマンドを幅優先で実行する。
//! 状態番号はフレーム、リンク、マーク、検索位置が初めて現れた順に決まる。
//! 各状態のペイロードはそこへ至る最短の操作列で得た値を記録する。
#[path = "support/keypool.rs"]
mod keypool;

use keypool::{apply, extra, leaves_window, rig, snapshot, state_lines, Kind, Model, Op, WINDOW};
use mds_edit::{Error, Tracks};
use mds_formats::key_pool::{DISPLAY_KEY_CAPACITY, MORPH_KEY_CAPACITY};
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

fn alphabet() -> Vec<Op> {
    use Kind::*;
    let mut ops = Vec::new();
    for frame in 0..3 {
        for target in 0..2 {
            for kind in [
                PasteBone,
                RegisterBone,
                SelectBone,
                PasteMirrored,
                PasteToSelected,
            ] {
                ops.push(Op {
                    kind,
                    target,
                    frame,
                });
            }
        }
        for target in 0..2 {
            for kind in [PasteMorph, RegisterMorph] {
                ops.push(Op {
                    kind,
                    target,
                    frame,
                });
            }
        }
        for kind in [PasteDisplay, RegisterDisplay] {
            ops.push(Op {
                kind,
                target: 0,
                frame,
            });
        }
    }
    ops.push(Op {
        kind: Delete,
        target: 0,
        frame: 0,
    });
    ops
}

fn describe(
    Op {
        kind,
        target: t,
        frame: f,
    }: Op,
) -> String {
    match kind {
        Kind::PasteBone => format!("paste bone{t} key at frame {f}"),
        Kind::PasteMorph => format!("paste morph{t} key at frame {f}"),
        Kind::PasteDisplay => format!("paste display key at frame {f}"),
        Kind::RegisterBone => format!("register button: bone{t} at frame {f}"),
        Kind::RegisterMorph => format!("register morph{t} at frame {f}"),
        Kind::RegisterDisplay => format!("register display key at frame {f}"),
        Kind::SelectBone => format!("click bone{t} key at frame {f}"),
        Kind::Delete => "delete selected keys".into(),
        Kind::PasteMirrored => format!("reverse paste bone{t} key at frame {f}"),
        Kind::PasteToSelected => format!("paste a bone key to selected bone{t} at frame {f}"),
    }
}

fn model(auto: bool, physics: bool, mode: i32) -> Model {
    let mut rig = rig();
    rig.auto_interpolation = auto;
    let mut extra = extra();
    extra.physics_checkbox = physics;
    extra.physics_mode = mode;
    Model {
        tracks: Tracks::new(&rig),
        rig,
        extra,
    }
}

fn validate(t: &Tracks) -> Result<(), String> {
    t.bone.validate_tracks().map_err(|e| format!("bone: {e}"))?;
    t.morph
        .validate_tracks()
        .map_err(|e| format!("morph: {e}"))?;
    t.display
        .validate_tracks()
        .map_err(|e| format!("display: {e}"))
}

fn check_step(m: &mut Model, op: Op) -> Result<(), String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| apply(m, op)))
        .map_err(|_| "panic during edit".to_string())?
        .map_err(|e| format!("{e:?}"))?;
    validate(&m.tracks)
}

fn explore(
    initial: Model,
    max_depth: usize,
    ops: &[Op],
    mut report: Option<&mut String>,
) -> Result<(), String> {
    validate(&initial.tracks)?;
    if let Some(out) = &mut report {
        writeln!(out, "S 0 - -").unwrap();
        for line in state_lines(&initial) {
            writeln!(out, " {line}").unwrap();
        }
    }

    let mut ids = HashMap::from([(snapshot(&initial.tracks), 0)]);
    let mut queue = VecDeque::from([(0, initial, Vec::new())]);
    let mut rows = String::new();
    let mut transitions = 0;
    let mut cuts = 0;
    let mut violations = std::collections::BTreeMap::new();

    while let Some((id, parent, trace)) = queue.pop_front() {
        if trace.len() >= max_depth {
            continue;
        }
        let previous = report.as_ref().map(|_| state_lines(&parent));
        if report.is_some() {
            write!(rows, "T {id}").unwrap();
        }
        for (command, &op) in ops.iter().enumerate() {
            let mut next = parent.clone();
            transitions += 1;
            if let Err(cause) = check_step(&mut next, op) {
                let (count, _) = violations.entry(cause).or_insert_with(|| {
                    let mut steps = trace.clone();
                    steps.push(command);
                    (0, steps)
                });
                *count += 1;
                continue;
            }
            if leaves_window(&next.tracks) {
                cuts += 1;
                if report.is_some() {
                    rows.push_str(" -");
                }
                continue;
            }
            let fresh_id = ids.len();
            let to = *ids.entry(snapshot(&next.tracks)).or_insert(fresh_id);
            if report.is_some() {
                write!(rows, " {to}").unwrap();
            }
            if to != fresh_id {
                continue;
            }
            if let (Some(out), Some(before)) = (&mut report, &previous) {
                writeln!(out, "S {to} {id} {command}").unwrap();
                for (line, old) in state_lines(&next).into_iter().zip(before) {
                    if line != *old {
                        writeln!(out, " {line}").unwrap();
                    }
                }
            }
            if trace.len() + 1 < max_depth {
                let mut steps = trace.clone();
                steps.push(command);
                queue.push_back((to, next, steps));
            }
        }
        if report.is_some() {
            rows.push('\n');
        }
    }
    println!("explored {} states, {transitions} transitions (depth {max_depth}, 2 bones, 2 morphs, frames 0..2)", ids.len());
    if cuts > 0 {
        println!("cut at tracked-window bound: {cuts} transitions");
    }
    if !violations.is_empty() {
        for (cause, (count, steps)) in violations {
            println!("\nVIOLATION ({count} hits): {cause}\n  shortest trace from a freshly loaded model:");
            for (i, command) in steps.iter().enumerate() {
                println!("    {}. {}", i + 1, describe(ops[*command]));
            }
        }
        return Err("invalid keyframe pool".into());
    }
    if let Some(out) = report {
        out.push_str(&rows);
        println!("state dump: {} states written", ids.len());
    }
    println!();
    Ok(())
}

fn overflow(
    pool: &'static str,
    limit: u32,
    heads: u32,
    register: Kind,
    paste: Kind,
) -> Result<(), String> {
    let mut m = model(false, false, 2);
    for frame in 1..=limit - heads {
        apply(
            &mut m,
            Op {
                kind: register,
                target: 0,
                frame,
            },
        )
        .map_err(|e| format!("{pool}: {e:?}"))?;
    }
    validate(&m.tracks)?;
    let result = apply(
        &mut m,
        Op {
            kind: paste,
            target: 0,
            frame: 1 << 20,
        },
    );
    if result != Err(Error::Full { pool, limit }) {
        return Err(format!(
            "VIOLATION: {pool} pool full, then paste: {result:?}"
        ));
    }
    validate(&m.tracks)?;
    println!("\n{pool} pool full ({limit}), then paste one key: ok");
    Ok(())
}

fn save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_file_name(format!(".keypool-{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&tmp)?;
    let result = file.write_all(bytes).and_then(|_| file.flush());
    drop(file);
    let result = result.and_then(|_| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let mut depth = 4;
    let mut path = None;
    while let Some(arg) = args.next() {
        if arg == "--dump" {
            path = Some(args.next().ok_or("--dump needs a file")?);
        } else {
            depth = arg
                .to_string_lossy()
                .parse()
                .map_err(|_| "usage: keypool_check [depth] [--dump FILE]")?;
        }
    }
    let ops = alphabet();
    let mut report = path.as_ref().map(|_| String::new());
    if let Some(out) = &mut report {
        writeln!(
            out,
            "keypool-dump 2\ndepth {depth}\nbones 2 morphs 2 frames 3 window {WINDOW}"
        )
        .unwrap();
        for (i, op) in ops.iter().enumerate() {
            let (_, name) = Kind::NAMES.iter().find(|(k, _)| *k == op.kind).unwrap();
            writeln!(out, "C {i} {name} {} {}", op.target, op.frame).unwrap();
        }
    }
    for (auto, physics, mode) in [(0, 0, 2), (1, 1, 2), (1, 0, 1), (0, 1, 0)] {
        println!("config auto interpolation {auto}, physics checkbox {physics}, mode {mode}:");
        if let Some(out) = &mut report {
            writeln!(out, "config {auto} {physics} {mode}").unwrap();
        }
        explore(
            model(auto != 0, physics != 0, mode),
            depth,
            &ops,
            report.as_mut(),
        )?;
    }
    overflow(
        "display",
        DISPLAY_KEY_CAPACITY,
        1,
        Kind::RegisterDisplay,
        Kind::PasteDisplay,
    )?;
    overflow(
        "morph",
        MORPH_KEY_CAPACITY,
        2,
        Kind::RegisterMorph,
        Kind::PasteMorph,
    )?;
    if let (Some(path), Some(report)) = (path, report) {
        let path = Path::new(&path);
        save(path, report.as_bytes())
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        println!("state dump written to {}", path.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => {
            println!("\nresult: PASS");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            println!("\nresult: FAIL");
            ExitCode::FAILURE
        }
    }
}
