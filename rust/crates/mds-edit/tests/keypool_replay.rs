//! C++ 版が記録した全状態と遷移を Rust の編集操作で再現する。
//! tests/data/keypool-depth4.txt は旧版で独立に採取した基準値。
#[path = "../examples/support/keypool.rs"]
mod keypool;

use keypool::{apply, extra, leaves_window, rig, snapshot, state_lines, Kind, Model, Op};
use mds_edit::Tracks;
use std::collections::HashMap;

struct State {
    model: Model,
    lines: Vec<String>,
}

type Lines<'a> = std::iter::Peekable<std::str::Lines<'a>>;

/// Replays one `config` section. Returns (states, transitions, cuts).
fn replay_section(lines: &mut Lines, alphabet: &[Op], start: Model) -> (usize, usize, usize) {
    let mut states: Vec<State> = Vec::new();
    let mut snapshots: HashMap<Vec<u32>, usize> = HashMap::new();
    let mut tree: Vec<(usize, usize)> = Vec::new(); // (parent, command) by state id
    let trace = |tree: &[(usize, usize)], id: usize| {
        let mut ops = Vec::new();
        let mut at = id;
        while tree[at].0 != usize::MAX {
            ops.push(format!("{:?}", alphabet[tree[at].1]));
            at = tree[at].0;
        }
        ops.reverse();
        ops.join(" -> ")
    };

    // S blocks: one per state, in discovery order.
    while let Some(head) = lines.next_if(|l| l.starts_with("S ")) {
        let f: Vec<&str> = head.split(' ').collect();
        let id: usize = f[1].parse().unwrap();
        assert_eq!(id, states.len(), "state ids are consecutive");
        let mut expected: Vec<&str> = Vec::new();
        while let Some(l) = lines.next_if(|l| l.starts_with(' ')) {
            expected.push(&l[1..]);
        }
        let (model, got, parent, cmd) = if f[2] == "-" {
            let l = state_lines(&start);
            (start.clone(), l, usize::MAX, usize::MAX)
        } else {
            let parent: usize = f[2].parse().unwrap();
            let cmd: usize = f[3].parse().unwrap();
            let mut m = states[parent].model.clone();
            apply(&mut m, alphabet[cmd]).unwrap();
            let delta: Vec<String> = state_lines(&m)
                .into_iter()
                .zip(&states[parent].lines)
                .filter(|(a, b)| a != *b)
                .map(|(a, _)| a)
                .collect();
            (m, delta, parent, cmd)
        };
        tree.push((parent, cmd));
        assert!(
            got.iter().map(String::as_str).eq(expected.iter().copied()),
            "state {id} differs after {}\n  C++ : {expected:#?}\n  Rust: {got:#?}",
            trace(&tree, id)
        );
        assert!(
            snapshots.insert(snapshot(&model.tracks), id).is_none(),
            "duplicate state {id}"
        );
        let lines = state_lines(&model);
        states.push(State { model, lines });
    }

    // T lines: the successor of every state under every command.
    let (mut transitions, mut cuts) = (0, 0);
    let mut next_id = 0;
    while let Some(l) = lines.next_if(|l| l.starts_with("T ")) {
        let f: Vec<&str> = l.split(' ').collect();
        let id: usize = f[1].parse().unwrap();
        assert_eq!(id, next_id, "transition ids are consecutive");
        next_id += 1;
        assert_eq!(f.len() - 2, alphabet.len());
        for (c, to) in f[2..].iter().enumerate() {
            let mut m = states[id].model.clone();
            apply(&mut m, alphabet[c]).unwrap();
            transitions += 1;
            if *to == "-" {
                cuts += 1;
                assert!(
                    leaves_window(&m.tracks),
                    "state {id} cmd {c}: C++ cut it, Rust stays in the window"
                );
            } else {
                let to: usize = to.parse().unwrap();
                assert_eq!(
                    snapshots.get(&snapshot(&m.tracks)),
                    Some(&to),
                    "transition from state {id} ({}) by {:?} should reach state {to}",
                    trace(&tree, id),
                    alphabet[c]
                );
            }
        }
    }
    (states.len(), transitions, cuts)
}

#[test]
fn rust_operations_reproduce_the_cpp_dump() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/keypool-depth4.txt");
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines().peekable();
    assert_eq!(lines.next(), Some("keypool-dump 2"));
    assert_eq!(lines.next(), Some("depth 4"));
    assert_eq!(lines.next(), Some("bones 2 morphs 2 frames 3 window 24"));

    let mut alphabet: Vec<Op> = Vec::new();
    while let Some(l) = lines.next_if(|l| l.starts_with("C ")) {
        let f: Vec<&str> = l.split(' ').collect();
        assert_eq!(f[1].parse::<usize>().unwrap(), alphabet.len());
        alphabet.push(Op {
            kind: Kind::NAMES
                .iter()
                .find(|(_, name)| *name == f[2])
                .unwrap()
                .0,
            target: f[3].parse().unwrap(),
            frame: f[4].parse().unwrap(),
        });
    }

    assert_eq!(alphabet.len(), 49);
    for (auto, physics, mode) in [(0, 0, 2), (1, 1, 2), (1, 0, 1), (0, 1, 0)] {
        let l = format!("config {auto} {physics} {mode}");
        assert_eq!(lines.next(), Some(l.as_str()));
        let mut start = Model {
            tracks: Tracks::new(&rig()),
            rig: rig(),
            extra: extra(),
        };
        start.rig.auto_interpolation = auto != 0;
        start.extra.physics_checkbox = physics != 0;
        start.extra.physics_mode = mode;
        let (states, transitions, cuts) = replay_section(&mut lines, &alphabet, start);
        println!(
            "keypool replay, {l}: {states} states and {transitions} transitions compared ({cuts} cut at the window bound)"
        );
        assert_eq!((states, transitions, cuts), (12_319, 121_814, 0), "{l}");
    }
    assert_eq!(lines.next(), None, "unparsed lines at the end of the dump");
}
