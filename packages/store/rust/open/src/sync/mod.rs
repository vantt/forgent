//! Exchange with peers over the link: the `events` channel of the message bus. Nothing here remembers a message:
//! what is lost, repeated or reordered is asked for again when the numbers are next compared, which the bus asks for
//! when a link comes up and at each of its pulses. What is done with an event is decided by the rules of
//! [`fgos_store_core::sync`]; this module carries their messages and keeps what it measured on the way.

mod clones;
mod parts;
mod report;
mod send;
mod state;
mod upgrade;
mod wire;

pub use clones::CloneSeen;
pub use state::PeerSeen;

use send::now_ms;

pub(crate) use send::Outward;
pub(crate) use state::{read as read_state, write as write_state, State};

use crate::door::OpenStore;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    floor::Floor,
    ledger::{stream_key, LedgerId},
    order::Positions,
    ports::{local::LocalStorage, peers::Message},
    store::{of_one_ledger, FORMER_IDS},
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use wire::Body;

/// One item the link handed over.
#[derive(Debug, Clone)]
pub struct Arrived {
    /// The machine whose key the link proved.
    pub from: String,
    /// The clone id the sender names, by its own word: it routes replies and grants nothing.
    pub clone: Option<String>,
    pub body: Value,
}

/// More new events than this at once are a clone catching up, which the others compare numbers for themselves.
const HANDED_ON_MAX: usize = 32;

/// What one batch of arrived items adds up to.
#[derive(Default)]
struct Batch {
    events: Vec<Envelope>,
    floors: Vec<Floor>,
    /// Who handed over something to store, to be told the numbers now held.
    givers: BTreeSet<(String, Option<String>)>,
    /// What was not taken and why. Nothing of it stops the rest.
    refused: Vec<String>,
}

impl Batch {
    /// `None` after an error about the content of one ledger, which is noted; any other error is returned.
    fn tolerate<T>(&mut self, result: Result<T, Error>) -> Result<Option<T>, Error> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(error) if of_one_ledger(&error) => {
                self.refused.push(error.to_string());
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

impl OpenStore {
    /// The clones this one has exchanged numbers or events with, and whether each counts as reachable now.
    pub fn peers(&self, now_ms: u64) -> Result<Vec<PeerSeen>, Error> {
        Ok(read_state(&self.local.layout.root)?.peers(now_ms))
    }

    /// Takes what arrived over the link: stores what there is to store, answers what was asked, and tells each sender
    /// of events the numbers now on disk. While the way back holds the store nothing is taken and the sender is told.
    /// What one ledger cannot take is answered back to the caller and stops nothing else.
    pub fn deliver(&mut self, arrived: &[Arrived], now_ms: u64) -> Result<Vec<String>, Error> {
        let mut batch = Batch::default();
        for item in arrived {
            let taken = match serde_json::from_value::<Body>(item.body.clone()) {
                Ok(Body::Part(part)) => parts::add(&self.local.layout.root, &part, now_ms)
                    .and_then(|whole| match whole {
                        Some(body) => self.take_body(item, body, &mut batch, now_ms),
                        None => Ok(()),
                    }),
                Ok(body) => self.take_body(item, body, &mut batch, now_ms),
                // A later release's message; what it was about travels again when numbers are compared.
                Err(_) => Ok(()),
            };
            batch.tolerate(taken)?;
        }
        self.store_batch(batch)
    }

    fn take_body(
        &mut self,
        item: &Arrived,
        body: Body,
        batch: &mut Batch,
        now_ms: u64,
    ) -> Result<(), Error> {
        let to = (item.from.clone(), item.clone.clone());
        let receiving = self.receiving()?;
        match body {
            // A part inside a part is nothing this sends.
            Body::Part(_) => (),
            Body::Link { up: false } => (),
            Body::NotReceiving {} => {
                self.note_peer(&to, now_ms, false, &Positions::new(), None, false)?
            }
            _ if !receiving => {
                if !matches!(body, Body::Held { .. } | Body::Numbers { .. }) {
                    self.send_to(&to, &Body::NotReceiving {}, false)?;
                }
            }
            Body::Link { up: true } => {
                let ledgers = self.all_numbers(None, batch)?;
                let former = self.former_ids()?;
                self.send_to(&to, &Body::Pulse { ledgers, former }, false)?;
            }
            Body::Pulse { ledgers, former } => {
                self.note_peer(&to, now_ms, true, &held_of(&ledgers), Some(&former), true)?;
                self.want(&to, &ledgers, true, batch)?;
                let ledgers = self.all_numbers(None, batch)?;
                let former = self.former_ids()?;
                self.send_to(&to, &Body::Numbers { ledgers, former }, false)?;
            }
            Body::Numbers { ledgers, former } => {
                self.note_peer(&to, now_ms, true, &held_of(&ledgers), Some(&former), true)?;
                self.want(&to, &ledgers, false, batch)?;
            }
            Body::Held { ledgers } => {
                self.note_peer(&to, now_ms, true, &held_of(&ledgers), None, false)?
            }
            Body::Message { ledger, message } => {
                let ledger = LedgerId::parse(&ledger)?;
                match message {
                    Message::Events { events } => {
                        batch.givers.insert(to);
                        batch.events.extend(events);
                    }
                    Message::Floor { floor } => {
                        batch.givers.insert(to);
                        batch.floors.push(*floor);
                    }
                    Message::Want { .. } => {
                        for reply in self.store.answer(&ledger, &message)? {
                            self.send_message(&to, &ledger, reply, true)?;
                        }
                    }
                    Message::Numbers { .. } => (),
                }
            }
        }
        Ok(())
    }

    /// Asks for what the other clone's numbers show this one lacks. To a pulse it also sends what numbers do not
    /// show: events held above a gap, and set aside ones. Never to the answer of a pulse, so two clones cannot keep
    /// each other talking.
    fn want(
        &mut self,
        to: &(String, Option<String>),
        ledgers: &BTreeMap<String, Message>,
        pulse: bool,
        batch: &mut Batch,
    ) -> Result<(), Error> {
        let mut theirs: BTreeMap<LedgerId, Message> = BTreeMap::new();
        for (name, numbers) in ledgers {
            if let Some(ledger) = batch.tolerate(LedgerId::parse(name))? {
                theirs.insert(ledger, numbers.clone());
            }
        }
        if pulse {
            for ledger in self.store.travelling()? {
                theirs.entry(ledger).or_insert_with(|| Message::Numbers {
                    held: Positions::new(),
                    hashes: BTreeMap::new(),
                });
            }
        }
        for (ledger, numbers) in theirs {
            let replies = self.store.answer(&ledger, &numbers);
            for reply in batch.tolerate(replies)?.unwrap_or_default() {
                if pulse || matches!(reply, Message::Want { .. }) {
                    self.send_message(to, &ledger, reply, true)?;
                }
            }
        }
        Ok(())
    }

    /// The numbers of the named ledgers, or of every ledger that travels.
    fn all_numbers(
        &self,
        only: Option<&BTreeSet<LedgerId>>,
        batch: &mut Batch,
    ) -> Result<BTreeMap<String, Message>, Error> {
        let ledgers = match only {
            Some(only) => only.iter().cloned().collect(),
            None => self.store.travelling()?,
        };
        let mut numbers = BTreeMap::new();
        for ledger in ledgers {
            if let Some(Some(of_ledger)) = batch.tolerate(self.store.numbers(&ledger))? {
                numbers.insert(ledger.to_string(), of_ledger);
            }
        }
        Ok(numbers)
    }

    fn store_batch(&mut self, mut batch: Batch) -> Result<Vec<String>, Error> {
        let mut touched = BTreeSet::new();
        for event in &batch.events {
            // One that names no ledger is refused by the store below.
            if let Ok(ledger) = LedgerId::parse(&event.stream) {
                touched.insert(ledger);
            }
        }
        let mut added = Vec::new();
        if !batch.events.is_empty() {
            let accepted = self.receive(&batch.events)?;
            batch.refused.extend(accepted.refused);
            added = accepted.added;
        }
        for floor in std::mem::take(&mut batch.floors) {
            touched.insert(floor.ledger.clone());
            let taken = self.receive_floor(&floor);
            if let Some(accepted) = batch.tolerate(taken)? {
                batch.refused.extend(accepted.refused);
            }
        }
        if touched.is_empty() {
            return Ok(batch.refused);
        }
        // Read after the commit: these are the numbers on disk.
        let body = Body::Held {
            ledgers: self.all_numbers(Some(&touched), &mut batch)?,
        };
        for to in &batch.givers {
            self.send_to(to, &body, false)?;
        }
        self.hand_on(&added, &batch.givers)?;
        Ok(batch.refused)
    }

    /// Sends events taken now to the linked machines that did not give them, so a clone the writer is not linked to
    /// has them at once. Only what is new is handed on, so it stops.
    fn hand_on(
        &self,
        added: &[Envelope],
        givers: &BTreeSet<(String, Option<String>)>,
    ) -> Result<(), Error> {
        if added.is_empty() || added.len() > HANDED_ON_MAX {
            return Ok(());
        }
        let Some(outward) = self.outward()? else {
            return Ok(());
        };
        let machines: BTreeSet<String> = self
            .peers(now_ms())?
            .into_iter()
            .filter(|peer| peer.reachable && !givers.iter().any(|g| g.0 == peer.machine))
            .map(|peer| peer.machine)
            .collect();
        for machine in machines {
            outward.send_events(Some((&machine, None)), added, false);
        }
        Ok(())
    }

    pub(crate) fn former_ids(&self) -> Result<BTreeSet<String>, Error> {
        match self.local.database()? {
            Some(db) => Ok(db
                .note(FORMER_IDS)?
                .and_then(|note| serde_json::from_value(note).ok())
                .unwrap_or_default()),
            None => Ok(BTreeSet::new()),
        }
    }

    fn note_peer(
        &mut self,
        of: &(String, Option<String>),
        now_ms: u64,
        receiving: bool,
        held: &Positions,
        former: Option<&BTreeSet<String>>,
        all: bool,
    ) -> Result<(), Error> {
        self.outward_state(|state| {
            state.heard(&of.0, of.1.as_deref(), now_ms, receiving, former);
            state.confirmed(&of.0, held, now_ms);
            if receiving {
                state.holds(&of.0, held, all);
            }
        })
    }

    fn send_to(
        &self,
        to: &(String, Option<String>),
        body: &Body,
        catch_up: bool,
    ) -> Result<(), Error> {
        if let Some(outward) = self.outward()? {
            outward.send(Some((&to.0, to.1.as_deref())), body, catch_up);
        }
        Ok(())
    }

    fn send_message(
        &self,
        to: &(String, Option<String>),
        ledger: &LedgerId,
        message: Message,
        catch_up: bool,
    ) -> Result<(), Error> {
        let Some(outward) = self.outward()? else {
            return Ok(());
        };
        match message {
            Message::Events { events } => {
                outward.send_events(Some((&to.0, to.1.as_deref())), &events, catch_up)
            }
            message => outward.send(
                Some((&to.0, to.1.as_deref())),
                &Body::Message {
                    ledger: ledger.to_string(),
                    message,
                },
                catch_up,
            ),
        }
        Ok(())
    }

    /// Sends this clone's own new events to every peer and notes when, to measure how long they take to arrive.
    pub(crate) fn announce(&mut self, events: &[Envelope]) -> Result<(), Error> {
        if let Some(outward) = self.outward()? {
            outward.written(events);
        }
        Ok(())
    }
}

/// The numbers a set of ledger numbers holds, over all ledgers.
fn held_of(ledgers: &BTreeMap<String, Message>) -> Positions {
    let mut all = Positions::new();
    for message in ledgers.values() {
        if let Message::Numbers { held, .. } = message {
            all.extend(held.clone());
        }
    }
    all
}

/// The writer and number of each event, the highest per writer.
fn highest(events: &[Envelope]) -> Positions {
    let mut high = Positions::new();
    for event in events {
        let entry = high.entry(stream_key(event)).or_default();
        *entry = (*entry).max(event.seq);
    }
    high
}
