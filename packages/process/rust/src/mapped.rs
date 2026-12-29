//! Spawn with an explicit descriptor map, as one request the platform can
//! start without forking the caller.
//!
//! [`spawn_mapped`] takes the whole request so on Linux with glibc and on
//! macOS it starts the child with `posix_spawn` (sharing the caller's memory
//! until exec) and applies the same map as file actions: each slot and each
//! given stdio file is a `dup2` of a close-on-exec duplicate, every other
//! descriptor that would survive exec is closed (`POSIX_SPAWN_CLOEXEC_DEFAULT`
//! with `addinherit_np` on macOS, `addclose` gaps plus `addclosefrom_np` on
//! glibc Linux), the child leads its own process group or session when asked,
//! and it gets an empty signal mask and default `SIGPIPE` (what `Command`
//! gives a child). On non-glibc Linux (and when [`MappedControl`] asks for
//! pre-exec control that `posix_spawn` cannot express) it runs the `Command`
//! path, closing non-slot descriptors in `pre_exec` with `close_range` plus
//! gap `close-on-exec` updates. A program that cannot be executed is an error
//! of the call. Every contained child (the containment drivers' `spawn_in`)
//! starts through this door.

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;

use crate::FdSlot;

/// One standard stream of a mapped child.
#[derive(Debug, Clone, Copy)]
pub enum MappedStdio<'a> {
    /// The caller's own stream.
    Inherit,
    /// `/dev/null`.
    Null,
    /// A pipe; the parent end is returned on [`MappedChild`].
    Piped,
    /// A duplicate of a file the caller keeps.
    File(&'a File),
}

/// Which process group and session a mapped child is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappedLead {
    /// The caller's.
    Caller,
    /// A new process group the child leads.
    Group,
    /// A new session (and its process group) the child leads.
    Session,
}

/// Everything about a child [`spawn_mapped`] starts.
#[derive(Debug, Clone)]
pub struct MappedSpawn<'a> {
    /// Program and arguments. A program without `/` is looked up in the
    /// child's `PATH` (from `env`, else the caller's).
    pub argv: Vec<OsString>,
    /// Variables set in the child, on top of the caller's environment unless
    /// `clear_env`.
    pub env: Vec<(OsString, OsString)>,
    /// Start from an empty environment.
    pub clear_env: bool,
    /// Working directory of the child.
    pub cwd: Option<PathBuf>,
    /// The process group and session of the child.
    pub lead: MappedLead,
    /// Standard input, output and error.
    pub stdio: [MappedStdio<'a>; 3],
}

/// A child started by [`spawn_mapped`]. Like `std::process::Child` it is not
/// reaped until [`MappedChild::wait`], so its pid stays reserved.
#[derive(Debug)]
pub struct MappedChild {
    inner: Inner,
    /// Parent end of a piped stdin.
    pub stdin: Option<File>,
    /// Parent end of a piped stdout.
    pub stdout: Option<File>,
    /// Parent end of a piped stderr.
    pub stderr: Option<File>,
}

#[derive(Debug)]
enum Inner {
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Std(std::process::Child),
    #[cfg_attr(
        not(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos")),
        allow(dead_code)
    )]
    Spawned {
        pid: u32,
        status: Option<ExitStatus>,
    },
}

/// Extra child setup between fork and exec that `posix_spawn` cannot express.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MappedControl {
    /// Linux: arm `PR_SET_PDEATHSIG(SIGKILL)` and refuse if the parent changed.
    pub die_with_parent: bool,
    /// Unix: make the child's new process group the foreground group of stdin's terminal.
    pub foreground_tty: bool,
}

impl MappedChild {
    /// The child's pid.
    pub fn id(&self) -> u32 {
        match &self.inner {
            Inner::Std(child) => child.id(),
            Inner::Spawned { pid, .. } => *pid,
        }
    }

    /// `SIGKILL` the child unless it was already reaped (its pid cannot have
    /// been reused before then).
    pub fn kill(&mut self) -> io::Result<()> {
        match &mut self.inner {
            Inner::Std(child) => child.kill(),
            Inner::Spawned {
                status: Some(_), ..
            } => Ok(()),
            Inner::Spawned { pid, status: None } => {
                // SAFETY: kill on our own unreaped child.
                if unsafe { libc::kill(*pid as libc::pid_t, libc::SIGKILL) } == 0 {
                    Ok(())
                } else {
                    Err(io::Error::last_os_error())
                }
            }
        }
    }

    /// Wait for the child to exit and reap it.
    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        match &mut self.inner {
            Inner::Std(child) => child.wait(),
            Inner::Spawned { pid, status } => {
                reap(*pid, status, 0).map(|s| s.expect("a blocking waitpid returns a status"))
            }
        }
    }

    /// The exit status if the child has exited (reaping it), else `None`.
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        match &mut self.inner {
            Inner::Std(child) => child.try_wait(),
            Inner::Spawned { pid, status } => reap(*pid, status, libc::WNOHANG),
        }
    }

    /// Wait for the child to exit, draining any piped stdout and stderr in parallel.
    pub fn wait_with_output(mut self) -> io::Result<std::process::Output> {
        use std::io::Read;
        drop(self.stdin.take());
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        match (self.stdout.take(), self.stderr.take()) {
            (None, None) => {}
            (Some(mut out), None) => {
                out.read_to_end(&mut stdout)?;
            }
            (None, Some(mut err)) => {
                err.read_to_end(&mut stderr)?;
            }
            (Some(mut out), Some(mut err)) => {
                let (out_res, err_res) = std::thread::scope(|s| {
                    let err_handle = s.spawn(|| {
                        let mut buf = Vec::new();
                        err.read_to_end(&mut buf).map(|_| buf)
                    });
                    let out_res = out.read_to_end(&mut stdout);
                    let err_res = err_handle
                        .join()
                        .unwrap_or_else(|_| Err(io::Error::other("stderr reader panicked")));
                    (out_res, err_res)
                });
                out_res?;
                stderr = err_res?;
            }
        }
        let status = self.wait()?;
        Ok(std::process::Output {
            status,
            stdout,
            stderr,
        })
    }
}

/// `waitpid` once (retrying on `EINTR`) unless already reaped; `None` only
/// under `WNOHANG` while the child runs.
#[cfg_attr(
    not(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos")),
    allow(dead_code)
)]
fn reap(
    pid: u32,
    status: &mut Option<ExitStatus>,
    flags: libc::c_int,
) -> io::Result<Option<ExitStatus>> {
    use std::os::unix::process::ExitStatusExt;
    if status.is_some() {
        return Ok(*status);
    }
    let mut raw = 0;
    loop {
        // SAFETY: waitpid on our own child into a local.
        match unsafe { libc::waitpid(pid as libc::pid_t, &mut raw, flags) } {
            0 => return Ok(None),
            done if done > 0 => {
                *status = Some(ExitStatus::from_raw(raw));
                return Ok(*status);
            }
            _ => {
                let err = io::Error::last_os_error();
                if err.raw_os_error() != Some(libc::EINTR) {
                    return Err(err);
                }
            }
        }
    }
}

fn validate_slots(fd_map: &[(FdSlot, &File)]) -> io::Result<(Vec<libc::c_int>, libc::c_int)> {
    let mut slots: Vec<libc::c_int> = Vec::with_capacity(fd_map.len());
    for (slot, _) in fd_map {
        let slot = libc::c_int::try_from(slot.0)
            .ok()
            .filter(|s| *s >= 3)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("slot {} is below 3 or not a descriptor number", slot.0),
                )
            })?;
        if slots.contains(&slot) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("slot {slot} is mapped twice"),
            ));
        }
        slots.push(slot);
    }
    let above = slots.iter().max().map_or(3, |last| last + 1);
    Ok((slots, above))
}

fn duplicate_above(file: &File, min_fd: libc::c_int) -> io::Result<std::os::fd::OwnedFd> {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    // SAFETY: F_DUPFD_CLOEXEC duplicates a descriptor we borrow.
    let dup = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD_CLOEXEC, min_fd) };
    if dup < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `dup` is a descriptor this call just created.
    Ok(unsafe { OwnedFd::from_raw_fd(dup) })
}

/// Start `request` with `fd_map` (see the module note). A slot below 3 or a
/// duplicate slot is refused.
pub fn spawn_mapped(request: &MappedSpawn, fd_map: &[(FdSlot, &File)]) -> io::Result<MappedChild> {
    spawn_mapped_with(request, fd_map, MappedControl::default())
}

/// Start `request` with `fd_map` and extra child setup `control` (see [`spawn_mapped`]).
pub fn spawn_mapped_with(
    request: &MappedSpawn,
    fd_map: &[(FdSlot, &File)],
    control: MappedControl,
) -> io::Result<MappedChild> {
    if request.argv.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "argv is empty"));
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        if control == MappedControl::default() {
            posix::spawn(request, fd_map, control)
        } else {
            with_command(request, fd_map, control, true)
        }
    }
    #[cfg(target_os = "macos")]
    {
        posix::spawn(request, fd_map, control)
    }
    #[cfg(not(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos")))]
    {
        with_command(request, fd_map, control, true)
    }
}

/// Start `argv` as a child nobody waits for: it leads its own session, reads
/// `/dev/null`, writes its output to `log` (opened append, created `0o600`,
/// close-on-exec in the caller) or to `/dev/null` without one, and keeps the
/// caller's environment, minus the variables named in `env_remove` and plus `env`. Returns the child's pid and drops the handle at once.
///
/// The child is never reaped, so the caller must be short-lived (a hook or a
/// one-shot verb), never a gateway or a supervisor: a long-lived caller would
/// collect a zombie per call.
pub fn spawn_detached(
    argv: &[OsString],
    cwd: &std::path::Path,
    env: &[(OsString, OsString)],
    env_remove: &[&str],
    log: Option<&std::path::Path>,
) -> io::Result<u32> {
    use std::os::unix::fs::OpenOptionsExt;
    let log = log
        .map(|path| {
            std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .mode(0o600)
                .open(path)
        })
        .transpose()?;
    let sink = log.as_ref().map_or(MappedStdio::Null, MappedStdio::File);
    // Removing a name means starting from an empty environment and handing on every other variable.
    // A detached child outlives its caller, so it never carries the per-call containment watch token.
    let remove = |key: &std::ffi::OsStr| {
        key == std::ffi::OsStr::new(crate::containment::WATCH_ENV)
            || env_remove
                .iter()
                .any(|name| key == std::ffi::OsStr::new(name))
    };
    let kept = std::env::vars_os()
        .filter(|(key, _)| !remove(key) && !env.iter().any(|(set, _)| set == key));
    let env: Vec<(OsString, OsString)> = kept
        .chain(env.iter().filter(|(key, _)| !remove(key)).cloned())
        .collect();
    let clear_env = true;
    let request = MappedSpawn {
        argv: argv.to_vec(),
        env,
        clear_env,
        cwd: Some(cwd.to_path_buf()),
        lead: MappedLead::Session,
        stdio: [MappedStdio::Null, sink, sink],
    };
    spawn_mapped(&request, &[]).map(|child| child.id())
}

/// The `Command` path: non-glibc Linux, and requests needing pre-exec setup
/// (`die_with_parent` or `foreground_tty`) that `posix_spawn` cannot express.
/// `use_close_range` false forces the open-descriptor-listing fallback.
#[cfg(not(target_os = "macos"))]
#[cfg_attr(
    not(any(target_os = "linux", not(all(target_os = "linux", target_env = "gnu")))),
    allow(dead_code)
)]
fn with_command(
    request: &MappedSpawn,
    fd_map: &[(FdSlot, &File)],
    control: MappedControl,
    use_close_range: bool,
) -> io::Result<MappedChild> {
    // A slot another thread closes after the free-slot check can take
    // `Command`'s exec-error pipe; the child then refuses, and one more
    // attempt sees the slot free and holds it with a placeholder.
    match with_command_attempt(request, fd_map, control, use_close_range, &|| {}) {
        Err(e) if e.raw_os_error() == Some(SLOT_TAKEN) => {
            with_command_attempt(request, fd_map, control, use_close_range, &|| {}).map_err(|e| {
                if e.raw_os_error() == Some(SLOT_TAKEN) {
                    io::Error::new(
                    io::ErrorKind::AddrInUse,
                    "mapped spawn: the exec-error descriptor took a mapped slot on both attempts",
                )
                } else {
                    e
                }
            })
        }
        other => other,
    }
}

/// Errno the child reports when a mapped slot it found open is no longer the
/// descriptor the parent saw there. Only `pre_exec` produces it.
#[cfg(not(target_os = "macos"))]
const SLOT_TAKEN: libc::c_int = libc::EADDRINUSE;

/// One spawn try. `after_check` runs between the free-slot check and the spawn.
#[cfg(not(target_os = "macos"))]
#[cfg_attr(
    not(any(target_os = "linux", not(all(target_os = "linux", target_env = "gnu")))),
    allow(dead_code)
)]
fn with_command_attempt(
    request: &MappedSpawn,
    fd_map: &[(FdSlot, &File)],
    control: MappedControl,
    use_close_range: bool,
    after_check: &dyn Fn(),
) -> io::Result<MappedChild> {
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    let (slots, above) = validate_slots(fd_map)?;
    let sources: Vec<OwnedFd> = fd_map
        .iter()
        .map(|(_, file)| duplicate_above(file, above))
        .collect::<io::Result<_>>()?;
    let plan: Vec<(libc::c_int, libc::c_int)> = slots
        .iter()
        .copied()
        .zip(sources.iter().map(|s| s.as_raw_fd()))
        .collect();

    // `Command` opens the pipe it reports an exec failure through at the
    // lowest free numbers, inside `spawn`. Hold every free mapped slot with a
    // close-on-exec placeholder until `spawn` returns so that pipe never lands
    // on a slot `dup2` is about to replace.
    let mut placeholders: Vec<OwnedFd> = Vec::new();
    // Identity of each slot that was already open: the child refuses when a
    // close-on-exec descriptor there is a different file (the exec-error pipe).
    let mut held: Vec<(libc::c_int, libc::dev_t, libc::ino_t)> = Vec::new();
    for ((_, file), slot) in fd_map.iter().zip(&slots) {
        // SAFETY: fcntl only reads the flags of a descriptor number.
        if unsafe { libc::fcntl(*slot, libc::F_GETFD) } >= 0 {
            // SAFETY: fstat fills a zeroed buffer for a descriptor number.
            let mut st: libc::stat = unsafe { std::mem::zeroed() };
            if unsafe { libc::fstat(*slot, &mut st) } == 0 {
                held.push((*slot, st.st_dev, st.st_ino));
            }
            continue;
        }
        placeholders.push(duplicate_above(file, *slot)?);
    }
    after_check();

    let mut cmd = Command::new(&request.argv[0]);
    cmd.args(&request.argv[1..]);
    if request.clear_env {
        cmd.env_clear();
    }
    cmd.envs(request.env.iter().map(|(k, v)| (k, v)));
    if let Some(cwd) = &request.cwd {
        cmd.current_dir(cwd);
    }
    match request.lead {
        MappedLead::Caller => {
            if control.foreground_tty {
                cmd.process_group(0);
            }
        }
        MappedLead::Group => {
            cmd.process_group(0);
        }
        MappedLead::Session => {}
    }
    let stdio = |s: MappedStdio| -> io::Result<Stdio> {
        Ok(match s {
            MappedStdio::Inherit => Stdio::inherit(),
            MappedStdio::Null => Stdio::null(),
            MappedStdio::Piped => Stdio::piped(),
            MappedStdio::File(file) => Stdio::from(file.try_clone()?),
        })
    };
    cmd.stdin(stdio(request.stdio[0])?)
        .stdout(stdio(request.stdio[1])?)
        .stderr(stdio(request.stdio[2])?);

    let gaps: Vec<libc::c_int> = (3..above).filter(|fd| !slots.contains(fd)).collect();
    // Snapshot for the pre-5.11 fallback, taken after the sources and
    // placeholders exist so they are covered too.
    #[cfg(target_os = "linux")]
    let high_fds = crate::platform::linux::open_fds_from(above);
    let need_setsid = request.lead == MappedLead::Session;
    // Capture the parent pid before fork so `die_with_parent` catches a parent
    // that exited before `prctl` ran in the child.
    #[cfg(target_os = "linux")]
    let parent_pid = unsafe { libc::getpid() };

    // SAFETY: the closure calls only async-signal-safe functions on plain
    // integers and buffers prepared before fork.
    unsafe {
        cmd.pre_exec(move || {
            // First, before any other child-side setup: a slot that was open
            // at the check and now holds a different close-on-exec file is the
            // exec-error pipe.
            for &(slot, dev, ino) in &held {
                let flags = libc::fcntl(slot, libc::F_GETFD);
                if flags >= 0 && (flags & libc::FD_CLOEXEC) != 0 {
                    let mut st: libc::stat = std::mem::zeroed();
                    if libc::fstat(slot, &mut st) == 0 && (st.st_dev != dev || st.st_ino != ino) {
                        return Err(io::Error::from_raw_os_error(SLOT_TAKEN));
                    }
                }
            }
            if need_setsid && libc::setsid() < 0 {
                return Err(io::Error::last_os_error());
            }
            if control.foreground_tty {
                let mut blocked: libc::sigset_t = std::mem::zeroed();
                let mut previous: libc::sigset_t = std::mem::zeroed();
                libc::sigemptyset(&mut blocked);
                libc::sigaddset(&mut blocked, libc::SIGTTOU);
                libc::pthread_sigmask(libc::SIG_BLOCK, &blocked, &mut previous);
                let rc = libc::tcsetpgrp(0, libc::getpgrp());
                let err = io::Error::last_os_error();
                libc::pthread_sigmask(libc::SIG_SETMASK, &previous, std::ptr::null_mut());
                if rc < 0 {
                    return Err(err);
                }
            }
            #[cfg(target_os = "linux")]
            if control.die_with_parent {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) < 0 {
                    return Err(io::Error::last_os_error());
                }
                if libc::getppid() != parent_pid {
                    return Err(io::Error::from_raw_os_error(libc::ESRCH));
                }
            }
            for &(slot, src) in &plan {
                if libc::dup2(src, slot) < 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            // Mark every non-slot descriptor close-on-exec instead of closing
            // immediately so `Command`'s own close-on-exec exec-error pipe
            // stays open until exec fails or succeeds.
            for &gap in &gaps {
                let flags = libc::fcntl(gap, libc::F_GETFD);
                if flags >= 0
                    && (flags & libc::FD_CLOEXEC) == 0
                    && libc::fcntl(gap, libc::F_SETFD, flags | libc::FD_CLOEXEC) < 0
                {
                    return Err(io::Error::last_os_error());
                }
            }
            #[cfg(target_os = "linux")]
            {
                let rc = if use_close_range {
                    libc::syscall(
                        libc::SYS_close_range,
                        above as libc::c_uint,
                        u32::MAX,
                        libc::CLOSE_RANGE_CLOEXEC,
                    )
                } else {
                    -1
                };
                if rc < 0 {
                    // Kernels before 5.9 answer ENOSYS and 5.9-5.10 answer
                    // EINVAL for the CLOEXEC flag; mark the descriptors the
                    // parent listed instead.
                    let errno = if use_close_range {
                        io::Error::last_os_error().raw_os_error()
                    } else {
                        Some(libc::ENOSYS)
                    };
                    if errno != Some(libc::ENOSYS) && errno != Some(libc::EINVAL) {
                        return Err(io::Error::last_os_error());
                    }
                    for &fd in &high_fds {
                        let flags = libc::fcntl(fd, libc::F_GETFD);
                        if flags >= 0 && (flags & libc::FD_CLOEXEC) == 0 {
                            libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
                        }
                    }
                }
            }
            Ok(())
        });
    }
    let spawned = cmd.spawn();
    drop(placeholders);
    drop(sources);
    let mut child = spawned?;
    let stdin = child.stdin.take().map(owned_file);
    let stdout = child.stdout.take().map(owned_file);
    let stderr = child.stderr.take().map(owned_file);
    Ok(MappedChild {
        inner: Inner::Std(child),
        stdin,
        stdout,
        stderr,
    })
}

#[cfg(not(target_os = "macos"))]
fn owned_file(pipe: impl Into<std::os::fd::OwnedFd>) -> File {
    File::from(pipe.into())
}

#[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos"))]
mod posix {
    use super::*;
    use std::ffi::CString;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::{OsStrExt, OsStringExt};

    #[cfg(target_os = "macos")]
    extern "C" {
        fn posix_spawn_file_actions_addinherit_np(
            actions: *mut libc::posix_spawn_file_actions_t,
            filedes: libc::c_int,
        ) -> libc::c_int;
        fn posix_spawn_file_actions_addchdir_np(
            actions: *mut libc::posix_spawn_file_actions_t,
            path: *const libc::c_char,
        ) -> libc::c_int;
    }

    struct Actions(libc::posix_spawn_file_actions_t);
    impl Drop for Actions {
        fn drop(&mut self) {
            // SAFETY: initialised in `spawn` before any Actions is built.
            unsafe { libc::posix_spawn_file_actions_destroy(&mut self.0) };
        }
    }
    struct Attr(libc::posix_spawnattr_t);
    impl Drop for Attr {
        fn drop(&mut self) {
            // SAFETY: initialised in `spawn` before any Attr is built.
            unsafe { libc::posix_spawnattr_destroy(&mut self.0) };
        }
    }

    fn check(rc: libc::c_int) -> io::Result<()> {
        if rc == 0 {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(rc))
        }
    }

    fn cstring(bytes: Vec<u8>) -> io::Result<CString> {
        CString::new(bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "argument holds a NUL byte"))
    }

    fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
        let mut fds = [0; 2];
        #[cfg(target_os = "linux")]
        {
            // SAFETY: pipe2 fills two descriptors owned below.
            if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: both were just created by pipe2.
            Ok(unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) })
        }
        #[cfg(target_os = "macos")]
        {
            // SAFETY: pipe fills two descriptors owned below.
            if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: both were just created by pipe.
            let (read, write) =
                unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) };
            for fd in [read.as_raw_fd(), write.as_raw_fd()] {
                // SAFETY: fcntl reads and sets FD_CLOEXEC on descriptors we own.
                let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
                if flags < 0
                    || unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } < 0
                {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok((read, write))
        }
    }

    /// The child's program path: `argv[0]` itself when it holds `/`, else the
    /// first executable match in the child's `PATH`.
    fn program(request: &MappedSpawn) -> io::Result<CString> {
        let name = &request.argv[0];
        if name.as_bytes().contains(&b'/') {
            return cstring(name.clone().into_vec());
        }
        let path = request
            .env
            .iter()
            .rev()
            .find(|(k, _)| k == "PATH")
            .map(|(_, v)| v.clone())
            .or_else(|| {
                if request.clear_env {
                    None
                } else {
                    std::env::var_os("PATH")
                }
            })
            .unwrap_or_else(|| OsString::from("/usr/bin:/bin"));
        let cwd = match &request.cwd {
            Some(p) if p.is_absolute() => p.clone(),
            other => {
                let here = std::env::current_dir()?;
                other.as_ref().map_or(here.clone(), |p| here.join(p))
            }
        };
        let mut denied = false;
        for dir in std::env::split_paths(&path) {
            let candidate = cwd.join(dir).join(name);
            if !candidate.is_file() {
                continue;
            }
            let Ok(c) = cstring(candidate.into_os_string().into_vec()) else {
                continue;
            };
            // SAFETY: access only reads a NUL-terminated path.
            if unsafe { libc::access(c.as_ptr(), libc::X_OK) } == 0 {
                return Ok(c);
            }
            denied |= io::Error::last_os_error().raw_os_error() == Some(libc::EACCES);
        }
        if denied {
            return Err(io::Error::from_raw_os_error(libc::EACCES));
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("program not found: {}", name.to_string_lossy()),
        ))
    }

    pub(super) fn spawn(
        request: &MappedSpawn,
        fd_map: &[(FdSlot, &File)],
        control: MappedControl,
    ) -> io::Result<MappedChild> {
        let (slots, above) = validate_slots(fd_map)?;
        // Close-on-exec duplicates numbered above every slot and stdio, so no
        // dup2 in the child overwrites a source it still needs.
        let sources: Vec<OwnedFd> = fd_map
            .iter()
            .map(|(_, file)| duplicate_above(file, above))
            .collect::<io::Result<_>>()?;
        let program = program(request)?;
        let argv: Vec<CString> = request
            .argv
            .iter()
            .map(|a| cstring(a.clone().into_vec()))
            .collect::<io::Result<_>>()?;
        let mut env: Vec<(OsString, OsString)> = if request.clear_env {
            Vec::new()
        } else {
            std::env::vars_os().collect()
        };
        for (k, v) in &request.env {
            env.retain(|(have, _)| have != k);
            env.push((k.clone(), v.clone()));
        }
        let envp: Vec<CString> = env
            .into_iter()
            .map(|(k, v)| {
                let mut kv = k.into_vec();
                kv.push(b'=');
                kv.extend(v.into_vec());
                cstring(kv)
            })
            .collect::<io::Result<_>>()?;
        let mut argv_ptrs: Vec<*mut libc::c_char> =
            argv.iter().map(|a| a.as_ptr() as *mut _).collect();
        argv_ptrs.push(std::ptr::null_mut());
        let mut envp_ptrs: Vec<*mut libc::c_char> =
            envp.iter().map(|e| e.as_ptr() as *mut _).collect();
        envp_ptrs.push(std::ptr::null_mut());

        // SAFETY: zeroed storage initialised by the libc init calls below.
        let mut actions = Actions(unsafe { std::mem::zeroed() });
        check(unsafe { libc::posix_spawn_file_actions_init(&mut actions.0) })?;
        let mut attr = Attr(unsafe { std::mem::zeroed() });
        check(unsafe { libc::posix_spawnattr_init(&mut attr.0) })?;

        // Standard streams: pipes keep their parent ends here.
        let dev_null = CString::new("/dev/null").expect("literal");
        let mut parent_ends: [Option<OwnedFd>; 3] = [None, None, None];
        let mut child_ends: Vec<OwnedFd> = Vec::new();
        for (target, stdio) in request.stdio.iter().enumerate() {
            let target = target as libc::c_int;
            match stdio {
                MappedStdio::Inherit => {
                    #[cfg(target_os = "macos")]
                    // SAFETY: `POSIX_SPAWN_CLOEXEC_DEFAULT` closes inherited descriptors unless opted back in.
                    check(unsafe {
                        posix_spawn_file_actions_addinherit_np(&mut actions.0, target)
                    })?;
                }
                MappedStdio::Null => {
                    let flags = if target == 0 {
                        libc::O_RDONLY
                    } else {
                        libc::O_WRONLY
                    };
                    // SAFETY: the actions object is initialised; the path is NUL-terminated.
                    check(unsafe {
                        libc::posix_spawn_file_actions_addopen(
                            &mut actions.0,
                            target,
                            dev_null.as_ptr(),
                            flags,
                            0,
                        )
                    })?;
                }
                MappedStdio::Piped => {
                    let (read, write) = pipe()?;
                    let (parent, child) = if target == 0 {
                        (write, read)
                    } else {
                        (read, write)
                    };
                    // SAFETY: both descriptors are open for the call's duration.
                    check(unsafe {
                        libc::posix_spawn_file_actions_adddup2(
                            &mut actions.0,
                            child.as_raw_fd(),
                            target,
                        )
                    })?;
                    parent_ends[target as usize] = Some(parent);
                    child_ends.push(child);
                }
                MappedStdio::File(file) => {
                    let child = duplicate_above(file, above)?;
                    // SAFETY: the duplicate stays open until posix_spawn returns.
                    check(unsafe {
                        libc::posix_spawn_file_actions_adddup2(
                            &mut actions.0,
                            child.as_raw_fd(),
                            target,
                        )
                    })?;
                    child_ends.push(child);
                }
            }
        }
        for (slot, source) in slots.iter().zip(&sources) {
            // dup2 onto the slot clears close-on-exec on the child's copy only.
            // SAFETY: the source stays open until posix_spawn returns.
            check(unsafe {
                libc::posix_spawn_file_actions_adddup2(&mut actions.0, source.as_raw_fd(), *slot)
            })?;
        }
        #[cfg(target_os = "linux")]
        {
            // Everything but stdio and the slots is closed by the child itself,
            // after the dup2 actions above: the gaps below the highest slot one
            // by one, every number above it in one `closefrom`.
            for gap in (3..above).filter(|fd| !slots.contains(fd)) {
                // SAFETY: closing a number in the child only; glibc ignores a
                // number that is not open.
                check(unsafe { libc::posix_spawn_file_actions_addclose(&mut actions.0, gap) })?;
            }
            // SAFETY: the actions object is initialised; glibc 2.34 and later.
            check(unsafe {
                libc::posix_spawn_file_actions_addclosefrom_np(&mut actions.0, above)
            })?;
        }
        if let Some(cwd) = &request.cwd {
            let cwd = cstring(cwd.clone().into_os_string().into_vec())?;
            #[cfg(target_os = "linux")]
            // SAFETY: NUL-terminated path; glibc copies it.
            check(unsafe {
                libc::posix_spawn_file_actions_addchdir_np(&mut actions.0, cwd.as_ptr())
            })?;
            #[cfg(target_os = "macos")]
            // SAFETY: NUL-terminated path; libSystem copies it.
            check(unsafe { posix_spawn_file_actions_addchdir_np(&mut actions.0, cwd.as_ptr()) })?;
        }

        let mut flags = libc::POSIX_SPAWN_SETSIGMASK | libc::POSIX_SPAWN_SETSIGDEF;
        #[cfg(target_os = "macos")]
        {
            flags |= libc::POSIX_SPAWN_CLOEXEC_DEFAULT;
        }
        #[cfg(target_os = "macos")]
        let need_fork = request.lead == MappedLead::Session || control.foreground_tty;
        #[cfg(not(target_os = "macos"))]
        let _ = control;
        match request.lead {
            MappedLead::Caller => {}
            MappedLead::Group => {
                #[cfg(target_os = "macos")]
                let skip_pgroup = control.foreground_tty;
                #[cfg(not(target_os = "macos"))]
                let skip_pgroup = false;
                if !skip_pgroup {
                    flags |= libc::POSIX_SPAWN_SETPGROUP;
                    // SAFETY: attr is initialised.
                    check(unsafe { libc::posix_spawnattr_setpgroup(&mut attr.0, 0) })?;
                }
            }
            MappedLead::Session => {
                #[cfg(target_os = "linux")]
                {
                    // glibc 2.26 and later; setsid also makes the child its group's leader.
                    flags |= libc::c_int::from(libc::POSIX_SPAWN_SETSID);
                }
            }
        }
        // SAFETY: signal sets are plain values filled by libc.
        unsafe {
            let mut empty: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut empty);
            check(libc::posix_spawnattr_setsigmask(&mut attr.0, &empty))?;
            let mut default: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut default);
            libc::sigaddset(&mut default, libc::SIGPIPE);
            check(libc::posix_spawnattr_setsigdefault(&mut attr.0, &default))?;
        }

        // Every descriptor a dup2 action reads from: the descriptors the child is given.
        #[cfg(target_os = "macos")]
        let action_sources: Vec<libc::c_int> = sources
            .iter()
            .chain(&child_ends)
            .map(AsRawFd::as_raw_fd)
            .collect();
        let pid = spawn_exec(
            #[cfg(target_os = "macos")]
            &action_sources,
            #[cfg(target_os = "macos")]
            above,
            #[cfg(target_os = "macos")]
            need_fork,
            #[cfg(target_os = "macos")]
            request.lead,
            #[cfg(target_os = "macos")]
            control,
            &program,
            &actions.0,
            &mut attr.0,
            flags,
            &argv_ptrs,
            &envp_ptrs,
        )?;
        drop(child_ends);
        drop(sources);
        let [stdin, stdout, stderr] = parent_ends;
        Ok(MappedChild {
            inner: Inner::Spawned {
                pid: pid as u32,
                status: None,
            },
            stdin: stdin.map(File::from),
            stdout: stdout.map(File::from),
            stderr: stderr.map(File::from),
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_exec(
        #[cfg(target_os = "macos")] action_sources: &[libc::c_int],
        #[cfg(target_os = "macos")] above: libc::c_int,
        #[cfg(target_os = "macos")] need_fork: bool,
        #[cfg(target_os = "macos")] lead: MappedLead,
        #[cfg(target_os = "macos")] control: MappedControl,
        program: &CString,
        actions: &libc::posix_spawn_file_actions_t,
        attr: &mut libc::posix_spawnattr_t,
        flags: libc::c_int,
        argv_ptrs: &[*mut libc::c_char],
        envp_ptrs: &[*mut libc::c_char],
    ) -> io::Result<libc::pid_t> {
        #[cfg(target_os = "macos")]
        if need_fork {
            return spawn_via_setexec(
                action_sources,
                above,
                lead,
                control,
                program,
                actions,
                attr,
                flags,
                argv_ptrs,
                envp_ptrs,
            );
        }
        // SAFETY: attr is initialised.
        check(unsafe { libc::posix_spawnattr_setflags(attr, flags as libc::c_short) })?;
        let mut pid: libc::pid_t = 0;
        // SAFETY: every pointer stays valid until posix_spawn returns.
        let rc = unsafe {
            libc::posix_spawn(
                &mut pid,
                program.as_ptr(),
                actions,
                attr,
                argv_ptrs.as_ptr(),
                envp_ptrs.as_ptr(),
            )
        };
        if rc == libc::ENOEXEC {
            let shell = cstring(b"/bin/sh".to_vec())?;
            let mut shell_argv = vec![shell.as_ptr() as *mut _, program.as_ptr() as *mut _];
            shell_argv.extend_from_slice(&argv_ptrs[1..]);
            // SAFETY: same owned actions/environment, with shell argv alive.
            check(unsafe {
                libc::posix_spawn(
                    &mut pid,
                    shell.as_ptr(),
                    actions,
                    attr,
                    shell_argv.as_ptr(),
                    envp_ptrs.as_ptr(),
                )
            })?;
        } else {
            check(rc)?;
        }
        Ok(pid)
    }

    #[cfg(target_os = "macos")]
    #[allow(clippy::too_many_arguments)]
    fn spawn_via_setexec(
        action_sources: &[libc::c_int],
        above: libc::c_int,
        lead: MappedLead,
        control: MappedControl,
        program: &CString,
        actions: &libc::posix_spawn_file_actions_t,
        attr: &mut libc::posix_spawnattr_t,
        flags: libc::c_int,
        argv_ptrs: &[*mut libc::c_char],
        envp_ptrs: &[*mut libc::c_char],
    ) -> io::Result<libc::pid_t> {
        use std::io::Read;
        let shell = cstring(b"/bin/sh".to_vec())?;
        let mut shell_argv = vec![shell.as_ptr() as *mut _, program.as_ptr() as *mut _];
        shell_argv.extend_from_slice(&argv_ptrs[1..]);
        check(unsafe {
            libc::posix_spawnattr_setflags(
                attr,
                (flags | libc::POSIX_SPAWN_SETEXEC) as libc::c_short,
            )
        })?;
        let (err_read, err_write) = pipe()?;
        // Keep the error pipe write end above every slot so file actions never clobber it before exec fails.
        let err_write = duplicate_above(&File::from(err_write), above)?;
        // SAFETY: fork; the child runs only async-signal-safe calls before SETEXEC or _exit.
        let pid = unsafe { libc::fork() };
        if pid < 0 {
            return Err(io::Error::last_os_error());
        }
        if pid == 0 {
            let write_fd = err_write.as_raw_fd();
            std::mem::forget(err_write);
            drop(err_read);
            let fail = |code: i32| -> ! {
                let bytes = code.to_ne_bytes();
                // SAFETY: write raw errno bytes to the cloexec pipe.
                unsafe {
                    libc::write(write_fd, bytes.as_ptr() as *const libc::c_void, bytes.len());
                    libc::_exit(127);
                }
            };
            // SETEXEC makes the kernel close every close-on-exec descriptor before it runs the file actions, so
            // a dup2 reading a close-on-exec source would fail with EBADF. The source is therefore inherited
            // here, in the forked child only (the caller's copy stays close-on-exec so no other child gets it);
            // `POSIX_SPAWN_CLOEXEC_DEFAULT` still closes it at exec once the dup2 actions are done.
            for fd in action_sources {
                // SAFETY: fcntl on a descriptor this child holds; async-signal-safe.
                if unsafe { libc::fcntl(*fd, libc::F_SETFD, 0) } < 0 {
                    fail(
                        io::Error::last_os_error()
                            .raw_os_error()
                            .unwrap_or(libc::EIO),
                    );
                }
            }
            if lead == MappedLead::Session && unsafe { libc::setsid() } < 0 {
                fail(
                    io::Error::last_os_error()
                        .raw_os_error()
                        .unwrap_or(libc::EIO),
                );
            }
            if control.foreground_tty {
                if lead != MappedLead::Session && unsafe { libc::setpgid(0, 0) } < 0 {
                    fail(
                        io::Error::last_os_error()
                            .raw_os_error()
                            .unwrap_or(libc::EIO),
                    );
                }
                // SAFETY: block SIGTTOU while moving the tty foreground group, then restore.
                unsafe {
                    let mut blocked: libc::sigset_t = std::mem::zeroed();
                    let mut previous: libc::sigset_t = std::mem::zeroed();
                    libc::sigemptyset(&mut blocked);
                    libc::sigaddset(&mut blocked, libc::SIGTTOU);
                    libc::pthread_sigmask(libc::SIG_BLOCK, &blocked, &mut previous);
                    let rc = libc::tcsetpgrp(0, libc::getpgrp());
                    let code = io::Error::last_os_error()
                        .raw_os_error()
                        .unwrap_or(libc::EIO);
                    libc::pthread_sigmask(libc::SIG_SETMASK, &previous, std::ptr::null_mut());
                    if rc < 0 {
                        fail(code);
                    }
                }
            }
            let mut ignored: libc::pid_t = 0;
            // SAFETY: SETEXEC replaces this process image via posix_spawn.
            let mut rc = unsafe {
                libc::posix_spawn(
                    &mut ignored,
                    program.as_ptr(),
                    actions,
                    attr,
                    argv_ptrs.as_ptr(),
                    envp_ptrs.as_ptr(),
                )
            };
            if rc == libc::ENOEXEC {
                rc = unsafe {
                    libc::posix_spawn(
                        &mut ignored,
                        shell.as_ptr(),
                        actions,
                        attr,
                        shell_argv.as_ptr(),
                        envp_ptrs.as_ptr(),
                    )
                };
            }
            fail(rc);
        }
        drop(err_write);
        let mut reader = File::from(err_read);
        let mut buf = [0u8; 4];
        let mut got = 0;
        while got < buf.len() {
            match reader.read(&mut buf[got..]) {
                Ok(0) => break,
                Ok(n) => got += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    let _ = unsafe { libc::waitpid(pid, &mut 0, 0) };
                    return Err(e);
                }
            }
        }
        if got == 4 {
            let code = i32::from_ne_bytes(buf);
            // SAFETY: reap our failed forked child.
            while unsafe { libc::waitpid(pid, &mut 0, 0) } < 0 {
                if io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
                    break;
                }
            }
            return Err(io::Error::from_raw_os_error(code));
        }
        Ok(pid)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::MetadataExt;

    /// Tests that depend on descriptor numbers cannot share a process with
    /// other tests: any thread's open or close moves the lowest free numbers.
    /// Each such test re-runs itself alone in a child of this test binary and
    /// the parent only asserts that the child passed.
    fn alone(name: &str, body: fn()) {
        if std::env::var_os("FGOS_FD_ALONE").is_some() {
            body();
            return;
        }
        let path = module_path!().split_once("::").map_or("", |(_, rest)| rest);
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                &format!("{path}::{name}"),
                "--test-threads=1",
                "--nocapture",
            ])
            .env("FGOS_FD_ALONE", "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "isolated run failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn with_command_closes_leaks_and_gaps_without_a_close_loop_and_reports_exec_errors() {
        alone(
            "with_command_closes_leaks_and_gaps_without_a_close_loop_and_reports_exec_errors",
            closes_leaks_and_gaps_body,
        );
    }

    fn closes_leaks_and_gaps_body() {
        let dir =
            crate::test_support::temp_dir().join(format!("fgos-with-cmd-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mapped = File::create(dir.join("mapped")).unwrap();
        let leaky = File::create(dir.join("leaky")).unwrap();
        // SAFETY: clears close-on-exec on a descriptor this test owns.
        assert_eq!(
            unsafe { libc::fcntl(leaky.as_raw_fd(), libc::F_SETFD, 0) },
            0
        );

        // Map slot 4 so slot 3 is a gap and `above` is 5.
        let req = MappedSpawn {
            argv: vec![
                "sh".into(),
                "-c".into(),
                "stat -L -c %i /proc/self/fd/4; if [ -e /proc/self/fd/3 ]; then echo open3; else echo closed3; fi; ls /proc/self/fd | sort -n | tr '\\n' ' '"
                    .into(),
            ],
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            clear_env: true,
            cwd: None,
            lead: MappedLead::Caller,
            stdio: [MappedStdio::Null, MappedStdio::Piped, MappedStdio::Null],
        };
        let mut child = with_command(
            &req,
            &[(FdSlot(4), &mapped)],
            MappedControl::default(),
            true,
        )
        .expect("with_command spawn");
        let mut out = String::new();
        child
            .stdout
            .take()
            .unwrap()
            .read_to_string(&mut out)
            .unwrap();
        assert_eq!(child.wait().unwrap().code(), Some(0), "{out}");
        let mut lines = out.lines();
        assert_eq!(
            lines.next().unwrap().trim(),
            mapped.metadata().unwrap().ino().to_string()
        );
        assert_eq!(lines.next().unwrap().trim(), "closed3");
        let fds: Vec<u32> = lines
            .next()
            .unwrap()
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        assert!(fds.contains(&4), "slot 4 open: {fds:?}");
        assert!(
            fds.iter().filter(|fd| **fd >= 3).count() <= 2,
            "no leaky fd survived: {fds:?}"
        );

        let missing = MappedSpawn {
            argv: vec!["/nonexistent/fgos-with-command-missing".into()],
            ..req
        };
        let err = with_command(
            &missing,
            &[(FdSlot(4), &mapped)],
            MappedControl::default(),
            true,
        )
        .expect_err("missing program must error via Command's exec pipe");
        assert_eq!(err.kind(), io::ErrorKind::NotFound, "{err}");

        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn with_command_reports_exec_error_when_a_slot_closes_after_the_free_check() {
        alone(
            "with_command_reports_exec_error_when_a_slot_closes_after_the_free_check",
            slot_closes_after_free_check_body,
        );
    }

    fn slot_closes_after_free_check_body() {
        use std::os::fd::{FromRawFd, OwnedFd};
        let dir = crate::test_support::temp_dir()
            .join(format!("fgos-with-cmd-race-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = File::create(dir.join("mapped")).unwrap();
        // A lower hole and the slot just above it: once both close after the
        // check, the exec-error pipe's read end takes the hole and its write
        // end takes the slot.
        // Sibling tests open and close descriptors concurrently, so fill every
        // free number below the pair and keep those fillers until the end.
        let dup = || {
            // SAFETY: F_DUPFD_CLOEXEC duplicates a descriptor this test owns.
            let fd = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 3) };
            assert!(fd >= 3);
            // SAFETY: `fd` was just created by the dup above.
            unsafe { OwnedFd::from_raw_fd(fd) }
        };
        let mut fillers: Vec<OwnedFd> = Vec::new();
        let (hole_fd, slot_fd) = loop {
            let first = dup();
            let second = dup();
            if second.as_raw_fd() == first.as_raw_fd() + 1 {
                break (first, second);
            }
            fillers.push(first);
            fillers.push(second);
        };
        let slot = slot_fd.as_raw_fd();
        let hole_raw = hole_fd.as_raw_fd();
        let below_fds: std::cell::RefCell<Vec<OwnedFd>> = std::cell::RefCell::new(Vec::new());
        let held_fds = std::cell::Cell::new(Some((hole_fd, slot_fd)));
        let req = MappedSpawn {
            argv: vec!["/nonexistent/fgos-with-command-missing".into()],
            env: vec![],
            clear_env: true,
            cwd: None,
            lead: MappedLead::Caller,
            stdio: [
                MappedStdio::Inherit,
                MappedStdio::Inherit,
                MappedStdio::Inherit,
            ],
        };
        // Close the pair, then fill every free number below the hole, so the
        // pipe's two ends land exactly on the hole and the slot.
        let hole = hole_raw;
        let close_slot = || {
            drop(held_fds.take());
            let mut below: Vec<OwnedFd> = Vec::new();
            loop {
                let fd = dup();
                if fd.as_raw_fd() >= hole {
                    break;
                }
                below.push(fd);
            }
            below_fds.borrow_mut().extend(below);
        };
        // The attempt a close after the check ruins must be refused, not Ok.
        let first = with_command_attempt(
            &req,
            &[(FdSlot(slot as u32), &file)],
            MappedControl::default(),
            true,
            &close_slot,
        );
        match first {
            Err(e) => assert_eq!(e.raw_os_error(), Some(SLOT_TAKEN), "first attempt: {e}"),
            Ok(_) => panic!("first attempt with a taken slot must be refused"),
        }
        let err = with_command(
            &req,
            &[(FdSlot(slot as u32), &file)],
            MappedControl::default(),
            true,
        )
        .expect_err("retry must report the exec error");
        assert_eq!(err.kind(), io::ErrorKind::NotFound, "{err}");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn with_command_fallback_marks_leaked_descriptors_close_on_exec_without_close_range() {
        alone(
            "with_command_fallback_marks_leaked_descriptors_close_on_exec_without_close_range",
            fallback_marks_leaked_body,
        );
    }

    fn fallback_marks_leaked_body() {
        let dir = crate::test_support::temp_dir()
            .join(format!("fgos-with-cmd-fb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mapped = File::create(dir.join("mapped")).unwrap();
        let leaky = File::create(dir.join("leaky")).unwrap();
        // A non-close-on-exec descriptor well above every mapped slot, so only
        // the fallback (not the gap loop) can mark it.
        // SAFETY: F_DUPFD duplicates a descriptor this test owns, without close-on-exec.
        let leak_fd = unsafe { libc::fcntl(leaky.as_raw_fd(), libc::F_DUPFD, 200) };
        assert!(leak_fd >= 200, "dup failed");
        // SAFETY: the test owns the duplicate and closes it once.
        let _leak =
            unsafe { <std::os::fd::OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(leak_fd) };
        let req = MappedSpawn {
            argv: vec![
                "sh".into(),
                "-c".into(),
                format!("if [ -e /proc/self/fd/{leak_fd} ]; then echo open; else echo closed; fi")
                    .into(),
            ],
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            clear_env: true,
            cwd: None,
            lead: MappedLead::Caller,
            stdio: [MappedStdio::Null, MappedStdio::Piped, MappedStdio::Null],
        };
        let mut child = with_command(
            &req,
            &[(FdSlot(4), &mapped)],
            MappedControl::default(),
            false,
        )
        .expect("fallback spawn");
        let mut out = String::new();
        child
            .stdout
            .take()
            .unwrap()
            .read_to_string(&mut out)
            .unwrap();
        assert_eq!(child.wait().unwrap().code(), Some(0), "{out}");
        assert_eq!(out.trim(), "closed", "leaked fd {leak_fd} survived exec");
        std::fs::remove_dir_all(dir).ok();
    }
}
