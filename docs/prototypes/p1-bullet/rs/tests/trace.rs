//! P1 のコマンドの出力と、旧版で採取した各フレームのハッシュを照合する。
use std::fs;
use std::process::Command;

fn run(frames: Option<i32>, count: usize) -> (String, String) {
    let out = std::env::temp_dir().join(format!("P1 検証-{}-{frames:?}", std::process::id()));
    fs::create_dir(&out).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_bt-proto"));
    if let Some(frames) = frames {
        cmd.arg(frames.to_string());
    }
    let result = cmd.current_dir(&out).output().unwrap();
    assert!(result.status.success(), "{result:?}");
    assert!(result.stderr.is_empty());
    let trace = fs::read_to_string(out.join("trace.txt")).unwrap();
    fs::remove_file(out.join("trace.txt")).unwrap();
    fs::remove_dir(out).unwrap();
    assert_eq!(trace.lines().count(), count);
    let summary = String::from_utf8(result.stdout).unwrap();
    eprint!("{frames:?} {summary}");
    (trace, summary)
}

#[test]
fn no_step_and_first_step() {
    for frames in [-1, 0] {
        let (trace, summary) = run(Some(frames), 0);
        assert!(trace.is_empty());
        assert_eq!(summary, "final ddbb7a3b1c356a79 tip_y 7.199999809\n");
    }
    let (trace, summary) = run(Some(1), 1);
    assert_eq!(trace, "0 c91e686f68afd4da\n");
    assert_eq!(summary, "final c91e686f68afd4da tip_y 7.173090458\n");
}

fn compare(trace: &str, expected: &str, count: usize) {
    assert_eq!(expected.lines().count(), 1200);
    assert!(trace.ends_with('\n'));
    for (frame, (actual, expected)) in trace
        .split_inclusive('\n')
        .zip(expected.split_inclusive('\n').take(count))
        .enumerate()
    {
        assert_eq!(actual, expected, "frame {frame}");
    }
}

#[test]
fn default_run_and_extension() {
    let (trace, summary) = run(None, 600);
    let (extended, last) = run(Some(1200), 1200);
    assert!(extended.starts_with(&trace));
    if cfg!(feature = "det-math") {
        compare(&extended, include_str!("fixtures/det.txt"), 1200);
        assert_eq!(summary, "final b7be367fb1ece153 tip_y 8.467924118\n");
        assert_eq!(last, "final 85e934581e688e97 tip_y 9.103456497\n");
    } else if cfg!(all(target_os = "linux", target_env = "gnu")) {
        compare(&extended, include_str!("fixtures/linux-plain.txt"), 1200);
        assert_eq!(summary, "final 19602262462a8cb1 tip_y 8.453333855\n");
        assert_eq!(last, "final c0e83cff726ae3bc tip_y 9.106602669\n");
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        assert_eq!(trace.lines().last(), Some("599 29c3124e22c6ca1b"));
    }
}
