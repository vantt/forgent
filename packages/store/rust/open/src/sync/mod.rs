//! Exchange with peers over the link: the `events` channel of the message bus. Nothing here remembers a message:
//! what is lost, repeated or reordered is asked for again when the numbers are next compared, which the bus asks for
//! when a link comes up and at each of its pulses. What is done with an event is decided by the rules of
//! [`fgos_store_core::sync`]; this module carries their messages and keeps what it measured on the way.

mod parts;
mod send;
mod state;
mod wire;

pub use state::PeerSeen;

pub(crate) use send::Outward;
pub(crate) use state::{read as read_state, write as write_state, State};

use crate::door::OpenStore;
use fgos_store_core::{
    envelope::Envelope,
    error::Error,
    floor::Floor,
    ledger::{stream_key, LedgerId},
    order::Positions,
    ports::peers::Message,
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

/// What one batch of arrived items adds up to.
#[derive(Default)]
struct Batch {
    events: Vec<Envelope>,
    floors: Vec<Floor>,
    /// Who handed over something to store, to be told the numbers now held.
    givers: BTreeSet<(String, Option<String>)>,
}

impl OpenStore {
    /// The clones this one has exchanged numbers or events with, and whether each counts as reachable now.
    pub fn peers(&self, now_ms: u64) -> Result<Vec<PeerSeen>, Error> {
        Ok(read_state(&self.local.layout.root)?.peers(now_ms))
    }

    /// Takes what arrived over the link: stores what there is to store, answers what was asked, and tells each sender
    /// of events the numbers now on disk. While the way back holds the store nothing is taken and the sender is told.
    pub fn deliver(&mut self, arrived: &[Arrived], now_ms: u64) -> Result<(), Error> {
        let mut batch = Batch::default();
        for item in arrived {
            match serde_json::from_value::<Body>(item.body.clone()) {
                Ok(Body::Part(part)) => {
                    if let Some(body) = parts::add(&self.local.layout.root, &part, now_ms)? {
                        self.take_body(item, body, &mut batch, now_ms)?;
                    }
                }
                Ok(body) => self.take_body(item, body, &mut batch, now_ms)?,
                // A later release's message; what it was about travels again when numbers are compared.
                Err(_) => (),
            }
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
            Body::NotReceiving {} => self.note_peer(&to, now_ms, false, &Positions::new())?,
            _ if !receiving => {
                if !matches!(body, Body::Held { .. } | Body::Numbers { .. }) {
                    self.send_to(&to, &Body::NotReceiving {}, false)?;
                }
            }
            Body::Link { up: true } => {
                let ledgers = self.all_numbers(None)?;
                self.send_to(&to, &Body::Pulse { ledgers }, false)?;
            }
            Body::Pulse { ledgers } => {
                self.note_peer(&to, now_ms, true, &held_of(&ledgers))?;
                self.want(&to, &ledgers, true)?;
                let ledgers = self.all_numbers(None)?;
                self.send_to(&to, &Body::Numbers { ledgers }, false)?;
            }
            Body::Numbers { ledgers } => {
                self.note_peer(&to, now_ms, true, &held_of(&ledgers))?;
                self.want(&to, &ledgers, false)?;
            }
            Body::Held { ledgers } => self.note_peer(&to, now_ms, true, &held_of(&ledgers))?,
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
    ) -> Result<(), Error> {
        let mut theirs: BTreeMap<LedgerId, Message> = BTreeMap::new();
        for (name, numbers) in ledgers {
            theirs.insert(LedgerId::parse(name)?, numbers.clone());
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
            for reply in self.store.answer(&ledger, &numbers)? {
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
    ) -> Result<BTreeMap<String, Message>, Error> {
        let ledgers = match only {
            Some(only) => only.iter().cloned().collect(),
            None => self.store.travelling()?,
        };
        let mut numbers = BTreeMap::new();
        for ledger in ledgers {
            if let Some(of_ledger) = self.store.numbers(&ledger)? {
                numbers.insert(ledger.to_string(), of_ledger);
            }
        }
        Ok(numbers)
    }

    fn store_batch(&mut self, batch: Batch) -> Result<(), Error> {
        let mut touched = BTreeSet::new();
        for event in &batch.events {
            touched.insert(LedgerId::parse(&event.stream)?);
        }
        if !batch.events.is_empty() {
            self.receive(&batch.events)?;
        }
        for floor in &batch.floors {
            touched.insert(floor.ledger.clone());
            self.receive_floor(floor)?;
        }
        if touched.is_empty() {
            return Ok(());
        }
        // Read after the commit: these are the numbers on disk.
        let body = Body::Held {
            ledgers: self.all_numbers(Some(&touched))?,
        };
        for to in &batch.givers {
            self.send_to(to, &body, false)?;
        }
        Ok(())
    }

    fn note_peer(
        &mut self,
        of: &(String, Option<String>),
        now_ms: u64,
        receiving: bool,
        held: &Positions,
    ) -> Result<(), Error> {
        self.outward_state(|state| {
            state.heard(&of.0, of.1.as_deref(), now_ms, receiving);
            state.confirmed(&of.0, held, now_ms);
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
