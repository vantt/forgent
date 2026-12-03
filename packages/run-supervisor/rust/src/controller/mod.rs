//! The controller half of an attempt: what hands a run over to its supervisor, ported from the Node
//! modules of `src/run-supervisor/` with their behaviour unchanged. `lease` (the run control ledger),
//! `cwd_lock` (a worktree's dispatch custody, with its `error`), `cancel` (the cancel request of an attempt) and
//! `runtime_dir` (where attempt sockets live) build with the `lease` feature alone; every other
//! module needs `supervise`.

pub mod cancel;
pub mod cwd_lock;
pub mod error;
pub mod lease;
pub mod runtime_dir;

#[cfg(feature = "supervise")]
pub mod adopt_scan;
#[cfg(feature = "supervise")]
pub mod config;
#[cfg(feature = "supervise")]
pub mod launch;
#[cfg(feature = "supervise")]
pub mod proof;
#[cfg(feature = "supervise")]
pub mod scope;
#[cfg(feature = "supervise")]
pub mod sweep;
#[cfg(feature = "supervise")]
pub mod trust_store;
