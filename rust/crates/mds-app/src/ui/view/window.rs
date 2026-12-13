//! タイムライン幅、別窓、WAV 音量の起動・終了処理。旧版の Data/mmconfig.ini を言語設定と共有する。
//! wndproc.cpp の WM_DESTROY は 8・28 行目に幅と比率、10〜15 行目に別窓、
//! 26 行目に WAV 音量、32 行目に最前面を保存する。

use super::{help, options, with, Editor, Sidebar};
use egui::{Context, ViewportBuilder, ViewportId};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(in crate::ui) fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("separate-view")
}

pub struct WindowConfig {
    path: PathBuf,
    context: Context,
}

// フォルダ名は CP932 の場合がある。初期の数値列だけは空白区切りも受け付ける。
fn fields(bytes: &[u8]) -> Vec<&[u8]> {
    let mut fields = Vec::new();
    for line in bytes.split_inclusive(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\n").unwrap_or(line);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if fields.len() < 17 {
            fields.extend(
                line.split(u8::is_ascii_whitespace)
                    .filter(|s| !s.is_empty()),
            );
        } else {
            fields.push(line);
        }
    }
    fields
}

fn number(bytes: &[u8]) -> Option<i32> {
    std::str::from_utf8(bytes).ok()?.trim().parse().ok()
}

impl WindowConfig {
    pub fn load(dir: &Path, context: &Context, editor: &Editor) -> Self {
        let path = dir.join("Data/mmconfig.ini");
        if let Ok(bytes) = std::fs::read(&path) {
            let values = fields(&bytes);
            let get = |i: usize| values.get(i).and_then(|b| number(b));
            with(context, editor, |o| {
                o.sidebar = get(7).map(|width| {
                    let width = width.max(250);
                    let ratio = values
                        .get(27)
                        .and_then(|v| std::str::from_utf8(v).ok()?.trim().parse::<f32>().ok())
                        .filter(|v| (0.0..=1.0).contains(v))
                        .unwrap_or_else(|| width as f32 / get(2).unwrap_or(1280).max(1) as f32);
                    Sidebar { width, ratio }
                });
                o.separate_window = get(9).unwrap_or(0) != 0;
                o.on_top = get(31) == Some(1);
                o.frame_normalization = get(25).unwrap_or(100).clamp(0, 100) as u8;
            });
            let mut saved = ViewportBuilder::default().with_maximized(get(10) == Some(1));
            if let (Some(x), Some(y)) = (get(11), get(12)) {
                saved = saved.with_position([x as f32, y as f32]);
            }
            if let (Some(w), Some(h)) = (get(13), get(14)) {
                if w > 0 && h > 0 {
                    saved = saved.with_inner_size([w as f32, h as f32]);
                }
            }
            context.data_mut(|d| d.insert_temp(viewport_id().0, saved));
        }
        crate::audio::set_volume(options(context, editor).frame_normalization);
        Self {
            path,
            context: context.clone(),
        }
    }

    pub fn save(&self, editor: &Editor) -> Result<(), String> {
        let o = options(&self.context, editor);
        let placement = self
            .context
            .data(|d| d.get_temp::<ViewportBuilder>(viewport_id().0));
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if !o.separate_window
                    && !o.on_top
                    && o.sidebar.is_none()
                    && placement.is_none()
                    && o.frame_normalization == 100
                {
                    return Ok(());
                }
                std::fs::create_dir_all(self.path.parent().unwrap()).map_err(|e| e.to_string())?;
                Vec::new()
            }
            Err(e) => return Err(e.to_string()),
        };
        let mut values = fields(&bytes);
        if values.iter().take(17).any(|b| number(b).is_none()) {
            return Err("mmconfig.ini の先頭の数値列を読めません".into());
        }

        // 古い短い設定には WindowInit の既定値で不足分を補う。
        let defaults = format!(
            "0 0 1280 720 0 640 360 250 {} 0 0 100 100 770 480 1 1\n\
             UserFile\\Model\nUserFile\\Accessory\nUserFile\\Wave\nUserFile\\Pose\n\
             UserFile\\Motion\nUserFile\n1\n0\n100\n1\n-1.000000\n1\nUserFile\\BackGround\n1\n0\n1\n1\n",
            u8::from(help::english(&self.context))
        );
        values.extend(fields(defaults.as_bytes()).into_iter().skip(values.len()));
        let saved = placement.unwrap_or_default();
        let pos = saved.position.unwrap_or(egui::pos2(100., 100.));
        let size = saved.inner_size.unwrap_or(egui::vec2(770., 480.));
        let window = [
            i32::from(o.separate_window),
            i32::from(saved.maximized.unwrap_or(false)),
            pos.x.round() as i32,
            pos.y.round() as i32,
            size.x.round() as i32,
            size.y.round() as i32,
        ]
        .map(|n| n.to_string());
        for (field, value) in values[9..15].iter_mut().zip(&window) {
            *field = value.as_bytes();
        }
        let (width, ratio);
        if let Some(side) = o.sidebar {
            width = side.width.to_string();
            ratio = format!("{:.6}", side.ratio);
            values[7] = width.as_bytes();
            if values
                .get(27)
                .and_then(|b| std::str::from_utf8(b).ok()?.parse::<f32>().ok())
                != Some(side.ratio)
            {
                values[27] = ratio.as_bytes();
            }
        }
        let volume = o.frame_normalization.to_string();
        values[25] = volume.as_bytes();
        values[31] = if o.on_top { b"1" } else { b"0" };
        let mut data = values.join(b"\r\n".as_slice());
        data.extend_from_slice(b"\r\n");
        if bytes == data {
            return Ok(());
        }
        crate::file::write_atomic(&self.path, |out| {
            out.write_all(&data).map_err(|e| e.to_string())
        })
    }
}
