//! `physics.set` and `physics.reset`.

use super::super::handles::fail;
use super::keys::Done;
use super::pose::{key_count, keys_at, put};
use super::{alone, is_free, refused, step, Alone, Draft, Fail, Op, Stage, Step, When};
use crate::agent::read::physics::{gravity, is_gravity_unregistered};
use crate::agent::read::shared;
use crate::editor::Editor;
use crate::transact::guarded;
use mds_agent::args;
use mds_agent::args::{Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{self, Frame};
use mds_doc::keys::{Keys, Line};
use mds_doc::retarget::Target;
use mds_doc::{Command, GlobalTrack, ModelFile, Track};
use mds_physics::Gravity;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[step::<PhysicsSet>(), alone::<PhysicsReset>()];

args! {
    /// 物理演算の動かし方。off は止める、always は常に、on_off はボーンのキーの物理の入切に従う、trace は再生中とフレーム移動だけ
    pub enum PhysicsMode {
        "off" => Off,
        "always" => Always,
        "on_off" => OnOff,
        "trace" => Trace,
    }
    /// 物理演算のモード、床、重力を変える。重力は今の物理にもすぐ効く
    pub struct PhysicsSet where [
        Rule::AnyOf(&["mode", "playback_on_off", "floor", "gravity"]),
        Rule::Needs("frame", &["gravity"]),
    ] {
        /// モード。trace は再生を止めてから
        mode: Option<PhysicsMode>,
        /// 再生中は常に on_off で動かす。次の再生から効き、PMM に入らず、history.restore で戻らない
        playback_on_off: Option<bool>,
        /// 床との衝突
        floor: Option<bool>,
        /// 重力。省いた項目は変えない
        gravity: Option<spec::Gravity>,
        /// 重力のキーを登録するフレーム。省くと、登録せずに今の重力を変える
        frame: Option<Frame>,
    }
    /// すべてのモデルの剛体を今のボーンの位置へ戻し、揺れを止める
    pub struct PhysicsReset {}
}

impl Step for PhysicsSet {
    const NAME: &'static str = "physics.set";
    const RETURNS: &'static str =
        "{updated:[str], gravity?:Gravity, keys?:KeyCount, unregistered?:[str]}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        shared!(types: Gravity);
        key_count(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let frame = self.frame.map(|frame| frame as u32);
        let stand = match frame {
            Some(frame) => draft.tx.at(Target::Scene, frame),
            None => draft.tx.here(Some(Target::Scene)),
        };
        stand.map_err(refused)?;
        let mut updated = Vec::new();
        let mut out = json!({});
        if let Some(mode) = &self.mode {
            let mode = self.number(draft, mode)?;
            if draft.tx.doc().pmm.physics.playback_mode != mode {
                run(draft, Command::SetPhysicsMode(mode))?;
                updated.push("mode");
            }
        }
        let world = &mut draft.beside.world;
        if let Some(on) = self
            .playback_on_off
            .filter(|on| *on != world.playback_on_off)
        {
            world.playback_on_off = on;
            updated.push("playback_on_off");
        }
        if let Some(on) = self.floor {
            // The world of a project that was just opened has its floor, whatever the file says.
            let stored = draft.tx.doc().pmm.appearance.floor_visible != 0;
            if on != stored {
                run(draft, Command::SetFloorVisible(on))?;
            }
            if on != stored || on != draft.beside.world.floor {
                updated.push("floor");
            }
            draft.beside.world.floor = on;
        }
        if let Some(given) = &self.gravity {
            match frame {
                Some(frame) => {
                    let (now, keys) = key(draft, given, frame)?;
                    (out["gravity"], out["keys"]) = (gravity(&now), keys);
                    let message = "重力のキーは、このアプリの再生と録画では使われません。動きに効かせるには、frame を省いて変えます";
                    draft.warn("GRAVITY_KEYS_IDLE", message, Some("frame"));
                }
                None => {
                    let old = Gravity::of(&draft.tx.doc().pmm.physics);
                    let new = fill(given, old)?;
                    if new != old {
                        run(draft, set_gravity(new))?;
                    }
                    if new != old || new != draft.beside.world.gravity {
                        updated.push("gravity");
                    }
                    draft.beside.world.gravity = new;
                    let now = draft.tx.doc().pmm.timeline.current_frame.max(0) as u32;
                    let held = !is_gravity_unregistered(&draft.tx.doc().pmm, now)?;
                    out["gravity"] = gravity(&new);
                    out["unregistered"] = match held {
                        true => json!([]),
                        false => json!(["gravity"]),
                    };
                }
            }
        }
        out["updated"] = json!(updated);
        Ok(out)
    }
}

fn run(draft: &mut Draft, command: Command) -> Result<(), Fail> {
    draft.tx.run(command).map_err(|e| refused(e.to_string()))
}

fn set_gravity(g: Gravity) -> Command {
    Command::SetGravity {
        acceleration: g.magnitude,
        noise: g.noise,
        direction: g.direction,
        noise_enabled: g.noise_enabled,
    }
}

/// `given` in place of what `now` has of it.
fn fill(given: &spec::Gravity, now: Gravity) -> Result<Gravity, Fail> {
    let mut new = Gravity {
        magnitude: given.acceleration.unwrap_or(now.magnitude),
        noise: given.noise.map_or(now.noise, |noise| noise as i32),
        noise_enabled: given.noise_enabled.unwrap_or(now.noise_enabled),
        ..now
    };
    if let Some(direction) = given.direction {
        for (now, given) in new.direction.iter_mut().zip(direction) {
            *now = given.unwrap_or(*now);
        }
        // The window would make it point up.
        if new.direction.iter().all(|v| v.abs() <= 1e-15) {
            let message = "向きの 3 成分がすべて 0 になります";
            return Err(fail(Code::BadArgs, "gravity.direction", message));
        }
    }
    Ok(new)
}

/// Registers the gravity at `frame`, and returns it with `KeyCount`.
fn key(draft: &mut Draft, given: &spec::Gravity, frame: u32) -> Result<(Gravity, Value), Fail> {
    let line = Line {
        model: None,
        track: Track::Global(GlobalTrack::Gravity),
    };
    let mut done = Done::new(draft, Vec::new());
    let Keys::Gravity(mut keys) = keys_at(draft.tx.doc(), line, &[frame])? else {
        unreachable!("the track decides about the kind");
    };
    let key = &mut keys[0];
    let new = fill(
        given,
        Gravity {
            magnitude: key.acceleration,
            noise: key.noise,
            direction: key.direction,
            noise_enabled: key.noise_enabled != 0,
        },
    )?;
    (key.acceleration, key.noise) = (new.magnitude, new.noise);
    (key.direction, key.noise_enabled) = (new.direction, new.noise_enabled.into());
    put(draft, &mut done, line, &[frame], Keys::Gravity(keys), &[])?;
    let count = json!({ "frame": frame, "added": done.added, "replaced": done.replaced });
    Ok((new, count))
}

impl PhysicsSet {
    /// The number of `mode` in the document, if the scene takes it now.
    fn number(&self, draft: &mut Draft, mode: &PhysicsMode) -> Result<u8, Fail> {
        match mode {
            PhysicsMode::Off => return Ok(0),
            PhysicsMode::Always => return Ok(1),
            PhysicsMode::OnOff => return Ok(2),
            PhysicsMode::Trace => {}
        }
        if draft.beside.playing {
            let message = "trace には、再生を止めてから切り替えます";
            return Err(fail(Code::Playing, "mode", message));
        }
        let files = &draft.tx.doc().models;
        let pmx = files.iter().any(|m| matches!(m, ModelFile::Pmx(_)));
        if !files.iter().any(|m| matches!(m, ModelFile::Pmd(_))) {
            let message = "trace は PMD のモデル用です。この場面には PMD がありません";
            return Err(fail(Code::BadArgs, "mode", message));
        }
        if pmx {
            let message = "trace は PMD のモデル用で、この場面には PMX もあります。画面では、PMX を選んでいる間は選べません";
            draft.warn("TRACE_WITH_PMX", message, Some("mode"));
        }
        Ok(3)
    }
}

impl Alone for PhysicsReset {
    const NAME: &'static str = "physics.reset";
    const RETURNS: &'static str = "{settled:bool, pumps:int, reason?:str}";
    const WHEN: When = When::Always;

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        is_free(stage.editor)?;
        let reason = if stage.editor.playing() {
            Some("再生中です。次に時刻が進んだときに戻ります")
        } else if stage.editor.doc.pmm.physics.playback_mode == 0 {
            Some("物理が off です。戻すのは、physics.set で物理を入れた後になります")
        } else {
            None
        };
        let pumps = u32::from(reason.is_none());
        if !stage.is_dry() {
            stage.passed = true;
            let now = stage.editor.last_pump_ms.unwrap_or(0);
            let run = |e: &mut Editor| {
                guarded(|| {
                    e.reset_physics();
                    // A window that saves power passes over the scene only after a message.
                    e.message();
                    (0..pumps).try_for_each(|_| e.pump(now))
                })
            };
            let done = stage.editor.look(stage.conn, run);
            done.map_err(|e| stage.refused(e))?;
        }
        let mut out = json!({ "changed": true, "settled": reason.is_none(), "pumps": pumps });
        if let Some(reason) = reason {
            out["reason"] = reason.into();
        }
        Ok(out)
    }
}
