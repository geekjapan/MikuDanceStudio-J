//! VSQ の口パク変換結果と、選択した言語のメッセージを保存する。
#[path = "support/dump.rs"]
mod dump;

use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [file, model, lang, prefix] = args.as_slice() else {
        eprintln!("usage: vsq_check <file.vsq> <model> <jp|en> <out-prefix>");
        return 2.into();
    };
    let Some(morphs) = model.to_str().and_then(dump::model) else {
        eprintln!("unknown model {}", model.to_string_lossy());
        return 2.into();
    };
    let Some(txt) = mds_vsq::txt_file(file.as_ref()) else {
        eprintln!("vsq_check: expected a .vsq path");
        return 2.into();
    };
    let output = |suffix: &str| {
        let mut path = prefix.clone();
        path.push(suffix);
        path
    };
    let save = || {
        let run = mds_vsq::lip_sync(&fs::read(file)?, &morphs);
        fs::write(txt, &run.txt)?;
        fs::write(output(".txt"), &run.txt)?;
        fs::write(output(".dump"), dump::render(&run, lang == "en"))
    };
    match save() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vsq_check: {e}");
            ExitCode::FAILURE
        }
    }
}
