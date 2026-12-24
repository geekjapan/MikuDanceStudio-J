//! `playback.set` and `playback.advance`: playing, and the time that passes without a window.

use super::super::edit::busy;
use super::super::handles::fail;
use super::load::refused;
use super::{alone, Alone, Fail, Op, Stage, When};
use crate::agent::read::scene::{playback_state, playback_type};
use crate::agent::read::shared;
use crate::agent::values::real;
use crate::editor::Editor;
use crate::playback::{Options, Pass, Playback};
use crate::revision::Conn;
use crate::transact::guarded;
use mds_agent::args::{Int, Types};
use mds_agent::error::Code;
use mds_agent::{args, real};
use mds_doc::Command;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[alone::<PlaybackSet>(), alone::<PlaybackAdvance>()];

args! {
    /// 再生と停止、再生範囲、繰返しを変える。画面なしでは、再生を始めてから playback.advance で時刻を進める
    pub struct PlaybackSet {
        /// 再生するか、止めるか。ほかの引数を適用した後に行う
        playing: Option<bool>,
        /// 始めのフレーム
        start_frame: Option<Int<0, 99_999>>,
        /// 終わりのフレーム。0 は最後のキーまで
        stop_frame: Option<Int<0, 99_999>>,
        /// start_frame でなく、現在フレームから始める。繰返しは start_frame へ戻る
        from_current: Option<bool>,
        /// 止めた位置へ現在フレームを移す
        stop_at_playhead: Option<bool>,
        /// 繰返し
        r#loop: Option<bool>,
    }
    /// 画面なしの時刻を決めた回数だけ進め、再生か物理を動かす。停止中は物理だけが進む。終わりのフレームは、出る前に停止か繰返しになることが多い。そこまで見るには playback.set の stop_frame を 1 つ後にする
    pub struct PlaybackAdvance {
        /// 進める回数。再生が終わりに届くと、残りは進めない
        frames: Int<1, 10_000>,
        /// 1 秒あたりの回数。30 なら、1 回でタイムラインの 1 フレーム
        fps: real!(1.0, 1000.0) = 30.0,
    }
}

/// Playing is no bar to these two, as recording is.
fn is_free(editor: &Editor) -> Result<(), Fail> {
    let why = busy(editor).filter(|e| e.code != Code::Playing);
    why.map_or(Ok(()), Err)
}

/// The time of the last pass of the scene, which is the time without a window.
fn time(editor: &Editor) -> u64 {
    editor.last_pump_ms.unwrap_or(0)
}

impl Alone for PlaybackSet {
    const NAME: &'static str = "playback.set";
    const RETURNS: &'static str = "{changed:bool, state:PlaybackState}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        playback_type(types);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        is_free(stage.editor)?;
        let was = stage.editor.playing();
        let playing = self.playing.unwrap_or(was);
        let greyed = [
            ("start_frame", self.start_frame.is_some()),
            ("stop_frame", self.stop_frame.is_some()),
            ("from_current", self.from_current.is_some()),
            ("stop_at_playhead", self.stop_at_playhead.is_some()),
        ];
        if let Some((at, _)) = greyed.iter().find(|(_, given)| *given && was && playing) {
            let message = "再生中は変えられません。止めてよければ、playing:false と一緒に渡します";
            return Err(fail(Code::Playing, at, message));
        }
        let old = stage.editor.options;
        let new = Options {
            looped: self.r#loop.unwrap_or(old.looped),
            stop_at_playhead: self.stop_at_playhead.unwrap_or(old.stop_at_playhead),
            from_current: self.from_current.unwrap_or(old.from_current),
            start_frame: self.start_frame.map_or(old.start_frame, |f| f as i32),
            stop_frame: self.stop_frame.map_or(old.stop_frame, |f| f as i32),
        };
        let set = |editor: &mut Editor, conn: &mut Conn| {
            if new == old {
                return Ok(());
            }
            editor.transact(conn, |tx| {
                let done = tx.run(Command::SetPlayback {
                    looped: new.looped,
                    return_to_start: new.stop_at_playhead,
                    from_current: new.from_current,
                    start_frame: new.start_frame,
                    stop_frame: new.stop_frame,
                });
                done.map_err(|e| e.to_string())
            })
        };
        // The playback may fail to start, and an edit taken back would still be two revisions. So
        // the settings come last, once it is known that they are not refused.
        let mut trial = stage.conn.clone();
        trial.dry_run = true;
        set(stage.editor, &mut trial).map_err(|e| stage.refused(e))?;

        let now = time(stage.editor);
        let mut frame = stage.editor.shown_frame();
        if playing != was {
            let t = &stage.editor.doc.pmm.timeline;
            let current = t.current_frame;
            frame = match stage.editor.playback {
                Some(p) => p.stop_frame(&new, current).max(0) as u32,
                None => Playback::start(&new, current, t.last_registered_frame, now).frame(),
            };
            if !stage.is_dry() {
                let toggle = |e: &mut Editor| {
                    e.options = new;
                    let done = guarded(|| e.toggle_play(now));
                    e.options = old;
                    done
                };
                let done = stage.editor.look(stage.conn, toggle);
                done.map_err(|e| stage.refused(e))?;
                // The playback counts its time from here.
                *stage.late = 0.0;
            }
        }
        if !stage.is_dry() {
            set(stage.editor, stage.conn).map_err(|e| stage.refused(e))?;
        }
        let last = stage.editor.doc.pmm.timeline.last_registered_frame;
        let end = new.end_frame(last);
        if end < new.start_frame {
            let message = format!("終わりのフレーム {end} が start_frame より前なので、start_frame から再生すると、すぐに終わりに届きます");
            stage.warn("EMPTY_RANGE", &message, "stop_frame");
        }
        Ok(json!({
            "changed": new != old || playing != was,
            "state": playback_state(&new, last, playing, frame),
        }))
    }
}

impl Alone for PlaybackAdvance {
    const NAME: &'static str = "playback.advance";
    const RETURNS: &'static str = "{frame:Frame, seconds:real, playing:bool, looped:int}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
    }

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        is_free(stage.editor)?;
        let from = time(stage.editor);
        let options = stage.editor.options;
        let mut frame = stage.editor.current_frame();
        let mut playback = stage.editor.playback;
        let (mut now, mut late, mut looped) = (from, *stage.late, 0);
        let mut passes = Vec::new();
        for _ in 0..self.frames {
            // Rounded up, so that ten frames reach the tenth, but for what is only the error of
            // the sums.
            let step = 1000.0 / f64::from(self.fps) - late;
            let whole = (step - 1e-6).ceil();
            late = whole - step;
            now += whole as u64;
            passes.push(now);
            match playback.as_mut().map(|p| p.pass(&options, now)) {
                None | Some(Pass::Playing) => {}
                Some(Pass::Looped) => {
                    looped += 1;
                    // It counts its time from here again.
                    late = 0.0;
                }
                Some(Pass::Stopped) => {
                    let end = playback.take().expect("it just passed");
                    frame = end.stop_frame(&options, frame as i32).max(0) as u32;
                    break;
                }
            }
        }
        if !stage.is_dry() {
            stage.passed = true;
            let before = stage.editor.snapshot();
            let run = |e: &mut Editor| guarded(|| passes.iter().try_for_each(|&now| e.pump(now)));
            if let Err(e) = stage.editor.look(stage.conn, run) {
                // A snapshot holds no playback: the scene comes back at rest.
                let playing = stage.editor.playing();
                if playing {
                    let _ = guarded(|| stage.editor.toggle_play(now));
                }
                stage.editor.restore(before).map_err(refused)?;
                let mut e = stage.refused(e);
                if playing {
                    e.message += "。再生は止めました";
                }
                return Err(e);
            }
            *stage.late = late;
        }
        Ok(json!({
            "changed": true,
            "frame": playback.map_or(frame, |p| p.frame()),
            "seconds": real((now - from) as f32 / 1000.0),
            "playing": playback.is_some(),
            "looped": looped,
        }))
    }
}
