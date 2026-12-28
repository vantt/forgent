//! What guards a change of the store's form: the hold marker of the way back, the lock that keeps one such change
//! running at a time, and the two locks the older releases write under.

use crate::files::{io_error, Layout};
use fgos_holder_lock::{
    fair::{FairPlace, FairQueue},
    Acquire, Handle, HeldReason, Mode, Resource, Wait,
};
use fgos_store_core::error::{Error, ErrorCode};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// How long a change of form waits for another one, which may be on the network.
const OPERATION_WAIT: Duration = Duration::from_secs(600);
/// How long for `event-seal`, which an older release holds across a fetch and a push.
const SEAL_WAIT_MS: u64 = 180_000;
/// How long for `event-append`, held for one write at a time.
const APPEND_WAIT_MS: u64 = 30_000;
/// How often `event-append` is tried. The lock keeps no order among its waiters: a writer that takes it again at
/// once leaves it free for microseconds only, which a wait with longer pauses can miss until it gives up.
const APPEND_POLL: Duration = Duration::from_micros(50);
const KILL_WAIT_MS: u64 = 2_000;

fn marker(layout: &Layout) -> PathBuf {
    layout.root.join("hold.json")
}

/// Whether the way back holds this clone: it is not converted again and takes in no event of another clone.
pub(crate) fn held(layout: &Layout) -> Result<bool, Error> {
    let path = marker(layout);
    path.try_exists().map_err(|e| io_error(&path, e))
}

/// The caller holds the store's short lock and `event-append`.
pub(crate) fn set(layout: &Layout) -> Result<(), Error> {
    let line = fgos_store_core::envelope::line(&serde_json::json!({
        "v": 1,
        "since": fgos_identity::text::iso_utc_now(),
    }))?;
    fgos_durable_file::replace_durably(&layout.root, "hold.json", &line)
        .map(|_| ())
        .map_err(|e| io_error(&marker(layout), e.source))
}

/// The caller holds the store's short lock.
pub(crate) fn clear(layout: &Layout) -> Result<(), Error> {
    let path = marker(layout);
    match fs::remove_file(&path) {
        Ok(()) => sync_dir(&layout.root),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_error(&path, e)),
    }
}

pub(crate) fn sync_dir(dir: &Path) -> Result<(), Error> {
    fgos_durable_file::sync_directory(dir).map_err(|e| io_error(dir, e))
}

/// Makes `dir` and keeps it closed to other users, which the older releases require of their lock directory.
pub(crate) fn private_dir(dir: &Path) -> Result<(), Error> {
    fs::create_dir_all(dir).map_err(|e| io_error(dir, e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| io_error(dir, e))?;
    }
    Ok(())
}

/// The directories the locks of the older releases live in.
pub(crate) fn lock_dirs(layout: &Layout) -> Result<(), Error> {
    if let Some(above) = layout.root.parent() {
        private_dir(above)?;
    }
    private_dir(&layout.root)?;
    private_dir(&layout.root.join("locks"))
}

/// One change of the store's form at a time.
pub(crate) fn operation(layout: &Layout) -> Result<FairPlace, Error> {
    lock_dirs(layout)?;
    FairQueue::new(layout.root.join("locks/conversion"))
        .acquire(OPERATION_WAIT)
        .map_err(|e| Error::new(ErrorCode::StoreLockTimeout, e.to_string()))
}

fn take(resource: &Resource, wait_ms: u64) -> Result<Handle, Error> {
    match fgos_holder_lock::acquire(resource, Mode::Ex, Wait::Ms(wait_ms), KILL_WAIT_MS) {
        Acquire::Acquired(handle) => Ok(handle),
        other => Err(refused(resource, other)),
    }
}

fn refused(resource: &Resource, answer: Acquire) -> Error {
    Error::new(
        ErrorCode::StoreLockTimeout,
        format!("{}: {answer:?}", resource.name),
    )
}

/// [`take`] of a lock that writers hold for one write each, tried often enough to get it between two of them.
fn take_between_writes(resource: &Resource, wait_ms: u64) -> Result<Handle, Error> {
    let started = Instant::now();
    loop {
        match fgos_holder_lock::acquire(resource, Mode::Ex, Wait::Try, KILL_WAIT_MS) {
            Acquire::Acquired(handle) => return Ok(handle),
            Acquire::Held {
                reason: HeldReason::KernelLockHeld,
                ..
            } => {}
            other => return Err(refused(resource, other)),
        }
        if started.elapsed() >= Duration::from_millis(wait_ms) {
            let waited_ms = started.elapsed().as_millis() as u64;
            return Err(refused(resource, Acquire::Timeout { waited_ms }));
        }
        std::thread::sleep(APPEND_POLL);
    }
}

/// `event-seal`, then `event-append`: no older process publishes or appends while this is held. Released append first.
pub(crate) struct OldLocks {
    _append: Handle,
    _seal: Handle,
}

pub(crate) fn append_lock(layout: &Layout) -> Result<Handle, Error> {
    let path = layout.root.join("locks/event-append.lock");
    take_between_writes(&Resource::new("event-append", path), APPEND_WAIT_MS)
}

pub(crate) fn old_locks(layout: &Layout) -> Result<OldLocks, Error> {
    let seal = take(
        &fgos_store_git::publication_lock(&layout.common_dir),
        SEAL_WAIT_MS,
    )?;
    Ok(OldLocks {
        _append: append_lock(layout)?,
        _seal: seal,
    })
}
