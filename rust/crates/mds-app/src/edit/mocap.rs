//! What a started sensor makes of a model, sample by sample: the part of the MoCap pass that needs
//! no window. [`Take`] is a whole recording made of it, on a copy of the model.

use mds_formats::pmm;
use mds_kinect::capture::TraceSample;
use mds_kinect::joints::Joints;
use mds_kinect::register::register;
use mds_kinect::session::STAGE_RECORDING;
use mds_kinect::{Bone, Capture, IkChain, KeyRegistration, Pump, PumpInput, Sensor, Session};
use mds_pose::model::Model;
use std::collections::BTreeMap;

/// A running session: what `OpenNiInit` leaves behind.
pub(crate) struct Tracker {
    pub sensor: Box<dyn Sensor>,
    pub session: Session,
    /// The Kinect fields of each model, by slot (`currentJoints`, `skeletonHistory`, the trace).
    captures: BTreeMap<u8, Capture>,
}

impl Tracker {
    /// `model`: the slot whose Kinect history starts anew (`ModelInitMorphSlots`).
    pub fn new(sensor: Box<dyn Sensor>, session: Session, model: Option<u8>) -> Tracker {
        let mut tracker = Tracker {
            sensor,
            session,
            captures: BTreeMap::new(),
        };
        if let Some(slot) = model {
            tracker.capture(slot);
        }
        tracker
    }

    fn capture(&mut self, slot: u8) -> &mut Capture {
        let version = self.session.version.code();
        let capture = self.captures.entry(slot);
        capture.or_insert_with(|| Capture::new(version))
    }

    /// Menu 292 gives every model the version of the session.
    pub fn set_versions(&mut self) {
        let version = self.session.version.code();
        self.captures.values_mut().for_each(|c| c.version = version);
    }

    /// How many samples of the model in `slot` are recorded.
    pub fn samples(&self, slot: u8) -> u32 {
        self.captures
            .get(&slot)
            .map_or(0, |c| c.trace().len() as u32)
    }

    pub fn joints(&self, slot: u8) -> Option<&Joints> {
        self.captures.get(&slot).map(|c| &c.joints)
    }

    /// `PumpKinectSkeleton` for a model in both its forms: only what the capture writes of the pose
    /// changes, and no key, no mark and no step to undo.
    pub fn pump(&mut self, saved: &mut pmm::Model, live: &mut Model, input: PumpInput) -> Pump {
        let (mut bones, ik) = standard_bones(saved, live);
        self.capture(saved.slot);
        let capture = self.captures.get_mut(&saved.slot).expect("just made");
        let sensor = &mut self.sensor;
        capture.pump_with_pose(
            input,
            |id, slot| sensor.joint(id, slot),
            &mut bones,
            &ik,
            |index, translation, rotation| {
                let pose = &mut saved.bone_pose[index];
                let bone = &mut live.bones[index];
                if let Some(t) = translation {
                    pose.translation = t;
                    bone.trans = t;
                }
                if let Some(q) = rotation {
                    pose.rotation = q;
                    bone.rot_quat = q;
                }
            },
        )
    }
}

/// A model's bones and IK chains as `ModelStandardPoseSetup` reads them: the PMM names (Shift-JIS,
/// which PMX bones also get on load), the bind height of the live model, the saved pose.
fn standard_bones(m: &pmm::Model, live: &Model) -> (Vec<Bone>, Vec<IkChain>) {
    let bones = m
        .bone_names
        .iter()
        .zip(&m.bone_pose)
        .zip(&live.bones)
        .map(|((name, pose), bone)| {
            let mut field = [0u8; 20];
            let n = name.raw.len().min(19);
            field[..n].copy_from_slice(&name.raw[..n]);
            Bone {
                name: field,
                bind_y: bone.position[1],
                translation: pose.translation,
                rotation: pose.rotation,
            }
        })
        .collect();
    let ik = live
        .iks
        .iter()
        .filter_map(|c| {
            Some(IkChain {
                bone: usize::try_from(c.bone_index).ok()?,
                enabled: c.enabled != 0,
            })
        })
        .collect();
    (bones, ik)
}

/// Why a [`Take`] is over by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Over {
    /// It has as many samples as it was to have.
    Limit,
    EndOfInput,
    LostTracking,
}

/// One recording. The scene goes on without it: the capture poses a copy of the model.
pub(crate) struct Take {
    saved: pmm::Model,
    live: Model,
    /// Samples in a second.
    fps: u32,
    /// The samples until it records; `None` until someone is tracked.
    countdown: Option<u32>,
    /// The first value of `countdown`, and the most samples to record.
    wait: u32,
    longest: u32,
    pub tracking: bool,
}

impl Take {
    /// Of the model `saved`, which `live` poses, at the first frame to record.
    pub fn new(saved: pmm::Model, live: Model, fps: u32, wait: u32, longest: u32) -> Take {
        Take {
            saved,
            live,
            fps,
            countdown: None,
            wait,
            longest,
            tracking: false,
        }
    }

    pub fn state(&self) -> &'static str {
        match self.countdown {
            None => "waiting",
            Some(0) => "recording",
            Some(_) => "countdown",
        }
    }

    /// Takes the next sample of `tracker`. The time of a take goes by its samples, so the same
    /// input makes the same keys however fast it comes. Unlike in the window, a performer who is
    /// lost ends the recording at once: there the keys come only when someone is tracked again.
    pub fn sample(&mut self, tracker: &mut Tracker, mirror: bool, lost_bone: bool) -> Option<Over> {
        self.tracking = tracker.sensor.is_tracking();
        if !self.tracking {
            return match self.countdown {
                _ if tracker.sensor.ended() => Some(Over::EndOfInput),
                Some(_) => Some(Over::LostTracking),
                None => None,
            };
        }
        let countdown = self.countdown.get_or_insert(self.wait);
        let stage = match *countdown {
            0 => STAGE_RECORDING,
            _ => STAGE_RECORDING - 1,
        };
        *countdown = countdown.saturating_sub(1);
        let input = PumpInput {
            tracking: true,
            model_mode: true,
            frame_step_playback: false,
            fps: self.fps as i32,
            stage,
            // The keys are not made here.
            frame: 0,
            mirror,
            lost_bone,
        };
        tracker.pump(&mut self.saved, &mut self.live, input);
        (tracker.samples(self.saved.slot) >= self.longest).then_some(Over::Limit)
    }

    /// The keys of what is recorded, from `frame` on.
    pub fn keys(&self, tracker: &Tracker, frame: u32) -> Vec<KeyRegistration> {
        let capture = tracker.captures.get(&self.saved.slot);
        let trace = capture.map_or(&[][..], |c| c.trace());
        let version = tracker.session.version.code();
        keys(trace, version, frame, &self.saved, &self.live)
    }
}

fn keys(
    trace: &[TraceSample],
    version: u8,
    frame: u32,
    saved: &pmm::Model,
    live: &Model,
) -> Vec<KeyRegistration> {
    let (bones, ik) = standard_bones(saved, live);
    register(trace, version, frame, &bones, &ik)
}

/// Whether a capture of `version` moves any bone of the model.
pub(crate) fn moves(version: u8, saved: &pmm::Model, live: &Model) -> bool {
    !keys(&[[0.0; 77]], version, 0, saved, live).is_empty()
}
