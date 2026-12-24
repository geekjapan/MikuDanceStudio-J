//! `interop.convert`: `mds-app --interop` as a job, with its options as arguments and what it
//! says on the way as warnings.

use super::super::edit::warning;
use super::super::export::{unwritten, Halt, Later, Made, Output, Plan, Ran, Work, NAMED};
use super::super::grants::Writing;
use super::super::handles::fail;
use super::super::job::Progress;
use super::super::read::{file_fault, has_unregistered, shared};
use super::super::values;
use super::{export, Export, Fail, Op, When};
use crate::file::Pending;
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::error::Code;
use mds_agent::real;
use mds_agent::spec::{
    BakeProject, FrameRange, InteropBake, InteropReduce, ReadPath, ReduceCurve, WritePath,
};
use mds_formats::path::{self, Access};
use mds_formats::pmx::Pmx;
use mds_interop::{misfits, Bake, Excess, Note, Reduction, Request, Scene, Tracks, Watch};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub(super) const OPS: &[Op] = &[export::<InteropConvert>()];

/// What is written between two looks at whether to stop.
const PIECE: usize = 32 << 20;

/// The options of `--interop` and the arguments for them.
const OPTIONS: &[(&str, &str)] = &[
    ("--motion", "motion"),
    ("--model", "model"),
    ("--original", "original"),
    ("--png-depth", "png_depth"),
    ("--scale", "scale"),
    ("--bake", "bake"),
    ("--end", "bake.end"),
    ("--settle-steps", "bake.settle_steps"),
    ("--recording", "bake.recording"),
    ("--frames", "frames"),
    ("--tracks", "tracks"),
    ("--rig", "rig"),
    ("--position-mm", "reduce.tolerance.position_mm"),
    ("--rotation-deg", "reduce.tolerance.rotation_deg"),
    ("--bone-keys", "reduce.max_bone_keys"),
    ("--keep-frames", "reduce.keep_frames"),
    ("--joint-weight", "reduce.joint_weight"),
    ("--joint-mm", "reduce.joint_mm"),
    ("--interpolation", "reduce.interpolation"),
    ("--author", "author"),
    ("--clip", "clip"),
];

args! {
    /// VMD に書く動き。model はボーンと表情
    pub enum InteropTracks {
        "model" => Model,
        "camera" => Camera,
    }
    /// 復元する PMX の骨。fk は IK、付与、物理をなくし、全部の骨を直接動かせるようにする
    pub enum InteropRig {
        "fk" => Fk,
    }
    /// 16 bit の PNG を直す深さ
    pub enum PngDepth {
        8 => Eight,
    }
    /// PMX・VMD と glTF・VRM・BVH を相互に変換する。仕事になるので job で終わりを待つ。場面は変えない
    pub struct InteropConvert {
        /// 元のファイル。拡張子は pmx、vmd、glb、gltf、vrm、bvh
        input: ReadPath,
        /// 書くファイル。形式は拡張子で決まる。同じ名前のファイルがあると断る
        output: WritePath,
        /// 1 MMD 単位の長さ、m。往復では同じ値を渡す
        scale: real!(0.000001, 1000.0) = 0.08,
        /// input の VMD で動かす PMX
        model: Option<ReadPath>,
        /// input の PMX に付ける VMD
        motion: Option<ReadPath>,
        /// input の PMX に付ける、PMM の動きと物理
        bake: Option<InteropBake>,
        /// 書き出す前の PMX か VMD。編集した所だけを差し替える
        original: Option<ReadPath>,
        /// VRM に書く作者名
        author: Option<String>,
        /// 使うアニメーションの番号
        clip: Int<0, 65535> = 0,
        /// VMD に書く範囲。始めが 0 になる
        frames: Option<FrameRange>,
        /// VMD に書く動き。省くと両方
        tracks: Option<InteropTracks>,
        /// ボーンのキーの間引き
        reduce: Option<InteropReduce>,
        /// 復元する PMX の骨。original が要る
        rig: Option<InteropRig>,
        /// 16 bit の PNG を 8 bit に直して、隣に別の名前で書く
        png_depth: Option<PngDepth>,
    }
}

impl Export for InteropConvert {
    const NAME: &'static str = "interop.convert";
    const RETURNS: &'static str = "{job:str, state:running|done, total:int, written?:[WritePath], reused?:[WritePath], stats?:{bones:int, morphs:int, keys:int, frames:int}, warnings:[Warning]}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        shared!(types: WritePath);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let output = PathBuf::from(&self.output.0);
        plan.writing.check(&output).map_err(|mut e| {
            e.at = "output".into();
            e
        })?;
        if output.symlink_metadata().is_ok() {
            let message =
                "同じ名前のファイルがあります。変換では置き換えられないので、別の名前にします";
            return Err(refuse("output", message, &self.output.0));
        }
        if !plan.takes_job() {
            let message = "1 回の export で仕事にできるのは 1 つです。終わってから次を呼びます";
            return Err(fail(Code::BadArgs, "", message));
        }
        self.check()?;
        for (at, file) in self.files() {
            path::open(file).map_err(|e| file_fault(at, file, &e))?;
        }
        self.keeps_pictures(&output)?;
        let mut warnings = Vec::new();
        if self.bakes_scene() {
            if plan.editor.doc.pmm.models.len() != 1 {
                let message = "モデルが 1 体だけの場面でなければ使えません";
                return Err(fail(Code::BadArgs, "bake.project", message));
            }
            if has_unregistered(plan.editor) {
                let message = "キーに登録していない値は入りません";
                warnings.push(warning("UNREGISTERED", message, None));
            }
        }
        let reduction = self.reduction()?;
        Ok(Output {
            files: vec![output],
            overwrite: false,
            project: None,
            make: Box::new(move |plan| {
                let writing = plan.writing.clone();
                let request = self.request(plan, reduction)?;
                let work = Work::Later(Later {
                    total: 100,
                    keeps: false,
                    list: "written",
                    run: Box::new(move |pending, progress| {
                        convert(&request, &writing, pending, progress)
                    }),
                });
                let result = json!({ "warnings": warnings });
                Ok(Made {
                    work,
                    result,
                    after: None,
                })
            }),
        })
    }
}

fn refuse(at: &str, message: &str, got: &str) -> Fail {
    let mut e = fail(Code::BadArgs, at, message);
    *e = e.got(&json!(got));
    e
}

fn extension(path: &str) -> String {
    let extension = Path::new(path).extension().unwrap_or_default();
    extension.to_string_lossy().to_lowercase()
}

impl InteropConvert {
    fn bakes_scene(&self) -> bool {
        let bake = self.bake.as_ref();
        bake.is_some_and(|bake| matches!(bake.project, BakeProject::Current))
    }

    /// The files that it reads, with the names of their arguments.
    fn files(&self) -> Vec<(&'static str, &Path)> {
        fn named<'a>(
            at: &'static str,
            file: &'a Option<ReadPath>,
        ) -> Option<(&'static str, &'a Path)> {
            Some((at, Path::new(&file.as_ref()?.0)))
        }
        let mut files = vec![("input", Path::new(&self.input.0))];
        files.extend(named("model", &self.model));
        files.extend(named("motion", &self.motion));
        files.extend(named("original", &self.original));
        if let Some(bake) = &self.bake {
            if let BakeProject::File(file) = &bake.project {
                files.push(("bake.project", Path::new(&file.0)));
            }
            files.extend(named("bake.recording", &bake.recording));
        }
        files
    }

    /// Whether the arguments go with the two formats and with each other.
    fn check(&self) -> Result<(), Fail> {
        let [from, to] = [&self.input.0, &self.output.0].map(|path| extension(path));
        if from == "pmd" {
            let message = "PMD は変換できません。PMX にしてから渡します";
            let mut e = refuse("input", message, &self.input.0);
            e.code = Code::UnsupportedFile;
            return Err(e);
        }
        let targets: &[&str] = match &*from {
            "pmx" => &["glb", "gltf", "vrm", "bvh", "pmx"],
            "vmd" => &["glb", "gltf", "bvh"],
            "glb" | "gltf" | "vrm" => &["pmx", "vmd"],
            "bvh" => &["vmd"],
            _ => {
                let message = "変換できるのは pmx、vmd、glb、gltf、vrm、bvh です";
                return Err(refuse("input", message, &self.input.0));
            }
        };
        if !targets.contains(&&*to) {
            let message = format!("{from} から変換できるのは {} です", targets.join("、"));
            return Err(refuse("output", &message, &self.output.0));
        }

        let reduce = self.reduce.as_ref();
        let tolerance = reduce.is_some_and(|r| r.tolerance.is_some());
        let camera = self.tracks == Some(InteropTracks::Camera);
        let given = [
            ("--motion", self.motion.is_some()),
            ("--model", self.model.is_some()),
            ("--original", self.original.is_some()),
            ("--png-depth", self.png_depth.is_some()),
            ("--bake", self.bake.is_some()),
            ("--frames", self.frames.is_some()),
            ("--tracks", self.tracks.is_some()),
            ("--rig", self.rig.is_some()),
            ("--position-mm", tolerance),
            (
                "--bone-keys",
                reduce.is_some_and(|r| r.max_bone_keys.is_some()),
            ),
            ("--author", self.author.is_some()),
            ("--clip", self.clip != 0),
        ];
        let value = |option| match option {
            "--png-depth" => "8",
            "--rig" => "fk",
            "--tracks" if camera => "camera",
            _ => "",
        };
        let given = given.into_iter().filter(|(_, is)| *is);
        let given: Vec<_> = given.map(|(option, _)| option).collect();
        let options: HashMap<_, _> = given.iter().map(|o| (*o, value(o))).collect();
        let (input, output) = (Path::new(&self.input.0), Path::new(&self.output.0));
        let wrong = misfits(input, output, &options);
        if let Some(option) = given.iter().find(|option| wrong.contains(option)) {
            let at = OPTIONS.iter().find(|(o, _)| o == option).unwrap().1;
            let message = format!("{from} から {to} への変換か、ほかの引数とは一緒に使えません");
            return Err(fail(Code::BadArgs, at, &message));
        }

        let fault = |at, message| Err(fail(Code::BadArgs, at, message));
        if (&*from, &*to) == ("pmx", "pmx") {
            if self.png_depth.is_none() {
                return fault("png_depth", "pmx から pmx への変換は png_depth:8 だけです");
            }
            if self.scale != 0.08 {
                return fault("scale", "pmx から pmx への変換では使えません");
            }
        }
        if from == "vmd" && self.model.is_none() {
            return fault("model", "VMD の変換には、動かす PMX が要ります");
        }
        if to == "vrm" && self.author.as_ref().is_none_or(|a| a.trim().is_empty()) {
            return fault("author", "VRM には作者名が要ります");
        }
        if self.motion.is_some() && self.bake.is_some() {
            return fault("bake", "motion と同時に渡せません");
        }
        if camera && tolerance {
            return fault("reduce", "カメラだけを書くときは渡せません");
        }
        Ok(())
    }

    /// A PMX names its pictures from its folder, so that one with pictures stays there.
    fn keeps_pictures(&self, output: &Path) -> Result<(), Fail> {
        if extension(&self.output.0) != "pmx" {
            return Ok(());
        }
        let (at, source) = match &self.original {
            Some(original) => ("original", Path::new(&original.0)),
            None if extension(&self.input.0) == "pmx" => ("input", Path::new(&self.input.0)),
            None => return Ok(()),
        };
        let folder = |file: &Path| file.parent().and_then(|dir| dir.canonicalize().ok());
        if folder(source) == folder(output) {
            return Ok(());
        }
        let data = path::read(source).map_err(|e| file_fault(at, source, &e))?;
        // What cannot be read fails in the conversion, which says why.
        if Pmx::read(&data).is_ok_and(|model| at == "original" && model.textures.is_empty()) {
            return Ok(());
        }
        let message = format!("テクスチャが見つからなくなるので、{at} と同じフォルダーに書きます");
        Err(refuse("output", &message, &self.output.0))
    }

    fn reduction(&self) -> Result<Reduction, Fail> {
        let Some(reduce) = &self.reduce else {
            return Ok(Reduction::default());
        };
        let budget = reduce.max_bone_keys.map(|n| n as usize);
        let tolerance = reduce.tolerance.as_ref();
        let tolerance = tolerance.map(|t| (t.position_mm, t.rotation_deg));
        let reduction = Reduction::new(tolerance, budget, self.scale).and_then(|mut reduction| {
            if budget.is_some() && tolerance.is_some() {
                reduction.refine(
                    reduce.joint_mm,
                    reduce.joint_weight,
                    reduce.keep_frames.as_ref().map(range),
                    reduce.interpolation == ReduceCurve::Bezier,
                    self.scale,
                )?;
            }
            Ok(reduction)
        });
        reduction.map_err(|e| {
            let mut fault = fail(Code::BadArgs, "reduce", "この誤差は使えません");
            fault.detail = Some(e.to_string());
            fault
        })
    }

    fn request(self, plan: &Plan, reduction: Reduction) -> Result<Request, Fail> {
        let file = |path: ReadPath| PathBuf::from(path.0);
        let bake = self.bake.map(|bake| {
            let scene = match bake.project {
                BakeProject::File(path) => Scene::File(file(path)),
                BakeProject::Current => Scene::Bytes(plan.editor.doc.save().map_err(|e| {
                    let mut fault = fail(Code::Internal, "bake.project", "場面を渡せません");
                    fault.detail = Some(e.to_string());
                    fault
                })?),
            };
            Ok::<_, Fail>(Bake {
                scene,
                end: bake.end as u32,
                settle: bake.settle_steps as u32,
                recording: bake.recording.map(file),
            })
        });
        Ok(Request {
            input: file(self.input),
            output: self.output.0.into(),
            scale: self.scale,
            model: self.model.map(file),
            motion: self.motion.map(file),
            bake: bake.transpose()?,
            original: self.original.map(file),
            author: self.author,
            clip: self.clip as usize,
            frames: self.frames.as_ref().map(range),
            tracks: self.tracks.map(|tracks| match tracks {
                InteropTracks::Model => Tracks::Model,
                InteropTracks::Camera => Tracks::Camera,
            }),
            reduction,
            fk: self.rig.is_some(),
            png8: self.png_depth.is_some(),
        })
    }
}

fn range(frames: &FrameRange) -> (u32, u32) {
    (frames.from as u32, frames.to as u32)
}

/// Hands what the conversion says to the job.
struct Listener {
    progress: Progress,
    notes: RefCell<Vec<Note>>,
}

impl Watch for Listener {
    fn note(&self, note: Note) {
        self.notes.borrow_mut().push(note);
    }

    fn step(&self, percent: u32) -> bool {
        self.progress.tell(percent).is_some()
    }
}

fn convert(
    request: &Request,
    writing: &Writing,
    mut pending: Pending,
    progress: &Progress,
) -> Result<Ran, Halt> {
    let listener = Rc::new(Listener {
        progress: progress.clone(),
        notes: RefCell::default(),
    });
    let made = mds_interop::convert(request, listener.clone());
    if progress.stop().is_some() {
        return Err(Halt::Stopped);
    }
    let made = made.map_err(|e| {
        let refused = Access::current().take_refused();
        if let Some(refused) = refused.first() {
            let error = io::Error::other(refused.reason);
            return file_fault("", &refused.path, &error);
        }
        let (code, message) = match () {
            _ if e.chain().any(|e| e.is::<Excess>()) => (Code::Limit, "大きすぎて変換できません"),
            _ if e.chain().any(|e| e.is::<io::Error>()) => {
                (Code::File, "変換に使うファイルを読めません")
            }
            _ => (Code::UnsupportedFile, "この内容は変換できません"),
        };
        let mut fault = fail(code, "", message);
        fault.detail = Some(in_arguments(format!("{e:#}")));
        fault
    })?;
    for (path, bytes) in made.files {
        // The pictures of a model come beside it, and their names from their contents.
        let index = match path == request.output {
            true => 0,
            false => {
                writing.check(&path)?;
                pending.add(path)
            }
        };
        let mut file = pending.open(index).map_err(|e| unwritten(e.to_string()))?;
        for piece in bytes.chunks(PIECE) {
            let written = file.write_all(piece).and_then(|()| file.sync_data());
            written.map_err(|e| unwritten(e.to_string()))?;
            if progress.stop().is_some() {
                return Err(Halt::Stopped);
            }
        }
    }
    progress.tell(100);
    let counts = made.counts;
    let mut warnings = warnings(&listener.notes.borrow());
    let mut told = json!({ "stats": {
        "bones": counts.bones,
        "morphs": counts.morphs,
        "keys": counts.keys,
        "frames": counts.frames,
    }});
    // The model needs them too, and they are not among what is written.
    let all = made.reused.len();
    if all > 0 {
        let reused = made.reused.iter().take(NAMED);
        told["reused"] = reused.map(|p| values::path(p)).collect();
    }
    if all > NAMED {
        let message = format!("reused は全部で {all} 件です。先頭の {NAMED} 件です");
        warnings.push(warning("TRUNCATED", &message, Some("reused".into())));
    }
    Ok(Ran {
        pending,
        partial: false,
        warnings,
        told,
    })
}

/// `text` with the arguments in place of the options that it names.
fn in_arguments(mut text: String) -> String {
    for (option, argument) in OPTIONS {
        text = text.replace(option, argument);
    }
    text
}

/// What the file does not have or has otherwise. Notes of one kind become one warning.
fn warnings(notes: &[Note]) -> Vec<Value> {
    let mut told: Vec<(&str, String, Vec<String>)> = Vec::new();
    for note in notes {
        let Some((code, message, name)) = lost(note) else {
            continue;
        };
        match told.iter_mut().find(|t| (t.0, &t.1) == (code, &message)) {
            Some((_, _, names)) => names.extend(name),
            None => told.push((code, message, name.into_iter().collect())),
        }
    }
    let told = told.into_iter().map(|(code, message, names)| {
        let mut told = warning(code, &message, None);
        if !names.is_empty() {
            let mut detail = names[..names.len().min(NAMED)].join("、");
            if names.len() > NAMED {
                detail += &format!(" など {} 件", names.len());
            }
            told["detail"] = detail.into();
        }
        told
    });
    told.collect()
}

/// The code, the message and what comes from the files. `None` for what the counts tell.
fn lost(note: &Note) -> Option<(&'static str, String, Option<String>)> {
    let plain = |code, message: &str| Some((code, message.to_owned(), None));
    let named = |code, message: &str, name: &str| {
        let name = name.chars().take(400).collect();
        Some((code, message.to_owned(), Some(name)))
    };
    match note {
        Note::UnknownBone(name) => named(
            "UNKNOWN_BONES",
            "モデルにないボーンの動きは入りません",
            name,
        ),
        Note::UnknownMorph(name) => named(
            "UNKNOWN_MORPHS",
            "モデルにないか、頂点モーフではない表情の動きは入りません",
            name,
        ),
        Note::LightShadowIkLost => plain("TRACKS_LOST", "照明、影、IK の切替は入りません"),
        Note::CameraLost(_) => plain(
            "CAMERA_LOST",
            "この形式にカメラは入りません。glb か gltf には入ります",
        ),
        Note::CameraLeftOut(why) => named(
            "CAMERA_LOST",
            "PMM のカメラを変換できないので、入れませんでした",
            why,
        ),
        Note::CameraResampled => plain(
            "CAMERA_RESAMPLED",
            "変わった区間のカメラは毎フレームのキーになり、視野角は整数の度に丸めました",
        ),
        Note::CameraInExtras => plain(
            "CAMERA_IN_EXTRAS",
            "カメラの視野角の動きと距離は extras に入れました。ほかのソフトでは最初の視野角のままになることがあります",
        ),
        Note::MaterialsSimplified => plain(
            "MODEL_SIMPLIFIED",
            "材質は近似です。IK、付与親、物理の設定は入りません。動きに入れるには bake を使います",
        ),
        Note::OtherMorphsLost(n) => plain(
            "MORPHS_LOST",
            &format!("頂点モーフではないモーフ {n} 個は入りません"),
        ),
        Note::SdefStored(n) => plain(
            "SDEF",
            &format!("SDEF の {n} 頂点は追加の属性に入れました。ほかのソフトでは曲げ方が変わります"),
        ),
        Note::QdefApproximated(n) => plain(
            "QDEF",
            &format!("QDEF の {n} 頂点は、ふつうのウェイトで近似しました"),
        ),
        Note::WeightsMerged(n) => plain(
            "WEIGHTS",
            &format!("{n} 頂点で、同じボーンのウェイトを合わせました"),
        ),
        Note::WeightSumsStored(n) => plain(
            "WEIGHTS",
            &format!("{n} 頂点で、ウェイトの合計を 1 にし、元の合計を追加の属性に入れました"),
        ),
        Note::ProfileRemoved(name) => named(
            "PROFILE_REMOVED",
            "埋め込んだ PNG から、標準の sRGB のプロファイルを除きました",
            name,
        ),
        Note::PngReduced { name, .. } => named(
            "PNG_REDUCED",
            "16 bit の PNG を、8 bit に直した別の名前の画像に替えました。元の画像は残っています",
            name,
        ),
        Note::BvhWritten => plain(
            "BVH",
            "BVH に入るのは 30 fps のボーンの動きだけです。表情、IK の設定、補間曲線は入りません",
        ),
        Note::BvhRead => plain(
            "BVH",
            "BVH は、名前と初期姿勢がモデルと同じものとして読みました",
        ),
        Note::VrmWritten => plain(
            "VRM",
            "VRM に入るのは基本の骨だけです。T ポーズへの補正、揺れもの、表情の設定はしません。元のモデルの利用条件を確かめてください",
        ),
        Note::VrmRead => plain(
            "VRM",
            "VRM の許諾、揺れもの、表情の設定は PMX に入りません",
        ),
        Note::ClipChosen(clip) => plain(
            "CLIP",
            &format!("アニメーションが複数あります。{clip} 番を使いました"),
        ),
        Note::NodeSkipped(id) => named(
            "NODES_SKIPPED",
            "ボーンではないノードの動きは入りません",
            &id.to_string(),
        ),
        Note::SdefMismatched(n) => plain(
            "SDEF",
            &format!("ウェイトかボーンが変わった {n} 頂点は、SDEF に戻していません"),
        ),
        Note::LooseVertices(n) => plain(
            "LOOSE_VERTICES",
            &format!("どの面にもない {n} 頂点は、元の位置のままです"),
        ),
        Note::PositionsOnly(n) => plain(
            "POSITIONS_ONLY",
            &format!("元の PMX から変えたのは {n} 頂点の位置だけです。法線、UV、材質、モーフの編集は入りません"),
        ),
        Note::NewModel { .. } => plain(
            "NEW_MODEL",
            "新しい PMX です。元の IK、物理、特殊な材質は戻りません。元の PMX があれば original で渡します",
        ),
        Note::FkRig => plain(
            "FK_RIG",
            "全部のボーンを表示し、IK、付与、軸の制限、物理をなくしました",
        ),
        Note::NoSourceHash => plain(
            "SOURCE_UNKNOWN",
            "original から書き出したものかを確かめられないので、名前で合わせました",
        ),
        Note::TargetNameLost => plain(
            "NAME_LOST",
            "モデル名が VMD に入らないので、空にしました",
        ),
        Note::Recorded => plain(
            "RECORDED",
            "ボーンと表情は記録のとおりです。PMM のモデルのキーと物理は使っていません",
        ),
        Note::RepeatedPhysics { count, examples, .. } => named(
            "RECORD_SUSPECT",
            &format!("記録の {count} フレームで、物理のボーンが前のフレームのままかもしれません"),
            &examples.iter().map(usize::to_string).collect::<Vec<_>>().join("、"),
        ),
        Note::RestWeights => plain(
            "REDUCED_ROUGHLY",
            "キーが多いので、頂点への影響を初期姿勢で見積もって間引きました",
        ),
        Note::WithinTolerance { .. }
        | Note::ByInfluence { .. }
        | Note::Chosen { .. }
        | Note::Pinned(_)
        | Note::Bezier(_)
        | Note::Updated { .. } => None,
    }
}
