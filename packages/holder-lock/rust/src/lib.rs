//! Holder-lock: kernel locks on open file descriptions behind one port that
//! hides the per-OS driver.
//!
//! The port (`acquire`, `release`, `run_borrowed`, `probe`, `holders`,
//! `guarantee`) lives in `port`, together with the two rules every driver
//! shares: a lock is acquired only when the domain its previous holder
//! declared is empty (`predecessor`), borrows drain their narrowed domain,
//! and release settles escaped description holders. The OS drivers sit in
//! `driver`; the helper roles a re-executed binary plays in `helper`; the single state-root resolution in `state_root`; the borrow
//! vectors in `borrow_vectors`; the two-process semantics probe in
//! `semantics`; the hot mutex's record reader and compare-and-clear in
//! `hot_record`; the read-only lock report in `status`; the fence of a registry lock's holders in `fence`; the host's
//! `fgos internal` routes in
//! `route`. Contracts, lock registry and shared vectors:
//! `packages/holder-lock/contracts/`.

/// One ceiling for a head's lock wait, including detached ticket retries (15 minutes).
pub const BUSY_CEILING_MS: u64 = 15 * 60 * 1000;

pub mod beacon;
pub mod borrow_vectors;
#[cfg(windows)]
mod borrow_windows;
pub mod driver;
pub mod fair;
pub mod fence;
pub mod helper;
pub mod hot_record;
pub mod origin;
pub mod port;
pub mod predecessor;
pub mod route;
pub mod scope;
pub mod semantics;
pub mod status;
pub use fence::cwd_dev_ino;
pub use scope::{lock_path, LockScope, ScopeError};
pub mod state_root;
pub mod tombstone;

#[cfg(windows)]
pub use borrow_windows::{borrowed_check_job, LOCK_JOB_ENV};
#[doc(hidden)]
pub use port::acquire_with_trace;
#[cfg(target_os = "linux")]
pub use port::drain_borrowed_description;
#[cfg(unix)]
pub use port::lock_fd;
#[cfg(windows)]
pub use port::lock_file_at;
pub use port::{
    acquire, borrowed_check, guarantee, holders, probe, release, run_borrowed, run_borrowed_io,
    run_borrowed_io_watched, validate, validate_quiescent, Acquire, BorrowError, BorrowIo,
    BorrowIoOutcome, BorrowOutcome, BorrowSpec, BorrowStdio, BorrowedCheck, BorrowedHandle,
    Guarantee, Handle, HeldReason, HelperExe, HoldersList, Level, Mode, NotBorrowerReason, Probe,
    Release, Resource, Termination, UnavailableReason, Wait, DEFAULT_KILL_WAIT_MS,
};
pub use port::{release_description, LockFd, NodeLock};
pub use state_root::{lock_root, state_root, Source};
