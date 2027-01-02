//! The v2 record store: a fail-open, time-bounded write door, per-writer health counters, and the read side.
//!
//! Records live in `.fgos/observe/records/<writerId>.jsonl` through the shard door, under the shared observe lock;
//! each writer's counters live in `.fgos/observe/records/health/<writerId>.json`, written under the same lock.

mod compact;
mod door;
mod health;
mod prune;
mod source;

pub use compact::{compact, day_stem, CompactReport, SETTLED_AFTER};
pub use door::{new_record_id, RecordDoor, WriteOutcome, DEFAULT_LOCK_WAIT};
pub use health::{Health, HealthSource, HEALTH_DECLARATION, HEALTH_KIND};
pub use prune::{
    parse_retention_duration, prune, prune_with_lock_wait, prune_with_now, PruneError, PruneReport,
};
pub use source::{HeldStore, RecordStoreSource, RECORDS_STORE};
