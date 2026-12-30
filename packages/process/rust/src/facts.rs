//! Process facts: the judge over a recorded process tuple, and the reads it
//! needs (boot id, start time, PID namespace, lock holders, process scan).
//!
//! The judge is a pure function over a [`Record`], an [`Observer`] and a
//! [`ProcTable`]; every driver and every test feeds it the same way, so the
//! vector file `packages/process/contracts/process-facts.judge.v1.json` is
//! the only judgement table there is.

use std::collections::BTreeMap;
use std::fs::File;
use std::io;
use std::path::PathBuf;

use crate::platform::{self, ProcessPlatform};
use crate::ProcId;

/// What the judge says about a recorded process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The recorded process is the one running under that pid right now.
    Alive,
    /// It is gone: no such pid, a zombie, a reused pid, or a reboot.
    Dead,
    /// Nothing can be proven from here: another host or namespace, a
    /// record without a pid, or a start time that cannot be read.
    Unknown,
}

/// The identity of a live process as this platform observed it. Every field
/// is known; a record read back from disk is a [`Record`] instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcTuple {
    /// The host the process was observed on.
    pub host: String,
    /// Boot id of the kernel the process runs under; `None` on Windows,
    /// which has no boot id (the creation time stands in for it).
    pub boot_id: Option<String>,
    /// PID namespace id (`pid:[<inode>]` on Linux, `none` where there are
    /// no namespaces).
    pub pid_ns: String,
    /// The pid inside that namespace.
    pub pid: ProcId,
    /// Start time as the OS reports it, kept as the exact string the driver
    /// read so two readers compare bytes, never parsed numbers.
    pub start_time: String,
}

impl ProcTuple {
    /// The same identity as a record, for the judge and for writing to disk.
    pub fn to_record(&self) -> Record {
        Record {
            host: Some(self.host.clone()),
            boot_id: self.boot_id.clone(),
            pid_ns: Some(self.pid_ns.clone()),
            pid: Some(self.pid),
            start_time: Some(self.start_time.clone()),
            anchor: None,
        }
    }
}

/// A process identity as recorded on disk. Any field may be missing (an old
/// or corrupt record); the judge answers `Unknown` rather than guessing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    /// `host` of the tuple, when the record carries one.
    pub host: Option<String>,
    /// `bootId` of the tuple, when the record carries one.
    pub boot_id: Option<String>,
    /// `pidNs` of the tuple; absent on records written before namespaces
    /// were recorded.
    pub pid_ns: Option<String>,
    /// `pid` of the tuple; absent when missing, null, zero or not a number.
    pub pid: Option<ProcId>,
    /// `startTime` (or the older `processStartTime`) of the tuple.
    pub start_time: Option<String>,
    /// For a process inside another PID namespace: the host tuple of that
    /// namespace's init. When the anchor is dead the whole namespace is.
    pub anchor: Option<Box<Record>>,
}

impl Record {
    /// Read a record from its JSON object, the same way the Node leaf reads
    /// it: `processStartTime` (the field name records carried before the
    /// tuple existed) is read as `startTime`, a numeric start time as its
    /// decimal text; a `pid` that is not a positive integer that fits a pid
    /// reads as absent; a boot id that is empty, or the `unknown-boot` text
    /// a writer puts down when it could not read its own, reads as absent
    /// (it names no boot, so it must never read as a different one).
    pub fn from_json(value: &serde_json::Value) -> Record {
        let text = |key: &str| value.get(key).and_then(|v| v.as_str()).map(String::from);
        let scalar_text = |v: &serde_json::Value| match v {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Number(n) => Some(n.to_string()),
            _ => None,
        };
        let pid = value
            .get("pid")
            .and_then(|v| {
                v.as_u64().or_else(|| {
                    v.as_f64()
                        .filter(|f| f.fract() == 0.0 && *f >= 0.0)
                        .map(|f| f as u64)
                })
            })
            .filter(|p| *p > 0 && *p <= u64::from(u32::MAX))
            .map(|p| ProcId(p as u32));
        let anchor = value
            .get("anchor")
            .filter(|a| a.is_object())
            .map(|a| Box::new(Record::from_json(a)));
        Record {
            host: text("host"),
            boot_id: text("bootId").filter(|b| !b.is_empty() && b != "unknown-boot"),
            pid_ns: text("pidNs"),
            pid,
            start_time: value
                .get("startTime")
                .and_then(scalar_text)
                .or_else(|| value.get("processStartTime").and_then(scalar_text)),
            anchor,
        }
    }

    /// The record as a JSON object, with only the fields that are known.
    pub fn to_json(&self) -> serde_json::Value {
        let mut object = serde_json::Map::new();
        if let Some(host) = &self.host {
            object.insert("host".into(), host.as_str().into());
        }
        if let Some(boot_id) = &self.boot_id {
            object.insert("bootId".into(), boot_id.as_str().into());
        }
        if let Some(pid_ns) = &self.pid_ns {
            object.insert("pidNs".into(), pid_ns.as_str().into());
        }
        if let Some(pid) = self.pid {
            object.insert("pid".into(), pid.0.into());
        }
        if let Some(start_time) = &self.start_time {
            object.insert("startTime".into(), start_time.as_str().into());
        }
        if let Some(anchor) = &self.anchor {
            object.insert("anchor".into(), anchor.to_json());
        }
        serde_json::Value::Object(object)
    }
}

/// Who is judging: the facts of the process that runs the judge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observer {
    /// The observer's host name.
    pub host: String,
    /// `None` when this platform has no boot id; the boot check is then skipped.
    pub boot_id: Option<String>,
    /// The observer's PID namespace id.
    pub pid_ns: String,
    /// Whether the observer lives in the initial PID namespace. Outside it,
    /// a record without a namespace is never judged (it may belong to a
    /// host process this observer cannot see).
    pub in_init_pid_ns: bool,
}

/// Why a process's start time could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnreadableCause {
    /// The platform has no way to read it (no `/proc`, an unparseable stat line).
    DriverMissing,
    /// The OS refused the read.
    Permission,
    /// The read did not finish in time.
    Timeout,
}

/// One look at a pid in the process table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Observed {
    /// No such pid.
    Absent,
    /// The pid exists but the process has exited (state `Z` or `X`).
    Zombie,
    /// A running process with the start time the OS reports for it.
    Live { start_time: String },
    /// The pid may exist but its facts cannot be read.
    Unreadable(UnreadableCause),
}

/// A process table the judge can look pids up in. The platform is one; a
/// test's fake table is another.
pub trait ProcTable {
    /// One look at `pid` in this table.
    fn observe(&self, pid: ProcId) -> Observed;
}

/// The current platform seen as a [`ProcTable`].
pub struct PlatformTable<'a>(pub &'a dyn ProcessPlatform);

impl ProcTable for PlatformTable<'_> {
    fn observe(&self, pid: ProcId) -> Observed {
        self.0.observe(pid)
    }
}

/// The id the Linux reader writes when it cannot read its pid namespace link.
pub const UNREADABLE_PID_NS: &str = "unknown";

/// Whether two pid namespace ids name the same namespace. An unreadable id
/// names nothing, so it is never the same as another unreadable one.
pub(crate) fn same_pid_ns(a: &str, b: &str) -> bool {
    a == b && a != UNREADABLE_PID_NS
}

/// Judge `record` as `observer`, looking pids up in `procs`.
///
/// Order of the checks (each vector in the contract file pins one row):
/// another host, or another PID namespace, says nothing about this table
/// (a dead anchor is the one exception: the namespace died with it); an
/// observer outside the initial namespace never judges a record without a
/// namespace; a recorded boot id that differs from the running kernel's is
/// a reboot; a record without a pid proves nothing; then the table decides:
/// absent or zombie is dead, a matching start time is alive, a different
/// one is a reused pid, an unreadable one is unknown.
pub fn judge(record: &Record, observer: &Observer, procs: &dyn ProcTable) -> Verdict {
    if let Some(host) = &record.host {
        if host != &observer.host {
            return Verdict::Unknown;
        }
    }
    match &record.pid_ns {
        Some(pid_ns) if !same_pid_ns(pid_ns, &observer.pid_ns) => {
            return match &record.anchor {
                Some(anchor) if judge(anchor, observer, procs) == Verdict::Dead => Verdict::Dead,
                _ => Verdict::Unknown,
            };
        }
        None if !observer.in_init_pid_ns => return Verdict::Unknown,
        _ => {}
    }
    if let (Some(recorded), Some(current)) = (&record.boot_id, &observer.boot_id) {
        if recorded != current {
            return Verdict::Dead;
        }
    }
    let Some(pid) = record.pid else {
        return Verdict::Unknown;
    };
    match procs.observe(pid) {
        Observed::Absent | Observed::Zombie => Verdict::Dead,
        Observed::Unreadable(_) => Verdict::Unknown,
        Observed::Live { start_time } => match &record.start_time {
            Some(recorded) if *recorded == start_time => Verdict::Alive,
            Some(_) => Verdict::Dead,
            None => Verdict::Unknown,
        },
    }
}

/// Judge `record` from this process, on this platform.
pub fn judge_here(record: &Record) -> Verdict {
    let platform = platform::current();
    judge(record, &platform.observer(), &PlatformTable(platform))
}

/// Boot id of the running kernel; `None` where the platform has none.
pub fn boot_id() -> Option<String> {
    platform::current().boot_id()
}

/// One look at `pid` on this platform.
pub fn observe(pid: ProcId) -> Observed {
    platform::current().observe(pid)
}

/// The PID namespace this process runs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PidNs {
    /// `pid:[<inode>]` on Linux; `none` where the platform has no
    /// namespaces; `unknown` when Linux refused the read.
    pub id: String,
    /// Whether this is the initial namespace. `false` when unknown, so a
    /// sandboxed observer never cleans a host record by accident.
    pub is_initial: bool,
}

/// The PID namespace of this process.
pub fn pid_ns() -> PidNs {
    platform::current().pid_ns()
}

/// The host name as this platform reports it.
pub fn host() -> String {
    platform::current().host()
}

/// The observer facts of this process.
pub fn observer() -> Observer {
    platform::current().observer()
}

/// The full identity of a live `pid` on this host; `None` when it is absent,
/// a zombie or unreadable.
pub fn identity_of(pid: ProcId) -> Option<ProcTuple> {
    platform::current().identity_of(pid)
}

/// The identity of a child this process spawned and has not reaped yet, a zombie included: a fast
/// child keeps its identity even when it ended before it was read. See
/// [`platform::ProcessPlatform::child_identity`].
pub fn identity_of_child(pid: ProcId) -> Option<ProcTuple> {
    platform::current().child_identity(pid)
}

/// The identity of this process.
pub fn self_identity() -> Option<ProcTuple> {
    identity_of(ProcId(std::process::id()))
}

/// `(device, inode)` of an open file: the key a kernel lock is listed under.
pub fn file_key(file: &File) -> io::Result<(u64, u64)> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = file.metadata()?;
        Ok((meta.dev(), meta.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "file keys are not readable on this platform",
        ))
    }
}

/// Who holds a kernel lock on the file `(dev, ino)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holders {
    /// Every process whose open descriptions carry a lock on the file, as
    /// far as this observer may read: another user's descriptors are not
    /// readable without privilege, so a holder running as another user is
    /// not listed (the kernel still refuses the lock to a contender).
    List(Vec<ProcTuple>),
    /// The platform cannot list lock holders.
    Unlistable,
}

/// The processes holding a kernel lock on the file `(dev, ino)` (Linux:
/// every `lock:` line under `/proc/*/fdinfo/*`).
pub fn lock_holders(dev: u64, ino: u64) -> Holders {
    platform::current().lock_holders(dev, ino)
}

/// [`lock_holders`] of many files at once, one answer per file in order. One
/// pass over the process table where the platform scans it, so the cost does
/// not grow with the number of files.
pub fn lock_holders_many(files: &[(u64, u64)]) -> Vec<Holders> {
    platform::current().lock_holders_many(files)
}

/// [`lock_holders`] restricted to `pids`: only their descriptor tables are
/// read. A caller that knows every possible holder is among `pids` gets the
/// same answer without reading every process on the host.
pub fn lock_holders_among(dev: u64, ino: u64, pids: &[ProcId]) -> Holders {
    platform::current().lock_holders_among(dev, ino, pids)
}

/// A visible process with an open descriptor for a file. Diagnostic snapshot
/// only: absence does not establish quiescence or ownership.
#[derive(Debug, Clone)]
pub struct FileUser {
    /// Process identity, rechecked after reading the descriptor table.
    pub identity: ProcTuple,
    /// Executable path when readable.
    pub exe: Option<std::path::PathBuf>,
}

/// Read-only visible users of `(device, inode)`, including descriptors without
/// kernel locks. Unreadable/hidden processes are omitted; unsupported OSes
/// return `None`. Never use this diagnostic snapshot to authorize mutation.
pub fn file_users(dev: u64, ino: u64) -> Option<Vec<FileUser>> {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::file_users(dev, ino)
    }
    #[cfg(target_os = "macos")]
    {
        crate::platform::macos::file_users(dev, ino)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (dev, ino);
        None
    }
}

/// Milliseconds since the machine started, the time asleep included (Linux `CLOCK_BOOTTIME`, macOS
/// `CLOCK_MONOTONIC`, Windows `GetTickCount64`): one monotonic clock every process of a boot reads alike, so a
/// value written by one process is comparable in another under the same boot. `None` where it cannot be read.
pub fn uptime_ms() -> Option<u64> {
    #[cfg(unix)]
    {
        #[cfg(target_os = "linux")]
        const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;
        #[cfg(not(target_os = "linux"))]
        const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;
        let mut now: libc::timespec = unsafe { std::mem::zeroed() };
        // SAFETY: clock_gettime only fills the value owned here.
        if unsafe { libc::clock_gettime(CLOCK, &mut now) } != 0 {
            return None;
        }
        Some(now.tv_sec as u64 * 1_000 + now.tv_nsec as u64 / 1_000_000)
    }
    #[cfg(windows)]
    {
        // SAFETY: GetTickCount64 has no preconditions.
        Some(unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() })
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

/// The file to read for the image this process runs, `started_as` being the path it was started by. Linux can
/// still open the running image after that path was replaced; elsewhere the path is all there is.
pub fn running_image(started_as: &std::path::Path) -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        let _ = started_as;
        crate::platform::linux::running_image()
    }
    #[cfg(not(target_os = "linux"))]
    {
        started_as.to_path_buf()
    }
}

/// Total and available bytes of the filesystem holding a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskSpace {
    pub total_bytes: u64,
    /// Bytes an unprivileged process can still write.
    pub free_bytes: u64,
}

/// Disk total and free bytes of the filesystem holding `path` (`statvfs`), as one fact. `None` where this
/// platform has no reader or the path cannot be read: "unknown".
pub fn disk_space(path: &std::path::Path) -> Option<DiskSpace> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
        let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: `c_path` is a valid NUL-terminated string and `stat` is a writable statvfs.
        if unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) } != 0 {
            return None;
        }
        let unit = stat.f_frsize as u64;
        Some(DiskSpace {
            total_bytes: (stat.f_blocks as u64).saturating_mul(unit),
            free_bytes: (stat.f_bavail as u64).saturating_mul(unit),
        })
    }
    #[cfg(windows)]
    {
        crate::platform::windows::disk_space(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        None
    }
}

/// One filesystem as seen from a path: `id` is equal for two paths on the same filesystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Volume {
    pub id: u64,
    pub space: DiskSpace,
}

/// The filesystem holding `path`, or the one that would hold it: a path that does not exist yet is read at its
/// nearest existing ancestor. `None` when unknown.
pub fn volume_of(path: &std::path::Path) -> Option<Volume> {
    let existing = path.ancestors().find(|p| p.exists())?;
    let space = disk_space(existing)?;
    #[cfg(unix)]
    let id = std::os::unix::fs::MetadataExt::dev(&std::fs::metadata(existing).ok()?);
    #[cfg(not(unix))]
    let id = 0;
    Some(Volume { id, space })
}

/// The least free bytes among the filesystems holding `paths`, as `probe` reads them; `None` when none is known.
pub fn lowest_free_bytes(
    paths: &[std::path::PathBuf],
    probe: &dyn Fn(&std::path::Path) -> Option<Volume>,
) -> Option<u64> {
    paths
        .iter()
        .filter_map(|path| probe(path))
        .map(|volume| volume.space.free_bytes)
        .min()
}

/// The machine's 1-minute load average, to read a slow step against how busy the machine was. `None` where this
/// platform has no reader.
pub fn load_average_1m() -> Option<f64> {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::load_average_1m()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// User plus system CPU seconds of every child this process has waited for, and of their waited descendants
/// (`getrusage(RUSAGE_CHILDREN)`): the delta around one waited child is the CPU its whole tree spent. `None` where
/// this platform has no reader.
pub fn children_cpu_seconds() -> Option<f64> {
    #[cfg(unix)]
    {
        let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
        if unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, &mut usage) } != 0 {
            return None;
        }
        let seconds = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1_000_000.0;
        Some(seconds(usage.ru_utime) + seconds(usage.ru_stime))
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// Memory the machine can hand out without swapping (`MemAvailable`), in bytes. `None` where this platform has
/// no reader: "unknown", which never holds anything.
pub fn memory_available_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::memory_available_bytes()
    }
    #[cfg(target_os = "macos")]
    {
        crate::platform::macos::memory_available_bytes()
    }
    #[cfg(windows)]
    {
        crate::platform::windows::memory_available_bytes()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        None
    }
}

/// The home directory the account database names for the user this process runs as, whatever the environment says
/// (Unix `getpwuid_r`, Windows `GetUserProfileDirectoryW`). `None` when the database does not answer.
pub fn account_home() -> Option<PathBuf> {
    #[cfg(unix)]
    {
        crate::platform::unix_account_home()
    }
    #[cfg(windows)]
    {
        crate::platform::windows::account_home()
    }
    #[cfg(not(any(unix, windows)))]
    {
        None
    }
}

/// Bytes of memory only the process `pid` holds (Linux: the private pages of `smaps_rollup`; macOS:
/// `ri_phys_footprint`; Windows: `PrivateUsage`). `None` when the OS does not answer.
pub fn private_bytes(pid: ProcId) -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::private_bytes(pid)
    }
    #[cfg(target_os = "macos")]
    {
        crate::platform::macos::private_bytes(pid)
    }
    #[cfg(windows)]
    {
        crate::platform::windows::private_bytes(pid)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = pid;
        None
    }
}

/// User plus system CPU seconds the process `pid` itself has used so far. `None` when the OS does not answer.
pub fn cpu_seconds(pid: ProcId) -> Option<f64> {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::cpu_seconds(pid)
    }
    #[cfg(target_os = "macos")]
    {
        crate::platform::macos::cpu_seconds(pid)
    }
    #[cfg(windows)]
    {
        crate::platform::windows::cpu_seconds(pid)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = pid;
        None
    }
}

/// One resource's "some" pressure line: the share of time at least one task waited for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PressureReading {
    /// Mean percent over the last 300 seconds, as the kernel keeps it.
    pub avg300: f64,
    /// Total waited microseconds since boot; two readings give the mean of the time between them
    /// ([`mean_pressure_percent`]).
    pub total_us: u64,
}

/// How hard the machine is waiting. Each resource is `None` when it cannot be read ("unknown", never 0).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MachinePressure {
    pub disk: Option<PressureReading>,
    pub memory: Option<PressureReading>,
    pub cpu: Option<PressureReading>,
}

/// The kernel's pressure readings (Linux). Every part is `None` off Linux, when the kernel has pressure
/// accounting off, or when a line does not parse.
pub fn machine_pressure() -> MachinePressure {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::machine_pressure()
    }
    #[cfg(not(target_os = "linux"))]
    {
        MachinePressure::default()
    }
}

/// Mean percent of the time between two [`PressureReading::total_us`] readings spent waiting, `interval` apart.
/// `None` for a zero interval or a total that went backwards (a reboot between the readings).
pub fn mean_pressure_percent(
    earlier_total_us: u64,
    later_total_us: u64,
    interval: std::time::Duration,
) -> Option<f64> {
    let waited = later_total_us.checked_sub(earlier_total_us)?;
    let interval_us = interval.as_micros();
    (interval_us > 0).then(|| (waited as f64 * 100.0 / interval_us as f64).min(100.0))
}

/// What this machine is made of; each part is `None` where it cannot be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hardware {
    /// Logical processors.
    pub cores: Option<u64>,
    pub cpu_model: Option<String>,
    pub memory_total_bytes: Option<u64>,
    /// Model of the disk holding the asked path.
    pub disk_model: Option<String>,
    /// Size of that whole disk.
    pub disk_size_bytes: Option<u64>,
}

/// The hardware of this machine and of the disk holding `path` (Linux; every part is `None` elsewhere).
pub fn hardware(path: &std::path::Path) -> Hardware {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::hardware(path)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        Hardware::default()
    }
}

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

/// Why a start must wait, from measured facts and floors: the first floor not met, naming the measured value and
/// the floor. A fact that is unknown, or a floor of 0, never holds. Pure, so one rule serves every door.
pub fn capacity_hold_from(
    memory_available: Option<u64>,
    memory_floor_mb: u64,
    disk_free: Option<u64>,
    disk_floor_gb: u64,
) -> Option<String> {
    if let Some(available) = memory_available {
        if memory_floor_mb > 0 && available < memory_floor_mb.saturating_mul(MIB) {
            return Some(format!(
                "held-low-memory: {} MiB available, floor {} MiB",
                available / MIB,
                memory_floor_mb
            ));
        }
    }
    if let Some(free) = disk_free {
        if disk_floor_gb > 0 && free < disk_floor_gb.saturating_mul(GIB) {
            return Some(format!(
                "held-low-disk: {} GiB free, floor {} GiB",
                free / GIB,
                disk_floor_gb
            ));
        }
    }
    None
}

/// [`capacity_hold_from`] over this machine's facts now: memory, and the disk holding `path`.
pub fn capacity_hold(
    path: &std::path::Path,
    memory_floor_mb: u64,
    disk_floor_gb: u64,
) -> Option<String> {
    capacity_hold_from(
        memory_available_bytes(),
        memory_floor_mb,
        disk_space(path).map(|d| d.free_bytes),
        disk_floor_gb,
    )
}

#[cfg(test)]
mod capacity_hold_tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn windows_reads_available_memory_and_the_disk_space_of_a_directory() {
        assert!(memory_available_bytes().is_some_and(|bytes| bytes > 0));
        let space = disk_space(&std::env::temp_dir()).expect("the temp volume answers");
        assert!(space.total_bytes > 0 && space.free_bytes <= space.total_bytes);
        assert!(disk_space(std::path::Path::new("Z:\\no\\such\\volume")).is_none());
    }

    #[test]
    fn a_floor_not_met_holds_naming_the_measured_value_and_the_floor() {
        let low_mem = capacity_hold_from(Some(512 * MIB), 2048, Some(100 * GIB), 20);
        assert_eq!(
            low_mem.as_deref(),
            Some("held-low-memory: 512 MiB available, floor 2048 MiB")
        );
        let low_disk = capacity_hold_from(Some(8192 * MIB), 2048, Some(5 * GIB), 20);
        assert_eq!(
            low_disk.as_deref(),
            Some("held-low-disk: 5 GiB free, floor 20 GiB")
        );
    }

    #[test]
    fn unknown_facts_and_zero_floors_and_met_floors_never_hold() {
        assert_eq!(capacity_hold_from(None, 2048, None, 20), None);
        assert_eq!(capacity_hold_from(Some(0), 0, Some(0), 0), None);
        assert_eq!(
            capacity_hold_from(Some(4096 * MIB), 2048, Some(50 * GIB), 20),
            None
        );
    }
}

/// Paths some process has bound a unix socket to (Linux: the kernel socket table). `None` where there is no
/// such table, so nothing can be judged from it. Probing by connecting is no substitute: a listener may take
/// the first connection for itself.
pub fn bound_unix_socket_paths() -> Option<std::collections::BTreeSet<String>> {
    #[cfg(target_os = "linux")]
    {
        crate::platform::linux::bound_unix_socket_paths()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// One process's place in the process tree at the moment it was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relation {
    /// The process.
    pub pid: ProcId,
    /// Its parent (Linux `ppid`).
    pub parent: u32,
    /// Its process group.
    pub group: u32,
    /// Its session id (Linux `session`).
    pub session: u32,
    /// Its controlling terminal device number; 0 means none (Linux `tty_nr`).
    pub tty_nr: i64,
    /// The foreground process group of its controlling terminal (Linux `tpgid`); -1 or 0 when it
    /// has none. Every process on one terminal reads the same value.
    pub tty_foreground_group: i64,
    /// Start time in clock ticks since boot (Linux `starttime`): a process
    /// created later never has a smaller value.
    pub start_ticks: u64,
    /// Process state letter (Linux `state`, field 3); `?` where the platform
    /// gives none: the process was alive when read, nothing more is known.
    pub state: char,
}

impl Relation {
    /// `Z` or `X`: the process is a corpse or gone, nothing runs there.
    pub fn is_gone(&self) -> bool {
        matches!(self.state, 'Z' | 'X')
    }
}

/// Now, in the unit and clock of [`Relation::start_ticks`]: clock ticks of
/// the boot-time clock (Linux `CLOCK_BOOTTIME` / `USER_HZ`, the clock a
/// process's `starttime` is taken from). A process created after this call
/// returns has `start_ticks` no smaller than the value returned. `None`
/// where the platform has no such clock.
pub fn boot_ticks_now() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: sysconf and clock_gettime only fill values owned here.
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        let mut now: libc::timespec = unsafe { std::mem::zeroed() };
        if hz <= 0 || unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut now) } != 0 {
            return None;
        }
        let nanos = now.tv_sec as u128 * 1_000_000_000 + now.tv_nsec as u128;
        Some((nanos * hz as u128 / 1_000_000_000) as u64)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// A point in process-creation order: every process created after it has a
/// `start_ticks` no smaller than `ticks` and, unless the pid space wrapped
/// all the way around since, a pid in the cyclic range after `last_pid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreationMark {
    /// The last pid the kernel allocated in this process's pid namespace,
    /// read first; `None` where unreadable.
    pub last_pid: Option<u32>,
    /// [`boot_ticks_now`] read after `last_pid`, less one tick.
    pub ticks: u64,
    /// When the mark was taken, to bound how far allocation can have run.
    pub at: std::time::Instant,
}

/// Take a [`CreationMark`] now; `None` where the platform has no boot clock.
pub fn creation_mark() -> Option<CreationMark> {
    let at = std::time::Instant::now();
    let last_pid = platform::current().last_pid();
    let ticks = boot_ticks_now()?.saturating_sub(1);
    Some(CreationMark {
        last_pid,
        ticks,
        at,
    })
}

/// The processes that can have been created after `mark`, without reading
/// every process: listed pids in the cyclic pid range after the mark's last
/// pid, read in allocation order. The kernel hands out pids cyclically, so
/// a process created later can only fall outside that range if the pid
/// space wrapped all the way round since the mark. That is ruled out only
/// while fewer than `pid_max` pids can have been allocated: the mark must be
/// younger than `pid_max / ALLOCATION_RATE_BOUND` seconds. `None` when that
/// window has passed, the range cannot be read, or `/proc` is not this
/// process's pid namespace; the caller then reads every process.
pub fn created_since(mark: &CreationMark) -> Option<Vec<Relation>> {
    platform::current().created_since(mark)
}

/// Pid allocations per second no host reaches (a fork, even one refused after
/// its pid was allocated, costs microseconds of kernel work per CPU); bounds
/// the age of a mark that [`created_since`] trusts.
pub const ALLOCATION_RATE_BOUND: u64 = 4_000_000;

/// Fields following the comm name, shared by all Linux stat readers.
pub(crate) fn proc_stat_fields(line: &str) -> Option<std::str::SplitWhitespace<'_>> {
    Some(line[line.rfind(')')? + 1..].split_whitespace())
}

/// Parent, group and start time of every process this observer can read,
/// from one pass over the process table (Linux). `None` where the platform
/// has no such pass. A process that exits during the pass is left out.
pub fn relations() -> Option<Vec<Relation>> {
    platform::current().relations()
}

/// Parent, group and start time of the one process `pid`, from a single stat
/// read (Linux); `None` where the platform has no such read or `pid` is gone.
pub fn relation_of(pid: ProcId) -> Option<Relation> {
    platform::current().relation_of(pid)
}

/// The kernel's short command name of the one process `pid` (Linux `comm`:
/// the executable's name, or the title the process set, cut to 15 bytes);
/// `None` where the platform has no such read or `pid` is gone.
pub fn command_name_of(pid: ProcId) -> Option<String> {
    platform::current().command_name_of(pid)
}

/// The start time of a process in the parts its OS keeps, so a caller can name a process by them
/// without parsing the string form in [`ProcTuple::start_time`] or inventing a third one. `Display`
/// is that string form, exactly: decimal ticks, decimal FILETIME, or `"{sec}.{usec:06}"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartTime {
    /// Linux: `starttime` of `/proc/<pid>/stat`, in clock ticks since boot.
    Ticks(u64),
    /// Windows: the process creation FILETIME (100 ns units).
    FileTime(u64),
    /// macOS: wall-clock start as seconds and microseconds.
    Timeval { sec: u64, usec: u64 },
}

impl std::fmt::Display for StartTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartTime::Ticks(ticks) => write!(f, "{ticks}"),
            StartTime::FileTime(filetime) => write!(f, "{filetime}"),
            StartTime::Timeval { sec, usec } => write!(f, "{sec}.{usec:06}"),
        }
    }
}

/// The start time text of a [`ProcTuple`] as the ticks a [`Relation`] reports (`Relation::start_ticks`): Linux clock
/// ticks as they are, macOS `"{sec}.{usec}"` as microseconds. `None` for text that is neither (Windows FILETIME is
/// a plain number too, but no relation reports it).
pub fn start_ticks_of(start_time: &str) -> Option<u64> {
    match start_time.split_once('.') {
        Some((sec, usec)) => {
            Some(sec.parse::<u64>().ok()?.checked_mul(1_000_000)? + usec.parse::<u64>().ok()?)
        }
        None => start_time.parse().ok(),
    }
}

/// The typed start time of `pid`; `None` where the platform cannot read it or
/// `pid` is gone. Linux answers a zombie like a live process (the stat read
/// does); Windows answers `None` once the process has been signalled.
pub fn start_time_of(pid: ProcId) -> Option<StartTime> {
    platform::current().start_time_of(pid)
}

/// The typed start time of this process.
pub fn self_start_time() -> Option<StartTime> {
    start_time_of(ProcId(std::process::id()))
}

/// The terminal window size `(cols, rows)` behind the standard input of `pid` (Linux): `/proc/<pid>/fd/0` is
/// opened without becoming a controlling terminal, must be a terminal, and is asked `TIOCGWINSZ`. `None` when
/// stdin is a pipe, a file or `/dev/null`, the size is zero, the process is gone or unreadable, or the platform
/// has no such read.
pub fn stdin_window_size(pid: ProcId) -> Option<(u16, u16)> {
    platform::current().stdin_window_size(pid)
}

#[cfg(windows)]
pub use crate::platform::windows::{open_verified, WaitHandle};

/// The pid of `pid` in each PID namespace it is visible in, outermost first (Linux `NSpid`): one entry when
/// it lives in this namespace alone, more when it sits inside namespaces of its own, where the last entry is its
/// pid there. `None` where the platform has no such read or `pid` is gone.
pub fn ns_pids_of(pid: ProcId) -> Option<Vec<u32>> {
    platform::current().ns_pids_of(pid)
}

/// The `NSpid` list of a `/proc/<pid>/status` text.
pub fn parse_ns_pids(status: &str) -> Option<Vec<u32>> {
    let line = status.lines().find_map(|l| l.strip_prefix("NSpid:"))?;
    Some(
        line.split_whitespace()
            .filter_map(|n| n.parse().ok())
            .collect(),
    )
}

/// The command name of a `/proc/<pid>/stat` line: the text between the first
/// `(` and the last `)`, so a name holding spaces or parentheses stays whole.
pub fn parse_command_name(line: &str) -> Option<&str> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    (close > open).then(|| &line[open + 1..close])
}

/// The fields of one `/proc/<pid>/stat` line that process facts use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stat {
    /// Process state letter (field 3); `Z` and `X` mean nothing runs there.
    pub state: char,
    pub parent: u32,
    pub group: u32,
    pub session: u32,
    pub tty_nr: i64,
    /// Foreground process group of the controlling terminal (field 8).
    pub tty_foreground_group: i64,
    /// User plus system CPU time in clock ticks (fields 14 and 15).
    pub cpu_ticks: u64,
    /// Start time in clock ticks since boot (field 22).
    pub start_ticks: u64,
}

impl Stat {
    #[cfg(target_os = "linux")]
    pub(crate) fn is_gone(&self) -> bool {
        matches!(self.state, 'Z' | 'X')
    }
}

/// The one `/proc/<pid>/stat` parser: fields are counted from the last `)`,
/// so a command name with spaces or parentheses cannot shift them.
pub(crate) fn parse_stat(line: &str) -> Option<Stat> {
    let mut fields = proc_stat_fields(line)?;
    Some(Stat {
        state: fields.next()?.chars().next()?,
        parent: fields.next()?.parse().ok()?,
        group: fields.next()?.parse().ok()?,
        session: fields.next()?.parse().ok()?,
        tty_nr: fields.next()?.parse().ok()?,
        tty_foreground_group: fields.next()?.parse().ok()?,
        cpu_ticks: fields
            .nth(5)?
            .parse::<u64>()
            .ok()?
            .saturating_add(fields.next()?.parse().ok()?),
        start_ticks: fields.nth(6)?.parse().ok()?,
    })
}

/// Parent, group, session, terminal, state and start time from one `/proc/<pid>/stat` line.
pub fn parse_relation(pid: ProcId, line: &str) -> Option<Relation> {
    let stat = parse_stat(line)?;
    Some(Relation {
        pid,
        parent: stat.parent,
        group: stat.group,
        session: stat.session,
        tty_nr: stat.tty_nr,
        tty_foreground_group: stat.tty_foreground_group,
        start_ticks: stat.start_ticks,
        state: stat.state,
    })
}

/// What [`scan`] reads for each process.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanFilter {
    /// Environment variables to copy into each view's `env_subset`.
    pub env_keys: Vec<String>,
    /// Whether the scanning process itself is listed.
    pub include_self: bool,
}

/// One process as [`scan`] saw it. A field that could not be read is `None`
/// (or missing from `env_subset`) and named in `unreadable`, never dropped
/// silently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcView {
    /// Effective uid on platforms that expose it; unknown remains explicit.
    pub effective_uid: Option<u32>,
    /// The pid the process was found under.
    pub pid: ProcId,
    /// The process's identity; `None` when its start time could not be read
    /// (another user's process under a restricted `/proc`), in which case
    /// `unreadable` says so. It is still a process, never dropped from the
    /// scan.
    pub tuple: Option<ProcTuple>,
    /// The executable it runs. On Windows a process that cannot be opened
    /// carries only the bare image file name its snapshot entry listed.
    pub exe: Option<PathBuf>,
    /// Its argument vector.
    pub cmdline: Option<Vec<String>>,
    /// Its working directory.
    pub cwd: Option<PathBuf>,
    /// The environment variables [`ScanFilter::env_keys`] asked for, of
    /// those the process has.
    pub env_subset: BTreeMap<String, String>,
    /// `"<field>: <os error>"` for every read that failed.
    pub unreadable: Vec<String>,
}

/// Result of a process scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scan {
    /// One view per process in the table, identified or not; zombies are
    /// left out (nothing runs there).
    Views(Vec<ProcView>),
    /// The platform cannot enumerate processes with these facts.
    Unsupported,
}

/// Every live process on this host with the facts a quiescence check needs.
pub fn scan(filter: &ScanFilter) -> Scan {
    platform::current().scan(filter)
}

/// The facts [`scan`] reads, for the one process `pid`; `None` where nothing runs there or the platform cannot read them.
pub fn view_of(pid: ProcId, filter: &ScanFilter) -> Option<ProcView> {
    platform::current().view_of(pid, filter)
}

/// Split a Windows command line into its arguments by the rules of
/// `CommandLineToArgvW`: the program name ends at the next quote (or at white
/// space when unquoted) with no escapes; after it, white space separates
/// arguments, `2n` backslashes before a quote give `n` backslashes and toggle
/// quoting, `2n+1` give `n` backslashes and a literal quote, a doubled quote
/// inside quotes is one literal quote, and other backslashes are literal. A
/// NUL ends the line.
pub fn split_command_line(wide: &[u16]) -> Vec<String> {
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    let end = wide.iter().position(|c| *c == 0).unwrap_or(wide.len());
    let line = &wide[..end];
    let is_space = |c: u16| c == b' ' as u16 || c == b'\t' as u16;
    let mut args = Vec::new();
    let mut i = 0;
    while i < line.len() && is_space(line[i]) {
        i += 1;
    }
    let mut program = Vec::new();
    if line.get(i) == Some(&QUOTE) {
        i += 1;
        while i < line.len() && line[i] != QUOTE {
            program.push(line[i]);
            i += 1;
        }
        i = (i + 1).min(line.len());
    } else {
        while i < line.len() && !is_space(line[i]) {
            program.push(line[i]);
            i += 1;
        }
    }
    if program.is_empty() && i >= line.len() {
        return args;
    }
    args.push(String::from_utf16_lossy(&program));
    loop {
        while i < line.len() && is_space(line[i]) {
            i += 1;
        }
        if i >= line.len() {
            return args;
        }
        let mut arg: Vec<u16> = Vec::new();
        let mut in_quotes = false;
        while i < line.len() && (in_quotes || !is_space(line[i])) {
            let mut slashes = 0;
            while i < line.len() && line[i] == SLASH {
                slashes += 1;
                i += 1;
            }
            if i < line.len() && line[i] == QUOTE {
                arg.extend(std::iter::repeat_n(SLASH, slashes / 2));
                if slashes % 2 == 1 {
                    arg.push(QUOTE);
                } else if in_quotes && line.get(i + 1) == Some(&QUOTE) {
                    arg.push(QUOTE);
                    i += 1;
                } else {
                    in_quotes = !in_quotes;
                }
                i += 1;
            } else {
                arg.extend(std::iter::repeat_n(SLASH, slashes));
                if i < line.len() {
                    arg.push(line[i]);
                    i += 1;
                }
            }
        }
        args.push(String::from_utf16_lossy(&arg));
    }
}

/// The user identity [`ProcView::effective_uid`] carries on Windows for this
/// process: a 32-bit digest of the token's user SID, so two processes of one
/// user compare equal. Two users that collide compare equal too, which only
/// ever makes a quiescence check stricter. `None` where it cannot be read or
/// the platform has no such digest.
pub fn self_effective_uid() -> Option<u32> {
    #[cfg(windows)]
    {
        crate::platform::windows::user_digest_of(ProcId(std::process::id()))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Parse one `/proc/<pid>/stat` line into `(state, start_time)`. The
/// command name sits in parentheses and may hold spaces, so fields are
/// counted from the last `)`: state is the first field after it, start
/// time the twentieth.
pub fn parse_proc_stat(line: &str) -> Option<(char, String)> {
    let stat = parse_stat(line)?;
    Some((stat.state, StartTime::Ticks(stat.start_ticks).to_string()))
}

// Linux kernel lock facts belong to process, not a lock policy adapter.
#[cfg(target_os = "linux")]
pub use crate::platform::linux::{locked_fds, own_lock_token, proc_self_pid, LockEntry, LockedFd};

#[cfg(test)]
mod tests {
    #[test]
    fn a_windows_command_line_splits_by_the_argv_rules() {
        let split = |line: &str| -> Vec<String> {
            super::split_command_line(&line.encode_utf16().collect::<Vec<_>>())
        };
        assert_eq!(
            split(r#""C:\Program Files\fgos\fgos.exe" run --dir "D:\my work" x"#),
            [
                "C:\\Program Files\\fgos\\fgos.exe",
                "run",
                "--dir",
                "D:\\my work",
                "x"
            ]
        );
        assert_eq!(
            split(r#"node a\\b "c\\" d"#),
            ["node", "a\\\\b", "c\\", "d"]
        );
        assert_eq!(split(r#"p "a\"b" "x ""y"" z""#), ["p", "a\"b", "x \"y\" z"]);
        assert_eq!(split(r#"p a\\"b c" d"#), ["p", "a\\b c", "d"]);
        assert_eq!(split("  "), Vec::<String>::new());
        assert_eq!(split(""), Vec::<String>::new());
        assert_eq!(split("prog\tone  two\0ignored"), ["prog", "one", "two"]);
    }

    use super::*;

    /// A child that already exited but is not reaped keeps its identity for its spawner, while
    /// `identity_of` and the judge still count it as not live.
    #[cfg(unix)]
    #[test]
    fn unreaped_fast_child_keeps_its_identity() {
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = ProcId(child.id());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while observe(pid) != Observed::Zombie {
            assert!(
                std::time::Instant::now() < deadline,
                "the child never exited"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(identity_of(pid), None, "a zombie is not live");
        let tuple = identity_of_child(pid).expect("zombie identity");
        assert_eq!(tuple.pid, pid);
        assert!(!tuple.start_time.is_empty());
        assert_eq!(judge_here(&tuple.to_record()), Verdict::Dead);
        assert!(child.wait().unwrap().success());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn one_process_is_read_alone_with_its_parent_and_a_gone_pid_is_none() {
        let me = relation_of(ProcId(std::process::id())).expect("this process is readable");
        // SAFETY: getppid has no preconditions.
        assert_eq!(me.parent, unsafe { libc::getppid() } as u32);
        assert!(me.start_ticks > 0);
        // SAFETY: getsid has no preconditions.
        assert_eq!(me.session, unsafe { libc::getsid(0) } as u32);
        let mut child = std::process::Command::new("sleep")
            .arg("1")
            .spawn()
            .unwrap();
        let pid = child.id();
        child.kill().unwrap();
        child.wait().unwrap();
        assert_eq!(relation_of(ProcId(pid)), None);
        // The scan view of the same process names its argv and the variables asked for.
        let view = view_of(
            ProcId(std::process::id()),
            &ScanFilter {
                env_keys: vec!["PATH".into()],
                include_self: true,
            },
        )
        .expect("this process is readable");
        assert!(view.cmdline.is_some_and(|argv| !argv.is_empty()));
        assert!(view.env_subset.contains_key("PATH"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_process_started_after_boot_ticks_now_has_no_smaller_start() {
        let before = boot_ticks_now().expect("boot clock");
        let mut child = std::process::Command::new("sleep")
            .arg("1")
            .spawn()
            .unwrap();
        let start = relations()
            .unwrap()
            .into_iter()
            .find(|r| r.pid.0 == child.id())
            .map(|r| r.start_ticks);
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(start.expect("child listed") >= before);
    }

    #[test]
    fn parses_parent_group_terminal_and_start_from_a_stat_line_with_spaces_in_comm() {
        let line = "4242 (weird) name (x)) S 100 4242 77 34816 4243 4194304 0 0 0 0 1 2 0 0 20 0 1 0 987654 1 2 3";
        assert_eq!(
            parse_relation(ProcId(4242), line),
            Some(Relation {
                pid: ProcId(4242),
                parent: 100,
                group: 4242,
                session: 77,
                tty_nr: 34816,
                tty_foreground_group: 4243,
                start_ticks: 987654,
                state: 'S'
            })
        );
        assert_eq!(parse_relation(ProcId(1), "1 (x) S 0"), None);
        let zombie = parse_relation(
            ProcId(9),
            "9 (dead) Z 100 9 77 0 9 4194304 0 0 0 0 1 2 0 0 20 0 1 0 55 1 2 3",
        )
        .expect("zombie line");
        assert!(zombie.is_gone() && !parse_relation(ProcId(4242), line).unwrap().is_gone());
    }

    #[test]
    fn parses_state_and_start_time_from_a_stat_line_with_spaces_in_comm() {
        let line = "4242 (weird) name (x)) S 100 4242 77 34816 4242 4194304 0 0 0 0 1 2 0 0 20 0 1 0 987654 1 2 3";
        assert_eq!(parse_proc_stat(line), Some(('S', "987654".to_string())));
    }

    #[test]
    fn reads_the_pid_in_every_namespace_from_a_status_text() {
        assert_eq!(
            parse_ns_pids("Name:\tx\nNSpid:\t4242\t17\t1\nNgid:\t0\n"),
            Some(vec![4242, 17, 1])
        );
        assert_eq!(parse_ns_pids("NSpid:\t7\n"), Some(vec![7]));
        assert_eq!(parse_ns_pids("Name:\tx\n"), None);
        assert_eq!(
            ns_pids_of(ProcId(std::process::id())).map(|ns| ns.len()),
            cfg!(target_os = "linux").then_some(1)
        );
    }

    #[test]
    fn reads_the_command_name_with_spaces_and_parentheses_whole() {
        assert_eq!(
            parse_command_name("4242 (weird) name (x)) S 100"),
            Some("weird) name (x)")
        );
        assert_eq!(parse_command_name("1 (omp) S 0"), Some("omp"));
        assert_eq!(parse_command_name("no parenthesis"), None);
        #[cfg(target_os = "linux")]
        assert!(!command_name_of(ProcId(std::process::id()))
            .expect("this process is readable")
            .is_empty());
    }

    #[test]
    fn rejects_a_truncated_stat_line() {
        assert_eq!(parse_proc_stat("12 (sh) S 1 12"), None);
        assert_eq!(parse_proc_stat("no parenthesis"), None);
    }

    #[test]
    fn record_from_json_applies_the_legacy_field_and_rejects_bad_pids() {
        let legacy =
            Record::from_json(&serde_json::json!({ "pid": 4242, "processStartTime": "100" }));
        assert_eq!(legacy.pid, Some(ProcId(4242)));
        assert_eq!(legacy.start_time.as_deref(), Some("100"));
        for bad in [
            serde_json::json!({ "pid": "abc" }),
            serde_json::json!({ "pid": 0 }),
            serde_json::json!({ "pid": null }),
            serde_json::json!({ "pid": 4294967296u64 }),
            serde_json::json!({ "pid": 1.5 }),
            serde_json::json!({}),
        ] {
            assert_eq!(Record::from_json(&bad).pid, None, "{bad}");
        }
        assert_eq!(
            Record::from_json(&serde_json::json!({ "pid": 4242.0 })).pid,
            Some(ProcId(4242)),
            "an integral float is the integer it prints as"
        );
        assert_eq!(
            Record::from_json(&serde_json::json!({ "startTime": 100 }))
                .start_time
                .as_deref(),
            Some("100"),
            "a numeric start time compares by its text"
        );
    }

    #[test]
    fn a_boot_id_that_names_no_boot_reads_as_absent() {
        assert_eq!(
            Record::from_json(&serde_json::json!({ "bootId": "unknown-boot" })).boot_id,
            None
        );
        assert_eq!(
            Record::from_json(&serde_json::json!({ "bootId": "" })).boot_id,
            None
        );
        assert_eq!(
            Record::from_json(&serde_json::json!({ "bootId": "b1" }))
                .boot_id
                .as_deref(),
            Some("b1")
        );
    }

    #[test]
    fn mean_pressure_is_the_waited_share_of_the_interval_and_unknown_when_it_cannot_be() {
        let second = std::time::Duration::from_secs(1);
        assert_eq!(mean_pressure_percent(1_000, 251_000, second), Some(25.0));
        assert_eq!(mean_pressure_percent(0, 1, std::time::Duration::ZERO), None);
        assert_eq!(mean_pressure_percent(10, 9, second), None);
    }

    #[test]
    fn record_json_round_trips() {
        let record = Record {
            host: Some("h1".into()),
            boot_id: Some("b1".into()),
            pid_ns: Some("pid:[1]".into()),
            pid: Some(ProcId(7)),
            start_time: Some("100".into()),
            anchor: Some(Box::new(Record {
                pid: Some(ProcId(1)),
                ..Record::default()
            })),
        };
        assert_eq!(Record::from_json(&record.to_json()), record);
    }
}
