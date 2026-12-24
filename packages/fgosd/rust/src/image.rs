//! What the guard and the worker both need of the machine around them: which file they run from and whether it
//! changed, their locks, their one log and the time.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use fgos_fgosd::files::{Machine, ProcessRef};
use fgos_holder_lock::{acquire, Acquire, Handle, Mode, Resource, Wait};
use fgos_process::facts::{self, ProcTuple};
use sha2::{Digest, Sha256};

/// The log is cut at this size; one older file is kept.
const LOG_CAP: u64 = 1024 * 1024;

/// The path this process was started by, taken once: the absolute one of the OS entry.
pub fn own_path() -> io::Result<PathBuf> {
    match std::env::args_os().next().map(PathBuf::from) {
        Some(path) if path.is_absolute() => Ok(path),
        _ => std::env::current_exe(),
    }
}

/// Digest of the image this process runs. Linux reads the running image itself, even when its path was replaced.
pub fn own_digest(path: &Path) -> io::Result<String> {
    if cfg!(target_os = "linux") {
        digest(Path::new("/proc/self/exe"))
    } else {
        digest(path)
    }
}

fn digest(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut chunk = vec![0; 64 * 1024];
    loop {
        match file.read(&mut chunk)? {
            0 => return Ok(format!("sha256:{:x}", hash.finalize())),
            read => hash.update(&chunk[..read]),
        }
    }
}

/// Size, time and file number: a hint that the digest must be taken again.
type Stamp = (u64, Option<SystemTime>, u64);

/// A file looked at again and again; its digest is taken only when the hint changes.
pub struct Watched {
    pub path: PathBuf,
    seen: Option<(Stamp, String)>,
}

impl Watched {
    pub fn new(path: PathBuf) -> Self {
        Self { path, seen: None }
    }

    /// The digest of the file now; `None` when it is missing or unreadable.
    pub fn digest(&mut self) -> Option<String> {
        let meta = std::fs::metadata(&self.path).ok()?;
        #[cfg(unix)]
        let number = std::os::unix::fs::MetadataExt::ino(&meta);
        #[cfg(not(unix))]
        let number = 0;
        let stamp = (meta.len(), meta.modified().ok(), number);
        if self.seen.as_ref().is_none_or(|(seen, _)| *seen != stamp) {
            self.seen = Some((stamp, digest(&self.path).ok()?));
        }
        self.seen.as_ref().map(|(_, digest)| digest.clone())
    }
}

/// The lock `name` of `fgosd`'s lock-registry rows, waiting up to `wait_ms`.
pub fn lock(machine: &Machine, name: &str, wait_ms: u64) -> Result<Handle, String> {
    let root = machine.lock_root();
    fgos_holder_lock::state_root::create_state_root(&root).map_err(|e| e.to_string())?;
    let resource = Resource::new(name, root.join(format!("{name}.lock")));
    match acquire(&resource, Mode::Ex, Wait::Ms(wait_ms), 0) {
        Acquire::Acquired(handle) => Ok(handle),
        other => Err(format!("{name}: {other:?}")),
    }
}

pub fn log_path(machine: &Machine) -> PathBuf {
    machine.dir().join("fgosd.log")
}

/// The log, open for appending; a full one is moved aside first, over the older one.
pub fn open_log(machine: &Machine) -> io::Result<File> {
    let path = log_path(machine);
    std::fs::create_dir_all(machine.dir())?;
    if std::fs::metadata(&path).is_ok_and(|meta| meta.len() >= LOG_CAP) {
        std::fs::rename(&path, machine.dir().join("fgosd.log.1"))?;
    }
    OpenOptions::new().append(true).create(true).open(path)
}

/// One line of the log; a log that cannot be written stops nothing.
pub fn log(machine: &Machine, line: &str) {
    if let Ok(mut file) = open_log(machine) {
        let _ = writeln!(file, "{} [{}] {line}", now_text(), std::process::id());
    }
}

/// Wall-clock text, for people only.
pub fn now_text() -> String {
    fgos_host_runtime::civil_time::format_system_time_utc(SystemTime::now())
}

/// Monotonic milliseconds since boot.
pub fn now_ms() -> u64 {
    facts::uptime_ms().expect("this platform has a monotonic clock")
}

pub fn process_ref(tuple: &ProcTuple) -> ProcessRef {
    ProcessRef {
        pid: tuple.pid.0,
        start_time: tuple.start_time.clone(),
    }
}
