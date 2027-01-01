//! The host MMEffect runs in: the scene's objects, the frame's camera and light, and the order of
//! the draws of one frame, as the C++ application drives MMEffect. `tests/mmegold.rs` (against
//! the C++ images) and `mds-app` both draw through it.
//!
//! * The camera, light and world matrices are composed as `SetupFrameWorldTransform`
//!   (`src/render/debug_geometry.cpp`) and `OnBeginScene` do ([`scene`]); the orthographic
//!   projection is the one `SetupFrameWorldTransform` installs.
//! * The objects ([`Host::add`]): PMX and PMD models, posed every frame through `mds-skin` from
//!   the bone matrices and morph values of `mds-pose`, and accessories.
//! * 影マップを一度作り、オフスクリーンと主シーンで共有する。各描画先で
//!   地面影、本体、輪郭の順に材質ごとの手法を実行する。主画面の後処理は逆順で
//!   ScriptExternal まで進め、一度だけシーンを描いたあと、描画順に再開する。
//! * What each subset of an object draws in a target follows the draw gate of `callbacks.cpp`
//!   (`MmeHandleDrawIndexedPrimitive`): a hidden subset nothing; a subset with an effect that
//!   loads and has a technique for it, that effect; every other subset is the host's own draw,
//!   the raw draw the C++ forwards. In an offscreen turn the target's rows and the mapping
//!   dialog's overrides ([`Frame::offscreen`]) say which effect, as [`crate::scene`] resolves.
//! * 標準描画には本体と輪郭を別々に指定する。MME の深度とステンシルには同じ
//!   頂点を描き、地面影の重複と裏に回った物体の上書きを防ぐ。

mod depth;
mod order;
use depth::{Depth, Pass};
use order::{draw_order, DrawOrder};

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use mds_accessory::{Accessory, AccessoryState};
use mds_formats::path::{modified, Access};
use mds_formats::pmd::Pmd;
use mds_formats::pmm::Pmm;
use mds_formats::pmx::Pmx;
use mds_math::{d3dx9, Mat4};
use mds_mme::sas::SEM_OFFSCREEN;
use mds_pose::model::Model as Posed;
use mds_render::{
    AccessoryDraw, AccessoryMesh, CameraFrame, Light, MaterialPasses, Mesh, Pose, Renderer, Stage,
    StandardDraw,
};
use mds_shader::vkd3d::Vkd3d;
use mds_skin::Skin;

use crate::bind::{look_at_lh, mul, perspective_lh, Mat, DRAW_OBJECT};
use crate::control::{Controls, Object};
use crate::declared::targets_of;
use crate::emm::Assignment;
use crate::exec::{SceneTarget, SnapshotCache};
use crate::scene::{turn_binding, Offscreen, TurnDraw, TurnObject, NO_OVERRIDES};
use crate::{
    Device, DrawInput, Effect, Gpu, LoadError, Model, Run, RunState, Scene, Shaders, Target,
};

/// MMEffect `SasMmdPass`: the draw modes `plan::select` takes.
const PASS_OBJECT: i32 = 0;
const PASS_OBJECT_SS: i32 = 1;
const PASS_GROUND: i32 = 2;
const PASS_EDGE: i32 = 3;
const PASS_ZPLOT: i32 = 4;

/// The multisampling of the host's own draws: WebGPU guarantees 4 for their formats.
const STANDARD_SAMPLES: u32 = 4;

/// An object file as the host loads it.
pub enum Source<'a> {
    Pmx(&'a Pmx),
    Pmd(&'a Pmd),
    Accessory(Accessory),
    /// A file that did not load: the object is listed and draws nothing.
    Missing,
}

/// 主ウィンドウの投影は PMM の出力寸法に従う。VIEWPORTPIXELSIZE は
/// ウィンドウ内に収めた描画領域の寸法を使う。
#[derive(Clone, Copy)]
pub struct Viewport {
    pub resolution: (u32, u32),
    pub size: (u32, u32),
}

/// One frame: the document's scene at `frame`, from `camera`, at `size` pixels.
pub struct Frame<'a> {
    pub pmm: &'a Pmm,
    /// The posed models (`PhysicsScene::scene.models`), found by slot.
    pub poses: &'a [Posed],
    pub camera: &'a CameraFrame,
    pub view_offset: [f32; 2],
    pub shadow_map: mds_render::ShadowMapSize,
    pub shadow_map_display: bool,
    /// `[r, g, b, x, y, z]`: the light color and the direction it travels.
    pub light: [f32; 6],
    pub frame: u32,
    /// `ELAPSEDTIME`.
    pub elapsed: f32,
    pub size: (u32, u32),
    /// One per object, in the order of [`Host::add`]: the PMM models, then its accessories.
    pub assignments: &'a [Assignment],
    /// The mapping dialog's overrides of the offscreen targets.
    pub offscreen: &'a Offscreen,
    /// The file of an effect path as an assignment stores it.
    pub resolve: &'a dyn Fn(&str) -> PathBuf,
}

/// A loaded effect and the object (an index into the objects) it is assigned to.
pub struct Loaded {
    id: usize,
    binding: Binding,
    pub file: PathBuf,
    pub stamp: Option<SystemTime>,
    pub effect: Effect,
    active: bool,
    log_size: usize,
    pub owner: usize,
}

impl Loaded {
    fn update_controls(&mut self, controls: &Controls, offscreen_owner: Option<usize>) {
        crate::control::resolve(
            &self.effect.sas,
            &mut self.effect.values,
            controls,
            Some(self.owner),
            offscreen_owner,
        );
    }

    /// 割り当てに記載されたファイル名。オフスクリーンの効果には割り当て行がない。
    pub fn assignment_path<'a>(&self, assignments: &'a [Assignment]) -> Option<&'a str> {
        if self.binding.turn.is_some() {
            return None;
        }
        let assignment = assignments.get(self.owner)?;
        if self.binding.subset < 0 {
            Some(&assignment.effect)
        } else {
            assignment
                .subsets
                .get(&self.binding.subset)
                .map(String::as_str)
        }
    }
}

/// A material binding is scoped to the render turn, object, and material subset.
#[derive(Clone, PartialEq, Eq)]
struct Binding {
    turn: Option<(usize, usize)>, // the declaring effect's stable id and resource index
    subset: i32,
    /// What the effect may read. The effects of its `DefaultEffect` rows inherit it.
    access: Access,
}

/// 内容が不正な FX も、割り当ての解除か再読み込みまでは同じ警告を繰り返さない。
struct Rejected {
    file: PathBuf,
    stamp: Option<SystemTime>,
    owner: usize,
    binding: Binding,
    active: bool,
}

/// An `OFFSCREENRENDERTARGET` of a loaded effect: a tab of the mapping dialog
/// (`DlgCollectOffscreenTabs`, `mme_dlg.cpp:268`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffscreenTarget {
    /// The file of the effect that declares it, the key of [`Frame::offscreen`].
    pub file: PathBuf,
    pub name: String,
    /// Its `Description` annotation, the tab's caption (`DlgRefreshCaption`, `:423`).
    pub description: String,
    /// The object the effect is assigned to.
    pub owner: usize,
    /// Its `DefaultEffect` rows.
    pub rows: Vec<(String, String)>,
    /// What the declaring effect may read, and so the effects of its rows.
    pub access: Access,
    /// Per object, whether it carries a post effect (`renderClass` not 0), in the last frame.
    pub carriers: Vec<bool>,
}

/// A model's pose inputs and its standard-shading meshes.
struct Shape {
    skin: Skin,
    mesh: Mesh,
    edge_scale: f32,
    bones: Vec<String>,
    morphs: Vec<String>,
}

enum Kind {
    Model(Box<Shape>),
    Accessory(Box<AccessoryMesh>),
    Missing,
}

struct Item {
    /// The file name with its extension, which `CONTROLOBJECT` and the turn rows match.
    name: String,
    /// The geometry the effects draw.
    model: Option<Model>,
    kind: Kind,
    /// `model` holds this frame's pose.
    skinned: bool,
}

/// `mds-render` on the runtime's device, drawing into a scratch texture that [`Blit`] composites.
struct Standard {
    renderer: Renderer,
    scratch: Option<wgpu::Texture>,
    blend_samples: Option<Target>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StandardPass {
    Scene,
    Background,
    Foreground { offscreen: bool },
    Offscreen,
    ShadowMap,
    LateAccessories,
    SharedBackground,
    SharedBody,
    SharedEdge,
}

/// 読み込み時のダイアログと、描画を継続できる診断を区別する。
#[derive(Default)]
pub struct FrameReport {
    pub log: Vec<String>,
    /// 非対話コマンドを止める最初のダイアログ。
    pub dialog: Option<String>,
    /// このフレームで表示するシェーダー診断。ログには重複もすべて残す。
    pub warnings: Vec<String>,
    pub skipped: Vec<String>,
}

impl FrameReport {
    fn shader_warning(&mut self, file: &Path, line: String) {
        let message = format!("{}\n\n{line}", file.display());
        self.log.push(line);
        self.dialog.get_or_insert_with(|| message.clone());
        if !self.warnings.contains(&message) {
            self.warnings.push(message);
        }
    }

    fn load_failure(&mut self, file: &Path, reason: &str, optional: bool) {
        let message = format!("{}: {reason}", file.display());
        if !optional {
            self.dialog
                .get_or_insert_with(|| format!("Failed to load effect file: {message}"));
        }
        self.log.push(message);
    }
}

pub struct Host {
    /// The back buffer `ViewportRatio` targets are sized against.
    pub backbuffer: (u32, u32),
    objects: Vec<Item>,
    /// The assigned effects, then those the offscreen turns load.
    effects: Vec<Loaded>,
    rejected: Vec<Rejected>,
    next_effect: usize,
    standard: Option<Standard>,
    blit: Option<Blit>,
    depth: Option<Depth>,
    zplot: Option<Target>,
    snapshots: SnapshotCache,
    /// 再生中は直近のフレームで使わなかった退避先も残す。
    pub playing: bool,
    /// SAS の材質別手法選択専用。wgpu の検証には影響しない。
    pub skip_validation: bool,
    last_light_view_projection: Mat,
    target: Option<Target>,
    /// GUI の AA 設定。ダンプの標準描画は従来の 4 倍を保つ。
    pub window_samples: Option<u32>,
    /// What other hosts have compiled, and where this one leaves what it does.
    pub shaders: Option<Shaders>,
    /// Whether an animated texture holds its picture in the first frame, too. In the window it is
    /// empty until the end of that frame.
    pub animes_from_start: bool,
    resolved: Option<wgpu::Texture>,
    carriers: Vec<bool>,
}

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// The frame's camera, light, and clocks as MMEffect's `OnBeginScene` sees them: the device
/// world is the frame world of `SetupFrameWorldTransform` (the target to the origin, then yaw,
/// pitch, roll), the device view its fixed look along +z from the camera distance, and the
/// projection `RefreshMainWindowViewport`'s, or under the orthographic camera the matrix
/// `SetupFrameWorldTransform` writes (`debug_geometry.cpp:550-556`, the aspect of the render size,
/// `ui_viewport_refresh.cpp:129`). MME's `VIEW` is the world times the view, and an object's
/// `WORLD` its device world (its own world times the frame world) times the inverse of the frame
/// world. The light is a model's: its diffuse is 0, the color is the ambient and the specular
/// (`command_panel_toggles.cpp:414`, `material_bind.cpp:1906`). Also returns the frame world and
/// its inverse; `None` for a camera with no inverse.
pub fn scene(
    camera: &CameraFrame,
    view_offset: [f32; 2],
    light: [f32; 6],
    frame: u32,
    elapsed: f32,
    (w, h): (u32, u32),
) -> Option<(Scene, Mat, Mat)> {
    let c = camera;
    let frame_world = Mat4(camera.world().concat().try_into().unwrap());
    let inverse = frame_world.inverse()?.0 .0;
    let [ox, oy] = view_offset;
    let eye = [ox, oy, c.distance];
    let look = look_at_lh(eye, [ox, oy, c.distance + 80.0], [0.0, 1.0, 0.0]);
    let aspect = w as f32 / h as f32;
    let [r, g, b, x, y, z] = light;
    let mut s = Scene::default_view(w, h);
    s.world = mul(&frame_world.0, &inverse);
    s.view = mul(&frame_world.0, &look);
    s.projection = if c.orthographic {
        let x = -2.0 / c.distance;
        let mut p = [0.0; 16];
        p[0] = x;
        p[5] = aspect * x;
        p[10] = 0.0013;
        p[15] = 1.0;
        p
    } else {
        let fov = (f64::from(c.fov_deg) * std::f64::consts::PI / 180.0) as f32;
        perspective_lh(fov, aspect, 1.0, 100000.0)
    };
    s.light_direction = [x, y, z];
    s.light_ambient = [r, g, b];
    s.light_diffuse = [0.0; 3];
    s.light_specular = [r, g, b];
    s.time = frame as f32 / 30.0;
    s.elapsed = elapsed;
    Some((s, frame_world.0, inverse))
}

/// The scene of an accessory: its own world in the frame world, and the light of the accessory
/// pass, diffuse 1 and the ambient 0.3 darker (`SetAccessoryLight`, `accessory.cpp:210`, as
/// `material_bind.cpp:1919-1940` reads it back).
fn accessory_scene(scene: &Scene, world: &Mat, frame_world: &Mat, inverse: &Mat) -> Scene {
    Scene {
        world: mul(&mul(world, frame_world), inverse),
        light_diffuse: [1.0; 3],
        light_ambient: scene.light_ambient.map(|c| c - 0.3),
        ..scene.clone()
    }
}

/// `ExpGetPmdBoneWorldMat`: the bone's position moved by its world matrix.
fn bone_world(b: &mds_pose::model::Bone) -> Mat {
    let [x, y, z] = b.position;
    Mat4::multiply(&Mat4::translation(x, y, z), &b.mat_init).0
}

/// What one frame of [`Host::render`] works from besides the frame itself.
struct Drawn<'a> {
    order: Vec<DrawOrder>,
    scenes: Vec<Scene>,
    poses: Vec<Option<Pose>>,
    accessories: Vec<Option<(AccessoryState, Mat)>>,
    frame_world: Mat,
    resolution: (u32, u32),
    stage: Stage<'a>,
    f: &'a Frame<'a>,
}

impl Drawn<'_> {
    fn foreground(&self, plans: &mut Vec<Plan>) {
        plans.retain(|p| p.o >= self.f.pmm.models.len() || self.order[p.o].foreground);
        plans.sort_by_key(|p| {
            self.f
                .pmm
                .models
                .get(p.o)
                .map_or(u8::MAX, |m| m.selection.combo_index)
        });
    }

    // RenderModelsEffect と RenderAccessoriesEffectRange は対象ごとに固定描画へ戻る。
    // 距離は影の範囲を変えるが、MME の手法を選ぶ条件には入らない。
    fn shadow_enabled(&self, o: usize) -> bool {
        let models = &self.f.pmm.models;
        if let Some(model) = models.get(o) {
            model.toon == 1
        } else {
            let index = o - models.len();
            // ArmFrameStep はモデルだけを送り、アクセサリーは最初の再生ステップからキーを使う。
            if self.f.frame == 0 {
                self.f
                    .pmm
                    .accessories
                    .get(index)
                    .is_some_and(|a| a.state.shadow == 1)
            } else {
                self.accessories
                    .get(index)
                    .and_then(Option::as_ref)
                    .is_some_and(|(state, _)| state.shadow_enabled)
            }
        }
    }

    fn object_pass(&self, o: usize) -> i32 {
        if self.stage.self_shadow.is_some_and(|s| s.mode != 0) && self.shadow_enabled(o) {
            PASS_OBJECT_SS
        } else {
            PASS_OBJECT
        }
    }

    // 固定描画に切り替えても GetLightViewProjMatrix は最後に設定した行列を読む。
    // RenderModelsEffect はモデルの後に描いたアクセサリーで matLightViewProj を上書きする。
    fn final_light_matrix(&self, lvp: Mat) -> Mat {
        let pmm = self.f.pmm;
        let split = pmm.physics.accessory_render_order.clamp(0, 255) as u8;
        pmm.accessories
            .iter()
            .zip(&self.accessories)
            .enumerate()
            .rev()
            .filter_map(|(i, (a, state))| {
                let (state, world) = state.as_ref()?;
                ((split..255).contains(&a.order)
                    && state.visible
                    && self.order[pmm.models.len() + i].foreground
                    && self.shadow_enabled(pmm.models.len() + i))
                .then_some((a.order, world))
            })
            .max_by_key(|&(order, _)| order)
            .map_or(lvp, |(_, world)| mul(world, &lvp))
    }

    fn outlines(&self, o: usize) -> bool {
        !self.stage.suppress_outlines
            && !self.stage.hide_models
            && !self.stage.transparent_models
            && self
                .f
                .pmm
                .models
                .get(o)
                .is_some_and(|m| m.edge_scale > 0.0 && m.post_load != 1)
    }

    fn projected(&self) -> bool {
        self.stage.ground_shadow.is_some() && self.f.light[4] < 0.0
    }

    fn posts(&self, carriers: &[Option<usize>], controls: &Controls) -> Vec<(usize, usize)> {
        if carriers.iter().all(Option::is_none) {
            return Vec::new();
        }
        let pmm = self.f.pmm;
        let split = pmm.physics.accessory_render_order;
        let mut ordered = BTreeMap::new();
        // MmeRebuildRenderPassPlan は通常のモデルも含め、同順位を後の物体で上書きする。
        for (o, &effect) in carriers.iter().enumerate() {
            let order = if let Some(m) = pmm.models.get(o) {
                if !controls.objects[o].shown {
                    continue;
                }
                i32::from(m.selection.combo_index) + split.min(self.accessories.len() as i32)
            } else {
                if !self.visible(o) {
                    continue;
                }
                let index = i32::from(pmm.accessories[o - pmm.models.len()].order);
                index
                    + 1
                    + if index < split {
                        0
                    } else {
                        pmm.models.len() as i32
                    }
            };
            let shown = self.f.assignments.get(o).is_none_or(|a| a.shown);
            ordered.insert(
                order.unsigned_abs(),
                effect.filter(|_| shown).map(|e| (o, e)),
            );
        }
        ordered.into_values().flatten().collect()
    }

    fn post_input<'a>(
        &'a self,
        owner: usize,
        objects: &'a [Item],
        base: &DrawInput<'a>,
    ) -> DrawInput<'a> {
        DrawInput {
            scene: &self.scenes[owner],
            geometry: objects[owner].model.as_ref().map(|m| (m, 0)),
            owner: Some(owner),
            ..*base
        }
    }

    fn visible(&self, o: usize) -> bool {
        o.checked_sub(self.f.pmm.models.len()).is_none_or(|i| {
            self.accessories
                .get(i)
                .and_then(Option::as_ref)
                .is_some_and(|(s, _)| s.visible)
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Subset {
    Hide,
    Host,
    Effect(usize),
}

struct Plan {
    o: usize,
    object_pass: i32,
    subsets: Vec<Subset>,
    host: Vec<MaterialPasses>,
}

impl Plan {
    fn has_effect(&self) -> bool {
        self.subsets.iter().any(|s| matches!(s, Subset::Effect(_)))
    }

    fn has_standard(&self) -> bool {
        self.host.iter().any(|p| p.body || p.edge)
    }
}

impl Host {
    pub fn new(backbuffer: (u32, u32)) -> Host {
        Host {
            backbuffer,
            objects: Vec::new(),
            effects: Vec::new(),
            rejected: Vec::new(),
            next_effect: 0,
            standard: None,
            blit: None,
            depth: None,
            zplot: None,
            snapshots: Default::default(),
            playing: false,
            skip_validation: false,
            last_light_view_projection: [0.0; 16],
            target: None,
            window_samples: None,
            shaders: None,
            animes_from_start: false,
            resolved: None,
            carriers: Vec::new(),
        }
    }

    /// Adds the next object (the PMM models in order, then the accessories) named `name` (its
    /// stored path). `read` returns the bytes of a texture by the name the file stores, relative
    /// to the file's folder. An object that does not load is still added, and draws nothing.
    pub fn add(
        &mut self,
        gpu: &Gpu,
        name: &str,
        source: Source,
        edge_scale: f32,
        read: impl FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(), String> {
        self.add_with_shared(gpu, name, source, edge_scale, read, |_| None)
    }

    /// Adds an object with a separate reader for application shared toon names.
    pub fn add_with_shared(
        &mut self,
        gpu: &Gpu,
        name: &str,
        source: Source,
        edge_scale: f32,
        read: impl FnMut(&str) -> Option<Vec<u8>>,
        shared: impl FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(), String> {
        let (r, model, kind) = match load(gpu, source, edge_scale, read, shared) {
            Ok((model, kind)) => (Ok(()), model, kind),
            Err(e) => (Err(format!("{name}: {e}")), None, Kind::Missing),
        };
        self.objects.push(Item {
            name: file_name(name).to_string(),
            model,
            kind,
            skinned: false,
        });
        r
    }

    /// The loaded effects.
    pub fn effects(&self) -> &[Loaded] {
        &self.effects
    }

    /// The offscreen targets of the loaded effects, in the order their turns run.
    pub fn offscreen_targets(&self) -> Vec<OffscreenTarget> {
        let effects = self.effects.iter();
        let targets = effects.flat_map(|l| {
            let sas = &l.effect.sas;
            targets_of(sas, &l.file, l.owner, &l.binding.access, &self.carriers)
        });
        targets.collect()
    }

    /// The back buffer of the last frame.
    pub fn target(&self) -> Option<&Target> {
        self.target.as_ref()
    }

    /// Drops the effects whose file changed on disk since they loaded: those load again at the
    /// next frame. Returns how many.
    pub fn reload_changed(&mut self) -> usize {
        let before = self.effects.len() + self.rejected.len();
        let mut removed = std::collections::HashSet::new();
        self.effects.retain(|l| {
            let changed = l.binding.access.enter(|| modified(&l.file)) != l.stamp
                || l.binding
                    .turn
                    .is_some_and(|(owner, _)| removed.contains(&owner));
            if changed {
                removed.insert(l.id);
            }
            !changed
        });
        self.rejected.retain(|l| {
            l.binding.access.enter(|| modified(&l.file)) == l.stamp
                && !l
                    .binding
                    .turn
                    .is_some_and(|(owner, _)| removed.contains(&owner))
        });
        before - self.effects.len() - self.rejected.len()
    }

    /// The last frame into `dst`, a texture of the target's size with `RENDER_ATTACHMENT` usage
    /// on the runtime's device, opaque.
    pub fn output_into(&mut self, gpu: &Gpu, dst: &wgpu::Texture) -> Result<(), String> {
        let target = self.target.as_ref().ok_or("no frame drawn")?;
        let color = &target.color;
        let src = if color.sample_count() > 1 {
            let resolved = self.resolved.get_or_insert_with(|| {
                gpu.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("window resolve"),
                    size: color.size(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: color.format(),
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
            });
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            crate::resource::resolve(&mut enc, color, resolved);
            gpu.queue.submit([enc.finish()]);
            resolved.create_view(&Default::default())
        } else {
            color.create_view(&Default::default())
        };
        let blit = self.blit.get_or_insert_with(|| Blit::new(&gpu.device));
        blit.run(gpu, &src, dst, BlitMode::Opaque, None);
        Ok(())
    }

    /// Index of the loaded effect `file`, loading it for `owner`; `None` when it does not load
    /// (logged).
    fn effect_for(
        &mut self,
        gpu: &Gpu,
        vk: Option<&Vkd3d>,
        file: &Path,
        owner: usize,
        binding: Binding,
        report: &mut FrameReport,
    ) -> Option<usize> {
        if let Some(i) = self
            .effects
            .iter()
            .position(|l| l.file == file && l.owner == owner && l.binding == binding)
        {
            self.effects[i].active = true;
            return Some(i);
        }
        if let Some(previous) = self
            .rejected
            .iter_mut()
            .find(|l| l.file == file && l.owner == owner && l.binding == binding)
        {
            previous.active = true;
            return None;
        }
        // 自分へ戻る DefaultEffect は無限に別インスタンスを作らず、通常描画に戻す。
        let mut ancestor = binding.turn;
        while let Some((id, _)) = ancestor {
            let parent = self.effects.iter().find(|p| p.id == id)?;
            if parent.file == file
                && parent.owner == owner
                && parent.binding.subset == binding.subset
            {
                return None;
            }
            ancestor = parent.binding.turn;
        }
        let Some(vk) = vk else {
            let optional = binding.turn.is_none() && binding.subset >= 0;
            report.load_failure(file, "vkd3d-shader is not loaded", optional);
            return None;
        };
        // The effect's includes and textures may sit anywhere above it (`..\ray.conf`), so the
        // root it resolves below is the file system's.
        let root = file.ancestors().last().unwrap_or(Path::new("/"));
        let first = !self.effects.iter().any(|l| l.file == file);
        if first {
            report
                .log
                .push(format!("Loading effect file: {}", file.display()));
        }
        // ApplySubsetEffectToModel は読込失敗時にダイアログを出さず、
        // その材質をモデル全体の割り当てで描く。欠損ファイルは EMM 読込時に検出する。
        let optional = binding.turn.is_none() && binding.subset >= 0;
        let rejected = || Rejected {
            file: file.to_owned(),
            stamp: binding.access.enter(|| modified(file)),
            owner,
            binding: binding.clone(),
            active: true,
        };
        let known = self.shaders.as_ref();
        let loaded = binding.access.enter(|| {
            Effect::load_reporting(gpu, vk, file, root, self.backbuffer, known, &mut |line| {
                report.shader_warning(file, line);
            })
        });
        match loaded {
            Ok(mut effect) => {
                effect.animes_from_start = self.animes_from_start;
                if effect.sas.has_errors {
                    report.load_failure(file, &effect.sas.log, optional);
                } else if first && !effect.sas.log.is_empty() {
                    report.log.push(
                        effect
                            .sas
                            .log
                            .replace(&effect.sas.path, &file.to_string_lossy()),
                    );
                }
                if let Some(e) = &effect.hlsl_error {
                    report.load_failure(file, e, optional);
                }
                // The window only logs the draws that a pass without a program leaves out.
                let mut programs = effect.programs.iter().flatten();
                let refused = programs.find_map(|program| program.as_ref().err());
                if let (Some(_), Some(e), None) = (known, refused, &effect.hlsl_error) {
                    report.warnings.push(format!("{}\n\n{e}", file.display()));
                }
                if optional && (effect.sas.has_errors || effect.hlsl_error.is_some()) {
                    self.rejected.push(rejected());
                    return None;
                }
                if first {
                    report.log.push("done.\n\n".to_owned());
                }
                self.next_effect += 1;
                self.effects.push(Loaded {
                    id: self.next_effect,
                    stamp: binding.access.enter(|| modified(file)),
                    binding,
                    file: file.to_path_buf(),
                    active: true,
                    log_size: effect.sas.log.len(),
                    effect,
                    owner,
                });
                Some(self.effects.len() - 1)
            }
            Err(e) => {
                report.load_failure(file, &e.to_string(), optional);
                // 読めないファイルや一時的なリソース不足は次のフレームで再試行する。
                if matches!(e, LoadError::Rejected(_)) {
                    self.rejected.push(rejected());
                }
                None
            }
        }
    }

    /// The poses of the frame, one per object, for the host's draws; the effects' buffers take
    /// them on demand ([`Host::skin`]).
    fn poses(&mut self, f: &Frame) -> Vec<Option<Pose>> {
        let mut poses = Vec::with_capacity(self.objects.len());
        for (o, item) in self.objects.iter_mut().enumerate() {
            item.skinned = false;
            let posed = f
                .pmm
                .models
                .get(o)
                .and_then(|m| f.poses.iter().find(|p| p.slot == m.slot));
            let model = matches!(item.kind, Kind::Model(_)) && item.model.is_some();
            poses.push(
                posed
                    .filter(|p| model && p.visible != 0)
                    .map(mds_render::scene::pose_of),
            );
        }
        poses
    }

    /// The pose of object `o` in its buffers, the vertex and material values of `mds-skin`, once
    /// a frame and only for the draws that read them.
    fn skin(&mut self, gpu: &Gpu, o: usize, drawn: &Drawn) {
        let item = &mut self.objects[o];
        if std::mem::replace(&mut item.skinned, true) {
            return;
        }
        let (Kind::Model(shape), Some(model)) = (&mut item.kind, &mut item.model) else {
            return;
        };
        let bind_pose = Pose::default();
        let pose = drawn.poses[o].as_ref().unwrap_or(&bind_pose);
        // A pose shorter or longer than the model's tables is padded or cut, as `mds-render`
        // pads it.
        let skin = &mut shape.skin;
        let mut weights = vec![0.0; skin.morph_count()];
        let mut bones = vec![Mat4::IDENTITY; skin.bone_count()];
        for (w, &v) in weights.iter_mut().zip(&pose.morphs) {
            *w = v;
        }
        for (b, &m) in bones.iter_mut().zip(&pose.skin) {
            *b = Mat4(m);
        }
        skin.apply_morphs(&weights);
        skin.update(
            &weights,
            &bones,
            &mds_skin::View {
                world: Mat4(drawn.frame_world),
                camera_position: drawn.f.camera.target,
                camera_fov: drawn.f.camera.fov_deg,
                edge_scale: shape.edge_scale,
                self_shadow: drawn.f.pmm.self_shadow_mode != 0,
            },
        );
        model.update(&gpu.queue, skin);
    }

    /// 骨・モーフ・表示の参照元は PMM のスロット、同名の参照先は描画番号で決まる。
    fn controls(
        &self,
        f: &Frame,
        accessories: &[Option<(AccessoryState, Mat)>],
        order: &[DrawOrder],
    ) -> Controls {
        let mut objects = Vec::new();
        for (i, (m, item)) in f.pmm.models.iter().zip(&self.objects).enumerate() {
            let mut o = Object::model(&item.name, order[i].number);
            let posed = f.poses.iter().find(|p| p.slot == m.slot);
            if let (Kind::Model(shape), Some(posed)) = (&item.kind, posed) {
                o.shown = posed.visible != 0;
                o.bones = shape
                    .bones
                    .iter()
                    .zip(&posed.bones)
                    .map(|(n, p)| (n.clone(), bone_world(p)))
                    .collect();
                o.morphs = shape
                    .morphs
                    .iter()
                    .zip(&posed.morphs)
                    .map(|(n, p)| (n.clone(), p.value))
                    .collect();
            }
            objects.push(o);
        }
        let items = self.objects.iter().skip(f.pmm.models.len());
        for (item, state) in items.zip(accessories) {
            let mut o = Object::model(&item.name, order[objects.len()].number);
            o.model = false;
            match state {
                Some((state, world)) => {
                    o.shown = state.visible;
                    o.world = *world;
                    let [x, y, z] = state.position;
                    let [rx, ry, rz] = state.rotation;
                    o.accessory = [x, y, z, rx, ry, rz, state.scale, state.opacity];
                }
                None => o.shown = false,
            }
            objects.push(o);
        }
        Controls { objects }
    }

    /// Renders `f` into the back buffer ([`Host::target`]) and returns why draws were skipped.
    /// Effects that load are logged into `log`.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        vk: &Vkd3d,
        f: &Frame,
        log: &mut Vec<String>,
    ) -> Vec<String> {
        let report =
            self.render_with_stage(gpu, vk, f, mds_render::scene::stage_at(f.pmm, f.frame));
        log.extend(report.log);
        report.skipped
    }

    /// 再生開始時やカメラ追従を切ったモデル操作時は保存位置の影設定で描画する。
    pub fn render_with_stage(
        &mut self,
        gpu: &Gpu,
        vk: &Vkd3d,
        f: &Frame,
        stage: Stage<'_>,
    ) -> FrameReport {
        self.render_in_viewport(gpu, Some(vk), f, stage, None)
    }

    /// 読み込み時に録画ウィンドウと異なる投影と描画領域を使う。`vk` は効果の読込みにだけ使う。
    pub fn render_in_viewport(
        &mut self,
        gpu: &Gpu,
        vk: Option<&Vkd3d>,
        f: &Frame,
        stage: Stage<'_>,
        viewport: Option<Viewport>,
    ) -> FrameReport {
        let mut report = FrameReport::default();
        let Viewport { resolution, size } = viewport.unwrap_or(Viewport {
            resolution: f.size,
            size: f.size,
        });
        let Some((mut scene, frame_world, inverse)) = scene(
            f.camera,
            f.view_offset,
            f.light,
            f.frame,
            f.elapsed,
            resolution,
        ) else {
            report.skipped.push("camera matrix".into());
            return report;
        };
        let [r, g, b, a] = mds_render::scene::clear_color(f.pmm);
        scene.background = u32::from_be_bytes([a, r, g, b]);
        scene.ground_shadow = stage.ground_shadow;
        scene.viewport = size;
        let view = f
            .camera
            .view_with_offset(f.view_offset, resolution.0, resolution.1);
        let [r, g, b, x, y, z] = f.light;
        let light = Light {
            color: [r, g, b],
            direction: [x, y, z],
        };
        // MmhComputeLightViewProjMatrix は影の描画と同じ行列を分解して VIEW と PROJECTION に渡す。
        let probe = view.mme_shadow_probe(
            &light,
            stage.self_shadow.unwrap_or(mds_render::SelfShadow {
                mode: 0,
                distance: 0.0,
            }),
        );
        scene.effect_shading = stage.self_shadow.is_some_and(|s| s.mode != 0);
        scene.mipmap = !stage.disable_mipmaps;
        let lvp = if scene.effect_shading {
            probe.projection.as_flattened().try_into().unwrap()
        } else {
            self.last_light_view_projection
        };
        scene.light_view = d3dx9::multiply(
            &Mat4(frame_world),
            &Mat4(*probe.light_view.as_flattened().first_chunk().unwrap()),
        )
        .0;
        scene.light_projection = d3dx9::inverse(&Mat4(scene.light_view))
            .map_or([0.0; 16], |inverse| d3dx9::multiply(&inverse, &Mat4(lvp)).0);
        scene.light_view_projection = Some(lvp);
        let samples = self.window_samples.unwrap_or(1);
        if self.target.as_ref().is_none_or(|t| {
            (t.color.width(), t.color.height()) != f.size || t.color.sample_count() != samples
        }) {
            self.resolved = None;
            self.target = Some(Target::with_formats(
                gpu,
                f.size,
                crate::exec::MAIN_COLOR,
                crate::exec::MAIN_DEPTH,
                samples,
            ));
        }
        let n_models = f.pmm.models.len();
        let poses = self.poses(f);
        let accessories: Vec<_> = f
            .pmm
            .accessories
            .iter()
            .map(|a| mds_render::scene::accessory_at(a, f.frame, f.poses))
            .collect();
        let order = draw_order(f.pmm);
        let controls = self.controls(f, &accessories, &order);
        let model_visible = |o: usize| o >= n_models || controls.objects[o].shown;
        let default = Assignment::default();
        let assignment = |o: usize| f.assignments.get(o).unwrap_or(&default);

        // The assigned effects, loaded: (object, effect) per distinct file of each object.
        for l in &mut self.effects {
            l.active = false;
        }
        for l in &mut self.rejected {
            l.active = false;
        }
        let mut assigned: Vec<(usize, usize)> = Vec::new();
        let mut failed_subsets = HashSet::new();
        for o in 0..self.objects.len() {
            let a = assignment(o);
            let files =
                std::iter::once((-1, &a.effect)).chain(a.subsets.iter().map(|(&s, p)| (s, p)));
            for (subset, p) in files.filter(|(_, p)| !p.is_empty()) {
                let access = a.access.get(subset);
                let file = access.enter(|| (f.resolve)(p));
                if let Some(e) = self.effect_for(
                    gpu,
                    vk,
                    &file,
                    o,
                    Binding {
                        turn: None,
                        subset,
                        access,
                    },
                    &mut report,
                ) {
                    if !assigned.contains(&(o, e)) {
                        assigned.push((o, e));
                    }
                } else if subset >= 0 {
                    failed_subsets.insert((o, subset));
                }
            }
        }
        let mut carriers = vec![None; self.objects.len()];
        // MmeUpdateControlObjects は非表示の割り当てや、サブセットで隠れた
        // 効果も更新する。描画時の行列と材質は実際に描いた場合だけ設定する。
        for &(owner, index) in &assigned {
            let subset = self.effects[index].binding.subset;
            if subset >= 0
                && self.objects[owner]
                    .model
                    .as_ref()
                    .is_none_or(|m| (subset as usize) >= m.materials.len())
            {
                continue;
            }
            self.effects[index].update_controls(&controls, None);
            if subset == -1 && self.effects[index].effect.sas.post_effect {
                carriers[owner] = Some(index);
            }
        }
        let scenes: Vec<Scene> = (0..self.objects.len())
            .map(
                |o| match o.checked_sub(n_models).and_then(|i| accessories.get(i)) {
                    Some(Some((_, w))) => accessory_scene(&scene, w, &frame_world, &inverse),
                    _ => scene.clone(),
                },
            )
            .collect();
        let drawn = Drawn {
            order,
            scenes,
            poses,
            accessories,
            frame_world,
            resolution,
            stage,
            f,
        };
        let posts = drawn.posts(&carriers, &controls);
        let base = DrawInput {
            scene: &scene,
            geometry: None,
            draw_type: DRAW_OBJECT,
            controls: Some(&controls),
            owner: None,
            offscreen_owner: None,
        };
        let mut skipped = Vec::new();

        let mut plans = Vec::new();
        for o in (0..self.objects.len()).filter(|&o| carriers[o].is_none()) {
            let Some(model) = &self.objects[o].model else {
                continue;
            };
            let a = assignment(o);
            let draws = (0..model.materials.len() as i32)
                .map(|s| {
                    if !a.subset_shown(s) {
                        return (TurnDraw::Hide, -1, Access::default());
                    }
                    let p = a
                        .subsets
                        .get(&s)
                        .filter(|p| !p.is_empty() && !failed_subsets.contains(&(o, s)));
                    let subset = if p.is_some() { s } else { -1 };
                    let file = p.unwrap_or(&a.effect);
                    let access = a.access.get(subset);
                    let draw = if file.is_empty() {
                        TurnDraw::Host
                    } else {
                        TurnDraw::Effect(access.enter(|| (f.resolve)(file)))
                    };
                    (draw, subset, access)
                })
                .collect();
            plans.push(self.plan((gpu, vk), &drawn, o, None, draws, &mut report));
        }
        self.bind_plans(&mut plans, &drawn);
        plans.retain(|p| model_visible(p.o));
        if scene.effect_shading {
            self.last_light_view_projection = drawn.final_light_matrix(lvp);
            let size = f.shadow_map.texels();
            let map = self
                .zplot
                .take()
                .filter(|m| m.color.width() == size)
                .unwrap_or_else(|| Target::zplot(gpu, size));
            map.clear_turn(gpu, Some(u32::MAX), 1.0, false);
            for p in &plans {
                if p.o < n_models && p.object_pass == PASS_OBJECT_SS {
                    skipped.extend(self.draw_pass(
                        gpu,
                        (&map).into(),
                        p,
                        &drawn,
                        &base,
                        PASS_ZPLOT,
                    ));
                }
            }
            let blit = self.blit.get_or_insert_with(|| Blit::new(&gpu.device));
            // D3D9 の R32F には PS の出力が入る。深度テストの値とは別物。
            blit.run(
                gpu,
                &map.color.create_view(&Default::default()),
                &map.depth,
                BlitMode::Depth,
                None,
            );
            self.zplot = Some(map);
        } else {
            self.zplot = None;
        }

        drawn.foreground(&mut plans);

        // The offscreen turns: each target of each loaded effect, every object drawn as its rows
        // and the dialog's overrides say.
        // MmeSortPlanObjects は非表示の親子もたどって制御値を更新する。
        // 親が描画されないときは、子の描画先もクリアしない。
        let mut owners = HashMap::<usize, (usize, bool)>::new();
        let mut cursor = 0;
        while cursor < self.effects.len() {
            let c = cursor;
            cursor += 1;
            if !self.effects[c].active {
                continue;
            }
            let owner = self.effects[c].owner;
            let parent = self.effects[c].binding.turn.map(|(id, _)| owners[&id]);
            let visible = model_visible(owner) && parent.is_none_or(|(_, shown)| shown);
            if let Some((o, _)) = parent {
                self.effects[c].update_controls(&controls, Some(o));
            }
            let targets: Vec<usize> = (0..self.effects[c].effect.sas.resources.len())
                .filter(|&r| self.effects[c].effect.sas.resources[r].semantic == SEM_OFFSCREEN)
                .collect();
            if !targets.is_empty() {
                owners.insert(self.effects[c].id, (owner, visible));
            }
            for r in targets {
                let target = if visible {
                    let Some(t) = self.effects[c].effect.begin_offscreen(gpu, r) else {
                        continue;
                    };
                    Some(t)
                } else {
                    None
                };
                let key = (
                    self.effects[c].file.clone(),
                    self.effects[c].effect.sas.resources[r].name.clone(),
                );
                let overrides = f.offscreen.get(&key);
                let mut plans = Vec::new();
                for (o, &carrier) in carriers.iter().enumerate() {
                    let Some(model) = &self.objects[o].model else {
                        continue;
                    };
                    let obj = TurnObject {
                        name: &self.objects[o].name,
                        owner: owner == o,
                        render_class: i32::from(carrier.is_some()),
                        main: assignment(o),
                        overrides: overrides.and_then(|m| m.get(&o)).unwrap_or(&NO_OVERRIDES),
                        resolve: f.resolve,
                    };
                    let res = &self.effects[c].effect.sas.resources[r];
                    let turn = Some((self.effects[c].id, r));
                    let draws = (0..model.materials.len())
                        .map(|s| {
                            let (draw, subset, access) = turn_binding(res, &obj, Some(s as i32));
                            let access =
                                access.unwrap_or_else(|| self.effects[c].binding.access.clone());
                            (draw, subset, access)
                        })
                        .collect();
                    let plan = self.plan((gpu, vk), &drawn, o, turn, draws, &mut report);
                    plans.push(plan);
                }
                if let Some(target) = target {
                    self.bind_plans(&mut plans, &drawn);
                    plans.retain(|p| visible && model_visible(p.o));
                    drawn.foreground(&mut plans);
                    skipped.extend(self.draw_plans(
                        gpu,
                        (&target).into(),
                        &plans,
                        &drawn,
                        &base,
                        Some(owner),
                    ));
                    if let Some(created) = &self.effects[c].effect.created[r] {
                        created.resolve_turn(gpu);
                    }
                }
            }
        }

        let target = self.target.take().expect("target created above");
        if posts.is_empty() {
            target.clear_turn(gpu, Some(scene.background), 1.0, true);
            skipped.extend(self.draw_plans(gpu, (&target).into(), &plans, &drawn, &base, None));
        } else {
            skipped.extend(self.draw_posts(gpu, &target, &posts, &plans, &drawn, &base));
        }
        if f.shadow_map_display
            && drawn
                .stage
                .self_shadow
                .is_some_and(|shadow| shadow.draws_map())
        {
            if let Err(e) =
                self.draw_standard(gpu, (&target).into(), &[], &drawn, StandardPass::ShadowMap)
            {
                skipped.push(e);
            }
        }
        self.snapshots.end_frame(!self.playing);
        self.effects.retain(|l| l.active);
        self.rejected.retain(|l| l.active);
        for l in &mut self.effects {
            l.effect.tick_animes(gpu, scene.time);
            // MmeFlushSasLogDelta。実行エラーはログにだけ追加し、出力は続ける。
            let sas = &l.effect.sas;
            if sas.log.len() > l.log_size {
                report
                    .log
                    .push(sas.log[l.log_size..].replace(&sas.path, &l.file.to_string_lossy()));
                l.log_size = sas.log.len();
            }
        }
        self.target = Some(target);
        self.carriers = carriers.iter().map(Option::is_some).collect();
        report.skipped = skipped;
        report
    }

    fn draw_posts(
        &mut self,
        gpu: &Gpu,
        target: &Target,
        posts: &[(usize, usize)],
        plans: &[Plan],
        drawn: &Drawn,
        base: &DrawInput,
    ) -> Vec<String> {
        let mut skipped = Vec::new();
        let mut dev = Device::main(gpu, target);
        dev.clear_main(base.scene.background);
        let mut steps = Vec::new();
        let mut mask = 0;
        // MmeReportDrawError は最後の効果から中断し、内側の出力先を外側へつなぐ。
        for &(owner, e) in posts.iter().rev() {
            self.skin(gpu, owner, drawn);
            let input = drawn.post_input(owner, &self.objects, base);
            let effect = &mut self.effects[e].effect;
            let Some(tech) = effect
                .sas
                .techniques
                .iter()
                .position(|t| !t.empty && t.hardware_ok)
            else {
                continue;
            };
            effect.bind(&input);
            effect.start_animes(gpu, input.scene.time);
            if effect.sas.run_failed {
                continue;
            }
            dev.resources = dev.register(effect);
            let mut state = RunState::new(&dev, base.scene.background);
            let mut run = Run::new(gpu, effect, &mut dev, &input, tech);
            run.walk(&mut state, true);
            skipped.extend(run.skipped);
            mask |= state.mask;
            steps.push((owner, e, tech, state, std::mem::take(&mut dev.resources)));
        }
        let special = posts.iter().all(|&(_, e)| {
            let sas = &self.effects[e].effect.sas;
            sas.script_class == 1 || !sas.draws_geometry
        });
        let mut snapshots = std::mem::take(&mut self.snapshots);
        if let Err(e) = dev.draw_scene(
            gpu,
            &mut snapshots,
            mask,
            special,
            base.scene.background,
            |t| skipped.extend(self.draw_plans(gpu, t, plans, drawn, base, None)),
        ) {
            skipped.push(e);
        }
        self.snapshots = snapshots;
        for (owner, e, tech, mut state, resources) in steps.into_iter().rev() {
            let effect = &mut self.effects[e].effect;
            if effect.sas.run_failed {
                continue;
            }
            dev.resources = resources;
            let input = drawn.post_input(owner, &self.objects, base);
            let mut run = Run::new(gpu, effect, &mut dev, &input, tech);
            run.walk(&mut state, false);
            skipped.extend(run.skipped);
        }
        gpu.queue.submit([dev.encoder.finish()]);
        skipped
    }

    /// The plan of object `o` from what each of its subsets draws: a subset whose effect does
    /// not load, or has no object technique for it, is the host's (the raw draw the C++ forwards
    /// for a null binding or technique, `callbacks.cpp:236-281`).
    fn plan(
        &mut self,
        (gpu, vk): (&Gpu, Option<&Vkd3d>),
        drawn: &Drawn,
        o: usize,
        turn: Option<(usize, usize)>,
        draws: Vec<(TurnDraw, i32, Access)>,
        report: &mut FrameReport,
    ) -> Plan {
        let object_pass = drawn.object_pass(o);
        let mut subsets = Vec::with_capacity(draws.len());
        for (d, subset, access) in draws {
            let binding = match d {
                TurnDraw::Hide => Subset::Hide,
                TurnDraw::Host => Subset::Host,
                TurnDraw::Effect(file) => self
                    .effect_for(
                        gpu,
                        vk,
                        &file,
                        o,
                        Binding {
                            turn,
                            subset,
                            access,
                        },
                        report,
                    )
                    .filter(|&e| !self.effects[e].effect.sas.run_failed)
                    .map_or(Subset::Host, Subset::Effect),
            };
            subsets.push(binding);
        }
        Plan {
            o,
            object_pass,
            host: Vec::with_capacity(subsets.len()),
            subsets,
        }
    }

    fn bind_plans(&self, plans: &mut [Plan], drawn: &Drawn) {
        // 子の描画先や割り当ては物体ごとに作る。描画命令の時点で、同番号の
        // 別の物体が登録されていればその物体の割り当てを使う。
        for i in 0..plans.len() {
            let owner = drawn.order[plans[i].o].owner;
            if owner == Some(plans[i].o) {
                continue;
            }
            let Some(owner) = owner else {
                plans[i].subsets.fill(Subset::Host);
                continue;
            };
            let Some(source) = plans.iter().position(|p| p.o == owner) else {
                plans[i].subsets.fill(Subset::Hide);
                continue;
            };
            for s in 0..plans[i].subsets.len() {
                plans[i].subsets[s] = plans[source]
                    .subsets
                    .get(s)
                    .copied()
                    .unwrap_or(Subset::Host);
            }
        }
        for plan in plans {
            let model = self.objects[plan.o].model.as_ref().unwrap();
            for (s, (&binding, m)) in plan.subsets.iter().zip(&model.materials).enumerate() {
                let standard = |mode| match binding {
                    Subset::Hide => false,
                    Subset::Host => true,
                    Subset::Effect(e) => {
                        select_technique(&self.effects[e].effect, mode, s, m, self.skip_validation)
                            .is_none()
                    }
                };
                plan.host.push(MaterialPasses {
                    body: (plan.o >= drawn.f.pmm.models.len() || !drawn.stage.hide_models)
                        && drawn.order[plan.o].foreground
                        && standard(plan.object_pass),
                    edge: m.edge && drawn.outlines(plan.o) && standard(PASS_EDGE),
                });
            }
        }
    }

    fn ordered_accessory_effect(&self, plans: &[Plan], drawn: &Drawn, model_count: usize) -> bool {
        let standard_model = plans.iter().any(|plan| {
            plan.o < model_count
                && drawn.visible(plan.o)
                && self.objects[plan.o].model.as_ref().is_some_and(|model| {
                    model
                        .materials
                        .iter()
                        .zip(&plan.host)
                        .any(|(m, pass)| m.count != 0 && pass.body && m.diffuse[3] > 0.0)
                })
        });
        standard_model
            && plans.iter().any(|plan| {
                let Some(i) = plan.o.checked_sub(model_count) else {
                    return false;
                };
                let (Some((state, _)), Some(model)) =
                    (&drawn.accessories[i], &self.objects[plan.o].model)
                else {
                    return false;
                };
                if !state.visible || !drawn.order[plan.o].foreground || state.opacity <= 0.0 {
                    return false;
                }
                plan.subsets
                    .iter()
                    .zip(&model.materials)
                    .enumerate()
                    .any(|(s, (binding, mat))| {
                        let Subset::Effect(index) = *binding else {
                            return false;
                        };
                        if mat.count == 0 || mat.diffuse[3] <= 0.0 {
                            return false;
                        }
                        let effect = &self.effects[index].effect;
                        select_technique(effect, plan.object_pass, s, mat, self.skip_validation)
                            .and_then(|handle| {
                                effect.sas.techniques.iter().find(|tech| tech.fx == handle)
                            })
                            .is_some_and(|tech| ordinary_geometry_technique(&effect.sas, tech))
                    })
            })
    }

    fn standard_body_intersects_view(&mut self, gpu: &Gpu, object: usize, drawn: &Drawn) -> bool {
        self.skin(gpu, object, drawn);
        let Kind::Model(shape) = &self.objects[object].kind else {
            return false;
        };
        let (width, height) = drawn.resolution;
        let view = drawn.f.camera.view(width, height);
        // Reject only when all skinned vertices are outside the same plane.
        // A pixel of XY margin covers the clip-space pixel-center adjustment.
        let mut outside = 0b11_1111u8;
        for vertex in shape.skin.main.chunks_exact(shape.skin.stride()) {
            let [x, y, z, w] = view.clip([vertex[0], vertex[1], vertex[2]]);
            let horizontal = w.abs() * 2.0 / width as f32;
            let vertical = w.abs() * 2.0 / height as f32;
            let planes = [
                x < -w - horizontal,
                x > w + horizontal,
                y < -w - vertical,
                y > w + vertical,
                z < 0.0,
                z > w,
            ];
            let mask = planes
                .into_iter()
                .enumerate()
                .fold(0, |mask, (plane, outside)| {
                    mask | (u8::from(outside) << plane)
                });
            outside &= mask;
            if outside == 0 {
                return true;
            }
        }
        false
    }

    fn ordered_model_effects(
        &mut self,
        gpu: &Gpu,
        plans: &[Plan],
        drawn: &Drawn,
        model_count: usize,
    ) -> bool {
        if drawn.stage.hide_models || drawn.stage.transparent_models {
            return false;
        }
        let mut standards = Vec::new();
        let mut effects = Vec::new();
        for plan in plans.iter().filter(|plan| drawn.order[plan.o].foreground) {
            let is_model = plan.o < model_count;
            if !is_model
                && drawn.accessories[plan.o - model_count]
                    .as_ref()
                    .is_none_or(|(state, _)| !state.visible || state.opacity <= 0.0)
            {
                continue;
            }
            let standard_visible = is_model
                && plan.host.iter().any(|pass| pass.body)
                && self.standard_body_intersects_view(gpu, plan.o, drawn);
            let Some(model) = self.objects[plan.o].model.as_ref() else {
                continue;
            };
            for (subset, ((material, binding), standard)) in model
                .materials
                .iter()
                .zip(&plan.subsets)
                .zip(&plan.host)
                .enumerate()
            {
                if material.count == 0 || material.diffuse[3] <= 0.0 {
                    continue;
                }
                if !is_model {
                    // Visible accessory routes keep their existing order and eligibility.
                    if standard.body || matches!(binding, Subset::Effect(_)) {
                        return false;
                    }
                    continue;
                }
                if standard.body && standard_visible {
                    standards.push(plan.o);
                }
                let Subset::Effect(e) = *binding else {
                    continue;
                };
                let effect = &self.effects[e].effect;
                let passes = [
                    (plan.object_pass, true),
                    (PASS_EDGE, drawn.outlines(plan.o)),
                    (PASS_GROUND, drawn.projected()),
                ];
                for (mode, enabled) in passes {
                    if !enabled {
                        continue;
                    }
                    let Some(handle) =
                        select_technique(effect, mode, subset, material, self.skip_validation)
                    else {
                        continue;
                    };
                    let Some((index, technique)) = effect
                        .sas
                        .techniques
                        .iter()
                        .enumerate()
                        .find(|(_, tech)| tech.fx == handle)
                    else {
                        return false;
                    };
                    if !ordinary_geometry_technique(&effect.sas, technique)
                        || !effect.programs[index].iter().all(|program| {
                            program
                                .as_ref()
                                .is_ok_and(crate::exec::Program::coverage_independent_color)
                        })
                    {
                        return false;
                    }
                    if mode == plan.object_pass {
                        effects.push(plan.o);
                    }
                }
            }
        }
        effects
            .iter()
            .any(|owner| standards.iter().any(|standard| standard != owner))
    }

    fn draw_plans(
        &mut self,
        gpu: &Gpu,
        target: SceneTarget<'_>,
        plans: &[Plan],
        drawn: &Drawn,
        base: &DrawInput,
        turn: Option<usize>,
    ) -> Vec<String> {
        let mut skipped = Vec::new();
        let input = DrawInput {
            offscreen_owner: turn,
            ..*base
        };
        let projected = drawn.projected()
            && plans
                .iter()
                .any(|p| p.subsets.iter().any(|s| *s != Subset::Hide));
        let pmm = drawn.f.pmm;
        let model_count = pmm.models.len();
        let main = turn.is_none()
            && target.external.is_none()
            && target.base.depth.format() == mds_render::DEPTH_FORMAT
            && target.base.color.format() == crate::exec::MAIN_COLOR;
        // Match the standard accessory draw: an absent or fully transparent subset does
        // not enter the color/depth pass and must not change the scene sample layout.
        let mut visible_standard = vec![false; drawn.accessories.len()];
        if main {
            for plan in plans {
                let Some(i) = plan.o.checked_sub(model_count) else {
                    continue;
                };
                let (Some((state, _)), Some(model)) =
                    (&drawn.accessories[i], &self.objects[plan.o].model)
                else {
                    continue;
                };
                visible_standard[i] = state.visible
                    && model
                        .materials
                        .iter()
                        .zip(&plan.host)
                        .any(|(material, pass)| {
                            pass.body
                                && material.count > 0
                                && material.diffuse[3] * state.opacity > 0.0
                        });
            }
        }
        let ordered_accessories = main
            && plans.iter().any(Plan::has_effect)
            && (visible_standard.iter().any(|&visible| visible)
                || self.ordered_accessory_effect(plans, drawn, model_count));
        let ordered_models = main
            && !ordered_accessories
            && self.ordered_model_effects(gpu, plans, drawn, model_count);
        if ordered_accessories || ordered_models {
            return self.draw_ordered_main(gpu, target, plans, drawn, &input);
        }
        let split_accessories = main
            && plans.iter().any(|plan| {
                plan.has_effect()
                    && pmm
                        .models
                        .get(plan.o)
                        .is_some_and(|model| model.post_load == 1)
            });
        let late_standard = |plan: &Plan| {
            split_accessories
                && plan.o.checked_sub(model_count).is_some_and(|i| {
                    visible_standard[i]
                        && i32::from(pmm.accessories[i].order) >= pmm.physics.accessory_render_order
                })
        };
        // Only the standalone main turn owns both attachments and its initial state.
        // Explicit window samples and ScriptExternal targets remain in the caller's control.
        let output = target;
        let multisampled = if self.window_samples.is_none()
            && output.base.color.sample_count() == 1
            && plans.iter().any(|p| late_standard(p) && drawn.visible(p.o))
            && gpu
                .format_features(output.base.depth.format())
                .flags
                .sample_count_supported(STANDARD_SAMPLES)
        {
            Target::multisampled(gpu, &output.base.color)
        } else {
            None
        };
        let target = if let Some(shared) = &multisampled {
            shared.clear_turn(gpu, Some(base.scene.background), 1.0, true);
            shared.into()
        } else {
            output
        };
        let before_shadow = |o: usize| {
            projected
                && o.checked_sub(drawn.f.pmm.models.len()).is_some_and(|i| {
                    i32::from(drawn.f.pmm.accessories[i].order)
                        < drawn.f.pmm.physics.accessory_render_order
                })
        };
        let pass = if projected {
            if turn.is_none() {
                if let Err(e) =
                    self.draw_standard(gpu, target, &[], drawn, StandardPass::Background)
                {
                    skipped.push(e);
                }
            }
            // 先描きアクセサリーの最後の変数は、後から描いた地面影の値になる。
            for p in plans
                .iter()
                .filter(|p| before_shadow(p.o) && p.has_effect())
            {
                skipped.extend(self.draw_pass(gpu, target, p, drawn, &input, p.object_pass));
            }
            // RenderProjectedGroundShadowPass はアクセサリを先に、続いてモデルを同じ
            // ステンシルに描く。影を落とすモデルに輪郭フラグは要らない。
            let models = drawn.f.pmm.models.len();
            for accessory in [true, false] {
                for p in plans.iter().filter(|p| (p.o >= models) == accessory) {
                    if !accessory || drawn.shadow_enabled(p.o) {
                        skipped.extend(self.draw_pass(gpu, target, p, drawn, &input, PASS_GROUND));
                    }
                }
            }
            StandardPass::Foreground {
                offscreen: turn.is_some(),
            }
        } else if turn.is_some() {
            StandardPass::Offscreen
        } else {
            StandardPass::Scene
        };

        // 標準の本体と輪郭を合成する位置を決める。手前の物体は地面影の印を消す。
        if projected || plans.iter().any(Plan::has_effect) {
            for p in plans
                .iter()
                .filter(|p| p.has_standard() && drawn.visible(p.o) && !late_standard(p))
            {
                self.skin(gpu, p.o, drawn);
                let model = self.objects[p.o].model.as_ref().unwrap();
                let scene = &drawn.scenes[p.o];
                let opacity =
                    p.o.checked_sub(drawn.f.pmm.models.len())
                        .and_then(|i| drawn.accessories[i].as_ref())
                        .map_or(1.0, |(s, _)| s.opacity);
                let depth = self.depth.get_or_insert_with(|| Depth::new(&gpu.device));
                depth.draw(
                    gpu,
                    target,
                    model,
                    scene,
                    Pass::Body,
                    (0..p.host.len()).filter(|&s| {
                        p.host[s].body && model.materials[s].diffuse[3] * opacity > 0.0
                    }),
                );
                depth.draw(
                    gpu,
                    target,
                    model,
                    scene,
                    Pass::Edge,
                    (0..p.host.len())
                        .filter(|&s| p.host[s].edge && model.materials[s].edge_color[3] > 0.0),
                );
            }
        }
        let standard = plans
            .iter()
            .filter(|plan| !late_standard(plan))
            .collect::<Vec<_>>();
        if let Err(e) = self.draw_standard(gpu, target, &standard, drawn, pass) {
            skipped.push(e);
        }
        for edge in [false, true] {
            for p in plans
                .iter()
                .filter(|p| !before_shadow(p.o) && p.has_effect())
            {
                let mode = if edge { PASS_EDGE } else { p.object_pass };
                skipped.extend(self.draw_pass(gpu, target, p, drawn, &input, mode));
            }
        }
        if split_accessories {
            let mut late = plans
                .iter()
                .filter(|plan| late_standard(plan))
                .collect::<Vec<_>>();
            late.sort_by_key(|plan| pmm.accessories[plan.o - model_count].order);
            if let Err(error) =
                self.draw_standard(gpu, target, &late, drawn, StandardPass::LateAccessories)
            {
                skipped.push(error);
            }
        }
        if let Some(shared) = multisampled {
            // Resolve after the trailing accessories have used the same per-sample depths.
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            crate::resource::resolve(&mut encoder, &shared.color, &output.base.color);
            gpu.queue.submit([encoder.finish()]);
        }
        skipped
    }

    /// Keep the fixed and effect passes on the same color, depth and stencil samples.
    fn draw_ordered_main(
        &mut self,
        gpu: &Gpu,
        output: SceneTarget<'_>,
        plans: &[Plan],
        drawn: &Drawn,
        base: &DrawInput,
    ) -> Vec<String> {
        let shared = if self.window_samples.is_none()
            && output.base.color.sample_count() == 1
            && gpu
                .format_features(output.base.depth.format())
                .flags
                .sample_count_supported(STANDARD_SAMPLES)
        {
            Target::multisampled(gpu, &output.base.color)
        } else {
            None
        };
        let target = shared.as_ref().map_or(output, |target| {
            target.clear_turn(gpu, Some(base.scene.background), 1.0, true);
            target.into()
        });
        let target = SceneTarget {
            shared_geometry: true,
            ..target
        };
        let pmm = drawn.f.pmm;
        let model_count = pmm.models.len();
        let mut accessories = plans
            .iter()
            .filter(|plan| plan.o >= model_count)
            .collect::<Vec<_>>();
        accessories.sort_by_key(|plan| pmm.accessories[plan.o - model_count].order);
        let split = accessories.partition_point(|plan| {
            i32::from(pmm.accessories[plan.o - model_count].order)
                < pmm.physics.accessory_render_order
        });
        let mut skipped = Vec::new();
        skipped.extend(
            self.draw_standard(gpu, target, &[], drawn, StandardPass::SharedBackground)
                .err(),
        );
        for &plan in &accessories[..split] {
            skipped.extend(
                self.draw_standard(gpu, target, &[plan], drawn, StandardPass::LateAccessories)
                    .err(),
            );
            if plan.has_effect() {
                skipped.extend(self.draw_pass(gpu, target, plan, drawn, base, plan.object_pass));
            }
        }
        if drawn.projected() {
            for &plan in &accessories {
                if drawn.shadow_enabled(plan.o) {
                    skipped.extend(self.draw_pass(gpu, target, plan, drawn, base, PASS_GROUND));
                }
            }
            for plan in plans.iter().filter(|plan| plan.o < model_count) {
                skipped.extend(self.draw_pass(gpu, target, plan, drawn, base, PASS_GROUND));
            }
        }
        for (pass, edge) in [
            (StandardPass::SharedBody, false),
            (StandardPass::SharedEdge, true),
        ] {
            for plan in plans.iter().filter(|plan| plan.o < model_count) {
                skipped.extend(self.draw_standard(gpu, target, &[plan], drawn, pass).err());
                if plan.has_effect() {
                    let mode = if edge { PASS_EDGE } else { plan.object_pass };
                    skipped.extend(self.draw_pass(gpu, target, plan, drawn, base, mode));
                }
            }
        }
        for &plan in &accessories[split..] {
            skipped.extend(
                self.draw_standard(gpu, target, &[plan], drawn, StandardPass::LateAccessories)
                    .err(),
            );
            if plan.has_effect() {
                skipped.extend(self.draw_pass(gpu, target, plan, drawn, base, plan.object_pass));
            }
        }
        if let Some(shared) = shared {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            crate::resource::resolve(&mut encoder, &shared.color, &output.base.color);
            gpu.queue.submit([encoder.finish()]);
        }
        skipped
    }

    fn draw_pass(
        &mut self,
        gpu: &Gpu,
        target: SceneTarget<'_>,
        p: &Plan,
        drawn: &Drawn,
        base: &DrawInput,
        mode: i32,
    ) -> Vec<String> {
        let mut skipped = Vec::new();
        let model = p.o < drawn.f.pmm.models.len();
        if !drawn.visible(p.o)
            || (model && mode == p.object_pass && drawn.stage.hide_models)
            || (model && mode == PASS_GROUND && drawn.stage.transparent_models)
            || (mode == p.object_pass && !drawn.order[p.o].foreground)
            || (mode == PASS_EDGE && !drawn.outlines(p.o))
            || p.subsets.iter().all(|s| *s == Subset::Hide)
        {
            return skipped;
        }
        self.skin(gpu, p.o, drawn);
        let model = self.objects[p.o].model.as_ref().unwrap();
        let mut scene = drawn.scenes[p.o].clone();
        // 主画面の物体の VIEWPORTPIXELSIZE は ScriptExternal の作業面に依存しない。
        if base.offscreen_owner.is_some() {
            scene.viewport = target.size();
        }
        if mode == PASS_OBJECT_SS {
            if let Some(owner) = drawn.order[p.o].owner.filter(|&o| o != p.o) {
                scene.model_world = base.controls.map(|c| c.objects[owner].world);
            }
        }
        if mode == p.object_pass {
            let models = &drawn.f.pmm.models;
            scene.additive_blend = if let Some(m) = models.get(p.o) {
                m.post_load == 1
            } else {
                drawn.accessories[p.o - models.len()]
                    .as_ref()
                    .is_some_and(|(s, _)| s.additive_blend)
            };
        }
        if mode == PASS_GROUND {
            let plane = mds_render::probe::ground_plane(scene.light_direction);
            scene.world = mul(&scene.world, plane.as_flattened().first_chunk().unwrap());
            scene.light_ambient = base.scene.light_ambient;
            scene.light_diffuse = base.scene.light_diffuse;
        }
        let mut fallback = Vec::new();
        let mut flush = |subsets: &mut Vec<usize>| {
            if !subsets.is_empty() {
                let depth = self.depth.get_or_insert_with(|| Depth::new(&gpu.device));
                let pass = if mode == PASS_ZPLOT {
                    Pass::Zplot
                } else {
                    Pass::Ground
                };
                depth.draw(gpu, target, model, &scene, pass, subsets.drain(..));
            }
        };
        for (s, (&binding, m)) in p.subsets.iter().zip(&model.materials).enumerate() {
            if binding == Subset::Hide
                || m.count == 0
                || match mode {
                    PASS_ZPLOT => !m.casts_shadow(),
                    PASS_EDGE => !m.edge,
                    PASS_GROUND => !m.projects_ground(),
                    _ => false,
                }
            {
                continue;
            }
            if let Subset::Effect(e) = binding {
                let owner = self.effects[e].owner;
                let effect = &mut self.effects[e].effect;
                let input = DrawInput {
                    owner: Some(owner),
                    scene: &scene,
                    geometry: Some((model, s)),
                    draw_type: (mode + 1) as u8,
                    ..*base
                };
                // MmeApplyModelRenderSnapshot は手法のない場合もパラメーターを束縛する。
                effect.bind(&input);
                let tech = select_technique(effect, mode, s, m, self.skip_validation)
                    .and_then(|h| effect.sas.techniques.iter().position(|t| t.fx == h));
                if let Some(tech) = tech {
                    // 投影は先にステンシルを取った材質が残るため、標準描画も材質順を守る。
                    flush(&mut fallback);
                    let r = effect.draw_bound_technique(gpu, target, &input, tech);
                    skipped.extend(r.skipped);
                    continue;
                }
            }
            if matches!(mode, PASS_GROUND | PASS_ZPLOT) {
                fallback.push(s);
            }
        }
        flush(&mut fallback);
        skipped
    }

    /// The host's own draw of the subsets `list` gives (object, subsets) into `target`:
    /// `mds-render` on a transparent scratch texture, composited over the target, so a target
    /// the effect cleared keeps its color. The projection is the frame's in every target, as the
    /// C++ sets it once a frame (`frame_scene.cpp:338`) and a turn changes only the viewport
    /// (`pass_planner.cpp:1747`).
    fn draw_standard(
        &mut self,
        gpu: &Gpu,
        target: SceneTarget<'_>,
        plans: &[&Plan],
        drawn: &Drawn,
        pass: StandardPass,
    ) -> Result<(), String> {
        let display = pass == StandardPass::ShadowMap;
        // DrawPreModelQuads は MME が全材質を描く場合も、シーン冒頭に一度実行する。
        let main = matches!(
            pass,
            StandardPass::Scene | StandardPass::Background | StandardPass::SharedBackground
        );
        let background = main && (drawn.stage.picture.is_some() || drawn.stage.movie.is_some());
        let grid = main && drawn.stage.grid;
        if !plans.iter().any(|plan| plan.has_standard()) && !display && !grid && !background {
            return Ok(());
        }
        let f = drawn.f;
        let n_models = f.pmm.models.len();
        let mut models = Vec::new();
        let mut additive_models = Vec::new();
        let mut accessories = Vec::new();
        let mut model_masks = Vec::new();
        let mut accessory_masks = Vec::new();
        for p in plans.iter().filter(|p| p.has_standard()) {
            let o = p.o;
            match &self.objects[o].kind {
                Kind::Model(shape) => {
                    additive_models.push(f.pmm.models.get(o).is_some_and(|m| m.post_load == 1));
                    models.push((&shape.mesh, drawn.poses[o].as_ref()));
                    model_masks.push(p.host.as_slice());
                }
                Kind::Accessory(mesh) => {
                    if let Some(Some((state, world))) = drawn.accessories.get(o - n_models) {
                        accessories.push(AccessoryDraw {
                            mesh,
                            state,
                            world: *world,
                        });
                        accessory_masks.push(p.host.as_slice());
                    }
                }
                Kind::Missing => {}
            }
        }
        let (w, h) = target.size();
        let [r, g, b, x, y, z] = f.light;
        let frame = mds_render::Frame {
            width: w,
            height: h,
            view: f
                .camera
                .view_with_offset(f.view_offset, drawn.resolution.0, drawn.resolution.1),
            light: Light {
                color: [r, g, b],
                direction: [x, y, z],
            },
            background: [0; 4],
            toon: true,
            models: &models,
            samples: &[[0.0, 0.0]],
            pixel_offset: if display {
                [0.0; 2]
            } else {
                mds_render::PIXEL_OFFSET_D3D9
            },
        };
        let stage = Stage {
            additive_models: &additive_models,
            accessories: &accessories,
            ground_shadow: None,
            shadow_map: f.shadow_map,
            shadow_map_display: display.then_some([0.0, 0.0, w as f32, h as f32]),
            grid,
            picture: if background {
                drawn.stage.picture
            } else {
                None
            },
            movie: if background { drawn.stage.movie } else { None },
            ..drawn.stage
        };
        let standard = match &mut self.standard {
            Some(s) => s,
            None => self.standard.insert(Standard {
                renderer: Renderer::new(&gpu.device, &gpu.queue)?,
                scratch: None,
                blend_samples: None,
            }),
        };
        let shadow = self
            .zplot
            .as_ref()
            .map(|m| m.depth.create_view(&Default::default()));
        let body_or_edge: Vec<Vec<MaterialPasses>>;
        if matches!(pass, StandardPass::SharedBody | StandardPass::SharedEdge) {
            body_or_edge = model_masks
                .iter()
                .map(|materials| {
                    materials
                        .iter()
                        .map(|material| MaterialPasses {
                            body: material.body && pass == StandardPass::SharedBody,
                            edge: material.edge && pass == StandardPass::SharedEdge,
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            model_masks = body_or_edge.iter().map(Vec::as_slice).collect();
        }
        let draw = StandardDraw {
            models: &model_masks,
            accessories: &accessory_masks,
            shadow_map: shadow.as_ref(),
        };
        if matches!(
            pass,
            StandardPass::LateAccessories
                | StandardPass::SharedBackground
                | StandardPass::SharedBody
                | StandardPass::SharedEdge
        ) {
            return standard.renderer.render_selected_loaded(
                &target.base.color,
                &target.base.depth,
                &frame,
                &stage,
                draw,
            );
        }
        let blend_before_resolve = matches!(pass, StandardPass::Scene)
            && target.external.is_none()
            && target.base.color.sample_count() == 1
            && stage.capture_mode == 0
            && self.window_samples.unwrap_or(STANDARD_SAMPLES) == STANDARD_SAMPLES
            && (additive_models.iter().any(|&additive| additive)
                || accessories
                    .iter()
                    .any(|a| a.state.visible && a.state.additive_blend));
        if blend_before_resolve {
            if standard.blend_samples.as_ref().is_none_or(|samples| {
                (samples.color.width(), samples.color.height()) != (w, h)
                    || samples.color.format() != target.base.color.format()
            }) {
                standard.blend_samples = Target::multisampled(gpu, &target.base.color);
            }
            if let Some(samples) = &standard.blend_samples {
                // Saturation is evaluated against the background at each covered sample.
                samples.clear_turn(gpu, None, 1.0, true);
                let blit = self.blit.get_or_insert_with(|| Blit::new(&gpu.device));
                let background = target.base.color.create_view(&Default::default());
                blit.run(gpu, &background, &samples.color, BlitMode::Copy, None);
                standard.renderer.render_selected_loaded(
                    &samples.color,
                    &samples.depth,
                    &frame,
                    &stage,
                    draw,
                )?;
                let mut encoder = gpu.device.create_command_encoder(&Default::default());
                crate::resource::resolve(&mut encoder, &samples.color, &target.base.color);
                gpu.queue.submit([encoder.finish()]);
                return Ok(());
            }
        }
        if standard
            .scratch
            .as_ref()
            .is_none_or(|t| (t.width(), t.height()) != (w, h))
        {
            standard.scratch = Some(gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("host draw"),
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            }));
        }
        let scratch = standard.scratch.as_ref().expect("scratch created above");
        let view = scratch.create_view(&Default::default());
        // Full-resolution FP16 captures use eight samples for the detached
        // grid. Compare against the sizing base for effect resources, since
        // the displayed viewport can be smaller than a reduced capture.
        if target.external.is_some()
            && target.base.color.format() == wgpu::TextureFormat::Rgba16Float
            && target.base.color.width() >= self.backbuffer.0
            && target.base.color.height() >= self.backbuffer.1
            && grid
            && models.is_empty()
            && accessories.is_empty()
            && !background
            && self.window_samples.is_none()
        {
            let sampled = mds_render::Frame {
                samples: &mds_render::SAMPLES_8X,
                ..frame
            };
            let pixels = standard.renderer.render_grid_layer(&sampled, &stage)?;
            gpu.queue.write_texture(
                scratch.as_image_copy(),
                &pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        } else {
            standard.renderer.render_selected(
                &view,
                &frame,
                &stage,
                if matches!(
                    pass,
                    StandardPass::Offscreen | StandardPass::Foreground { offscreen: true }
                ) {
                    target.base.color.sample_count()
                } else {
                    self.window_samples.unwrap_or(STANDARD_SAMPLES)
                },
                draw,
            )?;
        }
        let blit = self.blit.get_or_insert_with(|| Blit::new(&gpu.device));
        let stencil = (matches!(pass, StandardPass::Foreground { .. })
            && target.base.depth.format().has_stencil_aspect())
        .then_some(&target.base.depth);
        blit.run(gpu, &view, &target.base.color, BlitMode::Over, stencil);
        Ok(())
    }
}

fn load(
    gpu: &Gpu,
    source: Source,
    edge_scale: f32,
    mut read: impl FnMut(&str) -> Option<Vec<u8>>,
    shared: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Result<(Option<Model>, Kind), String> {
    let mut textures: HashMap<String, Option<Vec<u8>>> = HashMap::new();
    let mut fetch = |n: &str| {
        textures
            .entry(n.to_string())
            .or_insert_with(|| read(n))
            .clone()
    };
    let (mut model, skin, mut mesh, bones, morphs) = match source {
        Source::Pmx(pmx) => (
            Model::from_pmx(&gpu.device, pmx)?,
            Skin::from_pmx(pmx)?,
            Mesh::from_pmx(pmx)?,
            pmx.bones.iter().map(|b| b.name.text.clone()).collect(),
            pmx.morphs.iter().map(|m| m.name.text.clone()).collect(),
        ),
        Source::Pmd(pmd) => (
            Model::from_pmd(&gpu.device, pmd)?,
            Skin::from_pmd(pmd)?,
            Mesh::from_pmd(pmd)?,
            pmd.bones.iter().map(|b| b.name.text.clone()).collect(),
            pmd.morphs.iter().map(|m| m.name.text.clone()).collect(),
        ),
        Source::Accessory(acc) => {
            let mut model = Model::from_accessory(&gpu.device, &acc)?;
            let mut mesh = AccessoryMesh::new(acc);
            mesh.load_textures(&mut fetch);
            model.load_textures(gpu, &mut fetch, shared);
            return Ok((Some(model), Kind::Accessory(Box::new(mesh))));
        }
        Source::Missing => return Ok((None, Kind::Missing)),
    };
    mesh.load_textures(&mut fetch);
    mesh.set_edge_scale(edge_scale);
    model.load_textures(gpu, &mut fetch, shared);
    let shape = Shape {
        skin,
        mesh,
        edge_scale,
        bones,
        morphs,
    };
    Ok((Some(model), Kind::Model(Box::new(shape))))
}

// These techniques draw into the current main attachments without changing targets.
fn ordinary_geometry_technique(sas: &mds_mme::sas::Sas, tech: &mds_mme::sas::TechRec) -> bool {
    use mds_mme::sas::{
        CMD_DRAW_GEOMETRY, CMD_LOOP_BY_COUNT, CMD_LOOP_END, CMD_LOOP_GET_INDEX, CMD_PASS,
    };

    !sas.post_effect
        && !tech.passes.is_empty()
        && (tech.script.is_none() || tech.cmds.iter().any(|cmd| cmd.id == CMD_PASS))
        && tech.cmds.iter().all(|cmd| match cmd.id {
            CMD_PASS | CMD_LOOP_GET_INDEX | CMD_LOOP_END => true,
            CMD_LOOP_BY_COUNT => cmd.param.is_some_and(|index| {
                let value = &sas.fx.params[index];
                value.semantic.is_empty()
                    && !value.shared
                    && value.get_int().is_some_and(|count| count > 0)
                    && !sas.controls.iter().any(|control| control.param == index)
                    && !sas.techniques.iter().any(|tech| {
                        tech.cmds
                            .iter()
                            .any(|op| op.id == CMD_LOOP_GET_INDEX && op.param == Some(index))
                    })
            }),
            _ => false,
        })
        && tech.passes.iter().all(|pass| {
            pass.script.is_none()
                || (!pass.cmds.is_empty()
                    && pass.cmds.iter().all(|cmd| cmd.id == CMD_DRAW_GEOMETRY))
        })
}

// material_bind.cpp の選択表は object と object_ss だけに 8 通りの Use* 値を持つ。
fn select_technique(
    effect: &Effect,
    mode: i32,
    subset: usize,
    material: &crate::model::Material,
    skip_validation: bool,
) -> Option<usize> {
    let object = matches!(mode, PASS_OBJECT | PASS_OBJECT_SS);
    mds_mme::plan::select_with_validation(
        &effect.sas,
        mode,
        subset as i32,
        object && material.has_texture,
        object && material.sphere_mode > 0,
        object && material.toon,
        skip_validation,
    )
    .0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum BlitMode {
    Over,
    Copy,
    Opaque,
    Depth,
}

struct Blit {
    shader: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipelines: HashMap<
        (
            wgpu::TextureFormat,
            BlitMode,
            Option<wgpu::TextureFormat>,
            u32,
        ),
        wgpu::RenderPipeline,
    >,
}

const BLIT: &str = "
@group(0) @binding(0) var src: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn over(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let c = textureLoad(src, vec2<i32>(p.xy), 0);
    // Additive draws can contribute color while leaving alpha at zero.
    if all(c == vec4<f32>(0.0)) { discard; }
    return c;
}
@fragment fn depth(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {
    return textureLoad(src, vec2<i32>(p.xy), 0).r;
}
@fragment fn opaque(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(src, vec2<i32>(p.xy), 0).rgb, 1.0);
}
@fragment fn copy(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(src, vec2<i32>(p.xy), 0);
}
";

impl Blit {
    fn new(device: &wgpu::Device) -> Blit {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("blit"),
            source: wgpu::ShaderSource::Wgsl(BLIT.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blit"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("blit"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        Blit {
            shader,
            layout,
            pipeline_layout,
            pipelines: HashMap::new(),
        }
    }

    fn run(
        &mut self,
        gpu: &Gpu,
        src: &wgpu::TextureView,
        dst: &wgpu::Texture,
        mode: BlitMode,
        stencil: Option<&wgpu::Texture>,
    ) {
        let depth = mode == BlitMode::Depth;
        let over = mode == BlitMode::Over;
        let format = dst.format();
        let blendable = gpu
            .format_features(format)
            .flags
            .contains(wgpu::TextureFormatFeatureFlags::BLENDABLE);
        let (shader, layout) = (&self.shader, &self.pipeline_layout);
        let pipeline = self
            .pipelines
            .entry((
                format,
                mode,
                stencil.map(wgpu::Texture::format),
                dst.sample_count(),
            ))
            .or_insert_with(|| {
                let targets = [Some(wgpu::ColorTargetState {
                    format,
                    blend: (over && blendable)
                        .then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })];
                let stencil_test = wgpu::StencilFaceState {
                    compare: wgpu::CompareFunction::NotEqual,
                    ..Default::default()
                };
                let depth_stencil = if depth || stencil.is_some() {
                    Some(wgpu::DepthStencilState {
                        format: stencil.map_or(format, wgpu::Texture::format),
                        depth_write_enabled: Some(depth),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        stencil: if depth {
                            Default::default()
                        } else {
                            wgpu::StencilState {
                                front: stencil_test,
                                back: stencil_test,
                                read_mask: 0xff,
                                write_mask: 0,
                            }
                        },
                        bias: Default::default(),
                    })
                } else {
                    None
                };
                gpu.device
                    .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                        label: Some("blit"),
                        layout: Some(layout),
                        vertex: wgpu::VertexState {
                            module: shader,
                            entry_point: Some("vs"),
                            compilation_options: Default::default(),
                            buffers: &[],
                        },
                        primitive: Default::default(),
                        depth_stencil,
                        multisample: wgpu::MultisampleState {
                            count: dst.sample_count(),
                            ..Default::default()
                        },
                        fragment: Some(wgpu::FragmentState {
                            module: shader,
                            entry_point: Some(match mode {
                                BlitMode::Over => "over",
                                BlitMode::Copy => "copy",
                                BlitMode::Opaque => "opaque",
                                BlitMode::Depth => "depth",
                            }),
                            compilation_options: Default::default(),
                            targets: if depth { &[] } else { &targets },
                        }),
                        multiview_mask: None,
                        cache: None,
                    })
            });
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("blit"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(src),
            }],
        });
        let view = dst.create_view(&wgpu::TextureViewDescriptor {
            mip_level_count: Some(1),
            ..Default::default()
        });
        let mask = stencil.map(|texture| texture.create_view(&Default::default()));
        let colors = [Some(wgpu::RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })];
        let depth_view = if depth { Some(&view) } else { mask.as_ref() };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blit"),
                color_attachments: if depth { &[] } else { &colors },
                depth_stencil_attachment: depth_view.map(|view| {
                    wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: depth.then_some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if stencil.is_some() {
                rp.set_stencil_reference(2);
            }
            rp.set_pipeline(pipeline);
            rp.set_bind_group(0, &group, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mds_render::Camera;

    #[test]
    fn repeated_shader_dialogs_are_suppressed_only_within_the_same_frame() {
        let message = "Error: vs_3_0 or ps_3_0 may not be used with any other shader versions. (pass: P, technique: Mixed)\n";
        let mut report = FrameReport::default();
        for file in ["a.fx", "a.fx", "b.fx", "a.fx"] {
            report.shader_warning(Path::new(file), message.into());
        }
        assert_eq!(report.log, [message; 4]);
        let first = format!("a.fx\n\n{message}");
        assert_eq!(report.dialog.as_ref(), Some(&first));
        assert_eq!(
            report.warnings,
            [first.clone(), format!("b.fx\n\n{message}")]
        );
        let mut next = FrameReport::default();
        next.shader_warning(Path::new("a.fx"), message.into());
        next.load_failure(Path::new("a.fx"), "invalid Script", false);
        assert_eq!(next.warnings, std::slice::from_ref(&first));
        assert_eq!(next.dialog, Some(first));
        assert_eq!(next.log, [message, "a.fx: invalid Script"]);
    }

    /// The orthographic `PROJECTION` is `SetupFrameWorldTransform`'s matrix
    /// (`debug_geometry.cpp`, 0x46BC20): `-2 / distance`, the aspect times it, `0.0013`, `1`.
    #[test]
    fn view_offsets_move_the_view_without_moving_the_reference_world() {
        let camera = Camera {
            target: [3.0, 10.0, -2.0],
            rotation: [0.2, -0.7, 0.1],
            distance: -45.0,
            fov_deg: 30.0,
            orthographic: false,
        };
        let (base, world, inverse) =
            scene(&camera.into(), [0.0; 2], [0.6; 6], 0, 0.0, (640, 360)).unwrap();
        let (offset, moved_world, moved_inverse) =
            scene(&camera.into(), [2.0, -3.0], [0.6; 6], 0, 0.0, (640, 360)).unwrap();
        assert_eq!(moved_world, world);
        assert_eq!(moved_inverse, inverse);
        assert_eq!(offset.projection, base.projection);
        let expected = mul(&base.view, &Mat4::translation(-2.0, 3.0, 0.0).0);
        for (got, want) in offset.view.iter().zip(expected) {
            assert!((got - want).abs() < 1e-5);
        }
    }

    #[test]
    fn the_orthographic_projection_is_the_cpp_matrix() {
        let camera = Camera {
            target: [0.0, 10.0, 0.0],
            rotation: [0.0, 0.0, 0.0],
            distance: -45.0,
            fov_deg: 30.0,
            orthographic: true,
        };
        let (s, _, _) = scene(&camera.into(), [0.0; 2], [0.6; 6], 0, 0.0, (640, 360)).unwrap();
        let x = -2.0 / -45.0f32;
        let mut want = [0.0; 16];
        want[0] = x;
        want[5] = 640.0 / 360.0 * x;
        want[10] = 0.0013;
        want[15] = 1.0;
        assert_eq!(s.projection, want);
        assert!(x > 0.0);
        let perspective = Camera {
            orthographic: false,
            ..camera
        };
        let (p, _, _) = scene(&perspective.into(), [0.0; 2], [0.6; 6], 0, 0.0, (640, 360)).unwrap();
        assert_eq!(p.projection[11], 1.0);
    }
}
