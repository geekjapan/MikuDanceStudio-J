//! `camera.get`.

use super::{
    at_frame, broken_track, differs, has_key, op, project, shared, Fail, Op, Reading, Sight, View,
};
use crate::agent::values::{camera_degrees, degrees, real, reals};
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::spec::Frame;
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_doc::{CameraControls, CenteredCamera, Document};
use mds_scene::frame::Camera;
use mds_scene::track::{evaluate_camera, CameraMode};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<CameraGet>()];

args! {
    /// カメラの現在値、指定フレームの系列の値、画面の視点を返す
    pub struct CameraGet {
        /// 系列を読むフレーム。省略は現在フレーム
        frame: Option<Frame>,
    }
}

impl Reading for CameraGet {
    const NAME: &'static str = "camera.get";
    const RETURNS: &'static str = "{at:{frame:Frame, keyed:bool, value:CameraValue}, current:CameraValue, unregistered:bool, view:ViewValue, follows_model:bool, follow_in_model_mode:bool, mode:model|camera}";
    fn outputs(types: &mut Types) {
        shared!(types: Frame);
        value_type(types);
        view_type(types);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let (doc, now) = (view.doc(), view.editor.current_frame());
        let p = &doc.pmm;
        let frame = self.frame.map_or(now, |f| f as u32);
        // In model mode the same numbers are the view of the person at the window.
        let unregistered = doc.follows_global_keys() && is_unregistered(doc, now)?;
        view.sees([Shown::Camera, Shown::View, Shown::Reference].map(Scope::Shown));
        Ok(json!({
            "at": at_frame(frame, has_key(&p.camera, frame), value(view, &keyed(doc, frame)?)),
            "current": value(view, &current(doc)),
            "unregistered": unregistered,
            "view": view_value(doc),
            "follows_model": doc.camera_follows_selected_model(view.editor.playing()),
            "follow_in_model_mode": p.appearance.follow_camera != 0,
            "mode": project::mode(view),
        }))
    }
}

pub fn value_type(types: &mut Types) {
    shared!(types: Vec3 BoneAt);
    types.insert("CameraValue", "{position:Vec3, rotation_deg:Vec3, distance?:real, fov_deg:real, orthographic:bool, parent:BoneAt|null} — 親があるときの position は [右, 上, 距離] で、distance はない".into());
}

pub fn view_type(types: &mut Types) {
    shared!(types: Vec3);
    types.insert("ViewValue", "{rotation_deg:Vec3, distance:real, offset:[real,real], reference:none|model|bone} — 画面の視点。offset は [右, 上]".into());
}

/// `ViewValue`.
pub fn view_value(doc: &Document) -> Value {
    let (p, controls) = (&doc.pmm, doc.camera_controls());
    let offset = match p.settings.options[0] != 0 {
        true => [0.0; 2],
        false => [p.camera_state[3], p.camera_state[4]],
    };
    json!({
        "rotation_deg": camera_degrees(controls.rotation),
        "distance": real(-controls.distance),
        "offset": reals(&offset),
        "reference": match p.timeline.camera_reference_mode {
            0 => "none",
            1 => "model",
            _ => "bone",
        },
    })
}

fn keyed(doc: &Document, frame: u32) -> Result<Camera, Fail> {
    let keys = &doc.pmm.camera;
    evaluate_camera(keys, f64::from(frame), CameraMode::Seek).ok_or_else(broken_track)
}

fn current(doc: &Document) -> Camera {
    let a = &doc.pmm.appearance;
    let parent = [a.camera_parent_model, a.camera_parent_bone];
    of(doc.camera_controls(), parent)
}

/// The camera `c` on the bone `parent`, a slot and a number.
pub fn of(c: CameraControls, [parent_model, parent_bone]: [i32; 2]) -> Camera {
    Camera {
        position: c.target,
        rotation: c.rotation,
        distance: c.distance,
        fov: c.fov_deg,
        perspective: c.orthographic.into(),
        parent_model,
        parent_bone,
    }
}

/// Whether what is on screen at the frame `now` is not what the keys say.
pub fn is_unregistered(doc: &Document, now: u32) -> Result<bool, Fail> {
    let (shown, keyed) = (current(doc), keyed(doc, now)?);
    // Model mode moves the distance to its center, and stays there when the keys change.
    let as_it_came = |c: CenteredCamera| !is_other(&shown, &of(c.controls, c.parent));
    Ok(is_other(&shown, &keyed)
        && !doc.centered_camera().is_some_and(as_it_came)
        && !doc.centered_by_keys().is_some_and(as_it_came))
}

/// `CameraValue`.
pub fn value(sight: &Sight, c: &Camera) -> Value {
    let parent = sight.bone_at(c.parent_model, c.parent_bone);
    let mut out = json!({
        "position": position(c.position, !parent.is_null()),
        "rotation_deg": camera_degrees(c.rotation),
        "fov_deg": real(c.fov),
        "orthographic": c.perspective != 0,
    });
    if parent.is_null() {
        out["distance"] = real(-c.distance);
    }
    out["parent"] = parent;
    out
}

/// The place of the camera as the panel shows it: from a bone, Z is the distance.
pub(super) fn position([x, y, z]: [f32; 3], parented: bool) -> Value {
    reals(&[x, y, if parented { -z } else { z }])
}

fn is_other(a: &Camera, b: &Camera) -> bool {
    let parent = |c: &Camera| (c.parent_model >= 0).then_some((c.parent_model, c.parent_bone));
    let numbers = |c: &Camera| {
        let ([x, y, z], [u, v, w]) = (c.position, c.rotation);
        // On a bone the picture takes the distance from Z and writes it over that of the key.
        let distance = parent(c).map_or(c.distance, |_| 0.0);
        [x, y, z, u, v, w, distance, c.fov]
    };
    differs(&numbers(a), &numbers(b))
        || (a.perspective != 0) != (b.perspective != 0)
        || parent(a) != parent(b)
}

/// The three angles of a key that is not one of the camera.
pub(super) fn plain_degrees(rotation: [f32; 3]) -> Value {
    rotation.map(degrees).into_iter().collect()
}
