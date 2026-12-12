use mds_vsq::{Run, Stop};
use std::fmt::Write;

/// `kUnset` of the harness: the frame it starts with.
const UNSET: i32 = -0x4000_0000;

// Shift-JIS: まばたき, あ, い, う, え, お and the doubled forms.
const BLINK: &[u8] = b"\x82\xdc\x82\xce\x82\xbd\x82\xab";
const A: &[u8] = b"\x82\xa0";
const I: &[u8] = b"\x82\xa2";
const U: &[u8] = b"\x82\xa4";
const E: &[u8] = b"\x82\xa6";
const O: &[u8] = b"\x82\xa8";

/// The morph tables of the harness's `kModels`.
pub fn model(name: &str) -> Option<Vec<&'static [u8]>> {
    Some(match name {
        "full" => vec![BLINK, O, U, I, A, E, A],
        "no-a" => vec![BLINK, O, U, I, E],
        "no-i" => vec![BLINK, O, U, A, E],
        "no-u" => vec![BLINK, O, I, A, E],
        "no-o" => vec![BLINK, U, I, A, E],
        "no-a-no-o" => vec![BLINK, U, I, E],
        "lookalike" => vec![
            b"\x82\xa0\x82\xa0",
            b"\x82\xa2\x82\xa2",
            b"\x82\xa4\x82\xa4",
            b"\x82\xa8\x82\xa8",
        ],
        "empty" => vec![],
        _ => return None,
    })
}

fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".into();
    }
    b.iter().fold(String::new(), |mut s, x| {
        write!(s, "{x:02x}").unwrap();
        s
    })
}

pub fn render(run: &Run, english: bool) -> String {
    let mut s = String::new();
    let status = match &run.outcome {
        Ok(_) => "ok",
        Err(Stop::Rejected(_)) => "rejected",
        Err(Stop::Hang) => "hang",
        Err(Stop::Fault(_)) => "fault",
    };
    writeln!(s, "status: {status}").unwrap();
    if let Err(Stop::Rejected(r)) = &run.outcome {
        let (text, caption) = r.message(english);
        writeln!(s, "box: {} {}", hex(caption), hex(text)).unwrap();
    }
    if let Err(Stop::Fault(why)) = &run.outcome {
        let why = if *why == "sprintf_s overflow" {
            why
        } else {
            &"signal"
        };
        writeln!(s, "fault: {why}").unwrap();
    }
    let keys = run
        .outcome
        .as_ref()
        .map(|l| l.keys.as_slice())
        .unwrap_or(&[]);
    writeln!(s, "keys: {}", keys.len()).unwrap();
    for k in keys {
        // The fixed VSQ weights are 0, 1 or between 0.1 and 1. %.9g
        // therefore emits at most nine digits after the decimal point.
        let weight = format!("{:.9}", k.weight);
        let decimal = weight.trim_end_matches('0').trim_end_matches('.');
        writeln!(
            s,
            "{} {} {:08x} {decimal}",
            k.frame,
            k.morph,
            k.weight.to_bits()
        )
        .unwrap();
    }
    match &run.outcome {
        Ok(l) => {
            let cur = l.final_frame.unwrap_or(UNSET);
            match l.final_frame {
                Some(f) => writeln!(s, "current_frame: {f}"),
                None => writeln!(s, "current_frame: unchanged"),
            }
            .unwrap();
            writeln!(s, "timeline_start: {}", if cur > 6 { cur - 6 } else { 0 }).unwrap();
            writeln!(s, "last_registered: 0\nseek: {cur} 0").unwrap();
        }
        Err(_) => {
            writeln!(s, "current_frame: unchanged\ntimeline_start: unchanged").unwrap();
            writeln!(s, "last_registered: 0\nseek: none").unwrap();
        }
    }
    s
}
