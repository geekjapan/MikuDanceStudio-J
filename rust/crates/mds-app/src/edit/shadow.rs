//! The range of the self shadow.

/// The distance that is stored for the range of the panel.
pub(crate) fn distance(range: f64) -> f32 {
    ((10000.0 - range) / 100000.0) as f32
}
