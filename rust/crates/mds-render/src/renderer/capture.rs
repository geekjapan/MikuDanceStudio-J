//! CaptureAccessoryScreenTexture は描画後に更新する。screen.bmp が読むのは前回の結果。
use super::{Renderer, COLOR_FORMAT, PICTURE_TEXTURE};
use wgpu::{CommandEncoder, Device, Extent3d, TextureUsages as Usage, TextureView};

pub(super) struct Capture {
    pub display: TextureView,
    source: TextureView,
    blitter: wgpu::util::TextureBlitter,
}

fn region(mode: i32, w: u32, h: u32) -> (wgpu::Origin3d, Extent3d) {
    let (mut x, mut y, mut right, mut bottom) = (0, 0, w, h);
    if mode == 2 {
        let (width, height) = (f64::from(w), f64::from(h));
        let target = height * 4.0 / 3.0;
        if target < width {
            x = ((width - target) * 0.5) as u32;
            right = ((width + target) * 0.5) as u32;
        } else {
            let target = width * 0.75;
            y = ((height - target) * 0.5) as u32;
            bottom = ((height + target) * 0.5) as u32;
        }
    }
    (
        wgpu::Origin3d { x, y, z: 0 },
        Extent3d {
            width: (right - x).max(1),
            height: (bottom - y).max(1),
            depth_or_array_layers: 1,
        },
    )
}

fn surface(device: &Device, size: Extent3d, usage: Usage) -> TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("screen.bmp"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: usage | Usage::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

impl Renderer {
    pub(super) fn capture(
        &mut self,
        mode: i32,
        target: &TextureView,
        encoder: &mut CommandEncoder,
    ) {
        let texture = target.texture();
        let (origin, size) = region(mode, texture.width(), texture.height());
        let layer = self.capture.get_or_insert_with(|| Capture {
            source: surface(&self.device, size, Usage::COPY_DST),
            display: surface(
                &self.device,
                Extent3d {
                    width: PICTURE_TEXTURE.0,
                    height: PICTURE_TEXTURE.1,
                    depth_or_array_layers: 1,
                },
                Usage::RENDER_ATTACHMENT,
            ),
            blitter: wgpu::util::TextureBlitterBuilder::new(&self.device, COLOR_FORMAT)
                .sample_type(wgpu::FilterMode::Linear)
                .build(),
        });
        if layer.source.texture().size() != size {
            layer.source = surface(&self.device, size, Usage::COPY_DST);
        }
        let mut copy = texture.as_image_copy();
        copy.origin = origin;
        encoder.copy_texture_to_texture(copy, layer.source.texture().as_image_copy(), size);
        layer
            .blitter
            .copy(&self.device, encoder, &layer.source, &layer.display);
    }

    pub(super) fn capture_target(&self, target: &TextureView, mode: i32) -> Option<TextureView> {
        (matches!(mode, 1 | 2) && !target.texture().usage().contains(Usage::COPY_SRC)).then(|| {
            surface(
                &self.device,
                target.texture().size(),
                Usage::COPY_SRC | Usage::RENDER_ATTACHMENT,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn capture_bounds_truncate_each_side_separately() {
        for (mode, w, h, rect) in [
            (1, 1920, 1080, [0, 0, 1920, 1080]),
            (2, 1920, 1080, [240, 0, 1680, 1080]),
            (2, 640, 480, [0, 0, 640, 480]),
            (2, 480, 640, [0, 140, 480, 500]),
            (2, 800, 451, [99, 0, 700, 451]),
            (2, 401, 600, [0, 149, 401, 450]),
            (2, 1, 1, [0, 0, 1, 1]),
        ] {
            let (p, s) = super::region(mode, w, h);
            assert_eq!([p.x, p.y, p.x + s.width, p.y + s.height], rect);
        }
    }
}
