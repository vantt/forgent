//! macOS driver: `sysctl` for the boot session, arguments and environment,
//! `libproc` (`proc_listallpids`, `proc_pidinfo`, `proc_pidpath`) for the
//! process table and the descriptor tables (lock holders), `kill` after an identity check.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;

use super::{as_pid_t, unix_hostname, ProcessPlatform};
use crate::control::{self, Signal, SignalOutcome};
use crate::facts::{
    Holders, Observed, PidNs, ProcTuple, ProcView, Relation, Scan, ScanFilter, StartTime,
    UnreadableCause,
};
use crate::ProcId;

/// `pbi_status` of a process that has exited but is not yet reaped.
const SZOMB: u32 = 5;

/// The macOS driver: facts from `sysctl` and `proc_pidinfo`, signals through
/// `kill` after an identity check.
pub struct Macos;

impl ProcessPlatform for Macos {
    fn host(&self) -> String {
        unix_hostname()
    }

    fn boot_id(&self) -> Option<String> {
        let name = b"kern.bootsessionuuid\0";
        let mut buf = [0u8; 64];
        let mut len = buf.len();
        // SAFETY: sysctlbyname writes at most `len` bytes into `buf` and updates `len`.
        let rc = unsafe {
            libc::sysctlbyname(
                name.as_ptr() as *const libc::c_char,
                buf.as_mut_ptr() as *mut libc::c_void,
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc != 0 {
            return None;
        }
        let end = buf[..len].iter().position(|b| *b == 0).unwrap_or(len);
        let id = String::from_utf8_lossy(&buf[..end]).trim().to_string();
        (!id.is_empty()).then_some(id)
    }

    fn pid_ns(&self) -> PidNs {
        PidNs {
            id: "none".to_string(),
            is_initial: true,
        }
    }

    fn child_identity(&self, pid: ProcId) -> Option<ProcTuple> {
        let info = bsd_info(pid).ok()?;
        Some(ProcTuple {
            host: self.host(),
            boot_id: self.boot_id(),
            pid_ns: self.pid_ns().id,
            pid,
            start_time: start_time_of_info(&info).to_string(),
        })
    }

    fn observe(&self, pid: ProcId) -> Observed {
        let info = match bsd_info(pid) {
            Ok(info) => info,
            Err(observed) => return observed,
        };
        if info.pbi_status == SZOMB {
            return Observed::Zombie;
        }
        Observed::Live {
            start_time: start_time_of_info(&info).to_string(),
        }
    }

    fn start_time_of(&self, pid: ProcId) -> Option<StartTime> {
        bsd_info(pid).ok().map(|info| start_time_of_info(&info))
    }

    fn relation_of(&self, pid: ProcId) -> Option<Relation> {
        let info = bsd_info(pid).ok().filter(|info| info.pbi_status != SZOMB)?;
        let raw = as_pid_t(pid)?;
        // SAFETY: getsid only reads the kernel's process table.
        let session = unsafe { libc::getsid(raw) };
        Some(Relation {
            pid,
            parent: info.pbi_ppid,
            group: info.pbi_pgid,
            session: u32::try_from(session).ok()?,
            tty_nr: i64::from(info.e_tdev),
            tty_foreground_group: i64::from(info.e_tpgid),
            // Wall-clock microseconds of the start: ordered like the Linux ticks, on another clock.
            // `pbi_start_tvsec` and `pbi_start_tvusec` are already `u64` on darwin.
            start_ticks: info.pbi_start_tvsec * 1_000_000 + info.pbi_start_tvusec,
            // Zombies are filtered out above; a live process's kernel state is not read.
            state: '?',
        })
    }

    fn command_name_of(&self, pid: ProcId) -> Option<String> {
        let info = bsd_info(pid).ok()?;
        let name: Vec<u8> = info
            .pbi_comm
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| *c as u8)
            .collect();
        Some(String::from_utf8_lossy(&name).into_owned())
    }

    fn relations(&self) -> Option<Vec<Relation>> {
        Some(
            list_all_pids()?
                .into_iter()
                .filter_map(|pid| self.relation_of(pid))
                .collect(),
        )
    }

    fn lock_holders(&self, dev: u64, ino: u64) -> Holders {
        let Some(pids) = all_pids() else {
            return Holders::Unlistable;
        };
        Holders::List(
            pids.into_iter()
                .filter(|pid| holds_lock_on(*pid, dev, ino))
                .filter_map(|pid| self.identity_of(ProcId(pid as u32)))
                .collect(),
        )
    }

    fn lock_holders_among(&self, dev: u64, ino: u64, pids: &[ProcId]) -> Holders {
        Holders::List(
            pids.iter()
                .copied()
                .filter(|pid| as_pid_t(*pid).is_some_and(|raw| holds_lock_on(raw, dev, ino)))
                .filter_map(|pid| self.identity_of(pid))
                .collect(),
        )
    }

    fn scan(&self, filter: &ScanFilter) -> Scan {
        let Some(pids) = list_all_pids() else {
            return Scan::Unsupported;
        };
        let own = ProcId(std::process::id());
        let (host, boot_id, pid_ns) = (self.host(), self.boot_id(), self.pid_ns().id);
        let mut arg_buf = Vec::new();
        Scan::Views(
            pids.into_iter()
                .filter(|&pid| pid != own || filter.include_self)
                .filter_map(|pid| {
                    self.view_with(pid, filter, &host, &boot_id, &pid_ns, &mut arg_buf)
                })
                .collect(),
        )
    }

    fn view_of(&self, pid: ProcId, filter: &ScanFilter) -> Option<ProcView> {
        let (host, boot_id, pid_ns) = (self.host(), self.boot_id(), self.pid_ns().id);
        let mut arg_buf = Vec::new();
        self.view_with(pid, filter, &host, &boot_id, &pid_ns, &mut arg_buf)
    }

    fn signal_by_identity(&self, tuple: &ProcTuple, sig: Signal) -> SignalOutcome {
        control::unix_signal_after_check(self, tuple, sig)
    }
}

impl Macos {
    fn view_with(
        &self,
        pid: ProcId,
        filter: &ScanFilter,
        host: &str,
        boot_id: &Option<String>,
        pid_ns: &str,
        arg_buf: &mut Vec<u8>,
    ) -> Option<ProcView> {
        let raw = as_pid_t(pid)?;
        let mut unreadable = Vec::new();
        let mut tuple = None;
        let mut effective_uid = None;

        // Read identity before the other facts; a process that is gone or a zombie is left out.
        match bsd_info_raw(raw) {
            Ok(info) => {
                if info.pbi_status == SZOMB {
                    return None;
                }
                tuple = Some(ProcTuple {
                    host: host.to_string(),
                    boot_id: boot_id.clone(),
                    pid_ns: pid_ns.to_string(),
                    pid,
                    start_time: start_time_of_info(&info).to_string(),
                });
                effective_uid = Some(info.pbi_uid);
            }
            Err(err) => {
                if err.raw_os_error() == Some(libc::ESRCH) {
                    return None;
                }
                unreadable.push(format!("stat: {err}"));
                // PROC_PIDT_SHORTBSDINFO needs no same-user privilege, so uid is filled for another user's process too.
                match short_bsd_info(raw) {
                    Ok(short) => {
                        if short.pbsi_status == SZOMB {
                            return None;
                        }
                        effective_uid = Some(short.pbsi_uid);
                    }
                    Err(short_err) => {
                        if short_err.raw_os_error() == Some(libc::ESRCH) {
                            return None;
                        }
                        unreadable.push(format!("uid: {short_err}"));
                    }
                }
            }
        }

        let exe = match exe_path(raw) {
            Ok(path) => Some(path),
            Err(err) => {
                unreadable.push(format!("exe: {err}"));
                None
            }
        };

        let cwd = match cwd_path(raw) {
            Ok(path) => Some(path),
            Err(err) => {
                unreadable.push(format!("cwd: {err}"));
                None
            }
        };

        let mut env_subset = BTreeMap::new();
        let cmdline = match read_proc_args(raw, arg_buf) {
            Ok(parsed) => {
                if !filter.env_keys.is_empty() {
                    if parsed.env.is_empty() {
                        unreadable.push("environ: no environment block".to_string());
                    } else {
                        for entry in &parsed.env {
                            if let Some((key, value)) = entry.split_once('=') {
                                if filter.env_keys.iter().any(|wanted| wanted == key) {
                                    env_subset.insert(key.to_string(), value.to_string());
                                }
                            }
                        }
                    }
                }
                Some(parsed.args)
            }
            Err(err) => {
                unreadable.push(format!("cmdline: {err}"));
                if !filter.env_keys.is_empty() {
                    unreadable.push(format!("environ: {err}"));
                }
                None
            }
        };

        Some(ProcView {
            effective_uid,
            pid,
            tuple,
            exe,
            cmdline,
            cwd,
            env_subset,
            unreadable,
        })
    }
}

/// `PROC_PIDLISTFDS` and `PROC_PIDFDVNODEPATHINFO` flavors of `proc_pidinfo` and `proc_pidfdinfo`.
const PROC_PIDFDVNODEPATHINFO: libc::c_int = 2;

/// Set in `fi_openflags` (the open file description's flags) while the description holds a `flock`; a refused
/// `LOCK_NB` attempt leaves it clear (measured on a macOS runner, see the process spec).
const FHASLOCK: u32 = 0x4000;

/// `struct proc_fileinfo` of `<sys/proc_info.h>`.
#[repr(C)]
struct ProcFileInfo {
    fi_openflags: u32,
    fi_status: u32,
    fi_offset: i64,
    fi_type: i32,
    fi_guardflags: u32,
}

/// `struct vnode_fdinfowithpath`; libc has no definition of it.
#[repr(C)]
struct VnodeFdInfoWithPath {
    pfi: ProcFileInfo,
    pvip: libc::vnode_info_path,
}

/// Every pid the kernel lists, or `None` when the list cannot be read.
/// Memory the machine can hand out without swapping, in bytes: free, inactive, speculative and purgeable pages
/// of the host's VM statistics. `None` when the kernel does not answer.
fn resource_usage(pid: ProcId) -> Option<libc::rusage_info_v2> {
    let raw = as_pid_t(pid)?;
    // SAFETY: plain data; zero is its empty value.
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    // SAFETY: `info` is the structure the flavor names, and the call fills no more than it.
    let code = unsafe {
        libc::proc_pid_rusage(
            raw,
            libc::RUSAGE_INFO_V2,
            &mut info as *mut _ as *mut libc::rusage_info_t,
        )
    };
    (code == 0).then_some(info)
}

pub fn private_bytes(pid: ProcId) -> Option<u64> {
    resource_usage(pid).map(|info| info.ri_phys_footprint)
}

pub fn cpu_seconds(pid: ProcId) -> Option<f64> {
    let info = resource_usage(pid)?;
    // The two times are in Mach absolute time units.
    #[allow(deprecated)]
    let (numer, denom) = {
        let mut base = libc::mach_timebase_info { numer: 0, denom: 0 };
        // SAFETY: one writable structure.
        if unsafe { libc::mach_timebase_info(&mut base) } != 0 || base.denom == 0 {
            return None;
        }
        (base.numer, base.denom)
    };
    let ticks = info.ri_user_time.saturating_add(info.ri_system_time) as f64;
    Some(ticks * f64::from(numer) / f64::from(denom) / 1e9)
}

pub fn memory_available_bytes() -> Option<u64> {
    // SAFETY: host_statistics64 fills one vm_statistics64 of `count` words and nothing else.
    let stats = unsafe {
        let mut stats: libc::vm_statistics64 = std::mem::zeroed();
        let mut count = libc::HOST_VM_INFO64_COUNT;
        let rc = libc::host_statistics64(
            libc::mach_host_self(),
            libc::HOST_VM_INFO64,
            (&mut stats as *mut libc::vm_statistics64).cast(),
            &mut count,
        );
        if rc != libc::KERN_SUCCESS {
            return None;
        }
        stats
    };
    // SAFETY: sysconf only reads a system constant.
    let page = u64::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).ok()?;
    let pages = u64::from(stats.free_count)
        + u64::from(stats.inactive_count)
        + u64::from(stats.speculative_count)
        + u64::from(stats.purgeable_count);
    Some(pages.saturating_mul(page))
}

fn all_pids() -> Option<Vec<libc::pid_t>> {
    // SAFETY: a null buffer asks only for the size in bytes.
    let bytes = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if bytes <= 0 {
        return None;
    }
    // Room for processes started between the two calls.
    let mut pids: Vec<libc::pid_t> =
        vec![0; bytes as usize / std::mem::size_of::<libc::pid_t>() + 64];
    // SAFETY: the kernel writes at most `buffersize` bytes into `pids`.
    let got = unsafe {
        libc::proc_listallpids(
            pids.as_mut_ptr() as *mut libc::c_void,
            (pids.len() * std::mem::size_of::<libc::pid_t>()) as libc::c_int,
        )
    };
    if got <= 0 {
        return None;
    }
    pids.truncate(got as usize / std::mem::size_of::<libc::pid_t>());
    pids.retain(|pid| *pid > 0);
    Some(pids)
}

/// Every vnode descriptor of `pid` as (device, inode, open flags). A process that cannot be read (another user, or it
/// exited meanwhile) yields nothing, as on Linux.
fn vnode_fds(pid: libc::pid_t) -> Vec<(u32, u64, u32)> {
    // SAFETY: a null buffer asks only for the size in bytes.
    let bytes =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0) };
    if bytes <= 0 {
        return Vec::new();
    }
    let entry = std::mem::size_of::<libc::proc_fdinfo>();
    let mut fds: Vec<libc::proc_fdinfo> = Vec::new();
    fds.resize_with(bytes as usize / entry + 16, || libc::proc_fdinfo {
        proc_fd: 0,
        proc_fdtype: 0,
    });
    // SAFETY: the kernel writes at most `buffersize` bytes into `fds`.
    let got = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDLISTFDS,
            0,
            fds.as_mut_ptr() as *mut libc::c_void,
            (fds.len() * entry) as libc::c_int,
        )
    };
    if got <= 0 {
        return Vec::new();
    }
    fds.truncate(got as usize / entry);
    let mut out = Vec::new();
    for fd in fds
        .iter()
        .filter(|fd| fd.proc_fdtype == libc::PROX_FDTYPE_VNODE as u32)
    {
        // SAFETY: plain data, filled within its size by proc_pidfdinfo.
        let mut info: VnodeFdInfoWithPath = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<VnodeFdInfoWithPath>() as libc::c_int;
        // SAFETY: the kernel writes at most `size` bytes into `info`.
        let got = unsafe {
            libc::proc_pidfdinfo(
                pid,
                fd.proc_fd,
                PROC_PIDFDVNODEPATHINFO,
                &mut info as *mut _ as *mut libc::c_void,
                size,
            )
        };
        if got == size {
            let stat = &info.pvip.vip_vi.vi_stat;
            out.push((stat.vst_dev, stat.vst_ino, info.pfi.fi_openflags));
        }
    }
    out
}

/// Visible open-file users of `(dev, ino)`, with or without a lock, as on Linux. A process that cannot be read is
/// left out.
pub fn file_users(dev: u64, ino: u64) -> Option<Vec<crate::facts::FileUser>> {
    let platform = Macos;
    let mut users = Vec::new();
    for pid in list_all_pids()? {
        let Some(raw) = as_pid_t(pid) else { continue };
        if !vnode_fds(raw)
            .into_iter()
            .any(|(d, i, _)| d == dev as u32 && i == ino)
        {
            continue;
        }
        let Some(identity) = platform.identity_of(pid) else {
            continue;
        };
        users.push(crate::facts::FileUser {
            identity,
            exe: exe_path(raw).ok(),
        });
    }
    Some(users)
}

/// Whether `pid` has an open description of the file (`dev`, `ino`) that holds a `flock`.
fn holds_lock_on(pid: libc::pid_t, dev: u64, ino: u64) -> bool {
    vnode_fds(pid)
        .into_iter()
        .any(|(d, i, flags)| d == dev as u32 && i == ino && flags & FHASLOCK != 0)
}

fn start_time_of_info(info: &libc::proc_bsdinfo) -> StartTime {
    StartTime::Timeval {
        sec: info.pbi_start_tvsec,
        usec: info.pbi_start_tvusec,
    }
}

fn bsd_info_raw(raw: libc::pid_t) -> io::Result<libc::proc_bsdinfo> {
    // SAFETY: plain data, filled within its allocated size by proc_pidinfo.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
    let got = unsafe {
        libc::proc_pidinfo(
            raw,
            libc::PROC_PIDTBSDINFO,
            // A non-zero argument lets the kernel answer for a zombie too, whose start time its spawner still reads.
            1,
            &mut info as *mut _ as *mut libc::c_void,
            size,
        )
    };
    if got != size {
        return Err(if got <= 0 {
            io::Error::last_os_error()
        } else {
            io::Error::other(format!("short proc_bsdinfo: {got} bytes"))
        });
    }
    Ok(info)
}

fn bsd_info(pid: ProcId) -> Result<libc::proc_bsdinfo, Observed> {
    let raw = as_pid_t(pid).ok_or(Observed::Absent)?;
    bsd_info_raw(raw).map_err(|err| match err.raw_os_error() {
        Some(libc::ESRCH) => Observed::Absent,
        Some(libc::EPERM) => Observed::Unreadable(UnreadableCause::Permission),
        _ => Observed::Unreadable(UnreadableCause::DriverMissing),
    })
}

fn short_bsd_info(raw: libc::pid_t) -> io::Result<libc::proc_bsdshortinfo> {
    // SAFETY: plain data, filled within its allocated size by proc_pidinfo.
    let mut info: libc::proc_bsdshortinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdshortinfo>() as libc::c_int;
    let got = unsafe {
        libc::proc_pidinfo(
            raw,
            libc::PROC_PIDT_SHORTBSDINFO,
            1,
            &mut info as *mut _ as *mut libc::c_void,
            size,
        )
    };
    if got != size {
        return Err(if got <= 0 {
            io::Error::last_os_error()
        } else {
            io::Error::other(format!("short proc_bsdshortinfo: {got} bytes"))
        });
    }
    Ok(info)
}

/// Every positive pid reported by `proc_listallpids`, growing the buffer until all fit.
fn list_all_pids() -> Option<Vec<ProcId>> {
    // SAFETY: null buffer queries the current process count.
    let need = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if need <= 0 {
        return None;
    }
    let mut slots = (need as usize).saturating_add(64);
    for _ in 0..8 {
        let mut buf = vec![0 as libc::pid_t; slots];
        let byte_size =
            libc::c_int::try_from(buf.len() * std::mem::size_of::<libc::pid_t>()).ok()?;
        // SAFETY: `buf` holds `byte_size` writable bytes; `proc_listallpids` returns the pid count.
        let got =
            unsafe { libc::proc_listallpids(buf.as_mut_ptr() as *mut libc::c_void, byte_size) };
        if got <= 0 {
            return None;
        }
        let count = got as usize;
        if count < slots {
            return Some(
                buf[..count]
                    .iter()
                    .copied()
                    .filter(|&pid| pid > 0)
                    .map(|pid| ProcId(pid as u32))
                    .collect(),
            );
        }
        slots = slots.saturating_mul(2);
    }
    None
}

fn exe_path(raw: libc::pid_t) -> io::Result<PathBuf> {
    let mut buf = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: `buf` is `PROC_PIDPATHINFO_MAXSIZE` writable bytes.
    let got =
        unsafe { libc::proc_pidpath(raw, buf.as_mut_ptr() as *mut libc::c_void, buf.len() as u32) };
    if got <= 0 {
        return Err(io::Error::last_os_error());
    }
    let len = (got as usize).min(buf.len());
    let end = buf[..len].iter().position(|&b| b == 0).unwrap_or(len);
    if end == 0 {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "empty executable path",
        ));
    }
    Ok(PathBuf::from(OsStr::from_bytes(&buf[..end])))
}

fn cwd_path(raw: libc::pid_t) -> io::Result<PathBuf> {
    // SAFETY: plain data, filled within its allocated size by proc_pidinfo.
    let mut info: libc::proc_vnodepathinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_vnodepathinfo>() as libc::c_int;
    let got = unsafe {
        libc::proc_pidinfo(
            raw,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            &mut info as *mut _ as *mut libc::c_void,
            size,
        )
    };
    if got != size {
        return Err(if got <= 0 {
            io::Error::last_os_error()
        } else {
            io::Error::other(format!("short proc_vnodepathinfo: {got} bytes"))
        });
    }
    let bytes: Vec<u8> = info
        .pvi_cdir
        .vip_path
        .iter()
        .flatten()
        .map(|&c| c as u8)
        .take_while(|&b| b != 0)
        .collect();
    if bytes.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "empty working directory",
        ));
    }
    Ok(PathBuf::from(OsStr::from_bytes(&bytes)))
}

/// `kern.argmax`, the largest `KERN_PROCARGS2` block this host will produce.
fn kernel_argmax() -> io::Result<usize> {
    static ARGMAX: OnceLock<usize> = OnceLock::new();
    if let Some(argmax) = ARGMAX.get() {
        return Ok(*argmax);
    }
    let argmax = query_kernel_argmax().ok_or_else(|| io::Error::other("kern.argmax unreadable"))?;
    Ok(*ARGMAX.get_or_init(|| argmax))
}

/// One `sysctl` read of `kern.argmax`; `None` when the host does not answer it.
fn query_kernel_argmax() -> Option<usize> {
    let mut mib = [libc::CTL_KERN, libc::KERN_ARGMAX];
    let mut argmax: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    // SAFETY: `mib` has 2 elements and `argmax` is a writable `c_int`.
    let rc = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            2,
            &mut argmax as *mut _ as *mut libc::c_void,
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (rc == 0 && argmax > 0).then(|| {
        // `kern.argmax` is 1 MiB on every macOS release; the ceiling only bounds a
        // nonsensical answer, and the floor a block too small for any real command.
        (argmax as usize).clamp(4096, 16 * 1024 * 1024)
    })
}

/// Read the `KERN_PROCARGS2` block of `raw` into `buf`, growing `buf` to
/// `kern.argmax` when it is smaller.
///
/// The buffer must be at least `kern.argmax` bytes: XNU does not answer
/// `ENOMEM` for a short buffer, it returns the tail of the block, which parses
/// as a wrong argument count and a wrong command line. So a failed `kern.argmax`
/// read is a failed read here, never a reason to fall back to a smaller buffer.
fn read_proc_args(raw: libc::pid_t, buf: &mut Vec<u8>) -> io::Result<ProcArgs> {
    let argmax = kernel_argmax()?;
    if buf.len() < argmax {
        buf.resize(argmax, 0);
    }
    let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, raw];
    let mut actual = buf.len();
    // SAFETY: `mib` has 3 elements and `buf` holds `actual` writable bytes.
    let rc = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            buf.as_mut_ptr() as *mut libc::c_void,
            &mut actual,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    let len = actual.min(buf.len());
    parse_procargs2(&buf[..len])
}

/// Parsed contents of a `sysctl` `KERN_PROCARGS2` block.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ProcArgs {
    exec_path: String,
    args: Vec<String>,
    env: Vec<String>,
}

/// Parse a `KERN_PROCARGS2` byte block: 4-byte `argc`, NUL-terminated executable path,
/// NUL alignment padding, `argc` NUL-terminated argument strings, then the
/// NUL-terminated environment strings up to their empty-string terminator.
/// Truncated or malformed blocks return an error without panicking or reading
/// past the end.
fn parse_procargs2(bytes: &[u8]) -> io::Result<ProcArgs> {
    let bad = |why: &str| io::Error::new(io::ErrorKind::InvalidData, why);
    if bytes.len() < std::mem::size_of::<i32>() {
        return Err(bad("truncated KERN_PROCARGS2 header"));
    }
    let nargs = i32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if nargs < 0 {
        return Err(bad("negative argument count in KERN_PROCARGS2"));
    }
    let nargs = nargs as usize;
    let mut cursor = std::mem::size_of::<i32>();

    let Some(exec_end) = bytes[cursor..].iter().position(|&b| b == 0) else {
        return Err(bad("unterminated executable path in KERN_PROCARGS2"));
    };
    let exec_path = String::from_utf8_lossy(&bytes[cursor..cursor + exec_end]).into_owned();
    cursor += exec_end + 1;

    // Skip the NUL padding XNU writes between the executable path and `argv[0]`.
    // Limit: the padding is nothing but NULs, so an empty `argv[0]`, which the
    // kernel also writes as a single NUL, cannot be told apart from it; such a
    // block loses that argument and every later argument shifts down by one.
    while cursor < bytes.len() && bytes[cursor] == 0 {
        cursor += 1;
    }

    if nargs > bytes.len().saturating_sub(cursor) {
        return Err(bad("truncated arguments in KERN_PROCARGS2"));
    }
    let mut args = Vec::with_capacity(nargs);
    for _ in 0..nargs {
        if cursor >= bytes.len() {
            return Err(bad("truncated arguments in KERN_PROCARGS2"));
        }
        let Some(rel_end) = bytes[cursor..].iter().position(|&b| b == 0) else {
            return Err(bad("unterminated argument in KERN_PROCARGS2"));
        };
        args.push(String::from_utf8_lossy(&bytes[cursor..cursor + rel_end]).into_owned());
        cursor += rel_end + 1;
    }

    // The environment ends at the first empty string: XNU appends its own helper
    // strings after it (`ptr_munge=`, `executable_path=`, `stack_guard=`, ...), and
    // reading past the terminator would report those as environment entries.
    let mut env = Vec::new();
    while cursor < bytes.len() {
        if bytes[cursor] == 0 {
            break;
        }
        let Some(rel_end) = bytes[cursor..].iter().position(|&b| b == 0) else {
            return Err(bad("unterminated environment entry in KERN_PROCARGS2"));
        };
        env.push(String::from_utf8_lossy(&bytes[cursor..cursor + rel_end]).into_owned());
        cursor += rel_end + 1;
    }

    Ok(ProcArgs {
        exec_path,
        args,
        env,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relation_of_this_process_names_its_parent() {
        let me = ProcId(std::process::id());
        let relation = Macos.relation_of(me).expect("this process is readable");
        assert_eq!(relation.parent, std::os::unix::process::parent_id());
        assert_eq!(relation.pid, me);
    }

    #[test]
    fn typed_start_time_of_this_process_equals_its_string_form() {
        let me = ProcId(std::process::id());
        let parts = Macos.start_time_of(me).expect("readable");
        assert!(matches!(parts, StartTime::Timeval { .. }));
        assert_eq!(parts.to_string(), Macos.identity_of(me).unwrap().start_time);
    }

    #[test]
    fn parse_procargs2_parses_whole_blocks_with_padding_and_without_env() {
        let mut block = Vec::new();
        block.extend_from_slice(&2i32.to_ne_bytes());
        block.extend_from_slice(b"/usr/local/bin/fgos\0\0\0");
        block.extend_from_slice(b"fgos\0run\0");
        block.extend_from_slice(b"FGOS_KEY=one\0PATH=/bin\0\0");
        assert_eq!(
            parse_procargs2(&block).unwrap(),
            ProcArgs {
                exec_path: "/usr/local/bin/fgos".into(),
                args: vec!["fgos".into(), "run".into()],
                env: vec!["FGOS_KEY=one".into(), "PATH=/bin".into()],
            }
        );

        let mut no_env = Vec::new();
        no_env.extend_from_slice(&1i32.to_ne_bytes());
        no_env.extend_from_slice(b"/bin/sleep\0\0arg0\0");
        assert_eq!(
            parse_procargs2(&no_env).unwrap(),
            ProcArgs {
                exec_path: "/bin/sleep".into(),
                args: vec!["arg0".into()],
                env: vec![],
            }
        );

        let mut zero_args = Vec::new();
        zero_args.extend_from_slice(&0i32.to_ne_bytes());
        zero_args.extend_from_slice(b"/bin/zero\0");
        assert_eq!(
            parse_procargs2(&zero_args).unwrap(),
            ProcArgs {
                exec_path: "/bin/zero".into(),
                args: vec![],
                env: vec![],
            }
        );
    }

    #[test]
    fn parse_procargs2_stops_the_environment_at_the_first_empty_string() {
        // Real blocks continue past the environment's empty-string terminator with the
        // helper strings XNU adds; none of them is an environment entry.
        let mut block = Vec::new();
        block.extend_from_slice(&1i32.to_ne_bytes());
        block.extend_from_slice(b"/usr/local/bin/fgos\0\0fgos\0");
        block.extend_from_slice(b"FGOS_KEY=one\0PATH=/bin\0\0");
        block.extend_from_slice(b"ptr_munge=\0main_stack=0x16d0b3000\0");
        block.extend_from_slice(b"executable_path=/usr/local/bin/fgos\0stack_guard=0x1234\0");
        assert_eq!(
            parse_procargs2(&block).unwrap(),
            ProcArgs {
                exec_path: "/usr/local/bin/fgos".into(),
                args: vec!["fgos".into()],
                env: vec!["FGOS_KEY=one".into(), "PATH=/bin".into()],
            }
        );

        let mut no_env_with_helpers = Vec::new();
        no_env_with_helpers.extend_from_slice(&1i32.to_ne_bytes());
        no_env_with_helpers.extend_from_slice(b"/bin/sleep\0\0arg0\0\0ptr_munge=\0");
        assert_eq!(
            parse_procargs2(&no_env_with_helpers).unwrap(),
            ProcArgs {
                exec_path: "/bin/sleep".into(),
                args: vec!["arg0".into()],
                env: vec![],
            }
        );
    }

    #[test]
    fn parse_procargs2_rejects_empty_and_truncated_blocks() {
        assert!(parse_procargs2(&[]).is_err());
        assert!(parse_procargs2(&[1, 0, 0]).is_err());
        assert!(parse_procargs2(&(-1i32).to_ne_bytes()).is_err());

        let mut unterminated_exec = Vec::new();
        unterminated_exec.extend_from_slice(&1i32.to_ne_bytes());
        unterminated_exec.extend_from_slice(b"/bin/sleep");
        assert!(parse_procargs2(&unterminated_exec).is_err());

        let mut missing_args = Vec::new();
        missing_args.extend_from_slice(&2i32.to_ne_bytes());
        missing_args.extend_from_slice(b"/bin/sleep\0\0only-one\0");
        assert!(parse_procargs2(&missing_args).is_err());

        let mut huge_argc = Vec::new();
        huge_argc.extend_from_slice(&1000i32.to_ne_bytes());
        huge_argc.extend_from_slice(b"/bin/sleep\0\0one\0");
        assert!(parse_procargs2(&huge_argc).is_err());

        let mut unterminated_arg = Vec::new();
        unterminated_arg.extend_from_slice(&1i32.to_ne_bytes());
        unterminated_arg.extend_from_slice(b"/bin/sleep\0\0unterminated");
        assert!(parse_procargs2(&unterminated_arg).is_err());

        let mut unterminated_env = Vec::new();
        unterminated_env.extend_from_slice(&1i32.to_ne_bytes());
        unterminated_env.extend_from_slice(b"/bin/sleep\0\0arg0\0KEY=val");
        assert!(parse_procargs2(&unterminated_env).is_err());
    }

    /// Prints the open flags libproc reports for a flock holder, a refused contender, a forked copy and a released
    /// lock, so the rule above is the measured one (`--nocapture`).
    #[test]
    fn measure_flock_flags_in_libproc() {
        use std::os::unix::fs::MetadataExt;
        use std::process::{Command, Stdio};
        let dir = crate::test_support::temp_dir()
            .join(format!("fgos-flock-measure-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lock");
        std::fs::write(&file, b"x").unwrap();
        let meta = std::fs::metadata(&file).unwrap();
        let (dev, ino) = (meta.dev() as u32, meta.ino());
        // perl keeps the description open and flocks as asked, then sleeps.
        let child = |script: &str| {
            Command::new("perl")
                .args(["-e", script, file.to_str().unwrap()])
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap()
        };
        let ready = |c: &mut std::process::Child| {
            use std::io::Read;
            let mut b = [0u8; 1];
            c.stdout.as_mut().unwrap().read_exact(&mut b).unwrap();
        };
        let flags_of = |pid: u32| -> Vec<String> {
            vnode_fds(pid as libc::pid_t)
                .into_iter()
                .filter(|(d, i, _)| *d == dev && *i == ino)
                .map(|(_, _, f)| format!("{f:#x}"))
                .collect()
        };
        let mut holder = child(
            r#"use Fcntl ":flock"; open F,"<",$ARGV[0]; flock(F,LOCK_EX) or die; $|=1; print "r"; sleep 600"#,
        );
        ready(&mut holder);
        eprintln!("holder          : {:?}", flags_of(holder.id()));
        let mut contender = child(
            r#"use Fcntl ":flock"; open F,"<",$ARGV[0]; $r=flock(F,LOCK_EX|LOCK_NB); $|=1; print "r"; sleep 600"#,
        );
        ready(&mut contender);
        eprintln!("refused         : {:?}", flags_of(contender.id()));
        // The shared request below would wait on the exclusive holder: end both earlier children first.
        for c in [&mut holder, &mut contender] {
            let _ = c.kill();
            let _ = c.wait();
        }
        let mut forked = child(
            r#"use Fcntl ":flock"; open F,"<",$ARGV[0]; flock(F,LOCK_EX) or die; if(fork()==0){sleep 600} $|=1; print "r"; sleep 600"#,
        );
        ready(&mut forked);
        eprintln!("exclusive + fork: {:?}", flags_of(forked.id()));
        // The forked child outlives its parent and keeps the first file locked: release on a file of its own.
        let _ = forked.kill();
        let _ = forked.wait();
        let file2 = dir.join("lock2");
        std::fs::write(&file2, b"x").unwrap();
        let meta2 = std::fs::metadata(&file2).unwrap();
        let (dev2, ino2) = (meta2.dev() as u32, meta2.ino());
        let mut released = Command::new("perl")
            .args(["-e", r#"use Fcntl ":flock"; open F,"<",$ARGV[0]; flock(F,LOCK_EX) or die; flock(F,LOCK_UN); $|=1; print "r"; sleep 600"#, file2.to_str().unwrap()])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        ready(&mut released);
        let flags2: Vec<String> = vnode_fds(released.id() as libc::pid_t)
            .into_iter()
            .filter(|(d, i, _)| *d == dev2 && *i == ino2)
            .map(|(_, _, f)| format!("{f:#x}"))
            .collect();
        eprintln!("released        : {flags2:?}");
        for c in [&mut released] {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
