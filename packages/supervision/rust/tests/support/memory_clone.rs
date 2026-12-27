//! One clone's `project` ledger in memory: what the host hands the queue, without git or a database.
use fgos_store_core::{
    envelope::Envelope,
    memory,
    order::Positions,
    ports::ledger::{Ledger, Reading},
};
use fgos_supervision::queue::Queue;

const DECLARATIONS: &str = include_str!("../../../contracts/event-streams.v1.json");

#[derive(Clone)]
pub struct MemoryClone {
    pub store: memory::MemoryClone,
    pub machine: String,
}

impl MemoryClone {
    pub fn new(machine: &str, seed: u64) -> Self {
        Self {
            store: memory::MemoryClone::new(&[DECLARATIONS], seed).unwrap(),
            machine: machine.to_owned(),
        }
    }

    pub fn ledger(&self) -> memory::MemoryLedger {
        self.store.ledger("project").unwrap()
    }

    pub fn queue(&self) -> Queue {
        Queue::new(Box::new(self.ledger()), &self.machine)
    }

    /// The events of the ledger, as a reader of it sees them.
    pub fn events(&self) -> Vec<Envelope> {
        let reading: Reading = self.ledger().read(&Positions::new()).unwrap();
        reading.events
    }

    pub fn exchange(&self, other: &MemoryClone) {
        self.store.exchange(&other.store).unwrap();
    }
}
