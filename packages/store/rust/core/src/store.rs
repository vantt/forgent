//! One opened store: the rules of appending, receiving, ordering and folding, over the ports it is given. It takes
//! no path, no configuration and no project: whoever opens it hands those in as adapters and values.
use crate::{
    declaration::{Declarations, Durable, LedgerPolicy, Reach, Shape},
    envelope::{line, valid_seen_key, valid_timestamp, Envelope, Scope},
    error::{invalid, Error, ErrorCode},
    ids::MAX_SAFE_COUNTER,
    ledger::{ledger_of, stream_key, writer_key, LedgerId},
    order::{dedupe, singles, sort_blocks, Ordered, Positions},
    ports::{
        clock::{Clock, Randomness},
        durable::Batch,
        ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
        local::{Group, Kept, LocalStorage, StateChange},
        lock::Lock,
        mask::{mask_value, Masker},
    },
    state::{FoldRule, Query, Row, Rows},
};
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
    ports: Ports,
    declarations: Declarations,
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

fn is_waiting(ordered: &Ordered) -> bool {
    !ordered.deferred.is_empty() || !ordered.missing.is_empty()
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
            if self.policy(&ledger)?.durable != Durable::Git {
                continue;
            }
            for (writer, high) in self.ports.local.held(&ledger)? {
                if high > at(there, &writer) {
                    let events = self.ports.local.events_from(
                        &writer,
                        at(there, &writer) + 1,
                        usize::MAX,
                    )?;
                    batches.push(Batch { writer, events });
                }
            }
        }
        Ok(batches)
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

    /// The order of a ledger's events, with `extra` (of any ledger) as if written. What another ledger holds counts
    /// as covered.
    fn order_of(&self, ledger: &LedgerId, extra: &[Envelope]) -> Result<Ordered, Error> {
        let mut base = self
            .ports
            .local
            .floor(ledger)?
            .map(|floor| floor.covers)
            .unwrap_or_default();
        let mut others: BTreeSet<LedgerId> = self.ports.local.ledgers()?.into_iter().collect();
        for event in extra {
            others.insert(LedgerId::parse(&event.stream)?);
        }
        others.remove(ledger);
        for other in others {
            base.extend(self.held_with(&other, extra)?);
        }
        let mut events = self.ports.local.events(ledger)?;
        events.extend(
            extra
                .iter()
                .filter(|e| e.stream == ledger.as_str())
                .cloned(),
        );
        let events = dedupe(events, &base, |_| false)?;
        let blocks = singles(events.len());
        Ok(sort_blocks(&events, &blocks, &base)?.take(events))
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
                let ordered = self.order_of(ledger, &[])?;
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
        extra: &[Envelope],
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
        if let Some(floor) = self.ports.local.floor(ledger)? {
            match floor.states.into_iter().find(|s| s.fold == rule.name()) {
                Some(state) if state.rule_version == rule.rule_version() => {
                    for row in state.rows {
                        overlay.put(row);
                    }
                }
                _ => return Ok(None),
            }
        }
        for event in &self.order_of(ledger, extra)?.events {
            rule.apply(&mut overlay, event)?;
        }
        Ok(Some(overlay))
    }

    fn state_changes(
        &self,
        ledger: &LedgerId,
        increment: Option<(&Positions, &[Envelope])>,
        extra: &[Envelope],
        covers: &Positions,
    ) -> Result<Vec<StateChange>, Error> {
        let mut changes = Vec::new();
        for rule in self.rules.iter().filter(|rule| rule.ledger() == ledger) {
            if let Some(overlay) = self.folded(rule.as_ref(), increment, extra)? {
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
                let mut events = self.order_of(ledger, &[])?.events;
                events.retain(|e| e.seq > at(read_to, &stream_key(e)));
                events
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
            return Err(Error::new(
                ErrorCode::StoreSeqRecoveryConflict,
                "this clone's own events of the ledger are held back; nothing is written",
            ));
        }
        high.checked_add(inputs.len() as u64)
            .filter(|last| *last <= MAX_SAFE_COUNTER)
            .ok_or_else(|| Error::new(ErrorCode::StoreSeqRecoveryConflict, "sequence exhausted"))?;
        let mut seen = applied.clone();
        seen.remove(&own);
        // A position in another ledger is named only when a durable place that takes this event can have it too.
        let durable = self.policy(ledger)?.durable;
        for (writer, number) in read_to.into_iter().flatten() {
            let Some(other) = ledger_of(writer).filter(|name| *name != ledger.as_str()) else {
                continue;
            };
            if !valid_seen_key(writer) {
                return Err(invalid("invalid cursor position"));
            }
            let other = LedgerId::parse(other)?;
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
        let states = self.state_changes(ledger, Some((&applied, &events)), &events, &covers)?;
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

    /// Writes events other clones wrote, whoever handed them over, with the state they change, in one commit. Lost,
    /// repeated and reordered hand-overs are all harmless: a held event is ignored and one above a gap waits.
    pub fn receive(&mut self, events: &[Envelope]) -> Result<Accepted, Error> {
        self.writing()?;
        let _guard = self.ports.lock.acquire()?;
        let mut accepted = Accepted::default();
        let mut new: BTreeMap<(String, u64), Envelope> = BTreeMap::new();
        for event in events {
            event.validate()?;
            let ledger = LedgerId::parse(&event.stream)?;
            let writer = stream_key(event);
            if !ledger.is_project()
                || self.policy(&ledger)?.sync != Reach::Peers
                || event.seq <= at(&self.floor_covers(&ledger)?, &writer)
            {
                continue;
            }
            let position = (writer, event.seq);
            let held = match new.get(&position) {
                Some(held) => Some(held.clone()),
                None => self
                    .ports
                    .local
                    .events_from(&position.0, event.seq, 1)?
                    .pop(),
            };
            match held {
                Some(held) if held.h == event.h => (),
                Some(_) => accepted.set_aside.push(event.clone()),
                None => {
                    new.insert(position, event.clone());
                }
            }
        }
        let new: Vec<Envelope> = new.into_values().collect();
        accepted.stored = new.len();
        let mut ledgers: BTreeSet<LedgerId> = self.ports.local.ledgers()?.into_iter().collect();
        for event in &new {
            ledgers.insert(LedgerId::parse(&event.stream)?);
        }
        let mut states = Vec::new();
        let mut notes = Vec::new();
        for ledger in ledgers {
            let before = self.applied(&ledger)?;
            if !new.iter().any(|e| e.stream == ledger.as_str())
                && before == self.ports.local.held(&ledger)?
            {
                continue;
            }
            let ordered = self.order_of(&ledger, &new)?;
            let waiting = is_waiting(&ordered);
            let noted = self.ports.local.note(&waiting_note(&ledger))?.is_some();
            if waiting != noted {
                notes.push((waiting_note(&ledger), waiting.then(|| true.into())));
            }
            let ordered = ordered.events;
            let covers = raise(self.floor_covers(&ledger)?, &ordered);
            if covers == before {
                continue;
            }
            let fresh = |e: &&Envelope| e.seq > at(&before, &stream_key(e));
            let added: Vec<Envelope> = ordered.iter().filter(fresh).cloned().collect();
            // An ordered state can take the new events on top only when none of them sorts before a folded one.
            let at_the_end = ordered.iter().skip_while(|e| !fresh(e)).all(|e| fresh(&e));
            let increment = (at_the_end || self.policy(&ledger)?.state == Shape::Mergeable)
                .then_some((&before, added.as_slice()));
            states.extend(self.state_changes(&ledger, increment, &new, &covers)?);
            let note = serde_json::to_value(&covers).map_err(|e| invalid(e.to_string()))?;
            notes.push((applied_note(&ledger), Some(note)));
        }
        self.ports.local.commit(Group {
            events: new,
            set_aside: accepted.set_aside.clone(),
            states,
            notes,
            ..Group::default()
        })?;
        Ok(accepted)
    }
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
            let Some(overlay) = store.folded(rule, None, &[])? else {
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
        let Some(overlay) = store.folded(store.rules[rule].as_ref(), None, &[])? else {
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
        let ordered = self.store.order_of(&self.id, &[])?;
        let positions = raise(self.store.floor_covers(&self.id)?, &ordered.events);
        let mut events = ordered.events;
        events.retain(|e| e.seq > at(after, &stream_key(e)));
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
