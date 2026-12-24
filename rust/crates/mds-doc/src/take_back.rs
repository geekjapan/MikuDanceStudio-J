//! The way back from edits of an agent: the content and the values on screen that they changed are
//! as before them, and what the person did since stays.
//!
//! A value on screen is on its own. It goes when the person changes the frame, registers it or
//! leaves the mode that shows it, and then there is nothing to take back of it. Whether they
//! changed it is told by comparing it with what the edit left, and not by counting.

use crate::history::{Found, Gone, Left, PoseSnapshot, Without};
use crate::model::ModelEdit;
use crate::retarget::{Bench, Changes, Edit};
use crate::scope::{self, Scope};
use crate::value::{Keyed, Value};
use crate::{Command, Document, Error};
use mds_formats::pmm;
use std::collections::BTreeMap;
use std::sync::Arc;

/// An edit to take back.
pub struct Done<'a> {
    pub before: &'a Document,
    pub after: &'a Document,
    /// What it changed.
    pub scopes: &'a [Scope],
}

/// What the undo rings of a model may still know of edits that were taken back.
#[derive(Clone, Debug)]
pub struct Taken {
    /// The model, by its [`crate::model::ModelEdit`].
    model: Arc<()>,
    gone: Gone,
}

/// What an edit did to a value on screen.
struct Turn {
    value: Value,
    /// It was what the keys say, before the edit and after it.
    keyed: [bool; 2],
    /// The edit was for it. Otherwise it followed an edited key.
    written: bool,
}

fn turns(edit: &Done) -> Vec<Turn> {
    let (before, after) = (edit.before, edit.after);
    let mut values = after.changed_values(before);
    let mut slots: Vec<u8> = values.iter().filter_map(|v| v.model()).collect();
    slots.extend(edit.scopes.iter().filter_map(|s| match s {
        Scope::Model(slot) => Some(*slot),
        _ => None,
    }));
    let (was, is) = (before.by_keys(&slots), after.by_keys(&slots));
    // Also those that it registered, which look as before.
    let loose = before.changed_values(&was.doc).into_iter();
    values
        .extend(loose.filter(|v| {
            !was.has(before, *v) && same_thing(before, after, *v) && is.has(after, *v)
        }));
    values.sort_unstable();
    values.dedup();
    let turn = |value| Turn {
        value,
        keyed: [was.has(before, value), is.has(after, value)],
        written: edit.scopes.contains(&Scope::Shown(value)),
    };
    values.into_iter().map(turn).collect()
}

/// The edits in a row that changed a value while nobody else did, by their index.
struct Run {
    first: usize,
    last: usize,
    was_keyed: bool,
    is_keyed: bool,
    written: bool,
}

/// How a value goes back.
struct Back {
    value: Value,
    /// The edit before which it was as it is to be.
    first: usize,
    /// It followed its keys there, so it follows those that stay.
    keyed: bool,
}

/// Whether the model or accessory that `value` is of is in both, and not another one in its slot.
fn same_thing(a: &Document, b: &Document, value: Value) -> bool {
    if let Value::Accessory(slot) = value {
        return scope::accessory(&a.pmm, slot).is_some() && a.same_accessory(b, slot);
    }
    let there = |slot| scope::model(&a.pmm, slot).is_some() && a.same_model(b, slot);
    value.model().is_none_or(there)
}

/// Where the picture is seen from. In model mode the keys and the center give both together.
const VIEW: [Value; 2] = [Value::Camera, Value::View];

/// Whether the camera on screen in `now` came from the keys after `left`.
fn came_again(left: &Document, now: &Document, value: Value) -> bool {
    VIEW.contains(&value) && now.edit.camera_visits != left.edit.camera_visits
}

fn marked(doc: &Document, value: Value) -> bool {
    doc.bone_snapshot(value).is_some_and(|b| b.edited != 0)
}

/// Whether the light is as going to model mode leaves it: its direction set and its color kept.
fn direction_set(doc: &Document) -> bool {
    !doc.camera_mode() && doc.pmm.light_state[3..] == [-0.5, -1.0, 0.5]
}

/// The edits of one agent, oldest first, and how what they left on screen goes back.
pub struct TakeBack<'a> {
    now: &'a Document,
    edits: Vec<Done<'a>>,
    turns: Vec<Vec<Turn>>,
    values: Vec<Back>,
    /// The bones whose "edited" mark outlived the pose that an edit gave them.
    unmark: Vec<Value>,
    /// Of the light only the color goes back.
    color_alone: bool,
    /// The center goes back, and the view that is on screen then moved to this one after an edit
    /// gave it: the picture is to stay where it is.
    center: Option<u8>,
    /// The edits moved the frame, as an undo does, and nobody else did: it goes back too.
    turned: bool,
}

impl<'a> TakeBack<'a> {
    /// How to come from `now` to before the first of `edits`, or the values that someone else
    /// changed since.
    pub fn new(now: &'a Document, edits: Vec<Done<'a>>) -> Result<TakeBack<'a>, Vec<Scope>> {
        let turns: Vec<Vec<Turn>> = edits.iter().map(turns).collect();
        let mut late = Vec::new();
        // More than one for a value when another model or accessory came into the slot.
        let mut runs: BTreeMap<Value, Vec<Run>> = BTreeMap::new();
        for (n, turn) in turns
            .iter()
            .enumerate()
            .flat_map(|(n, t)| t.iter().map(move |t| (n, t)))
        {
            let before = edits[n].before;
            let of = runs.entry(turn.value).or_default();
            let same = |run: &Run| same_thing(edits[run.last].after, before, turn.value);
            let known = of.iter().position(same);
            if let Some(run) = known.map(|k| &mut of[k]) {
                let left = edits[run.last].after;
                if left.same_value(before, turn.value, true) {
                    (run.last, run.is_keyed) = (n, turn.keyed[1]);
                    run.written |= turn.written;
                    continue;
                }
                let gone = turn.keyed[0] || came_again(left, before, turn.value);
                if !gone && turn.written {
                    late.push(Scope::Shown(turn.value));
                }
            }
            let run = Run {
                first: n,
                last: n,
                was_keyed: turn.keyed[0],
                is_keyed: turn.keyed[1],
                written: turn.written,
            };
            match known {
                Some(k) => of[k] = run,
                None => of.push(run),
            }
        }
        let slots: Vec<u8> = runs.keys().filter_map(|v| v.model()).collect();
        let (keyed, scene) = (now.by_keys(&slots), now.scene_by_keys());
        let next = edits.iter().skip(1).map(|e| e.before).chain([now]);
        let alone = (edits.iter().zip(next)).all(|(e, next)| e.after.frame() == next.frame());
        let then = edits[0].before;
        let mut back = TakeBack {
            turned: alone && then.frame() != now.frame(),
            now,
            edits,
            turns,
            values: Vec::new(),
            unmark: Vec::new(),
            color_alone: false,
            center: None,
        };
        for (value, run) in runs
            .iter()
            .flat_map(|(v, of)| of.iter().map(move |r| (v, r)))
        {
            let left = back.edits[run.last].after;
            if came_again(left, now, *value) {
                // The keys may be others without the edits. In camera mode nothing else is left of
                // the view than whether it is turned off the parent of the camera.
                let turned = *value == Value::View && now.camera_mode();
                if VIEW.iter().all(|v| keyed.has(now, *v)) {
                    back.view_by_keys(run.first);
                } else if turned && now.same_value(left, *value, true) {
                    back.values.push(Back {
                        value: *value,
                        first: run.first,
                        keyed: false,
                    });
                }
                continue;
            }
            if back.stands(*value, run, [&keyed, &scene], &mut late) {
                back.values.push(Back {
                    value: *value,
                    first: run.first,
                    keyed: run.was_keyed && !back.stood(*value, run),
                });
            }
        }
        back.recenter(&keyed);
        back.returned(&runs);
        if back.turned {
            // They follow the keys at the frame that they go back to.
            let keyed = then.by_keys(&slots);
            for back in back.values.iter_mut().filter(|b| b.value.model().is_some()) {
                back.keyed = keyed.has(then, back.value);
            }
        }
        match late.is_empty() {
            true => Ok(back),
            false => Err(late),
        }
    }

    /// The view goes to what the keys that stay show, all of it: its offset hangs on the camera.
    fn view_by_keys(&mut self, first: usize) {
        self.values.retain(|b| !VIEW.contains(&b.value));
        self.values.extend(VIEW.map(|value| Back {
            value,
            first,
            keyed: true,
        }));
    }

    /// Whether the view of model mode never came from its keys or to its center since but by the
    /// edits. The center may have moved on without it, and then the keys would give another view
    /// than the one before them. A view after an edit of the camera keys may come from one that goes
    /// with it, and has not stood.
    fn stood(&self, value: Value, run: &Run) -> bool {
        let came = |doc: &Document| (doc.edit.camera_visits, doc.edit.centerings);
        let edits = &self.edits[run.first..];
        let next = edits.iter().skip(1).map(|e| e.before).chain([self.now]);
        let mut earlier = self.edits[..run.first].iter();
        VIEW.contains(&value)
            && !self.now.camera_mode()
            && !earlier.any(|e| e.scopes.contains(&Scope::Camera))
            && (edits.iter().zip(next)).all(|(e, next)| came(e.after) == came(next))
    }

    /// The center goes back: so does a view that moved to it since.
    fn recenter(&mut self, keyed: &Keyed) {
        let now = self.now;
        let find = |v: Value| self.values.iter().find(|b| b.value == v);
        let Some(first) = find(Value::Reference).map(|b| b.first) else {
            return;
        };
        let left = self.edits[first].after.edit.centerings;
        let moved = |doc: &Document| !doc.camera_mode() && doc.edit.centerings != left;
        if moved(now) && VIEW.iter().all(|v| keyed.has(now, *v)) {
            // From the keys it comes by way of the center that is there then.
            self.view_by_keys(first);
            return;
        }
        let shown = find(Value::View).or(find(Value::Camera));
        let shown = shown.map_or(now, |b| self.edits[b.first].before);
        if moved(shown) {
            self.center = Some(shown.pmm.timeline.camera_reference_mode);
        }
    }

    /// Whether the value is on screen as the last edit left it.
    fn stands(
        &mut self,
        value: Value,
        run: &Run,
        [keyed, scene]: [&Keyed; 2],
        late: &mut Vec<Scope>,
    ) -> bool {
        let (before, left) = (self.edits[run.first].before, self.edits[run.last].after);
        let now = self.now;
        if !same_thing(now, left, value) {
            return false;
        }
        let untouched = now.same_value(left, value, true);
        let same_frame = self.turned || now.frame() == before.frame();
        let mut gone = keyed.has(now, value) && !(run.is_keyed && untouched && same_frame);
        if value.model().is_none() && !untouched {
            // Since then the person may have left the mode that shows the keys.
            gone |= value != Value::View && scene.has(now, value);
            if value == Value::Light && direction_set(now) {
                let color = |doc: &Document| [0, 1, 2].map(|i| doc.pmm.light_state[i].to_bits());
                gone |= color(now) == color(&scene.doc);
                if !gone && color(now) == color(left) {
                    self.color_alone = true;
                    return true;
                }
            }
        }
        if gone {
            if marked(now, value) && !marked(before, value) {
                self.unmark.push(value);
            }
            return false;
        }
        if !untouched && run.written {
            late.push(Scope::Shown(value));
        }
        untouched
    }

    /// Adds the values of the models and accessories that an edit deleted: they come back as they
    /// were on screen, registered or not.
    fn returned(&mut self, runs: &BTreeMap<Value, Vec<Run>>) {
        let (now, then) = (self.now, self.edits[0].before);
        for (n, edit) in self.edits.iter().enumerate() {
            let there = |doc: &Document, v| same_thing(edit.before, doc, v);
            let mut deleted = edit.scopes.iter().filter_map(|scope| match *scope {
                Scope::Model(slot) => Some(Value::Visible(slot)),
                Scope::Accessory(slot) => Some(Value::Accessory(slot)),
                _ => None,
            });
            if !deleted.any(|v| there(edit.before, v) && !there(edit.after, v)) {
                continue;
            }
            let mut values = edit.before.values_with(edit.before);
            // One that a later edit deleted again comes back as that one found it.
            let again = |v| self.edits[n + 1..].iter().any(|e| there(e.before, v));
            values.retain(|v| there(then, *v) && !there(now, *v));
            values.retain(|v| !there(edit.after, *v) && !again(*v));
            let slots: Vec<u8> = values.iter().filter_map(|v| v.model()).collect();
            let keyed = edit.before.by_keys(&slots);
            // They went with the frame, but for those that follow no key.
            let moved = now.frame() != edit.before.frame();
            values.retain(|v| {
                let stays = !moved || (v.model().is_none() && !now.follows_global_keys());
                stays && !keyed.has(edit.before, *v)
            });
            for value in values {
                let run = runs.get(&value).into_iter().flatten().find(|run| {
                    let left = self.edits[run.last].after;
                    run.last < n && left.same_value(edit.before, value, true)
                });
                let (first, keyed) = run.map_or((n, false), |run| (run.first, run.was_keyed));
                self.values.push(Back {
                    value,
                    first,
                    keyed,
                });
            }
        }
    }

    /// The values on screen that go back.
    pub fn values(&self) -> impl Iterator<Item = Value> + '_ {
        let back = self.values.iter().map(|b| b.value);
        back.chain(self.unmark.iter().copied())
    }

    /// The document of the person without the edits, whose content is that of `scopes`. `taken` is
    /// what was taken back before and is not there again. Adds to it what these edits left.
    pub fn apply(
        self,
        scopes: &[Scope],
        taken: &[Taken],
    ) -> Result<(Document, Changes, Vec<Taken>), Error> {
        let (now, then) = (self.now, self.edits[0].before);
        let mut bench = Bench::new(now)?;
        for scope in scopes {
            let command = match *scope {
                Scope::Model(slot) if !then.same_model(now, slot) => {
                    scope::model(&now.pmm, slot).map(|_| Command::DeleteModel(slot))
                }
                Scope::Accessory(slot) if !then.same_accessory(now, slot) => {
                    scope::accessory(&now.pmm, slot).map(|_| Command::DeleteAccessory(slot))
                }
                _ => None,
            };
            if let Some(command) = command {
                bench.apply(Edit::new(command)?)?;
            }
        }
        // When nobody changed anything else, what no scope holds goes back too.
        let alone = now.changed(then).iter().all(|s| scopes.contains(s));
        bench.put(scopes, then, alone);
        if self.values().next().is_some() {
            bench.here(None)?;
            let doc = bench.doc_mut();
            let frame = doc.pmm.timeline.current_frame;
            if self.turned {
                doc.pmm.timeline.current_frame = then.pmm.timeline.current_frame;
            }
            self.put_values(doc);
            // The bench does not move the person.
            doc.pmm.timeline.current_frame = frame;
            if let Some(center) = self.center {
                let to = std::mem::replace(&mut doc.pmm.timeline.camera_reference_mode, center);
                bench.apply(Edit::view(Command::SetCameraReference(to))?)?;
            }
        }
        let mut gone = Vec::new();
        let (mut doc, changes) = bench.merge(|doc, _, _| {
            gone = self.gone(doc);
            self.rings(doc, scopes, &mut gone, taken);
        })?;
        // An edit takes the mark off the keys it moves. While nobody marked others since, those that
        // are back have theirs.
        let next = self.edits.iter().skip(1).map(|e| e.before).chain([now]);
        if (self.edits.iter().zip(next)).all(|(e, next)| e.after.same_marks(next)) {
            doc.marks_from(then);
        }
        gone.retain(|Taken { gone, .. }| {
            !gone.numbers.is_empty() || !gone.stale.is_empty() || !gone.poses.is_empty()
        });
        if self.turned {
            doc.pmm.timeline.current_frame = then.pmm.timeline.current_frame;
        }
        doc.frames_from(then, self.edits[self.edits.len() - 1].after, now);
        Ok((doc, changes, gone))
    }

    fn put_values(&self, doc: &mut Document) {
        let slots: Vec<u8> = self.values.iter().filter_map(|b| b.value.model()).collect();
        let mut center = self.values.iter();
        if let Some(back) = center.find(|b| b.value == Value::Reference) {
            doc.put_value(back.value, self.edits[back.first].before);
        }
        let keyed = doc.by_keys(&slots);
        for back in &self.values {
            let was = self.edits[back.first].before;
            // Another one came back into the slot.
            if !same_thing(doc, was, back.value) {
                continue;
            }
            let direction = doc.pmm.light_state;
            let from = match (back.keyed, back.value.model()) {
                (true, Some(_)) => &keyed.doc,
                (true, None) if doc.follows_global_keys() => &keyed.doc,
                // The person left the mode that shows the keys.
                _ => was,
            };
            if back.value == Value::View && doc.camera_mode() != from.camera_mode() {
                let of = from.pmm.appearance.suppress_camera_transform;
                doc.pmm.appearance.suppress_camera_transform = of;
                continue;
            }
            doc.put_value(back.value, from);
            match back.value {
                Value::Light if self.color_alone => {
                    doc.pmm.light_state[3..].copy_from_slice(&direction[3..]);
                }
                Value::Bone(..) if back.keyed => mark(doc, back.value, marked(was, back.value)),
                _ => {}
            }
        }
        for value in &self.unmark {
            mark(doc, *value, false);
        }
    }

    /// The states of a model from before the first edit to now, each with whether an edit led to it.
    fn states(
        &self,
        model: &Arc<()>,
    ) -> impl DoubleEndedIterator<Item = (bool, &ModelEdit, &pmm::Model)> {
        let edits = self.edits.iter();
        let docs = edits.flat_map(|e| [(false, e.before), (true, e.after)]);
        let docs = docs.chain([(false, self.now)]);
        let model = model.clone();
        docs.filter_map(move |(edited, doc)| {
            let mut models = doc.edit.models.iter().zip(&doc.pmm.models);
            let (edit, m) = models.find(|(e, _)| Arc::ptr_eq(&e.identity, &model))?;
            Some((edited, edit, m))
        })
    }

    /// What the undo rings may still know of the edits. The content of `doc` is without them.
    fn gone(&self, doc: &Document) -> Vec<Taken> {
        let mut out: Vec<Taken> = Vec::new();
        for edit in &self.edits {
            for (i, j) in edit.after.kept(edit.before) {
                let model = &edit.after.edit.models[i].identity;
                let was = &edit.before.edit.models[j];
                if !Arc::ptr_eq(model, &was.identity) {
                    continue;
                }
                let numbers = was.history.pushed + 1..=edit.after.edit.models[i].history.pushed;
                let known = out.iter_mut().find(|t| Arc::ptr_eq(&t.model, model));
                match known {
                    Some(t) => t.gone.numbers.extend(numbers),
                    None => {
                        let (_, last, _) = self.states(model).next_back().expect("just seen");
                        out.push(Taken {
                            model: model.clone(),
                            gone: Gone {
                                numbers: numbers.collect(),
                                stale: Vec::new(),
                                poses: BTreeMap::new(),
                                until: last.history.pushed,
                            },
                        });
                    }
                }
            }
        }
        for (model, left) in self.poses(doc).into_iter().chain(self.passed(doc)) {
            let known = out.iter_mut().find(|t| Arc::ptr_eq(&t.model, model));
            let poses = &mut known.expect("of an edit").gone.poses;
            poses.entry(left.pose.bone).or_default().push(left);
        }
        out
    }

    /// The poses that the edits left on the bones, each with its model.
    fn poses(&self, doc: &Document) -> Vec<(&Arc<()>, Left)> {
        let mut out = Vec::new();
        // The edit before which a bone was as it is without them, and whether it followed its keys.
        let mut first: BTreeMap<(*const (), Value), (usize, bool)> = BTreeMap::new();
        let mut keyed: BTreeMap<(u8, u32), Keyed> = BTreeMap::new();
        for (n, turns) in self.turns.iter().enumerate() {
            for turn in turns {
                let Value::Bone(slot, _) = turn.value else {
                    continue;
                };
                let Done { before, after, .. } = self.edits[n];
                // Without the model there is no ring that knows the pose.
                if !doc.same_model(before, slot) {
                    continue;
                }
                let i = scope::model(&before.pmm, slot).expect("the same model");
                let was = &before.edit.models[i];
                let of = (Arc::as_ptr(&was.identity), turn.value);
                if turn.keyed[0] {
                    first.insert(of, (n, true));
                }
                let (n0, follows) = *first.entry(of).or_insert((n, false));
                let at_first = self.edits[n0].before;
                let edited = u8::from(marked(at_first, turn.value));
                let mut by_keys = |frame| {
                    let keyed = keyed.entry((slot, frame)).or_insert_with(|| {
                        let mut doc = doc.clone();
                        doc.pmm.timeline.current_frame = frame as i32;
                        doc.by_keys(&[slot])
                    });
                    let stands = keyed.doc.bone_snapshot(turn.value)?;
                    Some(PoseSnapshot { edited, ..stands })
                };
                let stands = match follows {
                    false => at_first.bone_snapshot(turn.value),
                    true => by_keys(at_first.frame()),
                };
                let frame = before.frame();
                let again = turn.keyed[1].then(|| by_keys(frame)).flatten();
                let pose = after.bone_snapshot(turn.value);
                out.extend(pose.zip(stands).map(|(pose, stands)| {
                    let left = Left {
                        since: was.history.pushed,
                        visit: was.visit,
                        frame,
                        pose,
                        stands,
                        again,
                    };
                    (&was.identity, left)
                }));
            }
        }
        out
    }

    /// The poses that the keys of the edits gave at the frames where the person went since, as the
    /// steps of others from there hold them, each with its model.
    fn passed<'d>(&'d self, doc: &'d Document) -> Vec<(&'d Arc<()>, Left)> {
        let mut out = Vec::new();
        for (i, ModelEdit { identity, .. }) in doc.edit.models.iter().enumerate() {
            let of = |doc: &Document| {
                let mut models = doc.edit.models.iter();
                models.position(|e| Arc::ptr_eq(&e.identity, identity))
            };
            // The number of the last step before each edit of the keys, the model before and after
            // it, and the bones whose keys it changed.
            let edits = self.edits.iter().filter_map(|Done { before, after, .. }| {
                let (j, k) = (of(before)?, of(after)?);
                let [was, is] = [&before.pmm.models[j], &after.pmm.models[k]].map(|m| &m.bone_keys);
                let mut bones: Vec<u32> = Vec::new();
                if !scope::same_pool(was, is) {
                    bones.extend(0..is.heads().len() as u32);
                    bones.retain(|bone| !scope::same_track(was, is, *bone));
                }
                let since = before.edit.models[j].history.pushed;
                (!bones.is_empty()).then_some((since, [(*before, j), (*after, k)], bones))
            });
            let edits: Vec<_> = edits.collect();
            if edits.is_empty() {
                continue;
            }
            let steps = self
                .states(identity)
                .flat_map(|(_, e, _)| e.history.found());
            let steps: BTreeMap<u64, Found> = steps.map(|step| (step.number, step)).collect();
            for (number, step) in steps {
                let ends = edits.iter().rev().filter(|(since, ..)| *since < number);
                let pose = |(doc, i): (&Document, usize)| doc.keyed_model(i, step.frame).bone_pose;
                let same = |p: &PoseSnapshot, b: &pmm::BonePose| {
                    p.translation == b.translation && p.rotation == b.rotation
                };
                // Those that the keys that stay give are right already.
                let mut left: Vec<_> = step.pose.iter().map(|p| (p, p.clone())).collect();
                left.retain(|(p, _)| ends.clone().any(|(.., bones)| bones.contains(&p.bone)));
                if !left.is_empty() {
                    let stays = pose((doc, i));
                    left.retain(|(p, _)| !same(p, &stays[p.bone as usize]));
                }
                // The way back over the edits before the step, the last one first.
                for (_, [before, after], bones) in ends {
                    if !left.iter().any(|(p, _)| bones.contains(&p.bone)) {
                        continue;
                    }
                    let (was, is) = (pose(*before), pose(*after));
                    for (_, p) in &mut left {
                        let n = p.bone as usize;
                        if bones.contains(&p.bone) && same(p, &is[n]) {
                            (p.translation, p.rotation) = (was[n].translation, was[n].rotation);
                        }
                    }
                }
                let changed = left.into_iter().filter(|(p, stands)| *p != stands);
                out.extend(changed.map(|(pose, stands)| {
                    let left = Left {
                        since: number - 1,
                        visit: step.visit,
                        frame: step.frame,
                        pose: pose.clone(),
                        stands,
                        again: None,
                    };
                    (identity, left)
                }));
            }
        }
        out
    }

    /// The undo rings are as if the edits had never been. Adds to `gone` what goes with the keys.
    fn rings(&self, doc: &mut Document, scopes: &[Scope], gone: &mut [Taken], taken: &[Taken]) {
        for i in 0..doc.pmm.models.len() {
            let model = doc.edit.models[i].identity.clone();
            let of = |t: &&Taken| Arc::ptr_eq(&t.model, &model);
            let Some((_, last, m)) = self.states(&model).next_back() else {
                continue;
            };
            let keys = &doc.pmm.models[i].bone_keys;
            let of_it = |doc: &'a Document| {
                let mut models = doc.edit.models.iter();
                models.find(|e| Arc::ptr_eq(&e.identity, &model))
            };
            let turned = self.edits.iter().any(|e| {
                let ends = of_it(e.before).zip(of_it(e.after));
                ends.is_some_and(|(was, is)| was.history.turned(&is.history))
            });
            let mine = gone.iter().position(|t| of(&t));
            let mine = mine.filter(|n| {
                let Gone { numbers, poses, .. } = &gone[*n].gone;
                let left = !numbers.is_empty() || !poses.is_empty();
                left || turned || !scope::same_pool(keys, &m.bone_keys)
            });
            let Some(mine) = mine else {
                doc.edit.models[i].history = last.history.clone();
                doc.edit.models[i].visit = last.visit;
                continue;
            };
            let taken = || taken.iter().filter(of).chain([&gone[mine]]);
            let numbers = taken().flat_map(|t| t.gone.numbers.iter().copied());
            let numbers: Vec<u64> = numbers.collect();
            let stale = taken().flat_map(|t| t.gone.stale.iter().copied());
            let stale: Vec<u64> = stale.collect();
            let mut steps = Without::new(&numbers, &stale);
            // Where the keys go back, others left them as an edit had, or the way back is refused. The
            // entries they made among keys that stay are good, those among others are not.
            let back = scopes.contains(&Scope::Model(doc.pmm.models[i].slot));
            for (edited, state, m) in self.states(&model) {
                match edited {
                    true => steps.edited(&state.history),
                    false => {
                        let stale = back && !scope::same_pool(keys, &m.bone_keys);
                        steps.others(&state.history, stale);
                    }
                }
            }
            let (mut ring, stale) = steps.ring();
            taken().for_each(|t| ring.mend(&t.gone));
            // A number more than any before: the ring is another one now.
            ring.pushed = last.history.pushed + 1;
            doc.edit.models[i].visit = last.visit;
            *doc.edit.models[i].history = ring;
            gone[mine].gone.stale = stale;
        }
    }
}

fn mark(doc: &mut Document, value: Value, on: bool) {
    if let Value::Bone(slot, bone) = value {
        let models: &mut [pmm::Model] = &mut doc.pmm.models;
        if let Some(m) = models.iter_mut().find(|m| m.slot == slot) {
            m.bone_pose[bone as usize].flags[1] = u8::from(on);
        }
    }
}
