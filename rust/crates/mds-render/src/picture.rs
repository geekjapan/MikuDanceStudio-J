//! Where the background picture of a PMM goes.
//!
//! The C++ app places the picture quad in the pixels of its main window's viewport, using a fixed
//! coordinate width of 1280 at PMM load (golden2 README, "Notes for render2"); its frame dump then draws that
//! quad into the 640x360 output unchanged, so the golden image depends on the host's window.
//! [`PictureQuad::in_viewport`] is that placement, checked against the `picture` line of
//! `tests/fixtures/rust/golden2/background.edge.txt`; golden2 `background-0.png` shows the picture
//! at exactly that rectangle of output pixels, and [`crate::Stage::picture`] draws it there.
//! [`PictureQuad::to_output`] maps it from the viewport onto an output picture of any size, for a
//! caller that wants the picture to follow the view instead.

/// メインウィンドウの背景の座標系。出力解像度を変更してもこの幅を使う。
pub const OVERLAY_WIDTH: u32 = 1280;

/// A picture quad: left, top, right, bottom in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PictureQuad {
    pub rect: [f32; 4],
}

impl PictureQuad {
    /// `ComputeOverlayRect` の通常ウィンドウ。画像の寸法と移動量を同じ倍率で変換する。
    pub fn in_viewport(
        width: u32,
        height: u32,
        scale: f32,
        offset: [i32; 2],
        viewport: [f32; 4],
        reference_width: u32,
    ) -> PictureQuad {
        let [left, top, right, _] = viewport;
        // ウィンドウ更新時に viewScale を一度 float に丸め、四隅の計算は double で行う。
        let view_scale =
            ((f64::from(right) - f64::from(left)) * 1.2 / f64::from(reference_width)) as f32;
        let ratio = f64::from(view_scale);
        let k = f64::from(1.2f32);
        let x = f64::from(left) + f64::from(offset[0]) * ratio / k - 1.0;
        let y = f64::from(top) + f64::from(offset[1]) * ratio / k - 1.0;
        let right = f64::from(width) * f64::from(scale) * ratio / k + x + 1.0;
        let bottom = f64::from(height) * f64::from(scale) * ratio / k + y + 1.0;
        PictureQuad {
            rect: [x, y, right, bottom].map(|v| v as f32),
        }
    }

    /// The quad moved from `viewport` onto an output of `width` x `height` pixels that shows the
    /// same view.
    pub fn to_output(&self, viewport: [f32; 4], width: u32, height: u32) -> PictureQuad {
        let [l, t, r, b] = viewport;
        let sx = width as f32 / (r - l);
        let sy = height as f32 / (b - t);
        let [x0, y0, x1, y1] = self.rect;
        PictureQuad {
            rect: [(x0 - l) * sx, (y0 - t) * sy, (x1 - l) * sx, (y1 - t) * sy],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The probe line: offset x, y, scale, picture width, height, an unused value, the viewport
    /// (left, top, right, bottom), the output size, the quad, and six rhw values.
    #[test]
    fn placement_matches_the_probe() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/rust/golden2/background.edge.txt");
        let text = std::fs::read_to_string(path).unwrap();
        let line = text
            .lines()
            .find(|l| l.split(' ').nth(1) == Some("picture"))
            .expect("a picture line");
        let v: Vec<f32> = line
            .split(' ')
            .skip(2)
            .map(|w| w.parse().unwrap())
            .collect();
        let viewport = [v[6], v[7], v[8], v[9]];
        let quad = PictureQuad::in_viewport(
            v[3] as u32,
            v[4] as u32,
            v[2],
            [v[0] as i32, v[1] as i32],
            viewport,
            OVERLAY_WIDTH,
        );
        assert_eq!(quad.rect, [v[12], v[13], v[14], v[15]]);
        let out = quad.to_output(viewport, v[10] as u32, v[11] as u32);
        let want = [-0.28, -0.28, 80.0, 45.046];
        for (got, want) in out.rect.iter().zip(want) {
            assert!((got - want).abs() < 0.01, "{:?}", out.rect);
        }
    }
}
