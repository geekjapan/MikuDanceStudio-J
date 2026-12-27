//! `video.record`: the recording of the window, on a copy of the scene and as a job.

use super::super::edit::warning;
use super::super::export::{unwritten, Halt, Later, Made, Output, Plan, Ran, Work, NAMED};
use super::super::handles::fail;
use super::super::job::{Progress, Stop};
use super::super::read::{gpu, has_unregistered, name_blocked, shared};
use super::super::render::{no_gpu, unseen_warning, PUMP};
use super::super::values;
use super::image::{missing, Size, SIDE};
use super::{export, Export, Fail, Op};
use crate::editor::Editor;
use crate::file::{free_space, Pending};
use crate::record::{output_paths, passes, AviFormat, AviSettings, Fault, Recording};
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::error::Code;
use mds_agent::real;
use mds_agent::spec::{Frame, ShotCamera, WritePath};
use mds_doc::Command;
use mds_formats::path::Access;
use mds_media::wav::Wave;
use mds_mmert::{Gpu, Shaders};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub(super) const OPS: &[Op] = &[export::<VideoRecord>()];

/// The largest recording, and how much of the free space one may take.
const LARGEST: u64 = 64 << 30;
const SHARE: f64 = 0.9;

/// Their names have 5 digits. With more, they are not in order any more.
const PICTURES: u32 = 100_000;

args! {
    /// 動画の形式。avi は無圧縮、png_sequence は連番の PNG
    pub enum VideoFormat {
        "avi" => Avi,
        "png_sequence" => Png,
    }
    /// 録画のカメラ。track はカメラのキー、live は画面の今のモードのまま
    pub enum VideoCamera {
        "track" => Track,
        "live" => Live,
    }
    /// 録画の物理。from_start は from のフレームで揺れを始め直して render と同じ絵、live は今の揺れを引き継ぐ
    pub enum VideoPhysics {
        "from_start" => FromStart,
        "live" => Live,
    }
    /// フレームの範囲を動画に書く。png の連番の背景は透明で、エフェクトのある場面では不透明。仕事になるので job で終わりを待つ。元の場面は変えない
    pub struct VideoRecord {
        /// 書くファイル。連番は <幹>_00000.png からの名前になる
        path: WritePath,
        /// 形式。省くと拡張子の .avi か .png で決める
        format: Option<VideoFormat>,
        /// 始めのフレーム
        from: Frame = 0,
        /// 終わりのフレーム。これも書く。省くと最後の登録フレーム
        to: Option<Frame>,
        /// 1 秒に書く枚数。1000 分の 1 まで
        fps: real!(0.001, 1000.0) = 30.0,
        /// 音を入れる。省くと、AVI で WAV があれば入れる
        wave: Option<bool>,
        /// 画像の大きさ。省くと render.size
        size: Option<Size>,
        /// カメラ
        camera: VideoCamera = "track",
        /// 物理
        physics: VideoPhysics = "from_start",
        /// 見つからない素材があっても書く
        allow_missing: bool = false,
        /// 同じ名前のファイルを置き換えてよい
        overwrite: bool = false,
    }
}

impl Export for VideoRecord {
    const NAME: &'static str = "video.record";
    const RETURNS: &'static str = "{job:str, state:running|done, total:int, estimated_bytes:int, size:[int,int], outputs:[WritePath], missing_files:[str], warnings:[Warning]}";
    fn outputs(types: &mut Types) {
        shared!(types: WritePath);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let refuse = |code, at, message: &str, got: Value| {
            let mut e = fail(code, at, message);
            *e = e.got(&got);
            Err(e)
        };
        let path = PathBuf::from(&self.path.0);
        let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase());
        let format = match (&self.format, extension.as_deref()) {
            (Some(VideoFormat::Avi), _) | (None, Some("avi")) => AviFormat::UncompressedAvi,
            (Some(VideoFormat::Png), _) | (None, Some("png")) => AviFormat::PngSequence,
            _ => {
                let message = "拡張子を .avi か .png にするか、format を渡します";
                return refuse(Code::BadArgs, "path", message, values::path(&path));
            }
        };
        plan.writing.check(&path)?;
        if !plan.takes_job() {
            let message = "1 回の export で仕事にできるのは 1 つです。終わってから次を呼びます";
            return Err(fail(Code::BadArgs, "", message));
        }

        let (editor, from) = (plan.editor, self.from as i32);
        let last = editor.doc.pmm.timeline.last_registered_frame;
        let to = self.to.map_or(last, |to| to as i32);
        if to < from {
            let message = match self.to {
                Some(_) => "to は from 以上にします".into(),
                None => format!(
                    "最後の登録フレームは {last} です。それより後だけを書くなら to を渡します"
                ),
            };
            return refuse(Code::BadArgs, "to", &message, json!(to));
        }
        let size = self.size.map(|size| size.map(|side| side as u32));
        let size = size.unwrap_or_else(|| editor.output_size());
        if size.iter().any(|&side| side > SIDE) {
            let message = format!("書き出せるのは 1 辺 {SIDE} 画素までです。size を渡します");
            return refuse(Code::Limit, "size", &message, json!(size));
        }
        let wave = self.sound(editor, format)?;
        let settings = AviSettings {
            start_frame: from,
            end_frame: to,
            fps: ((f64::from(self.fps) * 1000.0).round() / 1000.0) as f32,
            width: size[0] as i32,
            height: size[1] as i32,
            include_wave: wave.is_some(),
            format,
        };
        let missing = missing(plan, self.allow_missing)?;
        let device = gpu(plan.gpu).ok_or_else(no_gpu)?;
        if size.iter().any(|&side| side > device.max_texture_size) {
            let limit = device.max_texture_size;
            let message = format!("この GPU で描ける大きさは 1 辺 {limit} 画素までです");
            return refuse(Code::Limit, "size", &message, json!(size));
        }
        if editor.mme.draws_effects() && editor.mme.compiler().is_err() {
            let message = "この環境ではエフェクトを使えません";
            return Err(fail(Code::NoEffects, "", message));
        }
        let folder = path.parent().unwrap_or(Path::new("."));
        let free = free_space(folder).unwrap_or(u64::MAX);
        let estimated = estimate(&settings, wave.as_deref());
        let room = room(estimated, free)?;
        let total = passes(&settings);
        if format == AviFormat::PngSequence && total > PICTURES {
            let message =
                format!("連番は {PICTURES} 枚までです。{total} 枚になります。to を早めて分けます");
            return Err(fail(Code::Limit, "to", &message));
        }
        let files = output_paths(&settings, &path);
        let named: Vec<_> = files.iter().take(NAMED).map(|p| values::path(p)).collect();
        let result = json!({
            "estimated_bytes": estimated,
            "size": size,
            "outputs": named,
            "missing_files": missing,
            "warnings": self.warnings(plan, format),
        });
        let overwrite = self.overwrite;
        Ok(Output {
            files,
            overwrite,
            project: None,
            make: Box::new(move |plan| {
                let film = Film {
                    editor: self.copy(plan.editor).map_err(broken)?,
                    fresh: self.physics == VideoPhysics::FromStart,
                    settings,
                    path,
                    wave,
                    shaders: plan.studio.shaders.clone(),
                    room,
                };
                let work = Work::Later(Later {
                    total,
                    keeps: true,
                    list: "outputs",
                    run: Box::new(move |pending, progress| film.shoot(pending, progress)),
                });
                Ok(Made {
                    work,
                    result,
                    after: None,
                })
            }),
        })
    }
}

impl VideoRecord {
    /// The sound that goes into the file.
    fn sound(&self, editor: &Editor, format: AviFormat) -> Result<Option<Arc<Wave>>, Fail> {
        let wave = editor.wave.as_ref();
        let fault = |message| Err(fail(Code::BadArgs, "wave", message));
        let asked = self.wave == Some(true);
        match (format, wave) {
            _ if self.wave == Some(false) => Ok(None),
            (AviFormat::PngSequence, _) if asked => {
                fault("連番の PNG に音は入りません。wave を省くか、format を avi にします")
            }
            (_, None) if asked && editor.lacks_wave() => fault(
                "この場面の WAV を読めませんでした。ファイルは scene.get の audio で分かります",
            ),
            (_, None) if asked => fault("この場面には音がありません。wave を省きます"),
            (AviFormat::PngSequence, _) | (_, None) => Ok(None),
            (_, Some(wave)) if !matches!(wave.format.bits_per_sample, 8 | 16) => fault(
                "動画に入れられる音は 8 か 16 bit の WAV だけです。wave:false なら音なしで書けます",
            ),
            (_, Some(wave)) => Ok(Some(wave.clone())),
        }
    }

    /// Of what the scene shows now and the video does not.
    fn warnings(&self, plan: &Plan, format: AviFormat) -> Vec<Value> {
        let editor = plan.editor;
        let mut warnings = Vec::new();
        let now = editor.current_frame() == self.from as u32;
        let goes_on = self.physics == VideoPhysics::Live && now;
        if !goes_on && has_unregistered(editor) {
            let message = "キーに登録していない値は写りません";
            warnings.push(warning("UNREGISTERED", message, None));
        }
        let camera = match self.camera {
            VideoCamera::Track => ShotCamera::Track,
            VideoCamera::Live => ShotCamera::Live,
        };
        warnings.extend(unseen_warning(editor, plan.handles, &camera));
        if format == AviFormat::UncompressedAvi && self.wave.is_none() && editor.lacks_wave() {
            let message = "この場面の WAV を読めなかったので、音は入りません";
            warnings.push(warning("NOT_RECORDED", message, Some("wave".into())));
        }
        warnings
    }

    /// The scene that is recorded.
    fn copy(&self, editor: &Editor) -> Result<Editor, String> {
        let mut copy = match self.physics {
            VideoPhysics::FromStart => editor.fork()?,
            VideoPhysics::Live => editor.fork_running(),
        };
        if self.camera == VideoCamera::Track {
            copy.apply(Command::SelectCameraMode)?;
        }
        Ok(copy)
    }
}

/// The bytes of a recording, to a few hundred for each file. Nothing in one is compressed.
fn estimate(settings: &AviSettings, wave: Option<&Wave>) -> u64 {
    let [width, height] = [settings.width, settings.height].map(|side| side as u64);
    let seconds = f64::from(settings.end_frame - settings.start_frame + 1) / 30.0;
    let frames = (seconds * f64::from(settings.fps)).ceil() as u64;
    match settings.format {
        AviFormat::PngSequence => frames * (width * height * 4 + 1024),
        AviFormat::UncompressedAvi => {
            let sound = wave.map_or(0.0, |wave| {
                let start = f64::from(settings.start_frame) / 30.0;
                let left =
                    wave.pcm().len() as f64 - start * f64::from(wave.format.avg_bytes_per_sec);
                left.min(seconds * f64::from(wave.format.avg_bytes_per_sec))
            });
            // The header, then a chunk with its entries in two indexes for each picture and sound.
            let chunks = if wave.is_some() { 2 } else { 1 };
            let frame = (width * 3).next_multiple_of(4) * height + chunks * 32;
            (40 << 10) + frames * frame + sound.max(0.0) as u64
        }
    }
}

/// How large the recording may become where `free` bytes are left.
fn room(estimated: u64, free: u64) -> Result<u64, Fail> {
    let room = LARGEST.min((free as f64 * SHARE) as u64);
    match estimated > room {
        true => Err(too_large(estimated, room)),
        false => Ok(room),
    }
}

fn too_large(bytes: u64, room: u64) -> Fail {
    let gigabytes = |bytes: u64| bytes as f64 / 1e9;
    let message = format!(
        "約 {:.1} GB になります。ここに書けるのは {:.1} GB までです。size か fps を小さくするか、to を早めて分けます",
        gigabytes(bytes),
        gigabytes(room)
    );
    fail(Code::Limit, "", &message)
}

fn broken(detail: String) -> Fail {
    let mut e = fail(Code::Internal, "", "録画できませんでした");
    e.detail = Some(detail);
    e
}

/// A recording on its way to the thread that makes it.
struct Film {
    editor: Editor,
    /// The physics starts anew at the first frame.
    fresh: bool,
    settings: AviSettings,
    path: PathBuf,
    wave: Option<Arc<Wave>>,
    shaders: Shaders,
    room: u64,
}

impl Film {
    fn shoot(mut self, pending: Pending, progress: &Progress) -> Result<Ran, Halt> {
        let pending = Arc::new(Mutex::new(pending));
        let partial = self.roll(&pending, progress);
        let e = &mut self.editor;
        // The files are closed with it.
        e.recording = None;
        let partial = partial?;
        let mut warnings: Vec<_> = (e.mme.warnings.take().into_iter().take(10))
            .map(|text| {
                let mut told = warning("EFFECT", "エフェクトの警告です", None);
                told["detail"] = text.chars().take(400).collect::<String>().into();
                told
            })
            .collect();
        let refused = Access::current().take_refused().into_iter();
        let blocked: Vec<_> = refused.map(|r| r.path).collect();
        let mut told = json!({});
        if !blocked.is_empty() {
            let (named, cut) = name_blocked(blocked);
            told["blocked"] = named;
            warnings.extend(cut.map(|m| warning("TRUNCATED", &m, Some("blocked".into()))));
        }
        let pending = Arc::into_inner(pending).expect("the recording is closed");
        Ok(Ran {
            pending: pending.into_inner().unwrap_or_else(PoisonError::into_inner),
            partial,
            warnings,
            told,
        })
    }

    /// Whether it was stopped before its end, with something to keep.
    fn roll(&mut self, pending: &Arc<Mutex<Pending>>, progress: &Progress) -> Result<bool, Halt> {
        self.begin(pending.clone()).map_err(|e| self.failed(e))?;
        let e = &mut self.editor;
        let mut done = 0;
        while let Some(r) = &e.recording {
            if r.bytes > self.room {
                return Err(too_large(r.bytes, self.room).into());
            }
            done = r.n;
            match progress.tell(done) {
                Some(Stop::Keep) if done > 0 => {
                    let stopped = e.stop_recording();
                    stopped.map_err(|e| self.failed(e))?;
                    return Ok(true);
                }
                Some(_) => return Err(Halt::Stopped),
                None => {}
            }
            if let Err(fault) = e.pump_with_delta(0, PUMP) {
                return Err(self.failed(fault).into());
            }
        }
        progress.tell(done + 1);
        Ok(false)
    }

    /// The start of a recording in the window, but for where the files go.
    fn begin(&mut self, pending: Arc<Mutex<Pending>>) -> Result<(), Fault> {
        let e = &mut self.editor;
        if self.fresh {
            e.seek(self.settings.start_frame as u32)?;
        }
        if e.mme.active() {
            let gpu = Gpu::new()?.ok_or_else(|| "no wgpu adapter".to_string())?;
            e.mme.draw_on(gpu, self.shaders.clone());
        }
        let open = move |n: u32| {
            let mut pending = pending.lock().unwrap_or_else(PoisonError::into_inner);
            pending.open(n as usize).map_err(|e| e.to_string())
        };
        let (settings, wave) = (&self.settings, self.wave.as_ref());
        let recording = Recording::into(settings, &self.path, wave, Box::new(open))?;
        e.record_with(recording);
        Ok(())
    }

    /// What a full disk and any other fault of a file ask of the caller is not the same.
    fn failed(&self, fault: Fault) -> Fail {
        let detail = match fault {
            Fault::File(detail) => detail,
            Fault::Scene(detail) => return broken(detail),
        };
        let [width, height] = [self.settings.width, self.settings.height].map(|v| v as u64);
        let folder = self.path.parent().unwrap_or(Path::new("."));
        let mut e = unwritten(detail);
        if free_space(folder).is_ok_and(|free| free < width * height * 4) {
            (e.code, e.message) = (Code::Limit, "空き容量がなくなりました".into());
        }
        e
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::Session;
    use super::*;
    use mds_agent::rpc::Verb;
    use mds_doc::{CameraControls, GlobalTrack};

    /// The passes of the window take 1/60 s here, as those of a job do.
    fn by_hand(e: &mut Editor, path: &Path, from: i32) -> Vec<u8> {
        let settings = AviSettings {
            start_frame: from,
            end_frame: from + 9,
            fps: 30.0,
            width: 256,
            height: 144,
            include_wave: false,
            format: AviFormat::UncompressedAvi,
        };
        e.start_recording(&settings, path).unwrap();
        while e.recording.is_some() {
            e.pump_with_delta(0, PUMP).unwrap();
        }
        std::fs::read(path).unwrap()
    }

    /// What hangs swings on into the video as into that of the window, and starts anew with
    /// `from_start`.
    #[test]
    fn a_live_video_is_that_of_the_window() {
        let dir = std::env::temp_dir().join(format!("mds-agent-video-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        for file in [
            "swing600.pmm",
            "chain8.pmx",
            "chain8.pmd",
            "chain8_ik.pmx",
            "morph4.pmx",
        ] {
            std::fs::copy(fixtures.join(file), dir.join(file)).unwrap();
        }
        let project = dir.join("swing600.pmm");
        let opened = || {
            let mut e = Editor::open(&project).unwrap();
            let slot = e.doc.pmm.models[0].slot;
            for command in [
                Command::SelectCameraMode,
                Command::from(CameraControls {
                    target: [0.0, 5.0, 0.0],
                    rotation: [0.0; 3],
                    distance: -25.0,
                    fov_deg: 30.0,
                    orthographic: false,
                }),
                Command::RegisterGlobalKeys(vec![GlobalTrack::Camera]),
                Command::SelectModel(slot),
            ] {
                e.apply(command).unwrap();
            }
            e.pump_with_delta(0, PUMP).unwrap();
            e
        };
        // A person came to frame 40 and stopped there while it still swings.
        let left = || {
            let mut e = opened();
            for frame in 1..=40 {
                e.apply(Command::SetFrame(frame)).unwrap();
                e.physics.step_frame(frame, true);
                e.pump_with_delta(0, PUMP).unwrap();
            }
            assert_eq!(e.current_frame(), 40);
            assert!(!e.physics.settling());
            e
        };
        let [window, agent] = ["window.avi", "agent.avi"].map(|name| dir.join(name));
        for (from, camera) in [(40, "live"), (40, "track"), (12, "live")] {
            let mut by_window = left();
            if camera == "track" {
                by_window.apply(Command::SelectCameraMode).unwrap();
            }
            let want = by_hand(&mut by_window, &window, from);
            let mut session = Session::over(left(), Access::default());
            let bodies = |session: &Session| {
                let (editor, _) = session.scene().unwrap();
                format!("{:?}", editor.physics.body_poses())
            };
            let before = bodies(&session);
            let video = |session: &mut Session, physics: &str| {
                let op = json!({ "op": "video.record", "path": agent, "from": from,
                    "to": from + 9, "size": [256, 144], "camera": camera, "physics": physics,
                    "allow_missing": true });
                let answer = session.call(Verb::Export, &json!({ "ops": [op] }));
                assert_eq!(answer["ok"], true, "{answer}");
                let answer = session.finish(answer);
                assert_eq!(answer["results"][0]["state"], "done", "{answer}");
                let bytes = std::fs::read(&agent).unwrap();
                std::fs::remove_file(&agent).unwrap();
                bytes
            };
            assert!(video(&mut session, "live") == want, "{from} {camera}");
            assert!(
                video(&mut session, "from_start") != want || from != 40,
                "{from} {camera}"
            );
            assert_eq!(bodies(&session), before);
            if camera == "track" {
                // Whatever the scene was at, as in one that was just opened.
                let anew = video(&mut session, "from_start");
                session = Session::over(opened(), Access::default());
                assert!(video(&mut session, "from_start") == anew);
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_recording_has_to_fit() {
        let gigabyte = 1_u64 << 30;
        assert_eq!(room(gigabyte, 2 * gigabyte).ok(), Some(gigabyte * 9 / 5));
        assert_eq!(room(64 * gigabyte, u64::MAX).ok(), Some(LARGEST));
        for (bytes, free) in [(64 * gigabyte + 1, u64::MAX), (10, 11), (1, 0)] {
            let e = room(bytes, free).unwrap_err();
            assert_eq!(e.code, Code::Limit, "{bytes} {free}");
        }
        // 1080p at 60 fps for 5 minutes, as in the plan.
        let settings = AviSettings {
            start_frame: 0,
            end_frame: 8999,
            fps: 60.0,
            width: 1920,
            height: 1080,
            include_wave: false,
            format: AviFormat::UncompressedAvi,
        };
        let bytes = estimate(&settings, None);
        assert_eq!(bytes / 1_000_000_000, 111);
        assert!(room(bytes, u64::MAX).is_err());
        // The pictures of a sequence have a byte more for each pixel.
        let settings = AviSettings {
            format: AviFormat::PngSequence,
            ..settings
        };
        assert_eq!(estimate(&settings, None) / 1_000_000_000, 149);
    }
}
