//! View edits made by the mouse handlers in `src/app/pump_navigation.cpp`.

use crate::{CameraControls as Camera, Command, Document};
use mds_math::Mat4;

/// The modifier keys as the pump reads them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
}

impl Modifiers {
    fn pan_scale(self) -> f32 {
        if self.shift {
            0.5
        } else if self.ctrl {
            0.005
        } else {
            0.05
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DragButton {
    Right,
    Middle,
}

impl Document {
    /// The bone edit hold gate in `ConsumeRightButtonDrag`.
    pub fn camera_follows_selected_model(&self, playing: bool) -> bool {
        let appearance = &self.pmm.appearance;
        appearance.camera_parent_model >= 0
            && appearance.camera_parent_model == i32::from(self.pmm.selected_model_slot)
            && appearance.follow_camera != 0
            && !playing
    }

    /// Whether the picture takes the distance and the offset of the view from where the camera is on
    /// its parent ([`Document::prepare_camera_frame`]), whatever they are.
    pub(crate) fn is_seen_from_parent(&self) -> bool {
        let parent = self.pmm.appearance.camera_parent_model;
        let mut models = self.pmm.models.iter();
        models.any(|m| i32::from(m.slot) == parent)
            && (self.camera_mode() || self.camera_follows_selected_model(false))
    }

    /// The view edit made by one held-button pass of the viewport pump.
    pub fn viewport_drag(
        &self,
        button: DragButton,
        dx: i32,
        dy: i32,
        modifiers: Modifiers,
        playing: bool,
    ) -> Option<Command> {
        if !self.camera_mode() {
            if button == DragButton::Right && self.camera_follows_selected_model(playing) {
                return None;
            }
            let pan = match button {
                DragButton::Middle => Some(modifiers.pan_scale()),
                DragButton::Right if modifiers.shift => Some(0.1),
                _ => None,
            };
            if let Some(scale) = pan {
                let s = &self.pmm.camera_state;
                return Some(Command::SetViewOffset([
                    s[3] - dx as f32 * scale,
                    s[4] + dy as f32 * scale,
                ]));
            }
        }
        let mut camera = self.camera_controls();
        match button {
            DragButton::Right => right_drag(&mut camera, dx, dy, modifiers),
            DragButton::Middle if self.pmm.appearance.camera_parent_model >= 0 => {
                parent_middle_drag(&mut camera, dx, dy, modifiers)
            }
            DragButton::Middle => middle_drag(&mut camera, dx, dy, modifiers),
        }
        Some(camera.into())
    }
}

/// Right-button drag (x86 0x470BF5): Ctrl dollies, anything else orbits (in camera mode Shift
/// does not pan: that branch is model mode only). `dx`, `dy` are the cursor move of the pass in
/// pixels.
pub fn right_drag(camera: &mut Camera, dx: i32, dy: i32, m: Modifiers) {
    const PAN: f32 = 0.1;
    const ROTATE: f32 = 0.01;
    if m.ctrl {
        camera.distance -= dy as f32 * PAN;
    } else {
        camera.rotation[1] -= dx as f32 * ROTATE;
        camera.rotation[0] -= dy as f32 * ROTATE;
    }
}

/// Middle-button pan of the free camera (`PanCameraPosition`, x64 0x44DCAC): the move turned by
/// `RotZ(-roll) * RotX(pitch) * RotY(yaw)` into the camera position, with z subtracted.
pub fn middle_drag(camera: &mut Camera, dx: i32, dy: i32, m: Modifiers) {
    let scale = m.pan_scale();
    let [pitch, yaw, roll] = camera.rotation;
    let r = Mat4::multiply(&Mat4::rotation_x(pitch), &Mat4::rotation_y(yaw));
    let r = Mat4::multiply(&Mat4::rotation_z(-roll), &r).0;
    let (rx, ry) = (-(dx as f32), dy as f32);
    let p = &mut camera.target;
    p[0] += rx * r[0] * scale + ry * r[4] * scale + r[12];
    p[1] += rx * r[1] * scale + ry * r[5] * scale + r[13];
    p[2] -= rx * r[2] * scale + ry * r[6] * scale + r[14];
}

/// Parented MMB uses raw camera depth and FOV (`pump_navigation.cpp:191`).
pub fn parent_middle_drag(camera: &mut Camera, dx: i32, dy: i32, m: Modifiers) {
    let pixel_scale = if m.shift {
        2e-4
    } else if m.ctrl {
        2e-6
    } else {
        2e-5
    };
    let depth = camera.target[2].abs();
    let factor = if depth <= 0.3 { 10.0 } else { depth.max(1.0) };
    camera.target[0] -= dx as f32 * pixel_scale * factor * camera.fov_deg;
    camera.target[1] += dy as f32 * pixel_scale * factor * camera.fov_deg;
}
