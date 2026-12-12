use std::process::Command;

const POSE_CHECK: &str = env!("CARGO_BIN_EXE_pose_check");

#[test]
fn matches_the_cpp_bit_for_bit() {
    let output = Command::new(POSE_CHECK)
        .arg("tests/fixtures/pose_cases.txt")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let actual = std::str::from_utf8(&output.stdout).unwrap();
    let mut expected = include_str!("fixtures/pose_expected.txt").split_inclusive('\n');
    let mut current = "";
    let (mut cases, mut frames) = (0, 0);
    for (n, got) in actual.split_inclusive('\n').enumerate() {
        let want = expected.next().unwrap_or("<end of file>");
        if let Some(name) = got.strip_prefix("case ") {
            current = name.trim_end();
            cases += 1;
        }
        if got.starts_with("frame ") {
            frames += 1;
        }
        if got != want {
            let at = got
                .split(' ')
                .zip(want.split(' '))
                .position(|(a, b)| a != b);
            panic!(
                "case {current}, line {}: first differing word {at:?}\n rust: {got:?}\n  c++: {want:?}",
                n + 1
            );
        }
    }
    assert_eq!(expected.next(), None, "the C++ dump is longer");
    assert_eq!((cases, frames), (28, 195));
}

#[test]
fn rejects_missing_input_without_a_dump() {
    for args in [&[][..], &["missing-case.txt"], &["a", "b"]] {
        let output = Command::new(POSE_CHECK).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
    }
}
