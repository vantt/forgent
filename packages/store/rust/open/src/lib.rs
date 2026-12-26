//! Opening a store: the adapters put into the ports of [`fgos_store_core`].
//!
//! A program's entry calls [`open_for_reading`] or [`open_for_writing`] with a directory of a clone; the store finds
//! its database, record, lock and durable place by itself and hands out the ledger port of the core. No component
//! depends on this crate.
mod convert;
mod door;
mod durable;
mod files;
mod hold;
mod host;
mod identity;
mod lifecycle;
mod local;
mod lock;
mod old_files_retention;
mod pace;
mod rebuild;
mod retention;
mod revert;
mod runtime;
mod status;
mod sync;

pub use convert::{convert, import_copy, Conversion, ConvertStep, Converted, Imported};
pub use door::{
    open_for_reading, open_for_writing, OpenError, OpenStore, OpenedLedger, Setup, Writer,
};
pub use durable::{Pulled, Skipped};
pub use files::{Layout, Record, DATABASE_FORM};
pub use old_files_retention::{delete_old_files, OldFiles, OLD_FILES_KEPT};
pub use rebuild::{rebuild, Rebuilt};
pub use revert::{release_hold, revert_conversion, RevertStep, Reverted};
pub use status::{store_status, StoreForm, StoreStatus};

/// The store's short lock of a clone, for whoever changes its record or files from outside an opened store.
pub fn short_lock(layout: &Layout) -> Box<dyn fgos_store_core::ports::lock::Lock> {
    Box::new(lock::QueueLock::plain(layout))
}
