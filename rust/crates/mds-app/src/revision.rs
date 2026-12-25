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
//! An agent can put another project in place of the scene ([`Editor::replace`]). The one before is
//! kept, and the way back leads there as long as nobody else changed the new one.
//!
//! [`Editor::revert`] takes edits of an agent back. It goes by the content too: the scopes of the
//! edits must be as the edits left them, so an undo and redo of the person in between does not
//! matter, and what they changed elsewhere stays. A value on screen that is no longer there, as
//! after a change of frame, is left alone ([`TakeBack`]).

use crate::editor::{Editor, Place, SavedModel};
use crate::mme::Mapping;
use crate::transact::{guarded, Built, Refused};
use mds_doc::retarget::Changes;
use mds_doc::scope::Scope;
use mds_doc::snapshot::Storage;
use mds_doc::take_back::{self, TakeBack, Taken};
use mds_doc::value::Value;
use mds_doc::Document;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ops::RangeInclusive;
use std::path::Path;

/// How many edits can be taken back, and how many bytes the documents kept for that may take.
const EDITS: usize = 32;
const BYTES: usize = 256 << 20;

/// An agent that edits the scene of an [`Editor`], from [`Editor::connect`].
#[derive(Clone, Debug)]
pub struct Conn {
    id: u32,
    /// [`Revisions::clock`] when it connected. A scope that it never read counts as read then.
    since: u64,
    read: BTreeMap<Scope, u64>,
    /// When it last asked for a value of the model in each slot, and so saw which one is there.
    /// To move the values with the frame is not to ask for them.
    met: BTreeMap<u8, u64>,
    /// What [`Editor::checkpoints`] calls its next edit.
    pub ops: Vec<&'static str>,
    /// Its edits go as far as they can without a change, and are refused as they would be.
    pub dry_run: bool,
    /// Its edits run while the scene plays, too. Those that change more than the settings, the
    /// media, the play panel and the check boxes for keys are refused then, but for
    /// [`crate::transact::Tx::over_playback`].
    pub while_playing: bool,
    /// Its edits are not refused for what it has not read, which stays unread: they go by the file
    /// that it wrote.
    pub unread_too: bool,
    /// The person has it take back its edits: that is news to the agent.
    pub(crate) for_person: bool,
}

impl Conn {
    fn new(id: u32, since: u64) -> Conn {
        Conn {
            id,
            since,
            read: BTreeMap::new(),
            met: BTreeMap::new(),
            ops: Vec::new(),
            dry_run: false,
            while_playing: false,
            unread_too: false,
            for_person: false,
        }
    }

    /// Tells it from the other agents of the scene.
    pub(crate) fn id(&self) -> u32 {
        self.id
    }

    /// The same agent, which has read everything as it was at `clock` ([`Editor::clock`]) and
    /// nothing since. What it does goes back into this one with [`Conn::join`].
    pub fn as_of(&self, clock: u64) -> Conn {
        Conn::new(self.id, clock)
    }

    /// `other` is from [`Conn::as_of`], `clock` too, and has made an edit.
    pub fn join(&mut self, other: Conn, clock: u64) {
        if other.since > clock {
            // It put another project here.
            *self = other;
            return;
        }
        for (scope, at) in other.read {
            let known = self.read.entry(scope).or_insert(at);
            *known = at.max(*known);
        }
    }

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
    /// The person asked for it, at this [`Revisions::clock`].
    asked: Option<u64>,
    /// Another project came with it: the scene before.
    place: Option<Place>,
    ops: Vec<&'static str>,
}

/// A revision that [`Editor::revert`] can come back to, or the one now.
#[derive(Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub revision: u64,
    /// Those of the edit that led to it. `None`: the person did, or nobody.
    pub ops: Option<Vec<&'static str>>,
}

/// The last change of something. An agent need not read what it did itself, so for the one who made
/// it, the last one before that counts which anybody else made.
#[derive(Clone, Copy, Default)]
struct Change {
    at: u64,
    /// The [`Conn::id`]. `None`: a person, or what followed from something else.
    by: Option<u32>,
    before: u64,
}

impl Change {
    /// When it last became news for `conn`.
    fn news(&self, conn: &Conn) -> u64 {
        match self.by == Some(conn.id) {
            true => self.before,
            false => self.at,
        }
    }

    fn next(self, at: u64, by: Option<u32>) -> Change {
        let before = match self.by == by {
            true => self.before,
            false => self.at,
        };
        Change { at, by, before }
    }
}

#[derive(Default)]
pub(crate) struct Revisions {
    now: u64,
    /// Goes on with every change that is seen, of the content and of the values on screen. All
    /// the times here are of it.
    clock: u64,
    /// Of each scope.
    changed: BTreeMap<Scope, Change>,
    /// When the model in each slot last became another one, or none, and the accessory in each
    /// another one.
    arrived: BTreeMap<Scope, Change>,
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

    /// Those of a scene that nobody has seen yet, from 1.
    pub(crate) fn first() -> Revisions {
        Revisions {
            now: 1,
            oldest: 1,
            ..Revisions::default()
        }
    }

    /// The scene on screen was saved in the file at `path`.
    pub(crate) fn written_over(&mut self, path: &Path) {
        let places = self.done.iter_mut().filter_map(|d| d.place.as_mut());
        places.for_each(|place| place.written_over(path));
    }

    /// The states of the models on the way back from the file that was `saved`. `dir`: the folder
    /// of the project now.
    pub(crate) fn model_saved(&mut self, saved: &mut SavedModel, dir: &Path) {
        let mut dir = dir.to_owned();
        for done in self.done.iter_mut().rev() {
            saved.mark(&mut done.after.doc, &dir);
            if let Some(place) = &mut done.place {
                dir = place.mark(saved);
            }
            saved.mark(&mut done.before.doc, &dir);
        }
    }

    /// `conn` put another project here, now `after`, and `place` keeps the one `before`.
    fn moved_on(&mut self, conn: &mut Conn, before: Past, after: Past, place: Place) {
        self.now += 1;
        self.clock += 1;
        self.project = self.clock;
        self.last = Some(after.clone());
        // The agent knows what it put there.
        *conn = Conn {
            ops: std::mem::take(&mut conn.ops),
            ..Conn::new(conn.id, self.clock)
        };
        self.push(conn, Vec::new(), before, after, Some(place));
    }

    fn push(
        &mut self,
        conn: &mut Conn,
        scopes: Vec<Scope>,
        before: Past,
        after: Past,
        place: Option<Place>,
    ) {
        self.done.push_back(Done {
            conn: conn.id,
            revision: self.now,
            scopes,
            before,
            after,
            back: Vec::new(),
            taken: Vec::new(),
            asked: conn.for_person.then_some(self.clock),
            place,
            ops: std::mem::take(&mut conn.ops),
        });
        self.trim();
    }

    /// The edits before the revision `until` that were taken back then.
    fn gone(&self, until: u64) -> BTreeSet<u64> {
        let mut gone = BTreeSet::new();
        for d in self.done.iter().filter(|d| d.revision < until) {
            let of = self.done.iter().filter(|o| d.back.contains(&o.revision));
            // Those that a revert among them took back are there again.
            for again in of.flat_map(|o| &o.back) {
                gone.remove(again);
            }
            gone.extend(&d.back);
        }
        gone
    }

    /// The accessories among `scopes` that are in `now` and were not there at the last look: what
    /// is on screen of them is new, and no value of the one before is there to compare it with.
    fn came(&self, scopes: &[Scope], now: &Document) -> Vec<u8> {
        let new = scopes.iter().filter_map(|scope| match (scope, &self.last) {
            (Scope::Accessory(slot), Some(last)) => {
                let is = now.accessory_identity(*slot).is_some();
                (is && !now.same_accessory(&last.doc, *slot)).then_some(*slot)
            }
            _ => None,
        });
        new.collect()
    }

    /// `scopes` and `values` are not the same in `now` as at the last look. `by`: [`Change::by`].
    fn count(&mut self, scopes: &[Scope], values: &[Value], now: Past, by: Option<u32>) {
        self.clock += u64::from(!scopes.is_empty() || !values.is_empty());
        let another = scopes.iter().copied().filter(|scope| {
            let last = self.last.as_ref();
            matches!(scope, Scope::Model(slot)
                if last.is_some_and(|last| !last.doc.same_model(&now.doc, *slot)))
        });
        let came = self.came(scopes, &now.doc);
        let accessories = came.iter().map(|slot| Scope::Accessory(*slot));
        let arrived: Vec<Scope> = another.chain(accessories).collect();
        let shown = came.into_iter().map(Value::Accessory);
        let shown = shown.chain(values.iter().copied()).map(Scope::Shown);
        let changed = scopes.iter().copied().chain(shown);
        for (of, scopes) in [
            (&mut self.arrived, arrived),
            (&mut self.changed, changed.collect()),
        ] {
            for scope in scopes {
                let change = of.entry(scope).or_default();
                *change = change.next(self.clock, by);
            }
        }
        self.last = Some(now);
    }

    /// Whether the model or accessory of `scope` came since `conn` learned which one is there: from
    /// its keys, from the list, or at `met`.
    fn is_new(&self, conn: &Conn, scope: Scope, met: u64) -> bool {
        let arrived = self.arrived.get(&scope).map_or(0, |c| c.news(conn));
        let read = conn.read_at(scope).max(conn.read_at(Scope::Objects));
        arrived.max(self.project) > read.max(met)
    }

    /// Which scopes of an edit, and which models that it names by their slot, `conn` has not read
    /// since someone else changed them.
    pub(crate) fn unread(&self, conn: &Conn, edit: &Changes) -> Vec<Scope> {
        let at = |scope: &Scope| self.changed.get(scope).map_or(0, |c| c.news(conn));
        // The view stands off its center.
        let of_view = edit.scopes.contains(&Scope::Shown(Value::View));
        let center = of_view.then_some(Scope::Shown(Value::Reference));
        let changed = edit.scopes.iter().copied().chain(center);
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

    /// What someone else changed since `conn` read it, but for the values on screen.
    fn unread_content(&self, conn: &Conn) -> Vec<Scope> {
        let changed = self
            .changed
            .iter()
            .filter(|(s, c)| !matches!(s, Scope::Shown(_)) && c.news(conn) > conn.read_at(**s));
        let changed = changed.map(|(s, _)| *s);
        let project = (self.project > conn.since).then_some(Scope::Objects);
        changed.chain(project).collect()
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
        let by = (!conn.for_person).then_some(conn.id);
        self.count(&scopes, &values, after.clone(), by);
        self.now += 1;
        edit.scopes.retain(|s| !unread.contains(s));
        conn.reads(edit.scopes, self.clock);
        self.push(conn, scopes, before, after, None);
    }

    /// Refuses when anyone but `conn` changed something from its edit `first` to `now`.
    fn only(&self, conn: &Conn, first: &Done, now: &Past) -> Result<(), Refused> {
        let since = self.done.iter().filter(|d| d.revision >= first.revision);
        let since: Vec<&Done> = since.collect();
        let mut late = BTreeSet::new();
        if since.iter().any(|d| d.conn != conn.id) {
            late.insert(Scope::Objects);
        }
        let next = since.iter().skip(1).map(|d| &d.before).chain([now]);
        for (d, next) in since.iter().zip(next) {
            late.extend(d.after.changed(next));
            late.extend(
                next.doc
                    .set_since(&d.after.doc)
                    .into_iter()
                    .map(Scope::Shown),
            );
        }
        match late.is_empty() {
            true => Ok(()),
            false => Err(Refused::Conflict(late.into_iter().collect())),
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
            let wave = d.place.as_ref().and_then(|place| place.scene.wave());
            bytes += wave.map_or(0, |wave| wave.data.size as usize);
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
        self.revisions.count(&scopes, &values, now, None);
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
        Conn::new(self.revisions.conns, self.revisions.clock)
    }

    /// The agent with this [`Conn::id`] after it went away: its edits are its own, and it has read
    /// everything as it is now.
    pub(crate) fn rejoin(&mut self, id: u32) -> Conn {
        self.observe();
        Conn::new(id, self.revisions.clock)
    }

    /// The latest [`Editor::clock`] that `conn` can go by ([`Conn::as_of`]) and still be told of
    /// all that someone else changed and it has not read.
    pub(crate) fn known(&self, conn: &Conn) -> u64 {
        let changed = self.revisions.changed.iter();
        let news = changed.map(|(scope, change)| (*scope, change.news(conn)));
        let unread = news.filter(|(scope, at)| *at > conn.read_at(*scope));
        let first = unread.map(|(_, at)| at - 1).min();
        first.unwrap_or(self.revisions.clock)
    }

    /// The [`Conn::id`], the revision and the operations of the last edit of an agent that nobody
    /// took back.
    pub(crate) fn last_of_an_agent(&self) -> Option<(u32, u64, &[&'static str])> {
        let r = &self.revisions;
        let gone = r.gone(u64::MAX);
        let mut edits = r.done.iter().rev().filter(|d| d.back.is_empty());
        let last = edits.find(|d| !gone.contains(&d.revision))?;
        Some((last.conn, last.revision, &last.ops))
    }

    /// When the project came that is here, as [`Editor::clock`] tells the time.
    pub(crate) fn project_since(&self) -> u64 {
        self.revisions.project
    }

    /// The time of [`Conn::as_of`] now.
    pub fn clock(&mut self) -> u64 {
        self.observe();
        self.revisions.clock
    }

    /// The revisions that [`Editor::revert`] takes, as of the last [`Editor::revision`].
    pub(crate) fn within_reach(&self) -> RangeInclusive<u64> {
        self.revisions.oldest..=self.revisions.now
    }

    /// Those among them where something begins, the newest first: the one now, and those before
    /// and after each edit of an agent.
    pub fn checkpoints(&self) -> Vec<Checkpoint> {
        let r = &self.revisions;
        let mut all = BTreeMap::from([(r.now, None)]);
        for d in &r.done {
            all.insert(d.revision, Some(d.ops.clone()));
            all.entry(d.revision - 1).or_insert(None);
        }
        let all = all.into_iter().rev();
        all.map(|(revision, ops)| Checkpoint { revision, ops })
            .collect()
    }

    /// Lets `put` bring another project into this editor, as an edit of `conn`: [`Editor::revert`]
    /// comes back to the one before. Refused when someone else changed that one since the agent
    /// read it: the change would go with it.
    pub(crate) fn replace(
        &mut self,
        conn: &mut Conn,
        put: impl FnOnce(&mut Editor) -> Result<(), String>,
    ) -> Result<(), Refused> {
        if self.playing() || self.held {
            return Err(Refused::Busy);
        }
        if let Some(window) = self.in_hand.first() {
            return Err(Refused::InHand(window.name));
        }
        self.observe();
        let unread = self.revisions.unread_content(conn);
        if !unread.is_empty() {
            return Err(Refused::Conflict(unread));
        }
        if conn.dry_run {
            return Ok(());
        }
        let (before, place) = (Past::of(self), self.place());
        // The project that goes would take the way back with it.
        let revisions = std::mem::take(&mut self.revisions);
        let put = guarded(|| put(self));
        self.revisions = revisions;
        if let Err(e) = put {
            self.restore(place.scene).map_err(Refused::Failed)?;
            return Err(e);
        }
        let (edit, was) = (&mut self.doc.edit, &before.doc.edit);
        edit.viewport = was.viewport;
        edit.max_texture_size = was.max_texture_size;
        self.options.store(&mut self.doc.pmm.timeline);
        let after = Past::of(self);
        self.revisions.moved_on(conn, before, after, place);
        Ok(())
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
        let changed = changed.filter(|(s, change)| change.at > before && moved(**s));
        let changed: Vec<Scope> = changed.map(|(s, _)| *s).collect();
        conn.reads(changed, self.revisions.clock);
        r
    }

    /// Takes back every edit that `conn` made since `revision`, and returns how many. That is an
    /// edit too: going back to the revision before it brings them again. What others changed since
    /// stays, unless it is in a scope of these edits or a value on screen that they wrote and that
    /// is still there: then nothing is taken back. When another project came with one of them,
    /// nobody else may have changed anything since.
    pub fn revert(&mut self, conn: &mut Conn, revision: u64) -> Result<usize, Refused> {
        self.revert_to(conn, revision).map(|(count, _)| count)
    }

    /// [`Editor::revert`], and the frame that is on screen then.
    pub(crate) fn revert_to(
        &mut self,
        conn: &mut Conn,
        revision: u64,
    ) -> Result<(usize, u32), Refused> {
        if self.playing() || self.held {
            return Err(Refused::Busy);
        }
        self.observe();
        let r = &self.revisions;
        if !self.within_reach().contains(&revision) {
            return Err(Refused::Failed(format!("no way back to {revision}")));
        }
        let since = r.done.iter().filter(|d| d.revision > revision);
        let mine: Vec<&Done> = since.clone().filter(|d| d.conn == conn.id).collect();
        // To bring back what the person took back, the agent has to know of that.
        let untold = mine.iter().flat_map(|d| {
            let untold = |s: &&Scope| d.asked > Some(conn.read_at(**s));
            d.scopes.iter().filter(untold).copied()
        });
        let untold: BTreeSet<Scope> = untold.collect();
        if !untold.is_empty() {
            return Err(Refused::Conflict(untold.into_iter().collect()));
        }
        let gone: Vec<u64> = mine.iter().map(|d| d.revision).collect();
        let mut replaced = since.filter(|d| d.place.is_some());
        let Some(first) = replaced.next() else {
            if mine.is_empty() {
                return Ok((0, self.current_frame()));
            }
            let now = r.last.as_ref().expect("just observed");
            let back = self.way_back(r, &mine, now, r.now + 1)?;
            let seen = r.clock;
            conn.reads(back.seen, seen);
            let frame = back.doc.pmm.timeline.current_frame.max(0) as u32;
            self.settle(conn, back.doc, back.changes, back.mapping, Vec::new())?;
            if !conn.dry_run {
                self.took_back(gone.clone(), back.taken);
            }
            return Ok((gone.len(), frame));
        };
        let now = r.last.as_ref().expect("just observed");
        r.only(conn, first, now)?;
        let place = first.place.as_ref().expect("one with a place");
        let mut back = guarded(|| Editor::of_place(place.clone()))?;
        let mine = &mine[..mine.partition_point(|d| d.revision < first.revision)];
        let mut taken = Vec::new();
        if !mine.is_empty() {
            let now = Past::of(&back);
            let way = back.way_back(r, mine, &now, first.revision)?;
            let built = Built::new(&back.doc, &way.doc, &way.changes, &back.dir, Vec::new());
            let built = guarded(|| built)?;
            back.commit(way.doc, &way.changes, built, way.mapping)?;
            taken = way.taken;
        }
        let frame = back.current_frame();
        self.replace(conn, |e| {
            e.hand_over(back);
            Ok(())
        })?;
        if !conn.dry_run {
            self.took_back(gone.clone(), taken);
        }
        Ok((gone.len(), frame))
    }

    fn took_back(&mut self, gone: Vec<u64>, taken: Vec<Taken>) {
        if let Some(last) = self.revisions.done.back_mut() {
            (last.back, last.taken) = (gone, taken);
        }
    }

    /// How this scene, now `now`, is without the edits `mine` of one agent. `until`: the revision
    /// after the last one that counts here.
    fn way_back(
        &self,
        r: &Revisions,
        mine: &[&Done],
        now: &Past,
        until: u64,
    ) -> Result<Way, Refused> {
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
        let then = &mine[0].before;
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
        let shown = back.values().map(Scope::Shown);
        // They are as the edits left them, whoever changed them in between.
        let seen = scopes.iter().copied().chain(shown).collect();
        let gone = r.gone(until);
        let taken = r.done.iter().filter(|d| {
            let counts = d.revision < until && !gone.contains(&d.revision);
            counts && mine.iter().all(|m| m.revision != d.revision)
        });
        let taken: Vec<Taken> = taken.flat_map(|d| d.taken.iter().cloned()).collect();
        let back = || back.apply(&scopes, &taken).map_err(|e| e.to_string());
        let (doc, mut changes, taken) = guarded(back)?;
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
        Ok(Way {
            doc,
            changes,
            mapping,
            taken,
            seen,
        })
    }
}

/// The scene without some edits.
struct Way {
    doc: Document,
    changes: Changes,
    mapping: Mapping,
    taken: Vec<Taken>,
    /// What it looked at to get there.
    seen: Vec<Scope>,
}
