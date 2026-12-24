//! 変換の依頼と実行。ファイルは書かず、書く内容を返す。
use super::*;
use import::Contents;

pub struct Request {
    /// 形式は拡張子で決まる。
    pub input: PathBuf,
    pub output: PathBuf,
    /// 1 MMD 単位あたりの m。
    pub scale: f32,
    /// VMD を動かす PMX。
    pub model: Option<PathBuf>,
    /// PMX を動かす VMD。
    pub motion: Option<PathBuf>,
    pub bake: Option<Bake>,
    /// 編集する前の PMX か VMD。
    pub original: Option<PathBuf>,
    pub author: Option<String>,
    pub clip: usize,
    /// 両端を含む。
    pub frames: Option<(u32, u32)>,
    pub tracks: Option<Tracks>,
    pub reduction: Reduction,
    /// 全ボーンを直接動かす PMX にする。
    pub fk: bool,
    pub png8: bool,
}

pub struct Bake {
    pub scene: Scene,
    pub end: u32,
    pub settle: u32,
    /// `.timed`。隣に `.names` が要る。
    pub recording: Option<PathBuf>,
}

pub enum Scene {
    File(PathBuf),
    /// PMM の内容。
    Bytes(Vec<u8>),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tracks {
    Model,
    Camera,
}

/// ボーンのキーの間引き。
#[derive(Default)]
pub struct Reduction {
    pub(super) tolerance: Option<reduce::Tolerance>,
    pub(super) budget: Option<usize>,
    pub(super) joint_weight: f32,
}

impl Reduction {
    /// `scale` は [`Request::scale`] と同じ値。
    pub fn new(tolerance: Option<(f32, f32)>, budget: Option<usize>, scale: f32) -> Result<Self> {
        let tolerance = tolerance
            .map(|(mm, degrees)| reduce::Tolerance::new(mm, degrees, scale))
            .transpose()?;
        Ok(Reduction {
            tolerance,
            budget,
            joint_weight: 0.,
        })
    }

    /// 許容差とキー数の両方があるときの細かい指定。
    pub fn refine(
        &mut self,
        joint_mm: Option<f32>,
        joint_weight: f32,
        kept: Option<(u32, u32)>,
        bezier: bool,
        scale: f32,
    ) -> Result<()> {
        let mut tolerance = self.tolerance.context("許容差が必要です")?;
        if let Some(mm) = joint_mm {
            tolerance = tolerance.with_joints(mm, scale)?;
        }
        if let Some((first, last)) = kept {
            tolerance = tolerance.keep(first, last)?;
        }
        tolerance.bezier = bezier;
        self.tolerance = Some(tolerance);
        self.joint_weight = joint_weight;
        Ok(())
    }
}

/// 書く順のファイル。
pub type Files = Vec<(PathBuf, Vec<u8>)>;

pub struct Converted {
    /// 最後が [`Request::output`]。その前は隣に置く画像。
    pub files: Files,
    /// 同じ内容で隣に既にあったので、`files` に入れなかった画像。
    pub reused: Vec<PathBuf>,
    pub counts: Counts,
}

/// 書いたもの。`frames` は先頭から最後のキーまで。
#[derive(Debug, Default, PartialEq)]
pub struct Counts {
    pub bones: usize,
    pub morphs: usize,
    pub keys: usize,
    pub frames: usize,
}

impl Counts {
    fn of(model: &Pmx, motion: &Motion) -> Counts {
        let bones = motion.bones.values().map(|a| (a.len(), a.last()));
        let bones = bones.map(|(n, last)| (n, last.map(|k| k.0)));
        let morphs = motion.morphs.values().map(|a| (a.len(), a.last()));
        let morphs = morphs.map(|(n, last)| (n, last.map(|k| k.0)));
        let (keys, frames) = bones
            .chain(morphs)
            .fold((0, 0), |(keys, frames), (n, last)| {
                (keys + n, frames.max(last.map_or(0, |f| f as usize + 1)))
            });
        Counts {
            bones: model.bones.len(),
            morphs: model.morphs.len(),
            keys: keys + motion.camera.len(),
            frames: frames.max(motion.camera.len()),
        }
    }

    fn of_vmd(v: &Vmd) -> Counts {
        let bones: HashSet<_> = v.bones.iter().map(|k| &k.name.text).collect();
        let morphs: HashSet<_> = v.morphs.iter().map(|k| &k.name.text).collect();
        let cameras = v.cameras.as_deref().unwrap_or_default();
        let frames = v.bones.iter().map(|k| k.frame);
        let frames = frames.chain(v.morphs.iter().map(|k| k.frame));
        let frames = frames.chain(cameras.iter().map(|k| k.frame));
        Counts {
            bones: bones.len(),
            morphs: morphs.len(),
            keys: v.bones.len() + v.morphs.len() + cameras.len(),
            frames: frames.max().map_or(0, |f| f as usize + 1),
        }
    }
}

/// `request` を変換する。知らせは `watch` に届く。
pub fn convert(request: &Request, watch: Rc<dyn Watch>) -> Result<Converted> {
    watch::enter(watch, || {
        let data = load(&request.input)?;
        let mut made = perform(request, data, Late::default())?;
        if suffix(&request.output) == "vmd" {
            let (_, bytes) = made.files.last().context("出力がありません")?;
            made.counts = Counts::of_vmd(&Vmd::read(bytes)?);
        }
        Ok(made)
    })
}

/// CLI の値の誤り。その値を使う所まで進み、それまでの知らせを出してから伝える。
#[derive(Default)]
pub(super) struct Late {
    pub bake: Option<anyhow::Error>,
    pub clip: Option<anyhow::Error>,
    pub frames: Option<anyhow::Error>,
    pub tracks: Option<anyhow::Error>,
}

fn pass(fault: Option<anyhow::Error>) -> Result<()> {
    fault.map_or(Ok(()), Err)
}

/// 形式とほかのオプションに合わないオプション。`options` は CLI の名前と値。
pub fn misfits<'a>(input: &Path, output: &Path, options: &HashMap<&'a str, &str>) -> Vec<&'a str> {
    let (a, b) = (suffix(input), suffix(output));
    let get = |k: &str| options.get(k).copied();
    let wrong = options.keys().filter(|&&key| !match key {
        "--motion" => a == "pmx" && b != "vrm",
        "--model" => a == "vmd",
        "--original" => b == "vmd" || b == "pmx",
        "--png-depth" => b == "pmx" && get(key) == Some("8"),
        "--author" => b == "vrm",
        "--bake" => a == "pmx" && b != "vrm",
        "--end" | "--settle-steps" | "--recording" => get("--bake").is_some(),
        "--clip" => a != "bvh" && b == "vmd",
        "--rig" => b == "pmx" && get("--original").is_some() && get("--rig") == Some("fk"),
        "--bone-keys" | "--keep-frames" => {
            matches!(a.as_str(), "glb" | "gltf" | "vrm")
                && b == "vmd"
                && get("--original").is_none()
                && get("--tracks") != Some("camera")
        }
        "--frames" | "--tracks" | "--position-mm" | "--rotation-deg" => {
            b == "vmd" && get("--original").is_none()
        }
        _ => true,
    });
    wrong.copied().collect()
}

fn read_pmx(bytes: &[u8]) -> Result<Pmx> {
    let m = Pmx::read(bytes)?;
    verify(&m)?;
    Ok(m)
}

fn write_vmd(
    request: &Request,
    mut motion: Motion,
    skin: Option<&Pmx>,
    late: Late,
) -> Result<Vec<u8>> {
    let Reduction {
        tolerance, budget, ..
    } = request.reduction;
    pass(late.frames)?;
    if let Some((first, last)) = request.frames {
        motion.trim(first, last)?;
    }
    pass(late.tracks)?;
    match request.tracks {
        Some(Tracks::Camera) => {
            ensure!(
                tolerance.is_none(),
                "カメラのみの出力にはボーンの許容差を指定できません"
            );
            ensure!(!motion.camera.is_empty(), "カメラのトラックがありません");
            motion.bones.clear();
            motion.morphs.clear();
        }
        Some(Tracks::Model) => {
            ensure!(
                !motion.bones.is_empty() || !motion.morphs.is_empty(),
                "モデルのトラックがありません"
            );
            motion.camera.clear();
            motion.camera_controls = None;
        }
        None => {}
    }
    if let Some(n) = budget {
        let model = skin.context("スキンが必要です")?;
        let curves = if let Some(tolerance) = tolerance {
            let weight = request.reduction.joint_weight;
            reduce::constrained::fit(&mut motion, model, n, tolerance, weight)?
        } else {
            reduce::fit(&mut motion, model, n)?;
            Default::default()
        };
        return motion::encode_reduced(motion, curves);
    }
    to_vmd(motion, request.original.as_deref(), tolerance)
}

/// `data` は入力の内容。
pub(super) fn perform(request: &Request, mut data: Vec<u8>, mut late: Late) -> Result<Converted> {
    let (src, dst) = (request.input.as_path(), request.output.as_path());
    let (a, b) = (suffix(src), suffix(dst));
    part(10)?;
    if a == "gltf" {
        data = container::pack(src, &data)?;
    }
    let mut files = Files::new();
    let mut reused = Vec::new();
    let mut counts = Counts::default();
    let out = match (a.as_str(), b.as_str()) {
        ("pmx", "pmx") => {
            ensure!(
                directory(src).canonicalize()? == directory(dst).canonicalize()?,
                "相対テクスチャ維持のため元PMXと同じフォルダに保存してください"
            );
            let model = read_pmx(&data)?;
            counts = Counts::of(&model, &Motion::default());
            let out;
            (out, files, reused) = texture::pmx(model, dst, None, true)?;
            out
        }
        ("pmx" | "vmd", "glb" | "gltf" | "vrm" | "bvh") => {
            let model = if a == "pmx" {
                src
            } else {
                request
                    .model
                    .as_deref()
                    .context("VMDには --model が必要です")?
            };
            let m = if a == "pmx" {
                read_pmx(&data)?
            } else {
                read_pmx(&load(model)?)?
            };
            let v = if a == "vmd" {
                Some(Vmd::read(&data)?)
            } else {
                let motion = request.motion.as_deref();
                motion
                    .map(|p| -> Result<_> { Ok(Vmd::read(&load(p)?)?) })
                    .transpose()?
            };
            part(70)?;
            let mut motion = if let Some(bake) = &request.bake {
                ensure!(v.is_none(), "--bake と VMD は同時指定できません");
                pass(late.bake)?;
                motion::bake(&m, bake, b != "bvh")?
            } else if let Some(v) = &v {
                from_vmd(&m, v)?
            } else {
                Motion::default()
            };
            if let Some(v) = v {
                if matches!(b.as_str(), "glb" | "gltf") {
                    motion.camera = camera::sample(&v)?;
                    motion.camera_controls = camera::controls(&v)?;
                } else if v.cameras.as_ref().is_some_and(|x| !x.is_empty()) {
                    ensure!(
                        !motion.bones.is_empty() || !motion.morphs.is_empty(),
                        "カメラの交換には GLB または glTF が必要です"
                    );
                    tell(Note::CameraLost(b.clone()));
                }
                motion.source = Some(fingerprint(&v.write()?)?);
            }
            counts = Counts::of(&m, &motion);
            part(95)?;
            if b == "bvh" {
                bvh::encode(&m, &motion, request.scale)?
            } else {
                let author = if b == "vrm" {
                    ensure!(
                        motion.bones.is_empty() && motion.morphs.is_empty(),
                        "VRM はモデル専用です"
                    );
                    let author = request.author.as_deref();
                    Some(author.context("VRMには --author が必要です")?)
                } else {
                    None
                };
                export::encode(&m, &motion, directory(model), request.scale, author)?
            }
        }
        ("glb" | "gltf" | "vrm", "pmx" | "vmd") => {
            pass(late.clip.take())?;
            part(40)?;
            let (model, motion, extras) = import::decode(
                &data,
                request.scale,
                request.clip,
                if b == "pmx" {
                    Contents::Geometry
                } else if request.reduction.budget.is_some() {
                    Contents::SkinnedAnimation
                } else {
                    Contents::Animation
                },
                a == "vrm",
            )?;
            part(95)?;
            if b == "pmx" {
                let (model, images) = if let Some(path) = &request.original {
                    let original = read_pmx(&load(path)?)?;
                    ensure!(
                        original.textures.is_empty()
                            || directory(path).canonicalize()? == directory(dst).canonicalize()?,
                        "相対テクスチャ維持のため元PMXと同じフォルダに保存してください"
                    );
                    let mut restored =
                        import::restore(original, &model, motion.source, &extras.source_ids)?;
                    if request.fk {
                        import::replay_rig(&mut restored)?;
                    }
                    (restored, None)
                } else {
                    let sdef = model.vertices.iter().filter(|v| v.weight_kind == 3).count();
                    tell(Note::NewModel { sdef });
                    (model, Some(extras.images))
                };
                counts = Counts::of(&model, &Motion::default());
                let out;
                (out, files, reused) = texture::pmx(model, dst, images, request.png8)?;
                out
            } else {
                write_vmd(request, motion, Some(&model), late)?
            }
        }
        ("bvh", "vmd") => {
            part(50)?;
            let motion = bvh::decode(std::str::from_utf8(&data)?, request.scale)?;
            part(95)?;
            write_vmd(request, motion, None, late)?
        }
        _ => bail!("{HELP}"),
    };
    part(99)?;
    let out = if b == "gltf" {
        container::unpack(&out)?
    } else {
        out
    };
    files.push((dst.into(), out));
    check()?;
    Ok(Converted {
        files,
        reused,
        counts,
    })
}
