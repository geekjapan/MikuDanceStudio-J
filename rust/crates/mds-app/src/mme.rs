//! MME in the application: the effects the embedded MMEffect of the C++ application loads, drawn
//! through `mds-mmert`.
//!
//! * The assignment ([`Mme::autoload`]): per object (the PMM models, then its accessories) the
//!   effect file beside the object file (`MmeFindEffectFileForModel`,
//!   `third_party/mmeffect/src/mmeffect/emm_manager.cpp`), then the rows of `<pmm stem>.emm`
//!   beside the PMM (`MmeBuildEmmPathForPmm`, `MmeEmmLoad`), as the first frame after a PMM load
//!   applies them.
//! * The frame ([`Mme::render`], [`Mme::render_into`]): `mds_mmert::host`, the host that
//!   `mds-mmert/tests/mmegold.rs` gates on the C++ images, over the document's models (PMX and
//!   PMD, posed) and accessories. [`Mme::render`] draws on a device of its own and reads the
//!   picture back; [`Mme::render_into`] draws on the caller's device into the caller's texture.

mod probe;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use mds_agent::child::this_program;
use mds_doc::{Asset, Document, ModelFile};
use mds_formats::path::{self, Access};
use mds_mmert::declared::{declared, Declared, Object};
use mds_mmert::emm::{self, Assignment, Live};
use mds_mmert::host::{Frame, Host, OffscreenTarget, Source, Viewport};
use mds_mmert::scene::{Offscreen, Overrides};
use mds_mmert::{Gpu, Shaders};
use mds_physics::PhysicsScene;
use mds_render::{scene::stage_at, CameraFrame, Stage};
use mds_shader::vkd3d::Vkd3d;

/// The menu state of MMEffect (`MmeContext::effectEnabled`, `g_autoReload`, `g_emmAutoSave`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches {
    /// Enable Effect, 40006 and Ctrl+Shift+E: off, the scene draws without effects.
    pub enabled: bool,
    /// Auto Reload, 40001: an effect file that changed on disk loads again.
    pub auto_reload: bool,
    /// Auto Save Mapping File, 40022: saving the PMM writes the `.emm` beside it.
    pub auto_save: bool,
    /// 起動時に読んだ [System] SkipValidation。材質のテクニック選択に渡す。
    pub skip_validation: bool,
}

impl Default for Switches {
    /// The checks of `IDR_MME_MENU_JP` (`third_party/mmeffect/res/MMEffect.rc`).
    fn default() -> Switches {
        Switches {
            enabled: true,
            auto_reload: true,
            auto_save: true,
            skip_validation: false,
        }
    }
}

/// Whether the shaders compile in a process of their own.
static APART: AtomicBool = AtomicBool::new(false);

/// From now on an effect that breaks the compiler does not end this process.
pub(crate) fn compile_apart() {
    APART.store(true, Ordering::Relaxed);
}

/// This program as a process that calls [`mds_shader::apart::serve`].
fn worker(library: &Path) -> Command {
    let mut command = Command::new(this_program().unwrap_or_default());
    command.arg("--vkd3d-worker").arg(library);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW
        command.creation_flags(0x0800_0000);
    }
    command
}

/// The view an MME frame is drawn from.
pub struct View<'a> {
    pub camera: &'a CameraFrame,
    pub view_offset: [f32; 2],
    pub shadow_map: mds_render::ShadowMapSize,
    pub shadow_map_display: bool,
    /// `[r, g, b, x, y, z]`: the light color and the direction it travels.
    pub light: [f32; 6],
    pub frame: u32,
    /// `ELAPSEDTIME`.
    pub elapsed: f32,
    pub size: [u32; 2],
}

pub(crate) struct WindowTarget<'a> {
    pub texture: &'a wgpu::Texture,
    pub resolution: [u32; 2],
    pub samples: Option<u32>,
}

/// What the effects of a document are assigned to, apart from the loaded effects themselves.
#[derive(Clone, PartialEq)]
pub(crate) struct Mapping {
    pub(crate) assignments: Vec<Assignment>,
    objects: Vec<ObjectKey>,
    default: (String, Access),
    offscreen: Offscreen,
}

impl Mapping {
    /// The effects of `object` by the rows of the mapping dialog: its own and those in each
    /// offscreen target. `None` when there is no such object.
    fn of(&self, object: &(bool, i32, String)) -> Option<(&Assignment, Vec<Target<'_>>)> {
        let i = self.objects.iter().position(|o| o == object)?;
        let targets = self.offscreen.iter();
        let targets = targets.filter_map(|(target, objects)| Some((target, objects.get(&i)?)));
        Some((&self.assignments[i], targets.collect()))
    }

    /// Whether `now` has other effects on the objects of this mapping, or another default. The
    /// effects that an object brings along are part of its coming.
    pub(crate) fn changed(&self, now: &Mapping) -> bool {
        self.default != now.default
            || self.objects.iter().any(|o| {
                let was = self.of(o);
                match now.of(o) {
                    None => was.is_some_and(|w| *w.0 != Assignment::default() || !w.1.is_empty()),
                    is => is != was,
                }
            })
    }

    /// The effects of `then`, an earlier mapping, on the objects that came back since `now`, or
    /// on `all` of them.
    pub(crate) fn take_back(&mut self, then: &Mapping, now: &Mapping, all: bool) {
        for (i, object) in self.objects.iter().enumerate() {
            let Some(was) = then
                .of(object)
                .filter(|_| all || !now.objects.contains(object))
            else {
                continue;
            };
            self.assignments[i] = was.0.clone();
            for objects in self.offscreen.values_mut() {
                objects.remove(&i);
            }
            for (target, overrides) in was.1 {
                let objects = self.offscreen.entry(target.clone()).or_default();
                objects.insert(i, overrides.clone());
            }
        }
        if all {
            self.default = then.default.clone();
        }
    }
}

/// What came of a mapping file ([`Mme::load_mapping`]).
pub(crate) struct Applied {
    /// 診断コマンドが止まる最初のダイアログ。
    dialog: Option<String>,
    /// How many objects it had rows for.
    pub objects: usize,
    /// The file names of the objects that it had none for.
    pub unmatched: Vec<String>,
    /// The effects in it whose files are not there.
    pub missing: Vec<String>,
}

/// An offscreen target and what the dialog overrides there for one object.
type Target<'a> = (&'a (PathBuf, String), &'a Overrides);

/// The effects of a document and their assignment.
pub struct Mme {
    pub switches: Switches,
    /// One per object: the PMM models in order, then the accessories.
    pub assignments: Vec<Assignment>,
    /// The objects the assignments are of: model or accessory, slot, and stored path.
    objects: Vec<ObjectKey>,
    /// `Default` of the EMM's `[Effect]` section, `""` for `none`.
    pub default: String,
    /// The access the default was set under ([`Mme::set_default`]).
    default_access: Access,
    /// The folder relative effect paths resolve against (the PMM's).
    dir: PathBuf,
    /// The mapping dialog's edits of the offscreen targets (`SasResource::effectOverrides` and
    /// `shownOverrides`). They outlive the effects loading again, which the dialog's every edit
    /// causes here; Reload All clears them.
    pub offscreen: Offscreen,
    /// The MME log (the log window, 40002).
    pub log: RefCell<Vec<String>>,
    /// ウィンドウで確認待ちの MikuMikuEffect の診断。
    pub(crate) warnings: RefCell<VecDeque<String>>,
    /// The device, the compiler and the loaded effects, built at the first MME frame.
    runtime: RefCell<Option<Runtime>>,
    /// 診断時にモデルと一緒に読み込み、EMM によって描画対象から外れた効果。
    initial_effects: Vec<(String, mds_mme::sas::Sas)>,
    /// 旧診断コマンドが PMM の読込後に戻るフォルダー。
    diagnostic_dir: Option<PathBuf>,
    /// The runtime could not start (no adapter or no vkd3d-shader): the scene draws without
    /// effects until [`Mme::unload`], as the C++ draws when MMEffect does not initialize.
    failed: Cell<bool>,
    /// The back buffer `ViewportRatio` targets are sized against; `None` is the frame's size.
    pub backbuffer: Option<(u32, u32)>,
    /// The vkd3d-shader library; `None` is [`Vkd3d::load`]'s (`MDS_VKD3D_LIB`, else beside the
    /// executable).
    pub vkd3d: Option<PathBuf>,
    /// What [`Mme::render`] draws on, with the shaders that it need not compile; `None` is a
    /// device of its own.
    device: Option<(Gpu, Shaders)>,
}

struct Runtime {
    gpu: Gpu,
    /// `None` when it does not load and no object has an effect to compile.
    vk: Option<Vkd3d>,
    host: Host,
    /// Built on a caller's device ([`Mme::render_into`]), not on one of its own.
    shared: bool,
    last_warnings: Vec<String>,
}

// リソースの作成は失敗後も再試行する。連続する同一の警告は一度だけ確認する。
fn queue_warnings(
    pending: &mut VecDeque<String>,
    previous: &mut Vec<String>,
    current: Vec<String>,
) {
    for message in &current {
        if !previous.contains(message) && !pending.contains(message) {
            pending.push_back(message.clone());
        }
    }
    *previous = current;
}

/// The objects of a document as the EMM sees them: the models, then the accessories.
pub fn live(doc: &Document) -> Vec<Live> {
    let p = &doc.pmm;
    let models = p.models.iter().zip(&doc.models).map(|(m, f)| Live {
        model: true,
        slot: i32::from(m.slot),
        path: m.path.text.clone(),
        materials: match f {
            ModelFile::Pmx(x) => x.materials.len() as i32,
            ModelFile::Pmd(d) => d.materials.len() as i32,
            ModelFile::Missing => 0,
        },
        render_class: 0,
    });
    let accessories = p.accessories.iter().map(|a| Live {
        model: false,
        slot: i32::from(a.slot),
        path: a.path.text.clone(),
        materials: 0,
        render_class: 0,
    });
    models.chain(accessories).collect()
}

// ExpGetPmdFilename / ExpGetAcsFilename は使用中スロットを数えた番号を受け取る。
// assignments と描画メッシュの対応順はそのままに、EMM のキーだけをこの番号にする。
fn emm_objects(doc: &Document) -> Vec<Live> {
    let mut objects = live(doc);
    let mut slots: Vec<_> = objects.iter_mut().collect();
    slots.sort_by_key(|o| (o.model, o.slot));
    let mut next = [0, 0];
    for object in slots {
        let index = &mut next[usize::from(object.model)];
        object.slot = *index;
        *index += 1;
    }
    objects
}

/// The effect in the file beside the object `stored` of the project in `dir`; empty without one.
/// `app`: the folder of the program in place of that of the project.
pub(crate) fn effect_beside(dir: &Path, stored: &str, app: Option<&Path>) -> String {
    let object = crate::scene::effect_source(dir, stored, app);
    emm::effect_for_model(&object.to_string_lossy(), "", &|p| {
        path::is_file(&effect_file(app.unwrap_or(dir), p))
    })
}

/// An effect path as an EMM or the assignment stores it, on this system: `\` as the separator,
/// relative to `dir`, with the case-insensitive lookup of Windows.
pub fn effect_file(dir: &Path, stored: &str) -> PathBuf {
    let native = stored.replace('\\', std::path::MAIN_SEPARATOR_STR);
    let windows_rooted = stored.as_bytes().get(1) == Some(&b':');
    let path = match Path::new(&native).is_absolute() || windows_rooted {
        true => PathBuf::from(native),
        false => dir.join(native),
    };
    // Whoever reads the answer is refused then; every frame asks.
    path::unrecorded(|| path::resolve_path_ci(&path)).unwrap_or(path)
}

/// The `.emm` beside a PMM (`MmeBuildEmmPathForPmm`).
pub fn emm_path(pmm: &Path) -> PathBuf {
    pmm.with_extension("emm")
}

/// 非再生時にボーン操作中なら、旧版の EffectRenderEnabled は固定描画を選ぶ。
pub(crate) fn edit_stage<'a>(doc: &Document, mut stage: Stage<'a>) -> Stage<'a> {
    if doc.pmm.timeline.edit_mode < 2 {
        stage.self_shadow = None;
        stage.ground_shadow = None;
        stage.suppress_outlines = true;
    }
    stage
}

/// Composites the readback as an opaque frame for display and ordinary export.
pub(crate) fn opaque_readback(mut pixels: Vec<u8>) -> Vec<u8> {
    for pixel in pixels.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    pixels
}

impl Mme {
    /// No effects: the scene of a document without an EMM and without effect files beside its
    /// objects.
    pub fn none(dir: &Path) -> Mme {
        Mme {
            switches: Switches::default(),
            assignments: Vec::new(),
            objects: Vec::new(),
            default: String::new(),
            default_access: Access::default(),
            dir: dir.to_path_buf(),
            offscreen: Offscreen::new(),
            log: RefCell::new(Vec::new()),
            warnings: RefCell::default(),
            runtime: RefCell::new(None),
            initial_effects: Vec::new(),
            diagnostic_dir: None,
            failed: Cell::new(false),
            backbuffer: None,
            vkd3d: None,
            device: None,
        }
    }

    /// The assignment as it stands, saved or not, for a copy of the scene. The effects load again
    /// there: one that keeps earlier frames starts anew, and a file that changed is read as it is
    /// now.
    pub(crate) fn fork(&self) -> Mme {
        let mapping = self.mapping();
        Mme {
            switches: self.switches,
            assignments: mapping.assignments,
            objects: mapping.objects,
            default: mapping.default.0,
            default_access: mapping.default.1,
            offscreen: mapping.offscreen,
            diagnostic_dir: self.diagnostic_dir.clone(),
            backbuffer: self.backbuffer,
            vkd3d: self.vkd3d.clone(),
            ..Mme::none(&self.dir)
        }
    }

    /// [`Mme::render`] draws on `device` from now on, and tells what the effects warn of. It
    /// takes the shaders that it finds in `known` and adds the others. Its first frame shows the
    /// animated textures, as the frames before it would have left them.
    pub(crate) fn draw_on(&mut self, device: Gpu, known: Shaders) {
        self.device = Some((device, known));
    }

    /// An output with its own targets, initialized to show animated textures immediately.
    pub(crate) fn for_output(&self) -> Result<Mme, String> {
        let gpu = Gpu::new()?.ok_or("MME: no wgpu adapter")?;
        let mut output = self.fork();
        output.draw_on(gpu, Shaders::default());
        Ok(output)
    }

    pub(crate) fn take_output_notices(&self, output: &Mme) {
        self.log.borrow_mut().extend(output.log.take());
        self.warnings.borrow_mut().extend(output.warnings.take());
    }

    /// The assignment of `doc` when it was loaded from `pmm` (see the module doc); `None` is a
    /// scene not saved yet.
    pub fn autoload(doc: &Document, pmm: Option<&Path>) -> Mme {
        Self::autoload_report(doc, pmm, None).0
    }

    pub(crate) fn autoload_report(
        doc: &Document,
        pmm: Option<&Path>,
        diagnostic: Option<(u32, u32)>,
    ) -> (Mme, Option<String>) {
        let dir = pmm.and_then(Path::parent).unwrap_or(Path::new("."));
        Self::autoload_at(doc, pmm, dir, diagnostic)
    }

    pub(crate) fn autoload_in(
        doc: &Document,
        pmm: Option<&Path>,
        dir: &Path,
    ) -> (Mme, Option<String>) {
        Self::autoload_at(doc, pmm, dir, None)
    }

    fn autoload_at(
        doc: &Document,
        pmm: Option<&Path>,
        dir: &Path,
        diagnostic: Option<(u32, u32)>,
    ) -> (Mme, Option<String>) {
        let mut mme = Mme::none(dir);
        if diagnostic.is_some() {
            mme.diagnostic_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_owned));
        }
        mme.objects_changed(doc);
        if let Some(path) = pmm.map(emm_path).and_then(|p| {
            if p.is_file() {
                Some(p)
            } else {
                path::resolve_path_ci(&p)
            }
        }) {
            mme.log
                .borrow_mut()
                .push(format!("AutoLoading: {}\n\n", path.display()));
            let dialog = mme
                .load_mapping(doc, &path, diagnostic)
                .map(|applied| applied.dialog)
                .unwrap_or_else(|e| {
                    mme.log.borrow_mut().push(e.clone());
                    Some(e)
                });
            return (mme, dialog);
        }
        (mme, None)
    }

    /// The effect file beside each object file, where the object has none.
    // MmeEngineLoadEffectFile は FX の親フォルダーへ移動した後、
    // D3DXCreateEffectFromFileW に元のパスをそのまま渡す。
    fn assigned_file(&self, stored: &str) -> PathBuf {
        if let Some(dir) = &self.diagnostic_dir {
            let native = stored.replace('\\', std::path::MAIN_SEPARATOR_STR);
            if let Some(parent) = Path::new(&native).parent() {
                return effect_file(&dir.join(parent), stored);
            }
        }
        effect_file(&self.dir, stored)
    }

    /// The assignment of the object `l` when it comes into the scene
    /// (`MmeFindEffectFileForModel`): the effect in the file beside it, else the default.
    fn at_load(&self, doc: &Document, l: &Live) -> Assignment {
        let mut a = Assignment::default();
        let app = self.diagnostic_dir.as_deref();
        access_of(doc, l).enter(|| a.assign(-1, effect_beside(&self.dir, &l.path, app)));
        if a.effect.is_empty() && !self.default.is_empty() {
            self.default_access.enter(|| {
                if path::is_file(&self.assigned_file(&self.default)) {
                    a.assign(-1, self.default.clone());
                }
            });
        }
        a
    }

    /// The default effect from now on, set just now under the access in force.
    pub(crate) fn set_default(&mut self, effect: String) {
        self.default = effect;
        self.default_access = Access::current();
    }

    /// The default effect and its access, for [`Mme::restore_default`].
    pub(crate) fn default_effect(&self) -> (String, Access) {
        (self.default.clone(), self.default_access.clone())
    }

    pub(crate) fn restore_default(&mut self, (effect, access): (String, Access)) {
        access.enter(|| self.set_default(effect));
    }

    /// The effects that were there in `before`, of the same objects, have the access of then. One
    /// who loads a mapping may read less than the person whose effects it names again.
    pub(crate) fn keep_access(&mut self, before: &Mapping) {
        for (now, before) in self.assignments.iter_mut().zip(&before.assignments) {
            now.keep_access(before);
        }
        if self.default == before.default.0 {
            self.default_access = before.default.1.clone();
        }
    }

    /// `MmeEmmLoad`: the rows of the EMM at `path` over the assignment.
    pub fn load_emm(&mut self, doc: &Document, path: &Path) -> Result<(), String> {
        self.load_mapping(doc, path, None).map(|_| ())
    }

    pub(crate) fn load_mapping(
        &mut self,
        doc: &Document,
        path: &Path,
        diagnostic: Option<(u32, u32)>,
    ) -> Result<Applied, String> {
        let bytes = path::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let name = path.to_string_lossy();
        let (parsed, log) = emm::parse_emm(&bytes, &name);
        let dialog = log.iter().find(|l| l.message_box).map(|l| l.text.clone());
        self.log
            .borrow_mut()
            .extend(log.into_iter().map(|l| l.text));
        let parsed = parsed.ok_or_else(|| format!("{name}: not an EMM file"))?;
        let live = emm_objects(doc);
        self.assignments
            .resize_with(live.len(), Assignment::default);
        let dir = self.dir.clone();
        let cwd = dir.to_string_lossy().into_owned();
        let base = self.diagnostic_dir.as_deref().unwrap_or(&dir);
        let exists = |p: &str| path::is_file(&effect_file(base, p));
        let (default, report) =
            emm::apply_emm(&parsed, &name, &live, &mut self.assignments, &cwd, &exists);
        self.set_default(default);
        self.initial_effects.clear();
        if let Some(size) = diagnostic.filter(|_| !report.replaced.is_empty()) {
            let vk = self.compiler()?;
            for previous in report.replaced {
                let file = self.assigned_file(&previous.file);
                match mds_mmert::Effect::inspect_for_output(&file, size, &vk) {
                    Ok(sas) => self.initial_effects.push((previous.file, sas)),
                    Err(mds_mmert::LoadError::Dialog(message)) => return Err(message),
                    Err(_) if previous.subset => (),
                    Err(e) => {
                        return Err(format!(
                            "Failed to load effect file: {}: {e}",
                            file.display()
                        ))
                    }
                }
            }
        }
        let dialog = dialog.or_else(|| {
            report
                .log
                .iter()
                .find(|l| l.message_box)
                .map(|l| l.text.clone())
        });
        self.log
            .borrow_mut()
            .extend(report.log.into_iter().map(|l| l.text));
        self.unload();
        Ok(Applied {
            dialog,
            objects: live.len() - report.unmatched.len(),
            unmatched: report.unmatched,
            missing: report.missing,
        })
    }

    /// `MmeEmmSave`: the EMM bytes of the assignment.
    pub fn save_emm(&self, doc: &Document) -> Vec<u8> {
        let cwd = self.dir.to_string_lossy();
        emm::save_emm(&emm_objects(doc), &self.assignments, &self.default, &cwd)
    }

    /// The effects that do not come back from the file of [`Mme::save_emm`].
    pub(crate) fn lost_in_emm(&self, doc: &Document) -> Vec<String> {
        let cwd = self.dir.to_string_lossy();
        let live = emm_objects(doc);
        let mut back = vec![Assignment::default(); live.len()];
        let mut default = Assignment::default();
        if let (Some(emm), _) = emm::parse_emm(&self.save_emm(doc), "") {
            default.effect = emm::apply_emm(&emm, "", &live, &mut back, &cwd, &|_| true).0;
        }
        let was = Assignment {
            effect: self.default.clone(),
            ..Assignment::default()
        };
        let mut lost = emm::lost(&was, &default, &cwd);
        let pairs = self.assignments.iter().zip(&back);
        lost.extend(pairs.flat_map(|(was, now)| emm::lost(was, now, &cwd)));
        lost
    }

    /// The folder relative effect paths resolve against.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// `DlgDisassembleFlow` (`mme_dlg.cpp:1459`): the effect `stored` (as an assignment stores
    /// it) in shader assembly, with `\r\n` line breaks (`DlgDisassembleNormalizeLineEnds`,
    /// `:1406`); empty when it does not load, as the C++ shows an empty window. `assigned` is the
    /// access of the assignment.
    pub fn disassemble(&self, stored: &str, assigned: &Access) -> String {
        let text = self.compiler();
        match text.and_then(|vk| self.assembly(&vk, stored, assigned)) {
            Ok(t) => crlf(&t),
            Err(e) => {
                self.log.borrow_mut().push(e);
                String::new()
            }
        }
    }

    /// The text of [`Mme::disassemble`]. It goes to the caller, so an agent's own access holds
    /// for an effect of anyone.
    pub(crate) fn assembly(
        &self,
        vk: &Vkd3d,
        stored: &str,
        assigned: &Access,
    ) -> Result<String, String> {
        let caller = Access::current();
        let access = if caller == Access::default() {
            assigned
        } else {
            &caller
        };
        access.enter(|| mds_shader::disassemble_file(vk, &effect_file(&self.dir, stored)))
    }

    /// The offscreen targets of the loaded effects, the tabs of the mapping dialog.
    pub fn offscreen_targets(&self) -> Vec<OffscreenTarget> {
        self.runtime
            .borrow()
            .as_ref()
            .map_or_else(Vec::new, |r| r.host.offscreen_targets())
    }

    /// How many different effect files are loaded, including those of the offscreen turns.
    pub fn loaded(&self) -> usize {
        self.runtime.borrow().as_ref().map_or(0, |r| {
            r.host
                .effects()
                .iter()
                .map(|e| &e.file)
                .collect::<std::collections::HashSet<_>>()
                .len()
        })
    }

    /// The offscreen targets that the effects declare as they are assigned now, loaded or not.
    pub(crate) fn declared(&self, doc: &Document) -> Declared {
        let live = live(doc);
        let objects = live.iter().zip(&self.assignments);
        let objects: Vec<_> = objects
            .map(|(l, main)| Object {
                name: crate::edit::effect::file_name(&l.path),
                materials: l.materials,
                main,
            })
            .collect();
        declared(&objects, &self.offscreen, &|p| self.assigned_file(p))
    }

    /// Whether they did not start ([`Mme::unload`] tries again).
    pub(crate) fn has_failed(&self) -> bool {
        self.failed.get()
    }

    /// Whether a frame draws through MME: effects on, and an object with an effect or one that is
    /// hidden, whole or in part (`MmeEmmEffectiveSubsetShown` asks for no effect).
    pub fn active(&self) -> bool {
        let hides = |a: &Assignment| !a.shown || a.subset_shows.values().any(|shown| !shown);
        self.switches.enabled
            && !self.failed.get()
            && (self.has_effect() || self.assignments.iter().any(hides))
    }

    /// Whether a frame draws with effects, which take the compiler and the frames before.
    pub(crate) fn draws_effects(&self) -> bool {
        self.active() && self.has_effect()
    }

    pub(crate) fn has_effect(&self) -> bool {
        self.assignments
            .iter()
            .any(|a| !a.effect.is_empty() || a.subsets.values().any(|p| !p.is_empty()))
    }

    /// 補助出力は、割り当てられたエフェクトをファイルごとに一度だけ検証する。
    pub(crate) fn validate_effects(&self, backbuffer: (u32, u32)) -> Result<(), String> {
        if !self.draws_effects() {
            return Ok(());
        }
        let vk = self.compiler()?;
        let mut visited = std::collections::HashSet::new();
        // 同じ FX が両方にある場合はファイル単位のエラーも扱う全体割り当てを先に見る。
        // 材質だけのコンパイル失敗は無視するが、シェーダー診断は旧版でも表示される。
        let whole = self.assignments.iter().map(|a| (&a.effect, false));
        let subsets = self
            .assignments
            .iter()
            .flat_map(|a| a.subsets.values().map(|p| (p, true)));
        for (path, subset) in whole.chain(subsets) {
            if path.is_empty() {
                continue;
            }
            let file = self.assigned_file(path);
            if visited.insert(file.clone()) {
                match mds_mmert::Effect::inspect_for_output(&file, backbuffer, &vk) {
                    Err(mds_mmert::LoadError::Dialog(message)) => return Err(message),
                    Err(e) if !subset => {
                        return Err(format!(
                            "Failed to load effect file: {}: {e}",
                            file.display()
                        ))
                    }
                    _ => (),
                }
            }
        }
        Ok(())
    }

    pub(crate) fn compiler(&self) -> Result<Vkd3d, String> {
        let vk = match &self.vkd3d {
            Some(p) => Vkd3d::open(p),
            None => Vkd3d::load(),
        };
        let vk = vk.map_err(|e| format!("MME: vkd3d-shader: {e}"))?;
        Ok(match APART.load(Ordering::Relaxed) {
            true => vk.apart(worker),
            false => vk,
        })
    }

    /// The objects changed (a model or accessory loaded or deleted): the assignment follows
    /// the new list, the meshes load again.
    pub fn objects_changed(&mut self, doc: &Document) {
        self.set_mapping(self.mapping_of(doc));
        self.unload();
    }

    /// The assignment that follows from this one when the objects are those of `doc`. Only one that
    /// is new gets an effect by itself: the person may have taken it off the others.
    pub(crate) fn mapping_of(&self, doc: &Document) -> Mapping {
        let mut new = self.mapping();
        let old = std::mem::take(&mut new.assignments);
        let live = live(doc);
        let objects: Vec<_> = live.iter().map(key).collect();
        let was: Vec<Option<usize>> = objects
            .iter()
            .map(|now| self.objects.iter().position(|o| o == now))
            .collect();
        new.objects = objects;
        let assigned = was.iter().zip(&live).map(|(i, l)| match i {
            Some(i) => old[*i].clone(),
            None => self.at_load(doc, l),
        });
        new.assignments = assigned.collect();
        for objects in new.offscreen.values_mut() {
            let old = std::mem::take(objects);
            for (now, i) in was.iter().enumerate() {
                if let Some(o) = i.and_then(|i| old.get(&i)) {
                    objects.insert(now, o.clone());
                }
            }
        }
        new
    }

    /// What tells the objects of the assignments apart, in their order.
    pub(crate) fn objects(&self) -> &[ObjectKey] {
        &self.objects
    }

    pub(crate) fn mapping(&self) -> Mapping {
        Mapping {
            assignments: self.assignments.clone(),
            objects: self.objects.clone(),
            default: self.default_effect(),
            offscreen: self.offscreen.clone(),
        }
    }

    /// Puts back what [`Mme::mapping`] gave; the effects load again only when it differs. A frame
    /// takes the edits of the offscreen targets as they are, so for those the effects stay.
    pub(crate) fn set_mapping(&mut self, mut mapping: Mapping) {
        self.offscreen = std::mem::take(&mut mapping.offscreen);
        let mut now = self.mapping();
        now.offscreen.clear();
        if now == mapping {
            return;
        }
        self.assignments = mapping.assignments;
        self.objects = mapping.objects;
        self.restore_default(mapping.default);
        self.unload();
    }

    /// Every effect and mesh again at the next frame (Reload All, 40004).
    pub fn unload(&self) {
        *self.runtime.borrow_mut() = None;
        self.warnings.borrow_mut().clear();
        self.failed.set(false);
    }

    /// The effects whose file changed on disk since they loaded (Auto Reload, 40001): those load
    /// again at the next frame. Returns how many.
    pub fn reload_changed(&self) -> usize {
        let mut rt = self.runtime.borrow_mut();
        rt.as_mut().map_or(0, |rt| rt.host.reload_changed())
    }

    /// Draws the frame of `view` with the effects and returns its RGBA pixels, top row first.
    pub fn render(
        &self,
        doc: &Document,
        physics: &PhysicsScene,
        view: &View,
    ) -> Result<Vec<u8>, String> {
        self.render_with_stage(doc, physics, view, stage_at(&doc.pmm, view.frame), false)
    }

    pub(crate) fn render_with_stage(
        &self,
        doc: &Document,
        physics: &PhysicsScene,
        view: &View,
        stage: Stage<'_>,
        stop_on_dialog: bool,
    ) -> Result<Vec<u8>, String> {
        self.render_in_viewport(doc, physics, view, stage, stop_on_dialog, None)
            .map(opaque_readback)
    }

    /// Reads the render target with the alpha written by its passes.
    pub(crate) fn render_in_viewport(
        &self,
        doc: &Document,
        physics: &PhysicsScene,
        view: &View,
        stage: Stage<'_>,
        stop_on_dialog: bool,
        viewport: Option<Viewport>,
    ) -> Result<Vec<u8>, String> {
        let mut slot = self.runtime.borrow_mut();
        let rt = self.runtime_on(&mut slot, doc, view.size, None)?;
        let dialog = self.frame(rt, doc, physics, view, stage, viewport);
        if let (true, Some(error)) = (stop_on_dialog, dialog) {
            return Err(error);
        }
        let target = rt.host.target().ok_or("no MME frame")?;
        target.read(&rt.gpu)
    }

    /// [`Mme::render`] on `device` (a window's) into `texture`, a texture of `view.size` with
    /// `RENDER_ATTACHMENT` usage, with no read back. The runtime starts again on another device.
    pub fn render_into(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        doc: &Document,
        physics: &PhysicsScene,
        view: &View,
        texture: &wgpu::Texture,
    ) -> Result<(), String> {
        self.render_into_with_stage(
            &Gpu::from_device(device, queue, "window"),
            doc,
            physics,
            view,
            WindowTarget {
                texture,
                resolution: view.size,
                samples: None,
            },
            stage_at(&doc.pmm, view.frame),
        )
    }

    pub(crate) fn render_into_with_stage(
        &self,
        device: &Gpu,
        doc: &Document,
        physics: &PhysicsScene,
        view: &View,
        target: WindowTarget<'_>,
        stage: Stage<'_>,
    ) -> Result<(), String> {
        let mut slot = self.runtime.borrow_mut();
        let rt = self.runtime_on(&mut slot, doc, view.size, Some(device))?;
        rt.host.window_samples = target.samples;
        let viewport = Viewport {
            resolution: target.resolution.into(),
            size: view.size.into(),
        };
        self.frame(rt, doc, physics, view, stage, Some(viewport));
        let Runtime { gpu, host, .. } = rt;
        host.output_into(gpu, target.texture)
    }

    /// 初期化が失敗したフレーム以降も、旧版と同じく成功するまで試す。
    /// 成功してもエフェクトは再読み込みまで無効のままにする。
    pub(crate) fn retry_failed_device(&self, doc: &Document, size: [u32; 2], device: &Gpu) {
        if self.failed.get() {
            // エラーは runtime_on が記録する。画面は通常描画を続ける。
            let _ = self.runtime_on(&mut self.runtime.borrow_mut(), doc, size, Some(device));
        }
    }

    /// The runtime, started at the first frame (and on `device` when it runs on another one).
    fn runtime_on<'a>(
        &self,
        slot: &'a mut Option<Runtime>,
        doc: &Document,
        size: [u32; 2],
        device: Option<&Gpu>,
    ) -> Result<&'a mut Runtime, String> {
        // Devices of two wgpu instances can compare equal, so the runtime also starts again
        // when it moves between its own device and a caller's.
        if slot.as_ref().is_some_and(|rt| {
            rt.shared != device.is_some() || device.is_some_and(|gpu| rt.gpu.device != gpu.device)
        }) {
            *slot = None;
        }
        if slot.is_none() {
            let started = self.start(doc, size, device).inspect_err(|e| {
                self.failed.set(true);
                self.log.borrow_mut().push(e.clone());
            });
            *slot = Some(started?);
        }
        Ok(slot.as_mut().expect("runtime built above"))
    }

    fn frame(
        &self,
        rt: &mut Runtime,
        doc: &Document,
        physics: &PhysicsScene,
        view: &View,
        stage: Stage<'_>,
        viewport: Option<Viewport>,
    ) -> Option<String> {
        let resolve = |p: &str| self.assigned_file(p);
        let f = Frame {
            pmm: &doc.pmm,
            poses: &physics.scene.models,
            camera: view.camera,
            view_offset: view.view_offset,
            shadow_map: view.shadow_map,
            shadow_map_display: view.shadow_map_display,
            light: view.light,
            frame: view.frame,
            elapsed: view.elapsed,
            size: (view.size[0], view.size[1]),
            assignments: &self.assignments,
            offscreen: &self.offscreen,
            resolve: &resolve,
        };
        let Runtime { gpu, vk, host, .. } = rt;
        host.playing = physics.playing();
        host.skip_validation = self.switches.skip_validation;
        let (report, errors) =
            gpu.scoped(|| host.render_in_viewport(gpu, vk.as_ref(), &f, stage, viewport));
        let mut l = self.log.borrow_mut();
        l.extend(report.log);
        if rt.shared || self.device.is_some() {
            let mut warnings = report.warnings;
            // The window has told of an effect that does not load when it was assigned.
            if let (Some(_), Some(message)) = (&self.device, &report.dialog) {
                if !warnings.contains(message) {
                    warnings.push(message.clone());
                }
            }
            queue_warnings(
                &mut self.warnings.borrow_mut(),
                &mut rt.last_warnings,
                warnings,
            );
        }
        // A fault comes again with every frame.
        let mut once = |line: String| {
            if !l.iter().rev().take(2).any(|last| *last == line) {
                l.push(line);
            }
        };
        if !report.skipped.is_empty() {
            once(format!("skipped draws: {:?}", report.skipped));
        }
        if !errors.is_empty() {
            once(format!("wgpu errors: {errors:?}"));
        }
        report.dialog
    }

    fn start(
        &self,
        doc: &Document,
        size: [u32; 2],
        device: Option<&Gpu>,
    ) -> Result<Runtime, String> {
        let gpu = match device {
            Some(gpu) => gpu.clone(),
            None => match &self.device {
                Some((gpu, _)) => gpu.clone(),
                None => Gpu::new()?.ok_or("MME: no wgpu adapter")?,
            },
        };
        let vk = match self.compiler() {
            Err(_) if !self.has_effect() => None,
            vk => Some(vk?),
        };
        let mut host = Host::new(self.backbuffer.unwrap_or((size[0], size[1])));
        host.shaders = self.device.as_ref().map(|(_, known)| known.clone());
        host.animes_from_start = self.device.is_some();
        let mut log = self.log.borrow_mut();
        for (m, file) in doc.pmm.models.iter().zip(&doc.models) {
            let source = match file {
                ModelFile::Pmx(pmx) => Source::Pmx(pmx),
                ModelFile::Pmd(pmd) => Source::Pmd(pmd),
                ModelFile::Missing => Source::Missing,
            };
            let access = &doc.edit.access;
            let whole = access.of(Asset::Model(m.slot));
            let path = whole.enter(|| crate::scene::resolve(&self.dir, &m.path.text));
            let mut read = beside(&path);
            let added = host.add_with_shared(
                &gpu,
                &m.path.text,
                source,
                m.edge_scale,
                |name| access.of_texture(m.slot, name).enter(|| read(name)),
                shared_toon,
            );
            log.extend(added.err());
        }
        for a in &doc.pmm.accessories {
            let added = doc.edit.access.of(Asset::Accessory(a.slot)).enter(|| {
                let path = crate::scene::resolve(&self.dir, &a.path.text);
                let source =
                    mds_accessory::vac::load_file(&path).map_or(Source::Missing, Source::Accessory);
                host.add_with_shared(&gpu, &a.path.text, source, 1.0, beside(&path), shared_toon)
            });
            log.extend(added.err());
        }
        Ok(Runtime {
            gpu,
            vk,
            host,
            shared: device.is_some(),
            last_warnings: Vec::new(),
        })
    }
}

/// `DlgDisassembleNormalizeLineEnds`: every `\n`, `\r` or `\r\n` ends a line with `\r\n`, NULs
/// drop, and a last line without a break gets one.
fn crlf(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    let mut chars = text.chars().peekable();
    let mut line = String::new();
    while let Some(c) = chars.next() {
        match c {
            '\n' | '\r' => {
                out.push_str(&line);
                out.push_str("\r\n");
                line.clear();
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
            }
            '\0' => {}
            c => line.push(c),
        }
    }
    if !line.is_empty() {
        out.push_str(&line);
        out.push_str("\r\n");
    }
    out
}

fn access_of<'a>(doc: &'a Document, object: &Live) -> &'a Access {
    let slot = object.slot as u8;
    doc.edit.access.of(match object.model {
        true => Asset::Model(slot),
        false => Asset::Accessory(slot),
    })
}

/// Whether it is a model, its slot and its path.
pub(crate) type ObjectKey = (bool, i32, String);

fn key(l: &Live) -> ObjectKey {
    (l.model, l.slot, l.path.clone())
}

/// A reader of the texture names a file at `file` stores (relative to its folder, `\` or `/`).
fn beside(file: &Path) -> impl FnMut(&str) -> Option<Vec<u8>> + '_ {
    let folder = file.parent().unwrap_or(Path::new("."));
    move |name| {
        let read = |n: &str| mds_image::read(&effect_file(folder, n)).ok();
        crate::scene::texture_lookup(name, crate::scene::is_pmd(file), read)
    }
}

/// Shared toon files are application data, independently of the object's folder and of what the
/// object may read. `name` is one of the ten fixed ones.
fn shared_toon(name: &str) -> Option<Vec<u8>> {
    Access::default().enter(|| {
        let file = path::resolve_ci(Path::new("."), &format!("data/{name}"))?;
        std::fs::read(file).ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_keep_pending_warnings_in_order_and_report_a_new_failure_after_recovery() {
        let mme = Mme::none(Path::new("."));
        let mut last = Vec::new();
        let mut frame = |messages: &[&str]| {
            let current = messages.iter().map(|s| s.to_string()).collect();
            queue_warnings(&mut mme.warnings.borrow_mut(), &mut last, current);
        };
        frame(&["A", "B"]);
        frame(&["B", "A"]);
        assert_eq!(mme.warnings.borrow_mut().pop_front().as_deref(), Some("A"));
        frame(&["A", "C"]);
        frame(&["B", "C"]);
        assert_eq!(mme.warnings.borrow_mut().pop_front().as_deref(), Some("B"));
        assert_eq!(mme.warnings.borrow_mut().pop_front().as_deref(), Some("C"));
        frame(&["C"]);
        assert!(mme.warnings.borrow().is_empty());
        frame(&[]);
        frame(&["C"]);
        assert_eq!(mme.warnings.borrow().len(), 1);
        mme.unload();
        assert!(mme.warnings.borrow().is_empty());
    }

    #[test]
    fn effect_paths_and_texture_reader_match_windows_case() {
        let dir = std::env::temp_dir().join(format!("mds-mme-paths-{}", std::process::id()));
        let materials = dir.join("Materials");
        std::fs::create_dir_all(&materials).unwrap();
        let effect = materials.join("Material_2.0.fx");
        std::fs::write(&effect, b"effect").unwrap();
        let texture = materials.join("Diffuse.PNG");
        std::fs::write(&texture, b"texture").unwrap();
        let model = materials.join("material_2.0.pmx");
        std::fs::write(&model, b"").unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/rust/mmegold/control.pmm");
        let mut doc = Document::load(&std::fs::read(fixture).unwrap(), |_| None).unwrap();
        doc.pmm.models[0].path.text = model.to_string_lossy().into_owned();
        let mme = Mme::autoload(&doc, None);
        assert!(!mme.assignments[0].effect.is_empty());
        for (base, stored) in [
            (Path::new(""), mme.assignments[0].effect.as_str()),
            (dir.as_path(), "Materials/Material_2.0.fx"),
            (dir.as_path(), "materials\\material_2.0.FX"),
            (dir.as_path(), "materials/../MATERIALS/material_2.0.fx"),
        ] {
            let native = base.join(stored.replace('\\', "/"));
            let expected = if native.is_file() {
                native
            } else {
                effect.clone()
            };
            let resolved = effect_file(base, stored);
            assert_eq!(resolved, expected);
            assert_eq!(std::fs::read(resolved).unwrap(), b"effect");
        }
        let absolute = dir.join("materials/material_2.0.FX");
        let expected = if absolute.is_file() {
            absolute.clone()
        } else {
            effect.clone()
        };
        let resolved = effect_file(Path::new("unused"), absolute.to_str().unwrap());
        assert_eq!(resolved, expected);
        assert_eq!(std::fs::read(resolved).unwrap(), b"effect");
        assert_eq!(
            beside(&effect)("..\\materials\\diffuse.png"),
            Some(b"texture".to_vec())
        );
        assert_eq!(beside(&effect)("missing.png"), None);
        assert_eq!(
            effect_file(&dir, "missing\\effect.fx"),
            dir.join("missing/effect.fx")
        );
        assert_eq!(
            effect_file(&dir, "C:\\missing\\effect.fx"),
            PathBuf::from("C:/missing/effect.fx")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn shared_toon_reads_actual_data_case_in_an_isolated_process() {
        const CHILD: &str = "MDS_TEST_SHARED_TOON_CHILD";
        if std::env::var_os(CHILD).is_some() {
            assert_eq!(shared_toon("toon01.bmp"), Some(b"shared toon".to_vec()));
            assert_eq!(shared_toon("missing.bmp"), None);
            return;
        }
        let dir = std::env::temp_dir().join(format!("mds-shared-toon-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Data")).unwrap();
        std::fs::write(dir.join("Data/Toon01.BMP"), b"shared toon").unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "mme::tests::shared_toon_reads_actual_data_case_in_an_isolated_process",
            ])
            .env(CHILD, "1")
            .current_dir(&dir)
            .status()
            .unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        assert!(status.success());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn effect_paths_prefer_exact_case_then_deterministic_fallback() {
        let dir = std::env::temp_dir().join(format!("mds-mme-path-case-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["Effect.fx", "effect.fx"] {
            std::fs::write(dir.join(name), name).unwrap();
        }
        assert_eq!(effect_file(&dir, "effect.fx"), dir.join("effect.fx"));
        assert_eq!(effect_file(&dir, "EFFECT.FX"), dir.join("Effect.fx"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
