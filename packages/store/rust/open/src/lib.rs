//! Opening a store: the adapters put into the ports of [`fgos_store_core`].
//!
//! A program's entry calls [`open_for_reading`] or [`open_for_writing`] with a directory of a clone; the store finds
//! its database, record, lock and durable place by itself and hands out the ledger port of the core. No component
//! depends on this crate.
mod clone_ledger;
mod convert;
mod door;
mod durable;
mod export;
mod files;
mod history;
mod hold;
mod host;
mod identity;
mod lifecycle;
mod local;
mod locate;
mod lock;
mod old_files_retention;
mod pace;
mod place_summary;
mod rebuild;
mod report;
mod retention;
mod revert;
mod runtime;
mod status;
mod sync;
mod transfer;
#[cfg(windows)]
mod windows_private_dir;

pub use identity::of as common_dir_identity_of;

pub use clone_ledger::{open_failure, split_ledger, CloneLedger, SetupOf};
pub use convert::{convert, import_copy, Conversion, ConvertStep, Converted, Imported};
pub use door::{
    open_for_reading, open_for_writing, OpenError, OpenStore, OpenedLedger, Setup, Writer,
};
pub use durable::{Pulled, Skipped};
pub use fgos_store_core::store::Declared;
pub use fgos_store_git::{
    legacy::LegacyEvent,
    publication_lock,
    refspec::{self, MAPPINGS_UNRECORDED, MAPPING_MISSING, REMOTE_URL_CHANGED},
};
pub use files::{Layout, Record, DATABASE_FORM};
pub use history::{admit_write, legacy_events, legacy_layout};
pub use lifecycle::{Attempt, Holders, Lifecycle, Unsealed};
pub use locate::{
    driver, is_config_race, platform_supported, prepare_directories, resolve, resolve_repo,
    ResolveError, Resolved, CONFIG_CHANGED_DURING_READ, STATE_ROOT_GONE, UNSUPPORTED_PLATFORM,
};
pub use old_files_retention::{delete_old_files, OldFiles, OLD_FILES_KEPT};
pub use pace::{Due, Paced};
pub use rebuild::{rebuild, Rebuilt};
pub use report::facts;
pub use revert::{release_hold, revert_conversion, RevertStep, Reverted};
pub use status::{store_status, StoreForm, StoreStatus};
pub use sync::{Arrived, CloneSeen, PeerSeen};
pub use transfer::{
    is_shared_machine_ref, Sealed, SyncRecord, SyncRequest, Synced, TransferRecord,
};

/// The store's short lock of a clone, for whoever changes its record or files from outside an opened store.
pub fn short_lock(layout: &Layout) -> Box<dyn fgos_store_core::ports::lock::Lock> {
    Box::new(lock::QueueLock::plain(layout))
}
