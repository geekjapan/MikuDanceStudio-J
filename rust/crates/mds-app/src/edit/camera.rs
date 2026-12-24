//! How far a move takes the camera. The window takes the way from the pixels of a drag.

use mds_doc::CameraControls as Camera;
use mds_math::Mat4;

/// Moves the target by `way`: along the axes of the world (`global`, or with a camera parent), or
/// along those of the camera, right, up and into the picture.
pub(crate) fn slide(camera: &mut Camera, way: [f32; 3], global: bool) {
    if global {
        // To add 0 would take the sign off a stored -0.
        let moved = camera.target.iter_mut().zip(way);
        for (at, way) in moved.filter(|(_, way)| *way != 0.0) {
            *at += way;
        }
        return;
    }
    let [pitch, yaw, roll] = camera.rotation;
    let r = Mat4::multiply(&Mat4::rotation_z(-roll), &Mat4::rotation_x(-pitch));
    let r = Mat4::multiply(&r, &Mat4::rotation_y(-yaw)).0;
    for j in 0..3 {
        camera.target[j] += way[0] * r[j] + way[1] * r[4 + j] + way[2] * r[8 + j] + r[12 + j];
    }
}
