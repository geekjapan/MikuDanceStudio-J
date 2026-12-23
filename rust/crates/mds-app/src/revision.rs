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
//! [`Editor::revert`] takes edits of an agent back. It goes by the content too: the scopes of the
//! edits must be as the edits left them, so an undo and redo of the person in between does not
//! matter, and what they changed elsewhere stays.

use crate::editor::Editor;
use crate::mme::Mapping;
use crate::transact::Refused;
use mds_doc::retarget::{Bench, Changes};
use mds_doc::scope::Scope;
use mds_doc::snapshot::Storage;
use mds_doc::Document;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How many edits can be taken back, and how many bytes the documents kept for that may take.
const EDITS: usize = 32;
const BYTES: usize = 256 << 20;

/// An agent that edits the scene of an [`Editor`], from [`Editor::connect`].
#[derive(Debug)]
pub struct Conn {
    id: u32,
    /// The revision it connected at. A scope that it never read counts as read then.
    since: u64,
    read: BTreeMap<Scope, u64>,
}

impl Conn {
    fn read_at(&self, scope: Scope) -> u64 {
        self.read.get(&scope).copied().unwrap_or(self.since)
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
}

#[derive(Default)]
pub(crate) struct Revisions {
    now: u64,
    /// When each scope last changed.
    changed: BTreeMap<Scope, u64>,
    /// When the model in each slot last became another one, or none.
    arrived: BTreeMap<u8, u64>,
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
        self.project = self.now;
        self.oldest = self.now;
        self.last = None;
        self.done.clear();
    }

    fn count(&mut self, scopes: &[Scope], now: Past) {
        if !scopes.is_empty() {
            self.now += 1;
        }
        for scope in scopes {
            self.changed.insert(*scope, self.now);
            if let (Scope::Model(slot), Some(last)) = (*scope, &self.last) {
                if !last.doc.same_model(&now.doc, slot) {
                    self.arrived.insert(slot, self.now);
                }
            }
        }
        self.last = Some(now);
    }

    /// Which scopes of an edit, and which models that it names by their slot, `conn` has not read
    /// since someone else changed them.
    pub(crate) fn unread(&self, conn: &Conn, edit: &Changes) -> Vec<Scope> {
        let at = |found: Option<&u64>| found.copied().unwrap_or(0).max(self.project);
        let changed = edit.scopes.iter().copied();
        let changed = changed.filter(|s| at(self.changed.get(s)) > conn.read_at(*s));
        // The list of the models tells which one is there as well.
        let replaced = edit.named.iter().filter(|slot| {
            let read = conn.read_at(Scope::Model(**slot));
            at(self.arrived.get(slot)) > read.max(conn.read_at(Scope::Objects))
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
        // A way back also changes what its edits did not, and that is no look at it.
        let edit = Changes {
            scopes,
            ..Changes::default()
        };
        let unread = self.unread(conn, &edit);
        let scopes = edit.scopes;
        self.count(&scopes, after.clone());
        let read = scopes.iter().filter(|s| !unread.contains(s));
        conn.read.extend(read.map(|s| (*s, self.now)));
        self.done.push_back(Done {
            conn: conn.id,
            revision: self.now,
            scopes,
            before,
            after,
        });
        self.trim();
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
        let now = Past::of(self);
        let last = self.revisions.last.as_ref();
        let scopes = last.map_or(Vec::new(), |last| last.changed(&now));
        self.revisions.count(&scopes, now);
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
            since: self.revisions.now,
            read: BTreeMap::new(),
        }
    }

    /// The agent of `conn` reads `scopes` now.
    pub fn saw(&mut self, conn: &mut Conn, scopes: &[Scope]) {
        self.observe();
        let now = self.revisions.now;
        conn.read.extend(scopes.iter().map(|s| (*s, now)));
    }

    /// Takes back every edit that `conn` made since `revision`, and returns how many. That is an
    /// edit too: going back to the revision before it brings them again. What others changed since
    /// stays, unless it is in a scope of these edits: then nothing is taken back.
    pub fn revert(&mut self, conn: &mut Conn, revision: u64) -> Result<usize, Refused> {
        if self.playing() {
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
        let mut scopes: Vec<Scope> = mine.iter().flat_map(|d| d.scopes.clone()).collect();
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
        if !late.is_empty() {
            late.sort_unstable();
            late.dedup();
            return Err(Refused::Conflict(late));
        }
        let rings = |d: &&Done| d.after.doc.rings_written(&d.before.doc);
        let rings: Vec<u8> = mine.iter().flat_map(rings).collect();
        let (count, then) = (mine.len(), then.clone());
        let back = || Bench::take_back(&self.doc, &then.doc, &scopes, &rings);
        let (doc, mut changes) = crate::transact::guarded(|| back().map_err(|e| e.to_string()))?;
        // They are as the edits left them, whoever changed them in between.
        let seen = self.revisions.now;
        conn.read.extend(scopes.iter().map(|s| (*s, seen)));
        // Also those that one of the edits changed and a later one put back.
        let effects = scopes.contains(&Scope::Effects);
        changes.scopes.extend(scopes);
        let (mut mapping, is) = (self.mme.mapping_of(&doc), self.mme.mapping());
        mapping.take_back(&then.mapping, &is, effects);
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
        Ok(count)
    }
}
