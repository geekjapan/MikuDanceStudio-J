//! 固定した C++ 版の実測値と、日本語・英語の表示、キー、出力ファイルを照合する。
#[path = "../examples/support/dump.rs"]
mod dump;

use dump::{model, render};
use mds_vsq::lip_sync;
use std::path::PathBuf;

#[test]
fn every_case_matches_the_cpp_dump() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/vsq");
    let cases = std::fs::read_to_string(dir.join("cases.tsv")).expect("cases.tsv");
    let mut n = 0;
    let mut by_status = std::collections::BTreeMap::new();
    for row in cases
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let (file, model_name) = row.split_once('\t').expect("file<TAB>model");
        let stem = file.strip_suffix(".vsq").unwrap();
        let vsq = std::fs::read(dir.join(file)).unwrap();
        let morphs = model(model_name).expect("unknown fixture model");
        let run = lip_sync(&vsq, &morphs);

        let want_txt =
            std::fs::read(dir.join(format!("expected/{stem}@{model_name}.txt"))).unwrap();
        assert_eq!(run.txt, want_txt, "{row}: .txt bytes");
        for (lang, english) in [("jp", false), ("en", true)] {
            let path = dir.join(format!("expected/{stem}@{model_name}.{lang}.dump"));
            let want = std::fs::read_to_string(path).unwrap();
            assert_eq!(render(&run, english), want, "{row} ({lang})");
        }
        *by_status
            .entry(render(&run, false).lines().next().unwrap().to_string())
            .or_insert(0) += 1;
        n += 1;
    }
    eprintln!("{n} cases match: {by_status:?}");
    assert!(n >= 50, "cases.tsv lists {n} cases");
}

#[test]
fn txt_path_replaces_the_first_vsq() {
    assert_eq!(
        mds_vsq::txt_path("C:\\a.vsq.bak\\b.vsq").as_deref(),
        Some("C:\\a.txt.bak\\b.vsq")
    );
    assert_eq!(mds_vsq::txt_path("song.VSQ"), None);
}
