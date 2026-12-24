//! What the frame dump and the window derive from the document to draw it: the meshes of the
//! model and accessory files with their textures, the background picture ([`Assets`]), and the
//! [`Frame`] and [`Stage`] of one physics state from one camera.
//!
//! 素材の探索は [`resolve`] に集約する。テクスチャの基準は読み込んだモデルや
//! アクセサリの実際のフォルダーとする。

mod asset;
pub(crate) use asset::effect_source;
pub use asset::resolve;

use mds_doc::{Asset, AssetAccess, Document, ModelFile};
use mds_formats::path;
use mds_media::movie::{Movie, MovieError, PlaybackState};
use mds_physics::PhysicsScene;
use mds_render::picture::PictureQuad;
use mds_render::{
    scene, AccessoryDraw, AccessoryMesh, Camera, CameraFrame, Frame, Image, Light, Mesh, Picture,
    Stage, PIXEL_OFFSET_D3D9,
};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The background of the C++ application without `Data\color.txt` (white, as the golden images
/// show it).
pub const BACKGROUND: [u8; 4] = [255; 4];

/// PNG は背景の RGB を保ったまま透明にクリアし、描画と MSAA で被覆率を得る。
pub(crate) fn output_frame<'a>(frame: &Frame<'a>, transparent: bool) -> Frame<'a> {
    let mut background = frame.background;
    if transparent {
        background[3] = 0;
    }
    Frame {
        background,
        ..*frame
    }
}

/// The bytes of a model path as the PMM stores it.
pub fn read_model(dir: &Path, stored: &str) -> Result<Vec<u8>, String> {
    path::read(&resolve(dir, stored)).map_err(|e| format!("{stored}: {e}"))
}

/// Unicode の名前で見つからない PMD のテクスチャだけを旧 ANSI 経路で再検索する。
pub(crate) fn texture_lookup<T>(
    name: &str,
    pmd: bool,
    mut lookup: impl FnMut(&str) -> Option<T>,
) -> Option<T> {
    if let Some(found) = lookup(name) {
        return Some(found);
    }
    if !pmd {
        return None;
    }
    let legacy = mds_doc::legacy_toon_name(name);
    if legacy.is_empty() || legacy == name {
        return None;
    }
    lookup(&legacy)
}

/// Whether the toon `name` of a PMD in `folder` is there.
pub(crate) fn has_toon(folder: &Path, name: &str) -> bool {
    let there = |n: &str| {
        !n.is_empty() && path::resolve_path_ci(&folder.join(n.replace('\\', "/"))).is_some()
    };
    texture_lookup(name, true, |n| there(n).then_some(())).is_some()
}

#[test]
fn pmd_ansi_lookup_preserves_the_original_name_first() {
    let mut attempts = Vec::new();
    let mut lookup = |s: &str| {
        attempts.push(s.to_owned());
        s.is_ascii().then_some(1)
    };
    assert_eq!(texture_lookup("a.bmp", true, &mut lookup), Some(1));
    assert_eq!(texture_lookup("😀.bmp", false, &mut lookup), None);
    assert_eq!(texture_lookup("😀.bmp", true, &mut lookup), Some(1));
    assert_eq!(attempts, ["a.bmp", "😀.bmp", "😀.bmp", "?.bmp"]);
}

pub(crate) fn is_pmd(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pmd"))
}

/// A reader of the texture names a file at `file` stores (relative to its folder, `\` or `/`).
fn beside(file: &Path) -> impl Fn(&str) -> Option<Vec<u8>> + '_ {
    let folder = file.parent().unwrap_or(Path::new("."));
    move |name: &str| {
        let read = |n: &str| {
            let path = folder.join(n.replace('\\', "/"));
            mds_image::read(&path::resolve_path_ci(&path)?).ok()
        };
        texture_lookup(name, is_pmd(file), read)
    }
}

/// The textures of the model `mesh` that are not beside its file.
pub(crate) fn missing_beside(mut mesh: Mesh, file: &Path) -> BTreeSet<String> {
    mesh.load_textures(beside(file));
    let missing = mesh.missing_textures().into_iter();
    missing.map(str::to_owned).collect()
}

/// [`beside`] the file of `model`, each texture under its own access.
fn model_textures<'a>(
    model: &'a mds_formats::pmm::Model,
    dir: &Path,
    access: &'a AssetAccess,
) -> impl Fn(&str) -> Option<Vec<u8>> + 'a {
    let whole = access.of(Asset::Model(model.slot));
    let file = whole.enter(|| resolve(dir, &model.path.text));
    move |name| {
        let access = access.of_texture(model.slot, name);
        access.enter(|| beside(&file)(name))
    }
}

/// One mesh per document model, in PMM order, with its textures and edge scale.
pub fn meshes(doc: &Document, dir: &Path) -> Result<Vec<Arc<Mesh>>, String> {
    doc.models
        .iter()
        .zip(&doc.pmm.models)
        .map(|(file, m)| model_mesh(file, m, dir, &doc.edit.access).map(Arc::new))
        .collect()
}

/// LoadPMX は書式ライブラリが扱える形式のうち UTF-16 の 2.0 だけを開く。
pub(crate) enum PmxIssue {
    Version,
    Encoding,
}

impl PmxIssue {
    pub(crate) fn check(version: f32, encoding: u8) -> Option<Self> {
        if version != 2.0 {
            Some(Self::Version)
        } else if encoding != 0 {
            Some(Self::Encoding)
        } else {
            None
        }
    }

    pub(crate) fn message(&self, english: bool) -> &'static str {
        match (self, english) {
            (Self::Version, false) => "PMXファイルのバージョンは2.0しか読み込めません",
            (Self::Version, true) => "PMX files version is different from 2.0.",
            (Self::Encoding, false) => {
                "MMDではエンコード方式がUTF16のPMXファイルしか読み込めません"
            }
            (Self::Encoding, true) => {
                "MMD can't read UTF8 encorded PMX.\nPlease exchange it to UTF16."
            }
        }
    }
}

pub(crate) fn model_mesh(
    file: &ModelFile,
    model: &mds_formats::pmm::Model,
    dir: &Path,
    access: &AssetAccess,
) -> Result<Mesh, String> {
    let mut mesh = match file {
        ModelFile::Pmx(pmx) => {
            if let Some(issue) = PmxIssue::check(pmx.version, pmx.globals[0]) {
                return Err(issue.message(false).into());
            }
            Mesh::from_pmx(pmx)
        }
        ModelFile::Pmd(pmd) => Mesh::from_pmd(pmd),
        ModelFile::Missing => Err(format!("{}: model file not found", model.path.text)),
    }?;
    mesh.load_textures(model_textures(model, dir, access));
    mesh.set_edge_scale(model.edge_scale);
    Ok(mesh)
}

/// What a document draws that its files hold: the model meshes, the accessory meshes and the
/// background picture. A copy of the scene shares them ([`Assets::fork`]).
pub struct Assets {
    /// One per `pmm.models` entry.
    pub meshes: Vec<Arc<Mesh>>,
    /// One per `pmm.accessories` entry; `None` for a file that does not load (the C++ loader
    /// drops it and draws nothing).
    pub accessories: Vec<Option<Arc<AccessoryMesh>>>,
    /// The picture of `pmm.picture` when it is enabled and decodes.
    pub picture: Option<Arc<Image>>,
    pub(crate) movie: Option<BackgroundMovie>,
}

pub(crate) struct BackgroundMovie(RefCell<MovieFrames>);

struct MovieFrames {
    stream: Movie<BufReader<File>>,
    last: Option<(i32, Arc<Image>)>,
}

impl BackgroundMovie {
    fn open(path: &Path) -> Result<Self, MovieError> {
        let stream = Movie::open_path(path)?.into_background()?;
        Ok(Self(RefCell::new(MovieFrames { stream, last: None })))
    }

    fn frame(&self, mut time: PlaybackState) -> Result<Arc<Image>, MovieError> {
        let mut frames = self.0.borrow_mut();
        let sample = frames.stream.info().select_sample(&mut time);
        if let Some((index, image)) = &frames.last {
            if sample == *index {
                return Ok(image.clone());
            }
        }
        let frame = frames.stream.frame(sample)?;
        let image = Arc::new(Image::new(frame.width, frame.height, frame.rgba));
        frames.last = Some((sample, image.clone()));
        Ok(image)
    }
}

pub(crate) fn movie(doc: &Document, dir: &Path) -> Option<BackgroundMovie> {
    let avi = &doc.pmm.avi;
    if avi.enabled != 1 || avi.path.text.is_empty() {
        return None;
    }
    let access = doc.edit.access.of(Asset::Movie);
    access.enter(|| BackgroundMovie::open(&resolve(dir, &avi.path.text)).ok())
}

pub(crate) struct CheckedMedia {
    pub movie: Option<BackgroundMovie>,
    pub picture: Option<Arc<Image>>,
}

impl Assets {
    /// The same for a copy of the scene. A movie has one place to read from, so it opens again.
    pub(crate) fn fork(&self, doc: &Document, dir: &Path) -> Assets {
        Assets {
            meshes: self.meshes.clone(),
            accessories: self.accessories.clone(),
            picture: self.picture.clone(),
            movie: self.movie.as_ref().and_then(|_| movie(doc, dir)),
        }
    }

    pub fn load(doc: &Document, dir: &Path) -> Result<Assets, String> {
        Ok(Assets {
            meshes: meshes(doc, dir)?,
            accessories: Assets::load_accessories(doc, dir),
            picture: picture(doc, dir),
            movie: movie(doc, dir),
        })
    }

    pub fn load_accessories(doc: &Document, dir: &Path) -> Vec<Option<Arc<AccessoryMesh>>> {
        let a = &doc.pmm.accessories;
        a.iter()
            .map(|a| {
                let access = doc.edit.access.of(Asset::Accessory(a.slot));
                access.enter(|| accessory(dir, &a.path.text)).map(Arc::new)
            })
            .collect()
    }

    /// The textures, sphere maps and toons of every model and accessory read again from their
    /// files, as menu 278 does (`ReloadTextureCache`, `src/window/enhance_model_io.cpp:779`, after
    /// `InitToonTextures`, `src/render/toon_textures.cpp:62`). Returns the files found that did
    /// not decode; the C++ keeps no texture for them either.
    pub fn reload_textures(&mut self, doc: &Document, dir: &Path) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        let access = &doc.edit.access;
        for (mesh, m) in self.meshes.iter_mut().zip(&doc.pmm.models) {
            let mesh = Arc::make_mut(mesh);
            errors.extend(mesh.load_textures(model_textures(m, dir, access)));
        }
        for (mesh, a) in self.accessories.iter_mut().zip(&doc.pmm.accessories) {
            if let Some(mesh) = mesh.as_mut().map(Arc::make_mut) {
                let mut load = || mesh.load_textures(beside(&resolve(dir, &a.path.text)));
                errors.extend(access.of(Asset::Accessory(a.slot)).enter(&mut load));
            }
        }
        errors
    }

    /// The model edge scales again from the document (`Command::SetEdgeScale`).
    pub fn set_edge_scales(&mut self, doc: &Document) {
        for (mesh, m) in self.meshes.iter_mut().zip(&doc.pmm.models) {
            Arc::make_mut(mesh).set_edge_scale(m.edge_scale);
        }
    }
}

/// `LoadAccessoryFile` of a stored path (`.vac` or `.x`), with its textures.
pub fn accessory(dir: &Path, stored: &str) -> Option<AccessoryMesh> {
    let path = resolve(dir, stored);
    let acc = mds_accessory::vac::load_file(&path).ok()?;
    let mut mesh = AccessoryMesh::new(acc);
    mesh.load_textures(beside(&path));
    Some(mesh)
}

pub(crate) enum MediaIssue {
    Wave(mds_media::wav::Error),
    Movie(mds_media::movie::MovieError),
    Picture(String),
}

/// PMM の復元では、WAV は有効時だけ、AVI と画像は表示フラグにかかわらず開く。
pub(crate) fn checked_media(
    doc: &Document,
    dir: &Path,
) -> Result<CheckedMedia, (PathBuf, MediaIssue)> {
    use mds_media::wav::{Error, Reject, Wave};

    let pmm = &doc.pmm;
    if pmm.wave.enabled != 0 {
        let path = resolve(dir, &pmm.wave.path.text);
        let bytes = path::read(&path).map_err(|e| (path.clone(), MediaIssue::Wave(e.into())))?;
        if let Err(e @ Reject::NotPcm) = Wave::validate(&bytes) {
            return Err((path, MediaIssue::Wave(Error::Reject(e))));
        }
    }
    let mut media = CheckedMedia {
        movie: None,
        picture: None,
    };
    if !pmm.avi.path.text.is_empty() {
        let path = resolve(dir, &pmm.avi.path.text);
        let movie = BackgroundMovie::open(&path).map_err(|e| (path, MediaIssue::Movie(e)))?;
        if pmm.avi.enabled == 1 {
            media.movie = Some(movie);
        }
    }
    let picture = &pmm.picture;
    if picture.path.text.is_empty() {
        return Ok(media);
    }
    let path = resolve(dir, &picture.path.text);
    let bytes =
        mds_image::read(&path).map_err(|e| (path.clone(), MediaIssue::Picture(e.to_string())))?;
    let image = decode_picture(&bytes).map_err(|e| (path, MediaIssue::Picture(e)))?;
    media.picture = (picture.enabled != 0).then(|| Arc::new(image));
    Ok(media)
}

/// The background picture of `pmm.picture` when it is enabled and decodes.
pub fn picture(doc: &Document, dir: &Path) -> Option<Arc<Image>> {
    let p = &doc.pmm.picture;
    if p.enabled == 0 {
        return None;
    }
    let access = doc.edit.access.of(Asset::Picture);
    let data = access.enter(|| mds_image::read(&resolve(dir, &p.path.text)).ok())?;
    decode_picture(&data).ok().map(Arc::new)
}

fn decode_picture(data: &[u8]) -> Result<Image, String> {
    let p = mds_media::picture::decode(data).map_err(|e| e.to_string())?;
    Ok(Image::new(p.width, p.height, p.rgba))
}

/// What one frame is drawn from besides the document and its assets.
pub struct Shot<'a> {
    pub physics: &'a PhysicsScene,
    /// The timeline frame (the light, self-shadow and accessory tracks are read at it).
    pub frame: u32,
    pub camera: &'a CameraFrame,
    pub view_offset: [f32; 2],
    pub size: [u32; 2],
    /// As [`Frame::samples`].
    pub samples: &'a [[f32; 2]],
    /// The viewport `[left, top, right, bottom]` the background picture is placed in
    /// ([`PictureQuad::in_viewport`]), in output pixels; `None` is the whole output.
    pub picture_viewport: Option<[f32; 4]>,
}

/// Calls `draw` with the frame and the stage of `shot`: the models in `physics`' pose, the PMM's
/// light, self-shadow and ground shadow at the frame, its accessories and its background picture.
pub fn with_stage<R>(
    doc: &Document,
    assets: &Assets,
    shot: &Shot,
    draw: impl FnOnce(&Frame, &Stage) -> R,
) -> Result<R, String> {
    let light = scene::light_at(&doc.pmm, shot.frame)
        .ok_or_else(|| format!("light track at frame {}", shot.frame))?;
    with_stage_lit(doc, assets, shot, light, draw)
}

/// [`with_stage`] in `light`.
pub fn with_stage_lit<R>(
    doc: &Document,
    assets: &Assets,
    shot: &Shot,
    light: Light,
    draw: impl FnOnce(&Frame, &Stage) -> R,
) -> Result<R, String> {
    let time = PlaybackState {
        current_frame: shot.frame as i32,
        ..Default::default()
    };
    with_stage_at(doc, assets, shot, light, time, draw)
}

pub(crate) fn posed_meshes<'a>(
    doc: &'a Document,
    assets: &'a Assets,
    physics: &'a PhysicsScene,
) -> impl Iterator<Item = Result<(&'a mds_pose::model::Model, &'a Mesh), &'static str>> {
    doc.pmm.models.iter().zip(&assets.meshes).map(|(m, mesh)| {
        let model = physics
            .scene
            .models
            .iter()
            .find(|s| s.slot == m.slot)
            .ok_or("model slot lost")?;
        Ok((model, &**mesh))
    })
}

/// 動画だけは整数フレームのほかに再生カーソルや録画の通し番号を参照する。
pub(crate) fn with_stage_at<R>(
    doc: &Document,
    assets: &Assets,
    shot: &Shot,
    light: Light,
    time: PlaybackState,
    draw: impl FnOnce(&Frame, &Stage) -> R,
) -> Result<R, String> {
    let pmm = &doc.pmm;
    let models = &shot.physics.scene.models;
    let mut poses = Vec::with_capacity(pmm.models.len());
    let mut additive_models = Vec::with_capacity(pmm.models.len());
    for (record, pair) in pmm
        .models
        .iter()
        .zip(posed_meshes(doc, assets, shot.physics))
    {
        let (model, mesh) = pair?;
        if model.visible != 0 {
            additive_models.push(record.post_load == 1);
            poses.push((mesh, scene::pose_of(model)));
        }
    }
    let drawn: Vec<_> = poses
        .iter()
        .map(|(mesh, pose)| (*mesh, Some(pose)))
        .collect();
    let states: Vec<_> = pmm
        .accessories
        .iter()
        .zip(&assets.accessories)
        .filter_map(|(a, mesh)| {
            Some((
                mesh.as_deref()?,
                scene::accessory_at(a, shot.frame, models)?,
            ))
        })
        .collect();
    let accessories: Vec<_> = states
        .iter()
        .map(|(mesh, (state, world))| AccessoryDraw {
            mesh,
            state,
            world: *world,
        })
        .collect();
    let [width, height] = shot.size;
    let stage = Stage {
        additive_models: &additive_models,
        accessories: &accessories,
        ..scene::stage_at(pmm, shot.frame)
    };
    let frame = Frame {
        width,
        height,
        view: shot
            .camera
            .view_with_offset(shot.view_offset, width, height)
            .with_edge_origin(state_camera(doc).target),
        light,
        background: scene::clear_color(pmm),
        toon: true,
        models: &drawn,
        samples: shot.samples,
        pixel_offset: PIXEL_OFFSET_D3D9,
    };
    assets.with_background(
        doc,
        shot.size,
        shot.picture_viewport,
        time,
        stage,
        |stage| draw(&frame, &stage),
    )
}

impl Assets {
    pub(crate) fn with_background<R>(
        &self,
        doc: &Document,
        size: [u32; 2],
        viewport: Option<[f32; 4]>,
        time: PlaybackState,
        stage: Stage<'_>,
        draw: impl FnOnce(Stage<'_>) -> R,
    ) -> Result<R, String> {
        let pmm = &doc.pmm;
        let movie = self
            .movie
            .as_ref()
            .filter(|_| pmm.avi.enabled == 1)
            .map(|m| m.frame(time))
            .transpose()
            .map_err(|e| format!("{}: {e}", pmm.avi.path.text))?;
        let viewport = viewport.unwrap_or([0.0, 0.0, size[0] as f32, size[1] as f32]);
        let rect = |image: &Image, media: &mds_formats::pmm::Background| {
            PictureQuad::in_viewport(
                image.width,
                image.height,
                media.scale,
                media.offset,
                viewport,
                mds_render::picture::OVERLAY_WIDTH,
            )
            .rect
        };
        Ok(draw(Stage {
            picture: self.picture.as_ref().map(|image| Picture {
                image,
                rect: rect(image, &pmm.picture),
            }),
            movie: movie.as_ref().map(|image| Picture {
                image,
                rect: rect(image, &pmm.avi),
            }),
            ..stage
        }))
    }
}

/// The camera of the PMM camera track at `frame`.
pub fn track_camera(doc: &Document, frame: u32) -> Result<Camera, String> {
    scene::camera_at(&doc.pmm, frame).ok_or_else(|| format!("camera track at frame {frame}"))
}

/// The camera the C++ draws from: the state at app+0x310 that the camera panel edits and a seek
/// or the playback copies from the track (`CopyCameraTerminal`, `src/app/playback_state.cpp`).
/// `cameraPerspective != 0` is the orthographic projection (`src/render/debug_geometry.cpp:550`).
pub fn state_camera(doc: &Document) -> Camera {
    let p = &doc.pmm;
    let s = &p.camera_state;
    Camera {
        target: [s[0], s[1], s[2]],
        rotation: [s[6], s[7], s[8]],
        distance: s[5],
        fov_deg: p.settings.camera_fov,
        orthographic: p.camera_perspective != 0,
    }
}

pub(crate) fn camera_frame(frame: mds_doc::CameraFrame) -> CameraFrame {
    CameraFrame {
        target: frame.target,
        rotation: frame.rotation,
        distance: frame.distance,
        fov_deg: frame.fov_deg,
        orthographic: frame.orthographic,
    }
}
