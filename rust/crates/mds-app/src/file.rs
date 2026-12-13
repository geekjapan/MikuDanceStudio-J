//! The file side of File > New, Open, Save, Save As and Exit, without the dialogs (those are in
//! [`crate::ui::file`]): reading a PMM into a document, writing it, and the unsaved-changes
//! prompts of the C++ (`CmdResetState`, `CmdOpenScene` and `CmdSaveScene` in
//! `src/window/command_impl.cpp`, `WM_CLOSE` in `src/window/wndproc.cpp`).

use crate::scene::read_model;
use mds_doc::Document;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{absolute, Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// 旧ツールの FullPath が終端文字込みで確保する UTF-16 の長さ。
pub(crate) const TOOL_PATH_LIMIT: usize = 4 * 260;

pub(crate) fn full_tool_path(path: &Path) -> Result<PathBuf, String> {
    let absolute = absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // GetFullPathNameW はファイルの有無やシンボリックリンクを調べずに .. を取り除く。
    let mut full = PathBuf::new();
    for part in absolute.components() {
        if part == Component::ParentDir {
            full.pop();
        } else {
            full.push(part);
        }
    }
    Ok(full)
}

pub(crate) fn wide_len(p: &Path) -> usize {
    p.to_string_lossy().encode_utf16().count()
}

/// A PMM and the model files it names; model paths resolve against `dir` as
/// [`read_model`] does. Rejects a negative current frame, as `SceneSession::Load` does.
pub fn load(data: &[u8], dir: &Path) -> Result<Document, String> {
    let doc = Document::load(data, |p| read_model(dir, p).ok()).map_err(|e| e.to_string())?;
    if doc.pmm.timeline.current_frame < 0 {
        return Err("negative current frame".into());
    }
    Ok(doc)
}

pub fn read(path: &Path) -> Result<Document, String> {
    let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    load(&data, path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// `SaveSceneFile` (`src/io/pmm_save.cpp`) without the `.emm` beside it.
pub fn write(doc: &Document, path: &Path) -> Result<(), String> {
    let bytes = doc.save().map_err(|e| e.to_string())?;
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Replaces an output after its full contents have been written in the same directory.
pub(crate) fn write_atomic(
    out: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> Result<(), String>,
) -> Result<(), String> {
    let (temporary, file) = temporary_output(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut writer = BufWriter::new(file);
    let written = write(&mut writer)
        .and_then(|()| writer.flush().map_err(|e| e.to_string()))
        .and_then(|()| writer.get_ref().sync_all().map_err(|e| e.to_string()));
    drop(writer);
    let result = written.and_then(|()| std::fs::rename(&temporary, out).map_err(|e| e.to_string()));
    if let Err(e) = result {
        let _ = std::fs::remove_file(temporary);
        return Err(format!("{}: {e}", out.display()));
    }
    Ok(())
}

/// 逐次書き込み用。既存ファイルが別名で参照されていても、元の内容を切り詰めない。
pub(crate) fn create_output(out: &Path) -> std::io::Result<File> {
    let (temporary, file) = temporary_output(out)?;
    if let Err(e) = std::fs::rename(&temporary, out) {
        drop(file);
        let _ = std::fs::remove_file(temporary);
        return Err(e);
    }
    Ok(file)
}

// Skip names left by an interrupted run or selected by another caller.
fn temporary_output(out: &Path) -> std::io::Result<(PathBuf, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
        // Do not append to a valid name that already reaches the filesystem's
        // component length limit. Keep the temporary on the same filesystem.
        let path = out.with_file_name(format!(".mds-{}-{suffix}.tmp", std::process::id()));
        if path == out {
            continue;
        }
        match File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
}

/// An OK/Cancel question the C++ asks before it drops the scene (`MB_OKCANCEL`, English texts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    /// File > New asks every time (`CmdResetState`, 0x46DE02).
    New,
    /// File > Open asks when the scene is modified (`CmdOpenScene`, 0x46DE66).
    Open,
    /// Closing the window asks when the scene is modified (`MainWndProc`, `WM_CLOSE`).
    Quit,
}

impl Prompt {
    /// `(caption, text)`, or `None` when the C++ asks nothing and goes ahead.
    pub fn text(self, modified: bool) -> Option<(&'static str, &'static str)> {
        match self {
            Prompt::New => Some(("new", "The existing state will be annulled.\n\nAre you OK?")),
            Prompt::Open if modified => Some((
                "open file data",
                "There is a change point not preserved.\n\nAre you OK?",
            )),
            Prompt::Quit if modified => Some((
                "quit",
                "There is a change point not preserved.\n\nDo you realy quit?",
            )),
            Prompt::Open | Prompt::Quit => None,
        }
    }

    /// [`Prompt::text`] in the interface language: Japanese unless `english`
    /// (`kCaptionNewJp`, `kMsgNewJp`, `kMsgOpenDirtyJp` of `command_impl.cpp`,
    /// `kMsgQuitModifiedJp` of `wndproc.cpp`).
    pub fn text_in(self, modified: bool, english: bool) -> Option<(&'static str, &'static str)> {
        let en = self.text(modified)?;
        if english {
            return Some(en);
        }
        Some(match self {
            Prompt::New => ("新規作成", "現在の状態は破棄されます\n\nよろしいですか？"),
            Prompt::Open => (
                "ファイルを開く",
                "保存していない変更点があります\n\nこのままロードしてよろしいですか？",
            ),
            Prompt::Quit => (
                "終了",
                "保存していない変更点があります\n\n終了してよろしいですか？",
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts_follow_the_cpp_gates() {
        assert!(Prompt::New.text(false).is_some());
        assert!(Prompt::Open.text(false).is_none() && Prompt::Open.text(true).is_some());
        assert!(Prompt::Quit.text(false).is_none() && Prompt::Quit.text(true).is_some());
    }

    #[test]
    fn prompts_speak_japanese_by_default() {
        assert_eq!(Prompt::New.text_in(false, false).unwrap().0, "新規作成");
        assert_eq!(Prompt::New.text_in(false, true), Prompt::New.text(false));
        assert!(Prompt::Quit.text_in(false, false).is_none());
    }
}
