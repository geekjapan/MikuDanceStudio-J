//! An edit that acts on another model, mode or frame than the person at the window looks at.
//!
//! The person's own way there, `SelectModel` and a seek, throws away the camera, the light and the
//! poses that are not registered yet. So the commands run on a [`Bench`]: a copy of the document
//! that stands where the edit wants to be, with empty clipboards and undo rings. When it is done,
//! only the content that differs comes back into the document of the person. The values on screen
//! that followed their keys follow the edited keys; the others stay.
//!
//! What such a step leaves on the bench without registering a key from it goes away with the bench.
//! A step that names no frame is for the values on screen themselves ([`Bench::here`]): what it
//! changes of them stays.

use crate::history::{snapshot, Entry};
use crate::model::ModelEdit;
use crate::scope::{self, Content, Scope};
use crate::value::Value;
use crate::{camera_anchors, not, refresh, Command, Document, Error, OutsideParent};
use mds_formats::key_pool::KeyPool;
use mds_formats::pmd::{Joint, Rigid};
use mds_formats::pmm;
use mds_media::background::Viewport;
use mds_pose::model::Model as PoseModel;
use std::borrow::Cow;
use std::collections::BTreeSet;

/// What the next commands of an edit act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Model mode with the model in this slot.
    Model(u8),
    /// Camera mode.
    Scene,
    /// Camera mode with the accessory in this slot.
    Accessory(u8),
}

/// A command that an edit may run on a [`Bench`].
#[derive(Clone, Debug)]
pub struct Edit {
    command: Command,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// It writes a value on screen, which goes away unless a key is registered from it.
    Value,
    /// It writes keys, and then the values on screen come from the keys again.
    Keys,
    Other,
}

impl Edit {
    /// Refuses the commands that move the person's view, that belong to an open dialog or a drag,
    /// and those that replace the project.
    pub fn new(command: Command) -> Result<Edit, Error> {
        use Command::*;
        match command {
            // Where the edit acts is `Bench::at`, and a model comes through `Bench::load_model`.
            SelectModel(_)
            | SelectCameraMode
            | SelectAccessory(_)
            | SetFrame(_)
            | StepFrame { .. }
            | ClickFrame(_)
            | LoadModel { .. } => Err(not("the edit names its model, mode and frame itself")),
            // The person's view.
            FinishPlayback { .. }
            | ResetViewPreset { .. }
            | NumpadViewPreset(_)
            | SetViewOffset(_)
            | SetCameraReference(_)
            | SelectMorphLane { .. }
            | SetPanelExpanded { .. }
            | ToggleDisplayGroup(_)
            | SetEditMode(_)
            | SetTimelineStart(_)
            | SetTrackListScroll(_) => Err(not("the command moves the person's view")),
            // A part of what a dialog, a drag, a button or a key of the window does.
            CloseGravityDialog
            | CloseOutsideParentDialog
            | EditPhysicsRecord { .. }
            | BeginBoneEdit
            | UndoButton
            | RedoButton
            | DeleteKey => Err(not("the command belongs to a dialog or a control")),
            NewScene => Err(not("the command replaces the project")),
            // Values on screen: they stay after `Bench::here`, and a registration of the same step
            // takes them.
            SetBonePose { .. }
            | DragBonePose { .. }
            | BoneReadoutEdit { .. }
            | ZeroBoneRotationAxis { .. }
            | ResetBonePose
            | CopyBonePose
            | PasteBonePose { .. }
            | LoadPose(_)
            | SetMorph { .. }
            | ResetMorphs
            | SetIkEnabled { .. }
            | SetCamera { .. }
            | SetCameraFromMenu { .. }
            | SetCameraParentModel(_)
            | SetCameraParentBone(_)
            | SetLight { .. }
            | SetSelfShadow { .. }
            | SetSelfShadowSlider(_)
            | SetGravityChannel(..)
            | SetGravity { .. }
            | SetAccessory { .. }
            | AccessoryEdit { .. }
            | SetAccessoryParentModel(_)
            | SetAccessoryParentBone(_) => Ok(Edit {
                command,
                kind: Kind::Value,
            }),
            Paste
            | PasteMirrored
            | PasteToSelectedBone
            | DeleteSelectedKeys
            | MoveSelectedKeys(_)
            | LoadMotion(_)
            | FrameLine { .. }
            | CenterPositionBias(_)
            | RemoveUnusedKeys
            | RegisterAllMorphFrames
            | ShiftLipFrames(_)
            | DeleteLipFrames
            | DeleteEyeFrames
            | DeleteEyebrowFrames
            | MultiplyCamera(_)
            | MultiplyBone(_)
            | MultiplyMorph { .. }
            | SetKeyPhysics { .. }
            | ScaleFrames(_) => Ok(Edit {
                command,
                kind: Kind::Keys,
            }),
            // The bones and keys that the next commands of the step act on.
            SelectBones(_)
            | SelectAllBones
            | SelectUnregisteredBones
            | ClearBoneMarks
            | ClearKeySelection
            | SelectKeys { .. }
            | ReplaceKeySelection { .. }
            | SelectAll(_)
            // Keys.
            | RegisterBoneKeys
            | RegisterMorphKey(_)
            | RegisterDisplayKey
            | RegisterGlobalKeys(_)
            | RegisterBlinks { .. }
            | RegisterKinectCapture { .. }
            | RegisterOutsideParents(_)
            | ApplyOutsideParent { .. }
            | Copy
            | Undo
            | Redo
            | CopyInterpolationCurve { .. }
            | PasteInterpolationCurve { .. }
            | ResetInterpolationCurves { .. }
            | SetKeyInterpolation { .. }
            // Models, accessories and files.
            | DeleteModel(_)
            | SetModelFlag { .. }
            | SetEdgeScale(_)
            | SetEnglishName { .. }
            | SetToonFileNames(_)
            | SetPhysicsModel { .. }
            | SetModelPath { .. }
            | SetModelDrawOrder(_)
            | SetModelCalcOrder(_)
            | LoadAccessory { .. }
            | LoadVac { .. }
            | DeleteAccessory(_)
            | SetAccessoryAdditive(_)
            | SetAccessoryOrder(_)
            | RenameAccessory { .. }
            | SetAccessoryRenderSplit(_)
            | LoadWave { .. }
            | LoadBackgroundMovie { .. }
            | LoadBackgroundPicture { .. }
            | ShowBackgroundMovie(_)
            | ShowBackgroundPicture(_)
            // Scene settings.
            | SetRenderSize { .. }
            | SetOutlineColor(_)
            | SetFpsLimit(_)
            | SetViewOption { .. }
            | SetCaptureMode(_)
            | SetPhysicsMode(_)
            | SetFloorVisible(_)
            | SetPlayback { .. }
            | SetFollowCamera(_)
            | SetAutoInterpolation(_)
            | SetPhysicsCheckbox(_) => Ok(Edit {
                command,
                kind: Kind::Other,
            }),
        }
    }

    /// The commands that move the view of the person, for one who asks for just that. They go where
    /// the person stands: after [`Bench::here`] with `None`.
    pub fn view(command: Command) -> Result<Edit, Error> {
        use Command::*;
        match command {
            ResetViewPreset { .. }
            | NumpadViewPreset(_)
            | SetViewOffset(_)
            | SetCameraReference(_) => Ok(Edit {
                command,
                kind: Kind::Value,
            }),
            _ => Err(not("the command does not move the view")),
        }
    }
}

/// The slot of no model and no accessory: `LoadModelFile` and `LoadAccessoryFile` give 0 to 254.
const NOTHING: u8 = 255;

/// The copy of a document that the steps of one edit work on. They start in camera mode at the
/// frame of the person.
pub struct Bench {
    before: Document,
    /// The document of the person with what the edit did up to the last [`Bench::fold`].
    screen: Document,
    doc: Document,
    /// `screen` as of the last [`Bench::close`].
    closed: Document,
    /// The steps write the values on screen ([`Bench::here`]).
    here: bool,
    /// The bench before the first step since the last [`Bench::at`] that wrote a value.
    unwritten: Option<Document>,
    /// The values on screen that the edit wrote.
    written: BTreeSet<Value>,
    /// Deleted since the last fold, and before it.
    leaving: Vec<Scope>,
    deleted: Vec<Scope>,
    /// What a deletion changed, also where the edit tied it again as it was before.
    loose: Vec<Scope>,
    loaded: Vec<Media>,
    /// The slots of the models from before the edit that the steps named, also where there is none.
    named: BTreeSet<u8>,
}

/// The check boxes that the registrars read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyOptions {
    pub auto_interpolation: bool,
    pub physics: bool,
}

/// A file of the scene that its document names but does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Media {
    Wave,
    Movie,
    Picture,
}

/// What an edit did to a document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub scopes: Vec<Scope>,
    /// The models that stay and show other values than before.
    pub shown: Vec<u8>,
    /// Those of them whose bones moved.
    pub moved: Vec<u8>,
    /// The models and accessories that went. Another one may have come into the slot since, even
    /// of the same path and with the same bones.
    pub deleted: Vec<Scope>,
    /// The files that were loaded. One may have the path of the one before and another content.
    pub loaded: Vec<Media>,
    /// The models from before the edit that it knew by their slot: those the steps named, and those
    /// its keys hang on where none of the keys did. Also slots that the steps named in vain.
    pub named: Vec<u8>,
}

impl Bench {
    pub fn new(before: &Document) -> Result<Bench, Error> {
        let mut doc = before.clone();
        let e = &mut doc.edit;
        for m in &mut e.models {
            m.history = Default::default();
        }
        e.model_clipboard = Default::default();
        e.global_clipboard = Default::default();
        e.bone_pose_clipboard = Default::default();
        e.curve_clipboard = Default::default();
        // The physics dialog of the person is open on its own rows.
        e.physics_scratch = None;
        e.physics_sources = None;
        e.outside_parent_applied = false;
        doc.unlink_free_records();
        let frame = before.pmm.timeline.current_frame.max(0) as u32;
        let mut bench = Bench {
            before: before.clone(),
            screen: before.clone(),
            closed: before.clone(),
            doc,
            here: false,
            unwritten: None,
            written: BTreeSet::new(),
            leaving: Vec::new(),
            deleted: Vec::new(),
            loose: Vec::new(),
            loaded: Vec::new(),
            named: BTreeSet::new(),
        };
        bench.at(Target::Scene, frame)?;
        Ok(bench)
    }

    /// The bench as the steps so far left it.
    pub fn doc(&self) -> &Document {
        &self.doc
    }

    /// The document of the person with what the steps before the current one did: its mode, its
    /// selection and its marks are theirs.
    pub fn screen(&self) -> &Document {
        &self.screen
    }

    /// The slots of the models that the steps so far took to be there from before the edit.
    pub fn named(&self) -> Vec<u8> {
        self.named.iter().copied().collect()
    }

    /// Fits the backgrounds that the next steps load to `viewport`, unless the person has a window
    /// to fit them to.
    pub fn fit_media(&mut self, viewport: Viewport) {
        self.doc.edit.viewport.get_or_insert(viewport);
    }

    fn name(&mut self, slot: u8) {
        if self.doc.same_model(&self.before, slot) {
            self.named.insert(slot);
        }
    }

    /// Goes to `target` at `frame`: its values are those of the keys there, and no bone and no
    /// key is selected. The bones that the person posed keep their "edited" mark, as in a seek.
    pub fn at(&mut self, target: Target, frame: u32) -> Result<(), Error> {
        self.leave()?;
        self.unwritten = None;
        self.turn(target)?;
        let doc = &mut self.doc;
        doc.pmm.timeline.current_frame = i32::try_from(frame).map_err(|_| not("no such frame"))?;
        if doc.camera_mode() {
            doc.refresh_global_tracks();
            return Ok(());
        }
        let i = doc.active_model()?;
        doc.seek(i);
        Ok(())
    }

    /// Goes to `target` on the screen of the person, with no bone and no key selected: the values
    /// are those that the person sees, with what the edit did to them so far. What the next steps
    /// change of them stays, also when a later step changes keys: then only the values that were
    /// those of the keys follow. `None` is where the person stands, with their mode and selection.
    pub fn here(&mut self, target: Option<Target>) -> Result<(), Error> {
        self.fold()?;
        self.here = true;
        let (doc, screen) = (&mut self.doc, &self.screen);
        doc.put_values(screen);
        let (p, q) = (&mut doc.pmm, &screen.pmm);
        p.timeline.current_frame = q.timeline.current_frame;
        if let Some(target) = target {
            return self.turn(target);
        }
        p.settings.options[0] = q.settings.options[0];
        p.selected_model_slot = q.selected_model_slot;
        p.selected_accessory_slot = q.selected_accessory_slot;
        if let (Some(i), Some(j)) = (doc.active(), screen.active()) {
            let (m, was) = (&mut doc.pmm.models[i], &screen.pmm.models[j]);
            m.selection.selected_bone = was.selection.selected_bone;
            for (b, was) in m.bone_pose.iter_mut().zip(&was.bone_pose) {
                b.flags[2] = was.flags[2];
            }
        }
        Ok(())
    }

    /// The mode and the selection of `target`.
    fn turn(&mut self, target: Target) -> Result<(), Error> {
        if let Target::Model(slot) = target {
            self.name(slot);
        }
        let doc = &mut self.doc;
        let p = &mut doc.pmm;
        // An undo goes back to the frame of its step, and that is no longer where the edit is.
        for m in doc.edit.models.iter_mut().filter(|m| m.history.pushed > 0) {
            m.history = Default::default();
        }
        // What the person has selected is nothing to the edit.
        (p.selected_model_slot, p.selected_accessory_slot) = (NOTHING, NOTHING);
        match target {
            Target::Model(slot) => {
                let i = scope::model(p, slot).ok_or(not("no model in that slot"))?;
                p.selected_model_slot = slot;
                let m = &mut p.models[i];
                m.bone_pose.iter_mut().for_each(|b| b.flags[2] = 0);
                m.selection.selected_bone = -1;
            }
            Target::Accessory(slot) => {
                scope::accessory(p, slot).ok_or(not("no accessory in that slot"))?;
                p.selected_accessory_slot = slot;
            }
            Target::Scene => {}
        }
        p.settings.options[0] = u8::from(!matches!(target, Target::Model(_)));
        doc.clear_marks();
        Ok(())
    }

    /// The steps after are not for the values on screen.
    fn leave(&mut self) -> Result<(), Error> {
        if self.here {
            self.fold()?;
            self.here = false;
        }
        Ok(())
    }

    /// The values that the steps since the last [`Bench::at`] wrote and registered no key from.
    /// They go away with the bench, so whoever asked for them is to be told.
    pub fn dropped(&self) -> Vec<Value> {
        let Some(before) = self.unwritten.as_ref().filter(|_| !self.here) else {
            return Vec::new();
        };
        let mut values = self.doc.changed_values(before);
        let slots: Vec<u8> = values.iter().filter_map(|v| v.model()).collect();
        let (keyed, scene) = (self.doc.by_keys(&slots), self.doc.scene_by_keys());
        values.retain(|v| {
            let of = if v.model().is_some() { &keyed } else { &scene };
            !of.has(&self.doc, *v)
        });
        values
    }

    pub fn apply(&mut self, edit: Edit) -> Result<(), Error> {
        self.apply_as(edit, None)
    }

    /// As [`Bench::apply`], as if the check boxes of the person for automatic interpolation and
    /// for physics were these.
    pub fn apply_as(
        &mut self,
        Edit { command, kind }: Edit,
        options: Option<KeyOptions>,
    ) -> Result<(), Error> {
        if self.here && matches!(command, Command::Undo | Command::Redo) {
            return Err(not("an edit does not undo what is on screen"));
        }
        let keys = self.here && kind == Kind::Keys;
        if keys && !self.doc.changed_values(&self.screen).is_empty() {
            self.fold()?;
        } else if !self.here && kind == Kind::Value && self.unwritten.is_none() {
            self.unwritten = Some(self.doc.clone());
        }
        let mut parent = |parent: &OutsideParent| {
            if let OutsideParent::Bone { model, .. } = parent {
                self.name(*model);
            }
        };
        match &command {
            Command::ApplyOutsideParent { parent: on, .. } => parent(on),
            Command::RegisterOutsideParents(parents) => parents.iter().for_each(parent),
            Command::DeleteModel(slot)
            | Command::SetCameraParentModel(Some(slot))
            | Command::SetAccessoryParentModel(Some(slot)) => self.name(*slot),
            _ => {}
        }
        let doc = &mut self.doc;
        match command {
            // A rigid-body bone registers what the physics left on it. The world stands at the
            // frame of the person, so elsewhere that is the pose on the bench, and here it is for
            // a bone that this edit posed.
            Command::RegisterBoneKeys => {
                let i = doc.active_model()?;
                let m = &doc.pmm.models[i];
                let was = scope::model(&self.before.pmm, m.slot);
                let was = was.filter(|_| self.here && doc.same_model(&self.before, m.slot));
                let left = was.and_then(|j| {
                    let left = self.before.edit.models[j].physics_pose.as_ref()?;
                    Some(left.iter().zip(&self.before.pmm.models[j].bone_pose))
                });
                let pose = m.bone_pose.iter().map(|b| (b.rotation, b.translation));
                let mut pose: Vec<_> = pose.collect();
                for ((pose, b), (left, was)) in pose
                    .iter_mut()
                    .zip(&m.bone_pose)
                    .zip(left.into_iter().flatten())
                {
                    if same_place(b, was) {
                        *pose = *left;
                    }
                }
                doc.edit.models[i].physics_pose = Some(pose);
            }
            // Reads the pose of another model.
            Command::ApplyOutsideParent { .. } | Command::SetCameraParentModel(_) => {
                self.bring_others()?
            }
            _ => {}
        }
        let doc = &mut self.doc;
        let deleted = match command {
            Command::DeleteModel(slot) => Some(Scope::Model(slot)),
            Command::DeleteAccessory(slot) => Some(Scope::Accessory(slot)),
            _ => None,
        };
        let loaded = match command {
            Command::LoadWave { .. } => Some(Media::Wave),
            Command::LoadBackgroundMovie { .. } => Some(Media::Movie),
            Command::LoadBackgroundPicture { .. } => Some(Media::Picture),
            _ => None,
        };
        let e = &mut doc.edit;
        let theirs = (e.auto_interpolation, e.physics_checkbox);
        if let Some(o) = options {
            (e.auto_interpolation, e.physics_checkbox) = (o.auto_interpolation, o.physics);
        }
        // The camera leaves a bone where the person sees it, also one that the physics moves.
        let stepped = self.here;
        let mut anchors = |doc: &Document, _| Ok(camera_anchors(doc, &doc.posed_models(stepped)));
        let done = doc.apply_with_camera_pose(command, &mut anchors);
        if options.is_some() {
            (doc.edit.auto_interpolation, doc.edit.physics_checkbox) = theirs;
        }
        done?;
        self.leaving.extend(deleted);
        self.loaded.extend(loaded);
        if keys {
            // The values that no key holds are not gone for it, and the others follow the keys.
            self.here = false;
            self.fold()?;
            self.here = true;
            self.doc.put_values(&self.screen);
        }
        Ok(())
    }

    /// The other models as their keys have them at the frame of the bench, away from the screen.
    fn bring_others(&mut self) -> Result<(), Error> {
        let own = self.doc.active();
        let others = (0..self.doc.models.len()).filter(|other| Some(*other) != own);
        for other in others.filter(|_| !self.here) {
            self.doc.seek(other);
        }
        Ok(())
    }

    /// Every model as it stands where the bench is. The physics is that of the screen, and away
    /// from there the bones that it moves have their own pose.
    pub fn posed(&mut self) -> Result<Vec<PoseModel>, Error> {
        self.bring_others()?;
        Ok(self.doc.posed_models(self.here))
    }

    /// The first frame of each random blink between two frames. With a `seed` they are the same
    /// ones every time, and those that a person draws next are as without them.
    pub fn draw_blinks(&mut self, start: u32, end: u32, seed: Option<u32>) -> Vec<u32> {
        let edit = &mut self.doc.edit;
        let (mut rand, mut phase) = match seed {
            Some(seed) => (mds_ops::MsvcRand(seed), 0),
            None => (edit.rand, edit.blink_phase),
        };
        let blinks = mds_ops::draw_blinks(start as i32, end as i32, &mut rand, &mut phase);
        if seed.is_none() {
            (edit.rand, edit.blink_phase) = (rand, phase);
        }
        blinks.into_iter().map(|frame| frame as u32).collect()
    }

    /// Adds the model of the file `data`, stored as `path`. Returns its slot; the steps after go
    /// there with [`Bench::at`].
    pub fn load_model(&mut self, path: String, data: Vec<u8>) -> Result<u8, Error> {
        self.leave()?;
        self.doc.pmm.settings.options[0] = 0;
        self.doc.apply(Command::LoadModel { path, data })?;
        Ok(self.doc.pmm.selected_model_slot)
    }

    /// The rigid bodies and joints of the model here. `rows` are the rows of its file that they
    /// were, in order, for what only a PMX holds of them; those after the last one are new.
    pub fn set_bodies(
        &mut self,
        rigids: Vec<Rigid>,
        joints: Vec<Joint>,
        rows: [Vec<usize>; 2],
    ) -> Result<(), Error> {
        self.doc.edit.physics_sources = Some(rows);
        let set = Edit::new(Command::SetPhysicsModel { rigids, joints });
        let done = set.and_then(|set| self.apply(set));
        self.doc.edit.physics_sources = None;
        done
    }

    /// The toon files of the PMD here. Unlike [`Command::SetToonFileNames`] it also brings a
    /// default name back.
    pub fn set_toons(&mut self, names: &[String; 10]) -> Result<(), Error> {
        self.doc.put_toons(names, true)
    }

    /// The question that the window asks before it closes covers the file of the model here, as
    /// after OK in one of the dialogs that edit it.
    pub fn file_edited(&mut self) {
        self.doc.edit.enhanced_model_dirty = true;
    }

    /// The PMD here was written to `path` ([`Document::pmd_file`]): the file of the model now.
    pub fn model_saved(&mut self, path: &str) -> Result<(), Error> {
        self.doc.model_saved(path)
    }

    /// Whether the steps since the last call changed anything that stays.
    pub fn close(&mut self) -> Result<bool, Error> {
        let files = |b: &Bench| (b.loaded.len(), b.deleted.len());
        let were = files(self);
        self.fold()?;
        // A step may have folded before.
        let before = std::mem::replace(&mut self.closed, self.screen.clone());
        Ok(files(self) != were
            || !self.screen.changed(&before).is_empty()
            || !self.screen.changed_values(&before).is_empty())
    }

    /// The content of `scopes` as `then` has it, and with `alone` also what no scope holds.
    pub(crate) fn put(&mut self, scopes: &[Scope], then: &Document, alone: bool) {
        let doc = &mut self.doc;
        doc.put(scopes, then);
        if alone {
            doc.pmm.timeline.last_registered_frame = then.pmm.timeline.last_registered_frame;
            let (e, was) = (&mut doc.edit, &then.edit);
            e.enhanced_model_dirty = was.enhanced_model_dirty;
            e.rand = was.rand;
            e.blink_phase = was.blink_phase;
        }
    }

    /// The document to write keys of `model` or of the scene into directly, away from the screen.
    pub(crate) fn keys_mut(&mut self, model: Option<usize>) -> Result<&mut Document, Error> {
        self.leave()?;
        self.unwritten = None;
        if let Some(m) = model {
            self.name(self.doc.pmm.models[m].slot);
        }
        Ok(&mut self.doc)
    }

    /// The document to write values on screen into directly, after [`Bench::here`].
    pub(crate) fn doc_mut(&mut self) -> &mut Document {
        &mut self.doc
    }

    /// The document of the person with the content of the bench and the values that the steps wrote
    /// on screen: one step to undo on every model whose bone keys or pose the edit changed.
    pub fn finish(self) -> Result<(Document, Changes), Error> {
        self.merge(Document::push_edit)
    }

    /// Brings the content of the bench into `screen`, and the values that the steps wrote if they
    /// were for the screen.
    fn fold(&mut self) -> Result<(), Error> {
        let bench = &self.doc;
        let values = match self.here {
            true => bench.changed_values(&self.screen),
            false => Vec::new(),
        };
        let mut scopes = bench.changed(&self.screen);
        let mut deleted = std::mem::take(&mut self.leaving);
        // The person's document without what went: whatever is in a slot of it now is new there.
        let mut left = Cow::Borrowed(&self.screen);
        if !deleted.is_empty() {
            left.to_mut().delete(&mut deleted)?;
            // What the edit tied again as it was before is still loose here.
            let loose = bench.changed(&left);
            scopes.extend(&loose);
            self.loose.extend(loose);
        }
        scopes.extend(&deleted);
        if !self.loaded.is_empty() {
            // The same file may come with another access.
            scopes.push(Scope::Media);
        }
        scopes.sort_unstable();
        scopes.dedup();
        let mut doc = Document::clone(&left);
        doc.put(&scopes, bench);
        doc.pmm.timeline.last_registered_frame = bench.pmm.timeline.last_registered_frame;
        let (e, from) = (&mut doc.edit, &bench.edit);
        e.enhanced_model_dirty = from.enhanced_model_dirty;
        e.rand = from.rand;
        e.blink_phase = from.blink_phase;
        doc.marks_from(&left);
        doc.follow_keys(&left, &scopes);
        for value in &values {
            doc.put_value(*value, bench);
        }
        self.written.extend(values);
        self.deleted.extend(deleted);
        self.screen = doc;
        Ok(())
    }

    /// `undo` writes the undo rings of the new document. It gets the one before too, and the
    /// values that the steps wrote.
    pub(crate) fn merge(
        mut self,
        undo: impl FnOnce(&mut Document, &Document, &[Value]),
    ) -> Result<(Document, Changes), Error> {
        self.fold()?;
        let Bench {
            before,
            screen: mut doc,
            written,
            mut deleted,
            loose,
            loaded,
            mut named,
            ..
        } = self;
        // One that the edit itself brought is nothing to anyone else.
        let known = |doc: &Document, scope: &Scope| match *scope {
            Scope::Model(slot) => scope::model(&doc.pmm, slot).is_some(),
            Scope::Accessory(slot) => scope::accessory(&doc.pmm, slot).is_some(),
            _ => true,
        };
        deleted.retain(|scope| known(&before, scope));
        let written = written.into_iter().filter(|v| {
            let there = |slot| doc.same_model(&before, slot);
            v.model().is_none_or(there) && !doc.same_value(&before, *v, true)
        });
        let written: Vec<Value> = written.collect();
        let mut scopes = doc.changed(&before);
        scopes.extend(loose);
        scopes.extend(&deleted);
        scopes.extend(written.iter().map(|v| Scope::Shown(*v)));
        if !loaded.is_empty() {
            scopes.push(Scope::Media);
        }
        scopes.retain(|scope| known(&before, scope) || known(&doc, scope));
        scopes.sort_unstable();
        scopes.dedup();
        deleted.sort_unstable();
        deleted.dedup();
        undo(&mut doc, &before, &written);
        for scope in &scopes {
            let was = scope::parents(&before.pmm, *scope);
            named.extend(scope::parents(&doc.pmm, *scope).difference(&was));
        }
        // One that the edit loaded is not from before. A slot that is empty in both stays: a step
        // that hangs something on it does nothing and does not fail.
        named.retain(|slot| doc.same_model(&before, *slot));
        let named = named.into_iter().collect();
        let (shown, moved) = doc.stirred(&before, &deleted);
        let changes = Changes {
            scopes,
            shown,
            moved,
            deleted,
            loaded,
            named,
        };
        Ok((doc, changes))
    }
}

fn same_place(a: &pmm::BonePose, b: &pmm::BonePose) -> bool {
    a.translation == b.translation && a.rotation == b.rotation
}

fn clear_marks<K: Content>(pool: &mut KeyPool<K>) {
    let heads = (0..).zip(pool.heads());
    let marked: Vec<u32> = heads
        .chain(pool.records().iter().map(|(i, k)| (*i, k)))
        .filter(|(_, k)| k.mark() != 0)
        .map(|(i, _)| i)
        .collect();
    // Leaves a pool without a mark shared.
    for i in marked {
        pool.get_mut(i).expect("listed above").set_mark(0);
    }
}

/// Takes the links out of the free records.
fn unlink_free<K: Content>(pool: &mut KeyPool<K>) {
    let linked = |k: &K| k.frame() == 0 && (k.previous(), k.next()) != (0, 0);
    let records = pool.records().iter().filter(|(_, k)| linked(k));
    let records: Vec<u32> = records.map(|(i, _)| *i).collect();
    for i in records {
        pool.get_mut(i).expect("listed above").relink(0, 0, 0);
    }
}

fn same_marks<K: Content>(a: &KeyPool<K>, b: &KeyPool<K>) -> bool {
    let mut same = true;
    let mark = |k: Option<&K>| k.map_or(0, K::mark);
    let each = |_, a, b| same &= mark(a) == mark(b);
    a.differing(b, |a, b| a.mark() == b.mark(), each);
    same
}

/// A key that stands where `before` has one of the same frame takes the mark of that one. A key
/// of the edit has none.
fn take_marks<K: Content>(pool: &mut KeyPool<K>, before: &KeyPool<K>) {
    let same = |a: &K, b: &K| a.mark() == b.mark() && a.frame() == b.frame();
    let mut marks = Vec::new();
    pool.differing(before, same, |i, now, was| {
        if let Some(now) = now {
            let was = was.filter(|was| was.frame() == now.frame());
            marks.push((i, was.map_or(0, K::mark)));
        }
    });
    for (i, mark) in marks {
        pool.get_mut(i).expect("listed above").set_mark(mark);
    }
}

impl Document {
    /// Makes the free records of the models as the registrars take them to be. A key that the
    /// delete of a frame line shifts onto frame 0 leaves its links behind, as in the C++. The next
    /// key at the end of a track that gets the record would go on into the track they lead to.
    pub(crate) fn unlink_free_records(&mut self) {
        for m in &mut self.pmm.models {
            unlink_free(&mut m.bone_keys);
            unlink_free(&mut m.morph_keys);
        }
    }

    /// The models that are in both documents, by their index in each.
    pub(crate) fn kept(&self, before: &Document) -> Vec<(usize, usize)> {
        let models = self.pmm.models.iter().enumerate();
        models
            .filter_map(|(i, m)| Some((i, scope::model(&before.pmm, m.slot)?)))
            .collect()
    }

    /// The models that show other values than in `before`, and those of them whose bones moved, but
    /// for the `deleted` ones.
    fn stirred(&self, before: &Document, deleted: &[Scope]) -> (Vec<u8>, Vec<u8>) {
        let (mut shown, mut moved) = (Vec::new(), Vec::new());
        // Against what is on screen, where a model may still hang on one that went.
        for (i, j) in self.kept(before) {
            let (m, was) = (&self.pmm.models[i], &before.pmm.models[j]);
            if deleted.contains(&Scope::Model(m.slot)) {
                continue;
            }
            let bones = m.bone_pose.iter().zip(&was.bone_pose);
            let stands = bones
                .clone()
                .all(|(a, b)| same_place(a, b) && a.flags[0] == b.flags[0])
                && (&m.ik_pose, &m.selector_pose) == (&was.ik_pose, &was.selector_pose);
            if !stands {
                moved.push(m.slot);
            }
            if !stands
                || m.morph_pose != was.morph_pose
                || m.selection.load_complete != was.selection.load_complete
            {
                shown.push(m.slot);
            }
        }
        (shown, moved)
    }

    /// The document after up to `steps` undos of the model in `slot`, or redos, as Ctrl+Z and
    /// Ctrl+X do them when that model is selected, and how many there were to do. The person keeps
    /// their mode and selection.
    pub fn undone(
        &self,
        slot: u8,
        undo: bool,
        steps: u32,
    ) -> Result<(Document, Changes, u32), Error> {
        let i = scope::model(&self.pmm, slot).ok_or(not("no model in that slot"))?;
        let mut doc = self.clone();
        let mut done = 0;
        while done < steps {
            let ring = &doc.edit.models[i].history;
            if !(if undo {
                ring.undo_dirty
            } else {
                ring.redo_dirty
            }) {
                break;
            }
            doc.step_history(i, undo);
            done += 1;
        }
        let mut scopes = doc.changed(self);
        let mut values = match doc.frame() == self.frame() {
            true => doc.changed_values(self),
            false => doc.set_since(self),
        };
        values.retain(|v| v.model() == Some(slot));
        scopes.extend(values.into_iter().map(Scope::Shown));
        let (shown, moved) = doc.stirred(self, &[]);
        let changes = Changes {
            scopes,
            shown,
            moved,
            named: vec![slot],
            ..Changes::default()
        };
        Ok((doc, changes, done))
    }

    /// The values of the model in `slot` that no key held and that are gone after up to `steps`
    /// redos: like the button of the window, the redo of keys shows what the keys say.
    pub fn dropped_by_redo(&self, slot: u8, steps: u32) -> Vec<Value> {
        let Some(i) = scope::model(&self.pmm, slot) else {
            return Vec::new();
        };
        let mut doc = self.clone();
        let mut dropped = Vec::new();
        for _ in 0..steps {
            if !doc.edit.models[i].history.redo_dirty {
                break;
            }
            let before = doc.clone();
            doc.step_history(i, false);
            // Before the first seek the frames beside an outside parent may be others.
            let link =
                |doc: &Document, n| doc.pmm.models[i].selector_pose[n as usize][2..].to_vec();
            let mut values = doc.changed_values(&before);
            values.retain(|v| match *v {
                Value::Parent(of, n) => of == slot && link(&doc, n) != link(&before, n),
                _ => v.model() == Some(slot) && !doc.same_value(&before, *v, false),
            });
            if values.is_empty() {
                continue;
            }
            let (was, is) = (before.by_keys(&[slot]), doc.by_keys(&[slot]));
            values.retain(|v| !was.has(&before, *v) && is.has(&doc, *v));
            dropped.extend(values);
        }
        dropped.sort_unstable();
        dropped.dedup();
        dropped
    }

    /// The marks of the keys that the commands of the current mode act on.
    fn clear_marks(&mut self) {
        match (self.camera_mode(), self.active()) {
            (true, _) => self.clear_marks_of(None),
            (false, Some(model)) => self.clear_marks_of(Some(model)),
            (false, None) => {}
        }
    }

    /// Clears the marks of all keys of the model at `model` in `pmm.models`, or else of the scene.
    pub fn clear_marks_of(&mut self, model: Option<usize>) {
        let p = &mut self.pmm;
        if let Some(m) = model {
            let m = &mut p.models[m];
            clear_marks(&mut m.bone_keys);
            clear_marks(&mut m.morph_keys);
            clear_marks(&mut m.display_keys);
            return;
        }
        clear_marks(&mut p.camera);
        clear_marks(&mut p.light);
        clear_marks(&mut p.self_shadow);
        clear_marks(&mut p.gravity);
        for a in &mut p.accessories {
            clear_marks(&mut a.keys);
        }
    }

    /// Whether the same keys are marked in both.
    pub(crate) fn same_marks(&self, other: &Document) -> bool {
        let (p, q) = (&self.pmm, &other.pmm);
        let models = self.kept(other).into_iter().all(|(i, j)| {
            let (a, b) = (&p.models[i], &q.models[j]);
            same_marks(&a.bone_keys, &b.bone_keys)
                && same_marks(&a.morph_keys, &b.morph_keys)
                && same_marks(&a.display_keys, &b.display_keys)
        });
        models
            && same_marks(&p.camera, &q.camera)
            && same_marks(&p.light, &q.light)
            && same_marks(&p.self_shadow, &q.self_shadow)
            && same_marks(&p.gravity, &q.gravity)
            && p.accessories.iter().all(|a| {
                let of = scope::accessory(q, a.slot);
                of.is_none_or(|j| same_marks(&a.keys, &q.accessories[j].keys))
            })
    }

    /// The frames beside the outside parents as in `then`, whose keys are back. A PMM may hold others
    /// there than its keys say, and an edit of the model brought them in line. Not where someone
    /// else did it: they are no longer those of `after`, the end of the edits, in `now`.
    pub(crate) fn frames_from(&mut self, then: &Document, after: &Document, now: &Document) {
        if [after, now, self].iter().any(|d| d.frame() != then.frame()) {
            return;
        }
        for (i, j) in self.kept(then) {
            let (m, was) = (&mut self.pmm.models[i], &then.pmm.models[j]);
            let of = |doc: &Document| scope::model(&doc.pmm, was.slot);
            let (Some(a), Some(n)) = (of(after), of(now)) else {
                continue;
            };
            let (a, n) = (&after.pmm.models[a], &now.pmm.models[n]);
            if !scope::same_pool(&m.display_keys, &was.display_keys) {
                continue;
            }
            let theirs = a.selector_pose.iter().zip(&n.selector_pose);
            let mine = m.selector_pose.iter_mut().zip(&was.selector_pose);
            for ((v, was), (a, n)) in mine.zip(theirs) {
                if a == n && v[2..] == was[2..] {
                    *v = *was;
                }
            }
        }
    }

    pub(crate) fn marks_from(&mut self, before: &Document) {
        for (i, j) in self.kept(before) {
            let (m, was) = (&mut self.pmm.models[i], &before.pmm.models[j]);
            take_marks(&mut m.bone_keys, &was.bone_keys);
            take_marks(&mut m.morph_keys, &was.morph_keys);
            take_marks(&mut m.display_keys, &was.display_keys);
        }
        let (p, was) = (&mut self.pmm, &before.pmm);
        take_marks(&mut p.camera, &was.camera);
        take_marks(&mut p.light, &was.light);
        take_marks(&mut p.self_shadow, &was.self_shadow);
        take_marks(&mut p.gravity, &was.gravity);
        for a in &mut p.accessories {
            if let Some(j) = scope::accessory(was, a.slot) {
                take_marks(&mut a.keys, &was.accessories[j].keys);
            }
        }
    }

    /// The model `i` as its keys show it at `frame`.
    pub(crate) fn keyed_model(&self, i: usize, frame: u32) -> pmm::Model {
        let mut m = self.pmm.models[i].clone();
        let mode = self.pmm.physics.playback_mode;
        refresh::seek_model(&mut m, &self.models[i], frame, mode);
        m
    }

    /// The values on screen that were those of the keys of `before` become those of the keys now.
    /// The others are not registered yet and stay, as they do when a person registers a key. They
    /// are told by their value: the "edited" mark of a bone outlives a change of frame.
    fn follow_keys(&mut self, before: &Document, scopes: &[Scope]) {
        let kept = self.kept(before);
        for i in 0..self.pmm.models.len() {
            if !scopes.contains(&Scope::Model(self.pmm.models[i].slot)) {
                continue;
            }
            let now = self.keyed_model(i, self.frame());
            let m = &mut self.pmm.models[i];
            let Some(&(_, j)) = kept.iter().find(|k| k.0 == i) else {
                // A new model, as it stands after a load.
                *m = now;
                for (n, b) in m.bone_pose.iter_mut().enumerate() {
                    b.flags[1..].copy_from_slice(&[0, u8::from(n == 0)]);
                }
                m.selection.selected_bone = 0;
                continue;
            };
            let was = before.keyed_model(j, before.frame());
            for ((b, was), now) in m
                .bone_pose
                .iter_mut()
                .zip(&was.bone_pose)
                .zip(now.bone_pose)
            {
                if same_place(b, was) {
                    (b.translation, b.rotation) = (now.translation, now.rotation);
                    b.flags[0] = now.flags[0];
                }
            }
            for ((v, was), now) in m
                .morph_pose
                .iter_mut()
                .zip(was.morph_pose)
                .zip(now.morph_pose)
            {
                if *v == was {
                    *v = now;
                }
            }
            for ((v, was), now) in m.ik_pose.iter_mut().zip(was.ik_pose).zip(now.ik_pose) {
                if *v == was {
                    *v = now;
                }
            }
            let selectors = m.selector_pose.iter_mut().zip(was.selector_pose);
            for ((v, was), now) in selectors.zip(now.selector_pose) {
                // The parent alone: a deleted one leaves the first two, the frames of its keys.
                if v[2..] == was[2..] {
                    *v = now;
                }
            }
            let visible = &mut m.selection.load_complete;
            if *visible == was.selection.load_complete {
                *visible = now.selection.load_complete;
            }
        }
        let frame = self.frame();
        for a in &mut self.pmm.accessories {
            if scope::accessory(&before.pmm, a.slot).is_none() {
                refresh::accessory(a, frame);
            }
        }
        if !self.follows_global_keys() {
            return;
        }
        let mut keyed = before.clone();
        keyed.refresh_global_tracks();
        let (was, k) = (&before.pmm, &keyed.pmm);
        let p = &mut self.pmm;
        let camera = |p: &pmm::Pmm| {
            let a = &p.appearance;
            (
                (p.camera_state, p.camera_perspective, p.settings.camera_fov),
                (a.camera_parent_model, a.camera_parent_bone),
            )
        };
        // In camera mode the view of a camera on a parent writes the first three over the next
        // three (`prepare_camera_frame`), and so over the distance of the key. In model mode it
        // is moved again after the keys and never compares equal: there it stays until the next
        // change of frame.
        let mut on_parent = k.clone();
        if before.camera_mode() {
            on_parent.camera_state.copy_within(..3, 3);
        }
        if [k, &on_parent].iter().any(|k| camera(k) == camera(was)) {
            refresh::camera(p);
        }
        if was.light_state == k.light_state {
            refresh::light(p);
        }
        if (was.physics_interval, before.edit.self_shadow_mode)
            == (k.physics_interval, keyed.edit.self_shadow_mode)
        {
            refresh::self_shadow(p, &mut self.edit.self_shadow_mode);
        }
        let gravity = |p: &pmm::Pmm| {
            let g = &p.physics;
            (
                (g.gravity_magnitude, g.gravity_direction),
                (g.gravity_noise, g.gravity_noise_enabled),
            )
        };
        if gravity(was) == gravity(k) {
            refresh::gravity(p);
        }
        let on_keys = before.accessories_on_keys();
        for a in &mut p.accessories {
            if on_keys.contains(&a.slot) {
                refresh::accessory(a, frame);
            }
        }
    }

    /// In model mode without camera follow the camera, the light and so on follow no key.
    /// Whether the camera, the light and so on show what their keys say: not while model mode has a
    /// view of its own.
    pub fn follows_global_keys(&self) -> bool {
        self.camera_mode() || self.pmm.appearance.follow_camera != 0
    }

    /// The accessories that stand where their keys have them.
    fn accessories_on_keys(&self) -> Vec<u8> {
        if !self.follows_global_keys() {
            return Vec::new();
        }
        let on_keys = |a: &&pmm::Accessory| {
            let mut keyed = (*a).clone();
            refresh::accessory(&mut keyed, self.frame());
            keyed.state == a.state
        };
        let accessories = self.pmm.accessories.iter().filter(on_keys);
        accessories.map(|a| a.slot).collect()
    }

    /// Deletes what an edit deleted, and leaves what the person had selected or tied to it as the
    /// delete buttons of the window do. Takes out of `deleted` what was not here.
    fn delete(&mut self, deleted: &mut Vec<Scope>) -> Result<(), Error> {
        let on_keys = self.accessories_on_keys();
        let mut found = Vec::new();
        for scope in std::mem::take(deleted) {
            match scope {
                Scope::Model(slot) if scope::model(&self.pmm, slot).is_some() => {
                    self.detach_model(slot)?;
                    if self.pmm.selected_model_slot == slot {
                        self.apply(Command::SelectCameraMode)?;
                    }
                }
                Scope::Accessory(slot) if scope::accessory(&self.pmm, slot).is_some() => {
                    let selected = self.pmm.selected_accessory_slot;
                    self.delete_accessory(slot)?;
                    if selected != slot {
                        self.pmm.selected_accessory_slot = selected;
                    }
                }
                _ => continue,
            }
            found.push(scope);
        }
        *deleted = found;
        // A key loses its visible flag with its parent, and the values on screen do not.
        let frame = self.frame();
        for a in &mut self.pmm.accessories {
            if on_keys.contains(&a.slot) {
                refresh::accessory(a, frame);
            }
        }
        Ok(())
    }

    fn push_edit(&mut self, before: &Document, written: &[Value]) {
        for (i, j) in self.kept(before) {
            let (m, was) = (&self.pmm.models[i], &before.pmm.models[j]);
            if !self.same_model(before, m.slot) {
                continue;
            }
            let mut keys = Vec::new();
            scope::differing(&m.bone_keys, &was.bone_keys, |i, was| {
                keys.push((i, was.cloned()));
            });
            let bones = 0..was.bone_pose.len();
            let (frame, pose) = (before.frame(), || snapshot(was, bones.clone()));
            let posed = |v: &Value| matches!(v, Value::Bone(slot, _) if *slot == m.slot);
            let posed = written.iter().any(posed).then(|| Entry::Pose {
                frame,
                pose: pose(),
                after: snapshot(m, bones.clone()),
            });
            if posed.is_none() && keys.is_empty() {
                continue;
            }
            let ModelEdit { history, visit, .. } = &mut self.edit.models[i];
            let since = history.pushed;
            let Some(posed) = posed else {
                let pose = pose();
                history.push(Entry::BoneKeys { frame, pose, keys });
                history.stamp(since, *visit, frame);
                continue;
            };
            if !keys.is_empty() {
                // Undone and redone with the pose, as one.
                let pose = pose();
                history.push(Entry::ChainedBoneKeys { frame, pose, keys });
            }
            history.push(posed);
            history.stamp(since, *visit, frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_takes_no_command_that_moves_the_person_or_replaces_the_project() {
        use Command::*;
        let refused = [
            SelectModel(0),
            SelectCameraMode,
            SelectAccessory(0),
            SetFrame(1),
            ClickFrame(1),
            LoadModel {
                path: String::new(),
                data: Vec::new(),
            },
            NewScene,
            SetEditMode(1),
            SetViewOffset([0.0; 2]),
            SetTimelineStart(1),
            UndoButton,
            CloseGravityDialog,
        ];
        for command in refused {
            let name = format!("{command:?}");
            assert!(Edit::new(command).is_err(), "{name}");
        }
        for command in [
            RegisterBoneKeys,
            DeleteSelectedKeys,
            Undo,
            SetPhysicsMode(1),
            SetFollowCamera(true),
        ] {
            let name = format!("{command:?}");
            assert!(Edit::new(command).is_ok(), "{name}");
        }
    }
}
