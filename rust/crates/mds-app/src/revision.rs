//! Who changed what since an agent last looked, and the way back to before an edit.
//!
//! Every change of the content raises the revision, whoever makes it: the content is compared
//! with that of the last look, scope by scope ([`Scope`]). Many places of the window write the
//! document without [`Editor::apply`], and a counter at each would miss the next one.
//!
//! A [`Conn`] remembers at which revision its agent last read each scope. An edit that changes a
//! scope that someone else changed since is refused, and so is one that names a model by its slot
//! when another one came into it.
//!
//! The values on screen are watched one by one ([`Value`]), also when they change with the frame.
//! They are no content: looking around raises no revision, and is only in the way of an edit that
//! writes the same value.
//!
//! [`Editor::revert`] takes edits of an agent back. It goes by the content too: the scopes of the
//! edits must be as the edits left them, so an undo and redo of the person in between does not
//! matter, and what they changed elsewhere stays. A value on screen that is no longer there, as
//! after a change of frame, is left alone ([`TakeBack`]).

use crate::editor::Editor;
use crate::mme::Mapping;
use crate::transact::{guarded, Refused};
use mds_doc::retarget::Changes;
use mds_doc::scope::Scope;
use mds_doc::snapshot::Storage;
use mds_doc::take_back::{self, TakeBack, Taken};
use mds_doc::value::Value;
use mds_doc::Document;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How many edits can be taken back, and how many bytes the documents kept for that may take.
const EDITS: usize = 32;
const BYTES: usize = 256 << 20;

/// An agent that edits the scene of an [`Editor`], from [`Editor::connect`].
#[derive(Debug)]
pub struct Conn {
    id: u32,
    /// [`Revisions::clock`] when it connected. A scope that it never read counts as read then.
    since: u64,
    read: BTreeMap<Scope, u64>,
    /// When it last asked for a value of the model in each slot, and so saw which one is there.
    /// To move the values with the frame is not to ask for them.
    met: BTreeMap<u8, u64>,
}

impl Conn {
    fn read_at(&self, scope: Scope) -> u64 {
        self.read.get(&scope).copied().unwrap_or(self.since)
    }

    fn reads(&mut self, scopes: impl IntoIterator<Item = Scope>, at: u64) {
        self.read
            .extend(scopes.into_iter().map(|scope| (scope, at)));
    }
}

/// The content at some moment. The document shares its storage with the later ones.
#[derive(Clone)]
pub(crate) struct Past {
    doc: Document,
    pub(crate) mapping: Mapping,
}

impl Past {
    pub(crate) fn of(e: &Editor) -> Past {
        Past {
            doc: e.doc.clone(),
            mapping: e.mme.mapping(),
        }
    }

    /// The scopes that someone changed between this and `now`.
    fn changed(&self, now: &Past) -> Vec<Scope> {
        let mut scopes = now.doc.changed(&self.doc);
        if self.mapping.changed(&now.mapping) {
            scopes.push(Scope::Effects);
        }
        scopes
    }
}

/// An edit of an agent, or a [`Editor::revert`].
struct Done {
    conn: u32,
    /// The one it made.
    revision: u64,
    scopes: Vec<Scope>,
    before: Past,
    after: Past,
    /// For a revert: the edits that it took back, and what the undo rings may still know of them.
    back: Vec<u64>,
    taken: Vec<Taken>,
    /// Taken back itself.
    gone: bool,
}

#[derive(Default)]
pub(crate) struct Revisions {
    now: u64,
    /// Goes on with every change that is seen, of the content and of the values on screen. All
    /// the times here are of it.
    clock: u64,
    /// When each scope last changed.
    changed: BTreeMap<Scope, u64>,
    /// When the model in each slot last became another one, or none, and the accessory in each
    /// another one.
    arrived: BTreeMap<Scope, u64>,
    /// When another project came, and all of it changed.
    project: u64,
    last: Option<Past>,
    conns: u32,
    done: VecDeque<Done>,
    /// The first revision that every edit since is kept of.
    oldest: u64,
}

impl Revisions {
    /// Another project is in the window: there is no way back to the one before.
    pub(crate) fn replaced(&mut self) {
        self.now += 1;
        self.clock += 1;
        self.project = self.clock;
        self.oldest = self.now;
        self.last = None;
        self.done.clear();
    }

    /// The accessories among `scopes` that are in `now` and were not there at the last look: what
    /// is on screen of them is new, and no value of the one before is there to compare it with.
    fn came(&self, scopes: &[Scope], now: &Document) -> Vec<u8> {
        let of = |doc: &Document, slot| {
            let mut accessories = doc.pmm.accessories.iter();
            Some(accessories.find(|a| a.slot == slot)?.path.clone())
        };
        let new = scopes.iter().filter_map(|scope| match (scope, &self.last) {
            (Scope::Accessory(slot), Some(last)) => {
                let is = of(now, *slot);
                let new = is.is_some() && is != of(&last.doc, *slot);
                new.then_some(*slot)
            }
            _ => None,
        });
        new.collect()
    }

    /// `scopes` and `values` are not the same in `now` as at the last look.
    fn count(&mut self, scopes: &[Scope], values: &[Value], now: Past) {
        self.clock += u64::from(!scopes.is_empty() || !values.is_empty());
        for scope in scopes {
            self.changed.insert(*scope, self.clock);
            if let (Scope::Model(slot), Some(last)) = (*scope, &self.last) {
                if !last.doc.same_model(&now.doc, slot) {
                    self.arrived.insert(*scope, self.clock);
                }
            }
        }
        for slot in self.came(scopes, &now.doc) {
            self.arrived.insert(Scope::Accessory(slot), self.clock);
            let value = Scope::Shown(Value::Accessory(slot));
            self.changed.insert(value, self.clock);
        }
        let values = values.iter().map(|v| Scope::Shown(*v));
        self.changed.extend(values.map(|v| (v, self.clock)));
        self.last = Some(now);
    }

    /// Whether the model or accessory of `scope` came since `conn` learned which one is there: from
    /// its keys, from the list, or at `met`.
    fn is_new(&self, conn: &Conn, scope: Scope, met: u64) -> bool {
        let arrived = self.arrived.get(&scope).copied().unwrap_or(0);
        let read = conn.read_at(scope).max(conn.read_at(Scope::Objects));
        arrived.max(self.project) > read.max(met)
    }

    /// Which scopes of an edit, and which models that it names by their slot, `conn` has not read
    /// since someone else changed them.
    pub(crate) fn unread(&self, conn: &Conn, edit: &Changes) -> Vec<Scope> {
        let at = |scope: &Scope| self.changed.get(scope).copied().unwrap_or(0);
        let changed = edit.scopes.iter().copied();
        let changed = changed.filter(|s| at(s).max(self.project) > conn.read_at(*s));
        let replaced = edit.named.iter().filter(|slot| {
            let met = conn.met.get(slot).copied().unwrap_or(0);
            self.is_new(conn, Scope::Model(**slot), met)
        });
        let mut unread: Vec<_> = changed
            .chain(replaced.map(|slot| Scope::Model(*slot)))
            .collect();
        unread.sort_unstable();
        unread.dedup();
        unread
    }

    /// An edit of `conn` changed `scopes`, from `before` to `after`.
    pub(crate) fn record(
        &mut self,
        conn: &mut Conn,
        scopes: Vec<Scope>,
        before: Past,
        after: Past,
    ) {
        // Also those that followed an edited key.
        let values = after.doc.changed_values(&before.doc);
        // An edit may change what its agent did not read, and that is no look at it.
        let came = self.came(&scopes, &after.doc).into_iter();
        let came = came.map(Value::Accessory);
        let shown = values.iter().copied().chain(came).map(Scope::Shown);
        let mut edit = Changes {
            scopes: scopes.iter().copied().chain(shown).collect(),
            ..Changes::default()
        };
        let unread = self.unread(conn, &edit);
        self.count(&scopes, &values, after.clone());
        self.now += 1;
        edit.scopes.retain(|s| !unread.contains(s));
        conn.reads(edit.scopes, self.clock);
        self.done.push_back(Done {
            conn: conn.id,
            revision: self.now,
            scopes,
            before,
            after,
            back: Vec::new(),
            taken: Vec::new(),
            gone: false,
        });
        self.trim();
    }

    /// The last edit is a revert that took back those of the revisions `back`.
    fn took_back(&mut self, back: Vec<u64>, taken: Vec<Taken>) {
        let of = |d: &&mut Done| back.contains(&d.revision);
        let again = self.done.iter_mut().filter(of).flat_map(|d| d.back.clone());
        // Those that a revert among them took back are there again.
        let again: Vec<u64> = again.collect();
        for d in &mut self.done {
            d.gone &= !again.contains(&d.revision);
            d.gone |= back.contains(&d.revision);
        }
        if let Some(last) = self.done.back_mut() {
            (last.back, last.taken) = (back, taken);
        }
    }

    /// Forgets the oldest edits beyond [`EDITS`] and [`BYTES`].
    fn trim(&mut self) {
        let mut storage = Storage::default();
        if let Some(last) = &self.last {
            storage.add(&last.doc);
        }
        let mut bytes = 0;
        let fits = |d: &&Done| {
            bytes += storage.add(&d.after.doc) + storage.add(&d.before.doc);
            bytes <= BYTES
        };
        let kept = self.done.iter().rev().take(EDITS).take_while(fits).count();
        let mut forgotten = self.done.drain(..self.done.len() - kept);
        if let Some(last) = forgotten.next_back() {
            self.oldest = last.revision;
        }
    }
}

impl Editor {
    /// Counts what anyone changed since the last look.
    pub(crate) fn observe(&mut self) {
        // The play panel writes a copy of its own.
        self.options.store(&mut self.doc.pmm.timeline);
        let now = Past::of(self);
        let last = self.revisions.last.as_ref();
        let scopes = last.map_or(Vec::new(), |last| last.changed(&now));
        let values = last.map_or(Vec::new(), |last| now.doc.changed_values(&last.doc));
        self.revisions.count(&scopes, &values, now);
        self.revisions.now += u64::from(!scopes.is_empty());
    }

    /// The revision of the content now. [`Editor::revert`] comes back to it.
    pub fn revision(&mut self) -> u64 {
        self.observe();
        self.revisions.now
    }

    /// A new agent, which has read everything as it is now.
    pub fn connect(&mut self) -> Conn {
        self.observe();
        self.revisions.conns += 1;
        Conn {
            id: self.revisions.conns,
            since: self.revisions.clock,
            read: BTreeMap::new(),
            met: BTreeMap::new(),
        }
    }

    /// The agent of `conn` reads `scopes` now.
    pub fn saw(&mut self, conn: &mut Conn, scopes: &[Scope]) {
        self.observe();
        let at = self.revisions.clock;
        conn.reads(scopes.iter().copied(), at);
        let models = scopes.iter().filter_map(|scope| match scope {
            Scope::Shown(value) => value.model(),
            _ => None,
        });
        conn.met.extend(models.map(|slot| (slot, at)));
    }

    /// The agent of `conn` moves what is on screen itself with `step`, such as the frame. The
    /// values that change with it count as read, but for those of an accessory that it did not see
    /// come: the value is all that would tell it.
    pub fn look<R>(&mut self, conn: &mut Conn, step: impl FnOnce(&mut Editor) -> R) -> R {
        self.observe();
        let before = self.revisions.clock;
        let r = step(self);
        self.observe();
        let moved = |scope: Scope| match scope {
            Scope::Shown(Value::Accessory(slot)) => {
                let met = conn.read_at(scope);
                !self.revisions.is_new(conn, Scope::Accessory(slot), met)
            }
            Scope::Shown(_) => true,
            _ => false,
        };
        let changed = self.revisions.changed.iter();
        let changed = changed.filter(|(s, at)| **at > before && moved(**s));
        let changed: Vec<Scope> = changed.map(|(s, _)| *s).collect();
        conn.reads(changed, self.revisions.clock);
        r
    }

    /// Takes back every edit that `conn` made since `revision`, and returns how many. That is an
    /// edit too: going back to the revision before it brings them again. What others changed since
    /// stays, unless it is in a scope of these edits or a value on screen that they wrote and that
    /// is still there: then nothing is taken back.
    pub fn revert(&mut self, conn: &mut Conn, revision: u64) -> Result<usize, Refused> {
        if self.playing() || self.held {
            return Err(Refused::Busy);
        }
        self.observe();
        let r = &self.revisions;
        if !(r.oldest..=r.now).contains(&revision) {
            return Err(Refused::Failed(format!("no way back to {revision}")));
        }
        let mine = r.done.iter();
        let mine = mine.filter(|d| d.conn == conn.id && d.revision > revision);
        let mine: Vec<&Done> = mine.collect();
        let (Some(first), Some(now)) = (mine.first(), &r.last) else {
            return Ok(0);
        };
        let scopes = mine.iter().flat_map(|d| d.scopes.iter().copied());
        let mut scopes: Vec<Scope> = scopes.filter(|s| !matches!(s, Scope::Shown(_))).collect();
        scopes.sort_unstable();
        scopes.dedup();
        // Between two of the edits, and after the last, nobody else changed any of it.
        let next = mine.iter().skip(1).map(|d| &d.before).chain([now]);
        let between = mine.iter().zip(next).map(|(d, next)| d.after.changed(next));
        let others: BTreeSet<Scope> = between.flatten().collect();
        let mut late: Vec<Scope> = scopes.clone();
        late.retain(|s| others.contains(s));
        let then = &first.before;
        late.extend(self.doc.loose(&then.doc, &scopes));
        let edits = mine.iter().map(|d| take_back::Done {
            before: &d.before.doc,
            after: &d.after.doc,
            scopes: &d.scopes,
        });
        let edits = edits.collect();
        let back = match guarded(|| Ok(TakeBack::new(&self.doc, edits)))? {
            Ok(back) if late.is_empty() => back,
            back => {
                late.extend(back.err().into_iter().flatten());
                late.sort_unstable();
                late.dedup();
                return Err(Refused::Conflict(late));
            }
        };
        let shown: Vec<Scope> = back.values().map(Scope::Shown).collect();
        let gone: Vec<u64> = mine.iter().map(|d| d.revision).collect();
        let taken = r
            .done
            .iter()
            .filter(|d| !d.gone && !gone.contains(&d.revision));
        let taken: Vec<Taken> = taken.flat_map(|d| d.taken.iter().cloned()).collect();
        let (count, mapped) = (mine.len(), then.mapping.clone());
        let back = || back.apply(&scopes, &taken).map_err(|e| e.to_string());
        let (doc, mut changes, taken) = guarded(back)?;
        // They are as the edits left them, whoever changed them in between.
        let seen = self.revisions.clock;
        conn.reads(scopes.iter().copied().chain(shown), seen);
        // Also those that one of the edits changed and a later one put back.
        let effects = scopes.contains(&Scope::Effects);
        changes.scopes.extend(scopes);
        let (mut mapping, is) = (self.mme.mapping_of(&doc), self.mme.mapping());
        mapping.take_back(&mapped, &is, effects);
        if is.changed(&mapping) {
            // The effect of a model or accessory that goes may be the person's.
            if others.contains(&Scope::Effects) {
                return Err(Refused::Conflict(vec![Scope::Effects]));
            }
            changes.scopes.push(Scope::Effects);
        }
        changes.scopes.sort_unstable();
        changes.scopes.dedup();
        self.settle(conn, doc, changes, mapping)?;
        self.revisions.took_back(gone, taken);
        Ok(count)
    }
}
