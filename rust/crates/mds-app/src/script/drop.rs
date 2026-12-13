//! 非表示のウィンドウでのドロップ。情報通知は記録し、選択を求める確認はその行で止める。
use super::{resolve, Host, Session};
use crate::file::Prompt;
use crate::scene::PmxIssue;
use crate::ui::{background, file, Ctx};
use mds_doc::Command;
use mds_formats::{pmd::Pmd, pmx::Pmx, vmd::Vmd};
use std::path::Path;

type Notice = (&'static str, &'static str);

/// ドロップと直接読み込みで同じダイアログを使う。通知に応答できるかは
/// RunScriptMode の answerInfo に従い、応答不可なら後続の保存を実行しない。
pub(super) enum InputIssue {
    Model,
    Pmx(PmxIssue),
    Project,
    AccessoryPath,
    Accessory,
    Wave,
}

impl InputIssue {
    fn model(data: &[u8]) -> Option<Self> {
        if data.starts_with(b"Pmd") {
            return None;
        }
        let Some(header) = data.strip_prefix(b"PMX ") else {
            return Some(Self::Model);
        };
        let version = f32::from_le_bytes(*header.first_chunk()?);
        PmxIssue::check(version, *header.get(5)?).map(Self::Pmx)
    }

    pub(super) fn from_command(command: &Command) -> Option<Self> {
        use mds_media::wav::{Reject, Wave};
        match command {
            Command::LoadModel { data, .. } => Self::model(data),
            // LoadAccessoryObject は最後のバックスラッシュからファイル名を得る。
            Command::LoadAccessory { path, .. } if !path.contains('\\') => {
                Some(Self::AccessoryPath)
            }
            Command::LoadAccessory { data, .. } | Command::LoadVac { mesh: data, .. }
                if !data.starts_with(b"xof ") =>
            {
                Some(Self::Accessory)
            }
            Command::LoadWave { data, .. }
                if matches!(Wave::validate(data), Err(Reject::NotPcm)) =>
            {
                Some(Self::Wave)
            }
            _ => None,
        }
    }

    fn notice(self, english: bool) -> Notice {
        match (self, english) {
            (Self::Pmx(issue), _) => (if english { "open file" } else { "ファイル読込" }, issue.message(english)),
            (Self::Model, false) => ("ファイル読込", "このファイルはPloygon Movie Maker用モデルファイルではありません"),
            (Self::Model, true) => ("open file", "This file is not for Ploygon Movie Maker !!"),
            (Self::Project, false) => ("ファイル読込", "このファイルはPolygon Movie Maker用ファイルではありません"),
            (Self::Project, true) => ("open file", "This isn't the data for Polygon Movie Maker!"),
            (Self::AccessoryPath, false) => ("アクセサリ読込", "xファイルが見つかりません"),
            (Self::AccessoryPath, true) => ("load accessory", "Cannot find xfile!!\n\nIf Japanese font is included in the filename,please rewrite it in English font."),
            (Self::Accessory, false) => ("アクセサリ読込", "正しいｘファイルではありません"),
            (Self::Accessory, true) => ("load accessory", "This is not x_file.\n\nIf Japanese font is included in the filename,please rewrite it in English font."),
            (Self::Wave, false) => ("WAVE", "WAVE(PCM)ファイルではありません"),
            (Self::Wave, true) => ("WAVE", "This is not WAVE(PCM) file"),
        }
    }
}

impl Session {
    pub(super) fn input_issue(&mut self, issue: InputIssue) -> Result<(), String> {
        let (title, text) = issue.notice(self.english);
        self.dialog_message(title, text)
    }

    fn notice(&mut self, ja: Notice, en: Notice) {
        let (title, text) = if self.english { en } else { ja };
        self.messages
            .push((title.to_owned(), text.replace('\n', "\\n")));
    }

    pub(super) fn drop_file(
        &mut self,
        name: &str,
        read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(), String> {
        let path = resolve(&self.root, &self.out, name);
        if !path.is_file() {
            return Err(super::missing_input(&self.root, &self.out, name));
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let camera = self.editor.doc.pmm.settings.options[0] != 0;
        let bytes = || std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()));
        match ext.as_str() {
            "pmm" => {
                if let Some((title, text)) =
                    Prompt::Open.text_in(self.editor.modified, self.english)
                {
                    return Err(format!("message box: {title}: {text}"));
                }
                return self.load(name, &bytes()?, read);
            }
            "pmx" | "pmd" => return self.drop_model(&path, &bytes()?),
            "vmd" => return self.load_motion(bytes()?, true),
            "vpd" if camera => self.notice(
                ("ポーズ読込", "カメラ・照明モードでは読めません"),
                ("open pose data", "Not selected model!"),
            ),
            "oni" if camera => self.notice(
                ("oni", "カメラ・照明モードではoniデータは読めません"),
                ("open oni data", "Please select model!"),
            ),
            _ => self.drop_asset(&path, &ext)?,
        }
        Ok(())
    }

    fn drop_model(&mut self, path: &Path, data: &[u8]) -> Result<(), String> {
        if let Some(issue) = InputIssue::model(data) {
            return self.input_issue(issue);
        }
        if data.starts_with(b"PMX ") {
            let pmx = Pmx::read(data).map_err(|e| e.to_string())?;
            let (title, comment, empty) = if self.english {
                ("Model Infomation", pmx.comment_en.text, "NoInfo")
            } else {
                ("モデル情報", pmx.comment.text, "情報なし")
            };
            let text = if comment.is_empty() { empty } else { &comment };
            return Err(format!("message box: {title}: {text}"));
        }
        let pmd = Pmd::read(data).map_err(|e| e.to_string())?;
        if !self.english {
            return Err(format!("message box: モデル情報: {}", pmd.comment.text));
        }
        if let Some(en) = pmd.extension.and_then(|e| e.english) {
            return Err(format!(
                "message box: model infomation: {}",
                en.comment.text
            ));
        }
        self.editor.load_model(path)
    }

    pub(super) fn load_motion(&mut self, data: Vec<u8>, dropped: bool) -> Result<(), String> {
        // HandleDropFiles は LoadVmdFile が拒否した場合も SceneModified を立てる。
        self.editor.modified |= dropped;
        let refuse = |session: &mut Self, ja: Notice, en: Notice| {
            if dropped {
                session.notice(ja, en);
                Ok(())
            } else {
                let (title, text) = if session.english { en } else { ja };
                Err(format!("message box: {title}: {text}"))
            }
        };
        let Ok(vmd) = Vmd::read(&data) else {
            return refuse(
                self,
                (
                    "モーションデータ読込",
                    "このファイルは Vocaloid Motion Data file ではありません",
                ),
                (
                    "load motion file",
                    "This is not Vocaloid Motion Data file !!",
                ),
            );
        };
        let doc = &self.editor.doc;
        let model = &vmd.model_name;
        let camera_motion = model.text == "カメラ・照明";
        if doc.pmm.settings.options[0] != 0 {
            if vmd.is_v2() && !camera_motion {
                return refuse(
                    self,
                    (
                        "モーションデータ読込",
                        "このモーションデータには、カメラ・照明・セルフ影のデータは含まれません",
                    ),
                    (
                        "load motion data",
                        "This motion file has not cammera,light,shadow data.",
                    ),
                );
            }
        } else if camera_motion {
            return refuse(self,
                ("モーションデータ読込", "このモーションデータはカメラ・照明用のデータです\n\nカメラ編集モードで読み込んで下さい"),
                ("load motion data", "This motion data if camera/light data !!"),
            );
        } else if dropped
            && doc
                .motion_needs_confirmation(&model.raw)
                .map_err(|e| e.to_string())?
        {
            let (caption, text) = file::motion_question(&model.text, self.english);
            return Err(format!("message box: {caption}: {text}"));
        }
        self.editor.apply(Command::LoadMotion(data))
    }

    fn drop_asset(&mut self, path: &Path, ext: &str) -> Result<(), String> {
        let mut ctx = Ctx {
            editor: &mut self.editor,
            now_ms: self.now,
            egui: None,
            viewport: None,
            status: &mut String::new(),
        };
        let result = match ext {
            "x" => file::load_accessory_path(&mut ctx, path),
            "vac" => file::load_vac_path(&mut ctx, path),
            "wav" => file::load_wave_path(&mut ctx, path),
            "bmp" | "jpg" => background::load_picture_path(&mut ctx, path),
            "avi" => background::load_movie_path(&mut ctx, path),
            "vpd" => file::load_pose_path(&mut ctx, path),
            "oni" => crate::ui::mocap::load_oni_path(&mut ctx, path),
            _ => return Ok(()),
        };
        if let Err(error) = result {
            match ext {
                "x" => self.input_issue(InputIssue::Accessory)?,
                "wav" => self.input_issue(InputIssue::Wave)?,
                "bmp" | "jpg" => self.notice(
                    ("BMPファイル読込", "BMPファイルを読み込めませんでした"),
                    ("open BMP file", "Cannot open BMP file"),
                ),
                "avi" => self.notice(
                    ("AVIデータ読込", "AVIファイルが読み込めません"),
                    ("open AVI file", "Cannot open AVI file!!"),
                ),
                "vpd" => (),
                _ => return Err(error),
            }
        }
        Ok(())
    }
}
