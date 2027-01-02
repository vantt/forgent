//! Fair mode: an exclusive lock that is granted first come, first served across processes.
//!
//! `flock` and `LockFileEx` promise no order among waiters, and a polling lock lets a writer that releases and asks
//! again win over the ones that sleep. So here no two waiters ever wait for the same lock. Each one takes a numbered
//! ticket file and locks it for as long as it waits and holds. It then waits for the lock of the next lower ticket
//! that exists, so every lock has one waiter. The number is one more than the highest ticket present, chosen and
//! locked under a short guard lock; the guard is the only contended lock, held for one directory listing and one
//! file creation, and it keeps no order.
//!
//! A place is left by removing its ticket, on release and on a timeout. A killed process leaves its ticket: the
//! kernel drops its lock, and the successor removes the file and goes on to the next lower one, so a dead or
//! departed waiter never lets its successor pass the holder in front of it. A stopped (not killed) process holds up
//! everyone behind it until their deadlines.
//!
//! The queue carries no rank, predecessor domain or borrowing: it is for short critical sections that spawn nothing.
//! Its directory holds only what this module writes and must not be removed while the resource lives.

use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::driver::{self, LockDriver, TryLock};
use crate::port::{HoldersList, Mode};

/// The longest pause between two tries. Each lock has one waiter, so a short pause costs little and bounds the time
/// a hand-over takes.
const MAX_PAUSE: Duration = Duration::from_millis(1);

/// A queue for one resource, kept in the directory `dir`.
#[derive(Debug, Clone)]
pub struct FairQueue {
    dir: PathBuf,
}

/// Why no place was given. The queue holds nothing for the caller.
#[derive(Debug)]
pub enum FairError {
    /// The deadline passed; the ticket, if one was taken, is removed.
    Timeout {
        waited_ms: u64,
    },
    /// This platform or filesystem gives no kernel exclusion.
    Unsupported(String),
    Io(io::Error),
}

impl std::fmt::Display for FairError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timeout { waited_ms } => write!(f, "lock-timeout: waited {waited_ms} ms"),
            Self::Unsupported(why) => write!(f, "lock-unsupported: {why}"),
            Self::Io(error) => write!(f, "lock-io-failed: {error}"),
        }
    }
}

impl std::error::Error for FairError {}

impl From<io::Error> for FairError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A place in the queue; dropping it leaves the queue.
#[derive(Debug)]
pub struct FairPlace {
    path: PathBuf,
    number: u64,
    // Closed after the file is removed: `drop` runs before the fields are dropped.
    file: File,
}

impl Drop for FairPlace {
    fn drop(&mut self) {
        // A file that stays is what a killed owner leaves, which the successor handles.
        let _ = remove(&self.path);
        driver::current().before_close(&self.file);
    }
}

fn open_shared(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn highest_below(tickets: &Path, limit: u64) -> io::Result<Option<u64>> {
    let mut found = None;
    for entry in fs::read_dir(tickets)? {
        let number = entry?.file_name().to_str().and_then(|n| n.parse().ok());
        found = found.max(number.filter(|n| *n < limit));
    }
    Ok(found)
}

/// Poll until `file` is locked or `deadline` passes.
fn lock_by(
    drv: &dyn LockDriver,
    file: &File,
    started: Instant,
    deadline: Instant,
) -> Result<(), FairError> {
    let mut pause = Duration::from_micros(50);
    loop {
        if drv.try_lock(file, Mode::Ex)? == TryLock::Locked {
            return Ok(());
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(FairError::Timeout {
                waited_ms: started.elapsed().as_millis() as u64,
            });
        }
        std::thread::sleep(pause.min(deadline - now));
        pause = (pause * 2).min(MAX_PAUSE);
    }
}

impl FairQueue {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn tickets(&self) -> PathBuf {
        self.dir.join("tickets")
    }

    /// The processes holding the place at the front of the queue, for a refusal to name them; `None` when the
    /// queue is empty or its front place left meanwhile.
    pub fn front_holders(&self) -> Option<HoldersList> {
        let tickets = self.tickets();
        let numbers = fs::read_dir(&tickets).ok()?.filter_map(|entry| {
            let name = entry.ok()?.file_name();
            name.to_str()?.parse::<u64>().ok()
        });
        let front = File::open(tickets.join(numbers.min()?.to_string())).ok()?;
        Some(driver::current().holders(&front))
    }

    /// Take a place at the back of the queue and wait, at most `wait`, until every place taken before it has left.
    pub fn acquire(&self, wait: Duration) -> Result<FairPlace, FairError> {
        let started = Instant::now();
        let place = self.join(started, started + wait)?;
        self.turn(&place, started, started + wait)?;
        Ok(place)
    }

    fn join(&self, started: Instant, deadline: Instant) -> Result<FairPlace, FairError> {
        let drv = driver::current();
        if !drv.supported() {
            return Err(FairError::Unsupported(drv.unsupported_detail().into()));
        }
        let guarantee = drv.guarantee(&self.dir);
        if !guarantee.usable() {
            return Err(FairError::Unsupported(guarantee.notes.join("; ")));
        }
        let tickets = self.tickets();
        fs::create_dir_all(&tickets)?;
        let guard = open_shared(&self.dir.join("guard.lock"))?;
        lock_by(drv, &guard, started, deadline)?;
        let place = (|| {
            let number = highest_below(&tickets, u64::MAX)?.unwrap_or(0) + 1;
            let path = tickets.join(number.to_string());
            let file = open_shared(&path)?;
            let place = FairPlace { path, number, file };
            // Nothing waits for the highest ticket before the guard is left, so this is free.
            lock_by(drv, &place.file, started, deadline)?;
            Ok(place)
        })();
        // The guard is never shared or lent, so it may be unlocked at once, also for a copy a fork holds.
        drv.unlock_private(&guard);
        place
    }

    fn turn(
        &self,
        place: &FairPlace,
        started: Instant,
        deadline: Instant,
    ) -> Result<(), FairError> {
        let drv = driver::current();
        let tickets = self.tickets();
        while let Some(before) = highest_below(&tickets, place.number)? {
            let path = tickets.join(before.to_string());
            let file = match OpenOptions::new().read(true).write(true).open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            lock_by(drv, &file, started, deadline)?;
            // Still there only if its owner died; a number is not given again while a higher ticket exists.
            remove(&path)?;
            drv.before_close(&file);
        }
        Ok(())
    }
}
