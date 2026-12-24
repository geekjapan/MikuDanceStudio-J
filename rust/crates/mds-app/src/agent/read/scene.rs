//! `scene.get`.

use super::{
    asset, at_frame, broken_track, differs, has_key, keys, op, parts, shared, Fail, Op, Reading,
    View,
};
use crate::agent::values::{self, real, reals, shadow_range};
use crate::audio;
use crate::editor::Editor;
use crate::playback::Options;
use crate::ui::{mocap, physics, view as display_options};
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::spec::Frame;
use mds_doc::Document;
use mds_formats::pmm::{Background, Pmm};
use mds_media::movie::Movie;
use mds_media::picture;
use mds_media::wav::Wave;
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
        shared!(types: Model Frame Vec3);
        for (name, form) in [
            ("LightValue", "{color:[real,real,real], direction:Vec3}"),
            ("ShadowValue", "{mode:off|mode1|mode2, range:real}"),
            ("MocapState", "{running:bool, tracking:bool, source:virtual|device|null, model:Model|null, recording:null|{state:waiting|countdown|recording, samples:int}, mirror:bool, reset_lost_bones:bool, show_performer:bool}"),
        ] {
            types.insert(name, form.into());
        }
        background_types(types);
        audio_type(types);
        display_type(types);
        playback_type(types);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let frame = self.frame.map_or(view.editor.current_frame(), |f| f as u32);
        let mut out = json!({});
        for part in parts(&self.parts, &ALL) {
            let (key, value) = match part {
                ScenePart::Light => ("light", light(view, frame)?),
                ScenePart::Shadow => ("shadow", shadow(view, frame)?),
                ScenePart::Background => {
                    ("background", background(view.doc(), view.editor.mme.dir()))
                }
                ScenePart::Audio => ("audio", audio(view)),
                ScenePart::Display => {
                    let screen = Screen::of(view.egui, view.editor);
                    ("display", display_state(view.doc(), screen))
                }
                ScenePart::Playback => {
                    let e = view.editor;
                    let last = e.doc.pmm.timeline.last_registered_frame;
                    let state = playback_state(&e.options, last, e.playing(), e.shown_frame());
                    ("playback", state)
                }
                ScenePart::Mocap => ("mocap", mocap_state(view)),
            };
            out[key] = value;
        }
        Ok(out)
    }
}

/// The light of the panel, which the window draws in model mode.
fn panel_light(p: &Pmm) -> Light {
    let [r, g, b, x, y, z] = p.light_state;
    Light {
        color: [r, g, b],
        direction: [x, y, z],
    }
}

fn light(view: &View, frame: u32) -> Result<Value, Fail> {
    let p = &view.doc().pmm;
    let now = view.editor.current_frame();
    let value = |l: &Light| json!({ "color": reals(&l.color), "direction": reals(&l.direction) });
    let keyed = light_at(p, frame).ok_or_else(broken_track)?;
    let camera_mode = p.settings.options[0] != 0;
    let track = camera_mode || p.appearance.follow_camera != 0 && view.editor.playing();
    Ok(json!({
        "at": at_frame(frame, has_key(&p.light, frame), value(&keyed)),
        "current": value(&panel_light(p)),
        "unregistered": is_light_unregistered(p, now)?,
        "drawn_from": if track { "track" } else { "current" },
    }))
}

/// Whether the light on screen at the frame `now` is not what the keys say.
pub fn is_light_unregistered(p: &Pmm, now: u32) -> Result<bool, Fail> {
    let keyed = light_at(p, now).ok_or_else(broken_track)?;
    let current = panel_light(p);
    Ok(differs(&current.color, &keyed.color) || differs(&current.direction, &keyed.direction))
}

fn shadow_keyed(p: &Pmm, frame: u32) -> Result<(u8, f32), Fail> {
    evaluate_self_shadow(&p.self_shadow, f64::from(frame)).ok_or_else(broken_track)
}

/// The same for the self shadow.
pub fn is_shadow_unregistered(doc: &Document, now: u32) -> Result<bool, Fail> {
    let (mode, distance) = shadow_keyed(&doc.pmm, now)?;
    // The distance is a hundred thousandth of the range.
    Ok(doc.edit.self_shadow_mode != mode || (doc.pmm.physics_interval - distance).abs() > 1e-7)
}

fn shadow(view: &View, frame: u32) -> Result<Value, Fail> {
    let p = &view.doc().pmm;
    let now = view.editor.current_frame();
    let value = |(mode, distance): (u8, f32)| json!({ "mode": keys::shadow_mode(mode), "range": shadow_range(distance) });
    let current = (view.doc().edit.self_shadow_mode, p.physics_interval);
    let drawn = stage_at(p, now).self_shadow.is_some();
    let mut out = json!({
        "at": at_frame(frame, has_key(&p.self_shadow, frame), value(shadow_keyed(p, frame)?)),
        "current": value(current),
        "unregistered": is_shadow_unregistered(view.doc(), now)?,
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

pub fn background_types(types: &mut Types) {
    types.insert(
        "Backdrop",
        "{file:str, visible:bool, missing:bool, size:[int,int]|null, scale:real, offset:[int,int]}"
            .into(),
    );
    types.insert("BackgroundState", "{movie:Backdrop|null, picture:Backdrop|null, black:bool, screen_capture:off|full|crop_4_3|background_movie}".into());
}

/// `BackgroundState` of the scene in the folder `dir`.
pub fn background(doc: &Document, dir: &Path) -> Value {
    let p = &doc.pmm;
    json!({
        "movie": backdrop(dir, &p.avi, |path| {
            let movie = Movie::open_path(path).ok()?;
            let info = movie.info();
            Some([info.width, info.height])
        }),
        "picture": backdrop(dir, &p.picture, |path| {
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
fn backdrop(dir: &Path, b: &Background, size: fn(&Path) -> Option<[i32; 2]>) -> Value {
    if b.path.text.is_empty() {
        return Value::Null;
    }
    let (path, found) = asset(dir, &b.path.text);
    json!({
        "file": values::path(&path),
        "visible": b.enabled != 0,
        "missing": !found,
        "size": if found { size(&path) } else { None },
        "scale": real(b.scale),
        "offset": b.offset,
    })
}

pub fn audio_type(types: &mut Types) {
    types.insert("AudioState", "{file:str|null, missing:bool, seconds:real|null, channels:int|null, sample_rate:int|null, bits:int|null, muted:bool, play_on_seek:bool, volume:int}".into());
}

fn audio(view: &View) -> Value {
    let wave = view.editor.wave.as_deref();
    let sound = Sound::of(view.egui, view.editor);
    let named = view.opened.source.wave.as_deref();
    audio_state(view.doc(), view.editor.mme.dir(), named, wave, sound)
}

/// How the sound plays: what no document holds.
#[derive(Clone, Copy, PartialEq)]
pub struct Sound {
    pub muted: bool,
    pub play_on_seek: bool,
    pub volume: u8,
}

impl Sound {
    pub fn of(egui: &egui::Context, editor: &Editor) -> Sound {
        Sound {
            muted: audio::muted(),
            play_on_seek: audio::on_frame_move(),
            volume: display_options::options(egui, editor).frame_normalization,
        }
    }

    pub fn set(self, egui: &egui::Context) {
        audio::set_muted(self.muted);
        audio::set_on_frame_move(self.play_on_seek);
        display_options::set_volume(egui, self.volume);
    }
}

/// `AudioState` of the scene in the folder `dir` with the sound `wave`. `named` is the one that the
/// project was opened with, which the document forgets when it does not load.
pub fn audio_state(
    doc: &Document,
    dir: &Path,
    named: Option<&str>,
    wave: Option<&Wave>,
    sound: Sound,
) -> Value {
    let format = wave.map(|w| &w.format);
    let now = Some(&doc.pmm.wave).filter(|w| w.enabled != 0);
    let file = now.map(|w| w.path.text.as_str()).or(named);
    let file = file.map(|stored| asset(dir, stored));
    let seconds = wave.map(|w| {
        let rate = w.format.avg_bytes_per_sec.max(1);
        w.pcm().len() as f32 / rate as f32
    });
    json!({
        "file": file.as_ref().map(|(path, _)| values::path(path)),
        "missing": file.is_some_and(|(_, found)| !found),
        "seconds": seconds.map(real),
        "channels": format.map(|f| f.channels),
        "sample_rate": format.map(|f| f.samples_per_sec),
        "bits": format.map(|f| f.bits_per_sample),
        "muted": sound.muted,
        "play_on_seek": sound.play_on_seek,
        "volume": sound.volume,
    })
}

pub fn display_type(types: &mut Types) {
    shared!(types: Color);
    types.insert("DisplayState", "{information:bool, coordinate_axis:bool, ground_shadow:bool, ground_shadow_brightness:real, ground_shadow_transparent:bool, self_shadow:bool, outline_color:Color, fps_limit:real|\"unlimited\", transparent_models:bool, hide_models:bool, wireframe:bool, antialias:bool, mipmap:bool, low_power:bool, rigid_bodies:bool}".into());
}

/// How the window draws: what no document holds.
#[derive(Clone, Copy, PartialEq)]
pub struct Screen {
    /// Of the ground shadow color dialog. Nothing draws with it.
    pub shadow_gray: f32,
    pub transparent_models: bool,
    pub hide_models: bool,
    pub wireframe: bool,
    pub antialias: bool,
    pub mipmap: bool,
    pub low_power: bool,
    pub rigid_bodies: bool,
}

impl Screen {
    pub fn of(egui: &egui::Context, editor: &Editor) -> Screen {
        let o = display_options::options(egui, editor);
        Screen {
            shadow_gray: o.ground_shadow_gray,
            transparent_models: o.transparent_models,
            hide_models: o.hide_models,
            wireframe: o.wireframe,
            antialias: o.antialias,
            mipmap: o.mipmap,
            low_power: o.low_power,
            rigid_bodies: physics::bodies_shown(egui, editor),
        }
    }

    pub fn set(self, egui: &egui::Context, editor: &Editor) {
        display_options::with(egui, |o| {
            if o.ground_shadow_gray != self.shadow_gray {
                o.put_shadow_gray(self.shadow_gray);
            }
            o.transparent_models = self.transparent_models;
            o.hide_models = self.hide_models;
            o.wireframe = self.wireframe;
            o.antialias = self.antialias;
            o.mipmap = self.mipmap;
            o.low_power = self.low_power;
        });
        physics::set_bodies(egui, editor, self.rigid_bodies);
    }
}

/// `DisplayState`.
pub fn display_state(doc: &Document, screen: Screen) -> Value {
    let p = &doc.pmm;
    let color = p.appearance.outline_color.map(|c| c as f32 / 255.0);
    let limit = p.view.fps_limit;
    json!({
        "information": p.view.fps_overlay != 0,
        "coordinate_axis": p.view.ground_grid != 0,
        "ground_shadow": p.view.ground_shadow != 0,
        "ground_shadow_brightness": real(p.physics.projected_shadow_ambient),
        "ground_shadow_transparent": p.physics.projected_shadow_blend != 0,
        "self_shadow": p.self_shadow_mode != 0,
        "outline_color": reals(&color),
        // The menu's "no limit".
        "fps_limit": if limit == 1000.0 { "unlimited".into() } else { real(limit) },
        "transparent_models": screen.transparent_models,
        "hide_models": screen.hide_models,
        "wireframe": screen.wireframe,
        "antialias": screen.antialias,
        "mipmap": screen.mipmap,
        "low_power": screen.low_power,
        "rigid_bodies": screen.rigid_bodies,
    })
}

pub fn playback_type(types: &mut Types) {
    types.insert("PlaybackState", "{playing:bool, frame:int, start_frame:int, stop_frame:int, end_frame:int, from_current:bool, stop_at_playhead:bool, loop:bool} — end_frame は stop_frame が 0 のときの終わりも入れた値".into());
}

/// `PlaybackState` with `frame` on screen. `last` is the last frame with a key.
pub fn playback_state(o: &Options, last: i32, playing: bool, frame: u32) -> Value {
    json!({
        "playing": playing,
        "frame": frame,
        "start_frame": o.start_frame,
        "stop_frame": o.stop_frame,
        "end_frame": o.end_frame(last),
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
