//! One clone's `project` ledger over the store core's memory adapters: what the host hands the queue, without git or
//! a database.
use fgos_store_core::{
    declaration::Declarations,
    envelope::Envelope,
    error::Error,
    ledger::LedgerId,
    memory::{ManualClock, MemoryLock, MemoryStorage, SeededRandom},
    order::Positions,
    ports::ledger::{Ack, Decision, EventInput, Ledger, Reading, State, Written},
    state::{Query, Row},
    store::{Ports, Store},
};
use fgos_supervision::queue::Queue;
use std::{cell::RefCell, rc::Rc};

const DECLARATIONS: &str = include_str!("../../../contracts/event-streams.v1.json");

#[derive(Clone)]
pub struct MemoryClone {
    pub store: Rc<RefCell<Store>>,
    pub machine: String,
}

impl MemoryClone {
    pub fn new(machine: &str, seed: u64) -> Self {
        let mut declarations = Declarations::new();
        declarations.add_document(DECLARATIONS).unwrap();
        let ports = Ports {
            local: Box::new(MemoryStorage::new()),
            lock: Box::new(MemoryLock::default()),
            clock: Box::new(ManualClock::default()),
            random: Box::new(SeededRandom::new(seed)),
        };
        let store = Store::open_for_writing(
            ports,
            declarations,
            Vec::new(),
            "queue-test",
            Box::new(|text: &str| text.to_owned()),
        )
        .unwrap();
        Self {
            store: Rc::new(RefCell::new(store)),
            machine: machine.to_owned(),
        }
    }

    pub fn ledger(&self) -> MemoryLedger {
        MemoryLedger {
            store: self.store.clone(),
            id: LedgerId::parse("project").unwrap(),
        }
    }

    pub fn queue(&self) -> Queue {
        Queue::new(Box::new(self.ledger()), &self.machine)
    }

    /// The events of the ledger, as a reader of it sees them.
    pub fn events(&self) -> Vec<Envelope> {
        self.ledger().read(&Positions::new()).unwrap().events
    }

    /// Both clones end with every event of the two.
    pub fn exchange(&self, other: &MemoryClone) {
        for (from, to) in [(self, other), (other, self)] {
            let held = to.store.borrow().held().unwrap();
            let events = from.store.borrow().outgoing(&held).unwrap();
            if !events.is_empty() {
                to.store.borrow_mut().receive(&events).unwrap();
            }
        }
    }
}

pub struct MemoryLedger {
    store: Rc<RefCell<Store>>,
    id: LedgerId,
}

impl Ledger for MemoryLedger {
    fn id(&self) -> &LedgerId {
        &self.id
    }
    fn append(&mut self, events: &[EventInput]) -> Result<Ack, Error> {
        self.store.borrow_mut().ledger(&self.id)?.append(events)
    }
    fn append_after(
        &mut self,
        read_to: &Positions,
        check: &mut dyn FnMut(&[Envelope]) -> Result<Decision, Error>,
    ) -> Result<Written, Error> {
        self.store
            .borrow_mut()
            .ledger(&self.id)?
            .append_after(read_to, check)
    }
    fn read(&self, after: &Positions) -> Result<Reading, Error> {
        self.store.borrow_mut().ledger(&self.id)?.read(after)
    }
    fn get(&mut self, fold: &str, key: &str) -> Result<Option<Row>, Error> {
        self.store.borrow_mut().ledger(&self.id)?.get(fold, key)
    }
    fn select(&mut self, fold: &str, query: &Query) -> Result<State, Error> {
        self.store.borrow_mut().ledger(&self.id)?.select(fold, query)
    }
}
