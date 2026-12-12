//! script_mode.cpp の DragKeys。先に押した列を調べ、選択キーが
//! 実際に表示される場合だけ全選択キーの移動を始める。
use crate::global::{walk, GlobalKey};
use crate::{Document, ModelFile};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmm::{Model, Pmm};
use std::fmt::Write;

// ui_panel_sweep.cpp の行数上限と script_mode.cpp の kColumnWidth。
const ROWS: usize = 200;
const PITCH: i32 = 13;

fn at<K: Key>(pool: &KeyPool<K>, head: u32, frame: u32) -> Option<(u32, &K)> {
    let index = walk(pool, head, frame).ok()?;
    let key = pool.get(index)?;
    (key.frame() == frame).then_some((index, key))
}

fn selected<K: GlobalKey>(pool: &KeyPool<K>, frame: u32) -> bool {
    at(pool, 0, frame).is_some_and(|(_, key)| key.is_selected())
}

fn global_column(p: &Pmm, frame: u32) -> bool {
    if selected(&p.camera, frame)
        || selected(&p.light, frame)
        || selected(&p.self_shadow, frame)
        || selected(&p.gravity, frame)
    {
        return true;
    }
    let mut accessories: Vec<_> = p
        .accessories
        .iter()
        .filter(|a| i32::from(a.order) >= p.display_list_scroll && a.order < 255)
        .collect();
    accessories.sort_by_key(|a| (a.order, a.slot));
    accessories
        .iter()
        .take(ROWS)
        .any(|a| selected(&a.keys, frame))
}

#[derive(Clone, Copy)]
enum Track {
    Display,
    Morph(u32),
    Bone(u32),
}

/// pmx_load.cpp と pmd_load.cpp の表示枠。先頭はルート、次は表示・IK・外親。
/// 表情があるときだけボーン枠より前に表情枠を挿入する。
fn groups(m: &Model, file: &ModelFile) -> Vec<Vec<Track>> {
    let mut groups = vec![Vec::new(); m.selection.group_flags.len().max(2)];
    groups[1].push(Track::Display);
    let mut root = 0;
    match file {
        ModelFile::Pmx(p) => {
            if let Some(&(0, index)) = p.frames.first().and_then(|f| f.entries.first()) {
                root = index as u32;
            }
            let morphs = p
                .frames
                .iter()
                .flat_map(|f| &f.entries)
                .filter(|e| e.0 == 1);
            let count = morphs.clone().count() as u8;
            if let Some(group) = groups.get_mut(2) {
                group.extend(
                    morphs
                        .take(usize::from(count))
                        .map(|e| Track::Morph(e.1 as u32)),
                );
            }
            for (f, group) in p
                .frames
                .iter()
                .skip(2)
                .zip(groups.iter_mut().skip(2 + usize::from(count != 0)))
            {
                group.extend(
                    f.entries
                        .iter()
                        .filter(|e| e.0 == 0)
                        .map(|e| Track::Bone(e.1 as u32)),
                );
            }
        }
        ModelFile::Pmd(p) => {
            if let Some(group) = groups.get_mut(2) {
                group.extend(p.morph_display.iter().map(|&i| Track::Morph(i.into())));
            }
            let offset = 1 + usize::from(!p.morph_display.is_empty());
            for bone in &p.bone_frames {
                if let Some(group) = groups.get_mut(offset + usize::from(bone.group)) {
                    group.push(Track::Bone(bone.bone.into()));
                }
            }
        }
        ModelFile::Missing => {}
    }
    groups[0].push(Track::Bone(root));
    groups
}

/// ui_panel_sweep.cpp と ui_panel_paint.cpp が作る指定列だけを調べる。
/// 未選択の折りたたみ枠は -2、レコード 0 は -10 として ColumnCells に残る。
fn model_column(m: &Model, file: &ModelFile, frame: u32, details: &mut String) -> bool {
    let mut cells = [[0; 3]; ROWS];
    let mut line = -m.selection.bone_list_pos.max(0);
    for (i, group) in groups(m, file).iter().enumerate() {
        if i != 0 {
            line += 1;
        }
        let expanded = i > 1 && m.selection.group_flags[i] != 0;
        for track in group {
            if expanded {
                line += 1;
            }
            if i != 0 && line <= 0 {
                continue;
            }
            let Some(row) = cells.get_mut(line.max(0) as usize) else {
                break;
            };
            let hit = match *track {
                Track::Display => at(&m.display_keys, 0, frame).map(|(n, k)| (0, n, k.allocated)),
                Track::Morph(h) => at(&m.morph_keys, h, frame).map(|(n, k)| (1, n, k.allocated)),
                Track::Bone(h) => at(&m.bone_keys, h, frame).map(|(n, k)| (2, n, k.allocated)),
            };
            if let Some((kind, index, selected)) = hit {
                if selected != 0 {
                    return true;
                }
                row[kind] = if i > 1 && !expanded {
                    -2
                } else if index == 0 {
                    -10
                } else {
                    index as i32
                };
            }
        }
    }
    for (row, [a, b, c]) in cells.into_iter().enumerate() {
        if [a, b, c] != [0; 3] {
            write!(details, " {row}:{a}/{b}/{c}").unwrap();
        }
    }
    false
}

pub(super) fn distance(doc: &Document, start: &str, delta: &str) -> Result<i32, String> {
    let delta = delta
        .parse::<i32>()
        .map_err(|_| "the drag distance is a whole number of frames")?;
    let frame = start.parse::<u32>().map_err(|_| "bad frame")?;
    let first = doc.pmm.timeline.start_frame;
    let column = (frame as i32).saturating_sub(first);
    let columns = doc.pmm.settings.panel_width.saturating_sub(84) / PITCH;
    if !(0..columns).contains(&column) {
        return Err(format!(
            "frame {start} is not among the {columns} timeline columns from frame {first}"
        ));
    }
    let mut cells = String::new();
    let hit = match doc.active().filter(|_| !doc.camera_mode()) {
        Some(i) => model_column(&doc.pmm.models[i], &doc.models[i], frame, &mut cells),
        None => global_column(&doc.pmm, frame),
    };
    if !hit {
        let detail = if cells.is_empty() {
            "the column is empty".into()
        } else {
            format!("cells{cells}")
        };
        return Err(format!(
            "no selected key at frame {start} in the timeline ({detail})"
        ));
    }
    // WM_MOUSEMOVE の下位 16 ビットを HandleMouseMove と同じ座標に戻す。
    let x = 100 + PITCH * column + PITCH / 2;
    Ok(super::drag_delta(x, PITCH.wrapping_mul(delta)) / PITCH)
}
