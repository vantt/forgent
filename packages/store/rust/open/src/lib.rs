//! Opening a store: the adapters put into the ports of [`fgos_store_core`].
//!
//! A program's entry calls [`open_for_reading`] or [`open_for_writing`] with a directory of a clone; the store finds
//! its database, record, lock and durable place by itself and hands out the ledger port of the core. No component
//! depends on this crate.
mod door;
mod durable;
mod files;
mod identity;
mod lifecycle;
mod local;
mod lock;
mod pace;
mod rebuild;
mod retention;
mod runtime;
mod sync;

pub use door::{
    open_for_reading, open_for_writing, OpenError, OpenStore, OpenedLedger, Setup, Writer,
};
pub use durable::{Pulled, Skipped};
pub use files::{Layout, Record, DATABASE_FORM};
pub use rebuild::{rebuild, Rebuilt};

/// The store's short lock of a clone, for whoever changes its record or files from outside an opened store.
pub fn short_lock(layout: &Layout) -> Box<dyn fgos_store_core::ports::lock::Lock> {
    Box::new(lock::QueueLock::plain(layout))
}
