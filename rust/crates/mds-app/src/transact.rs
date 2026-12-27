//! [`Editor::transact`]: an edit of any number of steps by someone other than the person at the
//! window, whole or not at all.
//!
//! The steps run on a copy of the document ([`Bench`]), so a step that fails or panics leaves
//! nothing behind. The person keeps the selection, the frame, the clipboards and the values not
//! registered yet, unless a step writes those very values ([`Tx::here`]), and gets one step to undo
//! on each model whose bone keys or pose changed.
//!
//! The physics world stays, unlike in a model load of the window. The bodies of a model are built
//! again only when what the pose and the physics read from its file changed, and only a model
//! whose pose on screen moved settles, with the models that hang on it. The hair of the others
//! goes on as if nothing had happened.
//!
//! Who else changed the same since the agent last looked is told by [`crate::revision`].

use crate::audio;
use crate::editor::{Editor, Files};
use crate::mme::{Mapping, Mme};
use crate::playback::Options;
use crate::revision::{Conn, Past};
use crate::scene::{self, read_model, Assets, BackgroundMovie};
use mds_doc::retarget::{Bench, Changes, Edit, Media, Target};
use mds_doc::scope::Scope;
use mds_doc::value::Value;
use mds_doc::{Asset, Command, Document, Error, ModelFile};
use mds_media::background::Viewport;
use mds_media::wav::Wave;
use mds_physics::Gravity;
use mds_pose::model::Model;
use mds_render::{AccessoryMesh, Image, Mesh};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::Arc;

/// Why [`Editor::transact`] left everything as it was.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// Playing or recording, or the person holds a mouse button: a drag writes the document pass by
    /// pass and is one step to undo.
    Busy,
    /// Someone else changed these since the agent last read them. A model in the list may be there
    /// only because another one came into its slot.
    Conflict(Vec<Scope>),
    /// It would change what this window shows as its own, and the window would put that back.
    InHand(&'static str),
    Failed(String),
    Panicked(String),
}

/// A window that a person works beside and that holds some of the values of the scene.
pub(crate) struct InHand {
    /// What the person reads on it.
    pub name: &'static str,
    /// Whether an edit from one document to the other changes what it holds.
    pub holds: fn(&Document, &Document, &[Scope]) -> bool,
}

/// What the steps of an edit work through.
pub struct Tx<'a> {
    bench: Bench,
    dir: &'a Path,
    /// Those of the editor, which stay until the edit is done.
    mme: &'a Mme,
    /// A copy, once a step works on them.
    effects: Option<Mme>,
    /// What they were assigned to when the current step came to them.
    mapped: Option<Mapping>,
    made: Vec<Made>,
    over_playback: bool,
}

/// The mesh of a model that the edit loaded. A later step may change the file or its path again.
pub(crate) struct Made {
    file: ModelFile,
    path: String,
    mesh: Mesh,
}

impl Tx<'_> {
    /// The document as the steps so far left it.
    pub fn doc(&self) -> &Document {
        self.bench.doc()
    }

    /// The next steps act on `target` at `frame`, with no bone and no key selected.
    pub fn at(&mut self, target: Target, frame: u32) -> Result<(), String> {
        self.bench.at(target, frame).map_err(|e| e.to_string())
    }

    /// The next steps act on what is on screen of `target` now, with no bone and no key selected,
    /// and what they change of it stays. `None`: in the person's own mode and selection. A step
    /// that changes keys leaves what no key holds yet as it is, unlike that button of the window.
    pub fn here(&mut self, target: Option<Target>) -> Result<(), String> {
        self.bench.here(target).map_err(|e| e.to_string())
    }

    /// The edit also runs while the scene plays when it changes the view, the self shadow or what
    /// else of the scene is on screen, as those controls of the window do. The next frame may show
    /// what the keys say again.
    pub fn over_playback(&mut self) {
        self.over_playback = true;
    }

    /// The values on screen that the steps since the last [`Tx::at`] set and registered no key
    /// from, so that nothing of them stays. They need not be of its target.
    pub fn dropped(&self) -> Vec<Value> {
        self.bench.dropped()
    }

    pub fn apply(&mut self, edit: Edit) -> Result<(), String> {
        self.bench.apply(edit).map_err(|e| e.to_string())
    }

    /// As [`Tx::apply`], with the reason why the document does not take `command`.
    pub fn run(&mut self, command: Command) -> Result<(), Error> {
        self.bench.apply(Edit::new(command)?)
    }

    /// As [`Tx::run`] for the commands that move the view, after [`Tx::here`] with `None`.
    pub fn view(&mut self, command: Command) -> Result<(), Error> {
        self.bench.apply(Edit::view(command)?)
    }

    /// The document of the person as the steps before the current one left it, with what they
    /// selected and marked.
    pub fn screen(&self) -> &Document {
        self.bench.screen()
    }

    /// For what [`mds_doc::keys`] does to the keys.
    pub fn bench(&mut self) -> &mut Bench {
        &mut self.bench
    }

    /// The folder that the relative paths of the document start from.
    pub fn dir(&self) -> &Path {
        self.dir
    }

    /// As [`Bench::fit_media`].
    pub fn fit_media(&mut self, viewport: Viewport) {
        self.bench.fit_media(viewport);
    }

    /// Whether the steps since the last call changed anything that stays.
    pub fn close(&mut self) -> Result<bool, String> {
        let mapped = self.mapped.take();
        let mapped = mapped.is_some_and(|was| was != self.mapping(self.bench.doc()));
        let changed = self.bench.close().map_err(|e| e.to_string())?;
        Ok(changed || mapped)
    }

    /// What the effects are assigned to when the objects are those of `doc`.
    pub(crate) fn mapping(&self, doc: &Document) -> Mapping {
        self.effects.as_ref().unwrap_or(self.mme).mapping_of(doc)
    }

    /// The effects for a step to assign, and the document whose objects they are on. What it logs
    /// goes into the log of the editor.
    pub(crate) fn effects(&mut self) -> (&mut Mme, &Document) {
        let mapping = self.mapping(self.bench.doc());
        let mme = self.effects.get_or_insert_with(|| self.mme.fork());
        mme.set_mapping(mapping.clone());
        self.mapped.get_or_insert(mapping);
        (mme, self.bench.doc())
    }

    /// Adds the model at `path`, stored as given as [`Editor::load_model`] does. Returns its slot.
    pub fn load_model(&mut self, path: &Path) -> Result<u8, String> {
        let path = path.to_string_lossy().into_owned();
        let data = read_model(self.dir, &path)?;
        Ok(self.add_model(path, data)?.0)
    }

    /// Adds the model of the file `data`, stored as `path`. Returns its slot, and its mesh with the
    /// textures that were found.
    pub fn add_model(&mut self, path: String, data: Vec<u8>) -> Result<(u8, &Mesh), String> {
        let slot = self.bench.load_model(path.clone(), data);
        let slot = slot.map_err(|e| e.to_string())?;
        let doc = self.bench.doc();
        let at = doc.pmm.models.iter().position(|m| m.slot == slot);
        let at = at.ok_or("no model in that slot")?;
        let file = doc.models[at].clone();
        let mesh = scene::model_mesh(&file, &doc.pmm.models[at], self.dir, &doc.edit.access)?;
        self.made.push(Made { file, path, mesh });
        Ok((slot, &self.made[self.made.len() - 1].mesh))
    }
}

/// The window's side of an edit, built before anything of the editor changes: what can fail does
/// so here.
#[derive(Default)]
pub(crate) struct Built {
    /// The models that leave the physics world, and those that come.
    gone: Vec<u8>,
    new: Vec<Model>,
    meshes: Vec<(u8, Arc<Mesh>)>,
    accessories: Option<Vec<Option<Arc<AccessoryMesh>>>>,
    /// The outer `None` when it stays.
    wave: Option<Option<Arc<Wave>>>,
    movie: Option<Option<BackgroundMovie>>,
    picture: Option<Option<Arc<Image>>>,
}

impl Built {
    pub(crate) fn new(
        before: &Document,
        after: &Document,
        changes: &Changes,
        dir: &Path,
        mut made: Vec<Made>,
    ) -> Result<Built, String> {
        let mut built = Built::default();
        let access = &after.edit.access;
        let at = |doc: &Document, slot| doc.pmm.models.iter().position(|m| m.slot == slot);
        for scope in &changes.scopes {
            let Scope::Model(slot) = *scope else {
                continue;
            };
            let old = at(before, slot);
            let Some(new) = at(after, slot) else {
                // One that a way back crosses may have come and gone in between.
                built.gone.extend(old.map(|_| slot));
                continue;
            };
            let (file, m) = (&after.models[new], &after.pmm.models[new]);
            if let Some(old) = old {
                let was = &before.models[old];
                if was.shares(file) && before.pmm.models[old].path == m.path {
                    continue;
                }
                if changes.deleted.contains(scope) || !same_bodies(slot, was, file) {
                    built.gone.push(slot);
                }
            }
            let same = |made: &Made| made.file.shares(file) && made.path == m.path.text;
            let mesh = match made.iter().position(same) {
                Some(i) => made.swap_remove(i).mesh,
                None => scene::model_mesh(file, m, dir, access)?,
            };
            built.meshes.push((slot, Arc::new(mesh)));
            if old.is_none() || built.gone.contains(&slot) {
                let mut model = pose_model(slot, file)?;
                model.apply_pmm(m)?;
                built.new.push(model);
            }
        }
        let (was, now) = (Files::of(before), Files::of(after));
        let replaced = |s: &Scope| matches!(s, Scope::Accessory(_));
        if was.accessories != now.accessories || changes.deleted.iter().any(replaced) {
            built.accessories = Some(Assets::load_accessories(after, dir));
        }
        // A file loaded again may be another one under the same path. One that the edit does not
        // name stays as it is, also when it can no longer be read.
        let loaded = |media| changes.loaded.contains(&media);
        let (wave, new) = (&before.pmm.wave, &after.pmm.wave);
        if loaded(Media::Wave) || (wave.enabled, &wave.path) != (new.enabled, &new.path) {
            let never_there = after.edit.lost_wave.as_ref() == Some(&new.path.text);
            built.wave = Some(match new.enabled {
                0 => None,
                _ => {
                    let load = || Wave::load(scene::resolve(dir, &new.path.text));
                    match access.of(Asset::Wave).enter(load) {
                        Ok(wave) => Some(Arc::new(wave)),
                        Err(_) if !loaded(Media::Wave) && never_there => None,
                        Err(e) => return Err(format!("{}: {e}", new.path.text)),
                    }
                }
            });
        }
        if loaded(Media::Movie) || was.movie != now.movie {
            built.movie = Some(scene::movie(after, dir));
        }
        if loaded(Media::Picture) || was.picture != now.picture {
            built.picture = Some(scene::picture(after, dir));
        }
        Ok(built)
    }
}

pub(crate) fn pose_model(slot: u8, file: &ModelFile) -> Result<Model, String> {
    match file {
        ModelFile::Pmd(p) => Model::from_pmd(slot, p),
        ModelFile::Pmx(p) => Model::from_pmx(slot, p),
        ModelFile::Missing => Err("model file not found".into()),
    }
}

/// Whether the pose and the physics read the same from both files: they read no English name, no
/// material and no vertex. A [`Model`] has no equality of its own.
fn same_bodies(slot: u8, a: &ModelFile, b: &ModelFile) -> bool {
    match (pose_model(slot, a), pose_model(slot, b)) {
        (Ok(a), Ok(b)) => format!("{a:?}") == format!("{b:?}"),
        _ => false,
    }
}

impl Editor {
    /// Runs `steps` as one edit of the agent of `conn`. On any [`Refused`] the document, the
    /// physics world and the window are as they were.
    pub fn transact<R>(
        &mut self,
        conn: &mut Conn,
        steps: impl FnOnce(&mut Tx) -> Result<R, String>,
    ) -> Result<R, Refused> {
        let playing = self.playing();
        if self.recording.is_some() || self.held || playing && !conn.while_playing {
            return Err(Refused::Busy);
        }
        self.observe();
        let mut named = Vec::new();
        let done = guarded(|| {
            let bench = Bench::new(&self.doc).map_err(|e| e.to_string())?;
            let mut tx = Tx {
                bench,
                dir: &self.dir,
                mme: &self.mme,
                effects: None,
                mapped: None,
                made: Vec::new(),
                over_playback: false,
            };
            let r = steps(&mut tx).inspect_err(|_| named = tx.bench.named())?;
            let mme = tx.effects.as_ref().unwrap_or(tx.mme);
            let (doc, changes) = tx.bench.finish().map_err(|e| e.to_string())?;
            let mapping = mme.mapping_of(&doc);
            let log = tx.effects.map_or(Vec::new(), |mme| mme.log.take());
            let effects = (mapping, log);
            Ok((r, doc, changes, effects, tx.made, tx.over_playback))
        });
        let (r, doc, mut changes, effects, made, over_playback) = done.map_err(|e| {
            // They may have failed only because the model is another one than the agent read.
            let edit = Changes {
                named,
                ..Changes::default()
            };
            match (self.revisions.unread(conn, &edit), e) {
                (unread, Refused::Failed(_)) if !unread.is_empty() => Refused::Conflict(unread),
                (_, e) => e,
            }
        })?;
        let (mapping, log) = effects;
        if self.mme.mapping().changed(&mapping) {
            changes.scopes.push(Scope::Effects);
        }
        let runs = |s: &Scope| match s {
            Scope::SelfShadow => true,
            // The playback goes by no gravity key, so that it is what somebody set.
            Scope::Shown(Value::Gravity) => false,
            Scope::Shown(value) => value.model().is_none(),
            _ => false,
        };
        let runs = |s: &Scope| playing && over_playback && runs(s);
        let mut unread = self.revisions.unread(conn, &changes);
        // What moves on screen with every frame is nobody's work.
        let moves = |s: &Scope| matches!(s, Scope::Shown(v) if *v != Value::Reference) && runs(s);
        unread.retain(|s| !moves(s));
        if !unread.is_empty() && !conn.unread_too {
            return Err(Refused::Conflict(unread));
        }
        let log = if conn.dry_run { Vec::new() } else { log };
        if changes.scopes.is_empty() {
            self.mme.log.borrow_mut().extend(log);
            return Ok(r);
        }
        // The other keys and the poses belong to the playback, which goes by no gravity key.
        let still = |s: &Scope| {
            use Scope::{Effects, Gravity, KeyOptions, Media, Playback, Settings, Shown};
            matches!(
                s,
                Settings
                    | Playback
                    | Media
                    | KeyOptions
                    | Effects
                    | Gravity
                    | Shown(Value::Gravity)
            ) || runs(s)
        };
        if playing && !changes.scopes.iter().all(still) {
            return Err(Refused::Busy);
        }
        self.settle(conn, doc, changes, mapping, made)?;
        self.mme.log.borrow_mut().extend(log);
        Ok(r)
    }

    /// Up to `steps` undos of the model in `slot`, or redos, as the window does them, as one edit of
    /// `conn`: another one than an edit that changes the same, which would drop what can be redone.
    /// Returns how many there were to do, and the document then.
    pub fn turn_back(
        &mut self,
        conn: &mut Conn,
        slot: u8,
        undo: bool,
        steps: u32,
    ) -> Result<(u32, Document), Refused> {
        if self.playing() || self.held {
            return Err(Refused::Busy);
        }
        self.observe();
        let undone = || self.doc.undone(slot, undo, steps);
        let (doc, changes, done) = guarded(|| undone().map_err(|e| e.to_string()))?;
        let unread = self.revisions.unread(conn, &changes);
        if !unread.is_empty() {
            return Err(Refused::Conflict(unread));
        }
        if done > 0 {
            let mapping = self.mme.mapping();
            self.settle(conn, doc.clone(), changes, mapping, Vec::new())?;
            // `SceneModified`, as after the button.
            self.modified |= !conn.dry_run;
        }
        Ok((done, doc))
    }

    /// `doc` and the effects `mapping` in place of what is there, as an edit of `conn`. `made` are
    /// meshes that need not be built again.
    pub(crate) fn settle(
        &mut self,
        conn: &mut Conn,
        doc: Document,
        changes: Changes,
        mapping: Mapping,
        made: Vec<Made>,
    ) -> Result<(), Refused> {
        let mut windows = self.in_hand.iter();
        if let Some(window) = windows.find(|w| (w.holds)(&self.doc, &doc, &changes.scopes)) {
            return Err(Refused::InHand(window.name));
        }
        let built = guarded(|| Built::new(&self.doc, &doc, &changes, &self.dir, made))?;
        if conn.dry_run {
            return Ok(());
        }
        let before = Past::of(self);
        self.commit(doc, &changes, built, mapping)?;
        let after = Past::of(self);
        self.revisions.record(conn, changes.scopes, before, after);
        Ok(())
    }

    /// Nothing here should fail any more. If it does, the restore may build the physics world
    /// again, and then all hair starts anew.
    pub(crate) fn commit(
        &mut self,
        doc: Document,
        changes: &Changes,
        built: Built,
        mapping: Mapping,
    ) -> Result<(), Refused> {
        let before = self.snapshot();
        guarded(|| self.install(doc, changes, built, mapping)).or_else(|e| {
            self.restore(before).map_err(Refused::Failed)?;
            Err(e)
        })
    }

    fn install(
        &mut self,
        doc: Document,
        changes: &Changes,
        built: Built,
        mapping: Mapping,
    ) -> Result<(), String> {
        let before = std::mem::replace(&mut self.doc, doc);
        self.options = Options::of(&self.doc.pmm.timeline);
        // No save keeps the check boxes.
        self.modified |= changes.scopes.iter().any(|s| *s != Scope::KeyOptions);
        let objects =
            !built.gone.is_empty() || !built.meshes.is_empty() || built.accessories.is_some();
        for slot in &built.gone {
            self.physics.remove_model(*slot)?;
        }
        let mut moved = changes.moved.clone();
        for model in built.new {
            // Those that hang on a new one settle with it, also when they are tied as before. One
            // whose bodies alone are new stands where it stood.
            if changes.deleted.contains(&Scope::Model(model.slot)) {
                moved.push(model.slot);
            }
            self.physics.add_model(model)?;
        }
        if !built.gone.is_empty() || !built.meshes.is_empty() {
            let slots = before.pmm.models.iter().map(|m| m.slot);
            let old = std::mem::take(&mut self.assets.meshes);
            let mut meshes: BTreeMap<u8, Arc<Mesh>> = slots.zip(old).collect();
            meshes.extend(built.meshes);
            for m in &self.doc.pmm.models {
                let mesh = meshes.remove(&m.slot).ok_or("a model without a mesh")?;
                self.assets.meshes.push(mesh);
            }
        }
        for source in &self.doc.pmm.models {
            let models = &mut self.physics.scene.models;
            let Some(m) = models.iter_mut().find(|m| m.slot == source.slot) else {
                continue;
            };
            m.order = source.display_order;
            if changes.shown.contains(&source.slot) {
                m.apply_pmm(source)?;
            } else if changes.scopes.contains(&Scope::Model(source.slot)) {
                // The bones that the physics moves are not where the document has them.
                m.apply_keys(source);
            }
        }
        if let Some(accessories) = built.accessories {
            self.assets.accessories = accessories;
        }
        if let Some(movie) = built.movie {
            self.assets.movie = movie;
        }
        if let Some(picture) = built.picture {
            self.assets.picture = picture;
        }
        if let Some(wave) = built.wave {
            audio::stop();
            self.wave = wave;
        }
        self.mme.set_mapping(mapping);
        if objects {
            // The effects draw meshes of their own.
            self.mme.unload();
        }
        self.assets.set_edge_scales(&self.doc);
        let mode = self.doc.pmm.physics.playback_mode;
        if mode != before.pmm.physics.playback_mode {
            self.physics.set_physics_mode(mode)?;
            // As in the window: a playback goes on without a jump, and its end settles.
            if mode != 0 && !self.playing() {
                self.physics.reset();
            }
        }
        let floor = self.doc.pmm.appearance.floor_visible;
        if floor != before.pmm.appearance.floor_visible {
            self.floor = floor != 0;
            self.physics.set_floor_visible(self.floor)?;
        }
        let gravity = Gravity::of(&self.doc.pmm.physics);
        if gravity != Gravity::of(&before.pmm.physics) {
            self.physics.change_gravity(gravity)?;
        }
        let mut next = 0;
        while let Some(&slot) = moved.get(next) {
            next += 1;
            for m in &self.physics.scene.models {
                let mut selectors = m.selectors.iter();
                if selectors.any(|s| s.linked_model == i32::from(slot)) && !moved.contains(&m.slot)
                {
                    moved.push(m.slot);
                }
            }
        }
        self.physics.reset_models(&moved);
        self.refresh_camera();
        Ok(())
    }
}

/// `f` with a panic as [`Refused::Panicked`].
pub(crate) fn guarded<R>(f: impl FnOnce() -> Result<R, String>) -> Result<R, Refused> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r.map_err(Refused::Failed),
        Err(p) => {
            let text = p.downcast_ref::<String>().map(String::as_str);
            let text = text.or_else(|| p.downcast_ref::<&str>().copied());
            Err(Refused::Panicked(text.unwrap_or("a panic").into()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A failure in the middle of the commit, which no document is known to cause.
    #[test]
    fn a_commit_that_fails_brings_everything_back() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        let mut e = Editor::open(&dir.join("swing600.pmm")).unwrap();
        e.pump(0).unwrap();
        let (doc, bytes) = (format!("{:?}", e.doc), e.doc.save().unwrap());
        let mut bench = Bench::new(&e.doc).unwrap();
        let path = "chain8.pmx".to_string();
        let data = read_model(&dir, &path).unwrap();
        bench.load_model(path, data).unwrap();
        let (new, changes) = bench.finish().unwrap();
        let mut built = Built::new(&e.doc, &new, &changes, &dir, Vec::new()).unwrap();
        built.meshes[0].0 = 99;
        let mapping = e.mme.mapping_of(&new);
        let r = e.commit(new, &changes, built, mapping);
        assert_eq!(r, Err(Refused::Failed("a model without a mesh".into())));
        assert_eq!(format!("{:?}", e.doc), doc);
        assert_eq!(e.doc.save().unwrap(), bytes);
        assert!(!e.modified);
        assert_eq!(e.physics.scene.models.len(), e.doc.pmm.models.len());
        assert_eq!(e.assets.meshes.len(), e.doc.pmm.models.len());
        e.pump(33).unwrap();
    }
}
