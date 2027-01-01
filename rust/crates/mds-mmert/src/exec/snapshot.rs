//! 主画面の ScriptExternal。描画中の退避先だけを再利用し、効果のテクスチャと深度は
//! その効果に残す。MmeSnapshotMainTargets と MmeRefreshMainSaveFromLive に対応。
use super::{Device, Gpu, SceneTarget, Surface, MAIN, MAIN_DEPTH_SURFACE};
use crate::resource::COLOR_USAGE;
use std::collections::HashMap;
use wgpu::{Texture, TextureFormat};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Color(usize),
    Depth,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    slot: Slot,
    format: TextureFormat,
    d3d_format: u32,
    exact: Option<(u32, u32)>,
    samples: u32,
}

impl Key {
    fn new(slot: Slot, source: &Surface, exact: Option<(u32, u32)>, samples: u32) -> Self {
        Self {
            slot,
            format: source.format,
            d3d_format: source.d3d_format,
            exact,
            samples,
        }
    }
}

struct Cached {
    texture: Texture,
    active: bool,
}

#[derive(Default)]
pub(crate) struct SnapshotCache {
    entries: HashMap<Key, Cached>,
    failed: bool,
}

impl SnapshotCache {
    pub(crate) fn end_frame(&mut self, edit_mode: bool) {
        self.entries.retain(|_, entry| {
            let active = std::mem::take(&mut entry.active);
            active || !edit_mode
        });
    }

    fn acquire(
        &mut self,
        gpu: &Gpu,
        key: Key,
        size: (u32, u32),
        persistent: Option<&Surface>,
    ) -> Result<(Texture, bool), String> {
        let fits = |t: &Texture| {
            (t.width(), t.height()) == size
                && t.format() == key.format
                && t.sample_count() == key.samples
        };
        if let Some(cached) = self.entries.get_mut(&key) {
            if fits(&cached.texture) {
                cached.active = true;
                return Ok((cached.texture.clone(), false));
            }
            self.entries.remove(&key);
        }
        if let Some(s) = persistent.filter(|s| s.d3d_format == key.d3d_format && fits(&s.texture)) {
            return Ok((s.texture.clone(), true));
        }
        let oom = gpu.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let internal = gpu.device.push_error_scope(wgpu::ErrorFilter::Internal);
        let validation = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("MME snapshot"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: key.samples,
            dimension: wgpu::TextureDimension::D2,
            format: key.format,
            usage: match key.slot {
                Slot::Color(_) if key.samples == 1 => COLOR_USAGE,
                Slot::Color(_) => wgpu::TextureUsages::RENDER_ATTACHMENT,
                Slot::Depth => wgpu::TextureUsages::RENDER_ATTACHMENT,
            },
            view_formats: &[],
        });
        let errors = [validation, internal, oom].map(|scope| pollster::block_on(scope.pop()));
        if let Some(error) = errors.into_iter().flatten().next() {
            self.entries.clear();
            self.failed = true;
            return Err(format!("Failed to process post effect: {error}"));
        }
        self.entries.insert(
            key,
            Cached {
                texture: texture.clone(),
                active: true,
            },
        );
        Ok((texture, false))
    }
}

struct Saved {
    colors: [Option<usize>; 4],
    depth: Option<usize>,
    borrowed: bool,
}

impl Device {
    fn copy_colors(&mut self, from: [Option<usize>; 4], to: [Option<usize>; 4]) {
        for (src, dst) in from.into_iter().zip(to) {
            if let (Some(src), Some(dst)) = (src, dst) {
                self.copy_color(src, dst);
            }
        }
    }

    fn copy_color(&mut self, src: usize, dst: usize) {
        let multisampled = self.surfaces[src].texture.sample_count() > 1;
        self.surfaces[dst].resolved_snapshot = multisampled;
        let (src, dst) = (&self.surfaces[src], &self.surfaces[dst]);
        if src.texture == dst.texture && src.layer == dst.layer {
            return;
        }
        if multisampled {
            crate::resource::resolve(&mut self.encoder, &src.texture, &dst.texture);
            return;
        }
        let mut from = src.texture.as_image_copy();
        let mut to = dst.texture.as_image_copy();
        from.origin.z = src.layer;
        to.origin.z = dst.layer;
        self.encoder.copy_texture_to_texture(
            from,
            to,
            wgpu::Extent3d {
                width: self.vp.width.min(src.width).min(dst.width),
                height: self.vp.height.min(src.height).min(dst.height),
                depth_or_array_layers: 1,
            },
        );
    }

    pub(crate) fn draw_scene(
        &mut self,
        gpu: &Gpu,
        cache: &mut SnapshotCache,
        mask: u32,
        special: bool,
        background: u32,
        draw: impl FnOnce(SceneTarget<'_>),
    ) -> Result<(), String> {
        let previous = self.surfaces.len();
        let saved = self.snapshot(gpu, cache, mask, special);
        if !matches!(saved, Ok(Some(_))) {
            self.clear(7, background, 1.0);
        }
        let scene = self.external_target(gpu).map(|target| {
            draw(SceneTarget {
                base: &target,
                external: Some(self),
                shared_geometry: false,
            });
        });
        if let Ok(Some(s)) = &saved {
            self.refresh(s);
        }
        self.surfaces.truncate(previous);
        saved.and(scene)
    }

    fn snapshot(
        &mut self,
        gpu: &Gpu,
        cache: &mut SnapshotCache,
        mask: u32,
        special: bool,
    ) -> Result<Option<Saved>, String> {
        if mask == 0 || cache.failed {
            return Ok(None);
        }
        let mut saved = Saved {
            colors: self.rt,
            depth: self.ds,
            borrowed: false,
        };
        let first = self.rt[0].expect("RT0");
        let staged = self.surfaces[first].staged_color.filter(|color| {
            mask & 2 != 0
                && self.rt.iter().enumerate().all(|(slot, index)| {
                    mask & (2 << slot) == 0
                        || index.is_none_or(|i| self.surfaces[i].staged_color == Some(*color))
                })
        });
        let depth = self
            .ds
            .filter(|_| mask & 1 != 0)
            .and_then(|i| self.surfaces[i].staged_depth)
            .unwrap_or(1.0);
        let viewport = (self.vp.width, self.vp.height);
        let main = &self.surfaces[MAIN];
        let samples = if staged.is_some()
            && (self.vp.x, self.vp.y) == (0, 0)
            && viewport == (main.width, main.height)
            && self.rt[0] != Some(MAIN)
            && self.rt.iter().flatten().all(|&index| {
                let surface = &self.surfaces[index];
                let flags = gpu.format_features(surface.texture.format()).flags;
                (surface.width, surface.height) == viewport
                    && surface.layer == 0
                    && surface.texture.depth_or_array_layers() == 1
                    && surface.texture.sample_count() == 1
                    && flags.sample_count_supported(4)
                    && flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
            })
            && self.ds.is_none_or(|index| {
                gpu.format_features(self.surfaces[index].texture.format())
                    .flags
                    .sample_count_supported(4)
            }) {
            4
        } else {
            1
        };
        let persistent = special
            && samples == 1
            && self.surfaces[MAIN].texture.sample_count() == 1
            && self.surfaces[MAIN].staged_color.is_some()
            && self.surfaces[MAIN_DEPTH_SURFACE].staged_depth.is_some();
        let exact = (!special).then_some(viewport);
        cache
            .entries
            .retain(|k, _| k.exact.is_some() == exact.is_some());
        let key = Key::new(Slot::Color(0), &self.surfaces[first], exact, samples);
        // wgpu では同じパスの全添付先の寸法をそろえる。大きい面では左上だけを使う。
        let size = cache
            .entries
            .get(&key)
            .map(|c| &c.texture)
            .filter(|t| {
                if samples > 1 {
                    (t.width(), t.height()) == viewport
                } else {
                    t.width() >= viewport.0 && t.height() >= viewport.1
                }
            })
            .or_else(|| {
                (persistent
                    && main.d3d_format == key.d3d_format
                    && main.format == key.format
                    && main.width >= viewport.0
                    && main.height >= viewport.1)
                    .then_some(&main.texture)
            })
            .map_or(viewport, |t| (t.width(), t.height()));
        let mut colors = [None; 4];
        for (slot, index) in self.rt.into_iter().enumerate() {
            let Some(index) = index else { continue };
            let key = Key::new(Slot::Color(slot), &self.surfaces[index], exact, samples);
            let main = (persistent && slot == 0).then_some(&self.surfaces[MAIN]);
            let (texture, borrowed) = cache.acquire(gpu, key, size, main)?;
            saved.borrowed |= borrowed;
            colors[slot] = Some(self.surfaces.len());
            self.surfaces.push(Surface::new(
                "snapshot",
                &texture,
                0,
                true,
                key.d3d_format,
                None,
            ));
        }
        let ds = if let Some(index) = self.ds {
            let key = Key::new(Slot::Depth, &self.surfaces[index], exact, samples);
            let main = persistent.then_some(&self.surfaces[MAIN_DEPTH_SURFACE]);
            let (texture, borrowed) = cache.acquire(gpu, key, size, main)?;
            saved.borrowed |= borrowed;
            self.surfaces.push(Surface::new(
                "snapshot.depth",
                &texture,
                0,
                false,
                key.d3d_format,
                None,
            ));
            Some(self.surfaces.len() - 1)
        } else {
            None
        };
        self.rt = colors;
        self.ds = ds;
        if let Some(color) = staged {
            self.clear(7, color, depth);
        } else {
            self.copy_colors(saved.colors, colors);
            self.clear(6, 0, depth);
        }
        Ok(Some(saved))
    }

    fn refresh(&mut self, saved: &Saved) {
        self.copy_colors(self.rt, saved.colors);
        self.rt = saved.colors;
        self.ds = saved.depth;
        if saved.borrowed {
            let color = self.surfaces[MAIN].staged_color.unwrap();
            let depth = self.surfaces[MAIN_DEPTH_SURFACE].staged_depth.unwrap();
            self.clear_backbuffer(color, depth);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Target;
    use mds_mme::sas::fmt;

    fn device() -> Option<Gpu> {
        let gpu = Gpu::new().unwrap();
        if gpu.is_none() {
            eprintln!("SKIP: no wgpu adapter (a skip is not a pass)");
        }
        gpu
    }

    #[test]
    fn snapshots_keep_each_color_and_depth_until_their_last_use() {
        let Some(gpu) = device() else { return };
        let mut cache = SnapshotCache::default();
        let draw = |cache: &mut SnapshotCache, side, special| {
            let main = Target::new(&gpu, (side, side));
            let mut dev = Device::main(&gpu, &main);
            let aux = Target::new(&gpu, (side, side));
            dev.rt[1] = Some(dev.surfaces.len());
            dev.surfaces.push(Surface::new(
                "rt1",
                &aux.color,
                0,
                true,
                fmt::A8R8G8B8,
                None,
            ));
            let bindings = dev.bindings();
            let mut textures = None;
            dev.draw_scene(&gpu, cache, 7, special, 0, |t| {
                let scene = t.external.unwrap();
                assert_eq!(t.size(), (side, side));
                let second = &scene.surfaces[scene.rt[1].unwrap()].texture;
                assert_ne!(t.base.color, *second);
                assert_ne!(t.base.color, main.color);
                assert_ne!(t.base.depth, main.depth);
                textures = Some((t.base.color.clone(), second.clone(), t.base.depth.clone()));
            })
            .unwrap();
            assert_eq!(bindings, dev.bindings());
            gpu.queue.submit([dev.encoder.finish()]);
            textures.unwrap()
        };
        let ((), errors) = gpu.scoped(|| {
            let a = draw(&mut cache, 16, false);
            let b = draw(&mut cache, 32, false);
            assert_ne!(a.0, b.0);
            assert_ne!(a.1, b.1);
            assert_ne!(a.2, b.2);
            cache.end_frame(false);
            assert_eq!(a, draw(&mut cache, 16, false));
            cache.end_frame(false);
            assert_eq!(b, draw(&mut cache, 32, false));
            cache.end_frame(true);
            assert_ne!(a, draw(&mut cache, 16, false));
            let big = draw(&mut cache, 32, true);
            assert_ne!(big, b);
            assert_eq!(big, draw(&mut cache, 16, true));
            let grown = draw(&mut cache, 64, true);
            assert_ne!(big, grown);
            assert_eq!(grown, draw(&mut cache, 32, true));
            assert_ne!(b, draw(&mut cache, 32, false));
        });
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn persistent_color_requires_matching_d3d_format_and_a_valid_clear() {
        let Some(gpu) = device() else { return };
        let ((), errors) = gpu.scoped(|| {
            let mut cache = SnapshotCache::default();
            let main = Target::new(&gpu, (16, 16));
            let mut draw = |format, staged| {
                let mut dev = Device::main(&gpu, &main);
                if staged {
                    dev.clear_main(0xffff_ffff);
                }
                let work = Target::new(&gpu, (8, 8));
                dev.vp.width = 8;
                dev.vp.height = 8;
                dev.rt[0] = Some(dev.surfaces.len());
                dev.surfaces
                    .push(Surface::new("work", &work.color, 0, true, format, None));
                dev.clear(1, 0xffff_0000, 1.0);
                let mut color = None;
                dev.draw_scene(&gpu, &mut cache, 2, true, 0, |scene| {
                    assert_eq!(scene.size(), (8, 8));
                    color = Some(scene.base.color.clone());
                    scene.base.clear_turn(&gpu, Some(0xff00_ff00), 1.0, false);
                })
                .unwrap();
                gpu.queue.submit([dev.encoder.finish()]);
                assert_eq!(&work.read(&gpu).unwrap()[..4], &[0, 255, 0, 255]);
                if staged {
                    assert_eq!(&main.read(&gpu).unwrap()[..4], &[255, 255, 255, 255]);
                }
                color.unwrap()
            };
            let x = draw(fmt::X8R8G8B8, true);
            assert_ne!(x, main.color);
            assert_eq!(draw(fmt::A8R8G8B8, true), main.color);
            let a = draw(fmt::A8R8G8B8, false);
            assert_ne!(a, main.color);
            assert_ne!(a, x);
            assert_eq!(draw(fmt::X8R8G8B8, true), x);
            assert_eq!(draw(fmt::A8R8G8B8, true), a);
        });
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn a_failed_allocation_restores_the_input_and_releases_prior_snapshots() {
        let Some(gpu) = device() else { return };
        let mut cache = SnapshotCache::default();
        let ((), errors) = gpu.scoped(|| {
            let main = Target::new(&gpu, (16, 16));
            let mut dev = Device::main(&gpu, &main);
            dev.draw_scene(&gpu, &mut cache, 3, false, 0, |s| {
                assert_ne!(main.color, s.base.color)
            })
            .unwrap();
            let mut too_large = Device::main(&gpu, &main);
            too_large.vp.width = gpu.device.limits().max_texture_dimension_2d + 1;
            let bindings = too_large.bindings();
            let mut fallback = false;
            let err = too_large.draw_scene(&gpu, &mut cache, 3, false, 0, |t| {
                assert_eq!(main.color, t.base.color);
                assert_eq!(main.depth, t.base.depth);
                fallback = true;
            });
            assert!(fallback);
            let message = err.unwrap_err();
            let detail = message
                .strip_prefix("Failed to process post effect: ")
                .unwrap();
            assert!(!detail.trim().is_empty());
            assert_eq!(too_large.bindings(), bindings);
            assert!(cache.entries.is_empty());
            cache.end_frame(true);
            let mut next = Device::main(&gpu, &main);
            next.draw_scene(&gpu, &mut cache, 3, false, 0xff00_ff00, |t| {
                assert_eq!(main.color, t.base.color);
                assert_eq!(&t.base.read(&gpu).unwrap()[..4], &[0, 255, 0, 255]);
            })
            .unwrap();
        });
        assert!(errors.is_empty(), "{errors:?}");
    }
}
