//! One clone's supervision ledgers in memory: what the host hands the queue, without git or a database.
use fgos_store_core::{
    envelope::Envelope,
    memory,
    order::Positions,
    ports::ledger::{Ledger, Reading},
    split::Split,
};
use fgos_supervision::{queue::Queue, release_check::ReleaseChecks};

const DECLARATIONS: &str = include_str!("../../../contracts/event-streams.v1.json");

#[derive(Clone)]
pub struct MemoryClone {
    pub store: memory::MemoryClone,
    pub machine: String,
}

impl MemoryClone {
    pub fn new(machine: &str, seed: u64) -> Self {
        Self {
            store: memory::MemoryClone::with_rules(
                &[DECLARATIONS],
                fgos_supervision::kept::rules().unwrap(),
                seed,
            )
            .unwrap(),
            machine: machine.to_owned(),
        }
    }

    /// `new` read as one with `project`, written to as a clone that moved does.
    fn split(&self, new: &str) -> Split {
        let ledger = |name| Box::new(self.store.ledger(name).unwrap()) as Box<dyn Ledger>;
        Split::new(ledger("project"), ledger(new), true)
    }

    pub fn ledger(&self) -> Split {
        self.split("project:supervision")
    }

    /// The ledger releases from before the move write.
    pub fn shared(&self) -> memory::MemoryLedger {
        self.store.ledger("project").unwrap()
    }

    pub fn checks(&self) -> ReleaseChecks {
        ReleaseChecks::new(Box::new(self.split("project:release-check")))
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
