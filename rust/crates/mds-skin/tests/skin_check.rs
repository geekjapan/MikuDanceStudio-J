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
    let cases = std::fs::read(dir.join("cases.txt")).unwrap();
    let expected = std::fs::read_to_string(dir.join("skin.dump")).unwrap();
    let actual = String::from_utf8(cases::run(&fixtures(), &cases).unwrap()).unwrap();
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
        assert!(cases::run(&fixtures(), text.as_bytes()).is_err(), "{text}");
    }
}

#[test]
fn model_type_comes_from_the_file_header() {
    let scratch = std::env::temp_dir().join(format!("mds-skin-magic-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    for (name, original, kind) in [
        ("MODEL.PMD", "chain8.pmd", "pmd"),
        ("anim.bin", "chain8.pmd", "pmd"),
        ("model.pmd", "chain8.pmx", "pmx"),
    ] {
        std::fs::copy(fixtures().join(original), scratch.join(name)).unwrap();
        let report =
            cases::run(&scratch, format!("model {name}\ncase test\nend").as_bytes()).unwrap();
        assert!(report.starts_with(format!("model {name} {kind} vertices ").as_bytes()));
    }
    std::fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn hexadecimal_float_bits_accept_a_base_prefix() {
    let cases = "model chain8.pmd\ncase a\nedge 3f800000\nend";
    let expected = cases::run(&fixtures(), cases.as_bytes()).unwrap();
    for bits in ["0x3f800000", "0X3F800000"] {
        let prefixed = cases.replace("3f800000", bits);
        assert_eq!(
            cases::run(&fixtures(), prefixed.as_bytes()).unwrap(),
            expected
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn case_and_model_names_keep_cp932_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let dir = std::env::temp_dir().join(format!("mds-skin-cp932-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let name = std::ffi::OsStr::from_bytes(b"\x89\xb9\x90\xba.pmd");
    std::fs::copy(fixtures().join("chain8.pmd"), dir.join(name)).unwrap();
    let report = cases::run(
        &dir,
        b"# \x89\xb9\x90\xba\nmodel \x89\xb9\x90\xba.pmd\ncase \x89\xb9\x90\xba\nend",
    )
    .unwrap();
    let mut lines = report.split(|b| *b == b'\n');
    assert!(lines
        .next()
        .unwrap()
        .starts_with(b"model \x89\xb9\x90\xba.pmd pmd "));
    assert_eq!(lines.next().unwrap(), b"case \x89\xb9\x90\xba");
    std::fs::remove_dir_all(dir).unwrap();
}
