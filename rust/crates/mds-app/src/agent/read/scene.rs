//! `scene.get`.

use super::{
    at_frame, broken_track, differs, has_key, keys, op, parts, shared, Fail, Op, Reading, View,
};
use crate::agent::values::{self, real, reals, shadow_range};
use crate::audio;
use crate::ui::{mocap, physics, view as display_options};
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::spec::Frame;
use mds_formats::pmm::Background;
use mds_media::movie::Movie;
use mds_media::picture;
use mds_render::scene::{light_at, stage_at};
use mds_render::Light;
use mds_scene::track::evaluate_self_shadow;
use serde_json::{json, Value};
use std::path::Path;

pub(super) const OPS: &[Op] = &[op::<SceneGet>()];

args! {
    /// 返す部分。light は照明、shadow はセルフ影、background は背景、audio は音声、display は表示、
    /// playback は再生設定、mocap は MoCap
    pub enum ScenePart {
        "light" => Light,
        "shadow" => Shadow,
        "background" => Background,
        "audio" => Audio,
        "display" => Display,
        "playback" => Playback,
        "mocap" => Mocap,
    }
    /// 照明、セルフ影、背景、音声、表示、再生設定、MoCap の状態をまとめて返す
    pub struct SceneGet {
        /// 返す部分。省略は全部
        parts: Option<Vec<ScenePart>>,
        /// 照明とセルフ影の系列を読むフレーム。省略は現在フレーム
        frame: Option<Frame>,
    }
}

const ALL: [ScenePart; 7] = [
    ScenePart::Light,
    ScenePart::Shadow,
    ScenePart::Background,
    ScenePart::Audio,
    ScenePart::Display,
    ScenePart::Playback,
    ScenePart::Mocap,
];

impl Reading for SceneGet {
    const NAME: &'static str = "scene.get";
    const RETURNS: &'static str = "{light?:{at:{frame:Frame, keyed:bool, value:LightValue}, current:LightValue, unregistered:bool, drawn_from:track|current}, shadow?:{at:{frame:Frame, keyed:bool, value:ShadowValue}, current:ShadowValue, unregistered:bool, map_size:2048|4096, show_map:bool, drawn:bool, not_drawn_because?:str}, background?:BackgroundState, audio?:AudioState, display?:DisplayState, playback?:PlaybackState, mocap?:MocapState}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Frame Vec3 Color);
        for (name, form) in [
            ("LightValue", "{color:[real,real,real], direction:Vec3}"),
            ("ShadowValue", "{mode:off|mode1|mode2, range:real}"),
            ("Backdrop", "{file:str, visible:bool, missing:bool, size:[int,int]|null, scale:real, offset:[int,int]}"),
            ("BackgroundState", "{movie:Backdrop|null, picture:Backdrop|null, black:bool, screen_capture:off|full|crop_4_3|background_movie}"),
            ("AudioState", "{file:str|null, missing:bool, seconds:real|null, channels:int|null, sample_rate:int|null, bits:int|null, muted:bool, play_on_seek:bool, volume:int}"),
            ("DisplayState", "{information:bool, coordinate_axis:bool, ground_shadow:bool, ground_shadow_brightness:real, ground_shadow_transparent:bool, self_shadow:bool, outline_color:Color, fps_limit:real|\"unlimited\", transparent_models:bool, hide_models:bool, wireframe:bool, antialias:bool, mipmap:bool, low_power:bool, rigid_bodies:bool}"),
            ("PlaybackState", "{playing:bool, frame:int, start_frame:int, stop_frame:int, end_frame:int, from_current:bool, stop_at_playhead:bool, loop:bool} — end_frame は stop_frame が 0 のときの終わりも入れた値"),
            ("MocapState", "{running:bool, tracking:bool, source:virtual|device|null, model:Model|null, recording:null|{state:waiting|countdown|recording, samples:int}, mirror:bool, reset_lost_bones:bool, show_performer:bool}"),
        ] {
            types.insert(name, form.into());
        }
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let frame = self.frame.map_or(view.editor.current_frame(), |f| f as u32);
        let mut out = json!({});
        for part in parts(&self.parts, &ALL) {
            let (key, value) = match part {
                ScenePart::Light => ("light", light(view, frame)?),
                ScenePart::Shadow => ("shadow", shadow(view, frame)?),
                ScenePart::Background => ("background", background(view)),
                ScenePart::Audio => ("audio", audio_state(view)),
                ScenePart::Display => ("display", display(view)),
                ScenePart::Playback => ("playback", playback(view)),
                ScenePart::Mocap => ("mocap", mocap_state(view)),
            };
            out[key] = value;
        }
        Ok(out)
    }
}

fn light(view: &View, frame: u32) -> Result<Value, Fail> {
    let p = &view.doc().pmm;
    let now = view.editor.current_frame();
    let value = |l: &Light| json!({ "color": reals(&l.color), "direction": reals(&l.direction) });
    let keyed = |frame| light_at(p, frame).ok_or_else(broken_track);
    let [r, g, b, x, y, z] = p.light_state;
    let current = Light {
        color: [r, g, b],
        direction: [x, y, z],
    };
    let at_now = keyed(now)?;
    let camera_mode = p.settings.options[0] != 0;
    let track = camera_mode || p.appearance.follow_camera != 0 && view.editor.playing();
    Ok(json!({
        "at": at_frame(frame, has_key(&p.light, frame), value(&keyed(frame)?)),
        "current": value(&current),
        "unregistered": differs(&current.color, &at_now.color)
            || differs(&current.direction, &at_now.direction),
        "drawn_from": if track { "track" } else { "current" },
    }))
}

fn shadow(view: &View, frame: u32) -> Result<Value, Fail> {
    let p = &view.doc().pmm;
    let now = view.editor.current_frame();
    let value = |(mode, distance): (u8, f32)| json!({ "mode": keys::shadow_mode(mode), "range": shadow_range(distance) });
    let keyed = |frame: u32| {
        evaluate_self_shadow(&p.self_shadow, f64::from(frame)).ok_or_else(broken_track)
    };
    let current = (view.doc().edit.self_shadow_mode, p.physics_interval);
    let at_now = keyed(now)?;
    let drawn = stage_at(p, now).self_shadow.is_some();
    let mut out = json!({
        "at": at_frame(frame, has_key(&p.self_shadow, frame), value(keyed(frame)?)),
        "current": value(current),
        // The distance is a hundred thousandth of the range.
        "unregistered": current.0 != at_now.0 || (current.1 - at_now.1).abs() > 1e-7,
        "map_size": view.editor.shadow_map.texels(),
        "show_map": view.editor.shadow_map_display,
        "drawn": drawn,
    });
    if !drawn {
        let reason = match p.self_shadow_mode {
            0 => "表示の self_shadow が切れています",
            _ => "現在フレームのセルフ影の系列が off です",
        };
        out["not_drawn_because"] = reason.into();
    }
    Ok(out)
}

fn background(view: &View) -> Value {
    let p = &view.doc().pmm;
    json!({
        "movie": backdrop(view, &p.avi, |path| {
            let movie = Movie::open_path(path).ok()?;
            let info = movie.info();
            Some([info.width, info.height])
        }),
        "picture": backdrop(view, &p.picture, |path| {
            let picture = picture::decode(&mds_formats::path::read(path).ok()?).ok()?;
            Some([picture.width as i32, picture.height as i32])
        }),
        "black": p.appearance.black_background != 0,
        "screen_capture": match p.view.capture_mode {
            0 => "off",
            1 => "full",
            2 => "crop_4_3",
            _ => "background_movie",
        },
    })
}

/// `Backdrop`, `null` without a file.
fn backdrop(view: &View, b: &Background, size: fn(&Path) -> Option<[i32; 2]>) -> Value {
    if b.path.text.is_empty() {
        return Value::Null;
    }
    let (path, found) = view.asset(&b.path.text);
    json!({
        "file": values::path(&path),
        "visible": b.enabled != 0,
        "missing": !found,
        "size": if found { size(&path) } else { None },
        "scale": real(b.scale),
        "offset": b.offset,
    })
}

fn audio_state(view: &View) -> Value {
    let wave = view.editor.wave.as_ref();
    let format = wave.map(|w| &w.format);
    let file = view
        .opened
        .source
        .wave
        .as_ref()
        .map(|stored| view.asset(stored));
    let seconds = wave.map(|w| {
        let rate = w.format.avg_bytes_per_sec.max(1);
        w.pcm().len() as f32 / rate as f32
    });
    let options = display_options::options(view.egui, view.editor);
    json!({
        "file": file.as_ref().map(|(path, _)| values::path(path)),
        "missing": file.is_some_and(|(_, found)| !found),
        "seconds": seconds.map(real),
        "channels": format.map(|f| f.channels),
        "sample_rate": format.map(|f| f.samples_per_sec),
        "bits": format.map(|f| f.bits_per_sample),
        "muted": audio::muted(),
        "play_on_seek": audio::on_frame_move(),
        "volume": options.frame_normalization,
    })
}

fn display(view: &View) -> Value {
    let p = &view.doc().pmm;
    let o = display_options::options(view.egui, view.editor);
    let color = p.appearance.outline_color.map(|c| c as f32 / 255.0);
    json!({
        "information": o.info,
        "coordinate_axis": o.axes,
        "ground_shadow": o.ground_shadow,
        "ground_shadow_brightness": real(p.physics.projected_shadow_ambient),
        "ground_shadow_transparent": o.ground_shadow_transparent,
        "self_shadow": o.self_shadow,
        "outline_color": reals(&color),
        // The menu's "no limit".
        "fps_limit": if o.fps_limit == 1000.0 { "unlimited".into() } else { real(o.fps_limit) },
        "transparent_models": o.transparent_models,
        "hide_models": o.hide_models,
        "wireframe": o.wireframe,
        "antialias": o.antialias,
        "mipmap": o.mipmap,
        "low_power": o.low_power,
        "rigid_bodies": physics::bodies_shown(view.egui, view.editor),
    })
}

fn playback(view: &View) -> Value {
    let o = &view.editor.options;
    let last = view.doc().pmm.timeline.last_registered_frame;
    json!({
        "playing": view.editor.playing(),
        "frame": view.editor.shown_frame(),
        "start_frame": o.start_frame,
        "stop_frame": o.stop_frame,
        "end_frame": if o.stop_frame == 0 { last } else { o.stop_frame },
        "from_current": o.from_current,
        "stop_at_playhead": o.stop_at_playhead,
        "loop": o.looped,
    })
}

fn mocap_state(view: &View) -> Value {
    let s = mocap::state(view.egui);
    json!({
        "running": s.kinect,
        "tracking": s.tracking,
        "source": match (s.kinect, s.virtual_kinect) {
            (false, _) => None,
            (true, true) => Some("virtual"),
            (true, false) => Some("device"),
        },
        // Only a window records.
        "model": null,
        "recording": null,
        "mirror": s.mirror,
        "reset_lost_bones": s.lost_bone,
        "show_performer": s.red_man,
    })
}
