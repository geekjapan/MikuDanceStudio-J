//! What changes the values of keys and leaves them where they are.

use super::{key_edit, keys_fault, run, Done, Key, Picked, Picks};
use super::{Draft, Fail, Step};
use crate::agent::handles::fail;
use crate::agent::lines;
use crate::agent::sight::Sight;
use mds_agent::args;
use mds_agent::args::{Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{self, CurveEdit, Frame, Model, ScaleReal, ScaleVec, Select, Vec3};
use mds_doc::keys::{AnyKey, Line};
use mds_doc::retarget::KeyOptions;
use mds_doc::{Command, GlobalTrack, Track};
use mds_ops::{BoneScale, CameraScale};
use serde_json::{json, Value};

args! {
    /// 補間曲線の軸。distance と fov はカメラだけ
    pub enum Channel {
        "x" => X,
        "y" => Y,
        "z" => Z,
        "rotation" => Rotation,
        "distance" => Distance,
        "fov" => Fov,
    }
    /// 曲線の写し元のキー
    pub struct CurveFrom {
        /// ボーンかカメラの系列
        track: spec::Track,
        /// ボーンのモデル
        model: Option<Model>,
        /// フレーム
        frame: Frame,
        /// 写す軸。channels の全部に写る。省くと同じ軸どうしで写す
        channel: Option<Channel>,
    }
    /// 条件に合うボーンとカメラのキーの補間曲線を変える
    pub struct KeysCurve where [
        Rule::Exclusive("curve", "from"),
        Rule::AnyOf(&["curve", "from"]),
    ] {
        /// モデルの系列のモデル
        model: Option<Model>,
        /// 変えるキー
        select: Select,
        /// 新しい曲線
        curve: Option<CurveEdit>,
        /// 曲線の写し元
        from: Option<CurveFrom>,
        /// 変える軸。省略は全部
        channels: Option<Vec<Channel>>,
    }
    /// 条件に合うキーの値を、倍率×値+加算で直す。値は keys.get が返すもので計算する
    pub struct KeysScale where [
        Rule::AnyOf(&["position", "rotation_deg", "distance", "fov_deg", "value"]),
    ] {
        /// モデルの系列のモデル
        model: Option<Model>,
        /// 直すキー
        select: Select,
        /// ボーンとカメラの位置
        position: Option<ScaleVec>,
        /// ボーンとカメラの回転、度
        rotation_deg: Option<ScaleVec>,
        /// カメラの距離
        distance: Option<ScaleReal>,
        /// カメラの視野角、度。小数は切り捨てる
        fov_deg: Option<ScaleReal>,
        /// モーフの値
        value: Option<ScaleReal>,
    }
    /// 条件に合うキーのうち、親のないボーンの位置に一定量を足す。tracks に "bone:@root" を渡すとその全部
    pub struct KeysOffsetCenter {
        /// モデル
        model: Option<Model>,
        /// 足すキー
        select: Select,
        /// 足す量、MMD 単位
        offset: Vec3,
    }
    /// 条件に合う剛体付きボーンのキーを、物理 ON か OFF にする
    pub struct KeysPhysics {
        /// モデル
        model: Option<Model>,
        /// 変えるキー
        select: Select,
        /// true は物理 ON
        enabled: bool,
    }
}

/// These act on what they are given, whatever the check boxes of the person say.
const OPTIONS: KeyOptions = KeyOptions {
    auto_interpolation: false,
    physics: true,
};

const CAMERA: Track = Track::Global(GlobalTrack::Camera);

/// Marks the keys of `some`, all of one side, and runs `commands`.
fn on_marked<'p>(
    draft: &mut Draft,
    some: impl Iterator<Item = &'p Picked>,
    commands: impl IntoIterator<Item = Command>,
) -> Result<(), Fail> {
    let held: Vec<_> = some
        .filter(|p| !p.keys.is_empty())
        .map(Picked::held)
        .collect();
    if held.is_empty() {
        return Ok(());
    }
    draft.tx.bench().mark(&held).map_err(keys_fault)?;
    commands
        .into_iter()
        .try_for_each(|command| run(draft, command, OPTIONS))
}

/// The new control points of a curve; `None` leaves one as it is.
type Points = [Option<u8>; 4];

const LINEAR: Points = [Some(20), Some(20), Some(107), Some(107)];

impl CurveFrom {
    /// The curves of the key, by channel. Its model is `model` if it names none.
    fn curves(&self, sight: &Sight, model: &Option<Model>) -> Result<[Option<Points>; 6], Fail> {
        if self.model.is_some() {
            let found = sight.handles.find_model(sight.doc(), &self.model);
            found.map_err(|mut e| {
                e.at = "from.model".into();
                e
            })?;
        }
        let model = self.model.clone().or_else(|| model.clone());
        let line = lines::one_track(sight, &self.track, &model, "from.track")?;
        let one = std::iter::once(&line);
        lines::needs(&self.model, "from.model", one)?;
        let bad = |at, message| Err(fail(Code::BadArgs, at, message));
        if !matches!(line.track, Track::Bone(_) | CAMERA) {
            return bad("from.track", "補間曲線があるのは、ボーンとカメラだけです");
        }
        let frame = self.frame as u32;
        let keys = sight.doc().keys_of(line);
        let mut curves = [None; 6];
        match keys.iter().find(|(_, key)| key.frame() == frame) {
            Some((_, AnyKey::Bone(key))) => {
                for (c, curve) in curves.iter_mut().take(4).enumerate() {
                    *curve = Some([0, 4, 8, 12].map(|row| Some(key.interpolation[row + c])));
                }
            }
            Some((_, AnyKey::Camera(key))) => {
                for (c, curve) in curves.iter_mut().enumerate() {
                    *curve = Some(key.interpolation.map(|row| Some(row[c])));
                }
            }
            _ => {
                let message = "このフレームにキーがありません";
                let mut e = fail(Code::NotFound, "from.frame", message);
                let mut near: Vec<u32> = keys.iter().map(|(_, key)| key.frame()).collect();
                near.sort_by_key(|f| f.abs_diff(frame));
                let near = near.iter().take(5).map(u32::to_string);
                *e = e.got(&json!(frame)).candidates(near);
                return Err(e);
            }
        }
        let Some(channel) = self.channel else {
            return Ok(curves);
        };
        match curves[channel as usize] {
            Some(curve) => Ok([Some(curve); 6]),
            None => bad("from.channel", "ボーンのキーに、この軸はありません"),
        }
    }
}

impl Step for KeysCurve {
    const NAME: &'static str = "keys.curve";
    const RETURNS: &'static str = "KeyEdit";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let has_curves = |_: &Sight, line: Line| matches!(line.track, Track::Bone(_) | CAMERA);
        let mut picks = Picks::new(draft, &self.model, &self.select, has_curves)?;
        let mut wanted = [self.channels.is_none(); 6];
        for channel in self.channels.iter().flatten() {
            wanted[*channel as usize] = true;
        }
        let has_bones = picks.lines.iter().any(|p| p.line.track != CAMERA);
        if self.channels.is_some() && has_bones && (wanted[4] || wanted[5]) {
            let message = "distance と fov はカメラだけの軸です。ボーンとカメラを分けて呼びます";
            return Err(fail(Code::BadArgs, "channels", message));
        }
        // Automatic interpolation computes the curves from the values of the keys.
        let (curves, auto) = match (&self.curve, &self.from) {
            (Some(CurveEdit::Points(points)), _) => {
                ([Some(points.map(|p| p.map(|p| p as u8))); 6], false)
            }
            (_, Some(from)) => {
                let sight = Sight::new(draft.tx.screen(), draft.handles);
                (from.curves(&sight, &self.model)?, false)
            }
            (curve, _) => ([Some(LINEAR); 6], *curve == Some(CurveEdit::Auto)),
        };
        let mut done = Done::new(draft, std::mem::take(&mut picks.skipped));
        for picked in &picks.lines {
            let line = picked.line;
            let places = picked.keys.iter().map(|key| key.place);
            if auto && line.track != CAMERA {
                let lanes = [wanted[0], wanted[1], wanted[2], wanted[3]];
                let places: Vec<_> = places.map(|place| (place, lanes)).collect();
                let made = draft.tx.bench().rebuild_curves(line, &places);
                made.map_err(keys_fault)?;
                continue;
            }
            let places: Vec<_> = places.collect();
            let written = draft.tx.bench().write_curves(line, &places, |c, now| {
                let new = curves[c].filter(|_| wanted[c]);
                let mut points = now;
                for (point, new) in points.iter_mut().zip(new.unwrap_or_default()) {
                    *point = new.unwrap_or(*point);
                }
                points
            });
            written.map_err(keys_fault)?;
        }
        done.count_all(draft, &picks);
        Ok(done.answer(draft, json!({})))
    }
}

/// The same value.
const SAME: ScaleReal = ScaleReal {
    scale: 1.0,
    add: 0.0,
};
const SAME_VEC: ScaleVec = ScaleVec {
    scale: [1.0; 3],
    add: [0.0; 3],
};

impl KeysScale {
    fn fits(&self, line: Line) -> bool {
        let both = self.position.is_some() || self.rotation_deg.is_some();
        match line.track {
            Track::Bone(_) => both,
            Track::Morph(_) => self.value.is_some(),
            CAMERA => both || self.distance.is_some() || self.fov_deg.is_some(),
            _ => false,
        }
    }

    /// Refuses a value for which none of the tracks has a use.
    fn check(&self, lines: &[Line]) -> Result<(), Fail> {
        let is_bone = |track: &Track| matches!(track, Track::Bone(_));
        let is_camera = |track: &Track| *track == CAMERA;
        let is_morph = |track: &Track| matches!(track, Track::Morph(_));
        let has = |is: &dyn Fn(&Track) -> bool| lines.iter().any(|line| is(&line.track));
        let (camera, both) = (has(&is_camera), has(&|t| is_bone(t) || is_camera(t)));
        for (at, given, usable, whose) in [
            ("position", self.position.is_some(), both, "ボーンとカメラ"),
            (
                "rotation_deg",
                self.rotation_deg.is_some(),
                both,
                "ボーンとカメラ",
            ),
            ("distance", self.distance.is_some(), camera, "カメラ"),
            ("fov_deg", self.fov_deg.is_some(), camera, "カメラ"),
            ("value", self.value.is_some(), has(&is_morph), "モーフ"),
        ] {
            if given && !usable && !lines.is_empty() {
                let message = format!("{whose}だけの値です。選んだ系列にはありません");
                return Err(fail(Code::BadArgs, at, &message));
            }
        }
        Ok(())
    }

    /// The new field of view is a whole number from 1 to 125 for every key.
    fn check_fov(&self, draft: &Draft, picks: &Picks) -> Result<(), Fail> {
        let Some(fov) = self.fov_deg.as_ref().filter(|fov| **fov != SAME) else {
            return Ok(());
        };
        let camera = &draft.tx.doc().pmm.camera;
        let mut keys = picks.lines.iter().filter(|p| p.line.track == CAMERA);
        let keys = keys.next().map_or(&[][..], |p| &p.keys);
        for key in keys {
            let now = camera.get(key.place).map_or(0, |key| key.fov);
            let new = now as f32 * fov.scale + fov.add;
            if !(1.0..126.0).contains(&new) {
                let message = "視野角が 1 から 125 度までを外れるキーがあります";
                let mut e = fail(Code::BadArgs, "fov_deg", message);
                e.detail = Some(format!("frame {}: {now} -> {new}", key.frame));
                return Err(e);
            }
        }
        Ok(())
    }
}

/// Refuses values that got too large.
fn finite(draft: &Draft, picks: &Picks) -> Result<(), Fail> {
    for picked in picks.lines.iter().filter(|p| !p.keys.is_empty()) {
        let frames: Vec<u32> = picked.frames();
        let keys = draft.tx.doc().keys_of(picked.line);
        let bad = keys.iter().find(|(_, key)| {
            let ok = |v: &[f32]| v.iter().all(|v| v.is_finite());
            let is_ok = match key {
                AnyKey::Bone(k) => ok(&k.position) && ok(&k.rotation),
                AnyKey::Morph(k) => k.value.is_finite(),
                AnyKey::Camera(k) => ok(&k.eye) && ok(&k.target) && k.distance.is_finite(),
                _ => true,
            };
            !is_ok && frames.binary_search(&key.frame()).is_ok()
        });
        if let Some((_, key)) = bad {
            let message = "値が大きすぎて保存できないキーができます";
            let mut e = fail(Code::BadArgs, "", message);
            e.detail = Some(format!("frame {}", key.frame()));
            return Err(e);
        }
    }
    Ok(())
}

impl Step for KeysScale {
    const NAME: &'static str = "keys.scale";
    const RETURNS: &'static str = "KeyEdit";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let fits = |sight: &Sight, line: Line| {
            let base = matches!((line.track, line.model), (Track::Morph(n), Some(m))
                if lines::is_base(sight, m, n as usize));
            self.fits(line) && !base
        };
        let mut picks = Picks::new(draft, &self.model, &self.select, fits)?;
        let of = picks.lines.iter().map(|p| p.line);
        let all: Vec<Line> = of
            .chain(picks.skipped.iter().map(|(line, _)| *line))
            .collect();
        self.check(&all)?;
        self.check_fov(draft, &picks)?;
        let mut done = Done::new(draft, std::mem::take(&mut picks.skipped));
        let position = self.position.as_ref().unwrap_or(&SAME_VEC);
        let rotation = self.rotation_deg.as_ref().unwrap_or(&SAME_VEC);
        let ([a, b, c], [d, e, f]) = (position.scale, rotation.scale);
        let ([x, y, z], [u, v, w]) = (position.add, rotation.add);
        let bones = Command::MultiplyBone(BoneScale {
            scale: [a, b, c, d, e, f],
            add: [x, y, z, u, v, w],
        });
        let morphs = self.value.as_ref().map(|value| Command::MultiplyMorph {
            scale: value.scale,
            add: value.add,
        });
        let of_model = picks.lines.iter().filter(|p| p.line.model.is_some());
        on_marked(draft, of_model, std::iter::once(bones).chain(morphs))?;
        // The panel shows the distance, and Z of a camera on a bone, with the other sign.
        let distance = self.distance.as_ref().unwrap_or(&SAME);
        let fov = self.fov_deg.as_ref().unwrap_or(&SAME);
        for picked in picks.lines.iter().filter(|p| p.line.track == CAMERA) {
            let p = &draft.tx.doc().pmm;
            let is_tied = |key: &&Key| {
                let tied = p.camera.get(key.place).map_or(-1, |key| key.parent_model);
                p.models.iter().any(|m| i32::from(m.slot) == tied)
            };
            let (tied, free): (Vec<_>, Vec<_>) = picked.keys.iter().partition(is_tied);
            for (keys, z) in [(free, z), (tied, 0.0 - z)] {
                let some = Picked {
                    line: picked.line,
                    keys: keys.into_iter().copied().collect(),
                };
                let command = Command::MultiplyCamera(CameraScale {
                    scale: [a, b, c, d, e, f, distance.scale, fov.scale],
                    add: [x, y, z, u, v, w, 0.0 - distance.add, fov.add],
                });
                on_marked(draft, std::iter::once(&some), [command])?;
            }
        }
        finite(draft, &picks)?;
        done.count_all(draft, &picks);
        Ok(done.answer(draft, json!({})))
    }
}

impl Step for KeysOffsetCenter {
    const NAME: &'static str = "keys.offset_center";
    const RETURNS: &'static str = "KeyEdit";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let is_root = |sight: &Sight, line: Line| {
            matches!((line.track, line.model), (Track::Bone(b), Some(m))
                if sight.is_root(m, b as usize))
        };
        let mut picks = Picks::new(draft, &self.model, &self.select, is_root)?;
        let mut done = Done::new(draft, std::mem::take(&mut picks.skipped));
        let command = Command::CenterPositionBias(self.offset);
        on_marked(draft, picks.lines.iter(), [command])?;
        finite(draft, &picks)?;
        done.count_all(draft, &picks);
        Ok(done.answer(draft, json!({})))
    }
}

impl Step for KeysPhysics {
    const NAME: &'static str = "keys.physics";
    const RETURNS: &'static str = "KeyEdit";
    fn outputs(types: &mut Types) {
        key_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let is_physical = |sight: &Sight, line: Line| {
            matches!((line.track, line.model), (Track::Bone(b), Some(m))
                if sight.is_physical(m, b as usize))
        };
        let mut picks = Picks::new(draft, &self.model, &self.select, is_physical)?;
        let mut done = Done::new(draft, std::mem::take(&mut picks.skipped));
        let command = Command::SetKeyPhysics {
            disabled: !self.enabled,
        };
        on_marked(draft, picks.lines.iter(), [command])?;
        done.count_all(draft, &picks);
        Ok(done.answer(draft, json!({})))
    }
}
