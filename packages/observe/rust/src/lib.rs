//! `fgos-observe` crate.
//!
//! Provides observation contracts, stores (tracked, sharded by writer),
//! store locking, and native CLI dispatch for `fgos metrics` and `fgos friction`.

pub mod case_journal;
pub mod contract;
pub mod definition;
pub mod eval_journal;
pub mod flags;
pub mod friction;
pub mod friction_cli;
pub mod invocation_fault;
pub mod metrics_cli;
pub mod private_detail;
pub mod provider;
pub mod query;
pub mod record;
pub mod scorecard;
pub mod shard;
pub mod sources;
pub mod store_lock;
pub mod time;

pub use contract::*;
pub use provider::{
    ObserveProvider, ObserveWiring, OBSERVE_FRICTION_DESCRIPTOR, OBSERVE_METRICS_DESCRIPTOR,
};
pub use record::store::{
    parse_retention_duration, prune, prune_with_lock_wait, PruneError, PruneReport, RecordDoor,
};
pub use shard::{shard_path, writer_shard_name};
pub use store_lock::{
    acquire_store_lock, acquire_store_lock_within, ObserveLockError, StoreLockGuard,
};
