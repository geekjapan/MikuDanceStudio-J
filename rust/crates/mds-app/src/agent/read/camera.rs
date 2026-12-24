//! `camera.get`.

use super::{
    at_frame, broken_track, differs, has_key, op, project, shared, Fail, Op, Reading, View,
};
use crate::agent::sight::Sight;
use crate::agent::values::{camera_degrees, degrees, real, reals};
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::spec::Frame;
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
        shared!(types: Frame Vec3 BoneAt);
        types.insert("CameraValue", "{position:Vec3, rotation_deg:Vec3, distance?:real, fov_deg:real, orthographic:bool, parent:BoneAt|null} — 親があるときの position は [右, 上, 距離] で、distance はない".into());
        types.insert("ViewValue", "{rotation_deg:Vec3, distance:real, offset:[real,real], reference:none|model|bone} — 画面の視点。offset は [右, 上]".into());
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let (doc, now) = (view.doc(), view.editor.current_frame());
        let p = &doc.pmm;
        let frame = self.frame.map_or(now, |f| f as u32);
        let controls = doc.camera_controls();
        // In model mode the same numbers are the view of the person at the window.
        let camera_mode = p.settings.options[0] != 0;
        let unregistered = camera_mode && is_unregistered(view)?;
        let offset = match camera_mode {
            true => [0.0; 2],
            false => [p.camera_state[3], p.camera_state[4]],
        };
        let [x, y, z] = controls.rotation;
        Ok(json!({
            "at": at_frame(frame, has_key(&p.camera, frame), value(view, &keyed(view, frame)?)),
            "current": value(view, &current(view)),
            "unregistered": unregistered,
            "view": {
                "rotation_deg": camera_degrees([x, y, z]),
                "distance": real(-controls.distance),
                "offset": reals(&offset),
                "reference": match p.timeline.camera_reference_mode {
                    0 => "none",
                    1 => "model",
                    _ => "bone",
                },
            },
            "follows_model": doc.camera_follows_selected_model(view.editor.playing()),
            "follow_in_model_mode": p.appearance.follow_camera != 0,
            "mode": project::mode(view),
        }))
    }
}

fn keyed(sight: &Sight, frame: u32) -> Result<Camera, Fail> {
    let keys = &sight.doc().pmm.camera;
    evaluate_camera(keys, f64::from(frame), CameraMode::Seek).ok_or_else(broken_track)
}

fn current(sight: &Sight) -> Camera {
    let controls = sight.doc().camera_controls();
    let parent = &sight.doc().pmm.appearance;
    Camera {
        position: controls.target,
        rotation: controls.rotation,
        distance: controls.distance,
        fov: controls.fov_deg,
        perspective: controls.orthographic.into(),
        parent_model: parent.camera_parent_model,
        parent_bone: parent.camera_parent_bone,
    }
}

/// Whether what is on screen is not what the keys say.
pub fn is_unregistered(sight: &Sight) -> Result<bool, Fail> {
    Ok(is_other(&current(sight), &keyed(sight, sight.frame())?))
}

/// `CameraValue`.
fn value(view: &View, c: &Camera) -> Value {
    let parent = view.bone_at(c.parent_model, c.parent_bone);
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
    let numbers = |c: &Camera| {
        let ([x, y, z], [u, v, w]) = (c.position, c.rotation);
        [x, y, z, u, v, w, c.distance, c.fov]
    };
    let parent = |c: &Camera| (c.parent_model >= 0).then_some((c.parent_model, c.parent_bone));
    differs(&numbers(a), &numbers(b))
        || (a.perspective != 0) != (b.perspective != 0)
        || parent(a) != parent(b)
}

/// The three angles of a key that is not one of the camera.
pub(super) fn plain_degrees(rotation: [f32; 3]) -> Value {
    rotation.map(degrees).into_iter().collect()
}
