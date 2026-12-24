//! What moves keys along the time.

use super::{has_file, key_edit, keys_fault, rebuild, run, Done, Key, Picked, Picks};
use super::{refused, Draft, Fail, Step, LAST_FRAME};
use crate::agent::handles::fail;
use crate::agent::lines;
use crate::agent::sight::Sight;
use crate::agent::values::typed;
use mds_agent::args::{Check, Int, Rule, Types, INT_MAX, INT_MIN, REAL_MAX};
use mds_agent::error::Code;
use mds_agent::spec::{Frame, LineFamily, Model, RangeFamily, Rebuild, Select};
use mds_agent::{args, real};
use mds_doc::keys::Line;
use mds_doc::retarget::{KeyOptions, Target};
use mds_doc::{Command, GlobalTrack, Track};
use mds_ops::RangeScale;
use serde_json::{json, Value};
use std::collections::HashMap;

const FROM_BEFORE_TO: Rule = Rule::Check(Check {
    schema: "true",
    holds: |v| match (v["from"].as_f64(), v["to"].as_f64()) {
        (Some(from), Some(to)) => from < to,
        _ => true,
    },
    message: "from は to より前にします",
});

args! {
    /// 選んでいないキーに当たるときの動き。error は何も動かさず、動かせる量を返す。clamp は手前で止める
    pub enum Fit {
        "error" => Error,
        "clamp" => Clamp,
    }
    /// 条件に合うキーを前後のフレームへずらす。フレーム 0 のキーは動かない
    pub struct KeysMove {
        /// モデルの系列のモデル
        model: Option<Model>,
        /// 動かすキー
        select: Select,
        /// 足すフレーム数。負は前へ
        by: Int<INT_MIN, INT_MAX>,
        /// 選んでいないキーに当たるときの動き
        fit: Fit = "error",
    }
    /// モデルのフレーム範囲を伸縮し、範囲より後のキーも長さの差だけずらす
    pub struct KeysRetime where [FROM_BEFORE_TO] {
        /// モデル
        model: Option<Model>,
        /// 範囲の始め。ここは動かない
        from: Frame,
        /// 範囲の終わり
        to: Frame,
        /// 倍率
        scale: real!(0.00001, REAL_MAX),
        /// 伸縮する系列
        tracks: Option<Vec<RangeFamily>> = ["bone:*", "morph:*", "display"],
        /// 範囲の前に残るキーの補間曲線
        curve: Rebuild = "auto",
    }
    /// 空のフレームを入れるか、フレームをキーごと削って詰めるか
    pub enum ShiftAction {
        "insert" => Insert,
        "delete" => Delete,
    }
    /// ある位置に空のフレームを挿入するか、そこからのフレームを削除して後ろを詰める
    pub struct KeysShiftFrames {
        /// ボーンとモーフのモデル
        model: Option<Model>,
        /// ずらす系列。ほかの系列は keys.move と keys.delete で行う
        tracks: Vec<LineFamily>,
        /// 挿入か削除
        action: ShiftAction,
        /// 位置
        at: Frame,
        /// フレーム数
        count: Int<1, 9_999_999> = 1,
        /// 消えたキーの隣の補間曲線
        curve: Rebuild = "auto",
    }
}

/// How far the keys of a track that are marked in `picked` can go back and forward together. The
/// second one is `None` without a key in the way.
fn room(all: &[u32], picked: &[Key]) -> (i64, Option<i64>) {
    let picked = |frame: &u32| picked.binary_search_by_key(frame, |key| key.frame).is_ok();
    let (mut back, mut forward) = (i64::MAX, None::<i64>);
    for pair in all.windows(2) {
        let gap = i64::from(pair[1] - pair[0]) - 1;
        // The first key stays where it is.
        let stands = pair[0] == 0 || !picked(&pair[0]);
        match (stands, picked(&pair[1])) {
            (true, true) => back = back.min(gap),
            (false, false) => forward = Some(forward.map_or(gap, |f| f.min(gap))),
            _ => {}
        }
    }
    (back, forward)
}

/// Warns when keys went on without the one at frame 0 before them, and the way between the two is
/// another one now. `heads` are the tracks whose key at frame 0 was to move, with how far the next
/// key went.
fn warn_head(draft: &mut Draft, done: &Done, heads: &[(Line, i64)]) {
    let stretched = heads.iter().filter(|(_, by)| *by != 0).any(|(line, _)| {
        let keys = done.before.keys_of(*line);
        matches!(&keys[..], [(_, head), (_, next), ..] if head.leads_elsewhere(next))
    });
    if !stretched {
        return;
    }
    let mut message = "フレーム 0 のキーは動かないので、次のキーまでの補間の長さが変わり、その間の姿勢が元と違います".to_string();
    let first = heads[0].1;
    if heads.iter().all(|(_, by)| *by == first) && first > 0 {
        message += &format!("。元の動きのままずらすには、続けて keys.copy で、同じ系列の select.frames=[0] を to_frame={first} に写します");
    } else if heads.iter().all(|(_, by)| *by >= 0) {
        // One frame for all of them would come behind keys that went less far.
        message += "。次のキーの動いた量が系列ごとに違うので、keys.copy でフレーム 0 のキーを写すなら、系列ごとに、その量を to_frame にします";
    }
    draft.warn("HEAD_STAYS", &message, None);
}

impl KeysMove {
    /// Refuses a move that would push a key against another one, or out of the time.
    fn check(&self, draft: &Draft, picks: &Picks) -> Result<(), Fail> {
        let (mut back, mut forward) = (i64::MAX, i64::MAX);
        for picked in picks.lines.iter().filter(|p| !p.keys.is_empty()) {
            let all = draft.tx.doc().keys_of(picked.line);
            let all: Vec<u32> = all.iter().map(|(_, key)| key.frame()).collect();
            let (b, f) = room(&all, &picked.keys);
            back = back.min(b);
            forward = forward.min(f.unwrap_or(i64::MAX));
            // Nothing stops the last key.
            let last = picked.keys.last().filter(|key| key.frame != 0);
            let last = last.filter(|key| all.last() == Some(&key.frame));
            if last.is_some_and(|key| i64::from(key.frame) + self.by > LAST_FRAME) {
                let message = format!("{LAST_FRAME} を超えるキーができます");
                let mut e = fail(Code::BadArgs, "by", &message);
                *e = e.got(&json!(self.by));
                return Err(e);
            }
        }
        let limit = match self.by < 0 {
            true => -back,
            false => forward,
        };
        if self.fit == Fit::Error && self.by.abs() > limit.abs() {
            let message = "選んでいないキーに当たります。candidates の量までなら動かせます。画面と同じく手前で止めるには fit=clamp を渡します";
            let mut e = fail(Code::ConflictingKeys, "by", message);
            *e = e.got(&json!(self.by)).candidates([limit.to_string()]);
            return Err(e);
        }
        Ok(())
    }
}

impl Step for KeysMove {
    const NAME: &'static str = "keys.move";
    const RETURNS: &'static str = "KeyEdit + {moved_by:{min:int,max:int}, fixed:int}";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let mut picks = Picks::new(draft, &self.model, &self.select, |_, _| true)?;
        self.check(draft, &picks)?;
        let mut done = Done::new(draft, std::mem::take(&mut picks.skipped));
        done.matched = picks.matched();
        if self.by != 0 {
            // The command adds in 32 bits. A key with a later one in the way goes no farther.
            let last = picks.lines.iter().filter_map(|p| p.keys.last());
            let last = last.map(|key| key.frame).max().unwrap_or(0);
            let by = self.by.min((INT_MAX - i64::from(last)).max(0));
            for side in picks.sides() {
                draft.tx.bench().mark(&side).map_err(keys_fault)?;
                let command = Command::MoveSelectedKeys(by as i32);
                run(draft, command, rebuild(&Rebuild::Keep))?;
            }
        }
        let (mut moved, mut fixed) = (None::<[i64; 2]>, 0);
        let mut stay = Vec::new();
        for Picked { line, keys } in picks.lines.iter().filter(|p| !p.keys.is_empty()) {
            let heads = keys.iter().filter(|key| key.frame == 0).count();
            fixed += heads;
            let after = draft.tx.doc().keys_of(*line);
            let after: HashMap<u32, u32> = after.iter().map(|(i, k)| (*i, k.frame())).collect();
            let went = |place: u32, frame: u32| {
                let now = after.get(&place).copied().unwrap_or(frame);
                i64::from(now) - i64::from(frame)
            };
            let next = done.before.keys_of(*line).get(1).copied();
            if let Some((place, next)) = next.filter(|_| heads > 0) {
                stay.push((*line, went(place, next.frame())));
            }
            for key in keys.iter().filter(|key| key.frame != 0) {
                let by = went(key.place, key.frame);
                let [min, max] = moved.unwrap_or([by; 2]);
                moved = Some([min.min(by), max.max(by)]);
            }
            if keys.len() > heads {
                done.tracks.push((*line, keys.len() - heads));
            }
        }
        let [min, max] = moved.unwrap_or_default();
        warn_head(draft, &done, &stay);
        let more = json!({ "moved_by": { "min": min, "max": max }, "fixed": fixed });
        Ok(done.answer(draft, more))
    }
}

impl Step for KeysRetime {
    const NAME: &'static str = "keys.retime";
    const RETURNS: &'static str = "KeyEdit + {merged:int, new_to:int}";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let doc = sight.doc();
        let model = draft.handles.find_model(doc, &self.model)?;
        has_file(doc, model)?;
        let tracks = self.tracks.unwrap_or_default();
        let has = |family| tracks.contains(&family);
        let range = RangeScale {
            start: self.from as i32,
            end: self.to as i32,
            scale: typed(self.scale),
            bones: has(RangeFamily::Bone),
            morphs: has(RangeFamily::Morph),
            display: has(RangeFamily::Display),
        };
        let (from, to) = (self.from as u32, self.to as u32);
        let goes = |line: &Line| match line.track {
            Track::Bone(_) => range.bones,
            Track::Morph(_) => range.morphs,
            _ => range.display,
        };
        let mut held = Vec::new();
        for line in lines::of_model(&sight, model).into_iter().filter(goes) {
            let keys = doc.keys_of(line);
            let frames = keys.iter().map(|(_, key)| key.frame());
            let frames: Vec<u32> = frames.filter(|f| *f >= from && *f != 0).collect();
            held.push((line, frames));
        }
        let moved = |frame: u32| {
            // Not with the arithmetic of the document, which goes round.
            let length = f64::from(frame.min(to) - from) * range.scale;
            self.from + length as i64 + i64::from(frame - frame.min(to))
        };
        let last = held.iter().filter_map(|(_, frames)| frames.last()).max();
        let farthest = moved(last.copied().unwrap_or(to).max(to));
        if farthest > LAST_FRAME {
            let message = format!("{LAST_FRAME} を超えるキーができます");
            let mut e = fail(Code::BadArgs, "scale", &message);
            *e = e.got(&json!(range.scale));
            return Err(e);
        }
        let new_to = from + mds_ops::scaled_relative(to, from, to, range.scale);
        let mut done = Done::new(draft, Vec::new());
        let mut merged = 0;
        // The document refuses a scale that changes nothing.
        if range.scale != 1.0 {
            let options = rebuild(&self.curve);
            let done = draft.tx.bench().retime_keys(model, &range, options);
            merged = done.map_err(keys_fault)?;
        }
        done.matched = held.iter().map(|(_, frames)| frames.len()).sum();
        done.removed = merged as usize;
        let tracks = held.into_iter().map(|(line, frames)| (line, frames.len()));
        done.tracks = tracks.filter(|(_, keys)| *keys > 0).collect();
        Ok(done.answer(draft, json!({ "merged": merged, "new_to": new_to })))
    }
}

/// What the keys of a track become when frames go out of it or come into it.
#[derive(Default)]
struct Shifted {
    gone: usize,
    moved: usize,
}

impl KeysShiftFrames {
    fn shifted(&self, frames: impl Iterator<Item = u32>) -> Shifted {
        let mut out = Shifted::default();
        let end = self.at + self.count;
        for frame in frames.map(i64::from).filter(|f| *f != 0 && *f >= self.at) {
            let goes = match (self.action, self.at) {
                (ShiftAction::Insert, _) => false,
                // The key that comes to frame 0 goes into the one there.
                (ShiftAction::Delete, 0) => frame <= end,
                (ShiftAction::Delete, _) => frame < end,
            };
            match goes {
                true => out.gone += 1,
                false => out.moved += 1,
            }
        }
        out
    }
}

impl Step for KeysShiftFrames {
    const NAME: &'static str = "keys.shift_frames";
    const RETURNS: &'static str = "KeyEdit + {head_overwritten:int}";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let doc = sight.doc();
        let has = |family| self.tracks.contains(&family);
        let scene = |track| Line {
            model: None,
            track: Track::Global(track),
        };
        let mut lines = Vec::new();
        let mut slot = None;
        if has(LineFamily::Bone) || has(LineFamily::Morph) {
            let model = draft.handles.find_model(doc, &self.model)?;
            has_file(doc, model)?;
            slot = Some(doc.pmm.models[model].slot);
            lines = lines::of_model(&sight, model);
            lines.retain(|line| match line.track {
                Track::Bone(_) => has(LineFamily::Bone),
                Track::Morph(_) => has(LineFamily::Morph),
                _ => false,
            });
        }
        for (family, track) in [
            (LineFamily::Camera, GlobalTrack::Camera),
            (LineFamily::Light, GlobalTrack::Light),
        ] {
            lines.extend(has(family).then(|| scene(track)));
        }
        if !lines.is_empty() {
            lines::needs(&self.model, "model", lines.iter())?;
        }
        let insert = self.action == ShiftAction::Insert;
        let mut shifted = Vec::new();
        for line in lines {
            let keys = doc.keys_of(line);
            let last = keys.last().map_or(0, |(_, key)| i64::from(key.frame()));
            if insert && last != 0 && last >= self.at && last + self.count > LAST_FRAME {
                let message = format!("{LAST_FRAME} を超えるキーができます");
                let mut e = fail(Code::BadArgs, "count", &message);
                *e = e.got(&json!(self.count));
                return Err(e);
            }
            let keys = keys.iter().map(|(_, key)| key.frame());
            shifted.push((line, self.shifted(keys)));
        }
        let mut done = Done::new(draft, Vec::new());
        let options: KeyOptions = rebuild(&self.curve);
        for (family, morph) in [
            (LineFamily::Bone, false),
            (LineFamily::Morph, true),
            (LineFamily::Camera, false),
            (LineFamily::Light, true),
        ] {
            if !has(family) {
                continue;
            }
            let target = match (family, slot) {
                (LineFamily::Bone | LineFamily::Morph, Some(slot)) => Target::Model(slot),
                _ => Target::Scene,
            };
            let at = draft.tx.at(target, self.at as u32);
            at.map_err(refused)?;
            let count = self.count as u32;
            let shifted = draft.tx.bench().frame_lines(morph, insert, count, options);
            shifted.map_err(keys_fault)?;
        }
        if insert && self.at == 0 {
            let heads = shifted.iter().map(|(line, _)| (*line, self.count));
            warn_head(draft, &done, &heads.collect::<Vec<_>>());
        }
        let mut heads = 0;
        for (line, Shifted { gone, moved }) in shifted {
            done.matched += gone + moved;
            done.removed += gone;
            heads += usize::from(self.at == 0 && gone > 0);
            if gone + moved > 0 {
                done.tracks.push((line, gone + moved));
            }
        }
        Ok(done.answer(draft, json!({ "head_overwritten": heads })))
    }
}
