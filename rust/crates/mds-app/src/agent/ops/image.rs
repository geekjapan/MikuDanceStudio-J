//! `render.size` and `image.save`.

use super::super::edit::warning;
use super::super::export::{unwritten, Later, Made, Output, Plan, Ran, Work};
use super::super::handles::fail;
use super::super::open::missing_files;
use super::super::read::{gpu, has_unregistered, name_blocked, shared};
use super::super::render::{camera_value, no_gpu, unseen_warning, Film, Physics, Take, Undrawn};
use super::super::values;
use super::{export, step, Draft, Export, Fail, Op, Step};
use crate::editor::Editor;
use crate::file::Pending;
use mds_agent::args;
use mds_agent::args::{Check, Int, Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{Frame, RenderPhysics, ShotCamera, WritePath};
use mds_doc::retarget::Edit;
use mds_doc::Command;
use mds_render::still;
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

pub(super) const OPS: &[Op] = &[step::<RenderSize>(), export::<ImageSave>()];

/// The longest side of a picture that is written.
pub(super) const SIDE: u32 = 8192;

const PHYSICS_NEEDS_FRAME: Rule = Rule::Check(Check {
    schema: r#"{"dependentRequired":{"physics":["frame"],"from":["frame"]}}"#,
    holds: |v| v.get("frame").is_some() || v.get("physics").or(v.get("from")).is_none(),
    message:
        "physics と from は frame と一緒に渡します。frame を省くと、今の姿勢をそのまま描きます",
});

args! {
    /// 出力画面の幅と高さを変える
    pub struct RenderSize where [Rule::AnyOf(&["width", "height"])] {
        /// 幅、画素
        width: Option<Int<1, 65535>>,
        /// 高さ、画素
        height: Option<Int<1, 65535>>,
    }
    /// 幅と高さ、画素
    pub type Size = [Int<1, 8192>; 2];
    /// 1 フレームを画像ファイルに書く。元の場面は変えない。標準描画の PNG は背景が透明、MME の PNG は描画先のアルファを保持する
    pub struct ImageSave where [PHYSICS_NEEDS_FRAME] {
        /// 書くファイル。拡張子は bmp、jpg、png、dds、dib、pfm、hdr
        path: WritePath,
        /// 描くフレーム。省くと、今の姿勢を未登録の値も含めてそのまま描く
        frame: Option<Frame>,
        /// 画像の大きさ。省くと render.size
        size: Option<Size>,
        /// 撮るカメラ。live は画面の視点と照明
        camera: ShotCamera = "track",
        /// エフェクトを使う
        effects: bool = true,
        /// 物理。frame と一緒に渡す
        physics: RenderPhysics = "from_start",
        /// 物理と効果を計算し始めるフレーム
        from: Frame = 0,
        /// 見つからない素材があっても書く
        allow_missing: bool = false,
        /// 同じ名前のファイルを置き換えてよい
        overwrite: bool = false,
    }
}

impl Step for RenderSize {
    const NAME: &'static str = "render.size";
    const RETURNS: &'static str = "{changed:bool, render_size:[int,int]}";

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let s = &draft.tx.doc().pmm.settings;
        let size = [
            self.width.map_or(s.render_width, |v| v as i32),
            self.height.map_or(s.render_height, |v| v as i32),
        ];
        let limit = draft.beside.gpu().map(|gpu| gpu.max_texture_size);
        for (name, given, side) in [
            ("width", self.width, size[0]),
            ("height", self.height, size[1]),
        ] {
            let Some(limit) = limit.filter(|limit| given.is_some() && side as u32 > *limit) else {
                continue;
            };
            let message = format!("この GPU で描ける大きさは {limit} 画素までです");
            let mut e = fail(Code::Limit, name, &message);
            *e = e.got(&json!(side));
            return Err(e);
        }
        let [width, height] = size;
        let edit = Edit::new(Command::SetRenderSize { width, height });
        let edit = edit.map_err(|e| fail(Code::BadArgs, "", &e.to_string()))?;
        let done = draft.tx.apply(edit);
        done.map_err(|e| fail(Code::BadArgs, "", &e))?;
        if size.iter().any(|&side| side as u32 > SIDE) {
            let message =
                format!("書き出せるのは 1 辺 {SIDE} 画素までです。image.save では size を渡します");
            draft.warn("TOO_LARGE", &message, None);
        }
        Ok(json!({ "render_size": size }))
    }
}

impl Export for ImageSave {
    const NAME: &'static str = "image.save";
    const RETURNS: &'static str = "{written:[WritePath], format:bmp|jpg|png|dds|dib|pfm|hdr, size:[int,int], frame:Frame, camera:str, physics:live|from_start|preroll|settled|none, effects:bool, missing_files:[str], warnings:[Warning], job?:str, state?:running|done, total?:int}";
    fn outputs(types: &mut Types) {
        shared!(types: WritePath Frame);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let refuse = |code, at, message: &str, got: &Value| {
            let mut e = fail(code, at, message);
            *e = e.got(got);
            Err(e)
        };
        let path = Path::new(&self.path.0);
        let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase());
        let format = still::EXTENSIONS
            .iter()
            .find(|e| Some(**e) == extension.as_deref());
        let Some(&format) = format else {
            let formats = still::EXTENSIONS.join("、");
            let message = format!("拡張子は {formats} のどれかにします");
            return refuse(Code::BadArgs, "path", &message, &values::path(path));
        };
        plan.writing.check(path)?;
        let size = match self.size {
            Some(size) => size.map(|side| side as u32),
            None => plan.editor.output_size(),
        };
        if size.iter().any(|&side| side > SIDE) {
            let message = format!("書き出せるのは 1 辺 {SIDE} 画素までです。size を渡します");
            return refuse(Code::Limit, "size", &message, &json!(size));
        }
        let now = plan.editor.current_frame();
        let frame = self.frame.map_or(now, |frame| frame as u32);
        let from = self.from as u32;
        if self.frame.is_some() && from > frame {
            let message = format!("from は frame（{frame}）以下にします");
            return refuse(Code::BadArgs, "from", &message, &json!(from));
        }
        let missing = missing(plan, self.allow_missing)?;
        gpu(plan.gpu).ok_or_else(no_gpu)?;
        let files = vec![path.to_owned()];
        let overwrite = self.overwrite;
        Ok(Output {
            files,
            overwrite,
            project: None,
            make: Box::new(move |plan| self.draw(plan, format, size, frame, missing)),
        })
    }
}

/// The names of the files of the scene that are not there, if it may be drawn without them.
pub(super) fn missing(plan: &Plan, allowed: bool) -> Result<Vec<Value>, Fail> {
    let missing = missing_files(plan.editor, plan.source);
    let missing: Vec<_> = missing.iter().map(|file| file["file"].clone()).collect();
    if missing.is_empty() || allowed {
        return Ok(missing);
    }
    let message = "見つからない素材があります。そのまま書くなら allow_missing:true を渡します";
    let mut e = fail(Code::File, "allow_missing", message);
    let names: Vec<_> = missing.iter().filter_map(Value::as_str).take(20).collect();
    e.detail = Some(names.join("\n"));
    Err(e)
}

impl ImageSave {
    fn draw(
        self,
        plan: &Plan,
        format: &'static str,
        size: [u32; 2],
        frame: u32,
        missing: Vec<Value>,
    ) -> Result<Made, Fail> {
        let mut result = json!({
            "format": format,
            "size": size,
            "frame": frame,
            "camera": camera_value(&self.camera),
            "missing_files": missing,
        });
        let mut warnings = Vec::new();
        if frame == plan.editor.current_frame() {
            if self.frame.is_some() && has_unregistered(plan.editor) {
                let message = "キーに登録していない値は写っていません。写すときは frame を省きます";
                warnings.push(warning("UNREGISTERED", message, None));
            }
            warnings.extend(unseen_warning(plan.editor, plan.handles, &self.camera));
        }
        let take = Take {
            frames: vec![frame],
            unmoved: None,
            from: self.from as u32,
            physics: match self.frame {
                Some(_) => self.physics.into(),
                None => Physics::Live,
            },
            camera: self.camera,
            effects: self.effects,
            size,
            clear: format == "png",
            preserve_effect_alpha: format == "png",
            display: None,
            locate: Vec::new(),
            hurry: false,
        };
        let finish = move |film| encoded(film, format, size, warnings);
        let film = match plan.film(take)? {
            Err(Undrawn {
                later: Some(later), ..
            }) if plan.takes_job() => {
                let run = move |mut pending: Pending, progress: &_| {
                    let (bytes, told) = finish((later.film)(progress)?)?;
                    let written =
                        pending.write(0, |file| file.write_all(&bytes).map_err(|e| e.to_string()));
                    written.map_err(|e| unwritten(e.to_string()))?;
                    Ok(Ran {
                        pending,
                        partial: false,
                        warnings: Vec::new(),
                        told,
                    })
                };
                let work = Work::Later(Later {
                    total: later.total,
                    keeps: false,
                    list: "written",
                    run: Box::new(run),
                });
                return Ok(Made {
                    work,
                    result,
                    after: None,
                });
            }
            film => film.map_err(|e| e.why)?,
        };
        let (bytes, told) = finish(film)?;
        let told = told.as_object().into_iter().flatten();
        told.for_each(|(key, value)| result[key] = value.clone());
        let write = move |_: &Editor, pending: &mut Pending| {
            let written =
                pending.write(0, |file| file.write_all(&bytes).map_err(|e| e.to_string()));
            written.map_err(|e| e.to_string())
        };
        Ok(Made {
            work: Work::Now(Box::new(write)),
            result,
            after: None,
        })
    }
}

/// The contents of the file of `film`, and what the result says of it.
fn encoded(
    film: Film,
    format: &str,
    size: [u32; 2],
    mut warnings: Vec<Value>,
) -> Result<(Vec<u8>, Value), Fail> {
    let mut result = json!({});
    warnings.extend(film.warnings);
    result["physics"] = film.physics.text().into();
    result["effects"] = film.effects.into();
    if !film.blocked.is_empty() {
        let (named, cut) = name_blocked(film.blocked);
        result["blocked"] = named;
        if let Some(message) = cut {
            warnings.push(warning("TRUNCATED", &message, Some("blocked".into())));
        }
    }
    result["warnings"] = warnings.into();
    let rgba = &film.shots[0].rgba;
    let name = Path::new("image").with_extension(format);
    let bytes = still::encode(&name, size[0], size[1], rgba);
    let bytes = bytes.map_err(|detail| {
        let mut e = fail(Code::Internal, "", "画像を作れませんでした");
        e.detail = Some(detail);
        e
    })?;
    Ok((bytes, result))
}
