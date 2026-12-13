//! スクリプト全体を実行前に検証する。命令・引数・エラーは src/tools/script_parse.hpp に準じる。
use std::collections::BTreeSet;

#[derive(Debug)]
pub struct Step<'a> {
    pub line: usize,
    pub name: &'static str,
    pub text: &'a str,
    pub args: Vec<String>,
}

const COMMANDS: &[(&str, &str)] = &[
    ("new", ""),
    ("load pmm", "t"),
    ("load model", "t"),
    ("load vmd", "t"),
    ("load vpd", "t"),
    ("load accessory", "t"),
    ("load wav", "t"),
    ("save pmm", "t"),
    ("save vmd", "t"),
    ("save vpd", "t"),
    ("save pmd", "t"),
    ("select camera", ""),
    ("select model", "t"),
    ("select bone", "t"),
    ("select morph", "lt"),
    ("select accessory", "t"),
    ("frame", "f"),
    ("bone position", "nnn"),
    ("bone rotation", "nnn"),
    ("morph", "ln"),
    ("camera position", "nnn"),
    ("camera rotation", "nnn"),
    ("camera distance", "n"),
    ("camera fov", "n"),
    ("light color", "nnn"),
    ("light direction", "nnn"),
    ("shadow mode", "f"),
    ("shadow range", "n"),
    ("gravity open", ""),
    ("gravity magnitude", "n"),
    ("gravity direction", "nnn"),
    ("gravity close", ""),
    ("accessory position", "nnn"),
    ("accessory rotation", "nnn"),
    ("accessory scale", "n"),
    ("accessory opacity", "n"),
    ("accessory parent", "tt"),
    ("register bone", ""),
    ("register morph", "l"),
    ("register display", ""),
    ("register camera", ""),
    ("register light", ""),
    ("register shadow", ""),
    ("register gravity", ""),
    ("register accessory", ""),
    ("copy", ""),
    ("paste reverse", ""),
    ("paste different", ""),
    ("paste", ""),
    ("delete", ""),
    ("line insert bone", ""),
    ("line delete bone", ""),
    ("line insert morph", ""),
    ("line delete morph", ""),
    ("select all bone", ""),
    ("select all display", ""),
    ("select all morph", ""),
    ("select all camera", ""),
    ("select all light", ""),
    ("select all shadow", ""),
    ("select all gravity", ""),
    ("select all accessory", ""),
    ("undo", ""),
    ("redo", ""),
    ("bias", "nnn"),
    ("delete unused", ""),
    ("shift lip", "n"),
    ("delete lip", ""),
    ("register blink", "ff"),
    ("delete eye", ""),
    ("register all morph", ""),
    ("reset morphs", ""),
    ("delete eyebrow", ""),
    ("multiply camera", "nnnnnnnnnnnnnnnn"),
    ("multiply bone", "nnnnnnnnnnnn"),
    ("multiply morph", "nn"),
    ("physics frames", "o"),
    ("scale range", "ffnooo"),
    ("settle", "f"),
    ("pump", "ff"),
    ("play", "ff"),
    ("stop", ""),
    ("loop", "o"),
    ("step forward", ""),
    ("step back", ""),
    ("physics reset", ""),
    ("physics mode", "l"),
    ("physics playback toggle", ""),
    ("trace", "t"),
    ("answer file", "t"),
    ("drag", "fn"),
    ("delete model", ""),
    ("camera reference", "l"),
    ("load lip sync", "t"),
    ("drop", "t"),
    ("english open", ""),
    ("physics model open", ""),
    ("dialog text", "ft"),
    ("dialog click", "f"),
    ("dialog select", "ff"),
    ("dialog ok", ""),
    ("dialog cancel", ""),
    ("toon", "ft"),
    ("save pmd refused", "t"),
    ("outside parent open", ""),
    ("accessory order open", ""),
    ("model draw order open", ""),
    ("model calc order open", ""),
    ("view drag", "bmii"),
    ("physics drag", "rami"),
    ("load background movie", "t"),
    ("load background picture", "t"),
    ("toggle background movie", ""),
    ("toggle background picture", ""),
    ("toggle black background", ""),
    ("dialog edit", "ft"),
];

fn number(arg: &str, integer: bool) -> bool {
    let unsigned = arg.strip_prefix(['+', '-']).unwrap_or(arg);
    let mut dot = false;
    let mut digits = false;
    for ch in unsigned.bytes() {
        if ch.is_ascii_digit() {
            digits = true;
        } else if ch == b'.' && !integer && !dot {
            dot = true;
        } else {
            return false;
        }
    }
    digits
}

fn valid(kind: u8, arg: &str) -> bool {
    match kind {
        b't' => !arg.is_empty(),
        b'f' => {
            !arg.is_empty()
                && arg.len() <= 6
                && arg.bytes().all(|c| c.is_ascii_digit())
                && arg.parse::<u32>().is_ok_and(|n| n < 100_000)
        }
        b'n' => number(arg, false),
        b'i' => number(arg, true),
        b'o' => matches!(arg, "on" | "off"),
        b'b' => matches!(arg, "right" | "middle"),
        b'm' => matches!(arg, "none" | "shift" | "ctrl"),
        b'r' => matches!(arg, "rotate" | "move"),
        b'a' => matches!(arg, "x" | "y" | "z"),
        b'l' => matches!(arg, "0" | "1" | "2" | "3"),
        _ => unreachable!(),
    }
}

pub fn parse(input: &str) -> Result<Vec<Step<'_>>, String> {
    let mut steps = Vec::new();
    let mut targets = BTreeSet::new();
    for (n, text) in input
        .strip_prefix('\u{feff}')
        .unwrap_or(input)
        .split('\n')
        .enumerate()
    {
        let line = n + 1;
        let words = super::words(text).map_err(|e| format!("line {line}: {e}"))?;
        let Some(first) = words.first() else { continue };
        if first.starts_with('#') {
            continue;
        }
        let (name, kinds, prefix) = COMMANDS
            .iter()
            .filter_map(|&(name, kinds)| {
                let prefix = name.split(' ').count();
                (words.len() >= prefix
                    && name
                        .split(' ')
                        .eq(words[..prefix].iter().map(String::as_str)))
                .then_some((name, kinds, prefix))
            })
            .max_by_key(|s| s.2)
            .ok_or_else(|| format!("line {line}: unknown command \"{first}\""))?;
        let args: Vec<_> = words.into_iter().skip(prefix).collect();
        if args.len() != kinds.len() {
            return Err(format!(
                "line {line}: {name} takes {} argument(s)",
                kinds.len()
            ));
        }
        for (arg, kind) in args.iter().zip(kinds.bytes()) {
            if !valid(kind, arg) {
                return Err(format!("line {line}: {name}: bad argument \"{arg}\""));
            }
        }
        if name.starts_with("save ") || name == "trace" {
            let target = &args[0];
            if target.contains(['\\', '/', ':'])
                || matches!(
                    target.to_ascii_lowercase().as_str(),
                    "." | ".." | "manifest.tsv" | "messages.tsv"
                )
            {
                return Err(format!("line {line}: a save target is a plain file name other than manifest.tsv and messages.tsv"));
            }
            if !targets.insert(target.clone()) {
                return Err(format!("line {line}: {target} is saved twice"));
            }
        }
        steps.push(Step {
            line,
            name,
            text,
            args,
        });
    }
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::{parse, COMMANDS};

    // 旧 script_parse_test.cpp と同じ代表値で最長一致と引数の切り分けを検査する。
    #[test]
    fn every_script_command_is_reachable_by_its_own_words() {
        assert_eq!(COMMANDS.len(), 116);
        let mut names = std::collections::BTreeSet::new();
        for &(name, kinds) in COMMANDS {
            assert!(names.insert(name), "{name}");
            let args: Vec<_> = kinds
                .bytes()
                .map(|kind| match kind {
                    b't' => "x.pmm",
                    b'o' => "on",
                    b'b' => "right",
                    b'm' => "none",
                    b'r' => "move",
                    b'a' => "x",
                    b'f' | b'n' | b'l' | b'i' => "1",
                    _ => panic!("unknown type {kind}"),
                })
                .collect();
            let line = format!("{name} {}", args.join(" "));
            let steps = parse(&line).unwrap();
            assert_eq!(steps.len(), 1, "{line}");
            assert_eq!(steps[0].name, name);
            assert_eq!(steps[0].args, args);
        }
    }

    #[test]
    fn validates_the_whole_script_and_reports_the_original_line() {
        let script = "\u{feff}# 任意のコメント\r\nload model \"my model.pmx\"\r\npaste reverse\r\nview drag middle ctrl +5 -2";
        let s = parse(script).unwrap();
        assert_eq!(
            (s[0].line, s[0].name, &s[0].args[0]),
            (2, "load model", &"my model.pmx".to_string())
        );
        assert_eq!(s[1].name, "paste reverse");
        assert_eq!(s[2].args, ["middle", "ctrl", "+5", "-2"]);
        for (tail, error) in [
            ("foo", "unknown command \"foo\""),
            ("save pmm", "save pmm takes 1 argument(s)"),
            (
                "register blink 001 100000",
                "register blink: bad argument \"100000\"",
            ),
            (
                "bone rotation -1. .2 +",
                "bone rotation: bad argument \"+\"",
            ),
            (
                "save pmm ../new.pmm",
                "a save target is a plain file name other than manifest.tsv and messages.tsv",
            ),
            ("trace before.pmm", "before.pmm is saved twice"),
            (
                "save pmd refused logs/x.pmd",
                "a save target is a plain file name other than manifest.tsv and messages.tsv",
            ),
            ("# \"open", "unterminated quote"),
        ] {
            assert_eq!(
                parse(&format!("save pmm before.pmm\n{tail}")).unwrap_err(),
                format!("line 2: {error}")
            );
        }
    }
}
