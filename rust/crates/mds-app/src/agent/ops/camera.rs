//! The operations on the camera and on the view of the person. With a frame they write a key there;
//! without one they change what is on screen.

use super::super::edit::scope_name;
use super::super::handles::fail;
use super::super::read::{camera, shared};
use super::super::sight::Sight;
use super::super::values;
use super::keys::{parent_bone, put_key};
use super::pose::{keys_at, with};
use super::{refused, step, Draft, Fail, Op, Step, When};
use crate::edit::camera::slide;
use mds_agent::args;
use mds_agent::args::{Int, Nullable, Real, Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{BoneAt, Frame, Vec3, Vec3Part};
use mds_doc::keys::{Keys, Line};
use mds_doc::retarget::Target;
use mds_doc::scope::Scope;
use mds_doc::{CameraControls, CameraViewPreset, Command, Document, GlobalTrack, Track};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[step::<CameraSet>(), step::<CameraMove>(), step::<ViewSet>()];

args! {
    /// カメラの指定した項目を変える。符号は画面のカメラの欄と同じで、distance は正で手前から見る。省いた項目と null の軸は変えない
    pub struct CameraSet {
        /// 注視点。親があるときは、親ボーンから見た [右, 上, 距離]
        position: Option<Vec3Part>,
        /// 度。360 度を超えてよい
        rotation_deg: Option<Vec3Part>,
        /// 注視点までの距離。正で手前から見る。親があるときは使えず、position の Z で決める
        distance: Option<Real>,
        /// 視野角、度
        fov_deg: Option<Int<1, 125>>,
        /// true は平行投影
        orthographic: Option<bool>,
        /// 追従するボーン。null で外す
        parent: Option<Nullable<BoneAt>>,
        /// モデルモードでも画面をカメラの系列に従わせる。true にすると、未登録のカメラ、照明、セルフ影、重力、アクセサリの値は系列の値に戻る。これだけなら再生中も変えられる
        follow_in_model_mode: Option<bool>,
        /// キーを登録するフレーム。省いた項目はそのフレームの系列の値になる。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// 移動の軸。camera は [画面の右, 上, 奥]、world は position の軸で、親があるときは使えない
    pub enum Space {
        "camera" => Camera,
        "world" => World,
    }
    /// カメラを今の値から動かす。移動が先、回転が後。もう一度呼ぶと、さらに動く
    pub struct CameraMove where [Rule::AnyOf(&["move", "rotate_deg"])] {
        /// 動かす量
        r#move: Option<Vec3>,
        /// rotation_deg に足す角度
        rotate_deg: Option<Vec3>,
        /// move の軸
        space: Space = "camera",
        /// 元の値を読み、キーを登録するフレーム。省くと、登録せずに今の画面の値を変える
        frame: Option<Frame>,
    }
    /// 決まった向き。near_ground は地面の近くから見上げる。reset はモデルモードの視点をカメラの系列に合わせる
    pub enum Preset {
        "front" => Front,
        "back" => Back,
        "top" => Top,
        "left" => Left,
        "right" => Right,
        "bottom" => Bottom,
        "near_ground" => NearGround,
        "reset" => Reset,
    }
    /// 視点の中心。none は原点、model は選択中のモデル、bone は選択中のボーン
    pub enum Reference {
        "none" => None,
        "model" => Model,
        "bone" => Bone,
    }
    /// 編集画面の視点を変える。キーは登録しない。カメラモードではカメラの今の値が変わる
    pub struct ViewSet where [
        Rule::AnyOf(&["preset", "rotation_deg", "distance", "offset", "reference"]),
    ] {
        /// 決まった向き
        preset: Option<Preset>,
        /// 度
        rotation_deg: Option<Vec3Part>,
        /// 中心までの距離
        distance: Option<Real>,
        /// 絵の中心を [右, 上] へずらす量。モデルモードだけ
        offset: Option<[Real; 2]>,
        /// 視点の中心。モデルモードだけで効く
        reference: Option<Reference>,
    }
}

const RETURNS: &str = "CameraEdit";

fn camera_edit(types: &mut Types) {
    shared!(types: Frame);
    camera::value_type(types);
    types.insert("CameraEdit", "{changed:bool, value:CameraValue, key?:{frame:Frame, replaced:bool}, unregistered?:bool, also_changed?:[str]} — also_changed は、頼まれた項目のために一緒に変わったもの".into());
}

fn edited(e: mds_doc::Error) -> Fail {
    refused(e.to_string())
}

/// The camera with the signs of the document, and the slot and the bone that it hangs on.
#[derive(Clone, Copy)]
struct Shot {
    camera: CameraControls,
    parent: [i32; 2],
}

impl Shot {
    /// On the screen or the bench that `doc` is.
    fn shown(doc: &Document) -> Shot {
        let a = &doc.pmm.appearance;
        Shot {
            camera: doc.camera_controls(),
            parent: [a.camera_parent_model, a.camera_parent_bone],
        }
    }

    fn is_tied(&self, doc: &Document) -> bool {
        let models = &doc.pmm.models;
        models.iter().any(|m| i32::from(m.slot) == self.parent[0])
    }

    fn turn_to(&mut self, given: &Vec3Values) {
        let now = self.camera.rotation;
        let all = values::camera_rotation(given.map(|v| v.unwrap_or_default()), now);
        for (axis, given) in given.iter().enumerate() {
            if given.is_some() {
                self.camera.rotation[axis] = all[axis];
            }
        }
    }
}

type Vec3Values = [Option<f32>; 3];

const LINE: Line = Line {
    model: None,
    track: Track::Global(GlobalTrack::Camera),
};

/// The values that a step starts from, with the bench where they are: the track at `frame`, or what
/// is on screen.
fn start(draft: &mut Draft, frame: Option<u32>) -> Result<Shot, Fail> {
    let Some(frame) = frame else {
        draft.tx.here(None).map_err(refused)?;
        return Ok(Shot::shown(draft.tx.doc()));
    };
    draft.tx.at(Target::Scene, frame).map_err(refused)?;
    let Keys::Camera(keys) = keys_at(draft.tx.doc(), LINE, &[frame])? else {
        unreachable!("the track is that of the camera");
    };
    let key = &keys[0];
    Ok(Shot {
        camera: CameraControls {
            target: key.eye,
            rotation: key.target,
            distance: key.distance,
            fov_deg: key.fov as f32,
            orthographic: key.perspective != 0,
        },
        parent: [key.parent_model, key.parent_bone],
    })
}

/// Registers `shot` at `frame`, or leaves it on screen, and gives the result.
fn finish(draft: &mut Draft, shot: Shot, frame: Option<u32>, alone: bool) -> Result<Value, Fail> {
    let more = match frame {
        Some(frame) => {
            let Keys::Camera(mut keys) = keys_at(draft.tx.doc(), LINE, &[frame])? else {
                unreachable!("the track is that of the camera");
            };
            let tied = shot.is_tied(draft.tx.doc());
            let (key, mut c) = (&mut keys[0], shot.camera);
            if tied {
                // As the picture of the window leaves it on screen, from where its key takes it.
                c.distance = c.target[2];
            }
            (key.eye, key.target, key.distance) = (c.target, c.rotation, c.distance);
            (key.fov, key.perspective) = (c.fov_deg as i32, c.orthographic.into());
            [key.parent_model, key.parent_bone] = shot.parent;
            json!({ "key": put_key(draft, LINE, frame, Keys::Camera(keys))? })
        }
        None => {
            if !alone {
                draft.tx.run(shot.camera.into()).map_err(edited)?;
            }
            json!({ "unregistered": is_unregistered(draft.tx.doc())? })
        }
    };
    let sight = Sight::new(draft.tx.doc(), draft.handles);
    let value = camera::value(&sight, &camera::of(shot.camera, shot.parent));
    Ok(with(json!({ "value": value }), more))
}

/// As `camera.get` has it: in model mode the numbers are the view of the person.
fn is_unregistered(doc: &Document) -> Result<bool, Fail> {
    let now = doc.pmm.timeline.current_frame.max(0) as u32;
    Ok(doc.follows_global_keys() && camera::is_unregistered(doc, now)?)
}

/// Tells of a value that is on screen but not in a picture of the camera.
fn warn_of_view(draft: &mut Draft) {
    if !draft.tx.screen().follows_global_keys() {
        let message = "モデルモードなので、rotation_deg と distance は画面の視点を動かし、position は絵に出ません。カメラを決めるなら frame を渡し、視点だけなら view.set を使います";
        draft.warn("VIEW_ONLY", message, None);
    }
}

const NO_DISTANCE: &str = "親があるときの距離は、position の Z で決めます";

fn no_distance(got: f32) -> Fail {
    let mut e = fail(Code::BadArgs, "distance", NO_DISTANCE);
    *e = e.got(&values::real(got));
    e
}

fn not_while_playing(draft: &Draft) -> Result<(), Fail> {
    match draft.beside.playing {
        true => Err(fail(Code::Playing, "", "再生が止まるまで待ちます")),
        false => Ok(()),
    }
}

impl CameraSet {
    /// Hangs the camera on `to`, or takes it off, as the lists of the panel do it. Gives what
    /// changed with it and was not given.
    fn tie(
        &self,
        draft: &mut Draft,
        shot: &mut Shot,
        to: [i32; 2],
    ) -> Result<Vec<&'static str>, Fail> {
        let was = *shot;
        let model = u8::try_from(to[0]).ok();
        let tie = Command::SetCameraParentModel(model);
        draft.tx.run(tie).map_err(edited)?;
        if model.is_some() {
            let bone = Command::SetCameraParentBone(to[1] as u32);
            draft.tx.run(bone).map_err(edited)?;
        }
        let Shot { camera, parent } = Shot::shown(draft.tx.doc());
        let (now, old) = (&mut shot.camera, was.camera);
        (now.target, now.rotation) = (camera.target, camera.rotation);
        now.distance = camera.distance;
        shot.parent = parent;
        let all = |given: &Option<Vec3Values>| given.is_some_and(|v| v.iter().all(Option::is_some));
        let of = [
            ("position", old.target != now.target && !all(&self.position)),
            (
                "rotation_deg",
                old.rotation != now.rotation && !all(&self.rotation_deg),
            ),
            (
                "distance",
                old.distance != now.distance && self.distance.is_none(),
            ),
        ];
        Ok(of.iter().filter(|(_, is)| *is).map(|(at, _)| *at).collect())
    }

    /// Whether anything but the switch for model mode is given.
    fn is_more(&self) -> bool {
        self.position.is_some()
            || self.rotation_deg.is_some()
            || self.distance.is_some()
            || self.fov_deg.is_some()
            || self.orthographic.is_some()
            || self.parent.is_some()
            || self.frame.is_some()
    }
}

impl Step for CameraSet {
    const NAME: &'static str = "camera.set";
    const RETURNS: &'static str = RETURNS;
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        camera_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let more = self.is_more();
        if !more && self.follow_in_model_mode.is_none() {
            return Err(super::pose::nothing_given(""));
        }
        if more {
            not_while_playing(draft)?;
        }
        let sight = Sight::new(draft.tx.screen(), draft.handles);
        let parent = match &self.parent {
            None => None,
            Some(None) => Some([-1, 0]),
            Some(Some(to)) => {
                let to = parent_bone(&sight, to, "parent")?;
                let of = sight.doc().pmm.models.iter();
                let of = of.enumerate().find(|(_, m)| i32::from(m.slot) == to[0]);
                let (of, _) = of.expect("found above");
                if !sight.is_operable(of, to[1] as usize) {
                    let message = "画面の一覧には出ない種類のボーンです。追従はします";
                    draft.warn("PARENT_NOT_LISTED", message, Some("parent"));
                }
                Some(to)
            }
        };
        let mut also: Vec<String> = Vec::new();
        let follows = draft.tx.screen().pmm.appearance.follow_camera != 0;
        if let Some(on) = self.follow_in_model_mode.filter(|on| *on != follows) {
            draft.tx.over_playback();
            draft.tx.here(None).map_err(refused)?;
            let before = draft.tx.doc().clone();
            draft.tx.run(Command::SetFollowCamera(on)).map_err(edited)?;
            let doc = draft.tx.doc();
            let changed = doc.changed_values(&before).into_iter();
            also.extend(changed.map(|v| scope_name(Scope::Shown(v), doc, draft.handles)));
        }
        let frame = self.frame.map(|frame| frame as u32);
        let mut shot = start(draft, frame)?;
        if let Some(to) = parent {
            also.extend(self.tie(draft, &mut shot, to)?.iter().map(|s| (*s).into()));
        }
        let tied = shot.is_tied(draft.tx.doc());
        let c = &mut shot.camera;
        for (axis, given) in self.position.iter().flatten().enumerate() {
            // From a bone, the panel shows Z with the other sign.
            let sign = |v| if axis == 2 && tied { 0.0 - v } else { v };
            c.target[axis] = given.map_or(c.target[axis], sign);
        }
        if let Some(distance) = self.distance {
            if tied {
                return Err(no_distance(distance));
            }
            c.distance = 0.0 - distance;
        }
        c.fov_deg = self.fov_deg.map_or(c.fov_deg, |fov| fov as f32);
        c.orthographic = self.orthographic.unwrap_or(c.orthographic);
        if let Some(rotation) = &self.rotation_deg {
            shot.turn_to(rotation);
        }
        let moves = self.position.is_some() || self.rotation_deg.is_some();
        if frame.is_none() && (moves || self.distance.is_some()) {
            warn_of_view(draft);
        }
        let mut out = finish(draft, shot, frame, !more)?;
        if !also.is_empty() {
            out["also_changed"] = json!(also);
        }
        Ok(out)
    }
}

impl Step for CameraMove {
    const NAME: &'static str = "camera.move";
    const RETURNS: &'static str = RETURNS;
    fn outputs(types: &mut Types) {
        camera_edit(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let frame = self.frame.map(|frame| frame as u32);
        let mut shot = start(draft, frame)?;
        let tied = shot.is_tied(draft.tx.doc());
        let world = self.space == Space::World;
        if tied && world {
            let message = "親があるときの移動は、画面の軸だけです。space を camera にします";
            return Err(fail(Code::BadArgs, "space", message));
        }
        if let Some(way) = self.r#move {
            slide(&mut shot.camera, way, tied || world);
        }
        if let Some([x, y, z]) = self.rotate_deg {
            let turn = values::camera_rotation([x, y, z], [0.0; 3]);
            let axes = shot.camera.rotation.iter_mut().zip(turn);
            axes.for_each(|(axis, turn)| *axis += turn);
        }
        let c = &shot.camera;
        let rotation = c.rotation.map(f32::to_degrees);
        for (at, values) in [("move", c.target), ("rotate_deg", rotation)] {
            if !values.iter().all(|v| v.is_finite()) {
                let message = "足すと、値が大きすぎて保存できません";
                return Err(fail(Code::BadArgs, at, message));
            }
        }
        if frame.is_none() {
            warn_of_view(draft);
        }
        finish(draft, shot, frame, false)
    }
}

impl ViewSet {
    fn turn(&self, draft: &mut Draft, preset: &Preset, camera_mode: bool) -> Result<(), Fail> {
        let look = |preset| Command::ResetViewPreset {
            preset,
            playing: draft.beside.playing,
        };
        let command = match preset {
            Preset::Front => look(CameraViewPreset::Front),
            Preset::Back => look(CameraViewPreset::Back),
            Preset::Top => look(CameraViewPreset::Top),
            Preset::Left => look(CameraViewPreset::Left),
            Preset::Right => look(CameraViewPreset::Right),
            // That button of the window does something else in model mode.
            Preset::Bottom if camera_mode => look(CameraViewPreset::Bottom),
            Preset::Bottom | Preset::NearGround => Command::NumpadViewPreset(1),
            Preset::Reset => Command::NumpadViewPreset(0),
        };
        draft.tx.view(command).map_err(edited)?;
        if *preset == Preset::Bottom {
            let mut camera = draft.tx.doc().camera_controls();
            CameraViewPreset::Bottom.apply(&mut camera);
            draft.tx.run(camera.into()).map_err(edited)?;
        }
        Ok(())
    }
}

impl Step for ViewSet {
    const NAME: &'static str = "view.set";
    const RETURNS: &'static str = "{changed:bool, mode:model|camera, view:ViewValue, unregistered?:bool, no_effect_because?:follows_model}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        camera::view_type(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        draft.tx.over_playback();
        draft.tx.here(None).map_err(refused)?;
        let doc = draft.tx.doc();
        let camera_mode = doc.pmm.settings.options[0] != 0;
        let bad = |at, message| Err(fail(Code::BadArgs, at, message));
        if camera_mode {
            if self.offset.is_some() {
                return bad(
                    "offset",
                    "カメラモードでは使えません。平行に動かすには camera.move に move を渡します",
                );
            }
            if self.preset == Some(Preset::Reset) {
                return bad("preset", "reset はモデルモードだけで使えます");
            }
            if let Some(distance) = self.distance.filter(|_| Shot::shown(doc).is_tied(doc)) {
                return Err(no_distance(distance));
            }
        }
        if self.preset == Some(Preset::NearGround) {
            not_while_playing(draft)?;
        }
        let mut out = json!({ "mode": if camera_mode { "camera" } else { "model" } });
        if !camera_mode && doc.camera_follows_selected_model(draft.beside.playing) {
            out["view"] = camera::view_value(doc);
            out["no_effect_because"] = "follows_model".into();
            return Ok(out);
        }
        if let Some(reference) = &self.reference {
            let mode = match reference {
                Reference::None => 0,
                Reference::Model => 1,
                Reference::Bone => 2,
            };
            let command = Command::SetCameraReference(mode);
            draft.tx.view(command).map_err(edited)?;
        }
        if let Some(preset) = &self.preset {
            self.turn(draft, preset, camera_mode)?;
        }
        let mut shot = Shot::shown(draft.tx.doc());
        if let Some(rotation) = &self.rotation_deg {
            shot.turn_to(rotation);
        }
        if let Some(distance) = self.distance {
            shot.camera.distance = 0.0 - distance;
        }
        draft.tx.run(shot.camera.into()).map_err(edited)?;
        if let Some(offset) = self.offset {
            let command = Command::SetViewOffset(offset);
            draft.tx.view(command).map_err(edited)?;
        }
        let doc = draft.tx.doc();
        out["view"] = camera::view_value(doc);
        if doc.follows_global_keys() {
            out["unregistered"] = is_unregistered(doc)?.into();
        }
        Ok(out)
    }
}
