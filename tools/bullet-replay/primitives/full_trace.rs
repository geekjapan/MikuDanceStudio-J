// 箱同士、カプセル同士、単体の既存試験と同じモジュールで比較処理を呼ぶ。
#[test]
fn replay_linux_x64_trace() {
    use std::path::Path;
    let case = Path::new(file!())
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap()
        .replace('_', "-");
    let dir = std::env::var_os("MDS_BULLET_TRACES").unwrap();
    let read =
        |kind| std::fs::read_to_string(Path::new(&dir).join(format!("{case}-{kind}.tsv"))).unwrap();
    compare_trace(&read("inputs"), &read("native"));
}
