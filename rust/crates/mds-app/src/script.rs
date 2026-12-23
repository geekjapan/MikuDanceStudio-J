//! C++ の --mds-script と同じ手順で編集し、指定したディレクトリに結果を保存する。
mod drop;

use crate::{editor::Editor, file, mme};
use mds_doc::frame::FrameLoop;
use mds_doc::script::{
    parse::{parse, Step},
    Host, Runner,
};
use mds_doc::{Command, Document};
use sha2::{Digest, Sha256};
use std::borrow::{Borrow, BorrowMut};
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};

struct Session {
    editor: Editor,
    english: bool,
    answer_info: bool,
    now: u64,
    mode_before_override: Option<u8>,
    root: PathBuf,
    out: PathBuf,
    answers: VecDeque<String>,
    saved_projects: Vec<PathBuf>,
    messages: Vec<(String, String)>,
}
impl Session {
    fn project_asset(
        &mut self,
        asset: mds_doc::ProjectAsset<'_>,
    ) -> Result<Option<String>, mds_doc::Error> {
        let name = match asset {
            mds_doc::ProjectAsset::MissingLegacyModel { name, .. } => {
                let name = mds_formats::text::decode_sjis(name);
                if self.english {
                    self.messages.push((
                        "open file".into(),
                        format!(
                            "Cannot open the model file:{name}\\n\\nPlease select the same model"
                        ),
                    ));
                } else {
                    self.messages.push((
                        "ファイル読込".into(),
                        format!(
                            "{name}のモデルファイルが見つかりません\\n\\n\
                            モデルファイルの場所を指定して下さい\\n\\n\
                            (ポリゴン頂点数やボーン構造、表情の種類等全く同じモデルファイルでないと\\n\
                            読み込みエラーが発生しMMDが強制終了する可能性がありますので注意して下さい)"
                        ),
                    ));
                }
                name
            }
            mds_doc::ProjectAsset::Accessory(acc) => {
                if acc.path.text.contains('\\')
                    && resolve(&self.root, &self.out, &acc.path.text).is_file()
                {
                    return Ok(None);
                }
                let name = &acc.name.text;
                if self.english {
                    self.messages.push(("load accessory".into(), concat!(
                        "Cannot find xfile!!\\n\\n",
                        "If Japanese font is included in the filename,please rewrite it in English font."
                    ).into()));
                    self.messages.push((
                        "open file".into(),
                        format!("Cannot open file:{name}.\\n\\nPlease select accessory of {name}."),
                    ));
                } else {
                    self.messages
                        .push(("アクセサリ読込".into(), "xファイルが見つかりません".into()));
                    self.messages.push(("ファイル読込".into(), format!("アクセサリファイル({name})が見つかりません\\n\\n{name}の場所を指定して下さい(代替可)")));
                }
                name.clone()
            }
        };
        self.answers.pop_front().map(Some).ok_or_else(|| {
            mds_doc::Error::Format(format!("unexpected open file dialog for {name}"))
        })
    }

    fn pmd_warning(&self) -> (&'static str, &'static str) {
        if self.english {
            (
                "save enhanced model",
                "A PMX model cannot be saved as a PMD.",
            )
        } else {
            ("拡張モデル保存", "PMXモデルは拡張モデル保存できません")
        }
    }

    fn check_pmd(&self, name: &str, refused: bool) -> Result<(), String> {
        let written = self.root.join(name);
        if resolve(&self.root, &self.out, name).is_file() {
            let hint = if refused {
                "use another name"
            } else {
                "save under another name"
            };
            return Err(format!(
                "{} exists (an input or a leftover); {hint}",
                written.display()
            ));
        }
        let doc = &self.editor.doc;
        let model = doc
            .pmm
            .models
            .iter()
            .zip(&doc.models)
            .find(|(m, _)| m.slot == doc.pmm.selected_model_slot)
            .map(|(_, f)| f);
        match (model, refused) {
            (Some(mds_doc::ModelFile::Pmx(_)), false) => {
                let (title, body) = self.pmd_warning();
                Err(format!("message box: {title}: {body}"))
            }
            (Some(mds_doc::ModelFile::Pmd(_)), true) => {
                Err(format!("the handler wrote {}", written.display()))
            }
            (None, false) => Err(format!("the handler wrote no file {}", written.display())),
            _ => Ok(()),
        }
    }

    // UpdateBoneFrames は再生開始時のモードを記録する。再生中のメニュー操作は
    // 一時的で、StopPlayback とループ先頭で再生前の値に戻る。
    fn restore_physics(&mut self) -> Result<(), String> {
        if let Some(mode) = self.mode_before_override.take() {
            self.editor.doc.pmm.physics.playback_mode = mode;
            self.editor.physics.set_physics_mode(mode)?;
        }
        Ok(())
    }

    fn before_frame(&mut self) -> Result<(), String> {
        if self.mode_before_override.is_some()
            && self
                .editor
                .playback
                .as_ref()
                .is_some_and(|p| p.target(self.now) > p.end)
        {
            self.restore_physics()?;
        }
        Ok(())
    }

    fn report_edit(&mut self, name: &str, model_notice: bool) -> Result<(), String> {
        let message = match (name, self.editor.doc.edit.reported, self.english) {
            ("delete unused", Some(n), true) => {
                Some(("delete unused frame", format!("{n} point was deleted.")))
            }
            ("delete unused", Some(n), false) => Some((
                "不要ポイントの削除",
                format!("{n}個のポイントを削除しました"),
            )),
            ("register blink", Some(n), true) => {
                Some(("register blinking", format!("{n} blinking is registerd")))
            }
            ("register blink", Some(n), false) => {
                Some(("まばたき追加", format!("{n}回のまばたきを追加しました")))
            }
            ("save pmd refused", _, _) => {
                let (title, text) = self.pmd_warning();
                Some((title, text.into()))
            }
            (_, _, true) if model_notice => Some((
                "enhance model",
                "Please preserve the edit result as a new model by 'save enhanced model'.".into(),
            )),
            (_, _, false) if model_notice => Some((
                "モデル拡張",
                "編集結果は'拡張モデル保存'で新しいモデルとして保存して下さい".into(),
            )),
            _ => None,
        };
        if let Some((caption, text)) = message {
            self.dialog_message(caption, &text)?;
        }
        Ok(())
    }

    fn after_frame(&mut self) -> Result<(), String> {
        let editor = &mut self.editor;
        mds_doc::frame::write_back(&mut editor.doc, &editor.physics.scene.models);
        // MmeHostNotifyPmmSaved の通知を描画時に取り出して .emm を生成する。
        for path in self.saved_projects.drain(..) {
            if editor.mme.switches.auto_save {
                let map = mme::emm_path(&path);
                let existing = mds_formats::path::resolve_path_ci(&map).unwrap_or(map);
                write(&existing, &editor.mme.save_emm(&editor.doc))?;
            }
        }
        Ok(())
    }

    fn lip_sync(
        &mut self,
        name: &str,
        dropped: bool,
        line: usize,
        logs: &mut Logs,
    ) -> Result<(), String> {
        let path = resolve(&self.root, &self.out, name);
        if !path.is_file() {
            return Err(format!("input file not found: {}", path.display()));
        }
        let txt = path.with_extension("txt");
        if self.editor.doc.pmm.settings.options[0] != 0 {
            if !dropped {
                return Err("menu item 224 is disabled".into());
            }
            self.messages.push(if self.english {
                ("open vsq data".into(), "Not selected model!".into())
            } else {
                (
                    "vsq".into(),
                    "カメラ・照明モードではvsqデータは読めません".into(),
                )
            });
            return Ok(());
        }
        // パスの探索は大文字小文字を無視するが、変換対象は指定名中の小文字 .vsq だけ。
        if dropped && !name.contains(".vsq") {
            return Ok(());
        }
        // 旧版の先行削除は、入力が .txt のとき入力自体も消す。変換後の出力だけを扱う。
        let generated = mds_vsq::txt_file(&path).ok_or("a VSQ path without .vsq")?;
        let result = self.editor.lip_sync(&path, dropped)?;
        if let Err(stop) = result {
            let mds_vsq::Stop::Rejected(reject) = stop else {
                return Err(format!("lip sync stopped: {stop:?}"));
            };
            let (text, caption) = reject.message(self.english);
            let caption = mds_formats::text::decode_sjis(caption);
            let text = mds_formats::text::decode_sjis(text);
            if !dropped {
                return Err(format!("message box: {caption}: {text}"));
            }
            self.messages.push((caption, text.replace('\n', "\\n")));
        }
        // 読込側は最初の .vsq を置換し、KeepLipSyncText は末尾の拡張子で探す。
        let mut bytes = std::fs::read(&generated).map_err(|e| e.to_string())?;
        // C++ が "wt" で書き、出力先にコピーする Windows の改行。
        if !cfg!(windows) {
            let mut crlf = Vec::with_capacity(bytes.len());
            for b in bytes {
                if b == b'\n' {
                    crlf.push(b'\r');
                }
                crlf.push(b);
            }
            bytes = crlf;
            write(&generated, &bytes)?;
        }
        if generated != txt {
            return Ok(());
        }
        let name = txt
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("invalid VSQ text path")?;
        let copied = self.out.join(name);
        if copied.is_file() || logs.hashes.contains_key(name) {
            return Err(format!(
                "{name} is already in <out-dir>; lip sync another VSQ file"
            ));
        }
        write(&copied, &bytes)?;
        logs.record(line, name, Sha256::new_with_prefix(&bytes));
        Ok(())
    }

    fn check_action(&self, name: &str) -> Result<(), String> {
        let doc = &self.editor.doc;
        let warning = match name {
            "save vmd" | "save vpd" if self.editor.playing() => None,
            "save vmd" => crate::ui::file::motion_warning(doc, self.english),
            "save vpd" if doc.pmm.settings.options[0] != 0 => {
                return Err("menu item 203 is disabled".into())
            }
            "save vpd" => crate::ui::file::pose_warning(doc, self.english),
            _ => None,
        };
        if let Some((title, text)) = warning {
            return Err(format!("message box: {title}: {text}"));
        }
        Ok(())
    }
}
impl Borrow<Document> for Session {
    fn borrow(&self) -> &Document {
        &self.editor.doc
    }
}
impl BorrowMut<Document> for Session {
    fn borrow_mut(&mut self) -> &mut Document {
        &mut self.editor.doc
    }
}
impl Host for Session {
    fn english(&self) -> bool {
        self.english
    }

    fn dialog_message(&mut self, caption: &str, text: &str) -> Result<(), String> {
        if !self.answer_info {
            return Err(format!("message box: {caption}: {text}"));
        }
        self.messages
            .push((caption.into(), text.replace('\n', "\\n")));
        Ok(())
    }

    fn playing(&self) -> bool {
        self.editor.playing()
    }

    fn apply_command(&mut self, command: Command) -> Result<(), String> {
        if let Some(issue) = drop::InputIssue::from_command(&command) {
            return self.input_issue(issue);
        }
        match command {
            Command::SetFrame(frame) => self.editor.seek(frame),
            Command::StepFrame { forward } => self.editor.step_frame(forward),
            Command::LoadMotion(data) => self.load_motion(data, false),
            Command::LoadBackgroundPicture { .. } | Command::LoadBackgroundMovie { .. } => {
                use crate::scene::MediaIssue;
                use mds_media::movie::MovieError;
                self.editor.apply_reporting(command, |error| {
                    let issue = match error {
                        mds_doc::Error::BackgroundPicture(e) => MediaIssue::Picture(e.to_string()),
                        // 旧版がフレームを開けなかったときのスクリプト診断。
                        mds_doc::Error::BackgroundMovie(MovieError::Unsupported(_)) => {
                            MediaIssue::Movie(MovieError::Frame)
                        }
                        mds_doc::Error::BackgroundMovie(e) => MediaIssue::Movie(e),
                        _ => return error.to_string(),
                    };
                    media_message(issue, self.english)
                })
            }
            Command::LoadPose(_) if self.editor.doc.pmm.settings.options[0] != 0 => {
                Err("menu item 202 is disabled".into())
            }
            // LoadVpdFile は先頭行が異なるファイルを通知なしで無視する。
            Command::LoadPose(ref data) if !data.starts_with(b"Vocaloid Pose Data file") => Ok(()),
            _ => self.editor.apply(command),
        }
    }
    fn advance(
        &mut self,
        _: &mut FrameLoop,
        _: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(), String> {
        self.now += 33;
        self.before_frame()?;
        self.editor.pump_with_delta(self.now, 1.0 / 30.0)?;
        self.after_frame()
    }
    fn load(
        &mut self,
        path: &str,
        data: &[u8],
        read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Result<(), String> {
        if !data.starts_with(b"Polygon Movie maker 000") {
            return self.input_issue(drop::InputIssue::Project);
        }
        let path = resolve(&self.root, &self.out, path);
        let mut doc = self.editor.doc.clone();
        doc.load_scene_with_assets(data, &mut *read, |asset| self.project_asset(asset))
            .map_err(|e| e.to_string())?;
        crate::scene::checked_media(&doc, &self.root)
            .map_err(|(_, e)| media_message(e, self.english))?;
        if doc.pmm.settings.options[0] != 0 {
            let frame = f64::from(doc.pmm.timeline.current_frame);
            if let Some(light) = mds_scene::track::evaluate_light(
                &doc.pmm.light,
                frame,
                mds_scene::track::LightMode::FrameSeek,
            ) {
                doc.pmm.light_state = light;
            }
        }
        self.editor
            .adopt(Editor::build_in(doc, Some(path), true, self.root.clone())?)
    }
}

fn media_message(issue: crate::scene::MediaIssue, english: bool) -> String {
    use crate::scene::MediaIssue;
    use mds_media::wav::Error;
    let text = match (issue, english) {
        (MediaIssue::Wave(Error::Io(_)), true) => "open wave: Cannot find Wave file!!",
        (MediaIssue::Wave(Error::Io(_)), false) => "WAVE読込: WAVEファイルが見つかりません",
        (MediaIssue::Wave(Error::Reject(_)), true) => "WAVE: This is not WAVE(PCM) file",
        (MediaIssue::Wave(Error::Reject(_)), false) => "WAVE: WAVE(PCM)ファイルではありません",
        (MediaIssue::Picture(_), true) => "open BMP file: Cannot open BMP file",
        (MediaIssue::Picture(_), false) => "BMPファイル読込: BMPファイルを読み込めませんでした",
        (MediaIssue::Movie(e), _) => {
            return format!(
                "message box: {}: {}",
                e.caption(english),
                e.message(english)
            )
        }
    };
    format!("message box: {text}")
}

fn resolve(root: &Path, out: &Path, name: &str) -> PathBuf {
    match name.strip_prefix("out/") {
        Some(name) => mme::effect_file(out, name),
        None => mme::effect_file(root, name),
    }
}

/// InputPath はファイル検索時の区切り文字変換や大文字小文字の補正を
/// 診断に反映しない。出力先の絶対化は run で一度済ませておく。
fn missing_input(root: &Path, out: &Path, name: &str) -> String {
    let path = if let Some(suffix) = name.strip_prefix("out/") {
        out.join(suffix)
    } else if name.starts_with('\\') || name.as_bytes().get(1) == Some(&b':') {
        PathBuf::from(name)
    } else {
        root.join(name)
    };
    format!("input file not found: {}", path.display())
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    file::write_atomic(path, |writer| {
        writer.write_all(bytes).map_err(|e| e.to_string())
    })
}

struct Logs {
    manifest: String,
    messages: String,
    hashes: BTreeMap<String, String>,
}
impl Logs {
    fn record(&mut self, line: usize, name: &str, hash: Sha256) {
        let mut digest = String::with_capacity(64);
        for byte in hash.finalize() {
            write!(digest, "{byte:02x}").unwrap();
        }
        if self.hashes.get(name) != Some(&digest) {
            writeln!(self.manifest, "{line}\t{name}\t{digest}").unwrap();
            self.hashes.insert(name.into(), digest);
        }
    }

    // RecordOutputs lists existing files as well as sidecars produced by the command.
    fn saved(
        &mut self,
        out: &Path,
        line: usize,
        target: &str,
        trace: Option<&str>,
    ) -> Result<(), String> {
        let mut names = Vec::new();
        for ent in std::fs::read_dir(out).map_err(|e| e.to_string())? {
            let ent = ent.map_err(|e| e.to_string())?;
            let name = ent
                .file_name()
                .into_string()
                .map_err(|_| "invalid output name")?;
            if ent.file_type().map_err(|e| e.to_string())?.is_file()
                && name != "manifest.tsv"
                && name != target
                && Some(name.as_str()) != trace
            {
                names.push(name);
            }
        }
        names.sort();
        for name in std::iter::once(target).chain(names.iter().map(String::as_str)) {
            let bytes = std::fs::read(out.join(name)).map_err(|e| format!("{name}: {e}"))?;
            self.record(line, name, Sha256::new_with_prefix(&bytes));
        }
        Ok(())
    }
}

struct Trace {
    line: usize,
    name: String,
    passes: u32,
    file: std::io::BufWriter<std::fs::File>,
    hash: Sha256,
}

impl Trace {
    fn block(&mut self, editor: &Editor) -> Result<(), String> {
        let mut text = String::new();
        if self.passes == 0 {
            text.push_str(mds_pose::trace::HEADER);
        }
        editor
            .physics
            .write_trace_block(&mut text, self.passes, false)?;
        self.file
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string())?;
        self.hash.update(text.as_bytes());
        self.passes += 1;
        Ok(())
    }
}

// PrepareScriptRequest は入出力ともに FullPath を通してから存在を調べる。
fn script_path(name: &str) -> Option<PathBuf> {
    let path = file::full_tool_path(Path::new(name)).ok()?;
    (file::wide_len(&path) < file::TOOL_PATH_LIMIT).then_some(path)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let usage = "usage: mds-app --mds-script <script> <out-dir>";
    let [script, out] = args else {
        return Err(usage.into());
    };
    if script.is_empty() || out.is_empty() {
        return Err(usage.into());
    }
    let invalid = "the script must be a file and <out-dir> an existing directory";
    let path = script_path(script).filter(|p| p.is_file()).ok_or(invalid)?;
    let out = script_path(out).filter(|p| p.is_dir()).ok_or(invalid)?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = exe.parent().ok_or("executable directory")?;
    let script = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    execute(&parse(&script)?, root, &out)
}

// 対話欄に収まらない値は、ハンドラーが切り詰める前に実行中の行で止める。
fn check_dialog(step: &Step<'_>, root: &Path, out: &Path) -> Result<(), String> {
    let args = &step.args;
    let too_long = |path: &Path| file::wide_len(path) >= 256;
    match step.name {
        "bias" | "shift lip" | "register blink" | "multiply camera" | "multiply bone"
        | "multiply morph" | "scale range" => {
            if let Some(v) = args.iter().find(|v| v.len() > 7) {
                return Err(format!("\"{v}\" is longer than 7 characters"));
            }
        }
        "toon"
            if !args[0]
                .parse::<usize>()
                .is_ok_and(|n| (1..=10).contains(&n)) =>
        {
            return Err("the toon slot is 1..10".into())
        }
        "toon" if encoding_rs::SHIFT_JIS.encode(&args[1]).0.len() > 99 => {
            return Err(format!("\"{}\" is longer than 99 characters", args[1]));
        }
        "save pmm" | "save pmd" | "save vpd" | "save vmd" if too_long(&out.join(&args[0])) => {
            return Err("the output path is longer than the handler's buffer".into());
        }
        name if name.starts_with("load ") || matches!(name, "drop" | "answer file") => {
            let resolved = resolve(root, out, &args[0]);
            if !resolved.is_file() {
                return Err(missing_input(root, out, &args[0]));
            }
            let path = args[0]
                .strip_prefix("out/")
                .map_or_else(|| PathBuf::from(&args[0]), |p| out.join(p));
            if too_long(&path) {
                return Err("the path is longer than the handler's buffer".into());
            }
        }
        _ => {}
    }
    Ok(())
}

// PMM の自動保存とトレースが同じファイルを使うと、記録した SHA-256 が実体と食い違う。
fn check_trace_targets(steps: &[Step<'_>]) -> Result<(), String> {
    if let Some(trace) = steps.iter().find(|step| step.name == "trace") {
        let name = trace.args[0].to_lowercase();
        for save in steps.iter().filter(|step| step.name.starts_with("save ")) {
            let target = save.args[0].to_lowercase();
            if name == target
                || (save.name == "save pmm"
                    && mme::emm_path(Path::new(&target)) == Path::new(&name))
            {
                return Err(format!(
                    "line {}: trace target {} conflicts with line {}",
                    trace.line, trace.args[0], save.line
                ));
            }
        }
    }
    Ok(())
}

fn execute(steps: &[Step<'_>], root: &Path, out: &Path) -> Result<(), String> {
    check_trace_targets(steps)?;
    let mut read = |name: &str| std::fs::read(resolve(root, out, name)).ok();
    let mut doc = Document::startup();
    // 旧版のクライアント幅 2544、サイドバー 250、余白 9。
    // RefreshMainWindowViewport は 16:9 に収めた高さを偶数にする。
    let width = 2544 - 250 - 9;
    let height = (width * 9 / 16) & !1;
    doc.edit.viewport = Some(crate::viewport::media_viewport([0, 0, width, height]));
    let editor = Editor::new(doc, Some(root.join("Untitled.pmm")))?;
    let mut runner = Runner::with_host(Session {
        editor,
        english: crate::ui::help::startup_english(root),
        answer_info: false,
        now: 0,
        mode_before_override: None,
        root: root.into(),
        out: out.into(),
        answers: VecDeque::new(),
        saved_projects: Vec::new(),
        messages: Vec::new(),
    });
    runner.pump(&mut read)?;
    let mut settle = 2;
    let mut trace: Option<Trace> = None;
    let mut logs = Logs {
        manifest: "step\tfile\tsha256\n".into(),
        messages: String::new(),
        hashes: BTreeMap::new(),
    };
    let mut closed_modal = false;
    for (i, step) in steps.iter().enumerate() {
        eprintln!("mds-script: line {} ({}): start", step.line, step.name);
        let a = &step.args;
        let n = |i: usize| a[i].parse::<u32>().map_err(|e| e.to_string());
        let result = (|| {
            if closed_modal && step.name.starts_with("dialog ") {
                return Err("the dialog is closed".into());
            }
            let was_modal = runner.modal();
            let physics_open = runner.physics_dialog_open();
            check_dialog(step, root, out)?;
            let session = &mut runner.doc;
            // RunScriptMode の answerInfo。IDOK の直接クリックと dialog ok は、
            // 同じ処理であっても確認メッセージへの応答が異なる。
            session.answer_info = matches!(
                step.name,
                "delete unused"
                    | "register blink"
                    | "dialog ok"
                    | "toon"
                    | "drop"
                    | "save pmd refused"
            ) || (step.name != "answer file" && !session.answers.is_empty());
            session.check_action(step.name)?;
            let editor = &mut session.editor;
            let was_playing = editor.playing();
            match step.name {
                "answer file" => {
                    if read(&a[0]).is_none() {
                        return Err(missing_input(root, out, &a[0]));
                    }
                    session.answers.push_back(a[0].clone());
                }
                "settle" => settle = n(0)?,
                "pump" => {
                    let (passes, ms) = (n(0)?, n(1)?);
                    for _ in 0..passes {
                        session.now += u64::from(ms);
                        session.before_frame()?;
                        session.editor.pump(session.now)?;
                        session.after_frame()?;
                        if let Some(trace) = &mut trace {
                            trace.block(&session.editor)?;
                        }
                    }
                }
                "trace" => {
                    if trace.is_some() {
                        return Err("a trace is already open (one trace per script)".into());
                    }
                    let file = file::create_output(&out.join(&a[0])).map_err(|e| e.to_string())?;
                    let mut opened = Trace {
                        line: step.line,
                        name: a[0].clone(),
                        passes: 0,
                        file: std::io::BufWriter::new(file),
                        hash: Sha256::new(),
                    };
                    opened.block(editor)?;
                    trace = Some(opened);
                }
                "play" | "stop" => {
                    if (step.name == "play") == editor.playing() {
                        return Err(if editor.playing() {
                            "playback is already running (stop)"
                        } else {
                            "playback is not running (play)"
                        }
                        .into());
                    }
                    if physics_open {
                        return Err("control 408 is disabled".into());
                    }
                    if step.name == "play" {
                        editor.options.start_frame = n(0)? as i32;
                        editor.options.stop_frame = n(1)? as i32;
                        editor.doc.pmm.timeline.play_start_frame = editor.options.start_frame;
                        editor.doc.pmm.timeline.play_stop_frame = editor.options.stop_frame;
                    } else {
                        session.restore_physics()?;
                    }
                    session.editor.toggle_play(session.now)?;
                }
                "loop" => {
                    editor.options.looped = a[0] == "on";
                    editor.doc.pmm.timeline.playback_loop = u8::from(editor.options.looped);
                }
                "physics reset" => editor.reset_physics(),
                "physics mode" => {
                    if editor.playing() {
                        session
                            .mode_before_override
                            .get_or_insert(editor.doc.pmm.physics.playback_mode);
                    }
                    editor.apply(Command::SetPhysicsMode(n(0)? as u8))?;
                }
                "physics playback toggle" => {
                    editor.physics.always_on_off = !editor.physics.always_on_off
                }
                "load lip sync" if editor.playing() => {
                    return Err("menu item 224 is disabled".into())
                }
                "load lip sync" => session.lip_sync(&a[0], false, step.line, &mut logs)?,
                "drop" if a[0].to_ascii_lowercase().ends_with(".vsq") => {
                    session.lip_sync(&a[0], true, step.line, &mut logs)?
                }
                "drop" => {
                    let models = editor.doc.pmm.models.len();
                    session.drop_file(&a[0], &mut read)?;
                    if a[0].to_ascii_lowercase().ends_with(".pmm") {
                        runner.project_loaded();
                    } else if session.editor.doc.pmm.models.len() != models {
                        runner.model_selection_changed();
                    }
                }
                _ => {
                    if matches!(step.name, "save pmd" | "save pmd refused") {
                        session.check_pmd(&a[0], step.name == "save pmd refused")?;
                    }
                    // EnglishNameDlgProc と PhysicsModelDlgProc の WM_COMMAND は
                    // 初期化時の入力通知も含め timeNowHigh を 1 にする。
                    let invalidates_clock =
                        matches!(step.name, "english open" | "physics model open")
                            || (step.name.starts_with("dialog ") && runner.model_dialog_open());
                    let ok = step.name == "dialog ok"
                        || (step.name == "dialog click"
                            || step.name == "dialog select" && !physics_open)
                            && n(0)? == 1;
                    let model_notice = step.name == "toon" || ok && runner.model_dialog_open();
                    let saved = runner.step(step.text, &mut read)?;
                    let session = &mut runner.doc;
                    if invalidates_clock {
                        session.now = (1 << 32) | u64::from(session.now as u32);
                    }
                    session.report_edit(step.name, model_notice)?;
                    for saved in saved {
                        let path = out.join(&saved.name);
                        // Windows 版の明示保存は最後に指定した大文字小文字を残す。
                        let existing = mds_formats::path::resolve_ci(out, &saved.name);
                        write(existing.as_deref().unwrap_or(&path), &saved.bytes)?;
                        if let Some(old) = existing.filter(|p| *p != path) {
                            std::fs::rename(old, &path).map_err(|e| e.to_string())?;
                        }
                        if step.name == "save pmm" {
                            runner.doc.saved_projects.push(path);
                            runner.doc.editor.modified = false;
                        }
                        for _ in 0..settle {
                            runner.frame(&mut read)?;
                        }
                        logs.saved(
                            out,
                            step.line,
                            &saved.name,
                            trace.as_ref().map(|t| t.name.as_str()),
                        )?;
                    }
                }
            }
            if was_playing && !runner.doc.editor.playing() {
                runner.playback_stopped();
            }
            if step.name != "answer file" && !runner.doc.answers.is_empty() {
                return Err(format!(
                    "{} queued file answer(s) unused",
                    runner.doc.answers.len()
                ));
            }
            for (caption, text) in runner.doc.messages.drain(..) {
                writeln!(logs.messages, "{}\t{caption}\t{text}", step.line).unwrap();
            }
            closed_modal = was_modal && !runner.modal();
            if runner.modal()
                && !steps
                    .get(i + 1)
                    .is_some_and(|next| next.name.starts_with("dialog "))
            {
                return Err("the dialog is still open after its last dialog line".into());
            }
            if !runner.modal() {
                for _ in 0..settle {
                    runner.frame(&mut read)?;
                }
            }
            Ok::<_, String>(())
        })();
        result.map_err(|e| format!("line {} ({}): {e}", step.line, step.name))?;
    }
    if let Some(mut t) = trace {
        t.file.flush().map_err(|e| e.to_string())?;
        logs.record(t.line, &t.name, t.hash);
    }
    if !logs.messages.is_empty() {
        write(
            &out.join("messages.tsv"),
            format!("step\tcaption\ttext\n{}", logs.messages).as_bytes(),
        )?;
    }
    write(&out.join("manifest.tsv"), logs.manifest.as_bytes())
}

#[cfg(test)]
mod path_tests {
    use super::{file, script_path};
    #[test]
    fn script_limit_includes_absolute_prefix_and_utf16_terminator() {
        let base = std::env::current_dir().unwrap().join("星🌟");
        let length = file::wide_len(&base);
        let input = |limit| format!("{}{}", base.display(), "a".repeat(limit - length));
        assert!(script_path(&input(1039)).is_some());
        assert!(script_path(&input(1040)).is_none());
    }
}
