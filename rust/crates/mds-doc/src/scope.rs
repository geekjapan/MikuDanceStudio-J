//! The content of a document by scope: what a save keeps and an edit changes, apart from what a
//! person only looks at (the frame, the selection, the marks of keys, values no key holds yet).

use crate::value::Value;
use crate::{Asset, Document};
use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmm::{self, *};
use std::collections::BTreeSet;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    /// Which models and accessories there are, and their orders.
    Objects,
    /// The keys, the settings without keys and the file of the model in a slot.
    Model(u8),
    Camera,
    Light,
    SelfShadow,
    Gravity,
    /// The keys, the names and the file of the accessory in a slot.
    Accessory(u8),
    /// The WAV, the movie and the picture.
    Media,
    /// The scene settings without keys: the picture size, the physics mode, the floor, the
    /// colors and the display switches.
    Settings,
    /// The play panel and camera follow.
    Playback,
    /// The check boxes that the registrars read: automatic interpolation and physics. No save keeps
    /// them.
    KeyOptions,
    /// Which effects the models and accessories have. The document does not hold them, so
    /// [`Document::changed`] never tells of it; the application does.
    Effects,
    /// A value on screen, which is no content: [`Document::changed_values`] tells of it.
    Shown(Value),
}

/// A key apart from its mark, which shows it selected on the timeline.
pub(crate) trait Content: Key {
    /// The same but for the mark. Floats compare by their bits, which is what a save keeps.
    fn same(&self, o: &Self) -> bool;
    fn mark(&self) -> u8;
    fn set_mark(&mut self, mark: u8);
    fn relink(&mut self, frame: u32, previous: u32, next: u32);
}

fn bits<const N: usize>(a: &[f32; N], b: &[f32; N]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.to_bits() == b.to_bits())
}

macro_rules! content {
    ($($key:ident { $($plain:ident),* ; $($float:ident),* ; $($floats:ident),* } $mark:ident)*) => {$(
        impl Content for $key {
            fn same(&self, o: &Self) -> bool {
                // Names every field, so that a new one is not forgotten here.
                let $key { frame, previous, next, $($plain,)* $($float,)* $($floats,)* $mark: _ } = self;
                *frame == o.frame && *previous == o.previous && *next == o.next
                    $(&& *$plain == o.$plain)*
                    $(&& $float.to_bits() == o.$float.to_bits())*
                    $(&& bits($floats, &o.$floats))*
            }
            fn mark(&self) -> u8 {
                self.$mark
            }
            fn set_mark(&mut self, mark: u8) {
                self.$mark = mark;
            }
            fn relink(&mut self, frame: u32, previous: u32, next: u32) {
                (self.frame, self.previous, self.next) = (frame, previous, next);
            }
        }
    )*};
}
content! {
    BoneKey { interpolation, physics_disabled; ; position, rotation } allocated
    MorphKey { ; value; } allocated
    DisplayKey { visible, ik_enabled, selectors; ; } allocated
    CameraKey { parent_model, parent_bone, interpolation, perspective, fov; distance; eye, target } selected
    LightKey { ; ; color, direction } selected
    GravityKey { noise_enabled, noise; acceleration; direction } selected
    SelfShadowKey { mode; distance; } selected
    AccessoryKey { opacity_visible, parent_model, parent_bone, shadow; scale; position, rotation } selected
}

/// [`KeyPool::differing`] without the records that are free in both: no save keeps what an old key
/// left there.
pub(crate) fn differing<'a, K: Content>(
    a: &'a KeyPool<K>,
    b: &'a KeyPool<K>,
    mut each: impl FnMut(u32, Option<&'a K>),
) {
    let heads = a.heads().len() as u32;
    let free = |k: Option<&K>| k.is_none_or(|k| k.frame() == 0);
    a.differing(b, K::same, |i, now, was| {
        if i < heads || !free(now) || !free(was) {
            each(i, was);
        }
    });
}

pub(crate) fn same_pool<K: Content>(a: &KeyPool<K>, b: &KeyPool<K>) -> bool {
    let mut same = true;
    differing(a, b, |_, _| same = false);
    same
}

/// Whether the track of `head` has the same keys in both, wherever their records are.
pub(crate) fn same_track<K: Content>(a: &KeyPool<K>, b: &KeyPool<K>, head: u32) -> bool {
    let key = |k: &K| {
        let mut k = k.clone();
        k.relink(k.frame(), 0, 0);
        k
    };
    let same = |(a, b): (&K, &K)| key(a).same(&key(b));
    a.track(head).count() == b.track(head).count() && a.track(head).zip(b.track(head)).all(same)
}

fn same_model(a: &pmm::Model, b: &pmm::Model) -> bool {
    // The names and tables of its bones and morphs are those of the file.
    a.path == b.path
        && (&a.name, &a.name_en) == (&b.name, &b.name_en)
        && (a.post_load, a.toon) == (b.post_load, b.toon)
        && a.edge_scale.to_bits() == b.edge_scale.to_bits()
        // A save keeps it, and an undo does not take it back.
        && a.selection.max_frame == b.selection.max_frame
        && same_pool(&a.display_keys, &b.display_keys)
        && same_pool(&a.morph_keys, &b.morph_keys)
        && same_pool(&a.bone_keys, &b.bone_keys)
}

fn same_accessory(a: &Accessory, b: &Accessory) -> bool {
    (&a.name, &a.list_name, &a.path) == (&b.name, &b.list_name, &b.path)
        && a.state.additive == b.state.additive
        && same_pool(&a.keys, &b.keys)
}

fn objects(p: &Pmm) -> impl PartialEq + '_ {
    let models = p.models.iter();
    let accessories = p.accessories.iter();
    (
        models
            .map(|m| (m.slot, m.display_order, m.selection.combo_index))
            .collect::<Vec<_>>(),
        accessories
            .map(|a| (a.slot, a.order, &a.path))
            .collect::<Vec<_>>(),
        p.physics.accessory_render_order,
    )
}

fn media(p: &Pmm) -> impl PartialEq + '_ {
    fn background(b: &Background) -> impl PartialEq + '_ {
        (b.enabled, b.offset, b.scale.to_bits(), &b.path)
    }
    let wave = (p.wave.enabled, &p.wave.path);
    (wave, background(&p.avi), background(&p.picture))
}

fn settings(p: &Pmm) -> impl PartialEq {
    let (v, a, f) = (&p.view, &p.appearance, &p.physics);
    (
        (p.settings.render_width, p.settings.render_height),
        (v.fps_overlay, v.ground_grid, v.ground_shadow),
        (v.fps_limit.to_bits(), v.capture_mode, p.self_shadow_mode),
        (a.outline_color, a.black_background, a.floor_visible),
        (f.playback_mode, f.projected_shadow_blend),
        f.projected_shadow_ambient.to_bits(),
    )
}

fn playback(p: &Pmm) -> impl PartialEq {
    let t = &p.timeline;
    (
        (t.playback_loop, t.return_to_start, t.start_at_current),
        (t.play_start_frame, t.play_stop_frame),
        p.appearance.follow_camera,
    )
}

fn slots(of: impl Iterator<Item = u8>) -> Vec<u8> {
    let mut slots: Vec<u8> = of.collect();
    slots.sort_unstable();
    slots.dedup();
    slots
}

pub(crate) fn model(p: &Pmm, slot: u8) -> Option<usize> {
    p.models.iter().position(|m| m.slot == slot)
}

pub(crate) fn accessory(p: &Pmm, slot: u8) -> Option<usize> {
    p.accessories.iter().position(|a| a.slot == slot)
}

/// The slots of the models that the keys of `scope` hang on.
pub(crate) fn parents(p: &Pmm, scope: Scope) -> BTreeSet<u8> {
    fn each<K: Key>(pool: &KeyPool<K>, f: impl FnMut(&K)) {
        let keys = pool.heads().iter();
        keys.chain(pool.records().iter().map(|r| &r.1)).for_each(f);
    }
    let mut found = BTreeSet::new();
    // Nothing and the ground are negative.
    let mut add = |model: i32| found.extend(u8::try_from(model));
    match scope {
        Scope::Camera => each(&p.camera, |k| add(k.parent_model)),
        Scope::Accessory(slot) => {
            if let Some(i) = accessory(p, slot) {
                each(&p.accessories[i].keys, |k| add(k.parent_model));
            }
        }
        Scope::Model(slot) => {
            if let Some(i) = model(p, slot) {
                each(&p.models[i].display_keys, |k| {
                    k.selectors.iter().for_each(|s| add(s[0]));
                });
            }
        }
        _ => {}
    }
    found
}

impl Document {
    /// Whether both have the same model in `slot`, whatever was edited in it since, or none.
    pub fn same_model(&self, other: &Document, slot: u8) -> bool {
        let of = |doc: &Document| Some(doc.edit.models[model(&doc.pmm, slot)?].identity.clone());
        match (of(self), of(other)) {
            (Some(a), Some(b)) => Arc::ptr_eq(&a, &b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }

    /// What tells the accessory in `slot` from every other one, also when it went and came back.
    pub fn accessory_identity(&self, slot: u8) -> Option<&Arc<()>> {
        self.edit.accessories.get(&slot)
    }

    /// Whether both have the same accessory in `slot`, whatever was edited in it since, or none.
    pub fn same_accessory(&self, other: &Document, slot: u8) -> bool {
        match (
            self.accessory_identity(slot),
            other.accessory_identity(slot),
        ) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }

    /// The scopes that would have a key on a model that is not there, or on another one than the
    /// key was made for, if this document had `scopes` back from `then`.
    pub fn loose(&self, then: &Document, scopes: &[Scope]) -> Vec<Scope> {
        let from = |scope| match scopes.contains(&scope) {
            true => then,
            false => self,
        };
        let (p, q) = (&self.pmm, &then.pmm);
        let models = slots(p.models.iter().chain(&q.models).map(|m| m.slot));
        let accessories = slots(p.accessories.iter().chain(&q.accessories).map(|a| a.slot));
        let mut hanging = vec![Scope::Camera];
        hanging.extend(models.into_iter().map(Scope::Model));
        hanging.extend(accessories.into_iter().map(Scope::Accessory));
        hanging.retain(|scope| {
            let doc = from(*scope);
            let on = parents(&doc.pmm, *scope);
            on.into_iter()
                .any(|slot| !doc.same_model(from(Scope::Model(slot)), slot))
        });
        hanging
    }

    /// The scopes whose content is not the same in both.
    pub fn changed(&self, other: &Document) -> Vec<Scope> {
        let (p, q) = (&self.pmm, &other.pmm);
        let mut out = Vec::new();
        let mut compare = |same: bool, scope| {
            if !same {
                out.push(scope);
            }
        };
        let models = slots(p.models.iter().chain(&q.models).map(|m| m.slot));
        let accessories = slots(p.accessories.iter().chain(&q.accessories).map(|a| a.slot));
        // Another one may stand in the same slot and order.
        let same = models.iter().all(|s| self.same_model(other, *s))
            && accessories.iter().all(|s| self.same_accessory(other, *s));
        compare(same && objects(p) == objects(q), Scope::Objects);
        for s in models {
            let same = matches!((model(p, s), model(q, s)), (Some(i), Some(j))
                if self.models[i].shares(&other.models[j])
                    && same_model(&p.models[i], &q.models[j]));
            compare(same, Scope::Model(s));
        }
        compare(same_pool(&p.camera, &q.camera), Scope::Camera);
        compare(same_pool(&p.light, &q.light), Scope::Light);
        compare(same_pool(&p.self_shadow, &q.self_shadow), Scope::SelfShadow);
        compare(same_pool(&p.gravity, &q.gravity), Scope::Gravity);
        for s in accessories {
            let same = matches!((accessory(p, s), accessory(q, s)), (Some(i), Some(j))
                if self.same_accessory(other, s)
                    && same_accessory(&p.accessories[i], &q.accessories[j]));
            compare(same, Scope::Accessory(s));
        }
        compare(media(p) == media(q), Scope::Media);
        compare(settings(p) == settings(q), Scope::Settings);
        compare(playback(p) == playback(q), Scope::Playback);
        let options = |doc: &Document| (doc.edit.auto_interpolation, doc.edit.physics_checkbox);
        compare(options(self) == options(other), Scope::KeyOptions);
        out
    }

    /// Takes the content of `scopes` over from `from`. What a person sees of the models and
    /// accessories in both is kept; one that comes brings its view. One that `from` lacks, or has
    /// another in the slot of, is out already.
    pub(crate) fn put(&mut self, scopes: &[Scope], from: &Document) {
        let q = &from.pmm;
        for scope in scopes {
            match *scope {
                Scope::Objects | Scope::Effects | Scope::Shown(_) => {}
                Scope::Model(slot) => self.put_model(slot, from),
                Scope::Camera => self.pmm.camera = q.camera.clone(),
                Scope::Light => self.pmm.light = q.light.clone(),
                Scope::SelfShadow => self.pmm.self_shadow = q.self_shadow.clone(),
                Scope::Gravity => self.pmm.gravity = q.gravity.clone(),
                Scope::Accessory(slot) => {
                    let new = q.accessories.iter().find(|a| a.slot == slot);
                    let Some(mut new) = new.cloned() else {
                        continue;
                    };
                    let access = &mut self.edit.access;
                    access.take(Asset::Accessory(slot), &from.edit.access);
                    if let Some(identity) = from.accessory_identity(slot) {
                        self.edit.accessories.insert(slot, identity.clone());
                    }
                    let list = &mut self.pmm.accessories;
                    let Some(old) = list.iter_mut().find(|a| a.slot == slot) else {
                        list.push(new);
                        continue;
                    };
                    let additive = new.state.additive;
                    new.state = old.state.clone();
                    new.state.additive = additive;
                    new.order = old.order;
                    *old = new;
                }
                Scope::Media => {
                    self.pmm.wave = q.wave.clone();
                    self.pmm.avi = q.avi.clone();
                    self.pmm.picture = q.picture.clone();
                    for asset in [Asset::Wave, Asset::Movie, Asset::Picture] {
                        self.edit.access.take(asset, &from.edit.access);
                    }
                }
                Scope::Settings => {
                    let p = &mut self.pmm;
                    p.settings.render_width = q.settings.render_width;
                    p.settings.render_height = q.settings.render_height;
                    p.self_shadow_mode = q.self_shadow_mode;
                    p.view = q.view.clone();
                    p.physics.playback_mode = q.physics.playback_mode;
                    p.physics.projected_shadow_blend = q.physics.projected_shadow_blend;
                    p.physics.projected_shadow_ambient = q.physics.projected_shadow_ambient;
                    p.appearance.outline_color = q.appearance.outline_color;
                    p.appearance.black_background = q.appearance.black_background;
                    p.appearance.floor_visible = q.appearance.floor_visible;
                }
                Scope::Playback => {
                    let (t, u) = (&mut self.pmm.timeline, &q.timeline);
                    t.playback_loop = u.playback_loop;
                    t.return_to_start = u.return_to_start;
                    t.start_at_current = u.start_at_current;
                    t.play_start_frame = u.play_start_frame;
                    t.play_stop_frame = u.play_stop_frame;
                    self.pmm.appearance.follow_camera = q.appearance.follow_camera;
                }
                Scope::KeyOptions => {
                    self.edit.auto_interpolation = from.edit.auto_interpolation;
                    self.edit.physics_checkbox = from.edit.physics_checkbox;
                }
            }
        }
        // After the models and accessories themselves.
        if scopes.contains(&Scope::Objects) {
            self.pmm.physics.accessory_render_order = q.physics.accessory_render_order;
            for m in &mut self.pmm.models {
                if let Some(o) = q.models.iter().find(|o| o.slot == m.slot) {
                    m.display_order = o.display_order;
                    m.selection.combo_index = o.selection.combo_index;
                }
            }
            for a in &mut self.pmm.accessories {
                if let Some(o) = q.accessories.iter().find(|o| o.slot == a.slot) {
                    a.order = o.order;
                }
            }
            // The list stands in the order of its rows (`order.rs`).
            self.pmm.accessories.sort_by_key(|a| a.order);
            self.pmm.tail = q.tail.clone();
        }
    }

    fn put_model(&mut self, slot: u8, from: &Document) {
        let Some(j) = model(&from.pmm, slot) else {
            return;
        };
        let access = &mut self.edit.access;
        access.take(Asset::Model(slot), &from.edit.access);
        let mut new = from.pmm.models[j].clone();
        let (file, skeleton) = (from.models[j].clone(), from.skeletons[j].clone());
        let search_cursor = from.edit.models[j].search_cursor;
        let identity = from.edit.models[j].identity.clone();
        let file_edited = from.edit.models[j].file_edited;
        let saved_to = from.edit.models[j].saved_to.clone();
        self.edit.enhanced_model_dirty |= from.has_unsaved_file(j);
        if let Some(i) = model(&self.pmm, slot) {
            let old = &mut self.pmm.models[i];
            let max_frame = new.selection.max_frame;
            new.selection = std::mem::take(&mut old.selection);
            new.selection.max_frame = max_frame;
            new.bone_pose = std::mem::take(&mut old.bone_pose);
            new.morph_pose = std::mem::take(&mut old.morph_pose);
            new.ik_pose = std::mem::take(&mut old.ik_pose);
            new.selector_pose = std::mem::take(&mut old.selector_pose);
            new.display_order = old.display_order;
            *old = new;
            self.models[i] = file;
            self.skeletons[i] = skeleton;
            self.edit.models[i].search_cursor = search_cursor;
            self.edit.models[i].file_edited = file_edited;
            self.edit.models[i].saved_to = saved_to;
            return;
        }
        let i = self.pmm.models.partition_point(|m| m.slot < slot);
        self.pmm.models.insert(i, new);
        self.models.insert(i, file);
        self.skeletons.insert(i, skeleton);
        let edit = crate::model::ModelEdit {
            search_cursor,
            identity,
            file_edited,
            saved_to,
            ..Default::default()
        };
        self.edit.models.insert(i, edit);
    }
}
