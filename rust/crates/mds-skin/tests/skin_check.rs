//! C++ で採取した頂点と材質を、同じ入力に対する Rust の出力とビット単位で照合する。
#[path = "../examples/support/cases.rs"]
mod cases;
use std::path::PathBuf;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust")
}

#[test]
fn skin_matches_the_cpp_harness() {
    let dir = fixtures().join("skin");
    let cases = std::fs::read_to_string(dir.join("cases.txt")).unwrap();
    let expected = std::fs::read_to_string(dir.join("skin.dump")).unwrap();
    let actual = cases::run(&fixtures(), &cases).unwrap();
    let cases_run = expected.lines().filter(|l| l.starts_with("case ")).count();
    assert_eq!(cases_run, 26);
    for (n, (a, e)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(a, e, "first mismatch at dump line {}", n + 1);
    }
    assert_eq!(actual.lines().count(), expected.lines().count());
    assert!(actual == expected);
}

#[test]
fn malformed_cases_are_errors() {
    for text in [
        "end",
        "model absent.pmd",
        "model chain8.pmd\nqdef 0",
        "model chain8.pmx\nqdef -1",
        "model chain8.pmx\ncase a\nbone 0",
        "model chain8.pmx\ncase b\nmorph 9999 0",
        "model chain8.pmx\nunknown",
    ] {
        assert!(cases::run(&fixtures(), text).is_err(), "{text}");
    }
}
