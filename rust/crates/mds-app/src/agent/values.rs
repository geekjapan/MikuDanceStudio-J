//! The numbers of the document as JSON, with the units and signs of the panels.

use crate::edit::bodies::PI_SHORT;
use crate::edit::shadow;
use crate::ui::camera_panel::{euler_degrees, PI_READOUT};
use mds_math::Quat;
use serde_json::{json, Value};
use std::f32::consts::PI;
use std::path::Path;

/// Whole numbers without `.0`.
fn number(v: f64) -> Value {
    match v.fract() == 0.0 && v.abs() < 1e15 {
        true => json!(v as i64),
        false => json!(v),
    }
}

/// The shortest decimal that reads back as `v`.
pub fn real(v: f32) -> Value {
    v.to_string().parse().map_or(Value::Null, number)
}

pub fn reals(v: &[f32]) -> Value {
    v.iter().map(|&v| real(v)).collect()
}

/// A path as text. On Unix a name may be no UTF-8, as old archives leave it, which `json!` does
/// not take: the bytes that are none show as `�`.
pub fn path(path: &Path) -> Value {
    path.to_string_lossy().into()
}

/// The shortest number near `exact` that `back` turns into `stored`.
fn shortest(exact: f64, stored: f32, back: impl Fn(f64) -> f32) -> Value {
    let short = (0..15).map(|digits| {
        let scale = 10f64.powi(digits);
        (exact * scale).round() / scale
    });
    let mut same = short.filter(|&v| back(v) == stored);
    number(same.next().unwrap_or(exact))
}

/// `radians` in the degrees that the panels turn back into them.
pub fn degrees(radians: f32) -> Value {
    let exact = f64::from(radians) / PI_READOUT * 180.0;
    shortest(exact, radians, |d| (d / 180.0 * PI_READOUT) as f32)
}

/// As [`degrees`] for the physics model dialog, which has another π and works in `f32`.
pub fn dialog_degrees(rotation: [f32; 3]) -> Value {
    let one = |radians: f32| {
        let exact = f64::from(radians).to_degrees();
        shortest(exact, radians, |d| from_dialog(d as f32, PI))
    };
    rotation.map(one).into_iter().collect()
}

/// `f32` degrees to radians as the physics model dialog turns them, by its π for the value.
fn from_dialog(degrees: f32, pi: f32) -> f32 {
    degrees / 180.0 * pi
}

/// As [`dialog_degrees`] for the limits of a joint, where the dialog reads the Y axis with a
/// shorter π. A file from elsewhere has the longer one there, too.
pub fn limit_degrees(rotation: [f32; 3]) -> Value {
    let mut degrees = dialog_degrees(rotation);
    let y = f64::from(rotation[1]) / f64::from(PI_SHORT) * 180.0;
    let y = shortest(y, rotation[1], |d| from_dialog(d as f32, PI_SHORT));
    if y.to_string().len() < degrees[1].to_string().len() {
        degrees[1] = y;
    }
    degrees
}

/// The radians for `given` degrees of the physics model dialog. `now` where nothing is given or
/// where it shows as this.
pub fn dialog_radians(given: [Option<f32>; 3], now: [f32; 3]) -> [f32; 3] {
    dialog_axes(given, now, dialog_degrees(now), [PI; 3])
}

/// The same for the limits of a joint.
pub fn limit_radians(given: [Option<f32>; 3], now: [f32; 3]) -> [f32; 3] {
    dialog_axes(given, now, limit_degrees(now), [PI, PI_SHORT, PI])
}

fn dialog_axes(given: [Option<f32>; 3], now: [f32; 3], shown: Value, pi: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|axis| match given[axis] {
        Some(degrees) if !is_shown(&shown[axis], degrees) => from_dialog(degrees, pi[axis]),
        _ => now[axis],
    })
}

/// `rotation` in degrees, with the sign of the camera panel: X goes the other way.
pub fn camera_degrees([x, y, z]: [f32; 3]) -> Value {
    json!([degrees(-x), degrees(y), degrees(z)])
}

/// The rotation of a bone in the degrees of the bone readout.
pub fn bone_degrees(rotation: [f32; 4]) -> Value {
    reals(&shown_rotation(rotation))
}

/// What the bone readout shows of it.
pub fn shown_rotation(rotation: [f32; 4]) -> [f32; 3] {
    let length = rotation.iter().map(|v| v * v).sum::<f32>();
    // The readout has no angles for the longer ones, which old files hold.
    let rotation = match (length - 1.0).abs() > 1e-3 {
        true => Quat(rotation).normalize().0,
        false => rotation,
    };
    euler_degrees(rotation)
}

/// What a caller means with a number that came as `f32`: 0.1, not 0.10000000149011612.
pub fn typed(v: f32) -> f64 {
    v.to_string().parse().unwrap_or(v.into())
}

/// Whether `shown` is what a caller gives back as `given`.
fn is_shown(shown: &Value, given: f32) -> bool {
    shown.as_f64().is_some_and(|shown| shown as f32 == given)
}

/// The radians for `given` degrees. `now` when it shows as these.
pub fn radians(given: f32, now: f32) -> f32 {
    match is_shown(&degrees(now), given) {
        true => now,
        false => (typed(given) / 180.0 * PI_READOUT) as f32,
    }
}

/// The rotation of a camera key for the degrees of the camera panel. `now` where it shows as these.
pub fn camera_rotation([x, y, z]: [f32; 3], [u, v, w]: [f32; 3]) -> [f32; 3] {
    let x = match is_shown(&degrees(-u), x) {
        true => u,
        false => 0.0 - radians(x, 0.0),
    };
    [x, radians(y, v), radians(z, w)]
}

/// The rotation of a bone for the degrees of the bone readout. `now` when it shows as these.
pub fn bone_rotation(given: [f32; 3], now: [f32; 4]) -> [f32; 4] {
    match shown_rotation(now) == given {
        true => now,
        false => mds_doc::bone_rotation(given),
    }
}

/// `q` as a rotation, `None` when it is too short to be one. One of the right length stays as it
/// is, so that what a reading gave comes back unchanged.
pub fn unit(q: [f32; 4]) -> Option<[f32; 4]> {
    match q.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() {
        n if (n - 1.0).abs() <= 1e-3 => Some(q),
        n if n > 1e-12 && n.is_finite() => {
            let scale = n.sqrt();
            let q = q.map(|v| (f64::from(v) / scale) as f32);
            Some(Quat(q).normalize().0)
        }
        _ => None,
    }
}

/// The distance of a self shadow key for the range of the panel. `now` when it shows as this.
pub fn shadow_distance(range: f32, now: f32) -> f32 {
    match is_shown(&shadow_range(now), range) {
        true => now,
        false => shadow::distance(typed(range)),
    }
}

/// The shadow range of the panel.
pub fn shadow_range(distance: f32) -> Value {
    // The panel stores `(10000 - range) / 100000` as an `f32`: five digits come back.
    let range = 10000.0 - f64::from(distance) * 100000.0;
    number((range * 1000.0).round() / 1000.0)
}

/// The opacity in a byte that also holds whether the accessory is visible.
pub fn opacity(byte: u8) -> f32 {
    (100 - i32::from(byte >> 1)) as f32 / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short_and_read_back_as_the_same_value() {
        assert_eq!(real(0.1).to_string(), "0.1");
        assert_eq!(real(-45.0).to_string(), "-45");
        assert_eq!(real(-0.0).to_string(), "0");
        assert_eq!(real(f32::NAN), Value::Null);
        for v in [1.0e-7, 3.402e38, 16_777_217.0, 0.33333334f32] {
            assert_eq!(real(v).as_f64().unwrap() as f32, v);
        }
    }

    #[test]
    fn degrees_go_back_to_the_stored_radians() {
        for tenths in -7200..7200 {
            let stored = (f64::from(tenths) / 10.0 / 180.0 * PI_READOUT) as f32;
            assert_eq!(degrees(stored), number(f64::from(tenths) / 10.0));
        }
        for radians in [1.0e-6f32, 0.123_456_79, -3.0, 40.0] {
            let shown = degrees(radians).as_f64().unwrap();
            assert_eq!((shown / 180.0 * PI_READOUT) as f32, radians);
        }
    }

    #[test]
    fn a_shadow_range_is_the_one_that_was_typed() {
        for range in [0.0, 12.5, 8875.0, 9999.0] {
            let stored = ((10000.0 - range) / 100000.0) as f32;
            assert_eq!(shadow_range(stored), number(range));
        }
    }
}
