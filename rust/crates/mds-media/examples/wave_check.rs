//! WAV のチャンク、読み込み結果、波形とシーク位置をファイル名順に出力する。
use mds_media::wav::{scan_data_chunk, Reject, Wave, CB_SIZE};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

fn dump(dir: &Path, mut out: impl Write) -> io::Result<()> {
    let mut files = fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    files.sort();
    for file in files
        .iter()
        .filter(|p| p.extension().is_some_and(|x| x == "wav"))
    {
        let data = fs::read(file)?;
        out.write_all(b"file ")?;
        out.write_all(file.file_name().unwrap().as_encoded_bytes())?;
        writeln!(out)?;
        match scan_data_chunk(&data, 36) {
            Some(c) => writeln!(out, "scan ok {} {}", c.size, c.offset)?,
            None => writeln!(out, "scan fail")?,
        }
        let loaded = Wave::from_bytes(data);
        writeln!(out, "loaded {}", u8::from(loaded.is_ok()))?;
        writeln!(
            out,
            "message {}",
            if matches!(loaded, Err(Reject::NotPcm)) {
                "This is not WAVE(PCM) file"
            } else {
                "none"
            }
        )?;
        let Ok(wave) = loaded else { continue };
        let f = wave.format;
        writeln!(
            out,
            "format 1 {} {} {} {} {} {CB_SIZE}",
            f.channels, f.samples_per_sec, f.avg_bytes_per_sec, f.block_align, f.bits_per_sample
        )?;
        writeln!(out, "data {} {}", wave.data.size, wave.data.offset)?;
        let size = wave.buffer_bytes();
        writeln!(out, "buffer_bytes {size} {size}")?;
        writeln!(out, "failures {}", wave.read_failures)?;
        writeln!(out, "columns {}", wave.waveform_max.len())?;
        for (label, values) in [("max", &wave.waveform_max), ("min", &wave.waveform_min)] {
            write!(out, "{label}")?;
            for v in values.iter() {
                write!(out, " {v}")?;
            }
            writeln!(out)?;
        }
        for frame in [0, 1, 2, 7, 15, 29, 30, 101] {
            writeln!(
                out,
                "seek {frame} {}",
                wave.seek_offset(f64::from(frame) / 30.0)
            )?;
        }
    }
    out.flush()
}

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [dir] = args.as_slice() else {
        eprintln!("usage: wave_check <dir-with-wav-files>");
        return 2.into();
    };
    match dump(Path::new(dir), io::BufWriter::new(io::stdout().lock())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("wave_check: {e}");
            ExitCode::FAILURE
        }
    }
}

#[test]
fn report_matches_windows_loader() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/media");
    let mut actual = Vec::new();
    dump(&root.join("wav"), &mut actual).unwrap();
    assert_eq!(
        String::from_utf8(actual).unwrap(),
        fs::read_to_string(root.join("wave-dump.txt")).unwrap()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn report_keeps_the_cp932_file_name() {
    use std::os::unix::ffi::OsStrExt;
    let dir = std::env::temp_dir().join(format!("wave-path-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let name = std::ffi::OsStr::from_bytes(b"\x89\xb9\x90\xba.wav");
    fs::write(dir.join(name), b"broken").unwrap();
    let mut report = Vec::new();
    dump(&dir, &mut report).unwrap();
    assert!(report.starts_with(b"file \x89\xb9\x90\xba.wav\n"));
    fs::remove_dir_all(dir).unwrap();
}
