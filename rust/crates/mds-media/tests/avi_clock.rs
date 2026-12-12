//! 旧版がフレーム決定に使う avifil32 の時間変換を、実際の非圧縮 AVI と照合する。
#![cfg(windows)]

use mds_media::avi::{AviWriter, Config};
use mds_media::movie::Movie;
use std::ffi::c_void;
use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::ptr;

type Stream = *mut c_void;

#[link(name = "avifil32")]
extern "system" {
    fn AVIFileInit();
    fn AVIFileExit();
    fn AVIStreamOpenFromFileW(
        stream: *mut Stream,
        path: *const u16,
        kind: u32,
        index: i32,
        mode: u32,
        handler: *const c_void,
    ) -> i32;
    fn AVIStreamRelease(stream: Stream) -> u32;
    fn AVIStreamTimeToSample(stream: Stream, ms: i32) -> i32;
    fn AVIStreamSampleToTime(stream: Stream, n: i32) -> i32;
}

struct Native(Stream);

impl Drop for Native {
    fn drop(&mut self) {
        // SAFETY: この構造体だけが成功した Open とそれに対応する Init を所有する。
        unsafe {
            AVIStreamRelease(self.0);
            AVIFileExit();
        }
    }
}

fn native(file: &std::path::Path) -> Native {
    let path: Vec<_> = file.as_os_str().encode_wide().chain([0]).collect();
    let mut stream = ptr::null_mut();
    // SAFETY: path は呼び出し中有効な NUL 終端 UTF-16。出力は書き込み可能な Stream 一つ。
    unsafe {
        AVIFileInit();
        let hr = AVIStreamOpenFromFileW(
            &mut stream,
            path.as_ptr(),
            u32::from_le_bytes(*b"vids"),
            0,
            0x40,
            ptr::null(),
        );
        if hr != 0 || stream.is_null() {
            AVIFileExit();
            panic!("AVIStreamOpenFromFileW: 0x{hr:08x}");
        }
    }
    Native(stream)
}

#[test]
fn sample_clock_matches_windows_avi_streams() {
    let path = std::env::temp_dir().join(format!("mds-clock-{}.avi", std::process::id()));
    let mut failures = Vec::new();
    for (fps_num, fps_den) in [(15, 1), (24, 1), (25, 1), (30, 1), (60, 1), (30000, 1001)] {
        let cfg = Config {
            width: 8,
            height: 4,
            fps_num,
            fps_den,
            audio: None,
        };
        let mut writer = AviWriter::new(File::create(&path).unwrap(), cfg).unwrap();
        for i in 0..90 {
            writer.write_frame(&[i; 8 * 4 * 3]).unwrap();
        }
        drop(writer.finish().unwrap());
        let movie = Movie::open_path(&path).unwrap();
        let info = movie.info();
        assert_eq!((info.start, info.end), (0, 90));
        let stream = native(&path);
        let mut errors = Vec::new();
        // ストリームの末尾とその直後も調べる。
        for i in 0..=91 {
            // SAFETY: stream はこのスコープの終わりまで解放しない。
            let expected = unsafe { AVIStreamSampleToTime(stream.0, i) };
            if info.sample_to_time(i) != expected {
                errors.push(("sample", i, expected, info.sample_to_time(i)));
            }
        }
        for ms in 0..=6100 {
            // SAFETY: 上記と同じストリームの時刻だけを問い合わせる。
            let expected = unsafe { AVIStreamTimeToSample(stream.0, ms) };
            if info.time_to_sample(ms) != expected {
                errors.push(("ms", ms, expected, info.time_to_sample(ms)));
            }
        }
        if !errors.is_empty() {
            failures.push((
                fps_num,
                fps_den,
                errors.len(),
                errors.into_iter().take(4).collect::<Vec<_>>(),
            ));
        }
    }
    std::fs::remove_file(path).unwrap();
    assert!(
        failures.is_empty(),
        "(frame rate, differences, first inputs with native and Rust values): {failures:?}"
    );
}
