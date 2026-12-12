//! WAV playback in step with the timeline, and the byte arithmetic the recording shares.
//!
//! The C++ streams the WAV to DirectSound: `WaveSeekAndFeed` (`src/app/subsystem_init.cpp:214`)
//! seeks the file to a time and starts the feed thread, `WaveStartPlayback` after
//! `CloseDataFile` stops it. Its callers:
//!
//! * play (`ApplyPlaybackRangeEdits`, `src/window/command_frame_edit.cpp:622`): from the play
//!   start time, unless menu 297 is checked; the play button while playing stops it;
//! * past the end (`PlayingBeyondEnd`, `src/app/playback_catchup.cpp:244`): stops, and with loop
//!   on starts again at the loop start unless 297 is checked;
//! * a frame move with menu 284 checked (`RefreshTimeline`, `src/window/ui_frame_step.cpp:132`,
//!   and the frame strip, `src/window/ui_mouse_misc.cpp:211`): `WaveRestartAt` from the frame
//!   before, `(u32)(frame - 1) / 30.0` seconds, for the 33 ms of timer 100 (`HandleTimer100`,
//!   `src/window/ui_control_text.cpp:75`, closes the file).
//!
//! Menu 284 is `wavPlaysOnFrameMove`; menu 297 is the byte the C++ calls
//! `automaticFrameAdvanceEnabled`, which only gates these seeks: it mutes the WAV.
//!
//! メニュー設定とデバイスはウィンドウのスレッドごとに保持する。
//! [`open_device`] の後は出力コールバックと同じ再生区間を [`playing`] で確認できる。
//! [`stop`] は出力の書き込みを待って区間を消す。デバイスを閉じるのは [`close_device`]。

use mds_media::wav::Wave;
use std::cell::RefCell;
use std::ops::Range;
use std::sync::{Arc, Mutex, Weak};

/// Timer 100 of `WaveRestartAt` (`SetTimer(hwnd, 0x64, 0x21, 0)`): how long a frame move plays.
pub const FRAME_MOVE_SECONDS: f64 = 0.033;

/// What the output plays: these bytes of the WAV's data chunk ([`Wave::pcm`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Play {
    pub bytes: Range<usize>,
}

/// The byte of the data chunk at `seconds`: the offset `WaveSeekAndFeed` seeks to
/// ([`Wave::seek_offset`]) less the chunk's own, within the chunk. A time past the end (the
/// C++ frame move from frame 0 asks for `(u32)-1 / 30` seconds) is the end.
pub fn byte_at(wave: &Wave, seconds: f64) -> usize {
    let len = wave.pcm().len();
    // `seek_offset` truncates to i32 as the C++ does; past that no file is that long.
    if f64::from(wave.format.avg_bytes_per_sec) * seconds >= f64::from(i32::MAX) {
        return len;
    }
    // seek_offset がヘッダー位置を加える際の i32 の折り返しを戻す。
    let at = wave.seek_offset(seconds).wrapping_sub(wave.data.offset);
    (at.max(0) as usize).min(len)
}

/// The time of a frame move's sound: the frame before `frame`, unsigned as the C++ takes it.
pub fn frame_move_seconds(frame: u32) -> f64 {
    f64::from(frame.wrapping_sub(1)) / 30.0
}

/// The bytes of recorded frame `k` (0 is the first) of a recording at `fps` whose sound starts
/// at byte `start` of the data chunk: whole blocks from `k / fps` to `(k + 1) / fps` seconds
/// after the start, within the chunk.
pub fn frame_bytes(wave: &Wave, start: usize, k: u32, fps: f32) -> Range<usize> {
    let block = u64::from(wave.format.block_align.max(1));
    let rate = f64::from(wave.format.samples_per_sec);
    let at = |k: u32| {
        let blocks = (f64::from(k) * rate / f64::from(fps)) as u64;
        (start as u64 + blocks * block).min(wave.pcm().len() as u64) as usize
    };
    at(k)..at(k + 1)
}

#[derive(Default)]
struct Player {
    on_frame_move: bool,
    muted: bool,
    volume_db100: i32,
    feed: Arc<Mutex<Feed>>,
    #[cfg(feature = "audio")]
    stream: Option<cpal::Stream>,
}

#[derive(Default)]
enum Feed {
    #[default]
    Idle,
    Playing {
        wave: Weak<Wave>,
        bytes: Range<usize>,
        #[cfg(feature = "audio")]
        position: u64,
        #[cfg(feature = "audio")]
        gain: f32,
    },
    Unavailable,
}

thread_local! {
    static PLAYER: RefCell<Player> = RefCell::default();
}

fn with_feed<T>(f: impl FnOnce(&mut Feed) -> T) -> T {
    PLAYER.with_borrow(|p| f(&mut p.feed.lock().unwrap_or_else(|e| e.into_inner())))
}

/// Menu 284 (`MDS_CMD_TOGGLE_WAVE_ON_FRAME`): a frame move plays the WAV briefly.
pub fn on_frame_move() -> bool {
    PLAYER.with_borrow(|p| p.on_frame_move)
}

pub fn set_on_frame_move(on: bool) {
    PLAYER.with_borrow_mut(|p| p.on_frame_move = on);
}

/// Menu 297 (`MDS_CMD_TOGGLE_WAVE_DISABLED`): the WAV does not play.
pub fn muted() -> bool {
    PLAYER.with_borrow(|p| p.muted)
}

pub fn set_muted(on: bool) {
    PLAYER.with_borrow_mut(|p| p.muted = on);
}

/// SetFrameNormalized (0x4C2B80)。元の float 格納と整数への切り捨てを再現する。
/// IDirectSoundBuffer の +0x3C (x86) / +0x78 (x64) は SetVolume、単位は 1/100 dB。
fn volume_db100(level: u8) -> i32 {
    match level {
        0 => -10_000,
        100.. => 0,
        _ => {
            let fraction = (f64::from(level) / 100.) as f32;
            let log = f64::from(fraction).log10() as f32;
            (f64::from(log) * f64::from(33.2f32) * 100.) as i32
        }
    }
}

#[cfg(feature = "audio")]
fn output_gain(db100: i32) -> f32 {
    if db100 == -10_000 {
        0.
    } else {
        10.0f32.powf(db100 as f32 / 2000.)
    }
}

/// 再生中は読み出し位置を保ったまま次の出力バッファから変更する。
pub(crate) fn set_volume(level: u8) {
    let db100 = volume_db100(level);
    PLAYER.with_borrow_mut(|p| p.volume_db100 = db100);
    #[cfg(feature = "audio")]
    with_feed(|feed| {
        if let Feed::Playing { gain, .. } = feed {
            *gain = output_gain(db100);
        }
    });
}

/// 出力中の区間。デバイスを開く前は、最後に指定した区間を返す。
pub fn playing() -> Option<Play> {
    with_feed(|feed| match feed {
        Feed::Playing { wave, bytes, .. } if wave.strong_count() != 0 => Some(Play {
            bytes: bytes.clone(),
        }),
        _ => None,
    })
}

/// WAV の所有者が残っている間、指定した区間を再生する。
pub fn play(wave: &Arc<Wave>, bytes: Range<usize>) {
    with_feed(|feed| {
        if matches!(feed, Feed::Unavailable) {
            return;
        }
        let fmt = wave.format;
        let block = usize::from(fmt.block_align);
        if fmt.samples_per_sec == 0
            || fmt.channels == 0
            || !matches!(fmt.bits_per_sample, 8 | 16 | 24 | 32)
            || block != usize::from(fmt.channels) * usize::from(fmt.bits_per_sample / 8)
        {
            *feed = Feed::Idle;
            return;
        }
        let align = |n: usize| n.min(wave.pcm().len()) / block * block;
        let start = align(bytes.start);
        *feed = Feed::Playing {
            wave: Arc::downgrade(wave),
            bytes: start..align(bytes.end).max(start),
            #[cfg(feature = "audio")]
            position: 0,
            #[cfg(feature = "audio")]
            gain: PLAYER.with_borrow(|p| output_gain(p.volume_db100)),
        };
    });
}

/// コールバックが出力中なら、そのバッファの書き込みが終わってから停止する。
pub fn stop() {
    with_feed(|feed| {
        if matches!(feed, Feed::Playing { .. }) {
            *feed = Feed::Idle;
        }
    });
}

/// Play from `seconds` to the end (play, and the loop restart), unless 297 mutes the WAV.
pub fn play_from(wave: Option<&Arc<Wave>>, seconds: f32) {
    if let Some(w) = wave.filter(|_| !muted()) {
        play(w, byte_at(w, f64::from(seconds))..w.pcm().len());
    } else {
        stop();
    }
}

/// A frame move to `frame`: with 284 checked and 297 not, the 33 ms from the frame before.
pub fn frame_moved(wave: Option<&Arc<Wave>>, frame: u32) {
    if let Some(w) = wave.filter(|_| on_frame_move() && !muted()) {
        let start = byte_at(w, frame_move_seconds(frame));
        let duration = byte_at(w, FRAME_MOVE_SECONDS);
        play(w, start..start + duration);
    }
}

/// デバイスを開き直す。失敗した場合は、次に開けるまで再生を開始しない。
pub fn open_device() -> Result<(), String> {
    close_device();
    #[cfg(feature = "audio")]
    {
        PLAYER.with_borrow_mut(|p| {
            let feed = Arc::default();
            let stream = device::open(Arc::clone(&feed))?;
            p.feed = feed;
            p.stream = Some(stream);
            Ok(())
        })
    }
    #[cfg(not(feature = "audio"))]
    Err("built without the audio feature".into())
}

pub fn close_device() {
    with_feed(|feed| *feed = Feed::Unavailable);
    #[cfg(feature = "audio")]
    PLAYER.with_borrow_mut(|p| p.stream = None);
}

#[cfg(feature = "audio")]
mod device {
    use super::Feed;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};
    use std::sync::{Arc, Mutex};

    pub(super) fn open(feed: Arc<Mutex<Feed>>) -> Result<cpal::Stream, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no audio output device")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let config = supported.config();
        let stream = match supported.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, &config, feed),
            SampleFormat::I16 => build::<i16>(&device, &config, feed),
            SampleFormat::U16 => build::<u16>(&device, &config, feed),
            SampleFormat::I32 => build::<i32>(&device, &config, feed),
            f => Err(format!("audio output format {f} is not supported")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(stream)
    }

    fn build<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        config: &StreamConfig,
        feed: Arc<Mutex<Feed>>,
    ) -> Result<cpal::Stream, String> {
        let (rate, channels) = (config.sample_rate, usize::from(config.channels));
        let errors = Arc::clone(&feed);
        device
            .build_output_stream(
                *config,
                move |out: &mut [T], _| {
                    let mut f = feed.lock().unwrap_or_else(|e| e.into_inner());
                    f.fill(out, rate, channels);
                },
                move |e| {
                    if matches!(
                        e.kind(),
                        ErrorKind::DeviceNotAvailable
                            | ErrorKind::HostUnavailable
                            | ErrorKind::StreamInvalidated
                    ) {
                        *errors.lock().unwrap_or_else(|e| e.into_inner()) = Feed::Unavailable;
                    }
                    eprintln!("mds-app: audio: {e}");
                },
                None,
            )
            .map_err(|e| e.to_string())
    }

    impl Feed {
        pub(super) fn fill<T: SizedSample + FromSample<f32>>(
            &mut self,
            out: &mut [T],
            rate: u32,
            channels: usize,
        ) {
            out.fill(T::EQUILIBRIUM);
            let Self::Playing {
                wave,
                bytes,
                position,
                gain,
            } = self
            else {
                return;
            };
            let Some(wave) = wave.upgrade() else {
                *self = Self::Idle;
                return;
            };
            let pcm = &wave.pcm()[bytes.clone()];
            let fmt = wave.format;
            let block = usize::from(fmt.block_align);
            let width = usize::from(fmt.bits_per_sample / 8);
            // 出力レートを分母にした整数で進め、バッファ境界や最終サンプルの丸め誤差を避ける。
            let end = (pcm.len() / block) as u64 * u64::from(rate);
            for frame in out.chunks_mut(channels) {
                if *position >= end {
                    break;
                }
                let at = (*position / u64::from(rate)) as usize * block;
                let source = &pcm[at..at + block];
                for (c, sample) in frame.iter_mut().enumerate() {
                    let i = c.min(usize::from(fmt.channels) - 1) * width;
                    let v = match source[i..i + width] {
                        [a] => (f32::from(a) - 128.0) / 128.0,
                        [a, b] => f32::from(i16::from_le_bytes([a, b])) / 32768.0,
                        [a, b, c] => i32::from_le_bytes([0, a, b, c]) as f32 / 2147483648.0,
                        [a, b, c, d] => i32::from_le_bytes([a, b, c, d]) as f32 / 2147483648.0,
                        _ => unreachable!(),
                    };
                    *sample = T::from_sample(v * *gain);
                }
                *position += u64::from(fmt.samples_per_sec);
            }
            if *position >= end {
                *self = Self::Idle;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(seconds: u32) -> Arc<Wave> {
        pcm(44100, 16, 2, &vec![0; 44100 * 4 * seconds as usize])
    }

    fn pcm(rate: u32, bits: u16, channels: u16, bytes: &[u8]) -> Arc<Wave> {
        let data = bytes.len() as u32;
        let block = channels * (bits / 8);
        let mut f = b"RIFF".to_vec();
        f.extend((36 + data).to_le_bytes());
        f.extend(b"WAVEfmt ");
        f.extend(16u32.to_le_bytes());
        f.extend(1u16.to_le_bytes());
        f.extend(channels.to_le_bytes());
        f.extend(rate.to_le_bytes());
        f.extend((rate * u32::from(block)).to_le_bytes());
        f.extend(block.to_le_bytes());
        f.extend(bits.to_le_bytes());
        f.extend(b"data");
        f.extend(data.to_le_bytes());
        f.extend_from_slice(bytes);
        Arc::new(Wave::from_bytes(f).unwrap())
    }

    #[test]
    fn volume_follows_the_original_float_stores_and_truncation() {
        for (level, db100) in [
            (0, -10_000),
            (1, -6640),
            (2, -5640),
            (5, -4319),
            (10, -3320),
            (15, -2735),
            (20, -2320),
            (25, -1998),
            (33, -1598),
            (40, -1321),
            (50, -999),
            (60, -736),
            (70, -514),
            (75, -414),
            (80, -321),
            (85, -234),
            (90, -151),
            (99, -14),
            (100, 0),
            (255, 0),
        ] {
            assert_eq!(volume_db100(level), db100, "{level}");
        }
    }

    #[cfg(feature = "audio")]
    #[test]
    fn slider_updates_the_running_wave_without_seeking_or_changing_recorded_pcm() {
        use crate::ui::{view, Ctx};
        let mut editor = crate::editor::Editor::empty();
        let mut status = String::new();
        let mut ctx = Ctx {
            editor: &mut editor,
            now_ms: 0,
            egui: Some(egui::Context::default()),
            viewport: None,
            status: &mut status,
        };
        // 旧版では上端 0 が最大音量。読み込み前の指定も再生開始時に反映する。
        view::set_frame_volume(&mut ctx, 50).unwrap();
        let source: Vec<_> = [192u8, 64, 160, 32]
            .into_iter()
            .cycle()
            .take(8000)
            .collect();
        let w = pcm(8000, 8, 1, &source);
        ctx.editor.wave = Some(w.clone());
        ctx.editor.options.stop_frame = 4;
        ctx.editor.options.looped = true;
        ctx.editor.toggle_play(0).unwrap();
        let next = || {
            let mut out = [0f32];
            with_feed(|f| f.fill(&mut out, 8000, 1));
            out[0]
        };
        assert!((next() - 0.15829602).abs() < 1e-6);
        view::set_frame_volume(&mut ctx, 100).unwrap();
        assert_eq!(next(), 0.);
        view::set_frame_volume(&mut ctx, 0).unwrap();
        assert_eq!(next(), 0.25);
        view::set_frame_volume(&mut ctx, 75).unwrap();
        assert!((next() + 0.07517289).abs() < 1e-6);
        assert!(ctx.editor.playing());
        assert_eq!(w.pcm(), source);
        assert!(!ctx.editor.modified);
        // ループ時の再開とフレーム送りは同じ音量を使う。
        ctx.editor.pump(0).unwrap();
        ctx.editor.pump(500).unwrap();
        assert!(ctx.editor.playing());
        assert!((next() - 0.05011526).abs() < 1e-6);
        ctx.editor.toggle_play(501).unwrap();
        assert_eq!(next(), 0.);
        set_on_frame_move(true);
        frame_moved(Some(&w), 1);
        assert!((next() - 0.05011526).abs() < 1e-6);
        set_muted(true);
        play_from(Some(&w), 0.);
        view::set_frame_volume(&mut ctx, 0).unwrap();
        assert_eq!(next(), 0.);
    }

    #[test]
    fn bytes_follow_the_seek_of_the_cpp() {
        let w = wave(2);
        assert_eq!(w.data.offset, 44);
        // 30 frames is one second: 176400 bytes, a whole number of 4-byte blocks.
        assert_eq!(byte_at(&w, 1.0), 176_400);
        // 1/30 s is 5880 bytes; the frame 7 time rounds down to a block.
        let t = 7.0 / 30.0;
        assert_eq!(byte_at(&w, t), (w.seek_offset(t) - 44) as usize);
        assert_eq!(byte_at(&w, t) % 4, 0);
        assert_eq!(byte_at(&w, 99.0), w.pcm().len());
        let near_limit = f64::from(i32::MAX - 3) / 176_400.0;
        assert_eq!(byte_at(&w, near_limit), w.pcm().len());
        assert_eq!(byte_at(&w, frame_move_seconds(0)), w.pcm().len());
        assert_eq!(frame_move_seconds(31), 1.0);
    }

    #[test]
    fn recorded_frames_take_whole_blocks_of_their_time() {
        let w = wave(2);
        // 44100 / 30 = 1470 sample frames per video frame.
        assert_eq!(frame_bytes(&w, 0, 0, 30.0), 0..5880);
        assert_eq!(frame_bytes(&w, 0, 1, 30.0), 5880..11760);
        // At 24 fps a frame is 1837.5 samples: the boundaries truncate, so the sizes alternate.
        let sizes: Vec<usize> = (0..4).map(|k| frame_bytes(&w, 0, k, 24.0).len()).collect();
        assert_eq!(sizes, [1837 * 4, 1838 * 4, 1837 * 4, 1838 * 4]);
        // From a start byte, and never past the chunk.
        assert_eq!(frame_bytes(&w, 176_400, 0, 30.0), 176_400..182_280);
        assert_eq!(frame_bytes(&w, 0, 59, 30.0).end, w.pcm().len());
        assert!(frame_bytes(&w, 0, 60, 30.0).is_empty());
    }

    #[test]
    fn play_mute_and_frame_moves() {
        let w = wave(2);
        play_from(Some(&w), 1.0);
        assert_eq!(playing().unwrap().bytes, 176_400..w.pcm().len());
        stop();
        assert_eq!(playing(), None);
        // 284 off: a frame move is silent.
        frame_moved(Some(&w), 31);
        assert_eq!(playing(), None);
        set_on_frame_move(true);
        frame_moved(Some(&w), 31);
        // 33 ms at 176400 bytes per second, block-aligned: 5821.2 -> 5820.
        assert_eq!(playing().unwrap().bytes, 176_400..176_400 + 5820);
        stop();
        set_muted(true);
        frame_moved(Some(&w), 31);
        play_from(Some(&w), 0.0);
        assert_eq!(playing(), None, "297 mutes both");
        set_muted(false);
        play_from(None, 0.0);
        assert_eq!(playing(), None, "no WAV, nothing plays");
    }

    #[test]
    fn frame_preview_is_33_ms_even_at_fractional_start_times() {
        let w = pcm(48000, 16, 2, &[0; 16000]);
        set_on_frame_move(true);
        frame_moved(Some(&w), 2);
        assert_eq!(playing().unwrap().bytes, 6400..12736);
    }

    #[cfg(feature = "audio")]
    #[test]
    fn pcm_widths_channels_and_end_of_range() {
        for (bits, bytes) in [
            (8, &[0, 192][..]),
            (16, &[0, 128, 0, 64]),
            (24, &[0, 0, 128, 0, 0, 64]),
            (32, &[0, 0, 0, 128, 0, 0, 0, 64]),
        ] {
            for channels in [1, 2] {
                let w = pcm(44100, bits, channels, bytes);
                play(&w, 0..usize::MAX);
                let mut out = [1.0; 6];
                with_feed(|f| f.fill(&mut out, 44100, 2));
                let expected = if channels == 1 {
                    [-1.0, -1.0, 0.5, 0.5, 0.0, 0.0]
                } else {
                    [-1.0, 0.5, 0.0, 0.0, 0.0, 0.0]
                };
                assert_eq!(out, expected, "{bits} bit, {channels} ch");
                assert_eq!(playing(), None);
            }
        }
    }

    #[cfg(feature = "audio")]
    #[test]
    fn resampling_stops_at_the_same_sample_across_buffers() {
        let w = pcm(44100, 8, 1, &[192; 8820]);
        play_from(Some(&w), 0.0);
        let mut out = [0i16; 9601];
        for chunk in out.chunks_mut(137) {
            with_feed(|f| f.fill(chunk, 48000, 1));
        }
        assert!(out[..9600].iter().all(|&s| s == 16384));
        assert_eq!(out[9600], 0);
        assert_eq!(playing(), None);
    }

    #[cfg(feature = "audio")]
    #[test]
    fn stop_publishes_the_in_flight_write_and_silences_the_next_buffer() {
        use std::sync::{
            atomic::{AtomicI16, Ordering},
            mpsc,
        };

        let w = pcm(44100, 8, 1, &[192; 100]);
        let last = AtomicI16::new(0);
        let shared = PLAYER.with_borrow(|p| p.feed.clone());
        let (tx, rx) = mpsc::channel();
        let (resume, stopped) = mpsc::channel();
        play_from(Some(&w), 0.0);
        std::thread::scope(|scope| {
            let last_written = &last;
            scope.spawn(move || {
                let mut out = [0i16; 4];
                {
                    let mut f = shared.lock().unwrap();
                    tx.send(()).unwrap();
                    f.fill(&mut out, 44100, 1);
                    last_written.store(out[3], Ordering::Relaxed);
                }
                stopped.recv().unwrap();
                shared.lock().unwrap().fill(&mut out, 44100, 1);
                assert_eq!(out, [0; 4]);
            });
            rx.recv().unwrap();
            stop();
            resume.send(()).unwrap();
            assert_eq!(last.load(Ordering::Relaxed), 16384);
        });
        assert_eq!(playing(), None);
    }
}
