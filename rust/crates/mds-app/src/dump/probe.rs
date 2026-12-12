//! Diagnostics written by the headless renderer. The reported device is the
//! D3D9-compatible render target emulated by mds-render, independent of the
//! physical wgpu adapter (which may not support native 8x MSAA).
use super::{
    checked_assets, dump_view, requested_shadow, Mode, Request, HEIGHT, MME_BACKBUFFER, WIDTH,
};
use crate::scene::{self, Shot};
use mds_doc::Document;
use mds_mme::plan::fmt_g;
use mds_physics::PhysicsScene;
use mds_render::{probe, Frame, Light, ShadowMapSize, Stage, SAMPLES_8X};
use mds_scene::track::{evaluate_self_shadow, CameraMode};
use std::fmt::Write as _;

use crate::file;
use mds_render::Gpu;
use std::io::Write;
use std::path::Path;

fn validate(pmm: &Path, out: &Path) -> Result<(), String> {
    let source = pmm
        .canonicalize()
        .map_err(|e| format!("{}: {e}", pmm.display()))?;
    if out.canonicalize().is_ok_and(|target| target == source) {
        return Err("input PMM and output report are the same file".into());
    }
    Ok(())
}

pub fn run_msaa_probe(args: &[String]) -> Result<(), String> {
    let usage = "usage: mds-app --mds-msaa-probe <pmm> <out>";
    let [pmm, out] = args else {
        return Err(usage.into());
    };
    if !pmm.to_ascii_lowercase().ends_with(".pmm") || out.is_empty() {
        return Err(usage.into());
    }
    let (pmm, out) = (Path::new(pmm), Path::new(out));
    validate(pmm, out)?;
    super::trace::read_project(pmm)?;
    let gpu = Gpu::new()?.ok_or("no wgpu adapter")?;
    let coverage = mds_render::probe::sample_masks(&gpu)?;
    file::write_atomic(out, |writer| {
        write_coverage(writer, &coverage).map_err(|e| e.to_string())
    })
}

fn write_coverage(out: &mut impl Write, coverage: &[[u8; 64]; 64]) -> std::io::Result<()> {
    let (w, h) = MME_BACKBUFFER;
    // A8R8G8B8 = 21, D24S8 = 75. One quality level for each buffer.
    writeln!(
        out,
        "mds-msaa-probe 1\ndevice 8 0 1 1 21 75 {w} {h} 1 ffffffff\ngrid 64 5 8 0.03125"
    )?;
    // D3D9's measured sRGB resolve of a binary black/white pixel, indexed by
    // the count of samples left on. The seventh level rounds to 241 on Windows.
    const RED: [u8; 9] = [0, 99, 137, 165, 188, 207, 225, 241, 255];
    for mask in std::iter::once(u32::MAX).chain((0..8).map(|i| 1 << i)) {
        writeln!(out, "mask {mask:x}")?;
        for (b, row) in coverage.iter().enumerate() {
            write!(out, "row {b}")?;
            for bits in row {
                let n = (u32::from(*bits) & mask).count_ones();
                write!(out, " {}", RED[n as usize])?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub enum Probe {
    Edge,
    Ground,
}

fn floats(out: &mut String, values: &[f32]) {
    for &x in values {
        out.push(' ');
        out.push_str(&fmt_g(f64::from(x), 9));
    }
}

fn shadow_state(doc: &Document, frame: u32) -> (u8, f32) {
    let p = &doc.pmm;
    let saved = (doc.edit.self_shadow_mode, p.physics_interval);
    if frame == 0 || (p.settings.options[0] == 0 && p.appearance.follow_camera == 0) {
        saved
    } else {
        evaluate_self_shadow(&p.self_shadow, f64::from(frame)).unwrap_or(saved)
    }
}

fn edge(out: &mut String, doc: &Document, shot: &Shot, f: &Frame, stage: &Stage) {
    let n = shot.frame;
    let camera = scene::state_camera(doc);
    let p = &doc.pmm;
    let (mode, distance) = shadow_state(doc, n);
    write!(out, "{n} camera {}", u8::from(camera.orthographic)).unwrap();
    floats(out, &[camera.fov_deg]);
    floats(out, &camera.target);
    floats(out, &[camera.distance]);
    floats(out, &camera.rotation);
    write!(out, " {} {mode}", p.self_shadow_mode).unwrap();
    floats(out, &[distance]);
    write!(out, "\n{n} world").unwrap();
    floats(out, f.view.world().as_flattened());
    out.push('\n');
    if let Some(picture) = &stage.picture {
        let pic = &p.picture;
        let [x, y] = pic.offset;
        write!(out, "{n} picture {x} {y}").unwrap();
        floats(out, &[pic.scale]);
        write!(out, " {} {}", picture.image.width, picture.image.height).unwrap();
        let scale = crate::viewport::media_viewport([0, 0, WIDTH as i32, HEIGHT as i32]).view_scale;
        floats(out, &[scale]);
        floats(
            out,
            &shot
                .picture_viewport
                .unwrap_or([0.0, 0.0, WIDTH as f32, HEIGHT as f32]),
        );
        write!(out, " {WIDTH} {HEIGHT}").unwrap();
        floats(out, &picture.rect);
        out.push_str(" 1 1 1 1 1 1\n");
    }
    // The diagnostic enumerates slots, not the order of the draw list.
    let mut models: Vec<_> = p.models.iter().zip(f.models).collect();
    models.sort_unstable_by_key(|(model, _)| model.slot);
    for (model, (mesh, pose)) in models {
        let e = mesh.edge_probe(*pose, &f.view);
        write!(out, "{n} edge {} {}", model.slot, e.bone).unwrap();
        floats(out, &e.model_point);
        floats(out, &e.world_point);
        floats(out, &[e.distance, e.scale, e.width]);
        out.push('\n');
    }
    if let Some(s) = stage.self_shadow {
        let probe = f.view.shadow_probe(&f.light, s);
        let size = stage.shadow_map.texels();
        write!(out, "{n} shadow {size} {size} {}", s.mode).unwrap();
        floats(out, &[s.distance]);
        floats(out, &probe.direction);
        floats(out, &probe.target);
        floats(out, &probe.eye);
        floats(
            out,
            &[
                probe.slope,
                probe.scale,
                probe.depth_scale,
                probe.positive,
                probe.negative,
                if s.mode == 1 { 0.0 } else { 1.0 },
            ],
        );
        floats(out, probe.light_view.as_flattened());
        floats(out, probe.projection.as_flattened());
        out.push('\n');
    }
    if let Some(g) = stage.ground_shadow {
        let d = f.light.direction;
        write!(out, "{n} ground {}", u8::from(d[1] < 0.0)).unwrap();
        floats(out, &d);
        floats(out, &[g.ambient, f32::from(g.translucent)]);
        floats(out, probe::ground_plane(d).as_flattened());
        // ProjectedShadowMaterial, in D3DMATERIAL9 field order.
        floats(
            out,
            &[
                0.0, 0.0, 0.0, 0.5, g.ambient, g.ambient, g.ambient, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 0.0,
            ],
        );
        out.push('\n');
    }
}

fn ground(out: &mut String, doc: &Document, n: u32, f: &Frame, draws: &[probe::Draw]) {
    let frame_world = f.view.world();
    let ground_world = probe::ground_world(&f.view, &f.light);
    let mut totals = [(0u32, 0u32); 3];
    for (i, draw) in draws.iter().enumerate() {
        let slot = draw.model.map_or(-1, |j| i32::from(doc.pmm.models[j].slot));
        let (idx, kind) = match draw.kind {
            probe::Kind::Edge => (0, "edge"),
            probe::Kind::Body => (1, "body"),
            probe::Kind::Other => (2, "other"),
        };
        let equal = |m: &[[f32; 4]; 4]| {
            draw.world
                .as_flattened()
                .iter()
                .zip(m.as_flattened())
                .all(|(a, b)| a.to_bits() == b.to_bits())
        };
        let space = if equal(&ground_world) {
            totals[idx].0 += 1;
            totals[idx].1 += draw.primitives;
            "ground"
        } else if equal(&frame_world) {
            "frame"
        } else {
            "other"
        };
        write!(
            out,
            "{n} draw {i} {slot} {kind} {space} {} {}",
            draw.start, draw.primitives
        )
        .unwrap();
        floats(out, draw.world.as_flattened());
        out.push('\n');
    }
    write!(out, "{n} groundpass").unwrap();
    for (count, primitives) in totals {
        write!(out, " {count} {primitives}").unwrap();
    }
    out.push('\n');
}

pub fn run_probe(args: &[String], probe: Probe) -> Result<(), String> {
    let mut request = super::parse(args)?;
    if let Some(v) = std::env::var_os("MDS_FRAME_DUMP_PICTURE_VIEWPORT") {
        request.picture_viewport = Some(super::parse_viewport(&v.to_string_lossy())?);
    }
    validate(&request.pmm, &request.out)?;
    let gpu = Gpu::new()?.ok_or("no wgpu adapter")?;
    render_probe(&gpu, &request, probe)
}

fn render_probe(gpu: &Gpu, request: &Request, probe: Probe) -> Result<(), String> {
    let mut doc = super::open_for_playback(&request.pmm)?;
    let dir = request.pmm.parent().unwrap_or(Path::new("."));
    let assets = checked_assets(&doc, dir)?;
    super::trace::check_effects(&doc, &request.pmm)?;
    let mut physics = PhysicsScene::new(&doc.pmm, |p| scene::read_model(dir, p))?;
    let mode = Mode::Requested(ShadowMapSize::Texels2048);
    let mut at = 0;
    file::write_atomic(&request.out, |writer| {
        let header = match probe {
            Probe::Edge => "mds-edge-probe 1",
            Probe::Ground => "mds-ground-probe 1",
        };
        writeln!(writer, "{header}").map_err(|e| e.to_string())?;
        for &n in &request.frames {
            while at < n {
                physics
                    .step()
                    .map_err(|e| format!("frame {}: {e}", at + 1))?;
                at += 1;
            }
            let (prepared, [r, g, b, x, y, z]) =
                dump_view(&mut doc, &physics, n, mode, CameraMode::Seek)?;
            let camera = scene::camera_frame(prepared);
            let shot = Shot {
                physics: &physics,
                frame: n,
                camera: &camera,
                view_offset: prepared.offset,
                size: [WIDTH, HEIGHT],
                samples: &SAMPLES_8X,
                picture_viewport: request.picture_viewport,
            };
            let light = Light {
                color: [r, g, b],
                direction: [x, y, z],
            };
            let mut out = String::new();
            scene::with_stage_lit(&doc, &assets, &shot, light, |f, s| -> Result<(), String> {
                let stage = Stage {
                    self_shadow: requested_shadow(&doc, n),
                    ..*s
                };
                match probe {
                    Probe::Edge => {
                        if stage.self_shadow.is_some() {
                            probe::observe(gpu, f, &stage)?;
                        }
                        edge(&mut out, &doc, &shot, f, &stage);
                    }
                    Probe::Ground => {
                        let draws = probe::observe(gpu, f, &stage)?;
                        ground(&mut out, &doc, n, f, &draws);
                    }
                }
                Ok(())
            })??;
            writer
                .write_all(out.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}
