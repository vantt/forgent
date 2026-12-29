//! Children a long-lived caller starts, reaps and waits for.
//!
//! [`spawn_supervised`] starts a child that leads its own session (Unix) or process group with a hidden console
//! (Windows) and inherits its three streams and no other handle of the caller. [`wait_any`] sleeps until one of
//! several such children exits. Dropping a [`SupervisedChild`] never ends the child; on Unix a child dropped while
//! it runs is never reaped, so a long-lived caller keeps each handle until [`SupervisedChild::try_wait`] answers.

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::time::{Duration, Instant};

#[cfg(unix)]
use crate::mapped::{spawn_mapped, MappedChild, MappedLead, MappedSpawn, MappedStdio};
#[cfg(windows)]
use crate::platform::windows_spawn::{spawn, ChildStdio, SpawnSpec, Spawned};

/// How often a wait looks again where the OS gives nothing to sleep on.
const POLL_STEP: Duration = Duration::from_millis(50);

/// Everything about a child [`spawn_supervised`] starts.
#[derive(Debug)]
pub struct SupervisedSpawn<'a> {
    /// Program and arguments.
    pub argv: Vec<OsString>,
    /// The child's working directory.
    pub cwd: PathBuf,
    /// The child's whole environment: nothing of the caller's is added.
    pub env: Vec<(OsString, OsString)>,
    /// Where standard output and standard error go; `None` is nowhere.
    pub output: Option<&'a File>,
    /// `true` gives the child a standard input the caller holds open until [`SupervisedChild::close_input`], or
    /// until the caller is gone; `false` gives it an empty one.
    pub input: bool,
}

/// A child started by [`spawn_supervised`].
pub struct SupervisedChild {
    #[cfg(unix)]
    child: MappedChild,
    /// Readable once the child exits; `None` where the kernel has no pidfd.
    #[cfg(target_os = "linux")]
    exit: Option<std::os::fd::OwnedFd>,
    #[cfg(windows)]
    child: Spawned,
}

/// Start `request` (see the module note).
pub fn spawn_supervised(request: &SupervisedSpawn) -> io::Result<SupervisedChild> {
    #[cfg(unix)]
    {
        let sink = request.output.map_or(MappedStdio::Null, MappedStdio::File);
        let child = spawn_mapped(
            &MappedSpawn {
                argv: request.argv.clone(),
                env: request.env.clone(),
                clear_env: true,
                cwd: Some(request.cwd.clone()),
                lead: MappedLead::Session,
                stdio: [
                    if request.input {
                        MappedStdio::Piped
                    } else {
                        MappedStdio::Null
                    },
                    sink,
                    sink,
                ],
            },
            &[],
        )?;
        Ok(SupervisedChild {
            #[cfg(target_os = "linux")]
            exit: crate::control::exit_descriptor(child.id()),
            child,
        })
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW};
        let Some((program, args)) = request.argv.split_first() else {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "argv is empty"));
        };
        let sink = || -> io::Result<ChildStdio> {
            Ok(match request.output {
                Some(file) => ChildStdio::File(file.try_clone()?),
                None => ChildStdio::Null,
            })
        };
        let child = spawn(SpawnSpec {
            program: program.clone(),
            args: args.to_vec(),
            cwd: Some(request.cwd.clone()),
            env: Some(request.env.clone()),
            creation_flags: CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP,
            stdin: if request.input {
                ChildStdio::Piped
            } else {
                ChildStdio::Null
            },
            stdout: sink()?,
            stderr: sink()?,
        })?;
        Ok(SupervisedChild { child })
    }
}

impl SupervisedChild {
    /// The child's pid.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Close the child's standard input, which a child started with [`SupervisedSpawn::input`] reads as being
    /// asked to stop. Without one there is nothing to close.
    pub fn close_input(&mut self) {
        self.child.stdin = None;
    }

    /// The exit status once the child has exited (reaping it), else `None`.
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        #[cfg(unix)]
        {
            self.child.try_wait()
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::ExitStatusExt;
            Ok(self.child.try_wait()?.map(ExitStatus::from_raw))
        }
    }

    /// End the child at once (the child alone, not what it started). A child that already exited is not an error.
    pub fn kill(&mut self) -> io::Result<()> {
        #[cfg(unix)]
        {
            self.child.kill()
        }
        #[cfg(windows)]
        {
            // Ending a process that has already exited is refused with "access denied".
            match self.child.kill() {
                Err(_) if self.child.try_wait()?.is_some() => Ok(()),
                other => other,
            }
        }
    }
}

/// Sleep until one of `children` has exited or `timeout` has passed; `true` when one has, and its
/// [`SupervisedChild::try_wait`] then answers. A child that exited earlier counts. An empty list is a plain sleep.
pub fn wait_any(children: &mut [&mut SupervisedChild], timeout: Duration) -> io::Result<bool> {
    let start = Instant::now();
    for child in children.iter_mut() {
        if child.try_wait()?.is_some() {
            return Ok(true);
        }
    }
    if children.is_empty() {
        std::thread::sleep(timeout);
        return Ok(false);
    }
    wait_running(children, start, timeout)
}

/// Look at every child each [`POLL_STEP`]: the wait for an OS or a list the event wait cannot serve.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn poll_in_steps(
    children: &mut [&mut SupervisedChild],
    start: Instant,
    timeout: Duration,
) -> io::Result<bool> {
    loop {
        for child in children.iter_mut() {
            if child.try_wait()?.is_some() {
                return Ok(true);
            }
        }
        let left = timeout.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Ok(false);
        }
        std::thread::sleep(left.min(POLL_STEP));
    }
}

/// Whole milliseconds of `left`, rounded up so a wait never ends before its time, and at most `most`.
#[cfg(any(target_os = "linux", windows))]
fn millis_up(left: Duration, most: u32) -> u32 {
    u32::try_from(left.as_nanos().div_ceil(1_000_000)).map_or(most, |ms| ms.min(most))
}

#[cfg(target_os = "linux")]
fn wait_running(
    children: &mut [&mut SupervisedChild],
    start: Instant,
    timeout: Duration,
) -> io::Result<bool> {
    use std::os::fd::AsRawFd;
    let mut fds = Vec::with_capacity(children.len());
    for child in children.iter() {
        let Some(exit) = &child.exit else {
            return poll_in_steps(children, start, timeout);
        };
        fds.push(libc::pollfd {
            fd: exit.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        });
    }
    loop {
        let left = timeout.saturating_sub(start.elapsed());
        let millis = millis_up(left, libc::c_int::MAX as u32) as libc::c_int;
        // SAFETY: `fds` is a live array of its own length, over descriptors `children` owns.
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, millis) };
        match ready {
            0 if start.elapsed() >= timeout => return Ok(false),
            0 => {}
            n if n > 0 => return Ok(true),
            _ => {
                let err = io::Error::last_os_error();
                if err.kind() != io::ErrorKind::Interrupted {
                    return Err(err);
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn wait_running(
    children: &mut [&mut SupervisedChild],
    start: Instant,
    timeout: Duration,
) -> io::Result<bool> {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    // SAFETY: kqueue has no preconditions.
    let raw = unsafe { libc::kqueue() };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new descriptor owned by nobody else.
    let queue = unsafe { OwnedFd::from_raw_fd(raw) };
    // SAFETY: plain data; zero is its empty value.
    let empty: libc::kevent = unsafe { std::mem::zeroed() };
    for (index, child) in children.iter_mut().enumerate() {
        let mut change = empty;
        change.ident = child.id() as libc::uintptr_t;
        change.filter = libc::EVFILT_PROC;
        change.flags = libc::EV_ADD | libc::EV_ONESHOT;
        change.fflags = libc::NOTE_EXIT;
        change.udata = index as *mut libc::c_void;
        // SAFETY: one change, no events asked for.
        let added = unsafe {
            libc::kevent(
                queue.as_raw_fd(),
                &change,
                1,
                std::ptr::null_mut(),
                0,
                std::ptr::null(),
            )
        };
        if added < 0 {
            let err = io::Error::last_os_error();
            // The child exited before it could be watched.
            if err.raw_os_error() == Some(libc::ESRCH) {
                return reaped(child);
            }
            return Err(err);
        }
    }
    let mut event = empty;
    loop {
        let left = timeout.saturating_sub(start.elapsed());
        let wait = libc::timespec {
            tv_sec: libc::time_t::try_from(left.as_secs()).unwrap_or(libc::time_t::MAX),
            tv_nsec: left.subsec_nanos() as libc::c_long,
        };
        // SAFETY: no changes, room for one event, a live timeout.
        let ready =
            unsafe { libc::kevent(queue.as_raw_fd(), std::ptr::null(), 0, &mut event, 1, &wait) };
        match ready {
            0 if start.elapsed() >= timeout => return Ok(false),
            0 => {}
            n if n > 0 => return reaped(children[event.udata as usize]),
            _ => {
                let err = io::Error::last_os_error();
                if err.kind() != io::ErrorKind::Interrupted {
                    return Err(err);
                }
            }
        }
    }
}

/// macOS can report an exit a moment before `waitpid` can collect it: stay until it can.
#[cfg(target_os = "macos")]
fn reaped(child: &mut SupervisedChild) -> io::Result<bool> {
    while child.try_wait()?.is_none() {
        std::thread::sleep(Duration::from_millis(1));
    }
    Ok(true)
}

#[cfg(windows)]
fn wait_running(
    children: &mut [&mut SupervisedChild],
    start: Instant,
    timeout: Duration,
) -> io::Result<bool> {
    use windows_sys::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{WaitForMultipleObjects, INFINITE};
    // One call takes at most this many handles (`MAXIMUM_WAIT_OBJECTS`).
    const MOST: usize = 64;
    if children.len() > MOST {
        return poll_in_steps(children, start, timeout);
    }
    let handles: Vec<HANDLE> = children
        .iter()
        .map(|child| child.child.as_raw_handle() as HANDLE)
        .collect();
    loop {
        let left = timeout.saturating_sub(start.elapsed());
        // SAFETY: `handles` are process handles `children` keeps open for the whole call.
        let woke = unsafe {
            WaitForMultipleObjects(
                handles.len() as u32,
                handles.as_ptr(),
                0,
                millis_up(left, INFINITE - 1),
            )
        };
        match woke {
            WAIT_TIMEOUT if start.elapsed() >= timeout => return Ok(false),
            WAIT_TIMEOUT => {}
            n if n.wrapping_sub(WAIT_OBJECT_0) < handles.len() as u32 => return Ok(true),
            _ => return Err(io::Error::last_os_error()),
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn wait_running(
    children: &mut [&mut SupervisedChild],
    start: Instant,
    timeout: Duration,
) -> io::Result<bool> {
    poll_in_steps(children, start, timeout)
}
