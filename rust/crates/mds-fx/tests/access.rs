//! Reading an effect under an [`Access`]: the includes stay in its folders and under its limits.

use mds_formats::path::{Access, Reason, MAX_EFFECT, MAX_INCLUDES};
use mds_fx::preprocess::{preprocess_file, resolved_includes, Options};
use mds_fx::Effect;

/// Thirteen files, each of which includes the next three times: 3^12 includes in the end.
#[test]
fn includes_that_multiply_stop_at_the_limit() {
    let dir = std::env::temp_dir().join(format!("mds-fx-many-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..12 {
        let next = format!("#include \"f{}.fxsub\"\n", i + 1);
        std::fs::write(dir.join(format!("f{i}.fxsub")), next.repeat(3)).unwrap();
    }
    std::fs::write(dir.join("f12.fxsub"), "float q;\n").unwrap();
    let access = Access::within([&dir]).unwrap();
    let top = dir.join("f0.fxsub");
    let start = std::time::Instant::now();
    let error = access.enter(|| Effect::parse_file(&top)).unwrap_err();
    let spent = start.elapsed();
    assert!(error.refused, "{error}");
    assert!(spent.as_secs_f32() < 1.0, "{spent:?}");
    let refused = access.take_refused();
    assert_eq!(refused.len(), 1);
    assert_eq!(
        (&refused[0].path, refused[0].reason),
        (&top, Reason::Includes)
    );
    let bytes = std::fs::read(&top).unwrap();
    let includes = access.enter(|| resolved_includes(&top, &bytes, &Options::default()));
    assert_eq!(includes.len(), MAX_INCLUDES);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Few includes of a long file: the text counts each time, and that of the effect too.
#[test]
fn long_text_stops_at_the_limit() {
    let dir = std::env::temp_dir().join(format!("mds-fx-long-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let part = 8 << 20;
    let mut line = "/".repeat(1023);
    line.push('\n');
    std::fs::write(dir.join("part.fxsub"), line.repeat(part / 1024)).unwrap();
    let top = dir.join("top.fx");
    let access = Access::within([&dir]).unwrap();
    let read = |includes: usize| {
        std::fs::write(&top, "#include \"part.fxsub\"\n".repeat(includes)).unwrap();
        access.enter(|| preprocess_file(&top, &Options::default()))
    };
    assert!(read(MAX_EFFECT / part - 1).is_ok());
    assert_eq!(access.take_refused(), []);
    assert!(read(MAX_EFFECT / part).unwrap_err().refused);
    assert_eq!(access.take_refused()[0].reason, Reason::Includes);
    assert!(preprocess_file(&top, &Options::default()).is_ok());
    let file = std::fs::File::create(&top).unwrap();
    file.set_len(MAX_EFFECT as u64 + 1).unwrap();
    let error = access.enter(|| preprocess_file(&top, &Options::default()));
    assert!(error.unwrap_err().refused);
    std::fs::remove_dir_all(dir).unwrap();
}

/// The folder of the effect is asked first, that of the including file second; finding the file
/// in the second leaves nothing to report about the first, whether or not the file is there too.
#[test]
fn an_include_found_beside_the_including_file_is_no_refusal() {
    let dir = std::env::temp_dir().join(format!("mds-fx-beside-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("in/sub")).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write("in/a.fx", "#include \"sub/b.fxsub\"\n");
    write("in/sub/b.fxsub", "#include \"..\\common.fxsub\"\n");
    write("in/common.fxsub", "float inside;\n");
    let access = Access::within([dir.join("in")]).unwrap();
    let read = || preprocess_file(&dir.join("in/a.fx"), &Options::default());
    assert!(access.enter(read).unwrap().text.contains("inside"));
    assert_eq!(access.take_refused(), []);
    write("common.fxsub", "float outside;\n");
    assert!(read().unwrap().text.contains("outside"));
    assert!(access.enter(read).unwrap().text.contains("inside"));
    assert_eq!(access.take_refused(), []);
    std::fs::remove_dir_all(dir).unwrap();
}
