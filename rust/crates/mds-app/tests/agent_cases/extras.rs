//! Gate F: what the program can do that the inventory of the old GUI does not have.

use super::Extra;
use std::collections::BTreeSet;

const fn op(what: &'static str, op: &'static [&'static str]) -> Extra {
    Extra {
        what,
        ops: op,
        why: "",
    }
}
const fn not(what: &'static str, why: &'static str) -> Extra {
    Extra {
        what,
        ops: &[],
        why,
    }
}

const PROBE: &str =
    "移植の試験が描画や計算を旧版と比べるための出力。場面の内容は読取りと render で得る";

pub const TABLE: &[Extra] = &[
    op("--interop", &["interop.convert"]),
    op("--interop --motion", &["interop.convert"]),
    op("--interop --model", &["interop.convert"]),
    op("--interop --original", &["interop.convert"]),
    op("--interop --png-depth", &["interop.convert"]),
    op("--interop --scale", &["interop.convert"]),
    op("--interop --bake", &["interop.convert"]),
    op("--interop --end", &["interop.convert"]),
    op("--interop --settle-steps", &["interop.convert"]),
    op("--interop --recording", &["interop.convert"]),
    op("--interop --frames", &["interop.convert"]),
    op("--interop --tracks", &["interop.convert"]),
    op("--interop --rig", &["interop.convert"]),
    op("--interop --position-mm", &["interop.convert"]),
    op("--interop --rotation-deg", &["interop.convert"]),
    op("--interop --bone-keys", &["interop.convert"]),
    op("--interop --keep-frames", &["interop.convert"]),
    op("--interop --joint-weight", &["interop.convert"]),
    op("--interop --joint-mm", &["interop.convert"]),
    op("--interop --interpolation", &["interop.convert"]),
    op("--interop --author", &["interop.convert"]),
    op("--interop --clip", &["interop.convert"]),
    op("--virtual-kinect", &["mocap.start"]),
    not(
        "--agent-listen",
        "開いた画面にエージェントを入れる入口。画面が開いてからは変えられない",
    ),
    not("--agent", "この入口そのもの"),
    not(
        "--vkd3d-worker",
        "開いた画面がシェーダーの変換を頼む子プロセス。人もエージェントも直接は使わない",
    ),
    not("--mds-script", "移植の試験の台本。同じ編集は各操作で行う"),
    not("--mds-trace", PROBE),
    not("--mds-mesh-dump", PROBE),
    not("--mds-msaa-probe", PROBE),
    not("--mds-edge-probe", PROBE),
    not("--mds-ground-probe", PROBE),
    not("--frame-dump", PROBE),
    not("--mds-mme-dump", PROBE),
    not("--mds-frame-dump", PROBE),
    not("--mds-frame-dump-4096", PROBE),
    op("drop:emm", &["effect.load_mapping"]),
    op("drop:fx", &["effect.assign"]),
    op("drop:fxm", &["effect.assign"]),
    op("drop:fxsub", &["effect.assign"]),
    // No source to find this in.
    op("timeline: folded groups", &["window.set"]),
];

/// The flags of the program, the options of `--interop`, and the files that a window takes but
/// the old GUI did not.
pub fn in_sources(text: &dyn Fn(&str) -> String) -> BTreeSet<String> {
    let between = |text: &str, start: &str, end: &str| -> Vec<String> {
        let parts = text.split(start).skip(1);
        let parts = parts.filter_map(|part| part.split_once(end));
        parts.map(|(word, _)| word.to_owned()).collect()
    };
    let main = text("rust/crates/mds-app/src/main.rs");
    let mut found = BTreeSet::from_iter(
        between(&main, "Some(\"--", "\")")
            .iter()
            .chain(&between(&main, "== \"--", "\")"))
            .map(|f| format!("--{f}")),
    );
    let interop = text("rust/crates/mds-interop/src/lib.rs");
    for line in interop.lines().map(str::trim) {
        let option = line.trim_start_matches("| ").strip_prefix("\"--");
        let option = option.and_then(|o| o.strip_suffix('"'));
        // The messages about the options start like them.
        if let Some(option) = option.filter(|o| !o.contains(' ')) {
            found.insert(format!("--interop --{option}"));
        }
    }
    let inventory = text("tools/ui_inventory/inventory.tsv");
    let drops = text("rust/crates/mds-app/src/ui/file.rs");
    let drops = between(&drops, "match ext.as_str() {", "Err(format!").concat();
    for line in drops.lines().map(str::trim).filter(|l| l.starts_with('"')) {
        let kinds = line
            .split("=>")
            .next()
            .unwrap()
            .split(" if ")
            .next()
            .unwrap();
        for kind in kinds.split('"').skip(1).step_by(2) {
            let row = format!("drop:{kind}");
            if !inventory
                .lines()
                .any(|line| line.starts_with(&format!("{row}\t")))
            {
                found.insert(row);
            }
        }
    }
    found
}
