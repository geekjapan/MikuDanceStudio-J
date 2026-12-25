//! callbacks.cpp の Initialize と、二つのメニューが共有する MMEffect.ini。
//! 関係のないキーとコメントのバイト列は CP932 のまま残す。
use super::STATE;
use crate::editor::Editor;
use crate::mme::Switches;
use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const INI: &str = "MMEffect.ini";
pub(super) const AUTO_SAVE: &[u8] = b"EMMAutoSave";
pub(super) const SKIP: &[u8] = b"SkipValidation";

enum Line<'a> {
    Blank,
    Section(&'a [u8]),
    Pair(&'a [u8], &'a [u8]),
}

fn line(raw: &[u8]) -> Option<Line<'_>> {
    let text = raw.split(|b| matches!(b, b';' | b'#')).next()?.trim_ascii();
    if text.is_empty() {
        return Some(Line::Blank);
    }
    if let [b'[', name @ .., b']'] = text {
        if !name.is_empty() && !name.contains(&b'[') && !name.contains(&b']') {
            return Some(Line::Section(name));
        }
    }
    let eq = text.iter().position(|&b| b == b'=')?;
    let key = text[..eq].trim_ascii();
    if key.is_empty() || key.iter().any(u8::is_ascii_whitespace) {
        return None;
    }
    Some(Line::Pair(key, text[eq + 1..].trim_ascii()))
}

// IniFile::GetString は重複時に先の値を返す。値の大文字小文字も区別する。
fn parse(bytes: &[u8]) -> Option<(bool, bool)> {
    if bytes.starts_with(b"\xef\xbb\xbf") {
        return None;
    }
    let (mut section, mut auto, mut skip) = (None, None, None);
    for raw in bytes.split(|&b| b == b'\n') {
        match line(raw)? {
            Line::Blank => (),
            Line::Section(name) => section = Some(name),
            Line::Pair(key, value) => {
                if section? == b"System" {
                    let flag = value == b"true";
                    match key {
                        AUTO_SAVE => {
                            auto.get_or_insert(flag);
                        }
                        SKIP => {
                            skip.get_or_insert(flag);
                        }
                        _ => (),
                    }
                }
            }
        }
    }
    Some((auto.unwrap_or(false), skip.unwrap_or(false)))
}

/// 実行ファイルの隣から起動設定を読む。PMM のフォルダーには書かない。
pub fn load_settings(dir: &Path, editor: &mut Editor) {
    let path = dir.join(INI);
    let (auto, skip) = fs::read(&path)
        .ok()
        .and_then(|b| parse(&b))
        .unwrap_or((true, false));
    editor.mme.switches.auto_save = auto;
    editor.mme.switches.skip_validation = skip;
    STATE.with_borrow_mut(|s| {
        s.ini = Some(path);
        // mme_dlg.cpp の匿名名前空間の初期値。mme_globals.cpp の値とは別。
        s.skip_checked = false;
    });
}

/// 画面がなければ、次に起動する画面が読むもの。
pub(crate) fn path() -> Option<PathBuf> {
    STATE.with_borrow(|s| s.ini.clone()).or_else(|| {
        let program = env::current_exe().ok()?;
        Some(program.parent()?.join(INI))
    })
}

fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    match fs::read(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        read => read,
    }
}

/// `path` の内容で、二つの設定だけを `switches` のものにする。
pub(crate) fn with(path: &Path, switches: &Switches) -> std::io::Result<Vec<u8>> {
    let mut data = read(path)?;
    set(&mut data, AUTO_SAVE, switches.auto_save);
    set(&mut data, SKIP, switches.skip_validation);
    Ok(data)
}

pub(super) fn write(key: &[u8], value: bool) -> Result<(), String> {
    let Some(path) = STATE.with_borrow(|s| s.ini.clone()) else {
        return Ok(());
    };
    let mut data = read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    set(&mut data, key, value);
    crate::file::write_atomic(&path, |out| {
        out.write_all(&data)
            .map_err(|e| format!("{}: {e}", path.display()))
    })
}

/// `key` を書き換えるか、なければ [System] に足す。
fn set(data: &mut Vec<u8>, key: &[u8], value: bool) {
    let flag: &[u8] = if value { b"true" } else { b"false" };
    let mut section = None;
    let mut offset = 0;
    let mut replace = None;
    for raw in data.split_inclusive(|&b| b == b'\n') {
        offset += raw.len();
        match line(raw) {
            Some(Line::Section(b"System")) => section = Some(offset),
            Some(Line::Section(_)) if section.is_some() => break,
            Some(Line::Pair(name, old)) if section.is_some() && name == key => {
                let begin = offset - raw.len() + raw.iter().position(|&b| b == b'=').unwrap() + 1;
                let start = begin
                    + data[begin..offset]
                        .iter()
                        .take_while(|&&b| b == b' ' || b == b'\t')
                        .count();
                replace = Some(start..start + old.len());
                break;
            }
            _ => (),
        }
    }
    if let Some(range) = replace {
        data.splice(range, flag.iter().copied());
    } else {
        let eol: &[u8] = if data.contains(&b'\n') && !data.windows(2).any(|w| w == b"\r\n") {
            b"\n"
        } else {
            b"\r\n"
        };
        let pos = section.unwrap_or(data.len());
        let mut extra = Vec::new();
        if pos > 0 && data[pos - 1] != b'\n' {
            extra.extend(eol);
        }
        if section.is_none() {
            extra.extend(b"[System]");
            extra.extend(eol);
        }
        extra.extend(key);
        extra.push(b'=');
        extra.extend(flag);
        extra.extend(eol);
        data.splice(pos..pos, extra);
    }
}
