//! A document as the operations look things up in it: readings in the one of the editor, the steps
//! of an edit in the one that the steps before left.

use super::handles::{fail, Handles, Names};
use super::Fail;
use mds_agent::error::Code;
use mds_agent::spec::BoneSet;
use mds_doc::{Document, ModelFile};
use mds_ops::BoneFacts;
use mds_pose::model::{flag, kind};
use mds_scene::frame::{evaluate_model, ModelPose};
use serde_json::{json, Value};
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

pub struct Sight<'a> {
    doc: &'a Document,
    pub handles: &'a Handles,
    models: Vec<Known<'a>>,
    /// The last frame that [`Sight::keyed`] was asked for.
    keyed: RefCell<Option<(usize, u32, Rc<ModelPose>)>>,
}

/// What was looked up of a model so far.
#[derive(Default)]
struct Known<'a> {
    bones: OnceCell<Names<'a>>,
    morphs: OnceCell<Names<'a>>,
    /// Empty when the file of the model is missing.
    facts: OnceCell<Vec<BoneFacts>>,
}

impl<'a> Sight<'a> {
    pub fn new(doc: &'a Document, handles: &'a Handles) -> Sight<'a> {
        Sight {
            doc,
            handles,
            models: doc.models.iter().map(|_| Known::default()).collect(),
            keyed: RefCell::default(),
        }
    }

    pub fn doc(&self) -> &'a Document {
        self.doc
    }

    pub fn bones(&self, model: usize) -> &Names<'a> {
        let names = &self.models[model].bones;
        names.get_or_init(|| Names::bones(self.doc, model))
    }

    pub fn morphs(&self, model: usize) -> &Names<'a> {
        let names = &self.models[model].morphs;
        names.get_or_init(|| Names::morphs(self.doc, model))
    }

    /// The ID of the model at `model` in `pmm.models`.
    pub fn model(&self, model: usize) -> String {
        let slot = self.doc.pmm.models[model].slot;
        self.handles.model(slot).unwrap_or_default()
    }

    /// The ID of the accessory in `slot`.
    pub fn accessory(&self, slot: u8) -> String {
        self.handles.accessory(slot).unwrap_or_default()
    }

    /// `BoneAt` of a bone as the document stores it, `null` without a model in the slot.
    pub fn bone_at(&self, slot: i32, bone: i32) -> Value {
        let models = &self.doc.pmm.models;
        let model = models.iter().position(|m| i32::from(m.slot) == slot);
        model.map_or(Value::Null, |m| {
            let bone = self.bones(m).label(bone.max(0) as usize);
            json!({ "model": self.model(m), "bone": bone })
        })
    }

    /// `OutsideParent` of a selector.
    pub fn outside_parent(&self, [model, bone]: [i32; 2]) -> Value {
        match model {
            -2 => "ground".into(),
            _ => self.bone_at(model, bone),
        }
    }

    /// The bone that a selector moves; -1 is the whole model.
    pub fn child_bone(&self, model: usize, bone: i32) -> String {
        match usize::try_from(bone) {
            Ok(bone) => self.bones(model).label(bone),
            Err(_) => "root".into(),
        }
    }

    /// The pose that the keys of a model give at `frame`.
    pub fn keyed(&self, model: usize, frame: u32) -> Result<Rc<ModelPose>, Fail> {
        let mut last = self.keyed.borrow_mut();
        if let Some((m, f, pose)) = &*last {
            if (*m, *f) == (model, frame) {
                return Ok(pose.clone());
            }
        }
        let pose = evaluate_model(&self.doc.pmm.models[model], frame);
        let pose = Rc::new(pose.ok_or_else(broken_track)?);
        *last = Some((model, frame, pose.clone()));
        Ok(pose)
    }

    /// Whether bone `i` was moved and not registered: its value is not that of its keys.
    pub fn is_unregistered(&self, model: usize, i: usize) -> Result<bool, Fail> {
        let keyed = self.keyed(model, self.frame())?;
        let now = &self.doc.pmm.models[model].bone_pose[i];
        let key = &keyed.bones[i];
        Ok(differs(&now.translation, &key.translation) || turned(now.rotation, key.rotation))
    }

    /// The same for the value of a morph.
    pub fn is_morph_unregistered(&self, model: usize, i: usize) -> Result<bool, Fail> {
        let keyed = self.keyed(model, self.frame())?;
        let now = self.doc.pmm.models[model].morph_pose[i];
        Ok(differs(&[now], &keyed.morph_values[i..=i]))
    }

    /// The same for what a display key holds: whether the model is shown, its IK and its outside
    /// parents.
    pub fn is_display_unregistered(&self, model: usize) -> Result<bool, Fail> {
        let keyed = self.keyed(model, self.frame())?;
        let now = &self.doc.pmm.models[model];
        let on = |v: &[u8]| v.iter().map(|v| *v != 0).collect::<Vec<_>>();
        // The bone of no parent means nothing.
        let parent = |[model, bone]: [i32; 2]| (model != -1).then_some([model, bone]);
        let links = now.selector_pose.iter().zip(&keyed.selectors);
        let tied = links.map(|(now, key)| {
            (
                parent([now[2], now[3]]),
                [key.linked_model, key.linked_bone],
            )
        });
        Ok((now.selection.load_complete != 0) != (keyed.visible != 0)
            || on(&now.ik_pose) != on(&keyed.ik_enabled)
            || tied.into_iter().any(|(now, key)| now != parent(key)))
    }

    /// The frame that the person looks at.
    pub fn frame(&self) -> u32 {
        self.doc.pmm.timeline.current_frame.max(0) as u32
    }

    fn facts(&self, model: usize, i: usize) -> Option<&BoneFacts> {
        let facts = &self.models[model].facts;
        let facts = facts.get_or_init(|| self.doc.bone_facts(model).unwrap_or_default());
        facts.get(i)
    }

    /// Whether the bone can have others attached to it, and "select all" of the window takes it.
    pub fn is_operable(&self, model: usize, i: usize) -> bool {
        let bone = self.facts(model, i);
        bone.is_some_and(|b| b.kind < kind::INERT_TIP || b.kind == kind::FIXED_AXIS)
    }

    /// Whether the window lets a person move the bone. A PMD says it by the kind.
    pub fn is_movable(&self, model: usize, i: usize) -> bool {
        match &self.doc.models[model] {
            ModelFile::Pmx(p) => p.bones[i].flags & flag::MOVABLE != 0,
            _ => {
                let bone = self.facts(model, i);
                bone.is_some_and(|b| b.kind == kind::MOVE || b.kind == kind::IK)
            }
        }
    }

    /// Whether a rigid body that the physics moves is attached to the bone.
    pub fn is_physical(&self, model: usize, i: usize) -> bool {
        self.doc.has_rigid_body(model, i)
    }

    /// Whether the bone has no parent.
    pub fn is_root(&self, model: usize, i: usize) -> bool {
        self.facts(model, i).is_some_and(|b| b.parent < 0)
    }

    pub fn in_bone_set(&self, model: usize, i: usize, set: BoneSet) -> bool {
        match set {
            BoneSet::Physics => self.is_physical(model, i),
            BoneSet::Root => self.is_root(model, i),
            BoneSet::Unregistered => self.is_unregistered(model, i).unwrap_or(false),
            BoneSet::Operable => self.is_operable(model, i),
        }
    }
}

/// Two evaluations of the same keys differ by less than this.
const SAME: f32 = 1e-4;

pub fn differs(a: &[f32], b: &[f32]) -> bool {
    // Not `any(… > SAME)`: a value that is no number differs.
    !a.iter().zip(b).all(|(a, b)| (a - b).abs() <= SAME)
}

/// The opposite quaternion is the same rotation.
pub fn turned(a: [f32; 4], b: [f32; 4]) -> bool {
    differs(&a, &b) && differs(&a, &b.map(|v| -v))
}

pub fn broken_track() -> Fail {
    let message = "キーのつながりが壊れていて、値を求められません";
    fail(Code::UnsupportedFile, "", message)
}
