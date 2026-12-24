//! The operations on the values and the keys of the morphs.

use super::super::handles::fail;
use super::super::lines;
use super::super::read::{file_fault, shared};
use super::super::sight::Sight;
use super::keys::{keys_fault, Done, OUT_OF_SLIDER};
use super::pose::{key_count, keys_at, nothing_given, put, twice, with, Stand};
use super::{refused, step, Draft, Fail, Op, Step, LAST_FRAME};
use crate::edit::load;
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::error::Code;
use mds_agent::spec::{Frame, Model, MorphSet, MorphWeight, ReadPath};
use mds_doc::keys::{Keys, Line};
use mds_doc::{Command, Track};
use mds_vsq::{Face, Reject, Stop};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

pub(super) const OPS: &[Op] = &[
    step::<MorphSetValues>(),
    step::<MorphBlink>(),
    step::<MorphLipSync>(),
    step::<MorphShiftLips>(),
];

args! {
    /// モーフの値を決める
    pub struct MorphSetValues {
        /// 値。reset_others が true なら空でもよい
        values: Vec<MorphWeight>,
        /// 書いていないモーフを、全部 0 にする
        reset_others: bool = false,
        /// モデル
        model: Option<Model>,
        /// キーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// モーフ「まばたき」に、乱数の間隔でまばたきのキーを足す。最後の 1 回は to を越えることがある
    pub struct MorphBlink {
        /// 始まり
        from: Frame,
        /// 終わり。最後の 1 回は越えることがある
        to: Frame,
        /// 乱数の種。同じ種は同じ結果になる。省くと毎回変わる
        seed: Option<Int<0, 4_294_967_295>>,
        /// モデル
        model: Option<Model>,
    }
    /// VSQ の歌詞から、モーフ「あ」「い」「う」「お」の口パクのキーを足す
    pub struct MorphLipSync {
        /// VSQ
        path: ReadPath,
        /// モデル
        model: Option<Model>,
    }
    /// ずらすモーフ。category は画面の区分「口」、kind_uv は画面のメニューと同じ UV モーフ
    pub enum LipPick {
        "category" => Category,
        "kind_uv" => KindUv,
    }
    /// 口のモーフのキーを、全部前後にずらす。フレーム 0 のキーは動かない
    pub struct MorphShiftLips {
        /// ずらすフレーム数。正で後ろへ。0 以下のフレームに来るキーは消える
        frames: Int<-9_999_999, 9_999_999>,
        /// ずらすモーフ
        pick: LipPick = "category",
        /// モデル
        model: Option<Model>,
    }
}

/// The characters of the text of a lip sync that fit into an answer.
const LOG: usize = 8_000;

fn morph_line(model: usize, morph: usize) -> Line {
    Line {
        model: Some(model),
        track: Track::Morph(morph as u32),
    }
}

/// Registers `values` of a morph at their frames.
fn register(
    draft: &mut Draft,
    done: &mut Done,
    line: Line,
    values: &BTreeMap<u32, f32>,
) -> Result<(), Fail> {
    let frames: Vec<u32> = values.keys().copied().collect();
    let mut keys = keys_at(draft.tx.doc(), line, &frames)?;
    if let Keys::Morph(keys) = &mut keys {
        for (key, value) in keys.iter_mut().zip(values.values()) {
            key.value = *value;
        }
    }
    put(draft, done, line, &frames, keys, &[])
}

fn beyond(at: &str, last: i64) -> Fail {
    let message = format!("最後のキーが {last} に来ます。使えるのは {LAST_FRAME} までです");
    fail(Code::Limit, at, &message)
}

/// The model of a step that leaves the values on screen alone, at the frame of the person.
fn stand(draft: &mut Draft, model: &Option<Model>) -> Result<usize, Fail> {
    let frame = Sight::new(draft.tx.screen(), draft.handles).frame();
    Ok(Stand::new(draft, model, "model", Some(frame.into()))?.model)
}

impl Step for MorphSetValues {
    const NAME: &'static str = "morph.set";
    const RETURNS: &'static str = "{morphs:int, keys?:KeyCount, unregistered?:[Morph]}";
    fn outputs(types: &mut Types) {
        shared!(types: Morph);
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        if self.values.is_empty() && !self.reset_others {
            return Err(nothing_given("values"));
        }
        let stand = Stand::new(draft, &self.model, "model", self.frame)?;
        let model = stand.model;
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let mut values = BTreeMap::new();
        for (i, given) in self.values.iter().enumerate() {
            let at = format!("values[{i}].morph");
            let n = sight
                .morphs(model)
                .find(&given.morph.0, given.morph.number());
            let n = n.map_err(|mut e| {
                e.at.clone_from(&at);
                e
            })?;
            if lines::is_base(&sight, model, n) {
                let message = "PMD の最初のモーフは、ほかのモーフの元の形です。値を持ちません";
                let mut e = fail(Code::BadArgs, &at, message);
                *e = e.got(&json!(given.morph.0));
                return Err(e);
            }
            if values.insert(n, given.value).is_some() {
                return Err(twice(at, &given.morph.0));
            }
        }
        if self.reset_others {
            for n in 0..sight.morphs(model).len() {
                if !lines::is_base(&sight, model, n) {
                    values.entry(n).or_insert(0.0);
                }
            }
        }
        for (&n, &value) in &values {
            let morph = n as u32;
            let set = draft.tx.run(Command::SetMorph { morph, value });
            set.map_err(|e| refused(e.to_string()))?;
        }
        if values.values().any(|v| !(0.0..=1.0).contains(v)) {
            draft.warn("OUT_OF_SLIDER", OUT_OF_SLIDER, Some("values"));
        }
        let tracks: Vec<_> = values.keys().map(|&n| Track::Morph(n as u32)).collect();
        let held = stand.register(draft, &tracks)?;
        Ok(with(json!({ "morphs": values.len() }), held))
    }
}

impl Step for MorphBlink {
    const NAME: &'static str = "morph.blink";
    const RETURNS: &'static str = "{blinks:int, added:int, replaced:int, first_frame:Frame|null, last_frame:Frame|null, seed:int|null}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        if self.from >= self.to {
            let mut e = fail(Code::BadArgs, "to", "from より後のフレームを渡します");
            *e = e.got(&json!(self.to));
            return Err(e);
        }
        let model = stand(draft, &self.model)?;
        let names = &draft.tx.doc().pmm.models[model].morph_names;
        let blink = mds_ops::blink_morph(names.iter().map(|n| &n.raw[..]));
        let blink = blink.ok_or_else(|| {
            fail(
                Code::NotFound,
                "model",
                "モーフ「まばたき」がないモデルです",
            )
        })?;
        let seed = self.seed.map(|seed| seed as u32);
        let bench = draft.tx.bench();
        let blinks = bench.draw_blinks(self.from as u32, self.to as u32, seed);
        let mut values = BTreeMap::new();
        for at in &blinks {
            values.extend(mds_ops::BLINK.map(|(value, after)| (at + after as u32, value)));
        }
        let ends = [values.first_key_value(), values.last_key_value()];
        let [first, last] = ends.map(|end| end.map(|(frame, _)| *frame));
        if let Some(last) = last.map(i64::from).filter(|last| *last > LAST_FRAME) {
            return Err(beyond("to", last));
        }
        let mut done = Done::new(draft, Vec::new());
        register(draft, &mut done, morph_line(model, blink), &values)?;
        Ok(json!({
            "blinks": blinks.len(),
            "added": done.added,
            "replaced": done.replaced,
            "first_frame": first,
            "last_frame": last,
            "seed": self.seed,
        }))
    }
}

/// Why a VSQ gives no keys.
fn no_lips(stop: Stop, path: &str) -> Fail {
    let (code, at, message, detail) = match stop {
        Stop::Rejected(Reject::NoFace(face)) => {
            let message = "口パクに使うモーフ「あ」「い」「う」「お」がそろっていないモデルです";
            let detail = format!("「{}」がありません", face.name());
            (Code::NotFound, "model", message, Some(detail))
        }
        Stop::Rejected(Reject::SysEx) => {
            let message = "SysEx の入った VSQ は読めません";
            (Code::UnsupportedFile, "path", message, None)
        }
        stop => {
            let detail = format!("{stop:?}");
            (
                Code::UnsupportedFile,
                "path",
                "VSQ として読めません",
                Some(detail),
            )
        }
    };
    let mut e = fail(code, at, message);
    if code == Code::UnsupportedFile {
        *e = e.got(&json!(path));
    }
    e.detail = detail;
    e
}

impl Step for MorphLipSync {
    const NAME: &'static str = "morph.lip_sync";
    const RETURNS: &'static str = "{added:int, replaced:int, by_morph:{あ:int, い:int, う:int, お:int}, dropped:int, last_frame:Frame|null, log:str, log_truncated:bool}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let path = &self.path.0;
        let vsq = load::read(Path::new(path));
        let vsq = vsq.map_err(|e| file_fault("path", &e.path, &e.error))?;
        let model = stand(draft, &self.model)?;
        let names = &draft.tx.doc().pmm.models[model].morph_names;
        let names: Vec<&[u8]> = names.iter().map(|n| n.raw.as_slice()).collect();
        let run = mds_vsq::lip_sync(&vsq, &names);
        let sync = run.outcome.map_err(|stop| no_lips(stop, path))?;
        let mut lips: BTreeMap<usize, (Face, BTreeMap<u32, f32>)> = BTreeMap::new();
        let mut dropped = 0;
        for key in &sync.keys {
            let Ok(frame) = u32::try_from(key.frame) else {
                dropped += 1;
                continue;
            };
            let (_, values) = lips.entry(key.morph).or_insert((key.face, BTreeMap::new()));
            // The last one at a frame stays, as when each is registered in turn.
            values.insert(frame, key.weight);
        }
        let last = lips.values().filter_map(|(_, v)| v.last_key_value());
        let last = last.map(|(frame, _)| *frame).max();
        if let Some(last) = last.map(i64::from).filter(|last| *last > LAST_FRAME) {
            return Err(beyond("path", last));
        }
        let mut done = Done::new(draft, Vec::new());
        let mut by = json!({ "あ": 0, "い": 0, "う": 0, "お": 0 });
        for (morph, (face, values)) in &lips {
            register(draft, &mut done, morph_line(model, *morph), values)?;
            by[face.name()] = values.len().into();
        }
        let log = mds_formats::text::decode_sjis(&run.txt);
        let cut = log.char_indices().nth(LOG).map(|(at, _)| at);
        Ok(json!({
            "added": done.added,
            "replaced": done.replaced,
            "by_morph": by,
            "dropped": dropped,
            "last_frame": last,
            "log": log[..cut.unwrap_or(log.len())],
            "log_truncated": cut.is_some(),
        }))
    }
}

impl Step for MorphShiftLips {
    const NAME: &'static str = "morph.shift_lips";
    const RETURNS: &'static str = "{moved:int, deleted:int, morphs:[Morph], reason?:str}";
    fn outputs(types: &mut Types) {
        shared!(types: Morph);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let model = stand(draft, &self.model)?;
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        let set = match self.pick {
            LipPick::Category => MorphSet::Lip,
            LipPick::KindUv => MorphSet::Uv,
        };
        let lips = 0..sight.morphs(model).len();
        let lips: Vec<_> = lips
            .filter(|&n| lines::in_morph_set(&sight, model, n, set))
            .collect();
        let (mut moved, mut deleted, mut last) = (0, 0, 0);
        for &n in &lips {
            for (_, key) in sight.doc().keys_of(morph_line(model, n)) {
                match i64::from(key.frame()) + self.frames {
                    _ if key.frame() == 0 => {}
                    ..=0 => deleted += 1,
                    to => {
                        moved += 1;
                        last = last.max(to);
                    }
                }
            }
        }
        if last > LAST_FRAME {
            return Err(beyond("frames", last));
        }
        let names = lips.iter().map(|&n| sight.morphs(model).label(n));
        let names: Vec<_> = names.collect();
        let reason = match (lips.is_empty(), self.frames) {
            (true, _) => Some("対象のモーフがありません"),
            (_, 0) => Some("ずらすフレーム数が 0 です"),
            _ if moved + deleted == 0 => {
                Some("対象のモーフに、フレーム 0 のほかのキーがありません")
            }
            _ => None,
        };
        if reason.is_none() {
            let lips: Vec<u32> = lips.iter().map(|&n| n as u32).collect();
            let shift = draft
                .tx
                .bench()
                .shift_morphs(model, &lips, self.frames as i32);
            shift.map_err(keys_fault)?;
        } else {
            (moved, deleted) = (0, 0);
        }
        let mut out = json!({
            "moved": moved,
            "deleted": deleted,
            "morphs": draft.list("morphs", names),
        });
        if let Some(reason) = reason {
            out["reason"] = reason.into();
        }
        Ok(out)
    }
}
