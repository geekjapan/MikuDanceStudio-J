//! What a started sensor makes of a model, sample by sample: the part of the MoCap pass that needs
//! no window.

use mds_formats::pmm;
use mds_kinect::joints::Joints;
use mds_kinect::{Bone, Capture, IkChain, Pump, PumpInput, Sensor, Session};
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
