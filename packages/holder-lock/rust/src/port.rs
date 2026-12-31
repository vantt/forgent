//! The OS-neutral lock port (`packages/holder-lock/contracts/holder-lock.port.v1.json`).
//!
//! Every operation is written once here on top of the per-OS [`LockDriver`];
//! the predecessor-domain rule (`predecessor`) and the release rule of
//! [`run_borrowed`] live in this core, never in a driver.
//!
//! A [`Handle`] owns the open file description that carries the lock.
//! Releasing it closes the description and settles exclusive Linux copies.
//! On POSIX nothing here ever calls
//! `LOCK_UN` on a holder's description (a probe description private to one
//! call is unlocked before its close): a borrowed copy of the description may share the lock. On
//! Windows no other process can share a lock, so every successful lock is
//! undone explicitly through [`LockDriver::before_close`] (see [`Locked`]).

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fgos_process::facts::ProcTuple;
#[cfg(unix)]
use fgos_process::mapped::{spawn_mapped, MappedChild, MappedLead, MappedSpawn, MappedStdio};
#[cfg(unix)]
use fgos_process::FdSlot;
use fgos_process::{Domain, WatchTrace};
use serde_json::{json, Value};

use crate::driver::{self, LockDriver, TryLock};
use crate::predecessor::{self, Admit};

/// Bound on waiting for a killed predecessor domain to be signaled; the one
/// value every caller uses.
pub const DEFAULT_KILL_WAIT_MS: u64 = 2000;

/// The descriptor slot a borrowed description is handed to.
pub const BORROW_SLOT: u32 = 3;

/// The variable that names a borrowed description: `<lock name>:<slot>`.
pub const LOCK_FD_ENV: &str = "FGOS_LOCK_FD";

/// Lock mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Exclusive.
    Ex,
    /// Shared.
    Sh,
}

/// How long `acquire` may wait for a held lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// One attempt.
    Try,
    /// Attempts until this many milliseconds elapsed.
    Ms(u64),
}

/// The executable that plays a helper role (`probe-holder`, `job-keeper`):
/// it runs `internal holder-lock-helper <role> ...` and hands control to
/// [`crate::helper::main`]. Production passes the current executable; tests
/// of a binary crate pass that crate's own binary, because inside a test
/// harness the current executable knows no roles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperExe(pub PathBuf);

static PROCESS_HELPER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

impl HelperExe {
    /// The executable that plays the roles for this process: the one [`HelperExe::set_process_default`] named,
    /// else this process's own executable.
    pub fn current() -> io::Result<Self> {
        match PROCESS_HELPER.get() {
            Some(path) => Ok(HelperExe(path.clone())),
            None => std::env::current_exe().map(HelperExe),
        }
    }

    /// Names the executable that plays the roles for every later [`HelperExe::current`] of this process, for a
    /// process whose own executable knows none (a Node addon loaded by `node`, a test harness). The first call
    /// wins and answers `true`; a later one changes nothing and answers `false`.
    pub fn set_process_default(path: impl Into<PathBuf>) -> bool {
        PROCESS_HELPER.set(path.into()).is_ok()
    }

    /// The argv prefix to which a role and its arguments are appended.
    pub fn argv(&self) -> Vec<std::ffi::OsString> {
        vec![
            self.0.clone().into_os_string(),
            "internal".into(),
            "holder-lock-helper".into(),
        ]
    }
}

/// A lock resource: its registry name and the absolute path of its lock file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    /// Registry lock name.
    pub name: String,
    /// Lock file path; created on first acquire, never removed while the
    /// resource lives.
    pub path: PathBuf,
    /// Optional admission policy, checked under the kernel lock before cleanup.
    pub predecessor_kinds: Vec<String>,
}

impl Resource {
    /// A resource named `name` locked through the file at `path`.
    pub fn new(name: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Resource {
            name: name.into(),
            path: path.into(),
            predecessor_kinds: Vec::new(),
        }
    }
}

/// Why a lock is held by someone else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldReason {
    /// The kernel lock is held.
    KernelLockHeld,
    /// The kernel lock was free but the domain the previous holder declared
    /// could not be emptied within the kill wait.
    PredecessorDomainNotEmpty,
}

impl HeldReason {
    /// Contract name.
    pub fn as_str(self) -> &'static str {
        match self {
            HeldReason::KernelLockHeld => "kernel-lock-held",
            HeldReason::PredecessorDomainNotEmpty => "predecessor-domain-not-empty",
        }
    }
}

/// Why the driver cannot lock at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnavailableReason {
    /// No driver for this platform yet.
    UnsupportedPlatform,
    /// The lock file lives on a filesystem without kernel lock semantics.
    UnsupportedFilesystem,
    /// An I/O error other than "held".
    IoError,
}

impl UnavailableReason {
    /// Contract name.
    pub fn as_str(self) -> &'static str {
        match self {
            UnavailableReason::UnsupportedPlatform => "unsupported-platform",
            UnavailableReason::UnsupportedFilesystem => "unsupported-filesystem",
            UnavailableReason::IoError => "io-error",
        }
    }
}

/// Result of [`acquire`].
#[derive(Debug)]
pub enum Acquire {
    /// The kernel lock is held and the predecessor domain is empty.
    Acquired(Handle),
    /// Someone else holds it. No description is left open.
    Held {
        /// Which of the two conditions failed.
        reason: HeldReason,
        /// The predecessor domain (`{domainKind, domainId}` or the raw record)
        /// for `PredecessorDomainNotEmpty`.
        domain: Option<Value>,
    },
    /// The wait elapsed. No description is left open.
    Timeout {
        /// Milliseconds waited.
        waited_ms: u64,
    },
    /// The driver cannot lock this resource.
    Unavailable {
        /// Named reason.
        reason: UnavailableReason,
        /// Human detail.
        detail: String,
    },
}

/// A held lock. Opaque: callers never see the descriptor.
///
/// ```compile_fail
/// fn description(handle: &fgos_holder_lock::Handle) -> &std::fs::File {
///     handle.file()
/// }
/// ```
#[derive(Debug)]
pub struct Handle {
    protected_roots: Vec<u32>,
    file: Option<File>,
    resource: Resource,
    pub(crate) mode: Mode,
    pub(crate) kill_wait_ms: u64,
    /// Cooperative termination grace before forced child cleanup.
    pub(crate) terminate_grace_ms: u64,
    /// Lagged per-spawn scan floor and latest successful proof start.
    /// Release alone decides whether any description copy remains. Boxed with the lend below: a handle rides in
    /// enums whose other variants are small.
    #[cfg_attr(not(unix), allow(dead_code))]
    since: Box<Marks>,
    /// Whether a copy was lent to a child, and to which one.
    lend: Box<std::sync::Mutex<Lend>>,
}

/// A handle's lend: once `lent`, the release only closes this copy; `to` is the child the copy went to, recorded
/// right after its spawn, which a borrow's drain lets keep its copy.
#[derive(Debug, Default)]
struct Lend {
    lent: bool,
    to: Option<fgos_process::facts::ProcTuple>,
}

fn lend_of(to: Option<fgos_process::facts::ProcTuple>) -> Box<std::sync::Mutex<Lend>> {
    Box::new(std::sync::Mutex::new(Lend { lent: false, to }))
}

/// The per-spawn scan floor and the start of the latest successful proof.
type Marks = std::sync::Mutex<(
    Option<fgos_process::facts::CreationMark>,
    Option<fgos_process::facts::CreationMark>,
)>;

/// Lagged scan floor for fork-inherited copies; release settles transfers.
#[cfg_attr(not(unix), allow(dead_code))]
fn floor_of(marks: &Marks) -> Option<fgos_process::facts::CreationMark> {
    marks.lock().ok().and_then(|since| since.0)
}

/// Advance the per-spawn floor by one successful proof.
#[cfg_attr(not(unix), allow(dead_code))]
fn advance(marks: &Marks, started: Option<fgos_process::facts::CreationMark>) {
    if let Ok(mut since) = marks.lock() {
        // Keep the previous proof's start: a fork not yet visible during
        // this proof must remain eligible for the next drain.
        if started.is_some_and(|new| since.1.is_none_or(|old| new.at > old.at)) {
            since.0 = since.1;
            since.1 = started;
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = self.settle_release();
    }
}

impl Handle {
    fn file(&self) -> &File {
        self.file.as_ref().expect("live handle owns its file")
    }

    /// Lends an exclusive lock to a child: the returned `File` is a close-on-exec copy of the holder's description,
    /// to be passed to the child's spawn as an inherited descriptor (the `&[&File]` of a supervisor start); drop it
    /// right after the spawn. The handle stays held and keeps excluding every other holder for as long as the
    /// caller keeps it, but from here its release only closes its own copy: no unlock (flock state is per open
    /// file description, so an unlock would end the child's lock too), no wait for the child and no kill of it.
    /// The lock lasts as long as the last copy, the child's or the handle's. A lent handle is never borrowed again.
    ///
    /// A shared handle is refused (a second shared holder could still be in this process), and so is every platform
    /// without `flock`, where a lock does not pass to a child with its handle.
    pub fn lend(&self) -> io::Result<File> {
        if self.mode != Mode::Ex {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "only an exclusive holder lends its lock",
            ));
        }
        if !cfg!(unix) {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "a lock passes to a child only where flock holds it",
            ));
        }
        let copy = self.file().try_clone()?;
        self.lend.lock().unwrap_or_else(|p| p.into_inner()).lent = true;
        Ok(copy)
    }

    fn is_lent(&self) -> bool {
        self.lend.lock().unwrap_or_else(|p| p.into_inner()).lent
    }

    /// Records the child a lent copy went to, right after its spawn (pid and start time, from the process facts).
    /// From then on the handle may be borrowed again: a borrow's drain lets that process keep its copy while it
    /// lives as recorded, and drains every other holder as before. A recorded child that died, or whose pid now
    /// names another process, is not exempt.
    pub fn lent_to(&self, child: fgos_process::facts::ProcTuple) {
        self.lend.lock().unwrap_or_else(|p| p.into_inner()).to = Some(child);
    }

    /// The recorded child, while it still lives as recorded.
    fn lent_member_tuple(&self) -> Option<fgos_process::facts::ProcTuple> {
        let recorded = self
            .lend
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .to
            .clone()?;
        (fgos_process::facts::identity_of(recorded.pid).as_ref() == Some(&recorded))
            .then_some(recorded)
    }

    /// The pids a drain treats as members of this holder: the live child its copy was lent to.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn lent_members(&self) -> Vec<u32> {
        self.lent_member_tuple()
            .map(|child| child.pid.0)
            .into_iter()
            .collect()
    }

    fn lent_to_known(&self) -> bool {
        self.lend
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .to
            .is_some()
    }

    fn settle_release(&mut self) -> Release {
        let Some(file) = self.file.take() else {
            return Release::Released { killed: 0 };
        };
        if self.is_lent() {
            // The child's copy is the lock now; this copy only closes.
            drop(file);
            return Release::Released { killed: 0 };
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if self.mode == Mode::Ex {
            return driver::flock::settle_release(file, Duration::from_millis(self.kill_wait_ms));
        }
        driver::current().before_close(&file);
        drop(file);
        Release::Released { killed: 0 }
    }

    /// Registry name of the lock.
    pub fn name(&self) -> &str {
        &self.resource.name
    }

    /// Lock file path.
    pub fn path(&self) -> &Path {
        &self.resource.path
    }

    /// Clear this holder's predecessor after its domain is observed empty.
    pub fn clear_domain(&self) -> io::Result<()> {
        if self.mode != Mode::Ex {
            return Err(io::Error::other("only an exclusive holder clears a domain"));
        }
        validate(self).map_err(io::Error::other)?;
        predecessor::clear(
            &predecessor::record_path(&self.resource.path),
            Duration::from_millis(self.kill_wait_ms),
        )
    }

    #[cfg_attr(not(unix), allow(dead_code))]
    fn since(&self) -> Option<fgos_process::facts::CreationMark> {
        floor_of(&self.since)
    }

    #[cfg_attr(not(unix), allow(dead_code))]
    fn proven_alone_at(&self, started: Option<fgos_process::facts::CreationMark>) {
        advance(&self.since, started);
    }

    /// Record the process domain this holder is about to create, before it
    /// creates it (`<lockFile>.predecessor.json`, temp file then rename). A
    /// later holder that finds this domain not empty ends it first.
    /// Only an exclusive holder may declare one: a second shared holder
    /// would find it populated and kill it.
    pub fn declare_domain(&self, domain: &Domain) -> io::Result<()> {
        if self.mode != Mode::Ex {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "only an exclusive holder declares a domain",
            ));
        }
        predecessor::declare(&predecessor::record_path(&self.resource.path), domain)
    }
}

/// Close-only copy of an acquired exclusive description for one synchronous call.
/// It never settles or unlocks the owner's description on drop. Construction
/// requires an opaque acquired handle: an arbitrary file cannot gain authority.
#[derive(Debug)]
pub struct BorrowedHandle<'a> {
    handle: Handle,
    _owner: std::marker::PhantomData<&'a Handle>,
}

impl<'a> BorrowedHandle<'a> {
    /// Duplicate (CLOEXEC on Unix, `DuplicateHandle` on Windows) and verify
    /// before admitting it to a native scope. On Windows closing the copy
    /// leaves the owner's `LockFileEx` lock held and the copy never unlocks:
    /// the drop below takes the file before any unlock can run, and the
    /// lifetime keeps the copy from outliving the owner.
    pub fn new(owner: &'a Handle) -> Result<Self, BorrowError> {
        validate(owner)?;
        let file = owner.file().try_clone().map_err(BorrowError::Io)?;
        let handle = Handle {
            protected_roots: owner.protected_roots.clone(),
            file: Some(file),
            resource: owner.resource.clone(),
            mode: owner.mode,
            kill_wait_ms: owner.kill_wait_ms,
            terminate_grace_ms: owner.terminate_grace_ms,
            since: Box::new(std::sync::Mutex::new(*owner.since.lock().map_err(
                |_| BorrowError::InvalidSpec("lock-history-poisoned".into()),
            )?)),
            lend: lend_of(owner.lent_member_tuple()),
        };
        let borrowed = Self {
            handle,
            _owner: std::marker::PhantomData,
        };
        validate(borrowed.as_ref())?;
        Ok(borrowed)
    }
}

/// Admission for an FFI bridge that already proves descriptor provenance.
///
/// # Safety
/// The caller must keep the acquired owner's description alive for the entire
/// synchronous operation and must never supply an arbitrary opened file. The
/// kernel borrower test alone cannot distinguish a never-locked description.
#[cfg(unix)]
impl BorrowedHandle<'static> {
    /// Duplicate a description pinned by the FFI caller.
    ///
    /// # Safety
    /// `fd` must come from an acquired holder-lock handle, and that owner must
    /// remain borrowed until the synchronous operation and all copies end.
    /// `since` is the mark the owner took before it locked this description,
    /// never one taken at handover: older fork copies would then fall outside
    /// every borrowed drain. `protected_roots` must name every live sibling
    /// borrow domain; the caller must prevent new borrows while a drain's root
    /// snapshot is active.
    pub unsafe fn from_acquired_description(
        fd: std::os::fd::RawFd,
        resource: Resource,
        kill_wait_ms: u64,
        since: Option<fgos_process::facts::CreationMark>,
        protected_roots: Vec<u32>,
    ) -> Result<Self, BorrowError> {
        use std::os::fd::{BorrowedFd, FromRawFd, IntoRawFd};
        let file = unsafe { BorrowedFd::borrow_raw(fd) }
            .try_clone_to_owned()
            .map_err(BorrowError::Io)?;
        let file = unsafe { std::fs::File::from_raw_fd(file.into_raw_fd()) };
        let handle = Handle {
            protected_roots,
            file: Some(file),
            resource,
            mode: Mode::Ex,
            kill_wait_ms,
            terminate_grace_ms: 3000,
            since: Box::new(std::sync::Mutex::new((since, since))),
            lend: lend_of(None),
        };
        let loan = Self {
            handle,
            _owner: std::marker::PhantomData,
        };
        validate(loan.as_ref())?;
        Ok(loan)
    }
}

#[cfg(windows)]
impl BorrowedHandle<'static> {
    /// Duplicate the handle a Node caller locked ([`lock_file_at`]) for one synchronous call.
    /// The copy never unlocks: closing it leaves the caller's `LockFileEx` lock held.
    ///
    /// # Safety
    /// `lock` must be the acquired lock of the resource it names and must stay open until the
    /// synchronous operation and all copies end. `protected_roots` must name every live sibling
    /// borrow domain.
    pub unsafe fn from_node_lock(
        lock: &NodeLock,
        resource: Resource,
        kill_wait_ms: u64,
        protected_roots: Vec<u32>,
    ) -> Result<Self, BorrowError> {
        let file = lock
            .file
            .as_ref()
            .ok_or_else(|| BorrowError::InvalidSpec("holder-lock-closed".into()))?
            .try_clone()
            .map_err(BorrowError::Io)?;
        let handle = Handle {
            protected_roots,
            file: Some(file),
            resource,
            mode: Mode::Ex,
            kill_wait_ms,
            terminate_grace_ms: 3000,
            since: Box::new(std::sync::Mutex::new((lock.since(), lock.since()))),
            lend: lend_of(None),
        };
        let loan = Self {
            handle,
            _owner: std::marker::PhantomData,
        };
        validate(loan.as_ref())?;
        Ok(loan)
    }
}

impl AsRef<Handle> for BorrowedHandle<'_> {
    fn as_ref(&self) -> &Handle {
        &self.handle
    }
}

impl AsRef<Handle> for Handle {
    fn as_ref(&self) -> &Handle {
        self
    }
}

impl Drop for BorrowedHandle<'_> {
    fn drop(&mut self) {
        // Take before Handle::drop: the owner's release alone settles copies.
        drop(self.handle.file.take());
    }
}

/// Lock levels of [`Guarantee`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Enforced by the kernel and measured.
    Kernel,
    /// Kernel semantics expected, not measured yet.
    KernelUnmeasured,
    /// Enforced through a job/helper process plus the predecessor rule.
    JobScoped,
    /// Not provided by this driver.
    Unsupported,
    /// No guarantee (network filesystem).
    None,
}

impl Level {
    /// Contract name.
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Kernel => "kernel",
            Level::KernelUnmeasured => "kernel-unmeasured",
            Level::JobScoped => "job-scoped",
            Level::Unsupported => "unsupported",
            Level::None => "none",
        }
    }
}

/// What the driver guarantees for lock files in one directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarantee {
    /// Driver name (`flock`, `unsupported`).
    pub driver: &'static str,
    /// Mutual exclusion.
    pub exclusion: Level,
    /// Borrowing through `run_borrowed`.
    pub borrow: Level,
    /// Listing the holders.
    pub holders: Level,
    /// `linux`, `macos`, `windows`, ...
    pub platform: &'static str,
    /// Free-text notes (best-effort containment, the reason for `none`).
    pub notes: Vec<String>,
}

impl Guarantee {
    /// The contract JSON shape.
    pub fn to_json(&self) -> Value {
        json!({
            "driver": self.driver,
            "exclusion": self.exclusion.as_str(),
            "borrow": self.borrow.as_str(),
            "holders": self.holders.as_str(),
            "platform": self.platform,
            "notes": self.notes,
        })
    }

    /// Whether a lock may be taken at all (exclusion is a kernel level).
    pub fn usable(&self) -> bool {
        matches!(
            self.exclusion,
            Level::Kernel | Level::KernelUnmeasured | Level::JobScoped
        )
    }
}

/// Result of [`probe`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    /// Nobody holds it exclusively.
    Free,
    /// An exclusive holder exists.
    Held,
}

/// Result of [`holders`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldersList {
    /// Every process holding a lock on the file, as far as readable.
    List(Vec<ProcTuple>),
    /// The platform cannot list holders.
    Unlistable(String),
}

/// Where a borrowing child's stdio goes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BorrowStdio {
    /// Inherit the caller's stdio.
    #[default]
    Inherit,
    /// `/dev/null` for all three.
    Null,
    /// stdin from null; stdout and stderr appended to these files (the
    /// `lock-hold` helper hands a Node caller the output this way).
    Files {
        /// Receives the child's stdout.
        out: PathBuf,
        /// Receives the child's stderr.
        err: PathBuf,
    },
}

/// The command [`run_borrowed`] runs with the holder's authority.
#[derive(Debug, Clone, Default)]
pub struct BorrowSpec {
    /// Program and arguments.
    pub argv: Vec<String>,
    /// Working directory; `None` keeps the caller's.
    pub cwd: Option<PathBuf>,
    /// Variables set on top of the caller's environment, or, with
    /// `clear_env`, the child's whole environment.
    pub env: BTreeMap<String, String>,
    /// Start the child from an empty environment instead of this process's.
    pub clear_env: bool,
    /// Where the child's stdio goes.
    pub stdio: BorrowStdio,
}

/// Result of [`run_borrowed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BorrowOutcome {
    /// Exit code, when the child exited.
    pub exit: Option<i32>,
    /// Signal number, when a signal ended it.
    pub signal: Option<i32>,
    /// Processes (Linux) or process groups (macOS) still holding the
    /// description after the child exited, ended before returning.
    pub leftovers_killed: u32,
}

#[cfg(unix)]
use fgos_process::containment::{watch_token, WATCH_ENV};

/// Explicit I/O and execution bound for [`run_borrowed_io`].
#[derive(Debug, Clone)]
pub struct BorrowIo {
    /// Binary input; EOF follows the last byte.
    pub stdin: Vec<u8>,
    /// Maximum captured stdout bytes.
    pub stdout_limit: usize,
    /// Maximum captured stderr bytes.
    pub stderr_limit: usize,
    /// Absolute execution deadline (cleanup completes before return).
    pub deadline: Instant,
}

/// Completed scoped borrow. No child, pipe or description escapes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BorrowIoOutcome {
    /// Child status and leftover cleanup.
    pub outcome: BorrowOutcome,
    /// Captured binary stdout.
    pub stdout: Vec<u8>,
    /// Captured binary stderr.
    pub stderr: Vec<u8>,
    /// Pids of processes carrying the watched run's marker that were still alive after
    /// leftover cleanup (they left the borrow's process tree and dropped the
    /// borrowed descriptor). Always empty for an unwatched run.
    pub escaped: Vec<u32>,
}

/// Result of a bounded cooperative child termination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Termination {
    /// The root exited during the SIGTERM grace.
    Terminated,
    /// The root needed SIGKILL after the grace.
    KilledAfterGrace,
}
impl Termination {
    /// Stable diagnostic name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Terminated => "terminated",
            Self::KilledAfterGrace => "killed-after-grace",
        }
    }
}

/// Why [`run_borrowed`] failed.
#[derive(Debug)]
pub enum BorrowError {
    /// The acquired description no longer names the current lock resource.
    ResourceReplaced,
    /// Explicit bounded I/O has no implementation on this platform.
    IoUnsupported,
    /// A captured stream exceeded its byte ceiling; cleanup has completed.
    OutputLimit(&'static str),
    /// Execution deadline expired; cleanup has completed.
    Deadline {
        /// Whether the child honored termination before the grace expired.
        termination: Termination,
        /// What the child wrote to stdout before it was ended (bounded I/O only).
        stdout: Vec<u8>,
        /// What the child wrote to stderr before it was ended (bounded I/O only).
        stderr: Vec<u8>,
    },
    /// Reading or writing explicit I/O failed; cleanup has completed.
    Io(io::Error),
    /// The handle is shared, or the spec has no program.
    InvalidSpec(String),
    /// The child could not be started.
    Spawn(io::Error),
    /// Waiting for the child failed.
    Wait(io::Error),
    /// The platform cannot borrow.
    Unsupported,
    /// A foreign description holder was not killed. The handle stays held;
    /// no successful drain or release is claimed.
    ForeignHolder {
        /// Processes outside the borrowing domain; never signaled.
        pids: Vec<u32>,
    },
    /// Borrowing domain could not be drained.
    LeftoverNotKilled {
        /// What the child itself returned.
        outcome: BorrowOutcome,
        /// Pids that were still there.
        pids: Vec<u32>,
    },
}

impl std::fmt::Display for BorrowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BorrowError::ForeignHolder { pids } => {
                write!(f, "lock-description-foreign-holder: {pids:?}")
            }
            BorrowError::ResourceReplaced => write!(f, "lock-resource-replaced"),
            BorrowError::IoUnsupported => {
                write!(f, "borrow-io-unsupported: no explicit I/O on this platform")
            }
            BorrowError::OutputLimit(stream) => write!(f, "borrow-output-limit: {stream}"),
            BorrowError::Deadline { termination, .. } => {
                write!(f, "borrow-deadline: {}", termination.as_str())
            }
            BorrowError::Io(err) => write!(f, "borrow-io-failed: {err}"),
            BorrowError::InvalidSpec(why) => write!(f, "borrow-spec-invalid: {why}"),
            BorrowError::Spawn(err) => write!(f, "borrow-spawn-failed: {err}"),
            BorrowError::Wait(err) => write!(f, "borrow-wait-failed: {err}"),
            BorrowError::Unsupported => {
                write!(f, "borrow-unsupported: no lock driver on this platform")
            }
            BorrowError::LeftoverNotKilled { pids, .. } => {
                write!(f, "borrow-leftover-not-killed: {pids:?}")
            }
        }
    }
}

impl std::error::Error for BorrowError {}

/// Outcome of locking one description, before the predecessor rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescriptionLock {
    /// The description holds the lock.
    Locked,
    /// Someone else holds it (only for [`Wait::Try`]).
    Held,
    /// [`Wait::Ms`] elapsed.
    Timeout {
        /// Milliseconds waited.
        waited_ms: u64,
    },
}

/// A lock this port took on `file` and has not handed on yet. Dropping it
/// calls [`LockDriver::before_close`], so a lock taken for a short check, or
/// abandoned on an early return, never lingers. Explicit unlock is safe on
/// Windows only, where a lock cannot be shared with another process; on
/// POSIX `before_close` does nothing and the close alone releases it. Call
/// [`Locked::keep`] when the lock stays with the file (a held [`Handle`]).
struct Locked<'a> {
    drv: &'a dyn LockDriver,
    file: Option<&'a File>,
}

impl<'a> Locked<'a> {
    fn new(drv: &'a dyn LockDriver, file: &'a File) -> Self {
        Locked {
            drv,
            file: Some(file),
        }
    }

    /// The lock now belongs to whoever owns the file.
    fn keep(mut self) {
        self.file = None;
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        if let Some(file) = self.file {
            self.drv.before_close(file);
        }
    }
}

/// Lock the description `file` in `mode`, polling non-blocking attempts for
/// [`Wait::Ms`]. Never blocks in the kernel, so a caller's own deadline is
/// always honored.
pub fn lock_description(file: &File, mode: Mode, wait: Wait) -> io::Result<DescriptionLock> {
    lock_description_with(driver::current(), file, mode, wait)
}

fn lock_description_with(
    drv: &dyn LockDriver,
    file: &File,
    mode: Mode,
    wait: Wait,
) -> io::Result<DescriptionLock> {
    let started = Instant::now();
    let deadline = match wait {
        Wait::Try => None,
        Wait::Ms(ms) => Some(started + Duration::from_millis(ms)),
    };
    lock_until(drv, file, mode, started, deadline)
}

/// Poll non-blocking attempts until `deadline` (`None`: one attempt). A
/// timeout is only reported once the deadline has passed; `waited_ms`
/// counts from `started`.
fn lock_until(
    drv: &dyn LockDriver,
    file: &File,
    mode: Mode,
    started: Instant,
    deadline: Option<Instant>,
) -> io::Result<DescriptionLock> {
    let mut pause = Duration::from_millis(1);
    loop {
        if drv.try_lock(file, mode)? == TryLock::Locked {
            return Ok(DescriptionLock::Locked);
        }
        let Some(deadline) = deadline else {
            return Ok(DescriptionLock::Held);
        };
        let now = Instant::now();
        if now >= deadline {
            return Ok(DescriptionLock::Timeout {
                waited_ms: started.elapsed().as_millis() as u64,
            });
        }
        std::thread::sleep(pause.min(deadline - now));
        pause = (pause * 2).min(Duration::from_millis(10));
    }
}

fn open_lock_file(path: &Path) -> io::Result<File> {
    // std opens with O_CLOEXEC on every unix; O_RDWR because NFSv4 and BSD
    // refuse an exclusive lock on a read-only descriptor.
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

/// Take `resource` in `mode`. Returns `Acquired` only when the kernel lock is
/// held on a description of the file now at the path AND the domain the
/// previous holder declared is empty (killed at once if it is not, waiting
/// at most `kill_wait_ms` for it to be gone).
pub fn acquire(resource: &Resource, mode: Mode, wait: Wait, kill_wait_ms: u64) -> Acquire {
    acquire_with_trace(resource, mode, wait, kill_wait_ms).0
}

/// [`acquire`], plus what the predecessor rule saw (see
/// [`predecessor::admit_with_trace`]); the same code path, the trace is empty
/// when no record was judged.
#[doc(hidden)]
pub fn acquire_with_trace(
    resource: &Resource,
    mode: Mode,
    wait: Wait,
    kill_wait_ms: u64,
) -> (Acquire, WatchTrace) {
    let mut trace = WatchTrace::default();
    let answer = acquire_traced(resource, mode, wait, kill_wait_ms, &mut trace);
    (answer, trace)
}

fn acquire_traced(
    resource: &Resource,
    mode: Mode,
    wait: Wait,
    kill_wait_ms: u64,
    trace: &mut WatchTrace,
) -> Acquire {
    let drv = driver::current();
    if !drv.supported() {
        return Acquire::Unavailable {
            reason: UnavailableReason::UnsupportedPlatform,
            detail: drv.unsupported_detail().to_string(),
        };
    }
    let started = Instant::now();
    let deadline = match wait {
        Wait::Try => started,
        Wait::Ms(ms) => started + Duration::from_millis(ms),
    };
    // A lock file replaced under the path between open and lock is retried;
    // a bounded number of times for a single try.
    let mut replaced = 0u32;
    loop {
        // Taken before the open: nothing created earlier can inherit it.
        let opened_after = fgos_process::facts::creation_mark();
        let file = match open_lock_file(&resource.path) {
            Ok(file) => file,
            Err(err) => {
                return Acquire::Unavailable {
                    reason: UnavailableReason::IoError,
                    detail: format!("open {}: {err}", resource.path.display()),
                }
            }
        };
        match drv.file_guarantee(&file) {
            Ok(g) if !g.usable() => {
                return Acquire::Unavailable {
                    reason: UnavailableReason::UnsupportedFilesystem,
                    detail: g.notes.join("; "),
                };
            }
            Ok(_) => {}
            Err(err) => {
                return Acquire::Unavailable {
                    reason: UnavailableReason::IoError,
                    detail: format!("statfs {}: {err}", resource.path.display()),
                }
            }
        }
        let until = match wait {
            Wait::Try => None,
            Wait::Ms(_) => Some(deadline),
        };
        match lock_until(drv, &file, mode, started, until) {
            Ok(DescriptionLock::Locked) => {}
            Ok(DescriptionLock::Held) => {
                return Acquire::Held {
                    reason: HeldReason::KernelLockHeld,
                    domain: None,
                }
            }
            Ok(DescriptionLock::Timeout { .. }) => {
                return Acquire::Timeout {
                    waited_ms: started.elapsed().as_millis() as u64,
                };
            }
            Err(err) => {
                return Acquire::Unavailable {
                    reason: UnavailableReason::IoError,
                    detail: format!("flock {}: {err}", resource.path.display()),
                }
            }
        }
        let locked = Locked::new(drv, &file);
        if !drv.same_file(&file, &resource.path) {
            drop(locked);
            drop(file);
            replaced += 1;
            if replaced > 8 || (wait != Wait::Try && Instant::now() >= deadline) {
                return Acquire::Timeout {
                    waited_ms: started.elapsed().as_millis() as u64,
                };
            }
            continue;
        }
        if let Some(domain) = predecessor::disallowed_kind(
            &predecessor::record_path(&resource.path),
            &resource.predecessor_kinds,
        ) {
            return Acquire::Held {
                reason: HeldReason::PredecessorDomainNotEmpty,
                domain: Some(domain),
            };
        }
        let (admitted, seen) = predecessor::admit_with_trace(
            &predecessor::record_path(&resource.path),
            Duration::from_millis(kill_wait_ms),
        );
        *trace = seen;
        if let Admit::NotEmpty { domain } = admitted {
            drop(locked);
            drop(file);
            return Acquire::Held {
                reason: HeldReason::PredecessorDomainNotEmpty,
                domain: Some(domain),
            };
        }
        locked.keep();
        return Acquire::Acquired(Handle {
            protected_roots: vec![],
            file: Some(file),
            resource: resource.clone(),
            mode,
            kill_wait_ms,
            terminate_grace_ms: 3000,
            since: Box::new(std::sync::Mutex::new((opened_after, opened_after))),
            lend: lend_of(None),
        });
    }
}

/// Validate an acquired opaque exclusive handle without spawning or exposing
/// its description. This is a point-in-time resource check, not a new acquire
/// or a proof of continuous custody across a caller's operations.
pub fn validate(handle: &Handle) -> Result<(), BorrowError> {
    let drv = driver::current();
    if !drv.supported() {
        return Err(BorrowError::Unsupported);
    }
    if handle.mode != Mode::Ex {
        return Err(BorrowError::InvalidSpec(
            "only an exclusive lock can be borrowed".into(),
        ));
    }
    if handle.is_lent() && !handle.lent_to_known() {
        // Until the child the lock was lent to is recorded, a borrow drain could not tell it from a stray holder.
        return Err(BorrowError::InvalidSpec(
            "a lock lent to a child is not borrowed before the child is recorded".into(),
        ));
    }
    if !drv.same_file(handle.file(), &handle.resource.path) {
        return Err(BorrowError::ResourceReplaced);
    }
    #[cfg(unix)]
    {
        let annotation = format!("{}:{BORROW_SLOT}", handle.name());
        if borrowed_check(handle.file(), handle.path(), Some(&annotation), BORROW_SLOT)
            != BorrowedCheck::Borrower
        {
            return Err(BorrowError::ResourceReplaced);
        }
    }
    // Windows locks cannot be re-taken on the same handle. Handle is private,
    // acquired only by this port, and close-only, so its exclusive lock lives
    // until Drop; same_file above verifies the current resource identity.
    Ok(())
}

/// Validate exclusive authority and wait for transient fork/exec copies to
/// close. Never spawns or signals. An observed foreign holder refuses
/// admission while the caller retains the opaque handle.
///
/// Windows: a `LockFileEx` lock belongs to the process that took it and no
/// handle copy outside this process or a borrow job can carry it, so nothing
/// else can hold this lock; once `validate` has proven the handle exclusive
/// and the resource unreplaced, it is proven alone. macOS waits on the libproc listing, as Linux does on `/proc`,
/// but never signals.
pub fn validate_quiescent(handle: &Handle) -> Result<(), BorrowError> {
    validate(handle)?;
    #[cfg(target_os = "linux")]
    {
        let started = fgos_process::facts::creation_mark();
        driver::flock::wait_unborrowed(
            handle.file(),
            Duration::from_millis(handle.kill_wait_ms),
            handle.since(),
            &handle.lent_members(),
        )
        .map_err(|left| BorrowError::ForeignHolder { pids: left.pids })?;
        handle.proven_alone_at(started);
        // Resource identity can change while transient holders drain.
        validate(handle)
    }
    #[cfg(windows)]
    {
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let started = fgos_process::facts::creation_mark();
        driver::flock::wait_unborrowed(
            handle.file(),
            Duration::from_millis(handle.kill_wait_ms),
            &handle.lent_members(),
        )
        .map_err(|left| BorrowError::ForeignHolder { pids: left.pids })?;
        handle.proven_alone_at(started);
        validate(handle)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        Err(BorrowError::Unsupported)
    }
}

/// Close a held description and return the same settle outcome used by Drop.
pub fn release(mut handle: Handle) -> Release {
    handle.settle_release()
}

/// Result of closing a handle and settling escaped description holders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Release {
    /// No copy of the released exclusive description still holds the lock.
    Released {
        /// Escaped holders signalled during release.
        killed: u32,
    },
    /// `lock-release-stuck`: the bounded wait could not prove release.
    Stuck {
        /// Escaped holders signalled during release.
        killed: u32,
        /// Holders still observed; empty when kernel facts were unreadable.
        pids: Vec<u32>,
    },
}

fn is_git(program: &str) -> bool {
    let base = Path::new(program)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(program);
    base == "git" || base.eq_ignore_ascii_case("git.exe")
}

/// The argv a borrowing child actually runs: git gets
/// `-c gc.auto=0 -c maintenance.auto=false` right after the program, so no
/// background `gc --auto` inherits the description.
pub fn borrowed_argv(argv: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(argv.len() + 4);
    if let Some((program, rest)) = argv.split_first() {
        out.push(program.clone());
        if is_git(program) {
            out.extend(["-c", "gc.auto=0", "-c", "maintenance.auto=false"].map(String::from));
        }
        out.extend(rest.iter().cloned());
    }
    out
}

/// Run one child command with the holder's authority.
///
/// POSIX: the description goes to the child at slot 3 with
/// `FGOS_LOCK_FD=<name>:3`. After the child exits, whatever else still holds
/// the description within its process group or descendants is killed and
/// waited for; foreign holders are waited or refused, up to the handle's kill
/// wait, before this returns. Pre-existing descriptor recipients are settled
/// at Linux release rather than borrow return.
///
/// Windows: the child runs inside a named kill-on-close job this process
/// creates, a second job owner (`helper`, role `job-keeper`) outlives a dead
/// holder, and nothing is handed to the child (`borrow_windows`). `helper` is
/// unused on POSIX.
pub fn run_borrowed(
    handle: &impl AsRef<Handle>,
    spec: &BorrowSpec,
    helper: &HelperExe,
) -> Result<BorrowOutcome, BorrowError> {
    let handle = handle.as_ref();
    validate(handle)?;
    #[cfg(windows)]
    {
        crate::borrow_windows::run(
            handle,
            spec,
            helper,
            &crate::borrow_windows::BorrowControl::none(),
        )
    }
    #[cfg(unix)]
    {
        let _ = helper;
        run_borrowed_posix(handle, spec)
    }
}

#[cfg(unix)]
fn run_borrowed_posix(handle: &Handle, spec: &BorrowSpec) -> Result<BorrowOutcome, BorrowError> {
    let drv = driver::current();
    let files = open_stdio_files(&spec.stdio)?;
    let mut request = borrowed_request(handle, spec, files.as_ref())?;
    drv.prepare_borrow(&mut request);
    let mut child = spawn_mapped(&request, &[(FdSlot(BORROW_SLOT), handle.file())])
        .map_err(BorrowError::Spawn)?;
    finish_borrowed(handle, &mut child)
}

/// One child-drain rule for both Unix borrow forms. Keep the root unreaped while
/// ending leftovers, so neither its pid nor macOS process group can be reused.
#[cfg(unix)]
fn finish_borrowed(handle: &Handle, child: &mut MappedChild) -> Result<BorrowOutcome, BorrowError> {
    let pid = child.id();
    let waited = wait_exited_unreaped(pid).map_err(BorrowError::Wait);
    let started = fgos_process::facts::creation_mark();
    let since = handle.since();
    let leftovers = driver::current().end_leftovers(
        handle.file(),
        pid,
        Duration::from_millis(handle.kill_wait_ms),
        since,
        &handle.protected_roots,
        &handle.lent_members(),
    );
    if leftovers.is_ok() {
        handle.proven_alone_at(started);
    }
    let status = child.wait().map_err(BorrowError::Wait)?;
    let (exit, signal) = exit_parts(&status);
    let mut outcome = BorrowOutcome {
        exit,
        signal,
        leftovers_killed: 0,
    };
    match leftovers {
        Ok(killed) => outcome.leftovers_killed = killed,
        Err(left) => {
            if left.foreign {
                return Err(BorrowError::ForeignHolder { pids: left.pids });
            }
            outcome.leftovers_killed = left.killed;
            return Err(BorrowError::LeftoverNotKilled {
                outcome,
                pids: left.pids,
            });
        }
    }
    waited?;
    Ok(outcome)
}

/// The stdout and stderr files of [`BorrowStdio::Files`], opened for append (created when
/// absent); the caller keeps them open until the child is spawned. `None` for any other stdio.
#[cfg(unix)]
fn open_stdio_files(
    stdio: &BorrowStdio,
) -> Result<Option<(std::fs::File, std::fs::File)>, BorrowError> {
    let BorrowStdio::Files { out, err } = stdio else {
        return Ok(None);
    };
    let open = |path: &Path| {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(BorrowError::Spawn)
    };
    Ok(Some((open(out)?, open(err)?)))
}

/// The borrowing child's request: the argv `borrowed_argv` shapes, the
/// spec's environment plus the slot annotation, its stdio.
#[cfg(unix)]
fn borrowed_request<'a>(
    handle: &Handle,
    spec: &BorrowSpec,
    files: Option<&'a (std::fs::File, std::fs::File)>,
) -> Result<MappedSpawn<'a>, BorrowError> {
    validate(handle)?;
    let drv = driver::current();
    if !drv.supported() {
        return Err(BorrowError::Unsupported);
    }
    if handle.mode != Mode::Ex {
        return Err(BorrowError::InvalidSpec(
            "only an exclusive lock can be borrowed".into(),
        ));
    }
    let argv = borrowed_argv(&spec.argv);
    if argv.is_empty() {
        return Err(BorrowError::InvalidSpec("argv is empty".into()));
    }
    let mut env: Vec<(std::ffi::OsString, std::ffi::OsString)> =
        spec.env.iter().map(|(k, v)| (k.into(), v.into())).collect();
    env.push((
        LOCK_FD_ENV.into(),
        format!("{}:{BORROW_SLOT}", handle.resource.name).into(),
    ));
    let stdio = match &spec.stdio {
        BorrowStdio::Inherit => [MappedStdio::Inherit; 3],
        BorrowStdio::Null => [MappedStdio::Null; 3],
        BorrowStdio::Files { .. } => {
            let (out, err) = files.ok_or_else(|| {
                BorrowError::InvalidSpec("file stdio needs its files opened".into())
            })?;
            [
                MappedStdio::Null,
                MappedStdio::File(out),
                MappedStdio::File(err),
            ]
        }
    };
    Ok(MappedSpawn {
        argv: argv.into_iter().map(Into::into).collect(),
        env,
        clear_env: spec.clear_env,
        cwd: spec.cwd.clone(),
        lead: MappedLead::Caller,
        stdio,
    })
}

/// Synchronous bounded-I/O member of `run_borrowed`, with the same fd mapping
/// (Unix) or borrow job (Windows), predecessor handling and per-OS leftover
/// domain. On Windows the deadline ends the job at once (`Termination` is
/// `KilledAfterGrace`: there is no cooperative signal to wait out).
/// The spec's stdio is superseded by explicit input and captured output.
/// `helper` is the job-keeper executable on Windows and unused on POSIX, as in
/// [`run_borrowed`].
pub fn run_borrowed_io(
    handle: &impl AsRef<Handle>,
    spec: &BorrowSpec,
    io: &BorrowIo,
    helper: &HelperExe,
) -> Result<BorrowIoOutcome, BorrowError> {
    run_borrowed_io_with(handle.as_ref(), spec, io, false, helper)
}

/// [`run_borrowed_io`] that also marks the child's environment with a per-run
/// token and reports in `escaped` every process still alive after leftover
/// cleanup that inherited it (a descendant that left the process tree and
/// dropped the borrowed descriptor). Only Linux scans; elsewhere `escaped`
/// stays empty.
pub fn run_borrowed_io_watched(
    handle: &impl AsRef<Handle>,
    spec: &BorrowSpec,
    io: &BorrowIo,
    helper: &HelperExe,
) -> Result<BorrowIoOutcome, BorrowError> {
    run_borrowed_io_with(handle.as_ref(), spec, io, true, helper)
}

fn run_borrowed_io_with(
    handle: &Handle,
    spec: &BorrowSpec,
    io: &BorrowIo,
    watch: bool,
    helper: &HelperExe,
) -> Result<BorrowIoOutcome, BorrowError> {
    validate(handle)?;
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (handle, spec, io, watch, helper);
        Err(BorrowError::IoUnsupported)
    }
    #[cfg(windows)]
    {
        // The job holds every member, so a watched run has no escapee to
        // report: `escaped` stays empty either way.
        let _ = watch;
        crate::borrow_windows::run_io(handle, spec, helper, io)
    }
    #[cfg(unix)]
    {
        let _ = helper;
        run_borrowed_io_posix(handle, spec, io, watch)
    }
}

#[cfg(unix)]
fn run_borrowed_io_posix(
    handle: &Handle,
    spec: &BorrowSpec,
    io: &BorrowIo,
    watch: bool,
) -> Result<BorrowIoOutcome, BorrowError> {
    use std::io::Write;
    let drv = driver::current();
    let mut explicit = spec.clone();
    explicit.stdio = BorrowStdio::Null;
    let watch_token = watch_token();
    if watch {
        explicit
            .env
            .insert(WATCH_ENV.to_string(), watch_token.clone());
    }
    let mut request = borrowed_request(handle, &explicit, None)?;
    request.stdio = [MappedStdio::Piped; 3];
    drv.prepare_borrow(&mut request);
    let mut child = spawn_mapped(&request, &[(FdSlot(BORROW_SLOT), handle.file())])
        .map_err(BorrowError::Spawn)?;
    let pid = child.id();
    let mut input = child.stdin.take();
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut stderr = child.stderr.take().expect("piped stderr");
    let mut out = Vec::new();
    let mut err = Vec::new();
    // No reader/writer thread can outlive this scope. All three parent pipe
    // ends are nonblocking, so a child that ignores stdin cannot hide a deadline.
    let mut transfer = (|| -> Result<(), BorrowError> {
        nonblocking(input.as_ref().expect("piped stdin"))?;
        nonblocking(&stdout)?;
        nonblocking(&stderr)?;
        let mut written = 0;
        let (mut out_open, mut err_open) = (true, true);
        // Wake on pipe activity or on the root's exit instead of sleeping in
        // fixed steps; without a process descriptor, wake at least every 1 ms.
        let exit_fd = fgos_process::control::exit_descriptor(pid);
        loop {
            if Instant::now() >= io.deadline {
                return Err(BorrowError::Deadline {
                    termination: Termination::KilledAfterGrace,
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                });
            }
            if out_open {
                out_open = capture_available(&mut stdout, &mut out, io.stdout_limit, "stdout")?;
            }
            if err_open {
                err_open = capture_available(&mut stderr, &mut err, io.stderr_limit, "stderr")?;
            }
            if written == io.stdin.len() {
                input.take();
            }
            if let Some(pipe) = input.as_mut() {
                match pipe.write(&io.stdin[written..]) {
                    Ok(n) => written += n,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            || e.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {
                        input.take();
                    }
                    Err(e) => return Err(BorrowError::Io(e)),
                }
                if written == io.stdin.len() {
                    input.take();
                }
            }
            if child_exited_unreaped(pid, true).map_err(BorrowError::Wait)? {
                return Ok(());
            }
            use std::os::fd::AsRawFd;
            let mut fds = Vec::with_capacity(4);
            if out_open {
                fds.push(libc::pollfd {
                    fd: stdout.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                });
            }
            if err_open {
                fds.push(libc::pollfd {
                    fd: stderr.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                });
            }
            if let Some(pipe) = input.as_ref() {
                fds.push(libc::pollfd {
                    fd: pipe.as_raw_fd(),
                    events: libc::POLLOUT,
                    revents: 0,
                });
            }
            if let Some(fd) = exit_fd.as_ref() {
                fds.push(libc::pollfd {
                    fd: fd.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                });
            }
            let left = io.deadline.saturating_duration_since(Instant::now());
            let step = if exit_fd.is_some() {
                left
            } else {
                left.min(Duration::from_millis(1))
            };
            let timeout = step.as_millis().clamp(1, i32::MAX as u128) as libc::c_int;
            // SAFETY: poll reads and writes only the pollfd array it is given.
            if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout) } < 0 {
                let e = io::Error::last_os_error();
                if e.kind() != std::io::ErrorKind::Interrupted {
                    return Err(BorrowError::Io(e));
                }
            }
        }
    })();
    drop(input);
    if transfer.is_err() {
        // The root remains our unreaped child, so its identity cannot be reused.
        // prepare_borrow makes the root its group leader. Retain the root
        // unreaped throughout grace and drain, pinning the process group id.
        // SIGTERM also lets children remove their own exclusively-created files.
        unsafe {
            libc::killpg(pid as libc::pid_t, libc::SIGTERM);
        }
        let until = Instant::now() + Duration::from_millis(handle.terminate_grace_ms);
        let terminated = loop {
            match child_exited_unreaped(pid, true) {
                Ok(true) => break true,
                Ok(false) if Instant::now() < until => std::thread::sleep(Duration::from_millis(2)),
                _ => break false,
            }
        };
        if !terminated {
            let _ = child.kill();
        }
        if matches!(transfer, Err(BorrowError::Deadline { .. })) {
            transfer = Err(BorrowError::Deadline {
                termination: if terminated {
                    Termination::Terminated
                } else {
                    Termination::KilledAfterGrace
                },
                stdout: Vec::new(),
                stderr: Vec::new(),
            });
        }
    }
    // Every path after spawn uses the original release rule, including I/O
    // setup/read/write failures. Keep the root unreaped during leftover cleanup.
    let outcome = finish_borrowed(handle, &mut child)?;
    if let Err(BorrowError::Deadline { termination, .. }) = transfer {
        // What the child wrote before it was ended goes with the deadline (the pipes hold the rest of it now).
        while capture_chunk(&mut stdout, &mut out, io.stdout_limit, "stdout").ok()
            == Some(Some(true))
        {}
        while capture_chunk(&mut stderr, &mut err, io.stderr_limit, "stderr").ok()
            == Some(Some(true))
        {}
        return Err(BorrowError::Deadline {
            termination,
            stdout: out,
            stderr: err,
        });
    }
    transfer?;
    // Drain bytes already in the pipes after root exit and leftover cleanup.
    while capture_chunk(&mut stdout, &mut out, io.stdout_limit, "stdout")? == Some(true) {}
    while capture_chunk(&mut stderr, &mut err, io.stderr_limit, "stderr")? == Some(true) {}
    #[cfg(target_os = "linux")]
    let escaped = if watch {
        fgos_process::containment::environment_marked(WATCH_ENV, &watch_token)
    } else {
        Vec::new()
    };
    #[cfg(not(target_os = "linux"))]
    let escaped = Vec::new();
    Ok(BorrowIoOutcome {
        outcome,
        stdout: out,
        stderr: err,
        escaped,
    })
}

#[cfg(unix)]
fn nonblocking(pipe: &impl std::os::fd::AsRawFd) -> Result<(), BorrowError> {
    let fd = pipe.as_raw_fd();
    // SAFETY: fcntl only inspects/updates flags on a pipe owned by this call.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(BorrowError::Io(io::Error::last_os_error()));
    }
    Ok(())
}

/// Read everything the pipe has now. `Ok(false)` once the writer side closed.
#[cfg(unix)]
fn capture_available(
    pipe: &mut impl std::io::Read,
    bytes: &mut Vec<u8>,
    limit: usize,
    stream: &'static str,
) -> Result<bool, BorrowError> {
    loop {
        match capture_chunk(pipe, bytes, limit, stream)? {
            Some(true) => {}
            Some(false) => return Ok(false),
            None => return Ok(true),
        }
    }
}

/// One read of `pipe` into `bytes` within `limit`: `Some(true)` more may come,
/// `Some(false)` end of stream, `None` nothing now (nonblocking pipe).
pub(crate) fn capture_chunk(
    pipe: &mut impl std::io::Read,
    bytes: &mut Vec<u8>,
    limit: usize,
    stream: &'static str,
) -> Result<Option<bool>, BorrowError> {
    let mut buf = [0; 8192];
    match pipe.read(&mut buf) {
        Ok(n) => {
            if n > limit.saturating_sub(bytes.len()) {
                return Err(BorrowError::OutputLimit(stream));
            }
            bytes.extend_from_slice(&buf[..n]);
            Ok(Some(n != 0))
        }
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(None),
        Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(Some(true)),
        Err(e) => Err(BorrowError::Io(e)),
    }
}

/// Block until `pid` (a child of this process) has exited, without reaping it.
#[cfg(unix)]
fn wait_exited_unreaped(pid: u32) -> io::Result<()> {
    child_exited_unreaped(pid, false).map(|_| ())
}

#[cfg(unix)]
fn child_exited_unreaped(pid: u32, nonblocking: bool) -> io::Result<bool> {
    loop {
        // SAFETY: waitid fills a zeroed siginfo for our child; WNOWAIT keeps
        // the pid reserved through leftover cleanup.
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let flags = libc::WEXITED | libc::WNOWAIT | if nonblocking { libc::WNOHANG } else { 0 };
        if unsafe { libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, flags) } == 0 {
            return Ok(unsafe { info.si_pid() } != 0);
        }
        let err = io::Error::last_os_error();
        if err.raw_os_error() != Some(libc::EINTR) {
            return Err(err);
        }
    }
}

#[cfg(unix)]
fn exit_parts(status: &std::process::ExitStatus) -> (Option<i32>, Option<i32>) {
    use std::os::unix::process::ExitStatusExt;
    (status.code(), status.signal())
}

/// Why a description is not a borrower.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotBorrowerReason {
    /// `FGOS_LOCK_FD` does not name this slot, or the slot is not open.
    FdMissing,
    /// The slot is another file than the lock file.
    InodeMismatch,
    /// The slot's description does not hold the lock (a sibling that opened
    /// the file itself).
    LockNotHeldByDescription,
    /// The lock file does not exist.
    NotALockFile,
    /// Windows: `FGOS_LOCK_JOB` is absent or malformed.
    JobMissing,
    /// Windows: the predecessor record is absent, unreadable, or names
    /// another job or no holder.
    RecordMismatch,
    /// Windows: this process is not a member of the job.
    NotInJob,
    /// Windows: the recorded holder is not one of this process's ancestors.
    HolderNotAncestor,
    /// Windows: the lock is free.
    LockNotHeld,
}

impl NotBorrowerReason {
    /// Contract name.
    pub fn as_str(self) -> &'static str {
        match self {
            NotBorrowerReason::FdMissing => "fd-missing",
            NotBorrowerReason::InodeMismatch => "inode-mismatch",
            NotBorrowerReason::LockNotHeldByDescription => "lock-not-held-by-description",
            NotBorrowerReason::NotALockFile => "not-a-lock-file",
            NotBorrowerReason::JobMissing => "job-missing",
            NotBorrowerReason::RecordMismatch => "record-mismatch",
            NotBorrowerReason::NotInJob => "not-in-job",
            NotBorrowerReason::HolderNotAncestor => "holder-not-ancestor",
            NotBorrowerReason::LockNotHeld => "lock-not-held",
        }
    }
}

/// Result of [`borrowed_check`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorrowedCheck {
    /// The description at the slot is the holder's borrowed one.
    Borrower,
    /// It is not.
    NotBorrower(NotBorrowerReason),
}

/// The borrower test for a process that may have inherited a borrowed
/// description: all three must hold. `FGOS_LOCK_FD` (`fgos_lock_fd`) names
/// exactly `slot`; the description at the slot (`slot_file`) is the lock
/// file (same dev:ino as `lock_path`); a non-blocking exclusive lock on it
/// succeeds (true for the description that holds the lock, false for a
/// sibling that opened the file itself while the owner holds it).
pub fn borrowed_check(
    slot_file: &File,
    lock_path: &Path,
    fgos_lock_fd: Option<&str>,
    slot: u32,
) -> BorrowedCheck {
    let names_slot = fgos_lock_fd
        .and_then(|value| value.rsplit_once(':'))
        .is_some_and(|(name, s)| !name.is_empty() && s.parse::<u32>().ok() == Some(slot));
    if !names_slot {
        return BorrowedCheck::NotBorrower(NotBorrowerReason::FdMissing);
    }
    let meta = match std::fs::metadata(lock_path) {
        Ok(meta) => meta,
        Err(_) => return BorrowedCheck::NotBorrower(NotBorrowerReason::NotALockFile),
    };
    let drv = driver::current();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let key = match fgos_process::facts::file_key(slot_file) {
            Ok(key) => key,
            Err(_) => return BorrowedCheck::NotBorrower(NotBorrowerReason::FdMissing),
        };
        if key != (meta.dev(), meta.ino()) {
            return BorrowedCheck::NotBorrower(NotBorrowerReason::InodeMismatch);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        if !drv.same_file(slot_file, lock_path) {
            return BorrowedCheck::NotBorrower(NotBorrowerReason::InodeMismatch);
        }
    }
    match drv.try_lock(slot_file, Mode::Ex) {
        Ok(TryLock::Locked) => {
            drop(Locked::new(drv, slot_file));
            BorrowedCheck::Borrower
        }
        Ok(TryLock::WouldBlock) => {
            BorrowedCheck::NotBorrower(NotBorrowerReason::LockNotHeldByDescription)
        }
        Err(_) => BorrowedCheck::NotBorrower(NotBorrowerReason::FdMissing),
    }
}

/// Is `resource` held exclusively? A fresh description tries a non-blocking
/// shared lock and closes at once, so a probe never obstructs a holder or
/// another probe. A lock file that does not exist is free.
pub fn probe(resource: &Resource) -> io::Result<Probe> {
    let drv = driver::current();
    if !drv.supported() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            drv.unsupported_detail(),
        ));
    }
    let file = match open_for_probe(&resource.path) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Probe::Free),
        Err(err) => return Err(err),
    };
    let answer = match drv.try_lock(&file, Mode::Sh)? {
        TryLock::Locked => {
            drv.unlock_private(&file);
            Probe::Free
        }
        TryLock::WouldBlock => Probe::Held,
    };
    drop(file);
    Ok(answer)
}

/// Read-write, and on Unix read-only where writing is refused (a sandbox whose state root is read-only):
/// `flock` takes a shared lock through either.
fn open_for_probe(path: &Path) -> io::Result<File> {
    match OpenOptions::new().read(true).write(true).open(path) {
        Err(err) if cfg!(unix) && probe_reopens_read_only(err.kind()) => File::open(path),
        opened => opened,
    }
}

/// The refusals of a read-write open that a read-only one can still pass.
fn probe_reopens_read_only(kind: io::ErrorKind) -> bool {
    matches!(
        kind,
        io::ErrorKind::ReadOnlyFilesystem | io::ErrorKind::PermissionDenied
    )
}

/// Who holds a lock on `resource`'s file.
pub fn holders(resource: &Resource) -> io::Result<HoldersList> {
    let file = File::open(&resource.path)?;
    Ok(driver::current().holders(&file))
}

/// [`holders`] of many lock files with one look at the process table, one answer per resource in order.
pub fn holders_many(resources: &[Resource]) -> Vec<io::Result<HoldersList>> {
    let paths: Vec<&Path> = resources.iter().map(|r| r.path.as_path()).collect();
    driver::current().holders_many(&paths)
}

/// What the driver guarantees for lock files in `dir`.
pub fn guarantee(dir: &Path) -> Guarantee {
    driver::current().guarantee(dir)
}

/// A lock a Node process took on a description it opened itself, kept as a
/// duplicate of that description beside the marks that bound which processes
/// can hold a copy. Node keeps its own descriptor for stdio and close; the
/// duplicate lets the drain and the release settle run here, in process.
/// Dropping it closes the duplicate and never settles: only
/// [`release_description`] does, and only a lock Node itself closed first.
/// On Windows the file is the handle [`lock_file_at`] opened, and a loan is a
/// duplicate of it that never unlocks.
#[derive(Debug)]
pub struct NodeLock {
    file: Option<File>,
    #[cfg_attr(not(unix), allow(dead_code))]
    mode: Mode,
    #[cfg_attr(not(unix), allow(dead_code))]
    kill_wait_ms: u64,
    since: Marks,
}

/// Result of [`lock_fd`] and [`lock_file_at`].
#[derive(Debug)]
pub enum LockFd {
    /// The kernel lock is held on the caller's description and the
    /// predecessor domain is empty.
    Acquired(NodeLock),
    /// Someone else holds it, or the predecessor domain could not be emptied.
    /// A kernel lock taken here stays on the caller's description: the
    /// caller closes it.
    Held {
        /// Which of the two conditions failed.
        reason: HeldReason,
        /// The predecessor domain for `PredecessorDomainNotEmpty`.
        domain: Option<Value>,
    },
    /// The wait elapsed.
    Timeout {
        /// Milliseconds waited.
        waited_ms: u64,
    },
    /// The driver cannot lock this description.
    Unavailable {
        /// Named reason.
        reason: UnavailableReason,
        /// Human detail.
        detail: String,
    },
}

/// Lock the description open on `fd` in `mode` and apply the predecessor rule
/// of the file behind it, as [`acquire`] does for a file this port opened.
/// The creation mark is taken before the lock, so no process created earlier
/// can hold a copy of the description.
///
/// # Safety
/// `fd` must be an open lock file descriptor that stays open for the whole
/// call and that no other thread closes meanwhile.
#[cfg(unix)]
pub unsafe fn lock_fd(
    fd: std::os::fd::RawFd,
    mode: Mode,
    wait: Wait,
    kill_wait_ms: u64,
    predecessor_kinds: &[String],
) -> LockFd {
    use std::os::fd::BorrowedFd;
    let file = match unsafe { BorrowedFd::borrow_raw(fd) }.try_clone_to_owned() {
        Ok(owned) => File::from(owned),
        Err(err) => {
            return LockFd::Unavailable {
                reason: UnavailableReason::IoError,
                detail: format!("duplicate fd {fd}: {err}"),
            }
        }
    };
    lock_opened(
        file,
        &format!("fd {fd}"),
        mode,
        wait,
        kill_wait_ms,
        predecessor_kinds,
    )
}

/// [`lock_fd`] for Windows, where a descriptor cannot cross from Node to the addon (each has its own C runtime):
/// this opens the lock file itself, with the sharing every other opener of it uses, and locks that handle. The
/// handle belongs to the returned [`NodeLock`], and so does the lock: a `LockFileEx` lock belongs to the process
/// that took it, which is the process of the caller.
#[cfg(windows)]
pub fn lock_file_at(
    path: &Path,
    mode: Mode,
    wait: Wait,
    kill_wait_ms: u64,
    predecessor_kinds: &[String],
) -> LockFd {
    let file = match open_lock_file(path) {
        Ok(file) => file,
        Err(err) => {
            return LockFd::Unavailable {
                reason: UnavailableReason::IoError,
                detail: format!("open {}: {err}", path.display()),
            }
        }
    };
    lock_opened(
        file,
        &path.display().to_string(),
        mode,
        wait,
        kill_wait_ms,
        predecessor_kinds,
    )
}

/// Lock `file`, the caller's description or a handle this port opened, and apply the
/// predecessor rule; `what` names it in diagnostics.
fn lock_opened(
    file: File,
    what: &str,
    mode: Mode,
    wait: Wait,
    kill_wait_ms: u64,
    predecessor_kinds: &[String],
) -> LockFd {
    let drv = driver::current();
    let unavailable = |reason, detail: String| LockFd::Unavailable { reason, detail };
    if !drv.supported() {
        return unavailable(
            UnavailableReason::UnsupportedPlatform,
            drv.unsupported_detail().to_string(),
        );
    }
    let opened_after = fgos_process::facts::creation_mark();
    match drv.file_guarantee(&file) {
        Ok(g) if !g.usable() => {
            return unavailable(UnavailableReason::UnsupportedFilesystem, g.notes.join("; "))
        }
        Ok(_) => {}
        Err(err) => {
            return unavailable(
                UnavailableReason::IoError,
                format!("filesystem of {what}: {err}"),
            )
        }
    }
    match lock_description(&file, mode, wait) {
        Ok(DescriptionLock::Locked) => {}
        Ok(DescriptionLock::Held) => {
            return LockFd::Held {
                reason: HeldReason::KernelLockHeld,
                domain: None,
            }
        }
        Ok(DescriptionLock::Timeout { waited_ms }) => return LockFd::Timeout { waited_ms },
        Err(err) => return unavailable(UnavailableReason::IoError, format!("lock {what}: {err}")),
    }
    let record = match drv.description_path(&file) {
        Ok(path) => predecessor::record_path(&path),
        Err(err) => {
            return unavailable(
                UnavailableReason::IoError,
                format!("cannot name the lock file behind {what}: {err}"),
            )
        }
    };
    if let Some(domain) = predecessor::disallowed_kind(&record, predecessor_kinds) {
        return LockFd::Held {
            reason: HeldReason::PredecessorDomainNotEmpty,
            domain: Some(domain),
        };
    }
    match predecessor::admit(&record, Duration::from_millis(kill_wait_ms)) {
        Admit::Proceed => LockFd::Acquired(NodeLock {
            file: Some(file),
            mode,
            kill_wait_ms,
            since: std::sync::Mutex::new((opened_after, opened_after)),
        }),
        Admit::NotEmpty { domain } => LockFd::Held {
            reason: HeldReason::PredecessorDomainNotEmpty,
            domain: Some(domain),
        },
    }
}

impl NodeLock {
    /// The lagged scan floor: the mark before which no other process held a copy.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn since(&self) -> Option<fgos_process::facts::CreationMark> {
        floor_of(&self.since)
    }

    /// Whether the duplicate is still open (not released or handed over).
    pub fn is_open(&self) -> bool {
        self.file.is_some()
    }

    /// Close the duplicate without settling; the description lives on in every
    /// process that still holds a copy.
    pub fn close(&mut self) {
        drop(self.file.take());
    }
}

#[cfg(unix)]
impl NodeLock {
    /// Record a completed handoff while this holder still excludes successors:
    /// `lock_path` must still be the file this description locks, and the
    /// recorded domain must be empty.
    pub fn clear_domain(&self, lock_path: &Path) -> io::Result<()> {
        let file = self
            .file
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the lock is closed"))?;
        if self.mode != Mode::Ex
            || borrowed_check(file, lock_path, Some("lease:3"), BORROW_SLOT)
                != BorrowedCheck::Borrower
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "clear requires the held exclusive description",
            ));
        }
        predecessor::clear(
            &predecessor::record_path(lock_path),
            Duration::from_millis(self.kill_wait_ms),
        )
    }
}

/// Settle the description of a lock Node closed its own descriptor of: close
/// the duplicate and, on Linux for an exclusive lock, end every escaped copy
/// and prove the lock gone, as [`release`] does for a [`Handle`].
pub fn release_description(lock: &mut NodeLock) -> Release {
    let Some(file) = lock.file.take() else {
        return Release::Released { killed: 0 };
    };
    // Windows: an explicit unlock is deterministic where the close that follows
    // depends on every copy of the file object being gone.
    #[cfg(windows)]
    driver::current().before_close(&file);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if lock.mode == Mode::Ex {
        return driver::flock::settle_release(file, Duration::from_millis(lock.kill_wait_ms));
    }
    drop(file);
    Release::Released { killed: 0 }
}

/// After the borrowing child `child_pid` exited: end whatever else still
/// holds the lock's description, apart from this process and the sibling
/// domains in `protected_roots`, and advance the lock's marks on success.
#[cfg(target_os = "linux")]
pub fn drain_borrowed_description(
    lock: &NodeLock,
    child_pid: u32,
    protected_roots: &[u32],
) -> Result<u32, driver::Leftovers> {
    let (Some(file), Some(floor)) = (lock.file.as_ref(), lock.since()) else {
        return Err(driver::Leftovers {
            killed: 0,
            foreign: false,
            pids: Vec::new(),
        });
    };
    let started = fgos_process::facts::creation_mark();
    let owner = std::process::id();
    let drained = driver::flock::drain_description(
        file,
        Some(child_pid),
        owner,
        Duration::from_millis(lock.kill_wait_ms),
        driver::flock::Reach::Since(floor),
        protected_roots,
        &[],
    );
    if drained.is_ok() {
        advance(&lock.since, started);
    }
    drained
}

#[cfg(all(test, target_os = "linux"))]
mod proof_tests {
    use super::*;

    /// A read-only mount cannot be made here, so the choice of refusals is proven alone; the file-mode case is
    /// `probe_reads_a_read_only_lock_file` in `tests/multiprocess.rs`.
    #[test]
    fn a_probe_reopens_read_only_after_a_read_only_mount_or_file_mode_refusal_only() {
        assert!(probe_reopens_read_only(io::ErrorKind::ReadOnlyFilesystem));
        assert!(probe_reopens_read_only(io::ErrorKind::PermissionDenied));
        assert!(!probe_reopens_read_only(io::ErrorKind::NotFound));
        assert!(!probe_reopens_read_only(io::ErrorKind::Other));
    }

    #[test]
    fn ffi_handover_retains_the_marks_the_owner_took_before_it_locked() {
        use std::os::fd::AsRawFd;
        let path = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ffi-reach-{}", std::process::id()));
        let resource = Resource::new("proof", &path);
        let floor = fgos_process::facts::creation_mark().unwrap();
        let owner = match acquire(&resource, Mode::Ex, Wait::Try, 2000) {
            Acquire::Acquired(h) => h,
            other => panic!("{other:?}"),
        };
        let loan = unsafe {
            BorrowedHandle::from_acquired_description(
                owner.file().as_raw_fd(),
                resource.clone(),
                2000,
                owner.since(),
                vec![],
            )
        }
        .unwrap();
        // The mark a lock carries is the full creation mark, never one rebuilt at handover.
        let carried = loan.as_ref().since().unwrap();
        assert!(carried.ticks >= floor.ticks);
        assert_eq!(carried, owner.since().unwrap());
        assert!(carried.last_pid.is_some());
        validate_quiescent(loan.as_ref()).unwrap();
        drop(loan);
        assert_eq!(probe(&resource).unwrap(), Probe::Held);
        drop(owner);
        assert_eq!(probe(&resource).unwrap(), Probe::Free);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_guarantee_of_a_local_directory_names_the_flock_driver_and_a_usable_exclusion() {
        let g = guarantee(&std::env::temp_dir());
        assert_eq!(g.driver, "flock");
        assert!(g.usable(), "{g:?}");
        assert_eq!(g.to_json()["holders"], "kernel");
    }

    #[test]
    fn a_handover_over_a_description_that_is_not_the_holders_is_refused_by_name() {
        use std::os::fd::AsRawFd;
        let (path, resource, file, mut lock) = node_lock("loan-mismatch");
        // A second description of the same file is a sibling: it can neither hold the lock nor be lent as the holder's.
        let sibling = open_lock_file(&path).unwrap();
        let refused = unsafe {
            BorrowedHandle::from_acquired_description(
                sibling.as_raw_fd(),
                resource.clone(),
                2000,
                lock.since(),
                vec![],
            )
        };
        assert_eq!(refused.unwrap_err().to_string(), "lock-resource-replaced");
        // The holder's own description is accepted and its marks travel with it.
        let loan = unsafe {
            BorrowedHandle::from_acquired_description(
                file.as_raw_fd(),
                resource,
                2000,
                lock.since(),
                vec![],
            )
        }
        .unwrap();
        assert_eq!(loan.as_ref().since(), lock.since());
        drop(loan);
        drop(file);
        assert_eq!(
            release_description(&mut lock),
            Release::Released { killed: 0 }
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn ffi_handover_does_not_skip_a_copy_created_before_the_loan() {
        use std::os::fd::AsRawFd;
        let path = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ffi-copy-{}", std::process::id()));
        let resource = Resource::new("proof", &path);
        let floor = fgos_process::facts::creation_mark().unwrap();
        let owner = match acquire(&resource, Mode::Ex, Wait::Try, 2000) {
            Acquire::Acquired(h) => h,
            other => panic!("{other:?}"),
        };
        let request = borrowed_request(
            &owner,
            &BorrowSpec {
                argv: vec!["sleep".into(), "30".into()],
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let mut child = spawn_mapped(&request, &[(FdSlot(BORROW_SLOT), owner.file())]).unwrap();
        // Cross a real clock tick: a handover-time floor would miss this copy.
        std::thread::sleep(Duration::from_millis(30));
        let loan = unsafe {
            BorrowedHandle::from_acquired_description(
                owner.file().as_raw_fd(),
                resource.clone(),
                25,
                Some(floor),
                vec![],
            )
        }
        .unwrap();
        let result = validate_quiescent(loan.as_ref());
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(
            matches!(result, Err(BorrowError::ForeignHolder { pids }) if pids.contains(&child.id()))
        );
        validate_quiescent(loan.as_ref()).unwrap();
        drop(loan);
        assert_eq!(probe(&resource).unwrap(), Probe::Held);
        drop(owner);
        std::fs::remove_file(path).unwrap();
    }

    fn node_lock(name: &str) -> (PathBuf, Resource, File, NodeLock) {
        use std::os::fd::AsRawFd;
        let path = fgos_process::test_support::temp_dir()
            .join(format!("fgos-node-lock-{name}-{}", std::process::id()));
        let file = open_lock_file(&path).unwrap();
        let lock = match unsafe { lock_fd(file.as_raw_fd(), Mode::Ex, Wait::Try, 2000, &[]) } {
            LockFd::Acquired(lock) => lock,
            other => panic!("{other:?}"),
        };
        let resource = Resource::new("proof", &path);
        (path, resource, file, lock)
    }

    #[test]
    fn a_lock_on_a_descriptor_the_caller_opened_holds_until_the_caller_closes_and_settles() {
        use std::os::fd::AsRawFd;
        let (path, resource, file, mut lock) = node_lock("plain");
        assert!(
            lock.since().unwrap().last_pid.is_some(),
            "the full creation mark is taken per acquire"
        );
        assert_eq!(probe(&resource).unwrap(), Probe::Held);
        // A second description of the same file is refused while the first is held.
        let other = open_lock_file(&path).unwrap();
        assert!(matches!(
            unsafe { lock_fd(other.as_raw_fd(), Mode::Ex, Wait::Try, 2000, &[]) },
            LockFd::Held {
                reason: HeldReason::KernelLockHeld,
                ..
            }
        ));
        drop(file);
        // The caller's close alone does not release: the duplicate still carries the lock.
        assert_eq!(probe(&resource).unwrap(), Probe::Held);
        assert_eq!(
            release_description(&mut lock),
            Release::Released { killed: 0 }
        );
        assert_eq!(probe(&resource).unwrap(), Probe::Free);
        assert_eq!(
            release_description(&mut lock),
            Release::Released { killed: 0 }
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn settling_a_released_node_lock_ends_a_copy_that_escaped_to_a_child() {
        let (path, resource, file, mut lock) = node_lock("escaped");
        // Hand the description to a child the way a spawn with the descriptor mapped does, then lose track of it.
        let request = MappedSpawn {
            argv: vec!["sleep".into(), "30".into()],
            env: vec![],
            clear_env: false,
            cwd: None,
            lead: MappedLead::Caller,
            stdio: [MappedStdio::Null; 3],
        };
        let mut escaped = spawn_mapped(&request, &[(FdSlot(BORROW_SLOT), &file)]).unwrap();
        drop(file);
        assert_eq!(probe(&resource).unwrap(), Probe::Held);
        assert!(
            matches!(release_description(&mut lock), Release::Released { killed } if killed >= 1),
            "the escaped copy is ended"
        );
        escaped.wait().unwrap();
        assert_eq!(probe(&resource).unwrap(), Probe::Free);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn old_or_unreadable_pid_marks_use_the_start_time_fallback_and_kill_holders() {
        for unreadable in [false, true] {
            let path = fgos_process::test_support::temp_dir().join(format!(
                "fgos-proof-fallback-{}-{unreadable}",
                std::process::id()
            ));
            let handle = match acquire(&Resource::new("proof", &path), Mode::Ex, Wait::Try, 2000) {
                Acquire::Acquired(h) => h,
                other => panic!("{other:?}"),
            };
            let mut mark = fgos_process::facts::creation_mark().unwrap();
            if unreadable {
                mark.last_pid = None;
            } else {
                mark.at -= Duration::from_secs(60);
            }
            assert!(fgos_process::facts::created_since(&mark).is_none());
            let request = borrowed_request(
                &handle,
                &BorrowSpec {
                    argv: vec!["sh".into(), "-c".into(), "sleep 30 &".into()],
                    ..Default::default()
                },
                None,
            )
            .unwrap();
            let mut child =
                spawn_mapped(&request, &[(FdSlot(BORROW_SLOT), handle.file())]).unwrap();
            wait_exited_unreaped(child.id()).unwrap();
            let killed = driver::current()
                .end_leftovers(
                    handle.file(),
                    child.id(),
                    Duration::from_secs(2),
                    Some(mark),
                    &[],
                    &[],
                )
                .unwrap();
            assert!(killed > 0);
            child.wait().unwrap();
            drop(handle);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn proof_boundary_keeps_processes_created_during_the_previous_proof_eligible() {
        let path = fgos_process::test_support::temp_dir()
            .join(format!("fgos-proof-boundary-{}", std::process::id()));
        let handle = match acquire(&Resource::new("proof", &path), Mode::Ex, Wait::Try, 2000) {
            Acquire::Acquired(h) => h,
            other => panic!("{other:?}"),
        };
        let first = fgos_process::facts::creation_mark().unwrap();
        handle.proven_alone_at(Some(first));
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .unwrap();
        let second = fgos_process::facts::creation_mark().unwrap();
        // Model an in-flight fork absent from proof two's table snapshot.
        handle.proven_alone_at(Some(second));
        let floor = handle.since().unwrap();
        assert_eq!(floor.at, first.at);
        if let Some(candidates) = fgos_process::facts::created_since(&floor) {
            assert!(candidates.iter().any(|r| r.pid.0 == child.id()));
        } else {
            assert!(fgos_process::facts::relations()
                .unwrap()
                .iter()
                .any(|r| r.pid.0 == child.id() && r.start_ticks >= floor.ticks));
        }
        // Failed or older concurrent proofs never advance or reverse the floor.
        handle.proven_alone_at(None);
        handle.proven_alone_at(Some(first));
        assert_eq!(handle.since().unwrap().at, first.at);
        child.kill().unwrap();
        child.wait().unwrap();
        drop(handle);
        std::fs::remove_file(path).unwrap();
    }
}
