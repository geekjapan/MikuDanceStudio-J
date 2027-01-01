//! [`Editor`]: the open document and what the window derives from it, driven the way the C++
//! frame loop drives its scene.
//!
//! The document ([`mds_doc::Document`]) is the only state that is saved. The meshes, the live
//! physics world, the view camera and the playback cursor are derived from it and kept here.
//!
//! Each window pass is one [`Editor::pump`]: `PlaybackCatchup` then `PhysicsFrame`
//! (`FrameDriver`, `src/app/frame_driver.cpp:510` and `:518`), on one `mds-physics` world that
//! lives as long as the document:
//!
//! * playing, target not past the end: [`PhysicsScene::catch_up`] (BLOCK 2,
//!   `src/app/playback_catchup.cpp:456`);
//! * past the end with loop on: [`PhysicsScene::loop_restart`] (`PlayingBeyondEnd`,
//!   `playback_catchup.cpp:251`);
//! * past the end with loop off: `StopPlayback` (`playback_catchup.cpp:274`,
//!   `src/app/playback_state.cpp:345`) as [`PhysicsScene::stop_playback`], then
//!   [`PhysicsScene::tick`];
//! * stopped: [`PhysicsScene::tick`] with the pass's real time step (`g_CatchupDtBudget =
//!   DeltaTime`, `playback_catchup.cpp:321`, and `PhysicsFrame`,
//!   `src/physics/physics_frame.cpp:658`).
//!
//! Seeks and frame steps only move the keys and request a settle ([`PhysicsScene::seek`],
//! [`PhysicsScene::step_frame`]); a backward seek keeps the world. The world is built again only
//! when the set of models changes (open, new scene, a model load). The C++ adds the bodies of a
//! loaded model to the world it has (`LoadModelFile`, `src/model/add_model.cpp`); here only
//! [`Editor::transact`] does.
//!
//! The C++ builds its one world at `WM_CREATE` (`SceneConstruct`, `src/window/ui_init.cpp:219`),
//! and the first paint (`UpdateWindow`, `src/window/window_init.cpp:423`) spends the 1/60 s the
//! new world's substep clock starts at. A PMM named on the command line loads before that paint
//! (`LoadSceneFile`, `window_init.cpp:402`), into the fresh world ([`Editor::startup`],
//! [`PhysicsScene::open`]); every later load (File > Open, a drop, a model load, a new scene)
//! loads into a world that has spent it ([`Editor::open`], [`PhysicsScene::open_running`]). The
//! clock remainder that wall-clock pumps leave in the C++ world is not carried into a new one.
//!
//! Gate A of `PhysicsFrame` (`src/physics/physics_frame.cpp:688`) skips the whole stopped pump
//! once the message counter `messageSeen` has decayed to 0. `AdvanceFrameRenderGate`
//! (`src/app/frame_driver.cpp:61`) holds it at 1 while playing, while menu 299
//! (`FrameVolumeControlEnabled`) is off, and while the English names dialog is open; otherwise
//! it walks 1, 2, 3, 0, and every window message sets it to 1 ([`Editor::message`]).
//!
//! The view camera is the C++ camera state (app+0x310, [`scene::state_camera`]): in the camera
//! view a seek, a frame step and the playback put the track's camera there, and an edit that
//! moves the state (the camera panel, a paste or delete of camera keys) shows it before any key is
//! registered. The model view turns about its reference point with the view offsets in the eye
//! (`Document::prepare_camera_frame`) and keeps its camera over seeks and playback.
//! The light is the light state (`light_state`, which the light panel edits and a camera-mode seek
//! moves to the track, `RefreshAfterFrameApply`) except in camera mode and while playing with
//! camera tracking on: `PlaybackPoseAdvance` plays the light track only behind the same gate as
//! the camera's (`src/app/timeline_advance.cpp:389-394`), and `UpdateBoneFrames` starts it only
//! there (`InitGlobalTracks`, `src/app/playback_state.cpp:327`). In camera mode the track at the
//! frame on screen stands for the state a seek put there ([`Editor::light`]).
//! While playing, the C++ greys out every register path (`PlaybackActive() == 0` gates of
//! `src/app/key_ladder.cpp` and `src/app/pump_edit_keys.cpp`, `DisablePlaybackMenus`), so
//! [`Editor::apply`] refuses the register commands then, and no edit seeks the playing world.
//!
//! A recording ([`record`]) is a playback too: it plays the frame steps of the AVI frame rate
//! instead of the wall clock, and writes each frame before the step. [`Editor::playing`] is
//! true while it runs. The loaded WAV ([`Editor::wave`]) plays along with playback and frame
//! moves ([`audio`]).
//!
//! The effects ([`Editor::mme`]) follow the document's objects: autoloaded with the PMM
//! ([`Mme::autoload`]), assigned again when the models or accessories change, written beside the
//! PMM on save with Auto Save Mapping File on (`MmeAutoSaveEmmForPmm`,
//! `third_party/mmeffect/src/mmeffect/emm_manager.cpp`), and with Auto Reload on loaded again when
//! their file changes, polled every 100 ms (`mme_ui.cpp`). A recording draws through them when
//! they are active.

use crate::mme::{self, Mme, View};
use crate::playback::{self, Options, Pass, Playback};
use crate::record::{self, AviSettings, Fault, Recording};
use crate::revision::Revisions;
use crate::scene::{self, read_model, Assets, Shot};
use crate::transact::InHand;
use crate::{audio, file};
use mds_doc::{Asset, Command, Document, ModelFile};
use mds_formats::path::Access;
use mds_media::movie::PlaybackState;
use mds_media::wav::Wave;
use mds_physics::{Live, PhysicsScene};
use mds_render::{CameraFrame, Frame, Light, Mesh, ShadowMapSize, Stage};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy)]
enum CameraPass {
    Stopped,
    Playing { cursor: f32 },
}

/// 表示を切っている間も数える。再生カーソルや PMM の上限値とは独立。
#[derive(Default, Clone, Copy)]
struct FrameRate {
    elapsed: f32,
    frames: i32,
    fps: i32,
}

impl FrameRate {
    fn tick(&mut self, dt: f32) {
        // frame_driver.cpp:371。ちょうど 1 秒では更新しない。
        self.elapsed += dt;
        if self.elapsed > 1.0 {
            self.fps = match self.frames - 1 {
                29 => 30,
                59 => 60,
                n => n,
            };
            self.elapsed = 0.0;
            self.frames = 0;
        }
        self.frames += 1;
    }
}

pub struct Editor {
    pub doc: Document,
    /// `EnvFileName`, where Save writes. New scene keeps it, as `ResetAppState` does.
    pub path: Option<PathBuf>,
    /// `SceneModified`: set by edits, cleared by load, save and new scene.
    pub modified: bool,
    /// The folder model paths resolve against.
    pub(crate) dir: PathBuf,
    /// The meshes, accessories and picture of the document's files.
    pub assets: Assets,
    pub physics: PhysicsScene,
    /// How many times the physics world was built for this editor.
    pub physics_opens: usize,
    /// The camera the viewport draws from (the camera-mode view state).
    camera: CameraFrame,
    camera_offset: [f32; 2],
    camera_track: crate::camera_track::CameraTrackCursor,
    /// Window-only self-shadow controls, kept across scene loads.
    pub shadow_map: ShadowMapSize,
    pub shadow_map_display: bool,
    /// The play panel. The PMM stores it in `timeline`, where the panel does not write it, so a
    /// change is not saved. It goes there when an agent looks at the scene ([`crate::revision`]).
    pub options: Options,
    pub playback: Option<Playback>,
    pub recording: Option<Recording>,
    /// The document's WAV (`LoadWaveFile`), when it loads as PCM.
    pub wave: Option<Arc<Wave>>,
    /// The MME effects of the document's objects.
    pub mme: Mme,
    /// When Auto Reload last polled the effect files.
    last_reload_ms: u64,
    pub(crate) last_pump_ms: Option<u64>,
    frame_rate: FrameRate,
    /// An edit while playing left the live models' keys behind the document's.
    keys_stale: bool,
    /// Menu 299 on and the English names dialog closed: gate A may close ([`Editor::message`]).
    /// The window sets it every pass.
    pub low_power: bool,
    /// `messageSeen`.
    message_seen: u8,
    /// Menu 285's ground body. The C++ builds its world once (`SceneConstruct`,
    /// `src/window/ui_init.cpp:219`) and keeps it across scene and model loads, and a PMM load
    /// leaves the ground alone (`pmm_load_v2.cpp:2366` only sets its deactivation time), so each
    /// new world here gets the last menu state again. On at start-up (`app_defaults.cpp:173`).
    pub(crate) floor: bool,
    /// The person holds a mouse button. The window sets it every pass.
    pub held: bool,
    /// What the agents that edit this scene go by ([`crate::revision`]).
    pub(crate) revisions: Revisions,
    /// The windows that are open beside the work, in the way of an edit of what they hold.
    pub(crate) in_hand: Vec<InHand>,
}

/// What [`Editor::restore`] comes back to: the document with its selection, clipboards and undo
/// rings, and what the window keeps beside it. It holds for the project it was taken from. Not
/// part of it: the path of the file, the playback, the effect switches ([`Mme::switches`]), and
/// the display settings egui keeps (`ui::view`).
#[derive(Clone)]
pub struct Snapshot {
    doc: Document,
    modified: bool,
    options: Options,
    live: Live,
    playing: bool,
    physics_opens: usize,
    always_on_off: bool,
    floor: bool,
    shadow_map: ShadowMapSize,
    shadow_map_display: bool,
    wave: Option<Arc<Wave>>,
    mapping: mme::Mapping,
}

/// A scene with the project it is of.
#[derive(Clone)]
pub(crate) struct Place {
    pub scene: Snapshot,
    path: Option<PathBuf>,
    dir: PathBuf,
}

impl Place {
    /// Another scene is in the file at `path` now. If it was the one of this scene, that is in no
    /// file any more.
    pub(crate) fn written_over(&mut self, path: &Path) {
        let same = |own: &PathBuf| match (own.canonicalize(), path.canonicalize()) {
            (Ok(own), Ok(path)) => own == path,
            _ => own == path,
        };
        self.scene.modified |= self.path.as_ref().is_some_and(same);
    }

    /// Marks the models from the file that was `saved`. Returns the folder of the project.
    pub(crate) fn mark(&mut self, saved: &mut SavedModel) -> PathBuf {
        saved.mark(&mut self.scene.doc, &self.dir);
        self.dir.clone()
    }
}

/// The model file that was written just now. What every other state of the model has, and every
/// other model from that file, may be in no file any more.
pub(crate) struct SavedModel {
    path: PathBuf,
    data: Vec<u8>,
    /// Whether a stored path leads to it from a folder, and whether it is as a model.
    paths: HashMap<(PathBuf, String), bool>,
    models: Vec<(ModelFile, bool)>,
}

impl SavedModel {
    /// Marks the models of `doc` from this file, those that it is as and the others. `dir`: the
    /// folder of its project.
    pub(crate) fn mark(&mut self, doc: &mut Document, dir: &Path) {
        for i in 0..doc.models.len() {
            let (file, stored) = (&doc.models[i], &doc.pmm.models[i].path.text);
            if matches!(file, ModelFile::Missing) || !self.is_at(dir, stored) {
                continue;
            }
            let known = self.models.iter().find(|(known, _)| known.shares(file));
            let same = known.map(|(_, same)| *same).unwrap_or_else(|| {
                let same = doc.pmd_file(i).is_ok_and(|data| data == self.data);
                self.models.push((file.clone(), same));
                same
            });
            doc.mark_file(i, !same);
        }
    }

    fn is_at(&mut self, dir: &Path, stored: &str) -> bool {
        let at = (dir.to_owned(), stored.to_owned());
        *self.paths.entry(at).or_insert_with(|| {
            // It need not be in a folder to read in, and nobody is told.
            let path = Access::default().enter(|| scene::resolve(dir, stored));
            path.canonicalize().is_ok_and(|path| path == self.path)
        })
    }
}

/// Where a run of frame steps is, as a recording at `fps` from the frame `start` makes them: `n`
/// steps are done, and the cursor stands at `cursor` seconds.
#[derive(Clone, Copy)]
pub(crate) struct Step {
    pub start: i32,
    pub fps: f32,
    pub n: u32,
    pub cursor: f32,
}

impl Step {
    pub(crate) fn new(n: u32, start: i32, fps: f32) -> Step {
        let cursor = record::term(n, start, fps) / 30.0;
        Step {
            start,
            fps,
            n,
            cursor,
        }
    }

    /// The frame that the light, the accessories and the shadow are taken from. The cursor is in
    /// seconds, and after some minutes it falls short of the frame that it stands for.
    pub(crate) fn frame(self) -> u32 {
        cursor_frame(self.cursor)
    }

    // 同じ録画フレームの画面再描画でサンプルを重ねて進めない。
    fn time(self) -> PlaybackState {
        PlaybackState {
            playback_active: true,
            frame_step: true,
            record_fps: self.fps,
            cursor_seconds: self.cursor,
            sequential_sample: self.start.wrapping_add(self.n as i32),
            ..Default::default()
        }
    }
}

/// A view that does not follow the document, and the light with it unless that follows its keys.
#[derive(Clone, Copy)]
pub(crate) struct Fixed {
    pub camera: CameraFrame,
    pub offset: [f32; 2],
    /// What the thickness of the outlines goes by: the target of the camera panel.
    pub target: [f32; 3],
    pub light: Option<Light>,
}

impl Snapshot {
    pub(crate) fn wave(&self) -> Option<&Arc<Wave>> {
        self.wave.as_ref()
    }
}

impl Editor {
    /// `doc` as the application starts with it, before the first paint.
    pub fn new(doc: Document, path: Option<PathBuf>) -> Result<Editor, String> {
        Editor::build(doc, path, false)
    }

    fn build(doc: Document, path: Option<PathBuf>, running: bool) -> Result<Editor, String> {
        let dir = path
            .as_deref()
            .and_then(Path::parent)
            .unwrap_or(Path::new("."))
            .to_path_buf();
        Self::build_in(doc, path, running, dir)
    }

    pub(crate) fn build_in(
        doc: Document,
        path: Option<PathBuf>,
        running: bool,
        dir: PathBuf,
    ) -> Result<Editor, String> {
        let physics = Self::document_world(&doc, running)?;
        let mut doc = doc;
        let frame =
            doc.prepare_camera_frame(mds_doc::camera_anchors(&doc, &physics.scene.models), false);
        Ok(Editor {
            mme: Mme::autoload_in(&doc, path.as_deref(), &dir).0,
            last_reload_ms: 0,
            assets: Assets::load(&doc, &dir)?,
            wave: wave_of(&mut doc, &dir),
            recording: None,
            camera: scene::camera_frame(frame),
            camera_offset: frame.offset,
            camera_track: Default::default(),
            shadow_map: ShadowMapSize::default(),
            shadow_map_display: false,
            options: Options::of(&doc.pmm.timeline),
            doc,
            path,
            modified: false,
            dir,
            physics,
            physics_opens: 1,
            playback: None,
            last_pump_ms: None,
            frame_rate: FrameRate::default(),
            keys_stale: false,
            low_power: false,
            message_seen: 1,
            floor: true,
            held: false,
            revisions: Revisions::default(),
            in_hand: Vec::new(),
        })
    }

    /// The PMM at `path` opened in the running application (File > Open, a drop), for
    /// [`Editor::adopt`]: the edit state the file does not hold (the auto-interpolation and
    /// physics check boxes) is the startup's, and the world has spent its first 1/60 s.
    pub fn open(path: &Path) -> Result<Editor, String> {
        Editor::read(path, true)
    }

    /// The PMM at `path` named on the command line, as `mds-app <pmm>` starts: [`Editor::open`]
    /// before the first paint, into a fresh world.
    pub fn startup(path: &Path) -> Result<Editor, String> {
        Editor::read(path, false)
    }

    fn read(path: &Path, running: bool) -> Result<Editor, String> {
        Self::open_document(path, file::read(path)?, running)
    }

    pub(crate) fn open_document(
        path: &Path,
        mut doc: Document,
        running: bool,
    ) -> Result<Editor, String> {
        let startup = Document::startup().edit;
        doc.edit.auto_interpolation = startup.auto_interpolation;
        doc.edit.physics_checkbox = startup.physics_checkbox;
        Editor::build(doc, Some(path.to_path_buf()), running)
    }

    /// The scene the application starts with ([`Document::startup`]: the empty scene, with
    /// automatic interpolation on as `checkPhysicsFrame` sets it, `src/window/window_init.cpp`).
    pub fn empty() -> Editor {
        Editor::new(Document::startup(), None).expect("the startup scene opens")
    }

    /// `fresh`, a scene just opened (`LoadSceneFile`), takes this editor's place with what the C++
    /// keeps across a scene load: the auto-interpolation and physics check boxes
    /// (`Document::load_scene` keeps them too), the physics menus of its one world, the clock of
    /// the frame loop and gate A, and the MMEffect menu state, runtime library and log.
    pub fn adopt(&mut self, mut fresh: Editor) -> Result<(), String> {
        let (old, new) = (&self.doc.edit, &mut fresh.doc.edit);
        new.auto_interpolation = old.auto_interpolation;
        new.physics_checkbox = old.physics_checkbox;
        fresh.floor = self.floor;
        fresh.shadow_map = self.shadow_map;
        fresh.shadow_map_display = self.shadow_map_display;
        self.reapply_physics_menus(&mut fresh.physics)?;
        self.hand_over(fresh);
        Ok(())
    }

    /// `fresh` in this editor's place, with the running application around it. Unlike in
    /// [`Editor::adopt`], its menus are its own.
    pub(crate) fn hand_over(&mut self, mut fresh: Editor) {
        fresh.last_pump_ms = self.last_pump_ms;
        fresh.frame_rate = self.frame_rate;
        fresh.low_power = self.low_power;
        fresh.message_seen = self.message_seen;
        fresh.held = self.held;
        fresh.physics_opens += self.physics_opens;
        fresh.physics.links_at_once = self.physics.links_at_once;
        let (old, new) = (&mut self.mme, &mut fresh.mme);
        new.switches = old.switches;
        new.vkd3d = old.vkd3d.take();
        new.backbuffer = old.backbuffer;
        let mut log = old.log.take();
        log.append(new.log.get_mut());
        *new.log.get_mut() = log;
        fresh.revisions = std::mem::take(&mut self.revisions);
        fresh.revisions.replaced();
        audio::stop();
        *self = fresh;
    }

    /// A second editor on this scene as it stands, to draw from: with the values that no key holds
    /// and the effects that are not saved, stopped and silent. Its physics world is new, as after a
    /// load.
    pub(crate) fn fork(&self) -> Result<Editor, String> {
        Ok(self.fork_in(self.new_world(&self.doc)?))
    }

    /// The same with the physics world as it is now: what hangs goes on swinging.
    pub(crate) fn fork_running(&self) -> Editor {
        self.fork_in(self.physics.clone())
    }

    fn fork_in(&self, mut physics: PhysicsScene) -> Editor {
        let doc = self.doc.clone();
        physics.links_at_once = true;
        Editor {
            physics,
            physics_opens: 1,
            assets: self.assets.fork(&doc, &self.dir),
            mme: self.mme.fork(),
            path: self.path.clone(),
            modified: self.modified,
            dir: self.dir.clone(),
            camera: self.camera,
            camera_offset: self.camera_offset,
            camera_track: Default::default(),
            shadow_map: self.shadow_map,
            shadow_map_display: self.shadow_map_display,
            options: self.options,
            playback: None,
            recording: None,
            wave: None,
            last_reload_ms: 0,
            last_pump_ms: None,
            frame_rate: FrameRate::default(),
            keys_stale: false,
            low_power: false,
            message_seen: 1,
            floor: self.floor,
            held: false,
            revisions: Revisions::default(),
            in_hand: Vec::new(),
            doc,
        }
    }

    /// This scene, to come back to when another project takes its place.
    pub(crate) fn place(&self) -> Place {
        Place {
            scene: self.snapshot(),
            path: self.path.clone(),
            dir: self.dir.clone(),
        }
    }

    /// The scene of `place` beside the running one, for [`Editor::hand_over`].
    pub(crate) fn of_place(place: Place) -> Result<Editor, String> {
        let Place { scene, path, dir } = place;
        let mut editor = Editor::build_in(scene.doc.clone(), path, true, dir)?;
        editor.restore(scene)?;
        Ok(editor)
    }

    /// "Add model" (button 435, a dropped PMD or PMX): `LoadModelFile` on the file at `path`,
    /// stored as given (a relative path names a file of the scene's folder, as the C++ handlers
    /// name one of the exe's). The model takes the first free slot and is selected, drawn after
    /// the models before it; the physics world is built again with its bodies.
    pub fn load_model(&mut self, path: &Path) -> Result<(), String> {
        let path = path.to_string_lossy().into_owned();
        let data = self.model_data(&path)?;
        self.apply(Command::LoadModel { path, data })
    }

    pub(crate) fn model_data(&self, path: &str) -> Result<Vec<u8>, String> {
        read_model(&self.dir, path)
    }

    pub(crate) fn meshes(&self) -> impl Iterator<Item = &Mesh> {
        self.assets.meshes.iter().map(|m| &**m)
    }

    /// `currentFrame`.
    pub fn current_frame(&self) -> u32 {
        self.doc.pmm.timeline.current_frame.max(0) as u32
    }

    /// The frame on screen: the playback or recording cursor's while playing.
    pub fn shown_frame(&self) -> u32 {
        if let Some(r) = &self.recording {
            return cursor_frame(r.cursor);
        }
        self.playback.map_or(self.current_frame(), |p| p.frame())
    }

    /// Playing or recording.
    pub fn playing(&self) -> bool {
        self.playback.is_some() || self.recording.is_some()
    }

    fn camera_pass(&self) -> CameraPass {
        match self
            .recording
            .as_ref()
            .map(|r| r.cursor)
            .or_else(|| self.playback.map(|p| p.cursor))
        {
            Some(cursor) => CameraPass::Playing { cursor },
            None => CameraPass::Stopped,
        }
    }

    fn advance_camera_track(&mut self, pass: CameraPass, start: bool) -> Result<(), String> {
        let CameraPass::Playing { cursor } = pass else {
            return Ok(());
        };
        if self.doc.pmm.settings.options[0] == 0 && self.doc.pmm.appearance.follow_camera == 0 {
            return Ok(());
        }
        let sample = if start {
            self.doc.pmm.camera_state[3..5].fill(0.0);
            self.camera_track.start(&self.doc.pmm.camera, cursor)?
        } else {
            self.camera_track.advance(&self.doc.pmm.camera, cursor)?
        };
        if let Some(sample) = sample {
            self.doc.commit_camera_sample(&sample);
        }
        Ok(())
    }

    fn stopped(&self) -> Result<(), String> {
        match self.playing() {
            true => Err("not while playing".into()),
            false => Ok(()),
        }
    }

    /// Applies a document command and brings the derived state up to date with it.
    pub fn apply(&mut self, cmd: Command) -> Result<(), String> {
        self.apply_reporting(cmd, |e| e.to_string())
    }

    pub(crate) fn apply_reporting(
        &mut self,
        cmd: Command,
        describe: impl FnOnce(mds_doc::Error) -> String,
    ) -> Result<(), String> {
        self.apply_command(cmd, true, describe)
    }

    fn apply_command(
        &mut self,
        cmd: Command,
        prepare: bool,
        describe: impl FnOnce(mds_doc::Error) -> String,
    ) -> Result<(), String> {
        use Command::*;
        if let LoadModel { path, data } = cmd {
            return self.add_model(path, data, |_, _| Ok(()));
        }
        // Commands that change no key and no pose the live models read.
        let edit = !matches!(
            cmd,
            SelectModel(_)
                | SelectCameraMode
                | SetFrame(_)
                | SetFpsLimit(_)
                | StepFrame { .. }
                | FinishPlayback { .. }
                | SelectBones(_)
                | ClearBoneMarks
                | ClearKeySelection
                | SelectKeys { .. }
                | Copy
                | SelectMorphLane { .. }
                | SelectAccessory(_)
                | SetPanelExpanded { .. }
                | ToggleDisplayGroup(_)
                | SetEditMode(_)
                | SetViewOption { .. }
                | SelectAllBones
                | SelectUnregisteredBones
                | CopyBonePose
        );
        // Asked before the command runs: a paste's clipboard gate reads the document as it was.
        let dirty = self.doc.marks_modified(&cmd);
        let new_scene = cmd == NewScene;
        let bodies = matches!(cmd, SetPhysicsModel { .. });
        let follow = matches!(cmd, ClickFrame(_));
        let play_panel = matches!(cmd, SetPlayback { .. });
        let (physics_mode, floor) = match cmd {
            SetPhysicsMode(m) => (Some(m), None),
            SetFloorVisible(on) => (None, Some(on)),
            _ => (None, None),
        };
        let wave = match &cmd {
            LoadWave { data, .. } => Some(Wave::from_bytes(data.clone())),
            _ => None,
        };
        let reload_movie = matches!(&cmd, LoadBackgroundMovie { .. });
        let reload_picture = matches!(&cmd, LoadBackgroundPicture { .. });
        let files = Files::of(&self.doc);
        let physics = &mut self.physics;
        match cmd {
            ApplyOutsideParent { selector, parent } => {
                self.doc
                    .apply_outside_parent(selector, parent, &physics.scene.models)
            }
            _ => self.doc.apply_with_camera_pose(cmd, &mut |doc, request| {
                live_camera_anchors(doc, &mut physics.scene, request)
            }),
        }
        .inspect_err(|e| match e {
            // 新しいメディアの読み込みに失敗したときも、前の描画内容を残さない。
            mds_doc::Error::BackgroundPicture(_) => self.assets.picture = None,
            mds_doc::Error::BackgroundMovie(_) => self.assets.movie = None,
            _ => {}
        })
        .map_err(describe)?;
        if play_panel {
            self.options = Options::of(&self.doc.pmm.timeline);
        }
        if let Some(m) = physics_mode {
            // `ModelKinematicSync` of every model (`command_view_menu.cpp:1048` to `:1110`).
            self.physics.set_physics_mode(m)?;
        }
        if let Some(on) = floor {
            // The ground body's collision flags (`command_view_menu.cpp:1437`).
            self.floor = on;
            self.physics.set_floor_visible(on)?;
        }
        if let Some(w) = wave {
            audio::stop();
            self.wave = None;
            match w {
                Ok(wave) => self.wave = Some(Arc::new(wave)),
                Err(mds_media::wav::Reject::NotPcm) => {
                    self.modified |= dirty;
                    return Err("WAVE: WAVE(PCM)ファイルではありません".into());
                }
                Err(_) => {}
            }
        }
        if new_scene {
            self.rebuild()?;
            self.modified = false;
            self.revisions.replaced();
            return Ok(());
        }
        let now = Files::of(&self.doc);
        if now.models != files.models || bodies {
            self.models_changed()?;
        }
        if now.accessories != files.accessories {
            self.assets.accessories = Assets::load_accessories(&self.doc, &self.dir);
            self.mme.objects_changed(&self.doc);
        }
        if reload_movie || now.movie != files.movie {
            self.assets.movie = scene::movie(&self.doc, &self.dir);
        }
        if reload_picture || now.picture != files.picture {
            self.assets.picture = scene::picture(&self.doc, &self.dir);
        }
        if edit {
            self.modified |= dirty;
            self.assets.set_edge_scales(&self.doc);
            self.sync_keys()?;
            if follow && !self.playing() {
                let frame = self.current_frame();
                self.physics.seek(frame);
                audio::frame_moved(self.wave.as_ref(), frame);
            }
        }
        if prepare {
            self.refresh_camera();
        }
        Ok(())
    }

    pub fn edit_camera_controls(
        &mut self,
        edit: impl FnOnce(&mut mds_doc::CameraControls),
    ) -> Result<(), String> {
        let mut controls = self.doc.camera_controls();
        edit(&mut controls);
        self.apply(controls.into())
    }

    pub(crate) fn refresh_camera(&mut self) {
        self.refresh_camera_while(self.camera_pass());
    }

    fn refresh_camera_while(&mut self, pass: CameraPass) {
        let anchors = mds_doc::camera_anchors(&self.doc, &self.physics.scene.models);
        let frame = self
            .doc
            .prepare_camera_frame(anchors, matches!(pass, CameraPass::Playing { .. }));
        self.camera = scene::camera_frame(frame);
        self.camera_offset = frame.offset;
    }

    pub fn output_size(&self) -> [u32; 2] {
        let s = &self.doc.pmm.settings;
        [s.render_width, s.render_height].map(|v| v.max(1) as u32)
    }

    pub(crate) fn window_projection(&self, size: [u32; 2]) -> [u32; 2] {
        if self.doc.edit.viewport.is_some() {
            self.output_size()
        } else {
            size
        }
    }

    pub fn camera_view(&self, [width, height]: [u32; 2]) -> mds_render::View {
        self.camera
            .view_with_offset(self.camera_offset, width, height)
    }

    pub fn camera_offset(&self) -> [f32; 2] {
        self.camera_offset
    }

    pub fn camera_frame(&self) -> &CameraFrame {
        &self.camera
    }

    /// Whether the scene names a sound that did not load. A window forgets the name instead.
    pub(crate) fn lacks_wave(&self) -> bool {
        self.doc.pmm.wave.enabled != 0 && self.wave.is_none()
    }

    pub(crate) fn wave_read_failed(&mut self) {
        audio::stop();
        self.wave = None;
        disable_wave(&mut self.doc);
        self.modified = true;
    }

    /// The world again from the document, after a new scene.
    fn rebuild(&mut self) -> Result<(), String> {
        self.playback = None;
        self.camera_track = Default::default();
        audio::stop();
        self.wave = wave_of(&mut self.doc, &self.dir);
        self.models_changed()?;
        self.assets = Assets::load(&self.doc, &self.dir)?;
        self.options = Options::of(&self.doc.pmm.timeline);
        self.refresh_camera();
        Ok(())
    }

    pub(crate) fn add_model(
        &mut self,
        path: String,
        data: Vec<u8>,
        prepare: impl FnOnce(&[Arc<Mesh>], &Mesh) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut doc = self.doc.clone();
        doc.apply_with_camera_pose(Command::LoadModel { path, data }, &mut |doc, request| {
            live_camera_anchors(doc, &mut self.physics.scene, request)
        })
        .map_err(|e| e.to_string())?;
        let (at, model) = doc
            .pmm
            .models
            .iter()
            .enumerate()
            .find(|(_, m)| m.slot == doc.pmm.selected_model_slot)
            .ok_or("new model not found")?;
        let mesh = scene::model_mesh(&doc.models[at], model, &self.dir, &doc.edit.access)?;
        let physics = self.new_world(&doc)?;
        prepare(&self.assets.meshes, &mesh)?;
        self.doc = doc;
        self.assets.meshes.insert(at, Arc::new(mesh));
        self.install_world(physics);
        self.modified = true;
        self.refresh_camera();
        Ok(())
    }

    fn document_world(doc: &Document, running: bool) -> Result<PhysicsScene, String> {
        PhysicsScene::open_with(&doc.pmm, running, |i, source| {
            match doc.models.get(i).ok_or("missing document model")? {
                ModelFile::Pmd(p) => mds_pose::model::Model::from_pmd(source.slot, p),
                ModelFile::Pmx(p) => mds_pose::model::Model::from_pmx(source.slot, p),
                ModelFile::Missing => Err("model file not found".into()),
            }
            .map_err(|e| format!("{}: {e}", source.path.text))
        })
    }

    fn new_world(&self, doc: &Document) -> Result<PhysicsScene, String> {
        let mut physics = Self::document_world(doc, true)?;
        self.reapply_physics_menus(&mut physics)?;
        Ok(physics)
    }

    fn install_world(&mut self, physics: PhysicsScene) {
        self.playback = None;
        self.physics = physics;
        // open_with は全モデルのキーを適用し、次の更新での安定化を予約済み。
        self.keys_stale = false;
        self.doc.edit.physics_reset_pending = false;
        self.physics_opens += 1;
        self.sync_physics_pose();
        self.mme.objects_changed(&self.doc);
    }

    fn models_changed(&mut self) -> Result<(), String> {
        let meshes = scene::meshes(&self.doc, &self.dir)?;
        let physics = self.new_world(&self.doc)?;
        self.assets.meshes = meshes;
        self.install_world(physics);
        Ok(())
    }

    /// The menu state the C++ keeps in its one world onto a new world: the floor (285) and
    /// `playbackAlwaysOnOffMode` (271, `command_view_menu.cpp:1163`, cleared only at start-up,
    /// `app_defaults.cpp:239`).
    fn reapply_physics_menus(&self, physics: &mut PhysicsScene) -> Result<(), String> {
        physics.always_on_off = self.physics.always_on_off;
        physics.links_at_once = self.physics.links_at_once;
        if !self.floor {
            physics.set_floor_visible(false)?;
        }
        Ok(())
    }

    /// The state to come back to. Cheap: the model files, the key pools and the undo rings are
    /// shared until one of them is edited.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            doc: self.doc.clone(),
            modified: self.modified,
            options: self.options,
            live: self.physics.live(),
            playing: self.playing(),
            physics_opens: self.physics_opens,
            always_on_off: self.physics.always_on_off,
            floor: self.floor,
            shadow_map: self.shadow_map,
            shadow_map_display: self.shadow_map_display,
            wave: self.wave.clone(),
            mapping: self.mme.mapping(),
        }
    }

    /// Back to `to`, and the window's side with it. The physics world stays unless a model came,
    /// went, was edited in its file or reads its textures under another access. The new world is
    /// built first, so a model that no longer loads leaves everything as it was.
    pub fn restore(&mut self, to: Snapshot) -> Result<(), String> {
        let (was, now) = (Files::of(&self.doc), Files::of(&to.doc));
        let mut files = self.doc.models.iter().zip(&to.doc.models);
        let (access, back) = (&self.doc.edit.access, &to.doc.edit.access);
        let mut models = self.doc.pmm.models.iter();
        let same_models = was.models == now.models
            && files.all(|(a, b)| a.shares(b))
            && models.all(|m| access.same_model(back, m.slot));
        let models = match same_models {
            true => None,
            false => Some((scene::meshes(&to.doc, &self.dir)?, self.new_world(&to.doc)?)),
        };
        let from = std::mem::replace(&mut self.doc, to.doc);
        let steps = |doc: &Document| -> Vec<_> {
            let models = doc.edit.models.iter();
            models.map(|e| e.physics_pose.clone()).collect()
        };
        let (went_on, there_was) = (steps(&from), steps(&self.doc));
        self.modified = to.modified;
        self.options = to.options;
        self.shadow_map = to.shadow_map;
        self.shadow_map_display = to.shadow_map_display;
        if let Some((meshes, world)) = models {
            self.assets.meshes = meshes;
            self.install_world(world);
        }
        self.physics.always_on_off = to.always_on_off;
        if self.doc.pmm.physics.playback_mode != from.pmm.physics.playback_mode {
            self.physics
                .set_physics_mode(self.doc.pmm.physics.playback_mode)?;
        }
        if self.floor != to.floor {
            self.floor = to.floor;
            self.physics.set_floor_visible(to.floor)?;
        }
        if self.wave.as_ref().map(Arc::as_ptr) != to.wave.as_ref().map(Arc::as_ptr) {
            audio::stop();
            self.wave = to.wave;
        }
        if now.accessories != was.accessories {
            self.assets.accessories = Assets::load_accessories(&self.doc, &self.dir);
            // The effects draw meshes of their own.
            self.mme.unload();
        }
        // A background that failed to load has cleared the one on screen, whatever the document
        // says.
        if now.movie != was.movie || self.assets.movie.is_none() {
            self.assets.movie = scene::movie(&self.doc, &self.dir);
        }
        if now.picture != was.picture || self.assets.picture.is_none() {
            self.assets.picture = scene::picture(&self.doc, &self.dir);
        }
        self.mme.set_mapping(to.mapping);
        self.assets.set_edge_scales(&self.doc);
        let playing = self.playing();
        // Stopped in mode 3, no pump steps the hair: where another mode left it, it would stay.
        let left_elsewhere = self.doc.pmm.physics.playback_mode == 3 && went_on != there_was;
        if !playing && (left_elsewhere || !same_pose(&from, &self.doc)) {
            self.physics.reset();
        }
        self.sync_keys()?;
        // Registering a rigid-body bone reads what the last step left on it. A world that was
        // built since, or is yet to settle where the models are, has taken no step there.
        let stale = self.physics_opens != to.physics_opens || self.physics.settling();
        let poses = if stale { there_was } else { went_on };
        for (e, pose) in self.doc.edit.models.iter_mut().zip(poses) {
            e.physics_pose = pose;
        }
        self.physics.take_back_gravity(&to.live)?;
        // While playing, the bones and bodies go on with the keys that play.
        if !playing {
            self.physics.take_back_models(&to.live, stale);
            if to.playing {
                // What the playback left goes to the document's frame, as at a stop.
                self.follow_physics_flags();
                self.sync_keys()?;
            }
        }
        self.refresh_camera();
        Ok(())
    }

    /// The bodies of the bones whose `physicsDisabled` the document sets otherwise than the live
    /// model switch between following the bone and falling, in the modes in which a seek or the
    /// playback does so as it passes the keys. [`Editor::sync_keys`] only takes the flag over, so
    /// this goes before it where the live model comes out of a playback.
    fn follow_physics_flags(&mut self) {
        if self.doc.pmm.physics.playback_mode < 2 {
            return;
        }
        for source in &self.doc.pmm.models {
            let live = &mut self.physics.scene.models;
            let Some(m) = live.iter_mut().find(|m| m.slot == source.slot) else {
                continue;
            };
            for (i, (bone, pose)) in m.bones.iter().zip(&source.bone_pose).enumerate() {
                let off = u8::from(pose.flags[0] == 1);
                if bone.has_rigid_body != 0 && bone.physics_disabled != off {
                    mds_pose::model::Model::notify_bone_physics_mode(&mut m.rigids, i, off);
                }
            }
        }
    }

    /// The edited keys and the saved pose into the live models (an edit moves the keys in place
    /// in the C++; the world stays). The saved pose is what the window shows: the document puts
    /// the keys' pose there where the C++ handler seeks (a paste, a delete, a motion load), and
    /// leaves an edited pose that is not registered yet, which the C++ keeps on screen until the
    /// frame changes. So no seek here; a settle when the command's C++ handler requests one
    /// (`PhysicsResetPending`). While playing the cursor keeps the frame.
    fn sync_keys(&mut self) -> Result<(), String> {
        if self.playing() {
            // `apply_pmm` puts the saved pose on the bones, which would move the playing world;
            // the keys go in when playback stops.
            self.keys_stale = true;
            return Ok(());
        }
        self.keys_stale = false;
        for source in &self.doc.pmm.models {
            if let Some(m) = self
                .physics
                .scene
                .models
                .iter_mut()
                .find(|m| m.slot == source.slot)
            {
                m.apply_pmm(source)?;
            }
        }
        if std::mem::take(&mut self.doc.edit.physics_reset_pending) {
            self.physics.reset();
        }
        Ok(())
    }

    /// A jump to `frame` while stopped (the frame edit, the timeline strip).
    pub fn seek(&mut self, frame: u32) -> Result<(), String> {
        self.stopped()?;
        self.apply(Command::SetFrame(frame))?;
        self.physics.seek(frame);
        // seek がリセットを予約済み。次の編集で同じ要求を処理しない。
        self.doc.edit.physics_reset_pending = false;
        audio::frame_moved(self.wave.as_ref(), frame);
        Ok(())
    }

    /// `StepFrame` (`src/window/ui_frame_step.cpp`), buttons 418 and 419 and the arrow keys.
    pub fn step_frame(&mut self, forward: bool) -> Result<(), String> {
        self.stopped()?;
        self.apply(Command::StepFrame { forward })?;
        let frame = self.current_frame();
        self.physics.step_frame(frame, forward);
        self.doc.edit.physics_reset_pending = false;
        audio::frame_moved(self.wave.as_ref(), frame);
        Ok(())
    }

    /// The play button 408 (`ApplyPlaybackRangeEdits`, `src/window/command_frame_edit.cpp:622`).
    pub fn toggle_play(&mut self, now_ms: u64) -> Result<(), String> {
        if self.recording.is_some() {
            return Err("not while recording".into());
        }
        if let Some(p) = self.playback.take() {
            return self.stop(&p);
        }
        let t = &self.doc.pmm.timeline;
        let (current, last) = (t.current_frame, t.last_registered_frame);
        let p = Playback::start(&self.options, current, last, now_ms);
        let frame_changed = self.options.from_current || self.options.start_frame == current;
        self.advance_camera_track(CameraPass::Playing { cursor: p.start }, true)?;
        self.physics.start_playback(p.start, frame_changed);
        self.playback = Some(p);
        audio::play_from(self.wave.as_ref(), p.start);
        self.refresh_camera();
        Ok(())
    }

    /// `StopPlayback`: the current frame after the stop, every model at it, and a settle.
    fn stop(&mut self, p: &Playback) -> Result<(), String> {
        self.stop_at(p.cursor)?;
        self.refresh_camera();
        Ok(())
    }

    /// [`Editor::stop`] with the cursor at `cursor` seconds; the sound stops too.
    fn stop_at(&mut self, cursor: f32) -> Result<(), String> {
        audio::stop();
        let current = self.doc.pmm.timeline.current_frame;
        let frame = playback::stop_frame(&self.options, cursor, current).max(0) as u32;
        self.apply_command(Command::FinishPlayback { frame: Some(frame) }, false, |e| {
            e.to_string()
        })?;
        if self.keys_stale {
            self.follow_physics_flags();
            self.sync_keys()?;
        }
        self.physics.stop_playback(frame);
        self.doc.edit.physics_reset_pending = false;
        Ok(())
    }

    /// `LoadVsqFile` of the `.vsq` at `path` onto the selected model (menu 224, a dropped file
    /// when `dropped`; [`Document::lip_sync`]), then the frame the load moved to in the live
    /// models, as a seek. Both callers set `SceneModified` after the load, whatever it did
    /// (`command_file_menu.cpp:1169`, `ui_dropfiles.cpp:261`). The `.txt` it writes beside the VSQ
    /// ([`mds_vsq::txt_file`]) is a text-mode file, with CRLF lines on Windows. The inner `Err` is
    /// a load that stopped, whose message box is the caller's.
    pub fn lip_sync(
        &mut self,
        path: &Path,
        dropped: bool,
    ) -> Result<Result<(), mds_vsq::Stop>, String> {
        self.stopped()?;
        let vsq = mds_formats::path::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let run = self.doc.lip_sync(&vsq, dropped);
        if run.is_ok() || !dropped {
            self.modified = true;
        }
        // The keys, the frame and the timeline start change even when a key fails to register.
        self.sync_keys()?;
        let frame = self.current_frame();
        self.physics.seek(frame);
        self.refresh_camera();
        let run = run.map_err(|e| e.to_string())?;
        let txt = mds_vsq::txt_file(path).ok_or("a VSQ path without .vsq")?;
        let mut text = Vec::with_capacity(run.txt.len());
        for &b in &run.txt {
            if cfg!(windows) && b == b'\n' {
                text.push(b'\r');
            }
            text.push(b);
        }
        file::write_atomic(&txt, |writer| {
            use std::io::Write;
            writer.write_all(&text).map_err(|e| e.to_string())
        })?;
        Ok(run.outcome.map(|_| ()))
    }

    /// Menu 278, restore texture (`command_view_menu.cpp:1343`): every texture file read again
    /// ([`Assets::reload_textures`]); returns the files found that did not decode.
    pub fn reload_textures(&mut self) -> Vec<(String, String)> {
        self.assets.reload_textures(&self.doc, &self.dir)
    }

    /// The physics reset, menu 268 (`MDS_CMD_RESET_PHYSICS_BODIES`).
    pub fn reset_physics(&mut self) {
        self.physics.reset();
    }

    /// A window message (`MainWndProc` entry): gate A opens for the next pumps.
    pub fn message(&mut self) {
        self.message_seen = 1;
    }

    /// `AdvanceFrameRenderGate` (`src/app/frame_driver.cpp:61`); whether the stopped pump runs
    /// `PhysicsFrame`.
    fn render_gate(&mut self) -> bool {
        if self.playing() || !self.low_power {
            self.message_seen = 1;
        }
        self.message_seen = match self.message_seen {
            1 => 2,
            2 => 3,
            _ => 0,
        };
        self.message_seen != 0
    }

    /// `doc` with the poses that the physics gives its bones once they are at rest there.
    pub(crate) fn at_rest(&self, mut doc: Document) -> Result<Document, String> {
        let mut physics = self.new_world(&doc)?;
        physics.links_at_once = true;
        physics.tick(0.0)?;
        Self::take_physics_pose(&mut doc, &physics);
        Ok(doc)
    }

    fn sync_physics_pose(&mut self) {
        Self::take_physics_pose(&mut self.doc, &self.physics);
    }

    fn take_physics_pose(doc: &mut Document, physics: &PhysicsScene) {
        for (m, e) in doc.pmm.models.iter().zip(&mut doc.edit.models) {
            e.physics_pose = physics
                .scene
                .models
                .iter()
                .find(|p| p.slot == m.slot)
                .map(|p| {
                    p.bones
                        .iter()
                        .map(|b| {
                            let k = b.ik_backup;
                            ([k[3], k[4], k[5], k[6]], [k[0], k[1], k[2]])
                        })
                        .collect()
                });
        }
    }

    pub(crate) fn frames_per_second(&self) -> i32 {
        self.frame_rate.fps
    }

    /// WinMain が次の画面更新まで待つミリ秒数。録画は出力側の時刻で進む。
    pub fn display_wait_ms(&self, now_ms: u64) -> u64 {
        let Some(last) = self.last_pump_ms else {
            return 0;
        };
        if self.recording.is_some() {
            return 0;
        }
        let limit = self.doc.pmm.view.fps_limit;
        // 不正な PMM で待ち時間が無限にならないよう、起動時の上限に戻す。
        let fps = if limit.is_finite() && limit >= 1.0 {
            limit
        } else {
            60.0
        };
        let elapsed = now_ms.saturating_sub(last) as f32 * 0.001;
        ((1.0 / fps - elapsed) * 1000.0) as u64
    }

    /// One window pass at wall-clock `now_ms`; see the module doc.
    pub fn pump(&mut self, now_ms: u64) -> Result<(), String> {
        let dt = self
            .last_pump_ms
            .map_or(0.0, |t| now_ms.saturating_sub(t) as f32 * 0.001);
        Ok(self.pump_with_delta(now_ms, dt)?)
    }

    pub(crate) fn pump_with_delta(&mut self, now_ms: u64, dt: f32) -> Result<(), Fault> {
        let result = self.pump_inner(now_ms, dt);
        self.sync_physics_pose();
        if result.is_ok() {
            self.refresh_camera();
        }
        result
    }

    fn pump_inner(&mut self, now_ms: u64, dt: f32) -> Result<(), Fault> {
        self.last_pump_ms = Some(now_ms);
        self.frame_rate.tick(dt);
        let gate = self.render_gate();
        if self.mme.switches.auto_reload && now_ms >= self.last_reload_ms + 100 {
            self.last_reload_ms = now_ms;
            self.mme.reload_changed();
        }
        if let Some(mut r) = self.recording.take() {
            if std::mem::take(&mut r.pending) {
                // The pass of the menu command: a stopped `PhysicsFrame`, then section 10 arms
                // the frame steps.
                let start = r.settings.start_frame;
                self.recording = Some(r);
                return Ok(self.arm_steps(start, dt)?);
            }
            return match self.record_pass(&mut r) {
                Ok(true) => {
                    self.recording = Some(r);
                    Ok(())
                }
                Ok(false) => self.finish_recording(r),
                Err(e) => {
                    let _ = self.finish_recording(r);
                    Err(e)
                }
            };
        }
        let Some(mut p) = self.playback else {
            return match gate {
                true => Ok(self.physics.tick(dt)?),
                false => Ok(()),
            };
        };
        match p.pass(&self.options, now_ms) {
            Pass::Playing => {
                self.playback = Some(p);
                let camera =
                    self.advance_camera_track(CameraPass::Playing { cursor: p.cursor }, false);
                self.physics.catch_up(p.cursor, dt)?;
                camera?;
            }
            Pass::Looped => {
                self.playback = Some(p);
                audio::play_from(self.wave.as_ref(), p.start);
                let pass = CameraPass::Playing { cursor: p.start };
                let camera = self
                    .advance_camera_track(pass, true)
                    .and_then(|_| self.advance_camera_track(pass, false));
                self.physics.loop_restart(p.start, dt)?;
                camera?;
            }
            Pass::Stopped => {
                self.playback = None;
                self.stop_at(p.cursor)?;
                return Ok(self.physics.tick(dt)?);
            }
        }
        Ok(())
    }

    /// Starts a recording to `path` (`RecordStartTail`, see [`record`]): the models at the start
    /// frame now; the next pump is the pass that arms the frame steps (section 10 of
    /// `FrameDriver`), the one after writes the first frame. The current frame stays.
    pub fn start_recording(&mut self, settings: &AviSettings, path: &Path) -> Result<(), String> {
        self.stopped()?;
        let mme = if self.mme.active() {
            Some(match settings.format {
                record::AviFormat::UncompressedAvi => self.mme.for_output()?,
                // Preserve the sequence player's first-frame timing.
                record::AviFormat::PngSequence => self.mme.fork(),
            })
        } else {
            None
        };
        let mut recording = Recording::new(settings, path, self.wave.as_ref())?;
        recording.mme = mme;
        self.record_with(recording);
        Ok(())
    }

    /// The stopped scene goes into `r` from the next pass on.
    pub(crate) fn record_with(&mut self, r: Recording) {
        let settings = &r.settings;
        if settings.start_frame != self.doc.pmm.timeline.current_frame {
            self.physics.seek(settings.start_frame.max(0) as u32);
        }
        audio::stop();
        self.recording = Some(r);
        self.refresh_camera();
    }

    /// Esc while recording (`PumpEscStop`): `FinishAviRecord` now.
    pub fn stop_recording(&mut self) -> Result<(), Fault> {
        let result = match self.recording.take() {
            Some(r) => self.finish_recording(r),
            None => Ok(()),
        };
        self.refresh_camera();
        result
    }

    /// One pass of a recording: the frame at the cursor written, N counted, then the frame step
    /// to the next target, or `false` past the end frame.
    fn record_pass(&mut self, r: &mut Recording) -> Result<bool, Fault> {
        let png = matches!(r.settings.format, record::AviFormat::PngSequence);
        let drawn = self.draw_step(r.step(), r.size(), None, |e, f, stage, view| {
            let mme = r.mme.as_ref().unwrap_or(&e.mme);
            if mme.active() {
                mme.render_with_stage(&e.doc, &e.physics, view, *stage, false)
            } else {
                mds_render::render_frame_with(r.gpu(), &scene::output_frame(f, png), stage)
            }
        });
        if let Some(mme) = &r.mme {
            self.mme.take_output_notices(mme);
        }
        r.write(&drawn??).map_err(Fault::File)?;
        r.n += 1;
        let s = &r.settings;
        if !record::records(r.n, s.start_frame, s.end_frame, s.fps) {
            return Ok(false);
        }
        let next = Step::new(r.n, s.start_frame, s.fps);
        r.cursor = next.cursor;
        self.take_step(next)?;
        Ok(true)
    }

    /// The first pass of a run of frame steps from `start`, `dt` seconds after the last pass. The
    /// models are at that frame.
    pub(crate) fn arm_steps(&mut self, start: i32, dt: f32) -> Result<(), String> {
        let cursor = playback::frame_to_seconds(start);
        self.physics.tick(dt)?;
        self.advance_camera_track(CameraPass::Playing { cursor }, true)?;
        let current = self.doc.pmm.timeline.current_frame;
        self.physics.start_playback(cursor, start == current);
        Ok(())
    }

    /// From the step before to `step`.
    pub(crate) fn take_step(&mut self, step: Step) -> Result<(), String> {
        let pass = CameraPass::Playing {
            cursor: step.cursor,
        };
        let camera = self.advance_camera_track(pass, false);
        self.physics.catch_up(step.cursor, 1.0 / step.fps)?;
        camera
    }

    /// The frame that a recording writes at `step`, for `draw`.
    pub(crate) fn draw_step<R>(
        &mut self,
        step: Step,
        size: [u32; 2],
        fixed: Option<&Fixed>,
        draw: impl FnOnce(&Editor, &Frame, &Stage, &View) -> R,
    ) -> Result<R, String> {
        let pass = CameraPass::Playing {
            cursor: step.cursor,
        };
        self.advance_camera_track(pass, false)?;
        self.refresh_camera_while(pass);
        self.draw_at(step.frame(), step.time(), 1.0 / step.fps, size, fixed, draw)
    }

    /// The scene as it stands, stopped, for `draw`.
    pub(crate) fn draw_still<R>(
        &mut self,
        size: [u32; 2],
        fixed: Option<&Fixed>,
        draw: impl FnOnce(&Editor, &Frame, &Stage, &View) -> R,
    ) -> Result<R, String> {
        self.refresh_camera();
        let frame = self.current_frame();
        let time = PlaybackState {
            current_frame: frame as i32,
            ..Default::default()
        };
        self.draw_at(frame, time, 0.0, size, fixed, draw)
    }

    fn draw_at<R>(
        &mut self,
        frame: u32,
        time: PlaybackState,
        elapsed: f32,
        size: [u32; 2],
        fixed: Option<&Fixed>,
        draw: impl FnOnce(&Editor, &Frame, &Stage, &View) -> R,
    ) -> Result<R, String> {
        if let Some(fixed) = fixed {
            (self.camera, self.camera_offset) = (fixed.camera, fixed.offset);
            self.doc.pmm.camera_state[..3].copy_from_slice(&fixed.target);
        }
        let light = match fixed.and_then(|fixed| fixed.light) {
            Some(light) => light,
            None => self.light_while(frame, time.playback_active)?,
        };
        let shot = Shot {
            physics: &self.physics,
            frame,
            camera: &self.camera,
            view_offset: self.camera_offset,
            size,
            samples: &mds_render::SAMPLES_8X,
            picture_viewport: None,
        };
        let view = self.view_lit(frame, size, elapsed, light);
        scene::with_stage_at(&self.doc, &self.assets, &shot, light, time, |f, s| {
            draw(self, f, &self.render_stage(s, size), &view)
        })
    }

    /// `FinishAviRecord`: the file closed, then `StopPlayback` at the cursor.
    fn finish_recording(&mut self, r: Recording) -> Result<(), Fault> {
        let cursor = r.cursor;
        let closed = r.finish().map_err(Fault::File);
        self.stop_at(cursor)?;
        closed
    }

    /// Save: to [`Editor::path`]. `Ok(false)` when there is none (the caller asks for one, as
    /// the C++ falls into Save As).
    pub fn save(&mut self) -> Result<bool, String> {
        let Some(path) = self.path.clone() else {
            return Ok(false);
        };
        self.save_as(&path)?;
        Ok(true)
    }

    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        file::write(&self.doc, path)?;
        if self.mme.switches.auto_save {
            // `MmeAutoSaveEmmForPmm` saves on its own, after the PMM: a failure is only logged.
            let emm = mme::emm_path(path);
            if let Err(e) = std::fs::write(&emm, self.mme.save_emm(&self.doc)) {
                let line = format!("{}: {e}", emm.display());
                self.mme.log.borrow_mut().push(line);
            }
        }
        self.saved_in(path.to_path_buf());
        Ok(())
    }

    /// The file at `path` has this scene now, and is the one of the project.
    pub(crate) fn saved_in(&mut self, path: PathBuf) {
        self.revisions.written_over(&path);
        self.path = Some(path);
        self.modified = false;
    }

    /// The file at `path` was written with the PMD in `slot`, which has that path now.
    pub(crate) fn model_saved_in(&mut self, slot: u8, path: &Path) {
        let mut models = self.doc.pmm.models.iter();
        let Some(i) = models.position(|m| m.slot == slot) else {
            return;
        };
        if let (Ok(path), Ok(data)) = (path.canonicalize(), self.doc.pmd_file(i)) {
            let mut saved = SavedModel {
                path,
                data,
                paths: HashMap::new(),
                models: Vec::new(),
            };
            saved.mark(&mut self.doc, &self.dir);
            self.revisions.model_saved(&mut saved, &self.dir);
        }
        // The PMM may not hold its path.
        self.doc.mark_file(i, false);
    }

    /// The light of `frame` on screen; see the module doc.
    pub fn light(&self, frame: u32) -> Result<Light, String> {
        self.light_while(frame, self.playing())
    }

    /// [`Editor::light`] with `playing` for [`Editor::playing`], which a recording pass, holding
    /// its recording out of the editor, cannot ask.
    fn light_while(&self, frame: u32, playing: bool) -> Result<Light, String> {
        let p = &self.doc.pmm;
        let track = p.settings.options[0] != 0 || p.appearance.follow_camera != 0 && playing;
        if !track {
            let s = p.light_state;
            return Ok(Light {
                color: [s[0], s[1], s[2]],
                direction: [s[3], s[4], s[5]],
            });
        }
        mds_render::scene::light_at(p, frame).ok_or_else(|| format!("light track at frame {frame}"))
    }

    /// The MME view of the frame on screen from the view camera: `frame` at `size`, `elapsed`
    /// seconds after the last.
    pub fn view(&self, frame: u32, size: [u32; 2], elapsed: f32) -> Result<View<'_>, String> {
        Ok(self.view_lit(frame, size, elapsed, self.light(frame)?))
    }

    fn view_lit(&self, frame: u32, size: [u32; 2], elapsed: f32, light: Light) -> View<'_> {
        let ([r, g, b], [x, y, z]) = (light.color, light.direction);
        View {
            camera: &self.camera,
            view_offset: self.camera_offset,
            shadow_map: self.shadow_map,
            shadow_map_display: self.shadow_map_display,
            light: [r, g, b, x, y, z],
            frame,
            elapsed,
            size,
        }
    }

    /// Calls `draw` with the frame on screen at `size`; `samples` as [`Frame::samples`].
    pub fn with_frame<R>(
        &self,
        size: [u32; 2],
        samples: &[[f32; 2]],
        draw: impl FnOnce(&Frame) -> R,
    ) -> Result<R, String> {
        self.with_stage(size, samples, |f, _| draw(f))
    }

    /// [`Editor::with_frame`] with the stage of the frame ([`scene::with_stage`]): shadows,
    /// accessories and the background picture, placed in the whole picture.
    pub fn with_stage<R>(
        &self,
        size: [u32; 2],
        samples: &[[f32; 2]],
        draw: impl FnOnce(&Frame, &Stage) -> R,
    ) -> Result<R, String> {
        let shot = Shot {
            physics: &self.physics,
            frame: self.shown_frame(),
            camera: &self.camera,
            view_offset: self.camera_offset,
            size,
            samples,
            picture_viewport: None,
        };
        let light = self.light(shot.frame)?;
        let time = if let Some(r) = self.recording.as_ref() {
            r.step().time()
        } else if let Some(p) = self.playback {
            PlaybackState {
                playback_active: true,
                cursor_seconds: p.cursor,
                ..Default::default()
            }
        } else {
            PlaybackState {
                current_frame: shot.frame as i32,
                ..Default::default()
            }
        };
        scene::with_stage_at(
            &self.doc,
            &self.assets,
            &shot,
            light,
            time,
            |frame, stage| draw(frame, &self.render_stage(stage, size)),
        )
    }

    fn render_stage<'a>(&self, stage: &Stage<'a>, [width, height]: [u32; 2]) -> Stage<'a> {
        Stage {
            shadow_map: self.shadow_map,
            shadow_map_display: self.shadow_map_display.then_some([
                0.0,
                0.0,
                width as f32,
                height as f32,
            ]),
            ..*stage
        }
    }
}

/// The whole frame a cursor at `cursor` seconds shows ([`Playback::frame`]).
fn cursor_frame(cursor: f32) -> u32 {
    mds_scene::playback_frame(cursor).map_or(0, |f| f as u32)
}

/// The document's WAV, read from its path, when it is enabled and loads.
fn wave_of(doc: &mut Document, dir: &Path) -> Option<Arc<Wave>> {
    let w = &doc.pmm.wave;
    if w.enabled == 0 {
        return None;
    }
    let access = doc.edit.access.of(Asset::Wave);
    match access.enter(|| Wave::load(scene::resolve(dir, &w.path.text))) {
        Ok(wave) => Some(Arc::new(wave)),
        Err(_) => {
            disable_wave(doc);
            None
        }
    }
}

fn disable_wave(doc: &mut Document) {
    let w = &mut doc.pmm.wave;
    w.enabled = 0;
    w.path.text.clear();
    w.path.raw.fill(0);
}

/// Whether both show every model in the same pose, at the same frame.
fn same_pose(a: &Document, b: &Document) -> bool {
    fn bones(d: &Document) -> impl Iterator<Item = ([f32; 3], [f32; 4])> + '_ {
        let bones = d.pmm.models.iter().flat_map(|m| &m.bone_pose);
        bones.map(|b| (b.translation, b.rotation))
    }
    a.pmm.timeline.current_frame == b.pmm.timeline.current_frame && bones(a).eq(bones(b))
}

/// The files a document names, and what those that [`Editor::restore`] has only the names of were
/// allowed to read: when they change, the derived meshes are loaded again.
#[derive(PartialEq)]
pub(crate) struct Files {
    models: Vec<(u8, String)>,
    pub(crate) accessories: Vec<(u8, String, Access)>,
    pub(crate) movie: (u32, String, Access),
    pub(crate) picture: (u32, String, Access),
}

impl Files {
    pub(crate) fn of(doc: &Document) -> Files {
        let p = &doc.pmm;
        let access = |asset| doc.edit.access.of(asset).clone();
        Files {
            models: p
                .models
                .iter()
                .map(|m| (m.slot, m.path.text.clone()))
                .collect(),
            accessories: p
                .accessories
                .iter()
                .map(|a| {
                    (
                        a.slot,
                        a.path.text.clone(),
                        access(Asset::Accessory(a.slot)),
                    )
                })
                .collect(),
            movie: (p.avi.enabled, p.avi.path.text.clone(), access(Asset::Movie)),
            picture: (
                p.picture.enabled,
                p.picture.path.text.clone(),
                access(Asset::Picture),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_stage_uses_the_controls_at_the_output_size() {
        let mut editor = Editor::empty();
        editor.shadow_map = ShadowMapSize::Texels4096;
        editor.shadow_map_display = true;
        let stage = Stage {
            grid: true,
            ..Stage::default()
        };
        let recording = editor.render_stage(&stage, [1920, 1080]);
        assert_eq!(recording.shadow_map, ShadowMapSize::Texels4096);
        assert_eq!(
            recording.shadow_map_display,
            Some([0.0, 0.0, 1920.0, 1080.0])
        );
        assert!(recording.grid);
        assert!(!editor.modified);
    }
}

fn live_camera_anchors(
    doc: &Document,
    scene: &mut mds_pose::Scene,
    request: mds_doc::CameraPoseRequest,
) -> Result<mds_doc::CameraAnchors, mds_doc::Error> {
    use mds_doc::CameraPoseRequest;
    if matches!(request, CameraPoseRequest::AfterFrameSeek) {
        if let Some(i) = scene
            .models
            .iter()
            .position(|m| i32::from(m.slot) == doc.pmm.appearance.camera_parent_model)
        {
            let (before, rest) = scene.models.split_at_mut(i);
            let (parent, after) = rest.split_first_mut().unwrap();
            if let Some(source) = doc.pmm.models.iter().find(|m| m.slot == parent.slot) {
                parent.apply_pmm(source).map_err(mds_doc::Error::Format)?;
            }
            mds_pose::pose::apply_morphs(parent);
            mds_pose::pose::set_physics_mode(
                parent,
                0,
                &mds_pose::pose::Others {
                    models: [before, after],
                },
                i32::from(doc.pmm.physics.playback_mode),
            );
        }
    }
    let mut anchors = mds_doc::camera_anchors(doc, &scene.models);
    if let CameraPoseRequest::AfterModelLoad { slot } = request {
        let i = doc
            .pmm
            .models
            .iter()
            .position(|m| m.slot == slot)
            .ok_or(mds_doc::Error::NotApplicable("new camera model missing"))?;
        let mut model = match &doc.models[i] {
            ModelFile::Pmx(p) => mds_pose::model::Model::from_pmx(slot, p),
            ModelFile::Pmd(p) => mds_pose::model::Model::from_pmd(slot, p),
            ModelFile::Missing => {
                return Err(mds_doc::Error::NotApplicable(
                    "new camera model file missing",
                ))
            }
        }
        .map_err(mds_doc::Error::Format)?;
        model
            .apply_pmm(&doc.pmm.models[i])
            .map_err(mds_doc::Error::Format)?;
        mds_pose::pose::apply_morphs(&mut model);
        mds_pose::pose::set_physics_mode(
            &mut model,
            0,
            &mds_pose::pose::Others {
                models: [&scene.models, &[]],
            },
            i32::from(doc.pmm.physics.playback_mode),
        );
        let initial = mds_doc::camera_anchors(doc, &[model]);
        if slot == doc.pmm.selected_model_slot {
            anchors.selected_root = initial.selected_root;
            anchors.selected_bone = initial.selected_bone;
            anchors.selected_bone_negative = initial.selected_bone_negative;
        }
        if i32::from(slot) == doc.pmm.appearance.camera_parent_model {
            anchors.parent = initial.parent;
        }
    }
    Ok(anchors)
}

#[cfg(test)]
mod camera_pass_tests {
    use super::*;
    #[test]
    fn explicit_recording_pass_keeps_follow_camera_while_recording_is_taken_out() {
        let mut e = Editor::empty();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/rust/chain8.pmx");
        for _ in 0..2 {
            e.load_model(&path).unwrap();
        }
        e.apply(Command::SelectCameraMode).unwrap();
        e.apply(Command::SetCameraParentModel(Some(0))).unwrap();
        e.apply(Command::SetCameraParentBone(2)).unwrap();
        e.edit_camera_controls(|c| {
            c.target = [11.0, 13.0, -37.0];
            c.rotation = [0.2, -0.4, 0.3];
        })
        .unwrap();
        e.apply(Command::RegisterGlobalKeys(vec![
            mds_doc::GlobalTrack::Camera,
        ]))
        .unwrap();
        e.apply(Command::SelectModel(1)).unwrap();
        e.apply(Command::SetFollowCamera(true)).unwrap();
        assert!(!e.playing());
        let pass = CameraPass::Playing { cursor: 0.0 };
        e.advance_camera_track(pass, true).unwrap();
        e.refresh_camera_while(pass);
        assert_eq!(e.camera_offset, [11.0, 13.0]);
        assert_eq!(e.camera.distance, -37.0);
        assert_ne!(e.camera.target, [0.0; 3]);
        let frame = e.camera;
        let raw = e.doc.pmm.camera_state;
        e.camera_view([640, 480]);
        e.with_frame([640, 480], &[[0.0; 2]], |_| ()).unwrap();
        assert_eq!(e.camera, frame);
        assert_eq!(
            e.doc.pmm.camera_state, raw,
            "immutable consumers cannot reanchor"
        );
        e.advance_camera_track(CameraPass::Playing { cursor: 0.01 }, false)
            .unwrap();
        e.edit_camera_controls(|c| c.rotation[1] = 0.9).unwrap();
        e.advance_camera_track(CameraPass::Playing { cursor: 0.02 }, false)
            .unwrap();
        assert_eq!(e.doc.camera_controls().rotation[1], 0.9);
    }
}
