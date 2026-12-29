//! Linux driver: `/proc` for facts, pidfd for signalling.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use super::{as_pid_t, unix_hostname, ProcessPlatform};
use crate::control::{self, Signal, SignalOutcome};
use crate::facts::{
    self, CreationMark, Holders, Observed, PidNs, ProcTuple, ProcView, Relation, Scan, ScanFilter,
    StartTime, UnreadableCause, Verdict,
};
use crate::{FdSlot, ProcId};

/// The inode number of the initial PID namespace, fixed by the kernel
/// (`PROC_PID_INIT_INO`), so "am I in the initial namespace" is one compare.
const INIT_PID_NS: &str = "pid:[4026531836]";

/// The Linux driver: facts from `/proc`, signals through a pidfd.
pub struct Linux;

impl Linux {
    /// Pass-1 scan view of one process, or `None` when nothing runs there.
    /// Returns any empty `cmdline`/`environ` paths that still need a settle
    /// pass when `exe` is readable.
    fn view_once(
        &self,
        pid: ProcId,
        filter: &ScanFilter,
        host: &str,
        boot_id: &Option<String>,
        pid_ns: &str,
    ) -> Option<(ProcView, Option<PendingSettle>)> {
        let mut unreadable = Vec::new();
        let tuple = match self.observe(pid) {
            Observed::Live { start_time } => Some(ProcTuple {
                host: host.to_string(),
                boot_id: boot_id.clone(),
                pid_ns: pid_ns.to_string(),
                pid,
                start_time,
            }),
            // Exited, or gone while the scan ran: nothing is running there.
            Observed::Zombie | Observed::Absent => return None,
            // A process this observer may not look at is still a process:
            // it stays in the list, named by what could not be read.
            Observed::Unreadable(cause) => {
                unreadable.push(format!("stat: {cause:?}"));
                None
            }
        };
        let base = PathBuf::from(format!("/proc/{}", pid.0));
        Some(read_view_from_dir(&base, pid, tuple, filter, unreadable))
    }

    fn scan_pids(&self, pids: &[ProcId], filter: &ScanFilter) -> Vec<ProcView> {
        let (host, boot_id, pid_ns) = (self.host(), self.boot_id(), self.pid_ns().id);
        let mut views = Vec::with_capacity(pids.len());
        let mut pending = Vec::new();
        for pid in pids {
            if let Some((view, maybe_pending)) =
                self.view_once(*pid, filter, &host, &boot_id, &pid_ns)
            {
                let view_index = views.len();
                views.push(view);
                if let Some(mut entry) = maybe_pending {
                    entry.view_index = view_index;
                    pending.push(entry);
                }
            }
        }
        settle_pending(&mut views, pending, &filter.env_keys, EXEC_SETTLE);
        views
    }
}

impl ProcessPlatform for Linux {
    fn host(&self) -> String {
        unix_hostname()
    }

    /// Read once: the boot id never changes while this process runs.
    fn boot_id(&self) -> Option<String> {
        static BOOT_ID: OnceLock<Option<String>> = OnceLock::new();
        BOOT_ID
            .get_or_init(|| {
                fs::read_to_string("/proc/sys/kernel/random/boot_id")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .clone()
    }

    /// Read once: fgOS never unshares its pid namespace in a process that
    /// judges (the gate is a separate process), so the link cannot move.
    fn pid_ns(&self) -> PidNs {
        static PID_NS: OnceLock<PidNs> = OnceLock::new();
        PID_NS
            .get_or_init(|| match fs::read_link("/proc/self/ns/pid") {
                Ok(link) => {
                    let id = link.to_string_lossy().into_owned();
                    let is_initial = id == INIT_PID_NS;
                    PidNs { id, is_initial }
                }
                Err(_) => PidNs {
                    id: "unknown".to_string(),
                    is_initial: false,
                },
            })
            .clone()
    }

    fn child_identity(&self, pid: ProcId) -> Option<ProcTuple> {
        let stat = read_stat(pid.0).ok()?;
        Some(ProcTuple {
            host: self.host(),
            boot_id: self.boot_id(),
            pid_ns: self.pid_ns().id,
            pid,
            start_time: StartTime::Ticks(stat.start_ticks).to_string(),
        })
    }

    fn observe(&self, pid: ProcId) -> Observed {
        let Some(raw) = as_pid_t(pid) else {
            return Observed::Absent;
        };
        match read_stat(pid.0) {
            Ok(stat) if stat.is_gone() => Observed::Zombie,
            Ok(stat) => Observed::Live {
                start_time: StartTime::Ticks(stat.start_ticks).to_string(),
            },
            Err(err) => classify_stat_error(err.kind(), pid_exists(raw)),
        }
    }

    fn lock_holders(&self, dev: u64, ino: u64) -> Holders {
        let mut holders = Vec::new();
        for pid in proc_pids() {
            // Another user's descriptors cannot be read without privilege,
            // and a process that exits mid-read is not a holder: both read
            // as "does not hold".
            if holds_lock_on(pid, dev, ino).unwrap_or(false) {
                if let Some(tuple) = self.identity_of(pid) {
                    holders.push(tuple);
                }
            }
        }
        Holders::List(holders)
    }

    fn lock_holders_many(&self, files: &[(u64, u64)]) -> Vec<Holders> {
        let wanted: BTreeSet<(u64, u64)> = files.iter().copied().collect();
        let mut held: BTreeMap<(u64, u64), Vec<ProcTuple>> = BTreeMap::new();
        for pid in proc_pids() {
            // As in `lock_holders`: a process that cannot be read holds nothing.
            let Ok(fds) = scan_locked(&[pid], true, |key| wanted.contains(&key)) else {
                continue;
            };
            for (key, fd) in fds {
                let tuples = held.entry(key).or_default();
                if tuples.last().is_none_or(|last| last.pid != pid) {
                    tuples.push(fd.identity);
                }
            }
        }
        files
            .iter()
            .map(|key| Holders::List(held.get(key).cloned().unwrap_or_default()))
            .collect()
    }

    fn lock_holders_among(&self, dev: u64, ino: u64, pids: &[ProcId]) -> Holders {
        let mut holders = Vec::new();
        for pid in pids {
            if holds_lock_on(*pid, dev, ino).unwrap_or(false) {
                if let Some(tuple) = self.identity_of(*pid) {
                    holders.push(tuple);
                }
            }
        }
        Holders::List(holders)
    }

    fn relations(&self) -> Option<Vec<Relation>> {
        let proc_dir = File::open("/proc").ok()?;
        let pids = proc_pids();
        if pids.is_empty() {
            return None;
        }
        let mut buf = [0u8; 4096];
        Some(
            pids.into_iter()
                .filter_map(|pid| read_relation(&proc_dir, pid, &mut buf))
                .collect(),
        )
    }

    fn relation_of(&self, pid: ProcId) -> Option<Relation> {
        facts::parse_relation(
            pid,
            &fs::read_to_string(format!("/proc/{}/stat", pid.0)).ok()?,
        )
    }

    fn start_time_of(&self, pid: ProcId) -> Option<StartTime> {
        read_stat(pid.0)
            .ok()
            .map(|stat| StartTime::Ticks(stat.start_ticks))
    }

    fn stdin_window_size(&self, pid: ProcId) -> Option<(u16, u16)> {
        use std::os::fd::AsRawFd;
        use std::os::unix::fs::OpenOptionsExt;
        let tty = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
            .open(format!("/proc/{}/fd/0", pid.0))
            .ok()?;
        // SAFETY: isatty only inspects an open descriptor.
        if unsafe { libc::isatty(tty.as_raw_fd()) } != 1 {
            return None;
        }
        // SAFETY: an all-zero winsize is valid plain data.
        let mut size: libc::winsize = unsafe { std::mem::zeroed() };
        // SAFETY: `size` is a valid winsize for TIOCGWINSZ; the descriptor is open.
        let rc = unsafe { libc::ioctl(tty.as_raw_fd(), libc::TIOCGWINSZ, &mut size) };
        (rc == 0 && size.ws_col > 0 && size.ws_row > 0).then_some((size.ws_col, size.ws_row))
    }

    fn command_name_of(&self, pid: ProcId) -> Option<String> {
        facts::parse_command_name(&fs::read_to_string(format!("/proc/{}/stat", pid.0)).ok()?)
            .map(str::to_owned)
    }

    fn ns_pids_of(&self, pid: ProcId) -> Option<Vec<u32>> {
        facts::parse_ns_pids(&fs::read_to_string(format!("/proc/{}/status", pid.0)).ok()?)
    }

    fn last_pid(&self) -> Option<u32> {
        fs::read_to_string("/proc/sys/kernel/ns_last_pid")
            .ok()?
            .trim()
            .parse()
            .ok()
    }

    fn created_since(&self, mark: &CreationMark) -> Option<Vec<Relation>> {
        let floor = mark.last_pid?;
        let pid_max: u64 = fs::read_to_string("/proc/sys/kernel/pid_max")
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let window = std::time::Duration::from_secs_f64(
            pid_max as f64 / facts::ALLOCATION_RATE_BOUND as f64,
        );
        if mark.at.elapsed() >= window {
            return None;
        }
        // /proc must list this pid namespace, the one ns_last_pid reads.
        proc_self_pid().ok()?;
        let proc_dir = File::open("/proc").ok()?;
        let mut buf = [0u8; 4096];
        let last = self.last_pid()?;
        let span = if last >= floor {
            u64::from(last - floor)
        } else {
            pid_max.saturating_sub(u64::from(floor)) + u64::from(last)
        };
        if span <= 4096 {
            // Few allocations since the mark: probe each pid allocated after
            // it, up to the cursor, instead of listing every process. Thread
            // ids share the pid space; only thread-group leaders are kept.
            let mut out = Vec::new();
            let mut pid = floor;
            while pid != last {
                pid = if u64::from(pid) + 1 >= pid_max {
                    1
                } else {
                    pid + 1
                };
                if let Some((relation, leader)) =
                    read_relation_and_leader(&proc_dir, ProcId(pid), &mut buf)
                {
                    if leader {
                        out.push(relation);
                    }
                }
            }
            return Some(out);
        }
        // List first, then read the cursor again: a pid listed here was
        // allocated no later than that read.
        let pids = proc_pids();
        let last = self.last_pid()?;
        let after = |pid: u32| {
            if last >= floor {
                pid > floor && pid <= last
            } else {
                pid > floor || pid <= last
            }
        };
        Some(
            pids.into_iter()
                .filter(|pid| after(pid.0))
                .filter_map(|pid| read_relation(&proc_dir, pid, &mut buf))
                .collect(),
        )
    }

    fn scan(&self, filter: &ScanFilter) -> Scan {
        let own = ProcId(std::process::id());
        let pids: Vec<ProcId> = proc_pids()
            .into_iter()
            .filter(|pid| *pid != own || filter.include_self)
            .collect();
        Scan::Views(self.scan_pids(&pids, filter))
    }

    fn view_of(&self, pid: ProcId, filter: &ScanFilter) -> Option<ProcView> {
        self.scan_pids(&[pid], filter).into_iter().next()
    }

    fn signal_by_identity(&self, tuple: &ProcTuple, sig: Signal) -> SignalOutcome {
        let observer = self.observer();
        if let Some(outcome) = control::out_of_scope(tuple, &observer) {
            return outcome;
        }
        let Some(raw) = as_pid_t(tuple.pid) else {
            return SignalOutcome::NotFound;
        };
        // SAFETY: pidfd_open takes a pid and flags; the descriptor is closed below.
        let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, raw, 0 as libc::c_uint) };
        if pidfd < 0 {
            let err = io::Error::last_os_error();
            return match err.raw_os_error() {
                // A kernel without pidfd, or a seccomp filter that refuses it:
                // check and kill, with the reuse window that implies.
                Some(libc::ENOSYS) | Some(libc::EPERM) => {
                    control::unix_signal_after_check(self, tuple, sig)
                }
                _ => control::errno_outcome(err),
            };
        }
        let pidfd = pidfd as libc::c_int;
        // The pidfd pins the pid: whatever the start time says now is still
        // true when the signal is sent (a process reaped meanwhile gives
        // ESRCH from pidfd_send_signal, never a signal to a newcomer).
        let outcome = match facts::judge(&tuple.to_record(), &observer, &facts::PlatformTable(self))
        {
            Verdict::Alive => {
                // SAFETY: pidfd_send_signal takes the pidfd, a signal, an optional siginfo and flags.
                let rc = unsafe {
                    libc::syscall(
                        libc::SYS_pidfd_send_signal,
                        pidfd,
                        control::signo(sig),
                        std::ptr::null::<libc::siginfo_t>(),
                        0 as libc::c_uint,
                    )
                };
                if rc == 0 {
                    SignalOutcome::Sent
                } else {
                    control::errno_outcome(io::Error::last_os_error())
                }
            }
            Verdict::Dead => SignalOutcome::IdentityMismatch,
            Verdict::Unknown => SignalOutcome::IdentityUnknown,
        };
        // SAFETY: closing the descriptor opened above.
        unsafe {
            libc::close(pidfd);
        }
        outcome
    }
}

/// One `/proc/<pid>/stat` read relative to an open `/proc`: one open, one
/// read, one close (this runs for many processes after every borrow).
fn read_relation(proc_dir: &File, pid: ProcId, buf: &mut [u8; 4096]) -> Option<Relation> {
    read_relation_and_leader(proc_dir, pid, buf).map(|(relation, _)| relation)
}

/// [`read_relation`], and whether `pid` names a thread-group leader: a
/// thread created with `CLONE_THREAD` has exit signal -1 (stat field 38),
/// which no process has.
fn read_relation_and_leader(
    proc_dir: &File,
    pid: ProcId,
    buf: &mut [u8; 4096],
) -> Option<(Relation, bool)> {
    use std::io::Read;
    use std::os::fd::{AsRawFd, FromRawFd};
    let name = std::ffi::CString::new(format!("{}/stat", pid.0)).ok()?;
    // SAFETY: openat on a directory descriptor the caller owns and a
    // NUL-terminated relative name; the result is owned by a File.
    let fd = unsafe {
        libc::openat(
            proc_dir.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return None;
    }
    // SAFETY: fd was just opened and is owned by nobody else.
    let mut file = unsafe { File::from_raw_fd(fd) };
    let n = file.read(buf).ok()?;
    let line = if n < buf.len() {
        String::from_utf8_lossy(&buf[..n]).into_owned()
    } else {
        // A stat line never fills the buffer; read it whole if it did.
        let mut rest = buf.to_vec();
        file.read_to_end(&mut rest).ok()?;
        String::from_utf8_lossy(&rest).into_owned()
    };
    let relation = facts::parse_relation(pid, &line)?;
    let exit_signal = facts::proc_stat_fields(&line)?.nth(35)?;
    Some((relation, exit_signal != "-1"))
}

/// `/proc/<pid>/stat` through the one parser; an unparsable line is
/// `InvalidData`.
pub(crate) fn read_stat(pid: u32) -> io::Result<facts::Stat> {
    facts::parse_stat(&fs::read_to_string(format!("/proc/{pid}/stat"))?)
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))
}

/// Signal 0: does any process (even one `/proc` hides from us) own `pid`?
fn pid_exists(pid: libc::pid_t) -> bool {
    // SAFETY: kill with signal 0 only checks for existence and permission.
    if unsafe { libc::kill(pid, 0) } == 0 {
        return true;
    }
    io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Every numeric entry of `/proc`, in directory order.
fn proc_pids() -> Vec<ProcId> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            entry
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<u32>().ok())
        })
        .map(ProcId)
        .collect()
}

/// Does `pid` hold an open description with a kernel lock on `(dev, ino)`?
/// Each `lock:` line under `/proc/<pid>/fdinfo/<fd>` names the inode; the
/// descriptor itself is then stat'ed, so the device compares as the file's
/// own `st_dev` (the lock line prints the superblock device, which differs
/// on btrfs subvolumes and overlay mounts).
fn holds_lock_on(pid: ProcId, dev: u64, ino: u64) -> io::Result<bool> {
    locked_fds(dev, ino, Some(&[pid])).map(|fds| !fds.is_empty())
}

/// The kernel's lock identity, in the PID namespace of this proc mount.
/// The full `major:minor:inode` token also appears in fdinfo `lock:` lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockEntry {
    /// Kernel lock class (FLOCK, POSIX, OFDLCK).
    pub kind: String,
    /// Kernel locker stamp; OFD locks can carry -1.
    pub pid: i64,
    /// Exact superblock major:minor:inode, independent of stat's device.
    pub token: String,
}

fn parse_lock(line: &str) -> Option<LockEntry> {
    let mut fields = line.split_whitespace();
    fields.next()?; // ordinal
    let kind = fields.next()?;
    if kind == "->" {
        return None;
    } // blocked request, not a held lock
    fields.next()?; // advisory/mandatory
    fields.next()?; // read/write
    let pid = fields.next()?.parse().ok()?;
    let token = fields.next()?;
    if token.split(':').count() != 3 {
        return None;
    }
    Some(LockEntry {
        kind: kind.into(),
        pid,
        token: token.into(),
    })
}

fn fdinfo_locks(info: &str) -> impl Iterator<Item = LockEntry> + '_ {
    info.lines()
        .filter_map(|line| parse_lock(line.strip_prefix("lock:")?))
}

/// This process as named by this proc mount. Reject a mount from an ancestor
/// PID namespace: its numbers cannot safely be passed to pidfd/kcmp syscalls.
/// Descriptors at or above `above` that are open in this process, read in the
/// parent so a spawned child never allocates. Used when `close_range` cannot
/// mark the range close-on-exec (kernels before 5.11).
pub(crate) fn open_fds_from(above: libc::c_int) -> Vec<libc::c_int> {
    let Ok(dir) = fs::read_dir("/proc/self/fd") else {
        return Vec::new();
    };
    dir.filter_map(|e| e.ok()?.file_name().to_str()?.parse::<libc::c_int>().ok())
        .filter(|fd| *fd >= above)
        .collect()
}

pub fn proc_self_pid() -> io::Result<ProcId> {
    let pid = fs::read_link("/proc/self")?
        .to_string_lossy()
        .parse()
        .map_err(io::Error::other)?;
    if pid != std::process::id() {
        return Err(io::Error::other(
            "proc mount belongs to a different PID namespace",
        ));
    }
    Ok(ProcId(pid))
}

/// The exact FLOCK token on this open description.
pub fn own_lock_token(file: &File) -> io::Result<String> {
    use std::os::fd::AsRawFd;
    let info = fs::read_to_string(format!("/proc/self/fdinfo/{}", file.as_raw_fd()))?;
    let token = fdinfo_locks(&info)
        .find(|entry| entry.kind == "FLOCK")
        .map(|entry| entry.token);
    token.ok_or_else(|| io::Error::other("description has no FLOCK record"))
}

/// A descriptor carrying a kernel lock, including its locker stamp.
#[derive(Debug)]
pub struct LockedFd {
    /// Process holding the descriptor.
    pub pid: ProcId,
    /// Descriptor slot in that process.
    pub fd: FdSlot,
    /// Holder identity read before its descriptor table (pins signal intent).
    pub identity: ProcTuple,
    /// Kernel lock identity.
    pub lock: LockEntry,
}

/// Locked descriptors on a stat identity; `None` scans every visible process.
pub fn locked_fds(dev: u64, ino: u64, pids: Option<&[ProcId]>) -> io::Result<Vec<LockedFd>> {
    let scanning_all = pids.is_none();
    let all;
    let pids = match pids {
        Some(pids) => pids,
        None => {
            all = proc_pids();
            &all
        }
    };
    Ok(scan_locked(pids, scanning_all, |key| key == (dev, ino))?
        .into_iter()
        .map(|(_, fd)| fd)
        .collect())
}

/// The locked descriptors of `pids` on any file `wanted` names, each with that file's stat identity.
fn scan_locked(
    pids: &[ProcId],
    scanning_all: bool,
    wanted: impl Fn((u64, u64)) -> bool,
) -> io::Result<Vec<((u64, u64), LockedFd)>> {
    use std::os::unix::fs::MetadataExt;
    let mut out = Vec::new();
    for &pid in pids {
        let Some(identity) = Linux.identity_of(pid) else {
            continue;
        };
        let base = PathBuf::from(format!("/proc/{pid}"));
        let entries = match fs::read_dir(base.join("fd")) {
            Ok(entries) => entries,
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    || (scanning_all && e.kind() == io::ErrorKind::PermissionDenied) =>
            {
                continue
            }
            Err(e) => return Err(e),
        };
        for entry in entries {
            let entry = entry?;
            let Some(fd) = entry.file_name().to_str().and_then(|s| s.parse().ok()) else {
                continue;
            };
            let Ok(meta) = fs::metadata(entry.path()) else {
                continue;
            };
            let key = (meta.dev(), meta.ino());
            if !wanted(key) {
                continue;
            }
            let info = match fs::read_to_string(base.join("fdinfo").join(entry.file_name())) {
                Ok(info) => info,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            for lock in fdinfo_locks(&info) {
                out.push((
                    key,
                    LockedFd {
                        pid,
                        fd: FdSlot(fd),
                        identity: identity.clone(),
                        lock,
                    },
                ));
            }
        }
    }
    Ok(out)
}

/// Paths some process has bound a unix socket to, from the kernel socket table (`/proc/net/unix`): the
/// eighth field on, of every line after the header. `None` when the table cannot be read.
pub fn bound_unix_socket_paths() -> Option<std::collections::BTreeSet<String>> {
    let text = fs::read_to_string("/proc/net/unix").ok()?;
    let mut bound = std::collections::BTreeSet::new();
    for line in text.split('\n').skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 8 {
            bound.insert(fields[7..].join(" "));
        }
    }
    Some(bound)
}

/// `MemAvailable` of `/proc/meminfo` in bytes; `None` when the file or the line cannot be read.
pub fn memory_available_bytes() -> Option<u64> {
    meminfo_available_bytes(&fs::read_to_string("/proc/meminfo").ok()?)
}

pub(crate) fn running_image() -> std::path::PathBuf {
    "/proc/self/exe".into()
}

/// The 1-minute load average of the machine (`/proc/loadavg`).
pub fn private_bytes(pid: ProcId) -> Option<u64> {
    rollup_private_bytes(&fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?)
}

/// The `Private_*` lines of a `smaps_rollup` text, summed; `None` without one.
fn rollup_private_bytes(text: &str) -> Option<u64> {
    text.lines()
        .filter(|line| line.starts_with("Private_"))
        .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u64>().ok())
        .map(|kib| kib.saturating_mul(1024))
        .reduce(u64::saturating_add)
}

pub fn cpu_seconds(pid: ProcId) -> Option<f64> {
    let ticks = read_stat(pid.0).ok()?.cpu_ticks;
    // SAFETY: sysconf only reads a system constant.
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    (hz > 0).then(|| ticks as f64 / hz as f64)
}

pub fn load_average_1m() -> Option<f64> {
    loadavg_first(&fs::read_to_string("/proc/loadavg").ok()?)
}

/// The "some" lines of `/proc/pressure/{io,memory,cpu}`.
pub fn machine_pressure() -> facts::MachinePressure {
    let read = |file: &str| {
        pressure_from_text(&fs::read_to_string(Path::new("/proc/pressure").join(file)).ok()?)
    };
    facts::MachinePressure {
        disk: read("io"),
        memory: read("memory"),
        cpu: read("cpu"),
    }
}

fn pressure_from_text(text: &str) -> Option<facts::PressureReading> {
    let line = text.lines().find_map(|l| l.strip_prefix("some "))?;
    let field = |key: &str| line.split_whitespace().find_map(|f| f.strip_prefix(key));
    let avg300: f64 = field("avg300=")?.parse().ok()?;
    let total_us = field("total=")?.parse().ok()?;
    (0.0..=100.0)
        .contains(&avg300)
        .then_some(facts::PressureReading { avg300, total_us })
}

/// Cores, CPU model and total memory from `/proc`; the disk holding `path` from `/sys/dev/block`.
pub fn hardware(path: &Path) -> facts::Hardware {
    let text = |file: &str| fs::read_to_string(file).unwrap_or_default();
    let mut hardware = hardware_from_text(&text("/proc/cpuinfo"), &text("/proc/meminfo"));
    if let Some(disk) = disk_of(path) {
        let read = |file: &str| {
            let value = fs::read_to_string(disk.join(file)).ok()?;
            Some(value.trim().to_string()).filter(|v| !v.is_empty())
        };
        hardware.disk_model = read("device/model");
        // `size` counts 512-byte sectors whatever the device's own sector size is.
        hardware.disk_size_bytes = read("size")
            .and_then(|sectors| sectors.parse::<u64>().ok())
            .map(|sectors| sectors.saturating_mul(512));
    }
    hardware
}

/// The `/sys` directory of the whole disk holding `path`; `None` for a filesystem with no block device of its own.
fn disk_of(path: &Path) -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt;
    let dev = fs::metadata(path).ok()?.dev();
    let device = fs::canonicalize(format!(
        "/sys/dev/block/{}:{}",
        libc::major(dev),
        libc::minor(dev)
    ))
    .ok()?;
    if device.join("partition").exists() {
        device.parent().map(Path::to_path_buf)
    } else {
        Some(device)
    }
}

fn hardware_from_text(cpuinfo: &str, meminfo: &str) -> facts::Hardware {
    let fields = || {
        cpuinfo
            .lines()
            .filter_map(|l| l.split_once(':'))
            .map(|(key, value)| (key.trim(), value.trim()))
    };
    let cores = fields().filter(|(key, _)| *key == "processor").count() as u64;
    let memory_total_bytes = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|rest| rest.split_whitespace().next()?.parse::<u64>().ok())
        .map(|kib| kib.saturating_mul(1024));
    facts::Hardware {
        cores: (cores > 0).then_some(cores),
        cpu_model: fields()
            .find(|(key, value)| *key == "model name" && !value.is_empty())
            .map(|(_, value)| value.to_string()),
        memory_total_bytes,
        disk_model: None,
        disk_size_bytes: None,
    }
}

fn loadavg_first(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok()
}

fn meminfo_available_bytes(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("MemAvailable:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib.saturating_mul(1024))
}

/// Visible open-file users. Reuses the same proc enumeration and inode
/// matching as locked_fds, without requiring a kernel advisory lock record.
pub fn file_users(dev: u64, ino: u64) -> Option<Vec<facts::FileUser>> {
    use std::os::unix::fs::MetadataExt;
    let mut users = Vec::new();
    for pid in proc_pids() {
        let Some(identity) = Linux.identity_of(pid) else {
            continue;
        };
        let base = PathBuf::from(format!("/proc/{pid}"));
        let Ok(entries) = fs::read_dir(base.join("fd")) else {
            continue;
        };
        let found = entries.flatten().any(|entry| {
            fs::metadata(entry.path()).is_ok_and(|m| (m.dev(), m.ino()) == (dev, ino))
        });
        if !found {
            continue;
        }
        let exe = fs::read_link(base.join("exe")).ok();
        if Linux.identity_of(pid).as_ref() == Some(&identity) {
            users.push(facts::FileUser { identity, exe });
        }
    }
    Some(users)
}

struct PendingSettle {
    view_index: usize,
    cmdline: Option<PathBuf>,
    environ: Option<PathBuf>,
}

/// Pass-1 read of one `/proc/<pid>` directory (no sleeping). Each read that
/// fails is named in `unreadable` with the OS error (another user's process
/// gives `permission denied`; a kernel thread has no exe).
fn read_view_from_dir(
    base: &Path,
    pid: ProcId,
    tuple: Option<ProcTuple>,
    filter: &ScanFilter,
    mut unreadable: Vec<String>,
) -> (ProcView, Option<PendingSettle>) {
    let mut note = |field: &str, err: io::Error| unreadable.push(format!("{field}: {err}"));

    let effective_uid = fs::read_to_string(base.join("status"))
        .map_err(|err| note("uid", err))
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("Uid:"))
                .and_then(|line| line.split_whitespace().nth(2))
                .and_then(|uid| uid.parse().ok())
        });
    let exe = fs::read_link(base.join("exe"))
        .map_err(|err| note("exe", err))
        .ok();
    let cwd = fs::read_link(base.join("cwd"))
        .map_err(|err| note("cwd", err))
        .ok();
    let cmdline_path = base.join("cmdline");
    let mut pending_cmdline = None;
    let cmdline = match read_nul(&cmdline_path) {
        Ok(parts) => {
            if parts.is_empty() && exe.is_some() {
                pending_cmdline = Some(cmdline_path);
            }
            Some(parts)
        }
        Err(err) => {
            note("cmdline", err);
            None
        }
    };
    let mut env_subset = BTreeMap::new();
    let mut pending_environ = None;
    if !filter.env_keys.is_empty() {
        let environ_path = base.join("environ");
        match read_nul(&environ_path) {
            Ok(entries) => {
                if entries.is_empty() && exe.is_some() {
                    pending_environ = Some(environ_path);
                } else {
                    collect_env_keys(&entries, &filter.env_keys, &mut env_subset);
                }
            }
            Err(err) => note("environ", err),
        }
    }
    let pending =
        (pending_cmdline.is_some() || pending_environ.is_some()).then_some(PendingSettle {
            view_index: 0,
            cmdline: pending_cmdline,
            environ: pending_environ,
        });
    let view = ProcView {
        effective_uid,
        pid,
        tuple,
        exe,
        cmdline,
        cwd,
        env_subset,
        unreadable,
    };
    (view, pending)
}

/// How long a process that reads as having no arguments yet is given to
/// finish `exec`: the window is microseconds on an idle host and tens of
/// milliseconds when the new image is descheduled inside it.
const EXEC_SETTLE: Duration = Duration::from_millis(250);

/// Pass-2 retry for every entry whose `cmdline` or `environ` read empty in
/// pass 1 while `exe` was readable. Inside `execve`, between closing
/// close-on-exec descriptors and the new image publishing its argument and
/// environment areas, `/proc/<pid>/cmdline` and `/proc/<pid>/environ` read
/// empty (a kernel thread has no readable `exe`). Starting the single shared
/// settle deadline here (after pass 1) keeps slow scans or earlier empty
/// processes from cutting off entries read late, while capping all empty
/// processes in one scan to a single `window`.
fn settle_pending(
    views: &mut [ProcView],
    mut pending: Vec<PendingSettle>,
    env_keys: &[String],
    window: Duration,
) {
    if pending.is_empty() {
        return;
    }
    let deadline = Instant::now() + window;
    while !pending.is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_micros(200));
        pending.retain_mut(|entry| {
            let view = &mut views[entry.view_index];
            if let Some(path) = &entry.cmdline {
                match read_nul(path) {
                    Ok(parts) if !parts.is_empty() => {
                        view.cmdline = Some(parts);
                        entry.cmdline = None;
                    }
                    Ok(_) => {}
                    // A process that exited meanwhile has nothing left to read.
                    Err(_) => entry.cmdline = None,
                }
            }
            if let Some(path) = &entry.environ {
                match read_nul(path) {
                    Ok(parts) if !parts.is_empty() => {
                        collect_env_keys(&parts, env_keys, &mut view.env_subset);
                        entry.environ = None;
                    }
                    Ok(_) => {}
                    Err(_) => entry.environ = None,
                }
            }
            entry.cmdline.is_some() || entry.environ.is_some()
        });
    }
}

fn read_nul(path: &Path) -> io::Result<Vec<String>> {
    Ok(split_nul(&fs::read(path)?))
}

fn collect_env_keys(
    entries: &[String],
    wanted_keys: &[String],
    out: &mut BTreeMap<String, String>,
) {
    for entry in entries {
        if let Some((key, value)) = entry.split_once('=') {
            if wanted_keys.iter().any(|wanted| wanted == key) {
                out.insert(key.to_string(), value.to_string());
            }
        }
    }
}

fn split_nul(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| *b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

/// A failed `/proc/<pid>/stat` read, classified by whether signal 0 still
/// finds the pid. A process being reaped fails the read with ESRCH (not
/// `NotFound`), so a pid that no longer exists is absent whatever the error
/// was. A pid hidden by `hidepid` reads as missing too, but signal 0 tells it
/// apart (EPERM).
fn classify_stat_error(kind: io::ErrorKind, exists: bool) -> Observed {
    if !exists {
        return Observed::Absent;
    }
    match kind {
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied => {
            Observed::Unreadable(UnreadableCause::Permission)
        }
        _ => Observed::Unreadable(UnreadableCause::DriverMissing),
    }
}

#[cfg(test)]
mod tests {
    use std::process::{Child, Command};

    use super::*;

    #[test]
    fn a_stat_read_that_fails_because_the_process_was_just_reaped_reads_as_absent_not_unreadable() {
        let reaped = io::Error::from_raw_os_error(libc::ESRCH);
        assert!(matches!(
            classify_stat_error(reaped.kind(), false),
            Observed::Absent
        ));
        assert!(matches!(
            classify_stat_error(reaped.kind(), true),
            Observed::Unreadable(UnreadableCause::DriverMissing)
        ));
        assert!(matches!(
            classify_stat_error(io::ErrorKind::PermissionDenied, false),
            Observed::Absent
        ));
        assert!(matches!(
            classify_stat_error(io::ErrorKind::NotFound, false),
            Observed::Absent
        ));
        assert!(matches!(
            classify_stat_error(io::ErrorKind::NotFound, true),
            Observed::Unreadable(UnreadableCause::Permission)
        ));
    }

    #[test]
    fn disk_space_of_the_root_reports_a_total_at_least_its_free_bytes_and_some_free() {
        let space = crate::facts::disk_space(Path::new("/")).expect("statvfs on / answers");
        assert!(space.free_bytes > 0);
        assert!(space.total_bytes >= space.free_bytes);
    }

    #[test]
    fn the_first_loadavg_field_is_the_one_minute_load() {
        assert_eq!(loadavg_first("0.52 0.40 0.31 1/812 99\n"), Some(0.52));
        assert_eq!(loadavg_first(""), None);
        assert!(load_average_1m().is_some());
    }

    #[test]
    fn a_recorded_pressure_text_parses_and_a_malformed_one_is_unknown() {
        let text = "some avg10=1.50 avg60=2.00 avg300=12.34 total=987654\nfull avg10=0.00 avg60=0.00 avg300=0.10 total=5\n";
        assert_eq!(
            pressure_from_text(text),
            Some(facts::PressureReading {
                avg300: 12.34,
                total_us: 987_654
            })
        );
        for bad in [
            "",
            "full avg300=1.00 total=5\n",
            "some avg10=0.00 total=5\n",
            "some avg300=x total=5\n",
            "some avg300=nan total=5\n",
            "some avg300=1.00 total=-1\n",
        ] {
            assert_eq!(pressure_from_text(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn hardware_is_read_from_recorded_cpuinfo_and_meminfo_texts() {
        let cpuinfo = "processor\t: 0\nmodel name\t: Example CPU @ 3.0GHz\n\nprocessor\t: 1\nmodel name\t: Example CPU @ 3.0GHz\n";
        let read = hardware_from_text(cpuinfo, "MemTotal:       32000000 kB\n");
        assert_eq!(read.cores, Some(2));
        assert_eq!(read.cpu_model.as_deref(), Some("Example CPU @ 3.0GHz"));
        assert_eq!(read.memory_total_bytes, Some(32_000_000 * 1024));
        assert_eq!(hardware_from_text("", ""), facts::Hardware::default());
    }

    #[test]
    fn meminfo_available_is_read_in_bytes_and_a_missing_line_is_unknown() {
        let text = "MemTotal:       32000000 kB\nMemAvailable:   25606000 kB\n";
        assert_eq!(meminfo_available_bytes(text), Some(25_606_000 * 1024));
        assert_eq!(meminfo_available_bytes("MemTotal: 1 kB\n"), None);
        assert!(memory_available_bytes().is_some());
    }

    #[test]
    fn lock_lines_name_their_inode_and_other_lines_are_ignored() {
        let info = "pos:\t0\nflags:\t02100002\nmnt_id:\t29\nino:\t98765\nlock:\t1: FLOCK  ADVISORY  WRITE 12345 00:2f:98765 0 EOF\nlock:\t2: POSIX  ADVISORY  READ 12345 08:01:4 0 EOF\n";
        assert_eq!(
            fdinfo_locks(info)
                .map(|entry| entry
                    .token
                    .rsplit(':')
                    .next()
                    .unwrap()
                    .parse::<u64>()
                    .unwrap())
                .collect::<Vec<_>>(),
            vec![98765, 4]
        );
        assert_eq!(fdinfo_locks("pos:\t0\n").count(), 0);
    }

    #[test]
    fn table_parser_keeps_full_identity_and_ignores_blocked_requests() {
        assert_eq!(
            parse_lock("9: FLOCK ADVISORY WRITE 42 08:01:123 0 EOF"),
            Some(LockEntry {
                kind: "FLOCK".into(),
                pid: 42,
                token: "08:01:123".into()
            })
        );
        assert!(parse_lock("9: -> FLOCK ADVISORY WRITE 43 08:01:123 0 EOF").is_none());
        assert!(parse_lock("9: FLOCK ADVISORY WRITE").is_none());
        let entries =
            fdinfo_locks("lock: 1: FLOCK ADVISORY WRITE 42 00:2f:98765 0 EOF").collect::<Vec<_>>();
        assert_eq!(entries[0].pid, 42);
        assert_eq!(entries[0].token, "00:2f:98765");
    }

    #[test]
    fn an_argv_or_environment_still_empty_inside_exec_is_read_again_until_it_appears() {
        let dir =
            crate::test_support::temp_dir().join(format!("fgos-cmdline-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink("/bin/sh", dir.join("exe")).unwrap();
        fs::write(dir.join("cmdline"), b"").unwrap();
        fs::write(dir.join("environ"), b"").unwrap();
        let filter = ScanFilter {
            env_keys: vec!["XDG_RUNTIME_DIR".into()],
            include_self: false,
        };
        let (late_argv, late_env) = (dir.join("cmdline"), dir.join("environ"));
        let writer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            fs::write(late_argv, b"fgos\0run\0").unwrap();
            // The environment is published just after the arguments.
            std::thread::sleep(Duration::from_millis(30));
            fs::write(late_env, b"XDG_RUNTIME_DIR=/run/user/1\0").unwrap();
        });
        let (view, pending) = read_view_from_dir(&dir, ProcId(1), None, &filter, Vec::new());
        let mut views = vec![view];
        let pending = pending.into_iter().collect();
        settle_pending(&mut views, pending, &filter.env_keys, EXEC_SETTLE * 2);
        writer.join().unwrap();
        assert_eq!(
            views[0].cmdline.as_deref(),
            Some(&["fgos".to_string(), "run".to_string()][..])
        );
        assert_eq!(
            views[0]
                .env_subset
                .get("XDG_RUNTIME_DIR")
                .map(String::as_str),
            Some("/run/user/1")
        );

        // No readable executable (a kernel thread): empty is its real argv, read once.
        fs::remove_file(dir.join("exe")).unwrap();
        fs::write(dir.join("cmdline"), b"").unwrap();
        let started = Instant::now();
        let (view, pending) = read_view_from_dir(&dir, ProcId(2), None, &filter, Vec::new());
        assert!(pending.is_none());
        assert_eq!(view.cmdline.as_deref(), Some(&[][..]));
        assert!(started.elapsed() < EXEC_SETTLE);

        // An unreadable argv stays an error.
        let (view, pending) =
            read_view_from_dir(&dir.join("gone"), ProcId(3), None, &filter, Vec::new());
        assert!(pending.is_none());
        assert!(view.cmdline.is_none());
        assert!(view.unreadable.iter().any(|u| u.starts_with("cmdline: ")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn many_empty_argv_entries_in_one_scan_cost_at_most_one_settle_window() {
        let dir = crate::test_support::temp_dir()
            .join(format!("fgos-settle-many-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let filter = ScanFilter {
            env_keys: vec!["ANY".into()],
            include_self: false,
        };
        let mut views = Vec::new();
        let mut pending = Vec::new();
        for i in 0..10 {
            let pdir = dir.join(format!("proc-{i}"));
            fs::create_dir_all(&pdir).unwrap();
            std::os::unix::fs::symlink("/bin/sh", pdir.join("exe")).unwrap();
            fs::write(pdir.join("cmdline"), b"").unwrap();
            let (view, maybe_pending) =
                read_view_from_dir(&pdir, ProcId(100 + i), None, &filter, Vec::new());
            let idx = views.len();
            views.push(view);
            if let Some(mut entry) = maybe_pending {
                entry.view_index = idx;
                pending.push(entry);
            }
        }
        let started = Instant::now();
        settle_pending(&mut views, pending, &filter.env_keys, EXEC_SETTLE);
        let elapsed = started.elapsed();
        let _ = fs::remove_dir_all(&dir);
        assert!(views.iter().all(|v| v.cmdline.as_deref() == Some(&[][..])));
        assert!(
            elapsed < EXEC_SETTLE * 2,
            "10 empty entries shared one deadline: took {elapsed:?} (limit {:?})",
            EXEC_SETTLE * 2
        );

        let mut children: Vec<Child> = (0..6)
            .map(|_| Command::new("sleep").arg("5").env_clear().spawn().unwrap())
            .collect();
        let pids: Vec<ProcId> = children.iter().map(|c| ProcId(c.id())).collect();
        let scan_started = Instant::now();
        let views = Linux.scan_pids(
            &pids,
            &ScanFilter {
                env_keys: vec!["ANY".into()],
                include_self: false,
            },
        );
        let scan_elapsed = scan_started.elapsed();
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }
        assert_eq!(views.len(), pids.len());
        assert!(views.iter().all(|v| v.env_subset.is_empty()));
        assert!(
            scan_elapsed < EXEC_SETTLE * 2,
            "scan of 6 empty-env processes cost {scan_elapsed:?} (limit {:?})",
            EXEC_SETTLE * 2
        );
    }

    #[test]
    fn late_entries_in_one_scan_are_not_cut_off_by_earlier_empty_ones() {
        let dir = crate::test_support::temp_dir()
            .join(format!("fgos-settle-late-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let filter = ScanFilter {
            env_keys: vec!["FGOS_KEY".into()],
            include_self: false,
        };
        let mut views = Vec::new();
        let mut pending = Vec::new();
        // Entries 0..3 stay empty for the entire settle window; entry 3 publishes late.
        for i in 0..4 {
            let pdir = dir.join(format!("proc-{i}"));
            fs::create_dir_all(&pdir).unwrap();
            std::os::unix::fs::symlink("/bin/sh", pdir.join("exe")).unwrap();
            fs::write(pdir.join("cmdline"), b"").unwrap();
            fs::write(pdir.join("environ"), b"").unwrap();
            let (view, maybe_pending) =
                read_view_from_dir(&pdir, ProcId(200 + i), None, &filter, Vec::new());
            let idx = views.len();
            views.push(view);
            if let Some(mut entry) = maybe_pending {
                entry.view_index = idx;
                pending.push(entry);
            }
        }
        // Even if pass 1 took longer than EXEC_SETTLE, pass 2 starts its own deadline.
        std::thread::sleep(EXEC_SETTLE + Duration::from_millis(20));
        let late_dir = dir.join("proc-3");
        let writer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            fs::write(late_dir.join("cmdline"), b"fgos\0late\0").unwrap();
            fs::write(late_dir.join("environ"), b"FGOS_KEY=present\0").unwrap();
        });
        settle_pending(&mut views, pending, &filter.env_keys, EXEC_SETTLE);
        writer.join().unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(
            views[3].cmdline.as_deref(),
            Some(&["fgos".to_string(), "late".to_string()][..])
        );
        assert_eq!(
            views[3].env_subset.get("FGOS_KEY").map(String::as_str),
            Some("present")
        );
    }

    #[test]
    fn observes_this_process_as_live_with_a_start_time() {
        match Linux.observe(ProcId(std::process::id())) {
            Observed::Live { start_time } => assert!(start_time.parse::<u64>().is_ok()),
            other => panic!("expected live, got {other:?}"),
        }
    }

    #[test]
    fn a_pid_beyond_the_table_is_absent() {
        let pid_max: u32 = fs::read_to_string("/proc/sys/kernel/pid_max")
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert_eq!(Linux.observe(ProcId(pid_max + 1)), Observed::Absent);
        assert_eq!(
            Linux.observe(ProcId(u32::MAX)),
            Observed::Absent,
            "a pid that does not fit pid_t names nothing"
        );
        assert_eq!(
            Linux.observe(ProcId(0)),
            Observed::Absent,
            "pid 0 is a process group to kill(2), never a process"
        );
    }

    #[test]
    fn threads_are_not_listed_as_processes_created_since_a_mark() {
        let mark = facts::creation_mark().unwrap();
        let worker =
            std::thread::spawn(|| std::thread::sleep(std::time::Duration::from_millis(200)));
        let mut child = std::process::Command::new("sleep")
            .arg("1")
            .spawn()
            .unwrap();
        let created = Linux.created_since(&mark).expect("young mark");
        let pids: Vec<u32> = created.iter().map(|r| r.pid.0).collect();
        child.kill().unwrap();
        child.wait().unwrap();
        worker.join().unwrap();
        assert!(pids.contains(&child.id()), "the child is listed: {pids:?}");
        assert!(
            !pids.contains(&std::process::id()),
            "this process predates the mark"
        );
        let own_tasks: Vec<u32> = fs::read_dir("/proc/self/task")
            .unwrap()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse().ok())
            .collect();
        assert!(
            own_tasks.iter().all(|tid| !pids.contains(tid)),
            "no thread id of this process is listed"
        );
    }

    #[test]
    fn the_initial_namespace_is_recognised_by_its_fixed_inode() {
        let ns = Linux.pid_ns();
        assert!(ns.id.starts_with("pid:[") || ns.id == "unknown");
        assert_eq!(ns.is_initial, ns.id == INIT_PID_NS);
    }

    #[test]
    fn stdin_window_size_is_the_pty_size_and_none_for_a_pipe_or_dev_null() {
        let mut master = 0;
        let mut slave = 0;
        let size = libc::winsize {
            ws_row: 24,
            ws_col: 80,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: valid out-pointers; the name and termios arguments may be null.
        let rc = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null(),
                &size,
            )
        };
        assert_eq!(rc, 0, "openpty failed");
        // SAFETY: slave is a descriptor this test just opened and now hands to the child.
        let slave_file = unsafe { <File as std::os::fd::FromRawFd>::from_raw_fd(slave) };
        let mut on_pty = std::process::Command::new("sleep")
            .arg("5")
            .stdin(slave_file)
            .spawn()
            .unwrap();
        let mut piped = std::process::Command::new("sleep")
            .arg("5")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut null = std::process::Command::new("sleep")
            .arg("5")
            .stdin(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let answers = (
            Linux.stdin_window_size(ProcId(on_pty.id())),
            Linux.stdin_window_size(ProcId(piped.id())),
            Linux.stdin_window_size(ProcId(null.id())),
        );
        for child in [&mut on_pty, &mut piped, &mut null] {
            child.kill().unwrap();
            child.wait().unwrap();
        }
        // SAFETY: closing the master this test opened.
        unsafe { libc::close(master) };
        assert_eq!(answers, (Some((80, 24)), None, None));
    }

    #[test]
    fn typed_start_time_of_this_process_equals_its_string_form() {
        let me = ProcId(std::process::id());
        let parts = Linux.start_time_of(me).expect("this process is readable");
        assert!(matches!(parts, StartTime::Ticks(_)));
        let tuple = Linux.identity_of(me).expect("this process is live");
        assert_eq!(parts.to_string(), tuple.start_time);
    }
}
