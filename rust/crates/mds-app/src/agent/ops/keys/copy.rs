//! `keys.copy`.

use super::{has_file, key_edit, keys_fault, Done, Picks, LAST_FRAME, NOT_APPLICABLE, NO_MATCH};
use super::{Draft, Fail, Step};
use crate::agent::handles::fail;
use crate::agent::lines;
use crate::agent::sight::Sight;
use mds_agent::args;
use mds_agent::args::{Arg, Types};
use mds_agent::error::Code;
use mds_agent::spec::{self, Frame, Model, Select};
use mds_doc::keys::{Copies, Line};
use mds_doc::{GlobalTrack, Track};
use serde_json::{json, Value};
use std::collections::BTreeMap;

args! {
    /// キーをほかのフレーム、モデル、ボーンへ写す。同じフレームの既存キーは置き換える
    pub struct KeysCopy {
        /// 写し元のモデル
        model: Option<Model>,
        /// 写すキー
        select: Select,
        /// 写すキーのうち最も早いものが来るフレーム。間隔は保つ
        to_frame: Frame,
        /// 写し先のモデル。省略は写し元と同じ。別のモデルでは同じ名前の系列に写る
        to_model: Option<Model>,
        /// 名前によらず、この 1 本に写す。ボーンかアクセサリ
        onto: Option<spec::Track>,
        /// 左右を入れ替えて写す。ボーンだけ
        mirror: bool = false,
    }
}

impl KeysCopy {
    /// The model that takes the keys of the tracks `from`.
    fn target(&self, sight: &Sight, from: &[Line]) -> Result<Option<usize>, Fail> {
        lines::needs(&self.to_model, "to_model", from.iter())?;
        let model = match &self.to_model {
            None => from.iter().find_map(|line| line.model),
            to => {
                let found = sight.handles.find_model(sight.doc(), to);
                Some(found.map_err(|mut e| {
                    e.at = "to_model".into();
                    e
                })?)
            }
        };
        if let Some(model) = model {
            has_file(sight.doc(), model).map_err(|mut e| {
                e.at = "to_model".into();
                e
            })?;
        }
        Ok(model)
    }

    /// The track that every one goes onto.
    fn onto(&self, sight: &Sight, target: Option<usize>) -> Result<Option<Line>, Fail> {
        let Some(track) = &self.onto else {
            return Ok(None);
        };
        let bad = |message| {
            let mut e = fail(Code::BadArgs, "onto", message);
            *e = e.got(&spec::Track::json(track));
            Err(e)
        };
        if self.mirror {
            return bad("mirror と同時に渡せません");
        }
        let model = target.map(|m| Model(sight.model(m)));
        match track {
            spec::Track::Accessory(_) if self.to_model.is_some() => {
                bad("アクセサリへは to_model なしで写します")
            }
            spec::Track::Bone(_) | spec::Track::Accessory(_) => {
                Ok(Some(lines::one_track(sight, track, &model, "onto")?))
            }
            _ => bad("1 本に写せるのは、ボーンかアクセサリだけです"),
        }
    }
}

/// Whether keys of the track `from` can go onto `onto`.
fn is_like(from: Track, onto: Track) -> bool {
    use GlobalTrack::Accessory;
    matches!(
        (from, onto),
        (Track::Bone(_), Track::Bone(_))
            | (Track::Global(Accessory(_)), Track::Global(Accessory(_)))
    )
}

impl Step for KeysCopy {
    const NAME: &'static str = "keys.copy";
    const RETURNS: &'static str = "KeyEdit + {merged:int}";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let mut picks = Picks::new(draft, &self.model, &self.select, |_, _| true)?;
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let from: Vec<Line> = picks.lines.iter().map(|p| p.line).collect();
        let target = self.target(&sight, &from)?;
        let onto = self.onto(&sight, target)?;
        let mut skipped = Vec::new();
        let is_base = |line: Line| {
            matches!((line.track, line.model), (Track::Morph(n), Some(m))
                if lines::is_base(&sight, m, n as usize))
        };
        picks.lines.retain(|picked| {
            let line = picked.line;
            let fits = match onto {
                Some(onto) => is_like(line.track, onto.track),
                None if self.mirror => matches!(line.track, Track::Bone(_)),
                None => !is_base(line),
            };
            if !fits {
                skipped.push((line, NOT_APPLICABLE));
            }
            fits
        });
        let doc = sight.doc();
        let to: Vec<Option<Line>> = match (onto, target) {
            (Some(onto), _) => vec![Some(onto); picks.lines.len()],
            (None, None) => picks.lines.iter().map(|p| Some(p.line)).collect(),
            (None, Some(target)) => {
                let of_model = picks.lines.iter().map(|p| p.line);
                let of_model: Vec<_> = of_model.filter(|line| line.model.is_some()).collect();
                let to = doc.counterparts(&of_model, target, self.mirror);
                let mut to = to.map_err(keys_fault)?.into_iter();
                let lines = picks.lines.iter().map(|p| match p.line.model {
                    Some(_) => to.next().flatten().filter(|line| !is_base(*line)),
                    None => Some(p.line),
                });
                lines.collect()
            }
        };
        let mut matched = 0;
        let (mut model, mut scene) = (Vec::new(), Vec::new());
        let mut frames = Vec::new();
        for (picked, to) in picks.lines.iter().zip(to) {
            let Some(to) = to else {
                skipped.push((picked.line, NO_MATCH));
                continue;
            };
            if picked.keys.is_empty() {
                continue;
            }
            matched += picked.keys.len();
            frames.extend(picked.keys.iter().map(|key| (to, key.frame)));
            let (from, keys) = picked.held();
            let side = match to.model {
                Some(_) => &mut model,
                None => &mut scene,
            };
            side.push(Copies { from, keys, to });
        }
        let mut done = Done::new(draft, skipped);
        done.matched = matched;
        let first = frames.iter().map(|(_, frame)| *frame).min().unwrap_or(0);
        let last = frames.iter().map(|(_, frame)| *frame).max().unwrap_or(0);
        let to_frame = self.to_frame as u32;
        if i64::from(last - first) + self.to_frame > LAST_FRAME {
            let message = format!("最後のキーが {LAST_FRAME} を超えます");
            let mut e = fail(Code::BadArgs, "to_frame", &message);
            *e = e.got(&json!(self.to_frame));
            return Err(e);
        }
        let mut merged = 0;
        for side in [model, scene].iter().filter(|side| !side.is_empty()) {
            let bench = draft.tx.bench();
            let done = bench.copy_keys(side, [first, to_frame], self.mirror);
            merged += done.map_err(keys_fault)?;
        }
        // Several tracks may have come onto one.
        let mut lines: Vec<Line> = Vec::new();
        let mut landed: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
        let mut known = std::collections::HashMap::new();
        for (line, frame) in frames {
            let i = *known.entry(line).or_insert_with(|| {
                lines.push(line);
                lines.len() - 1
            });
            landed.entry(i).or_default().push(frame - first + to_frame);
        }
        for (i, mut frames) in landed {
            frames.sort_unstable();
            frames.dedup();
            done.count(draft, lines[i], &frames);
        }
        Ok(done.answer(draft, json!({ "merged": merged })))
    }
}
