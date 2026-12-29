//! One opened store: the rules of appending, receiving, ordering and folding, over the ports it is given. It takes
//! no path, no configuration and no project: whoever opens it hands those in as adapters and values.
use crate::{
    declaration::{Declarations, Durable, Keep, LedgerPolicy, Reach, Shape},
    envelope::{line, sha256, valid_seen_key, valid_timestamp, Envelope, Scope},
    error::{invalid, Error, ErrorCode},
    floor::{self, Floor, MergeRule},
    ids::MAX_SAFE_COUNTER,
    ledger::{ledger_of, stream_key, writer_key, LedgerId},
    lost::{is_statement, Lost, WRITER_LOST},
    order::{dedupe, singles, sort_blocks, Ordered, Positions},
    ports::{
        clock::{Clock, Randomness},
        durable::Batch,
        ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
        local::{Group, Kept, LocalStorage, StateChange},
        lock::Lock,
        mask::{mask_value, Masker},
        peers::Message,
    },
    state::{FoldRule, Query, Row, Rows},
    sync::{
        closing::{Closing, Closings, WRITER_CLOSED},
        exchange,
        intake::Context,
        reading, Change, CloneIds, LedgerCopy,
    },
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The adapters of one store.
pub struct Ports {
    pub local: Box<dyn LocalStorage>,
    pub lock: Box<dyn Lock>,
    pub clock: Box<dyn Clock>,
    pub random: Box<dyn Randomness>,
}

struct Writing {
    name: String,
    masker: Box<dyn Masker>,
}

pub struct Store {
    pub(crate) ports: Ports,
    pub(crate) declarations: Declarations,
    rules: Vec<Box<dyn FoldRule>>,
    writing: Option<Writing>,
}

/// One ledger of an opened store: the [`Ledger`] port a component is handed.
pub struct OpenLedger<'a> {
    store: &'a mut Store,
    id: LedgerId,
}

/// What [`Store::receive`] did with the events it was given.
#[derive(Debug, Default)]
pub struct Accepted {
    pub stored: usize,
    /// Events whose number is held by another hash. They are kept beside their ledger.
    pub set_aside: Vec<Envelope>,
    /// What this clone wrote while taking them in (the statement that closes a clone id and the events written
    /// again): other clones have not got it yet.
    pub written: Vec<Envelope>,
    /// Events of other writers taken in now, for handing on.
    pub added: Vec<Envelope>,
    /// What was not taken and why. Nothing of it stops the rest.
    pub refused: Vec<String>,
}

impl Accepted {
    pub(crate) fn add(&mut self, taken: Accepted) {
        self.stored += taken.stored;
        self.set_aside.extend(taken.set_aside);
        self.written.extend(taken.written);
        self.added.extend(taken.added);
    }
}

/// Whether an error is about the content of one ledger, so that the others are still served.
pub fn of_one_ledger(error: &Error) -> bool {
    matches!(
        error.code,
        ErrorCode::StoreIntegrity
            | ErrorCode::StoreSeqConflict
            | ErrorCode::StoreSeqRecoveryConflict
    )
}

/// Writes of one commit that the order has to see before they are on disk.
#[derive(Default)]
struct Pending<'a> {
    add: &'a [Envelope],
    remove: &'a [(String, u64)],
    set_aside: &'a [Envelope],
    floor: Option<&'a Floor>,
}

impl Pending<'_> {
    fn removes(&self, writer: &str, seq: u64) -> bool {
        self.remove.iter().any(|(w, n)| *n == seq && w == writer)
    }
}

/// The note that keeps the ids this clone wrote under before: closed, or left behind by a rebuild.
pub const FORMER_IDS: &str = "former-clone-ids";
/// The note that keeps the ids some closing held here names: they are no clone any more.
pub const CLOSED_IDS: &str = "closed-clone-ids";

/// How far one consumer of a ledger has read: by writer, every number up to `upto` and the ones in `above`.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Consumed {
    upto: u64,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    above: BTreeSet<u64>,
}

impl Consumed {
    fn has(&self, seq: u64) -> bool {
        seq <= self.upto || self.above.contains(&seq)
    }
    fn add(&mut self, seq: u64) {
        if seq > self.upto {
            self.above.insert(seq);
        }
        while self.above.remove(&(self.upto + 1)) {
            self.upto += 1;
        }
    }
}

/// One ledger a lost writer was declared in, and the last number the declaration waives there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Declared {
    pub ledger: LedgerId,
    pub writer: String,
    pub highest: u64,
}

/// The rows of one fold with the changes of this write on top.
struct Overlay<'a> {
    local: &'a dyn LocalStorage,
    ledger: &'a LedgerId,
    fold: &'a str,
    reset: bool,
    changed: BTreeMap<String, Option<Row>>,
}

impl Rows for Overlay<'_> {
    fn get(&mut self, key: &str) -> Result<Option<Row>, Error> {
        match self.changed.get(key) {
            Some(row) => Ok(row.clone()),
            None if self.reset => Ok(None),
            None => self.local.row(self.ledger, self.fold, key),
        }
    }
    fn put(&mut self, row: Row) {
        self.changed.insert(row.key.clone(), Some(row));
    }
    fn remove(&mut self, key: &str) {
        self.changed.insert(key.to_owned(), None);
    }
}

impl Overlay<'_> {
    fn into_change(self, rule_version: u32, covers: Positions) -> StateChange {
        let mut put = Vec::new();
        let mut remove = Vec::new();
        for (key, row) in self.changed {
            match row {
                Some(row) => put.push(row),
                None => remove.push(key),
            }
        }
        StateChange {
            ledger: self.ledger.clone(),
            fold: self.fold.to_owned(),
            rule_version,
            covers,
            reset: self.reset,
            put,
            remove,
        }
    }
}

fn applied_note(ledger: &LedgerId) -> String {
    format!("applied:{ledger}")
}

/// Set while events of a ledger are held back because something they were written after is not here.
fn waiting_note(ledger: &LedgerId) -> String {
    format!("waiting:{ledger}")
}

/// The stamp of what the rules of exchange last ran to the end over; see `Store::settled_stamp`.
fn settled_note(ledger: &LedgerId) -> String {
    format!("settled:{ledger}")
}

fn is_waiting(ordered: &Ordered) -> bool {
    !ordered.deferred.is_empty() || !ordered.missing.is_empty()
}

fn consumer_note(name: &str, ledger: &LedgerId) -> String {
    format!("consumer:{name}:{ledger}")
}

fn at(positions: &Positions, writer: &str) -> u64 {
    positions.get(writer).copied().unwrap_or(0)
}

/// `covered` raised to the highest number of each writer among `events`.
fn raise<'a>(mut covered: Positions, events: impl IntoIterator<Item = &'a Envelope>) -> Positions {
    for event in events {
        let high = covered.entry(stream_key(event)).or_default();
        *high = (*high).max(event.seq);
    }
    covered
}

impl Store {
    pub fn open_for_reading(
        ports: Ports,
        declarations: Declarations,
        rules: Vec<Box<dyn FoldRule>>,
    ) -> Result<Self, Error> {
        for rule in &rules {
            let declared = declarations.fold(rule.ledger(), rule.name());
            if declared.is_none_or(|fold| fold.rule_version != rule.rule_version()) {
                return Err(invalid(format!(
                    "fold {} of {} differs from its declaration",
                    rule.name(),
                    rule.ledger()
                )));
            }
        }
        Ok(Self {
            ports,
            declarations,
            rules,
            writing: None,
        })
    }

    /// Opening for writing takes the masker: no writer can leave it out. `writer` is the name events carry in `src`.
    /// The declarations this program names are recorded in the store.
    pub fn open_for_writing(
        ports: Ports,
        declarations: Declarations,
        rules: Vec<Box<dyn FoldRule>>,
        writer: &str,
        masker: Box<dyn Masker>,
    ) -> Result<Self, Error> {
        if writer.is_empty() {
            return Err(invalid("a writer has a name"));
        }
        let mut store = Self::open_for_reading(ports, declarations, rules)?;
        store.writing = Some(Writing {
            name: writer.to_owned(),
            masker,
        });
        store.record_declarations()?;
        Ok(store)
    }

    fn record_declarations(&mut self) -> Result<(), Error> {
        let _guard = self.ports.lock.acquire()?;
        let mut declarations = Vec::new();
        for ledger in self.declarations.to_record() {
            let recorded = self.ports.local.policy(ledger)?;
            let policy = self.declarations.policy(ledger, recorded);
            if recorded != Some(policy) {
                declarations.push((ledger.clone(), policy));
            }
        }
        if declarations.is_empty() {
            return Ok(());
        }
        self.ports.local.commit(Group {
            declarations,
            ..Group::default()
        })
    }

    /// An open ledger; only a `project` ledger can be opened.
    pub fn ledger(&mut self, id: &LedgerId) -> Result<OpenLedger<'_>, Error> {
        if !id.is_project() {
            return Err(invalid("the store keeps no branch or local ledger"));
        }
        Ok(OpenLedger {
            store: self,
            id: id.clone(),
        })
    }

    pub fn clone_id(&self) -> Result<Option<String>, Error> {
        self.ports.local.clone_id()
    }

    pub fn policy(&self, ledger: &LedgerId) -> Result<LedgerPolicy, Error> {
        Ok(self
            .declarations
            .policy(ledger, self.ports.local.policy(ledger)?))
    }

    /// The numbers held without a gap, over every ledger.
    pub fn held(&self) -> Result<Positions, Error> {
        let mut held = Positions::new();
        for ledger in self.ports.local.ledgers()? {
            held.extend(self.ports.local.held(&ledger)?);
        }
        Ok(held)
    }

    /// The events a peer holding `theirs` lacks. A this-machine-only ledger gives none.
    pub fn outgoing(&self, theirs: &Positions) -> Result<Vec<Envelope>, Error> {
        let mut events = Vec::new();
        for ledger in self.ports.local.ledgers()? {
            if self.policy(&ledger)?.sync != Reach::Peers {
                continue;
            }
            for (writer, high) in self.ports.local.held(&ledger)? {
                if high > at(theirs, &writer) {
                    events.extend(self.ports.local.events_from(
                        &writer,
                        at(theirs, &writer) + 1,
                        usize::MAX,
                    )?);
                }
            }
        }
        Ok(events)
    }

    /// What a durable place holding `there` lacks of the ledgers that have one.
    pub fn due_for_durable(&self, there: &Positions) -> Result<Vec<Batch>, Error> {
        let mut batches = Vec::new();
        for ledger in self.ports.local.ledgers()? {
            // What is below a floor is gone, so no run of events can continue what the place holds.
            if self.policy(&ledger)?.durable != Durable::Git
                || self.ports.local.floor(&ledger)?.is_some()
            {
                continue;
            }
            let held = self.ports.local.held(&ledger)?;
            for (writer, high) in &held {
                if *high > at(there, writer) {
                    let mut events =
                        self.ports
                            .local
                            .events_from(writer, at(there, writer) + 1, usize::MAX)?;
                    // `high` is the last number held without a gap; what lies above one waits for it.
                    events.retain(|event| event.seq <= *high);
                    batches.push(Batch {
                        writer: writer.clone(),
                        events,
                    });
                }
            }
            self.due_past_lost(&ledger, &held, there, &mut batches)?;
        }
        Ok(batches)
    }

    /// What a writer declared lost left above the numbers nobody has: the run goes on over them, in one batch.
    fn due_past_lost(
        &self,
        ledger: &LedgerId,
        held: &Positions,
        there: &Positions,
        batches: &mut Vec<Batch>,
    ) -> Result<(), Error> {
        let statements = self.ports.local.statements(ledger)?;
        let closings = self.closings_of(ledger, &statements, None, &[])?;
        let lost: BTreeSet<&str> = closings
            .declared_lost()
            .map(|l| l.writer.as_str())
            .collect();
        if lost.is_empty() {
            return Ok(());
        }
        let events = self.ports.local.events_above(ledger, there)?;
        for writer in lost {
            let mut above: Vec<&Envelope> = events
                .iter()
                .filter(|e| stream_key(e) == writer && e.seq > at(there, writer))
                .collect();
            above.sort_by_key(|e| e.seq);
            let mut next = at(there, writer).max(at(held, writer)) + 1;
            // What is in order from the start is in the batch already.
            let mut run = Vec::new();
            let start = next;
            for event in above.into_iter().filter(|e| e.seq >= start) {
                if (next..event.seq).any(|number| !closings.waives(writer, number)) {
                    break;
                }
                next = event.seq + 1;
                run.push(event.clone());
            }
            if run.is_empty() {
                continue;
            }
            match batches.iter_mut().find(|b| b.writer == writer) {
                Some(batch) => batch.events.extend(run),
                None => batches.push(Batch {
                    writer: writer.to_owned(),
                    events: run,
                }),
            }
        }
        Ok(())
    }

    /// Every declaration of a lost writer this clone holds, by ledger.
    pub fn declared_lost(&self) -> Result<Vec<(LedgerId, Lost)>, Error> {
        let mut declared = Vec::new();
        for ledger in self.ports.local.ledgers()? {
            let statements = self.ports.local.statements(&ledger)?;
            let floor = self.ports.local.floor(&ledger)?;
            let closings = self.closings_of(&ledger, &statements, floor.as_ref(), &[])?;
            declared.extend(
                closings
                    .declared_lost()
                    .map(|lost| (ledger.clone(), lost.clone())),
            );
        }
        Ok(declared)
    }

    /// The ledgers that have a durable place again after they were pruned here: their events cannot go back to it.
    pub fn pruned_off_durable(&self) -> Result<Vec<LedgerId>, Error> {
        let mut pruned = Vec::new();
        for ledger in self.ports.local.ledgers()? {
            if self.policy(&ledger)?.durable == Durable::Git
                && self.ports.local.floor(&ledger)?.is_some()
            {
                pruned.push(ledger);
            }
        }
        Ok(pruned)
    }

    /// The merge rules of `ledger`, and whether every fold of it has one.
    pub(crate) fn merge_rules(&self, ledger: &LedgerId) -> (Vec<&dyn MergeRule>, bool) {
        let folds: Vec<&dyn FoldRule> = self
            .rules
            .iter()
            .map(AsRef::as_ref)
            .filter(|rule| rule.ledger() == ledger)
            .collect();
        let merging: Vec<&dyn MergeRule> = folds.iter().filter_map(|r| r.mergeable()).collect();
        let all = merging.len() == folds.len();
        (merging, all)
    }

    /// Replaces the events of `ledger` written before `older_than` (a timestamp) with a floor: the state they leave,
    /// and the number and hash of each. A ledger with a durable place, one kept for ever and one with a fold that
    /// does not merge are left alone, and a consumer keeps what it has not taken. The number of events removed.
    ///
    /// A `git-window` ledger is pruned too, although its recorded policy keeps it for ever: only what the last
    /// [`Store::window_pass`] saw on the far side goes, and only while every declared fold has a merge rule here.
    pub fn prune(&mut self, ledger: &LedgerId, older_than: &str) -> Result<usize, Error> {
        let window = self.declarations.window(ledger).is_some();
        let policy = self.policy(ledger)?;
        if !window && (!matches!(policy.keep, Keep::Days(_)) || policy.durable != Durable::None) {
            return Ok(0);
        }
        if window && self.window_rules(ledger).is_none() {
            return Ok(0);
        }
        let _guard = self.ports.lock.acquire()?;
        let copy = self.copy_of(ledger)?;
        let (rules, all) = self.merge_rules(ledger);
        if !all {
            return Ok(0);
        }
        // Each writer's numbers ascend: the run stops at its first event that is young enough to keep.
        let mut upto = Positions::new();
        let mut young: BTreeSet<&str> = BTreeSet::new();
        for ((writer, seq), event) in &copy.events {
            if event.ts.as_str() >= older_than {
                young.insert(writer);
            }
            if !young.contains(writer.as_str()) {
                upto.insert(writer.clone(), *seq);
            }
        }
        for (name, note) in self.ports.local.notes("consumer:")? {
            if !name.ends_with(&format!(":{ledger}")) {
                continue;
            }
            let taken: BTreeMap<String, Consumed> =
                serde_json::from_value(note).map_err(|e| invalid(e.to_string()))?;
            for (writer, limit) in &mut upto {
                *limit = (*limit).min(taken.get(writer).map_or(0, |c| c.upto));
            }
        }
        if window {
            let published = self.window_published(ledger)?;
            for (writer, limit) in &mut upto {
                *limit = (*limit).min(at(&published, writer));
            }
        }
        let mut floor = floor::place(&copy, ledger, &upto, &rules)?;
        if window {
            floor.drop_hashes();
        }
        let removed = copy
            .events
            .keys()
            .filter(|(writer, seq)| floor.covers.get(writer).is_some_and(|high| seq <= high))
            .count();
        if removed > 0 {
            self.ports.local.commit(Group {
                floor: Some(floor),
                ..Group::default()
            })?;
        }
        Ok(removed)
    }

    /// Declares that what is missing of the clone `lost` from number `from` on will never come, in every ledger that
    /// lacks some of it: what waits for those numbers is applied. An original that turns up later is still taken.
    pub fn declare_lost(
        &mut self,
        lost: &str,
        from: u64,
        reason: &str,
    ) -> Result<Vec<Declared>, Error> {
        let writing = self.writing()?;
        let src = writing.name.clone();
        // The reason is free text somebody typed.
        let reason = match mask_value(&reason.into(), writing.masker.as_ref()) {
            serde_json::Value::String(masked) => masked,
            other => other.to_string(),
        };
        if from == 0 || reason.trim().is_empty() {
            return Err(invalid("a number from 1 on and a reason are required"));
        }
        let _guard = self.ports.lock.acquire()?;
        let held_id = self.ports.local.clone_id()?;
        if held_id.as_deref() == Some(lost) {
            return Err(invalid("a clone cannot declare its own id lost"));
        }
        let (own_clone, mut minted) = match held_id {
            Some(id) => (id, None),
            None => {
                let id = self.mint_clone_id()?;
                (id.clone(), Some(id))
            }
        };
        let ts = self.ports.clock.timestamp();
        let mut declared = Vec::new();
        for ledger in self.ports.local.ledgers()? {
            let writer = writer_key(lost, ledger.as_str());
            let copy = self.copy_of(&ledger)?;
            let waited = self.order_of(&ledger, &Pending::default())?.missing;
            let highest = waited
                .iter()
                .filter(|(w, _)| *w == writer)
                .map(|(_, number)| *number)
                .chain([copy.highest(&writer)])
                .max()
                .unwrap_or(0);
            let closings = Closings::of(&copy);
            let lacking = (from..=highest).any(|number| {
                !copy.events.contains_key(&(writer.clone(), number))
                    && number > copy.covered(&writer)
                    && !closings.waives(&writer, number)
            });
            if !lacking {
                continue;
            }
            let own = writer_key(&own_clone, ledger.as_str());
            let statement = Lost {
                writer: writer.clone(),
                from,
                highest,
                reason: reason.clone(),
            };
            let mut event = Envelope {
                v: 4,
                event_type: WRITER_LOST.into(),
                scope: Scope::Project,
                origin: own_clone.clone(),
                stream: ledger.as_str().into(),
                seq: copy.highest(&own) + 1,
                seen: BTreeMap::new(),
                ts: ts.clone(),
                src: src.clone(),
                schema_version: 1,
                payload: serde_json::to_value(&statement).map_err(|e| invalid(e.to_string()))?,
                h: String::new(),
            };
            event.h = event.compute_hash()?;
            let change = Change {
                events: vec![event],
                ..Change::default()
            };
            let group = self.taken_group(&ledger, change, minted.take(), None)?;
            self.ports.local.commit(group)?;
            declared.push(Declared {
                ledger,
                writer,
                highest,
            });
        }
        if declared.is_empty() {
            return Err(invalid(format!(
                "nothing of {lost} from number {from} on is missing here"
            )));
        }
        let mut refused = Vec::new();
        if let Some(group) = self.unblocked(&mut refused)? {
            self.ports.local.commit(group)?;
        }
        Ok(declared)
    }

    /// The highest number held without a gap once `extra` is written too.
    fn held_with(&self, ledger: &LedgerId, extra: &[Envelope]) -> Result<Positions, Error> {
        let mut held = self.ports.local.held(ledger)?;
        let new: BTreeSet<(String, u64)> = extra
            .iter()
            .filter(|e| e.stream == ledger.as_str())
            .map(|e| (stream_key(e), e.seq))
            .collect();
        let writers: BTreeSet<&String> = new.iter().map(|(writer, _)| writer).collect();
        for writer in writers {
            let mut high = at(&held, writer);
            while new.contains(&(writer.clone(), high + 1))
                || !self
                    .ports
                    .local
                    .events_from(writer, high + 1, 1)?
                    .is_empty()
            {
                high += 1;
            }
            if high > 0 {
                held.insert(writer.clone(), high);
            }
        }
        Ok(held)
    }

    /// The order of a ledger's events, with `pending` as if written. What another ledger holds counts as covered.
    fn order_of(&self, ledger: &LedgerId, pending: &Pending<'_>) -> Result<Ordered, Error> {
        let floor = match pending.floor.filter(|floor| &floor.ledger == ledger) {
            Some(floor) => Some(floor.clone()),
            None => self.ports.local.floor(ledger)?,
        };
        let mut base = floor
            .as_ref()
            .map(|floor| floor.covers.clone())
            .unwrap_or_default();
        let mut others: BTreeSet<LedgerId> = self.ports.local.ledgers()?.into_iter().collect();
        for event in pending.add {
            others.insert(LedgerId::parse(&event.stream)?);
        }
        others.remove(ledger);
        for other in others {
            base.extend(self.held_with(&other, pending.add)?);
        }
        let mut events = self.ports.local.events(ledger)?;
        events.retain(|e| !pending.removes(&stream_key(e), e.seq));
        events.extend(
            pending
                .add
                .iter()
                .filter(|e| e.stream == ledger.as_str())
                .cloned(),
        );
        let closings = self.closings_of(ledger, &events, floor.as_ref(), pending.set_aside)?;
        if !closings.is_empty() {
            let copy = self.copy_with(ledger, events, floor, pending.set_aside)?;
            return reading::order_above(reading::live(&copy, &closings), &closings, base);
        }
        // A stored event was validated before it was stored; hashing each one again on every read costs more than
        // the read itself. What is about to be stored is validated here.
        let added: BTreeSet<&str> = pending.add.iter().map(|e| e.h.as_str()).collect();
        let events = dedupe(events, &base, |e| !added.contains(e.h.as_str()))?;
        let blocks = singles(events.len());
        Ok(sort_blocks(&events, &blocks, &base)?.take(events))
    }

    /// The closings this copy of a ledger knows of; nearly always none.
    fn closings_of(
        &self,
        ledger: &LedgerId,
        events: &[Envelope],
        floor: Option<&Floor>,
        more: &[Envelope],
    ) -> Result<Closings, Error> {
        let mut closings = Closings::default();
        for event in events
            .iter()
            .chain(&self.ports.local.set_aside(ledger)?)
            .chain(more.iter().filter(|e| e.stream == ledger.as_str()))
        {
            closings.add_event(event);
        }
        if let Some(floor) = floor {
            closings.add_floor(floor);
        }
        Ok(closings)
    }

    fn copy_with(
        &self,
        ledger: &LedgerId,
        events: Vec<Envelope>,
        floor: Option<Floor>,
        more_aside: &[Envelope],
    ) -> Result<LedgerCopy, Error> {
        Ok(LedgerCopy {
            floor,
            events: events
                .into_iter()
                .map(|e| ((stream_key(&e), e.seq), e))
                .collect(),
            set_aside: self
                .ports
                .local
                .set_aside(ledger)?
                .into_iter()
                .chain(
                    more_aside
                        .iter()
                        .filter(|e| e.stream == ledger.as_str())
                        .cloned(),
                )
                .map(|e| (e.h.clone(), e))
                .collect(),
        })
    }

    /// This clone's copy of one ledger, as the rules of exchange take it.
    pub(crate) fn copy_of(&self, ledger: &LedgerId) -> Result<LedgerCopy, Error> {
        self.copy_with(
            ledger,
            self.ports.local.events(ledger)?,
            self.ports.local.floor(ledger)?,
            &[],
        )
    }

    /// The events of `ordered` above `after` as components are given them: the store's own left out, and one written
    /// again shown once, as it was first.
    fn shown(
        &self,
        ledger: &LedgerId,
        ordered: Vec<Envelope>,
        after: &Positions,
    ) -> Result<Vec<Envelope>, Error> {
        let closings = self.closings_of(
            ledger,
            &ordered,
            self.ports.local.floor(ledger)?.as_ref(),
            &[],
        )?;
        let above = |e: &Envelope| e.seq > at(after, &stream_key(e));
        if closings.is_empty() {
            return Ok(ordered.into_iter().filter(above).collect());
        }
        let mut seen = BTreeSet::new();
        Ok(ordered
            .iter()
            .filter(|e| !is_statement(&e.event_type))
            .filter_map(|event| {
                let first = closings.original_of(event);
                (seen.insert(first.hash) && above(event))
                    .then(|| reading::counted([event], &closings).remove(0))
            })
            .collect())
    }

    /// The numbers of a ledger as this clone says them to another; `None` for a ledger that does not travel.
    pub fn numbers(&self, ledger: &LedgerId) -> Result<Option<Message>, Error> {
        if self.policy(ledger)?.sync != Reach::Peers {
            return Ok(None);
        }
        Ok(Some(exchange::numbers(&self.copy_of(ledger)?)))
    }

    /// The ledgers that travel to other clones.
    pub fn travelling(&self) -> Result<Vec<LedgerId>, Error> {
        let mut ledgers = self.ports.local.ledgers()?;
        ledgers.retain(|ledger| {
            self.policy(ledger)
                .is_ok_and(|policy| policy.sync == Reach::Peers)
        });
        Ok(ledgers)
    }

    /// What to send back for another clone's numbers or request. Nothing is written.
    pub fn answer(&self, ledger: &LedgerId, message: &Message) -> Result<Vec<Message>, Error> {
        if !ledger.is_project() || self.policy(ledger)?.sync != Reach::Peers {
            return Ok(Vec::new());
        }
        Ok(exchange::answer(&self.copy_of(ledger)?, message))
    }

    /// The events of `ledger` the consumer `name` has not said it took, whatever order they arrived in. For a
    /// consumer of a mergeable ledger: nothing waits for a gap.
    pub fn untaken(&self, name: &str, ledger: &LedgerId) -> Result<Vec<Envelope>, Error> {
        let consumed = self.consumed(name, ledger)?;
        let events = self.ports.local.events(ledger)?;
        let mut events = self.shown(ledger, events, &Positions::new())?;
        events.retain(|e| !consumed.get(&stream_key(e)).is_some_and(|c| c.has(e.seq)));
        events.sort_by_key(|e| (stream_key(e), e.seq));
        Ok(events)
    }

    /// Whether the consumer `name` ever took anything of `ledger`.
    pub fn has_taken(&self, name: &str, ledger: &LedgerId) -> Result<bool, Error> {
        Ok(self
            .ports
            .local
            .note(&consumer_note(name, ledger))?
            .is_some())
    }

    fn consumed(&self, name: &str, ledger: &LedgerId) -> Result<BTreeMap<String, Consumed>, Error> {
        self.ports
            .local
            .note(&consumer_note(name, ledger))?
            .map_or_else(
                || Ok(BTreeMap::new()),
                |note| serde_json::from_value(note).map_err(|e| invalid(e.to_string())),
            )
    }

    /// Records that `name` took `events`; it is not given them again. Called once their effect is on disk.
    pub fn take(
        &mut self,
        name: &str,
        ledger: &LedgerId,
        events: &[Envelope],
    ) -> Result<(), Error> {
        self.writing()?;
        let _guard = self.ports.lock.acquire()?;
        let mut consumed = self.consumed(name, ledger)?;
        for event in events {
            consumed
                .entry(stream_key(event))
                .or_default()
                .add(event.seq);
        }
        let note = serde_json::to_value(&consumed).map_err(|e| invalid(e.to_string()))?;
        self.ports.local.commit(Group {
            notes: vec![(consumer_note(name, ledger), Some(note))],
            ..Group::default()
        })
    }

    fn floor_covers(&self, ledger: &LedgerId) -> Result<Positions, Error> {
        Ok(self
            .ports
            .local
            .floor(ledger)?
            .map(|floor| floor.covers)
            .unwrap_or_default())
    }

    /// The positions whose events are in order, which is what kept state has to cover.
    fn applied(&self, ledger: &LedgerId) -> Result<Positions, Error> {
        Ok(self.applied_and_waiting(ledger)?.0)
    }

    /// [`Self::applied`], and whether events are held back above it.
    fn applied_and_waiting(&self, ledger: &LedgerId) -> Result<(Positions, bool), Error> {
        match self.ports.local.note(&applied_note(ledger))? {
            Some(note) => Ok((
                serde_json::from_value(note).map_err(|e| invalid(e.to_string()))?,
                self.ports.local.note(&waiting_note(ledger))?.is_some(),
            )),
            None => {
                let ordered = self.order_of(ledger, &Pending::default())?;
                let waiting = is_waiting(&ordered);
                Ok((raise(self.floor_covers(ledger)?, &ordered.events), waiting))
            }
        }
    }

    /// The state of `rule` after this write: `new` applied on top of the kept rows when they are exactly at `before`,
    /// else everything folded again from the floor. `None` when a newer rule wrote the kept rows.
    fn folded<'a>(
        &'a self,
        rule: &'a dyn FoldRule,
        increment: Option<(&Positions, &[Envelope])>,
        pending: &Pending<'_>,
    ) -> Result<Option<Overlay<'a>>, Error> {
        let ledger = rule.ledger();
        let kept = self.ports.local.kept(ledger, rule.name())?;
        if matches!(&kept, Kept::Present { rule_version, .. } if *rule_version > rule.rule_version())
        {
            return Ok(None);
        }
        let mut overlay = Overlay {
            local: self.ports.local.as_ref(),
            ledger,
            fold: rule.name(),
            reset: false,
            changed: BTreeMap::new(),
        };
        if let (
            Some((before, new)),
            Kept::Present {
                rule_version,
                covers,
            },
        ) = (increment, &kept)
        {
            if *rule_version == rule.rule_version() && covers == before {
                for event in new {
                    rule.apply(&mut overlay, event)?;
                }
                return Ok(Some(overlay));
            }
        }
        overlay.reset = true;
        let floor = match pending.floor.filter(|floor| &floor.ledger == ledger) {
            Some(floor) => Some(floor.clone()),
            None => self.ports.local.floor(ledger)?,
        };
        if let Some(floor) = floor.clone() {
            match floor.states.into_iter().find(|s| s.fold == rule.name()) {
                Some(state) => {
                    let rows = if state.rule_version == rule.rule_version() {
                        Some(state.rows)
                    } else {
                        rule.mergeable()
                            .and_then(|m| m.convert(state.rule_version, &state.rows))
                    };
                    let Some(rows) = rows else {
                        return Ok(None);
                    };
                    for row in rows {
                        overlay.put(row);
                    }
                }
                None => return Ok(None),
            }
        }
        let ordered = self.order_of(ledger, pending)?.events;
        let closings = self.closings_of(ledger, &ordered, floor.as_ref(), pending.set_aside)?;
        let counted = if closings.is_empty() {
            ordered
        } else {
            reading::counted(&ordered, &closings)
        };
        for event in &counted {
            rule.apply(&mut overlay, event)?;
        }
        Ok(Some(overlay))
    }

    fn state_changes(
        &self,
        ledger: &LedgerId,
        increment: Option<(&Positions, &[Envelope])>,
        pending: &Pending<'_>,
        covers: &Positions,
    ) -> Result<Vec<StateChange>, Error> {
        let mut changes = Vec::new();
        for rule in self.rules.iter().filter(|rule| rule.ledger() == ledger) {
            if let Some(overlay) = self.folded(rule.as_ref(), increment, pending)? {
                changes.push(overlay.into_change(rule.rule_version(), covers.clone()));
            }
        }
        Ok(changes)
    }

    fn writing(&self) -> Result<&Writing, Error> {
        self.writing
            .as_ref()
            .ok_or_else(|| invalid("the store was opened for reading"))
    }

    fn mint_clone_id(&self) -> Result<String, Error> {
        let mut bytes = [0u8; 16];
        self.ports.random.fill(&mut bytes)?;
        Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    /// The one path of an own write. `check` runs under the lock and decides what is written.
    fn write(
        &mut self,
        ledger: &LedgerId,
        read_to: Option<&Positions>,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        self.writing()?;
        let _guard = self.ports.lock.acquire()?;
        let applied = self.applied(ledger)?;
        let newer = match read_to {
            // Nothing arrived since the read: no event is loaded under the lock. Positions of other ledgers, which
            // `read_to` may name too, are not this write's to check.
            Some(read_to)
                if !applied
                    .iter()
                    .all(|(writer, high)| read_to.get(writer) == Some(high)) =>
            {
                let events = self.order_of(ledger, &Pending::default())?.events;
                self.shown(ledger, events, read_to)?
            }
            _ => Vec::new(),
        };
        let inputs = match check(&newer)? {
            Decision::Write(inputs) => inputs,
            Decision::Changed(why) => return Ok(Written::Changed(why)),
        };
        if inputs.is_empty() {
            return Err(invalid("nonempty batch required"));
        }
        let writing = self.writing()?;
        // The payload that is checked is the one that is hashed and stored: masking can lengthen a string.
        let mut payloads = Vec::with_capacity(inputs.len());
        for input in &inputs {
            self.declarations
                .check_event(&input.event_type, input.schema_version)?;
            if !valid_timestamp(&input.ts) {
                return Err(invalid("invalid timestamp"));
            }
            let payload = mask_value(&input.payload, writing.masker.as_ref());
            line(&payload)?;
            payloads.push(payload);
        }
        let (clone, minted) = match self.ports.local.clone_id()? {
            Some(clone) => (clone, None),
            None => {
                let clone = self.mint_clone_id()?;
                (clone.clone(), Some(clone))
            }
        };
        let own = writer_key(&clone, ledger.as_str());
        let high = at(&self.ports.local.held(ledger)?, &own);
        if at(&applied, &own) != high {
            let waits: Vec<String> = self
                .order_of(ledger, &Pending::default())?
                .missing
                .iter()
                .map(|(writer, number)| format!("{writer} number {number}"))
                .collect();
            return Err(Error::new(
                ErrorCode::StoreSeqRecoveryConflict,
                format!(
                    "this clone's own events of {ledger} are held back above number {}, waiting for {}; \
                     nothing is written",
                    at(&applied, &own),
                    if waits.is_empty() {
                        "events of another writer".to_owned()
                    } else {
                        waits.join(", ")
                    }
                ),
            ));
        }
        high.checked_add(inputs.len() as u64)
            .filter(|last| *last <= MAX_SAFE_COUNTER)
            .ok_or_else(|| Error::new(ErrorCode::StoreSeqRecoveryConflict, "sequence exhausted"))?;
        let mut seen = applied.clone();
        seen.remove(&own);
        // A position in another ledger is named only when a durable place that takes this event can have it too. A
        // window ledger's events come and go with its window: it names no other ledger and none names it.
        let durable = self.policy(ledger)?.durable;
        let windowed = self.declarations.window(ledger).is_some();
        for (writer, number) in read_to.into_iter().flatten() {
            let Some(other) = ledger_of(writer).filter(|name| *name != ledger.as_str()) else {
                continue;
            };
            if !valid_seen_key(writer) {
                return Err(invalid("invalid cursor position"));
            }
            let other = LedgerId::parse(other)?;
            if windowed || self.declarations.window(&other).is_some() {
                continue;
            }
            if durable == Durable::None || self.policy(&other)?.durable == Durable::Git {
                let number = (*number).min(at(&self.ports.local.held(&other)?, writer));
                seen.insert(writer.clone(), number);
            }
        }
        seen.retain(|_, number| *number != 0);
        let mut events = Vec::with_capacity(inputs.len());
        for (index, (input, payload)) in inputs.iter().zip(payloads).enumerate() {
            let mut event = Envelope {
                v: 4,
                event_type: input.event_type.clone(),
                scope: Scope::Project,
                origin: clone.clone(),
                stream: ledger.as_str().into(),
                seq: high + 1 + index as u64,
                seen: seen.clone(),
                ts: input.ts.clone(),
                src: self.writing()?.name.clone(),
                schema_version: input.schema_version,
                payload,
                h: String::new(),
            };
            event.h = event.compute_hash()?;
            // Hand back the stored bytes: a payload map keeps the caller's key order when `preserve_order` is
            // unified into the build, and a fold of that order would differ from a later read of the same event.
            events.push(Envelope::parse(&event.canonical_line()?)?);
        }
        let covers = raise(applied.clone(), &events);
        let pending = Pending {
            add: &events,
            ..Pending::default()
        };
        let states = self.state_changes(ledger, Some((&applied, &events)), &pending, &covers)?;
        let ack = Ack {
            origin: clone,
            stream: ledger.as_str().into(),
            first_seq: high + 1,
            last_seq: high + events.len() as u64,
            h: events.iter().map(|e| e.h.clone()).collect(),
        };
        let note = serde_json::to_value(&covers).map_err(|e| invalid(e.to_string()))?;
        self.ports.local.commit(Group {
            clone_id: minted,
            events,
            states,
            notes: vec![(applied_note(ledger), Some(note))],
            ..Group::default()
        })?;
        Ok(Written::Appended(ack))
    }

    /// Writes events other clones wrote, whoever handed them over, with the state they change. Lost, repeated and
    /// reordered hand-overs are all harmless: a held event is ignored and one above a gap waits. What is done with
    /// each event is decided by the rules of [`crate::sync`].
    pub fn receive(&mut self, events: &[Envelope]) -> Result<Accepted, Error> {
        self.writing()?;
        let mut accepted = Accepted::default();
        let mut by_ledger: BTreeMap<LedgerId, Vec<Envelope>> = BTreeMap::new();
        for event in events {
            let ledger = match event
                .validate()
                .and_then(|()| LedgerId::parse(&event.stream))
            {
                Ok(ledger) => ledger,
                Err(error) => {
                    accepted.refused.push(format!(
                        "event {} of {} in {}: {error}",
                        event.seq, event.origin, event.stream
                    ));
                    continue;
                }
            };
            by_ledger.entry(ledger).or_default().push(event.clone());
        }
        let messages = by_ledger
            .into_iter()
            .map(|(ledger, events)| (ledger, Message::Events { events }))
            .collect();
        self.take_messages(messages, accepted)
    }

    /// Takes another clone's floor of a ledger.
    pub fn receive_floor(&mut self, floor: &Floor) -> Result<Accepted, Error> {
        self.writing()?;
        let message = Message::Floor {
            floor: Box::new(floor.clone()),
        };
        self.take_messages(vec![(floor.ledger.clone(), message)], Accepted::default())
    }

    /// Takes each ledger's message in and commits it on its own: a ledger that cannot take its own is noted in
    /// `refused` and the others go on. An error that is not about one ledger's content is returned.
    fn take_messages(
        &mut self,
        messages: Vec<(LedgerId, Message)>,
        mut accepted: Accepted,
    ) -> Result<Accepted, Error> {
        let _guard = self.ports.lock.acquire()?;
        for (ledger, message) in messages {
            let policy = self.policy(&ledger)?;
            if !ledger.is_project() || policy.sync != Reach::Peers {
                continue;
            }
            // A ledger with a durable place is never pruned here, and under a floor its events could not be kept
            // there any more: the floor of a clone that left that place is not taken.
            if matches!(message, Message::Floor { .. }) && policy.durable == Durable::Git {
                accepted.refused.push(format!(
                    "{ledger}: another clone's floor is not taken, because this clone keeps the ledger on git"
                ));
                continue;
            }
            let mut again = true;
            loop {
                let mut taken = Accepted::default();
                let done = match self.taking_in(&ledger, &message, &mut taken) {
                    Ok(Some(group)) => self.ports.local.commit(group),
                    Ok(None) => Ok(()),
                    Err(error) => Err(error),
                };
                match done {
                    Ok(()) => accepted.add(taken),
                    // Damaged kept state is folded from the events by the next try.
                    Err(error) if again && error.code == ErrorCode::StoreIntegrity => {
                        again = false;
                        continue;
                    }
                    Err(error) if of_one_ledger(&error) => {
                        accepted.refused.push(format!("{ledger}: {error}"));
                    }
                    Err(error) => return Err(error),
                }
                break;
            }
        }
        if let Some(group) = self.unblocked(&mut accepted.refused)? {
            self.ports.local.commit(group)?;
        }
        Ok(accepted)
    }

    pub(crate) fn ids_noted(&self, note: &str) -> Result<BTreeSet<String>, Error> {
        self.ports.local.note(note)?.map_or_else(
            || Ok(BTreeSet::new()),
            |note| serde_json::from_value(note).map_err(|e| invalid(e.to_string())),
        )
    }

    /// One message about one ledger: the change the rules give and the state it leads to, in one commit.
    fn taking_in(
        &self,
        ledger: &LedgerId,
        message: &Message,
        accepted: &mut Accepted,
    ) -> Result<Option<Group>, Error> {
        let mut ids = CloneIds {
            current: self.ports.local.clone_id()?,
            former: self.ids_noted(FORMER_IDS)?,
        };
        let former = ids.former.clone();
        let settled = self.settled_closings(ledger, &ids)?;
        if let (Some(closings), Message::Events { events }) = (&settled, message) {
            if let Some(new) = self.only_new(ledger, &ids, closings, events)? {
                if new.is_empty() {
                    return Ok(None);
                }
                if let Some(mut group) = self.advance(ledger, closings, &new)? {
                    accepted.stored += new.len();
                    accepted.added.extend(new.iter().cloned());
                    group.events = new;
                    return Ok(Some(group));
                }
            }
        }
        let mut copy = self.copy_of(ledger)?;
        let ts = self.ports.clock.timestamp();
        let src = self.writing()?.name.clone();
        let (rules, _) = self.merge_rules(ledger);
        let (change, _) = {
            let mut mint = || self.mint_clone_id();
            let mut context = Context {
                ledger,
                rules: &rules,
                ts: &ts,
                src: &src,
                mint: &mut mint,
            };
            exchange::receive(&mut context, &mut ids, &mut copy, message)?
        };
        let note = settled_note(ledger);
        let stamp = serde_json::Value::from(self.settled_stamp(ledger, &ids, &change)?);
        let stamped = self.ports.local.note(&note)?.as_ref() == Some(&stamp);
        if change.is_empty() && ids.former == former {
            // Nothing is written now, so the applied positions have to be those of a whole order already: what
            // another ledger withdrew can have left events here waiting that are still noted as applied.
            let stamp_now = !stamped
                && self.applied(ledger)?
                    == raise(
                        self.floor_covers(ledger)?,
                        &self.order_of(ledger, &Pending::default())?.events,
                    );
            return Ok(stamp_now.then(|| Group {
                notes: vec![(note, Some(stamp))],
                ..Group::default()
            }));
        }
        let own = ids.writer(ledger);
        let (written, added): (Vec<&Envelope>, Vec<&Envelope>) = change
            .events
            .iter()
            .partition(|e| own.as_ref() == Some(&stream_key(e)));
        accepted.stored += added.len();
        accepted.added.extend(added.into_iter().cloned());
        accepted.written.extend(written.into_iter().cloned());
        accepted.set_aside.extend(change.set_aside.iter().cloned());

        let former_changed = (ids.former != former).then_some(&ids.former);
        let current = change.new_clone_id.then(|| ids.current.clone()).flatten();
        let removes = !change.remove.is_empty();
        let mut group = self.taken_group(ledger, change, current, former_changed)?;
        // What is taken away can be what events of another ledger were written after: those are judged whole again.
        if removes {
            for other in self.ports.local.ledgers()? {
                if other != *ledger {
                    group.notes.push((settled_note(&other), None));
                }
            }
        }
        if !stamped {
            group.notes.push((note, Some(stamp)));
        }
        Ok(Some(group))
    }

    /// What the rules of exchange judge a copy by, besides its plain events: the ids of this clone, the statements
    /// of the store and the events set aside, as they are once `change` is written.
    fn settled_stamp(
        &self,
        ledger: &LedgerId,
        ids: &CloneIds,
        change: &Change,
    ) -> Result<String, Error> {
        let mut statements = self.ports.local.statements(ledger)?;
        statements.retain(|e| !change.remove.contains(&(stream_key(e), e.seq)));
        statements.extend(
            change
                .events
                .iter()
                .filter(|e| e.stream == ledger.as_str() && is_statement(&e.event_type))
                .cloned(),
        );
        let aside = self.ports.local.set_aside(ledger)?;
        let text = serde_json::to_string(&(
            &ids.current,
            &ids.former,
            statements.iter().map(|e| &e.h).collect::<BTreeSet<_>>(),
            aside
                .iter()
                .chain(&change.set_aside)
                .map(|e| &e.h)
                .collect::<BTreeSet<_>>(),
        ))
        .map_err(|e| invalid(e.to_string()))?;
        Ok(sha256(text.as_bytes()))
    }

    /// The closings of `ledger` when the rules of exchange have nothing left to do on the copy held here: they ran
    /// to the end over these ids, statements and set aside events. `None` asks for the whole copy to be judged.
    fn settled_closings(
        &self,
        ledger: &LedgerId,
        ids: &CloneIds,
    ) -> Result<Option<Closings>, Error> {
        if self.ports.local.floor(ledger)?.is_some() {
            return Ok(None);
        }
        let Some(noted) = self.ports.local.note(&settled_note(ledger))? else {
            return Ok(None);
        };
        if noted != self.settled_stamp(ledger, ids, &Change::default())? {
            return Ok(None);
        }
        let statements = self.ports.local.statements(ledger)?;
        self.closings_of(ledger, &statements, None, &[]).map(Some)
    }

    /// The events of `events` to hold, when each of the others changes nothing (held or set aside already exactly
    /// as given, or withdrawn and replaced) and each of these is a plain event at a free number that no rule of
    /// exchange reacts to. Each is looked up by its number. `None` when any of them may set something aside, close
    /// an id or withdraw, which only the whole copy can tell.
    fn only_new(
        &self,
        ledger: &LedgerId,
        ids: &CloneIds,
        closings: &Closings,
        events: &[Envelope],
    ) -> Result<Option<Vec<Envelope>>, Error> {
        let held = self.ports.local.held(ledger)?;
        let aside = self.ports.local.set_aside(ledger)?;
        let own = ids.writer(ledger);
        let mut new: BTreeMap<(String, u64), &Envelope> = BTreeMap::new();
        for event in events {
            event.validate()?;
            if event.stream != ledger.as_str() || aside.contains(event) {
                continue;
            }
            let writer = stream_key(event);
            let here = self.ports.local.events_from(&writer, event.seq, 1)?;
            if here.first() == Some(event) || self.replaced(closings, &held, &event.h)? {
                continue;
            }
            // A rewritten line that is not all here yet: more of it can retire what it replaces.
            let arriving = closings.rewritten_above(&writer, at(&held, &writer));
            if !here.is_empty()
                || is_statement(&event.event_type)
                || own.as_ref() == Some(&writer)
                || ids.former.contains(&event.origin)
                || closings.withdrawn(&event.h)
                || arriving
            {
                return Ok(None);
            }
            if let Some(other) = new.insert((writer, event.seq), event) {
                if other.h != event.h {
                    return Ok(None);
                }
            }
        }
        // In the order given, as the whole-copy path keeps them.
        Ok(Some(
            events
                .iter()
                .filter(|e| new.remove(&(stream_key(e), e.seq)).is_some())
                .cloned()
                .collect(),
        ))
    }

    /// Whether a withdrawn event is held in order at the place it was written again, so it is taken no more.
    fn replaced(&self, closings: &Closings, held: &Positions, hash: &str) -> Result<bool, Error> {
        for (writer, seq) in closings.places_of_withdrawn(hash) {
            if *seq <= at(held, writer) {
                let there = self.ports.local.events_from(writer, *seq, 1)?;
                if there.first().is_some_and(|event| event.h != hash) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// What `add` and the events waiting here change, judged from the positions already applied: only what lies
    /// above them is read. `None` when the kept state has to be folded again in another order than it was.
    fn advance(
        &self,
        ledger: &LedgerId,
        closings: &Closings,
        add: &[Envelope],
    ) -> Result<Option<Group>, Error> {
        let before = self.applied(ledger)?;
        // A late event under an applied position would not be seen as new by what follows.
        if !takes_on_top(closings, &before, add) {
            return Ok(None);
        }
        let mut events = self.ports.local.events_above(ledger, &before)?;
        events.extend_from_slice(add);
        let mut base = before.clone();
        let mut others: BTreeSet<LedgerId> = self.ports.local.ledgers()?.into_iter().collect();
        others.remove(ledger);
        for other in others {
            base.extend(self.held_with(&other, add)?);
        }
        let ordered = reading::order_above(events, closings, base)?;
        // A whole order also names what is missing before a waived run that lies under the applied positions.
        let waiting = is_waiting(&ordered) || self.gap_before_waived(closings)?;
        let fresh = ordered.events;
        if !takes_on_top(closings, &before, &fresh) {
            return Ok(None);
        }
        let covers = raise(before.clone(), &fresh);
        let mut group = Group::default();
        if covers != before {
            // An ordered state takes events on top only when every one of them sorts after all it has folded.
            if self.rules.iter().any(|rule| rule.ledger() == ledger)
                && self.policy(ledger)?.state != Shape::Mergeable
            {
                let latest = self.ports.local.latest_within(ledger, &before)?;
                let earlier = |e: &Envelope| {
                    latest.as_ref().is_some_and(|(ts, origin, seq)| {
                        (&e.ts, &e.origin, e.seq) <= (ts, origin, *seq)
                    })
                };
                if fresh.iter().any(earlier) {
                    return Ok(None);
                }
            }
            let pending = Pending {
                add,
                ..Pending::default()
            };
            group.states =
                self.state_changes(ledger, Some((&before, &fresh)), &pending, &covers)?;
            let note = serde_json::to_value(&covers).map_err(|e| invalid(e.to_string()))?;
            group.notes.push((applied_note(ledger), Some(note)));
        }
        if waiting != self.ports.local.note(&waiting_note(ledger))?.is_some() {
            group
                .notes
                .push((waiting_note(ledger), waiting.then(|| true.into())));
        }
        Ok(Some(group))
    }

    /// Whether a run of waived numbers that nobody holds follows a number that is neither held nor waived.
    fn gap_before_waived(&self, closings: &Closings) -> Result<bool, Error> {
        for (writer, from, to) in closings.waived_ranges() {
            if from > 1
                && from <= to
                && !closings.waives(writer, from - 1)
                && self
                    .ports
                    .local
                    .events_from(writer, from - 1, 1)?
                    .is_empty()
                && self.ports.local.events_from(writer, from, 1)?.is_empty()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// What a change of `ledger`'s events writes: the change, the state it leads to, and the notes that go with it.
    fn taken_group(
        &self,
        ledger: &LedgerId,
        change: Change,
        clone_id: Option<String>,
        former: Option<&BTreeSet<String>>,
    ) -> Result<Group, Error> {
        let pending = Pending {
            add: &change.events,
            remove: &change.remove,
            set_aside: &change.set_aside,
            floor: change.floor.as_ref(),
        };
        let before = self.applied(ledger)?;
        let ordered = self.order_of(ledger, &pending)?;
        let mut notes = Vec::new();
        let waiting = is_waiting(&ordered);
        if waiting != self.ports.local.note(&waiting_note(ledger))?.is_some() {
            notes.push((waiting_note(ledger), waiting.then(|| true.into())));
        }
        let ordered = ordered.events;
        let floor = change.floor.clone().or(self.ports.local.floor(ledger)?);
        let covered = floor
            .as_ref()
            .map(|floor| floor.covers.clone())
            .unwrap_or_default();
        let covers = raise(covered, &ordered);
        // Whatever takes events away, or changes which of them count, is folded again from the floor.
        let refold = !change.remove.is_empty()
            || change.floor.is_some()
            || !self
                .closings_of(ledger, &ordered, floor.as_ref(), &change.set_aside)?
                .is_empty();
        let mut states = Vec::new();
        if covers != before || refold {
            let fresh = |e: &&Envelope| e.seq > at(&before, &stream_key(e));
            let new: Vec<Envelope> = ordered.iter().filter(fresh).cloned().collect();
            // An ordered state can take the new events on top only when none of them sorts before a folded one.
            let at_the_end = ordered.iter().skip_while(|e| !fresh(e)).all(|e| fresh(&e));
            let increment = (!refold
                && keeps(&before, &covers)
                && (at_the_end || self.policy(ledger)?.state == Shape::Mergeable))
                .then_some((&before, new.as_slice()));
            states = self.state_changes(ledger, increment, &pending, &covers)?;
            let note = serde_json::to_value(&covers).map_err(|e| invalid(e.to_string()))?;
            notes.push((applied_note(ledger), Some(note)));
        }
        if let Some(former) = former {
            let note = serde_json::to_value(former).map_err(|e| invalid(e.to_string()))?;
            notes.push((FORMER_IDS.to_owned(), Some(note)));
        }
        let closed = self.ids_noted(CLOSED_IDS)?;
        let mut now_closed = closed.clone();
        now_closed.extend(change.events.iter().filter_map(closed_clone));
        if now_closed != closed {
            let note = serde_json::to_value(&now_closed).map_err(|e| invalid(e.to_string()))?;
            notes.push((CLOSED_IDS.to_owned(), Some(note)));
        }
        Ok(Group {
            clone_id,
            remove: change.remove,
            events: change.events,
            set_aside: change.set_aside,
            floor: change.floor,
            states,
            notes,
            ..Group::default()
        })
    }

    /// The ledgers that were waiting for something another one has now.
    fn unblocked(&self, refused: &mut Vec<String>) -> Result<Option<Group>, Error> {
        let mut group = Group::default();
        for ledger in self.ports.local.ledgers()? {
            match self.unblocked_one(&ledger, &mut group) {
                Ok(()) => (),
                Err(error) if of_one_ledger(&error) => refused.push(format!("{ledger}: {error}")),
                Err(error) => return Err(error),
            }
        }
        Ok((!group.states.is_empty() || !group.notes.is_empty()).then_some(group))
    }

    /// What `ledger` can apply now, added to `group` only when all of it was folded.
    fn unblocked_one(&self, ledger: &LedgerId, group: &mut Group) -> Result<(), Error> {
        let before = self.applied(ledger)?;
        let noted = self.ports.local.note(&waiting_note(ledger))?.is_some();
        if !noted && before == self.ports.local.held(ledger)? {
            return Ok(());
        }
        let ids = CloneIds {
            current: self.ports.local.clone_id()?,
            former: self.ids_noted(FORMER_IDS)?,
        };
        if let Some(closings) = self.settled_closings(ledger, &ids)? {
            if let Some(advanced) = self.advance(ledger, &closings, &[])? {
                group.states.extend(advanced.states);
                group.notes.extend(advanced.notes);
                return Ok(());
            }
        }
        let ordered = self.order_of(ledger, &Pending::default())?;
        let waiting = is_waiting(&ordered);
        let ordered = ordered.events;
        let covers = raise(self.floor_covers(ledger)?, &ordered);
        let mut states = Vec::new();
        let mut note = None;
        if covers != before {
            let fresh = |e: &&Envelope| e.seq > at(&before, &stream_key(e));
            let added: Vec<Envelope> = ordered.iter().filter(fresh).cloned().collect();
            let at_the_end = ordered.iter().skip_while(|e| !fresh(e)).all(|e| fresh(&e));
            let floor = self.ports.local.floor(ledger)?;
            let closings = self.closings_of(ledger, &ordered, floor.as_ref(), &[])?;
            let increment = ((at_the_end || self.policy(ledger)?.state == Shape::Mergeable)
                && keeps(&before, &covers)
                && takes_on_top(&closings, &before, &added))
            .then_some((&before, added.as_slice()));
            states = self.state_changes(ledger, increment, &Pending::default(), &covers)?;
            note = Some(serde_json::to_value(&covers).map_err(|e| invalid(e.to_string()))?);
        }
        group.states.extend(states);
        if waiting != noted {
            group
                .notes
                .push((waiting_note(ledger), waiting.then(|| true.into())));
        }
        if let Some(note) = note {
            group.notes.push((applied_note(ledger), Some(note)));
        }
        Ok(())
    }
}

/// Whether nothing applied up to `before` waits again at `covers`, which it does when what it was written after was
/// withdrawn from another ledger. Kept state that folded it cannot then be added to.
fn keeps(before: &Positions, covers: &Positions) -> bool {
    before
        .iter()
        .all(|(writer, high)| at(covers, writer) >= *high)
}

/// Whether kept state can take `events` as they are on top of what is applied up to `before`: a fold of the whole
/// ledger would give them as they are, after everything it has folded. An event under an applied position or at a
/// waived number, a statement of the store, a withdrawn event and one written again are not such events.
fn takes_on_top(closings: &Closings, before: &Positions, events: &[Envelope]) -> bool {
    events.iter().all(|event| {
        let writer = stream_key(event);
        !is_statement(&event.event_type)
            && event.seq > at(before, &writer)
            && !closings.waives(&writer, event.seq)
            && !closings.withdrawn(&event.h)
            && closings.original(&writer, event.seq).is_none()
    })
}

/// The clone id a closing event closes.
fn closed_clone(event: &Envelope) -> Option<String> {
    if event.event_type != WRITER_CLOSED {
        return None;
    }
    let closing: Closing = serde_json::from_value(event.payload.clone()).ok()?;
    Some(closing.closes.split_once(':')?.0.to_owned())
}

impl OpenLedger<'_> {
    fn check_fields(&self, fold: &str, query: &Query) -> Result<(), Error> {
        let declared = self
            .store
            .declarations
            .fold(&self.id, fold)
            .map(|f| &f.fields);
        for name in query.field_names() {
            if !declared.is_some_and(|fields| fields.iter().any(|f| f.name == name)) {
                return Err(invalid(format!(
                    "field {name} of fold {fold} is not declared"
                )));
            }
        }
        Ok(())
    }

    /// Brings the kept rows of `fold` up to date when that is possible. A reading store that would have to write
    /// gets the rows folded in memory instead.
    fn refresh(&mut self, fold: &str) -> Result<Freshness, Error> {
        let store = &mut *self.store;
        let (applied, waiting) = store.applied_and_waiting(&self.id)?;
        let kept = store.ports.local.kept(&self.id, fold)?;
        let rule = store
            .rules
            .iter()
            .position(|r| r.ledger() == &self.id && r.name() == fold);
        if let Kept::Present {
            rule_version,
            covers,
        } = &kept
        {
            let version = rule.map(|r| store.rules[r].rule_version());
            if *covers == applied && version.is_none_or(|v| v == *rule_version) {
                return Ok(Freshness::current(covers.clone(), waiting));
            }
        }
        let behind = |kept: Kept| Freshness {
            behind: true,
            ..Freshness::current(
                match kept {
                    Kept::Present { covers, .. } => covers,
                    _ => Positions::new(),
                },
                waiting,
            )
        };
        let Some(rule) = rule else {
            return Ok(behind(kept));
        };
        if store.writing.is_some() {
            let _guard = store.ports.lock.acquire()?;
            let (covers, waiting) = store.applied_and_waiting(&self.id)?;
            let rule = store.rules[rule].as_ref();
            let Some(overlay) = store.folded(rule, None, &Pending::default())? else {
                return Ok(behind(kept));
            };
            let change = overlay.into_change(rule.rule_version(), covers.clone());
            // The positions are noted with the rows, so a later read does not order the whole ledger again.
            let note = serde_json::to_value(&covers).map_err(|e| invalid(e.to_string()))?;
            store.ports.local.commit(Group {
                states: vec![change],
                notes: vec![
                    (applied_note(&self.id), Some(note)),
                    (waiting_note(&self.id), waiting.then(|| true.into())),
                ],
                ..Group::default()
            })?;
            return Ok(Freshness::current(covers, waiting));
        }
        let rule = store.rules[rule].as_ref();
        let Some(overlay) = store.folded(rule, None, &Pending::default())? else {
            return Ok(behind(kept));
        };
        let rows = overlay.changed.into_values().flatten().collect();
        Ok(Freshness {
            folded: Some(rows),
            ..Freshness::current(applied, waiting)
        })
    }
}

struct Freshness {
    covers: Positions,
    behind: bool,
    incomplete: bool,
    /// The rows themselves, when they are not the kept ones.
    folded: Option<Vec<Row>>,
}

impl Freshness {
    fn current(covers: Positions, incomplete: bool) -> Self {
        Self {
            covers,
            incomplete,
            behind: false,
            folded: None,
        }
    }
}

impl Ledger for OpenLedger<'_> {
    fn id(&self) -> &LedgerId {
        &self.id
    }

    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        let mut check = |_: &[Envelope]| Ok(Decision::Write(events.to_vec()));
        match self.store.write(&self.id, None, &mut check)? {
            Written::Appended(ack) => Ok(ack),
            Written::Changed(why) => Err(invalid(why)),
        }
    }

    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        self.store.write(&self.id, Some(read_to), check)
    }

    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        let ordered = self.store.order_of(&self.id, &Pending::default())?;
        let positions = raise(self.store.floor_covers(&self.id)?, &ordered.events);
        let events = self.store.shown(&self.id, ordered.events, after)?;
        Ok(Reading {
            events,
            deferred: ordered.deferred,
            missing: ordered.missing,
            positions,
        })
    }

    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        match self.refresh(fold)?.folded {
            Some(rows) => Ok(rows.into_iter().find(|row| row.key == key)),
            None => self.store.ports.local.row(&self.id, fold, key),
        }
    }

    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        self.check_fields(fold, query)?;
        let fresh = self.refresh(fold)?;
        let rows = match fresh.folded {
            Some(rows) => query.answer(rows),
            None => self.store.ports.local.rows(&self.id, fold, query)?,
        };
        Ok(State {
            rows,
            covers: fresh.covers,
            behind: fresh.behind,
            incomplete: fresh.incomplete,
        })
    }
}
