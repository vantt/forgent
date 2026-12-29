//! Immutable, no-overwrite file installation in a caller-owned directory.
//!
//! The directory must already exist and remain trusted for the duration of the
//! call. This leaf does not establish directory ownership or create ancestors.
//! A successful install syncs both bytes and the parent directory. That is an OS
//! acknowledgement, not a claim that a particular device survives power loss.
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// The next temporary name of this process, the one shape [`sweep_stale_temps`] recognises.
pub(crate) fn next_temp_name() -> String {
    let seq = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
    format!(".durable-file-{}-{seq}.tmp", std::process::id())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Installed {
    Created,
    AlreadyExists,
}

/// Distinguishes errors before installation from errors after the name exists.
#[derive(Debug)]
pub struct InstallError {
    pub source: io::Error,
    /// The boundary the failure happened at: `name-check`, `temp-created`, `bytes-written`,
    /// `file-fsync`, `name-installed`, `temp-removed` or `parent-fsync`.
    pub step: &'static str,
    /// `Some(Created)` means the final name was installed (or replaced), but durability or
    /// cleanup failed. Never retry assuming that no effect occurred.
    pub installed: Option<Installed>,
    /// A failed checked write is retained here for diagnosis, never installed.
    pub temporary: Option<PathBuf>,
}
impl std::fmt::Display for InstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let installed = match self.installed {
            Some(Installed::Created) => "created",
            Some(Installed::AlreadyExists) => "already-exists",
            None => "none",
        };
        write!(
            f,
            "durable install failed at {} (installed: {installed}): {}",
            self.step, self.source
        )
    }
}
impl std::error::Error for InstallError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// Write all bytes, sync the file, install without replacement, remove the
/// temporary link and sync the parent. Errors preserve the observed effect.
/// Existing targets (including symlinks) are never opened or overwritten.
pub trait FileSystem: Send + Sync {
    fn checkpoint(&self, step: &'static str) -> io::Result<()>;
}
// A shared injected filesystem controls every boundary of an operation.
impl<T: FileSystem + ?Sized> FileSystem for &T {
    fn checkpoint(&self, step: &'static str) -> io::Result<()> {
        (**self).checkpoint(step)
    }
}
pub struct OsFileSystem;
impl FileSystem for OsFileSystem {
    fn checkpoint(&self, _: &'static str) -> io::Result<()> {
        Ok(())
    }
}
pub fn install_once(dir: &Path, name: &str, bytes: &[u8]) -> Result<Installed, InstallError> {
    install_with(dir, name, bytes, &OsFileSystem)
}
/// Inject failures after each real filesystem boundary; never bypass a write
/// or fsync. Errors retain the same installation evidence as OS failures.
pub fn install_with(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    filesystem: &dyn FileSystem,
) -> Result<Installed, InstallError> {
    install_ordered(dir, name, bytes, filesystem, None, &mut || Ok(()), &[])
}

/// [`install_with`] with additions for a caller that orders other durable
/// effects around one record. `alongside` runs on another thread while the
/// record's bytes are synced when present (`None` starts no worker thread).
/// Other fsyncs that must precede the record can
/// then share the filesystem's journal commit with it; `before_install`
/// runs once both finished and before the name is installed. The record
/// cannot exist until both returned `Ok`; an error leaves only the
/// temporary. `also_sync` are further directories synced together with
/// `dir` after the name is installed (for example the parent of a directory
/// created for this record); the install returns only after all are synced.
pub fn install_ordered(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    filesystem: &dyn FileSystem,
    alongside: Option<&(dyn Fn() -> io::Result<()> + Sync)>,
    before_install: &mut dyn FnMut() -> io::Result<()>,
    also_sync: &[&Path],
) -> Result<Installed, InstallError> {
    write_durably(
        dir,
        name,
        bytes,
        false,
        0o600,
        &mut |step| match step {
            "file-fsync" => {
                filesystem.checkpoint(step)?;
                before_install()
            }
            _ => filesystem.checkpoint(step),
        },
        Ordered {
            sync: true,
            also_sync,
            alongside,
        },
    )
}

/// Why a capped read failed: the file is longer than the cap, or it could not be opened or read.
#[derive(Debug)]
pub enum ReadCappedError {
    TooLarge,
    Io(io::Error),
}

/// The most of an agent-written run file (a run record, a result, a unit record) any reader takes whole: 1 MiB.
/// The run result reader and the run scan both read through this one value.
pub const AGENT_FILE_READ_CAP: u64 = 1024 * 1024;

/// Reads at most `cap` bytes of `path`; a file with more bytes is `TooLarge`, never read whole.
pub fn read_capped(path: &Path, cap: u64) -> Result<Vec<u8>, ReadCappedError> {
    use std::io::Read;
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|open| open.take(cap + 1).read_to_end(&mut bytes))
        .map_err(ReadCappedError::Io)?;
    if bytes.len() as u64 > cap {
        return Err(ReadCappedError::TooLarge);
    }
    Ok(bytes)
}

/// Sync several directories, each with its own fsync, issued concurrently
/// so a journaling filesystem can serve them with one commit. Returns after
/// every fsync finished; the first error wins.
pub fn sync_directories(dirs: &[&Path]) -> io::Result<()> {
    match dirs {
        [] => Ok(()),
        [one] => sync_directory(one),
        [first, rest @ ..] => std::thread::scope(|scope| {
            let others: Vec<_> = rest
                .iter()
                .map(|dir| scope.spawn(move || sync_directory(dir)))
                .collect();
            let mut result = sync_directory(first);
            for other in others {
                let synced = other
                    .join()
                    .unwrap_or_else(|_| Err(io::Error::other("directory sync panicked")));
                if result.is_ok() {
                    result = synced;
                }
            }
            result
        }),
    }
}

/// Install with the caller's historical Unix creation mode (still filtered by
/// umask). Other platforms use their normal creation permissions.
pub fn install_once_with_mode(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    mode: u32,
) -> Result<Installed, InstallError> {
    write_durably(
        dir,
        name,
        bytes,
        false,
        mode,
        &mut |_| Ok(()),
        Ordered::NONE,
    )
}

/// Replace a name atomically without opening its old target, then sync its parent.
pub fn replace_durably(dir: &Path, name: &str, bytes: &[u8]) -> Result<Installed, InstallError> {
    replace_durably_observed(dir, name, bytes, |_| Ok(()))
}

/// [`replace_durably`] without any fsync: a reader sees the old bytes or the new ones, and a crash may lose the
/// new ones. For a best-effort file that is rewritten under a lock other processes wait on.
pub fn replace_unsynced(dir: &Path, name: &str, bytes: &[u8]) -> Result<Installed, InstallError> {
    write_durably(
        dir,
        name,
        bytes,
        true,
        0o600,
        &mut |_| Ok(()),
        Ordered {
            sync: false,
            ..Ordered::NONE
        },
    )
}

/// Replace with a caller-selected Unix creation mode, filtered by umask.
pub fn replace_durably_with_mode(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    mode: u32,
) -> Result<Installed, InstallError> {
    write_durably(dir, name, bytes, true, mode, &mut |_| Ok(()), Ordered::NONE)
}

#[derive(Debug, Clone, Copy)]
pub enum ReplacePoint {
    Written,
    Synced,
    Renamed,
    DirectorySynced,
}

/// Observe real durability boundaries; observer errors preserve installation effects.
pub fn replace_durably_observed(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    mut observe: impl FnMut(ReplacePoint) -> io::Result<()>,
) -> Result<Installed, InstallError> {
    write_durably(
        dir,
        name,
        bytes,
        true,
        0o600,
        &mut |step| match step {
            "bytes-written" => observe(ReplacePoint::Written),
            "file-fsync" => observe(ReplacePoint::Synced),
            "name-installed" => observe(ReplacePoint::Renamed),
            "parent-fsync" => observe(ReplacePoint::DirectorySynced),
            _ => Ok(()),
        },
        Ordered::NONE,
    )
}

/// Effects an ordered install adds around one record (see [`install_ordered`]).
struct Ordered<'a> {
    /// `false` skips every fsync (see [`replace_unsynced`]).
    sync: bool,
    also_sync: &'a [&'a Path],
    alongside: Option<&'a (dyn Fn() -> io::Result<()> + Sync)>,
}

impl Ordered<'_> {
    const NONE: Ordered<'static> = Ordered {
        sync: true,
        also_sync: &[],
        alongside: None,
    };
}

/// One write path for both modes. `replace` renames over the name; otherwise the
/// name is installed without replacement. `checkpoint` runs after each real
/// filesystem boundary and its errors carry the effect observed so far.
fn write_durably(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    replace: bool,
    mode: u32,
    checkpoint: &mut dyn FnMut(&'static str) -> io::Result<()>,
    ordered: Ordered<'_>,
) -> Result<Installed, InstallError> {
    let Ordered {
        sync,
        also_sync,
        alongside,
    } = ordered;
    let mut components = Path::new(name).components();
    if name.is_empty()
        || !matches!(components.next(), Some(Component::Normal(_)))
        || components.next().is_some()
        || name.contains(['/', '\\', '\0'])
    {
        return Err(InstallError {
            source: io::Error::new(io::ErrorKind::InvalidInput, "expected one literal filename"),
            step: "name-check",
            installed: None,
            temporary: None,
        });
    }
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(mode).custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(not(unix))]
    let _ = mode;
    let (temporary, mut file) = loop {
        let path = dir.join(next_temp_name());
        if path == dir.join(name) {
            continue;
        }
        match options.open(&path) {
            Ok(file) => break (path, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(source) => {
                return Err(InstallError {
                    source,
                    step: "temp-created",
                    installed: None,
                    temporary: None,
                })
            }
        }
    };
    let error = |source, step, installed| InstallError {
        source,
        step,
        installed,
        temporary: Some(temporary.clone()),
    };
    checkpoint("temp-created").map_err(|e| error(e, "temp-created", None))?;
    // write_all retries short writes and reports WriteZero/EFBIG rather than
    // publishing a truncated record. Keep the temporary on every failure.
    file.write_all(bytes)
        .map_err(|e| error(e, "bytes-written", None))?;
    checkpoint("bytes-written").map_err(|e| error(e, "bytes-written", None))?;
    if sync {
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd;
            // Start the data writeback first, so the block allocation joins the
            // running journal transaction before `alongside` can commit it; the
            // fsync below stays the durability boundary either way.
            // SAFETY: sync_file_range on a descriptor this call owns.
            unsafe {
                libc::sync_file_range(
                    file.as_raw_fd(),
                    0,
                    0,
                    libc::SYNC_FILE_RANGE_WAIT_BEFORE
                        | libc::SYNC_FILE_RANGE_WRITE
                        | libc::SYNC_FILE_RANGE_WAIT_AFTER,
                );
            }
        }
        match alongside {
            Some(alongside) => std::thread::scope(|scope| {
                let other = scope.spawn(alongside);
                let synced = file.sync_all();
                let other = other
                    .join()
                    .unwrap_or_else(|_| Err(io::Error::other("concurrent durable step panicked")));
                synced.and(other)
            }),
            None => file.sync_all(),
        }
        .map_err(|e| error(e, "file-fsync", None))?;
    }
    checkpoint("file-fsync").map_err(|e| error(e, "file-fsync", None))?;
    drop(file);
    let target = dir.join(name);
    let installed = match if replace {
        fs::rename(&temporary, &target)
    } else {
        install_name(&temporary, &target)
    } {
        Ok(()) => Installed::Created,
        Err(e) if !replace && e.kind() == io::ErrorKind::AlreadyExists => Installed::AlreadyExists,
        Err(e) => return Err(error(e, "name-installed", None)),
    };
    // A rename consumed the temporary; only a no-replace install can leave one.
    let after_install = |step: &'static str| {
        let temporary = (!replace).then(|| temporary.clone());
        move |source| InstallError {
            source,
            step,
            installed: Some(installed),
            temporary,
        }
    };
    checkpoint("name-installed").map_err(after_install("name-installed"))?;
    if !replace {
        // Windows moves the temp; Unix links then unlinks. A surviving Unix temp
        // is an orphan, not a second record or permission to overwrite a target.
        #[cfg(not(windows))]
        fs::remove_file(&temporary).map_err(after_install("temp-removed"))?;
        #[cfg(windows)]
        if installed == Installed::AlreadyExists {
            fs::remove_file(&temporary).map_err(after_install("temp-removed"))?;
        }
        checkpoint("temp-removed").map_err(after_install("temp-removed"))?;
        if installed == Installed::AlreadyExists {
            // Nothing was installed and the loser's temporary is gone: there is no new name to make durable.
            return Ok(installed);
        }
    }
    let mut dirs = vec![dir];
    dirs.extend_from_slice(also_sync);
    if !sync {
        return Ok(installed);
    }
    sync_directories(&dirs).map_err(|source| InstallError {
        source,
        step: "parent-fsync",
        installed: Some(installed),
        temporary: None,
    })?;
    checkpoint("parent-fsync").map_err(|source| InstallError {
        source,
        step: "parent-fsync",
        installed: Some(installed),
        temporary: None,
    })?;
    Ok(installed)
}

#[cfg(not(windows))]
fn install_name(from: &Path, to: &Path) -> io::Result<()> {
    fs::hard_link(from, to)
}

#[cfg(windows)]
fn install_name(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
    let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
    let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
    // No MOVEFILE_REPLACE_EXISTING: an existing destination must win.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Sync a directory explicitly. Unsupported filesystems/platforms return an
/// error; callers must not silently upgrade this to stable-media durability.
pub fn sync_directory(dir: &Path) -> io::Result<()> {
    #[cfg(windows)]
    let file = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;
        OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(dir)?
    };
    #[cfg(not(windows))]
    let file = fs::File::open(dir)?;
    file.sync_all()
}

/// True for the exact temporary name a write in this crate creates:
/// `.durable-file-<pid>-<seq>.tmp` with decimal pid and seq.
pub fn is_own_temporary(name: &str) -> bool {
    name.strip_prefix(".durable-file-")
        .and_then(|n| n.strip_suffix(".tmp"))
        .and_then(|n| n.split_once('-'))
        .is_some_and(|(pid, seq)| {
            [pid, seq]
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        })
}

/// Removes one temporary; `Ok(false)` means a writer is moving it right now and it is left for the next sweep.
#[cfg(not(windows))]
fn remove_temporary(path: &Path) -> io::Result<bool> {
    fs::remove_file(path).map(|()| true)
}

/// Windows deletes the file object, not the name: a delete issued by name while a writer renames the same
/// file into place would take the writer's finished file with it. The sweep instead opens the temporary
/// with delete-on-close and without delete sharing, so the writer's rename either happened before the open
/// (the name is gone: `NotFound`) or is refused for as long as the sweep holds it (`Ok(false)`).
#[cfg(windows)]
fn remove_temporary(path: &Path) -> io::Result<bool> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Foundation::ERROR_SHARING_VIOLATION;
    use windows_sys::Win32::Storage::FileSystem::{
        DELETE, FILE_FLAG_DELETE_ON_CLOSE, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        FILE_SHARE_WRITE,
    };
    match OpenOptions::new()
        .access_mode(DELETE)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_DELETE_ON_CLOSE | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(_) => Ok(true),
        Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION as i32) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Remove temporaries a killed or failed write left in `dir` (this crate keeps a
/// failed temporary for diagnosis), then sync the directory when any was removed.
/// Recovery only: the caller must exclude every live writer of `dir`. A missing
/// `dir` has nothing to sweep, and a temporary a writer renames into place between the
/// listing and the removal is skipped, not an error. Returns how many temporaries this call removed.
pub fn sweep_stale_temps(dir: &Path) -> io::Result<usize> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e),
    };
    let mut removed = 0;
    for entry in entries {
        let entry = entry?;
        if entry.file_name().to_str().is_some_and(is_own_temporary) {
            match remove_temporary(&entry.path()) {
                Ok(true) => removed += 1,
                Ok(false) => {}
                // A writer that holds only its own lock (the seal lock, not the append lock the sweeping
                // callers hold) renamed this temporary into place between our directory listing and this
                // removal: the temporary is gone, which is what the sweep wanted.
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
    }
    if removed > 0 {
        sync_directory(dir)?;
    }
    Ok(removed)
}

/// Windows counterpart of the no-follow open: opens `path` with `options` without following a
/// reparse point (symlink, junction) at the leaf, and refuses a handle that is one or is not a
/// regular file. Replaces any custom flags already set on `options`. Components above the leaf
/// are the caller's trusted directory.
#[cfg(windows)]
pub fn open_no_reparse(options: &mut OpenOptions, path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT,
    };
    let file = options
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let metadata = file.metadata()?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "refused: not a regular file (link or reparse point)",
        ));
    }
    Ok(file)
}

mod beneath_types;
pub use beneath_types::{BeneathError, BeneathRefusal, DirIdentity, Read};
#[cfg(unix)]
mod beneath;
/// The Windows counterpart of the no-follow door (`beneath.rs`): the same names and the same refusals.
#[cfg(windows)]
#[path = "beneath_windows.rs"]
mod beneath;
pub use beneath::{
    ensure_dir_beneath, open_beneath, open_beneath_with, open_dir_beneath, Dir, OpenedFile,
    Strategy,
};

#[cfg(unix)]
use rustix::{
    fs::{fchmod, fsync, openat, renameat, unlinkat, AtFlags, Mode, OFlags},
    io::Errno,
};
#[cfg(unix)]
use std::ffi::OsStr;

/// The write half of [`Dir`]: lives beside the other durable writes of this door.
#[cfg(unix)]
impl Dir {
    /// Replace `name` in this directory atomically, every step relative to this descriptor so no path is resolved
    /// again: a new temporary (exclusive, no-follow) given exactly `mode` through its descriptor (not filtered by the
    /// umask), the bytes written and synced, renamed over `name`, then the directory synced. A failure before the
    /// rename removes the temporary. The error's `step` is that of [`InstallError`]; `installed` is set when
    /// the rename happened.
    pub fn replace(&self, name: &OsStr, bytes: &[u8], mode: u32) -> Result<(), InstallError> {
        let fail = |source: io::Error, step: &'static str, installed| InstallError {
            source,
            step,
            installed,
            temporary: None,
        };
        beneath_types::plain_name(name).map_err(|e| {
            fail(
                io::Error::new(io::ErrorKind::InvalidInput, e.to_string()),
                "name-check",
                None,
            )
        })?;
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let (temporary, fd) = loop {
            let temporary = next_temp_name();
            match openat(
                &self.0,
                temporary.as_str(),
                flags,
                Mode::from_raw_mode(0o600),
            ) {
                Ok(fd) => break (temporary, fd),
                Err(Errno::EXIST) => continue,
                Err(errno) => return Err(fail(errno.into(), "temp-created", None)),
            }
        };
        let written = (|| -> Result<(), (io::Error, &'static str)> {
            fchmod(&fd, Mode::from_raw_mode(mode as _)).map_err(|e| (e.into(), "temp-created"))?;
            let mut file = fs::File::from(fd);
            file.write_all(bytes).map_err(|e| (e, "bytes-written"))?;
            file.sync_all().map_err(|e| (e, "file-fsync"))?;
            renameat(&self.0, temporary.as_str(), &self.0, name)
                .map_err(|e| (e.into(), "name-installed"))
        })();
        if let Err((source, step)) = written {
            let _ = unlinkat(&self.0, temporary.as_str(), AtFlags::empty());
            return Err(fail(source, step, None));
        }
        fsync(&self.0).map_err(|e| fail(e.into(), "parent-fsync", Some(Installed::Created)))
    }
}

/// Atomically swaps two existing paths (a file with a directory, say): no instant exists in which either path is
/// missing. `renameat2(RENAME_EXCHANGE)` on Linux, `renamex_np(RENAME_SWAP)` on macOS, `Unsupported` elsewhere. A
/// caller reads `ENOSYS`, `EINVAL` and `EOPNOTSUPP` as "this filesystem cannot".
pub fn exchange_paths(a: &Path, b: &Path) -> io::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::os::unix::ffi::OsStrExt;
        let a = std::ffi::CString::new(a.as_os_str().as_bytes())?;
        let b = std::ffi::CString::new(b.as_os_str().as_bytes())?;
        // SAFETY: both arguments are NUL-terminated strings that outlive the call.
        #[cfg(target_os = "linux")]
        let result = unsafe {
            libc::renameat2(
                libc::AT_FDCWD,
                a.as_ptr(),
                libc::AT_FDCWD,
                b.as_ptr(),
                libc::RENAME_EXCHANGE,
            )
        };
        // SAFETY: as above.
        #[cfg(target_os = "macos")]
        let result = unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (a, b);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "atomic path exchange is unavailable on this platform",
        ))
    }
}

#[cfg(test)]
mod tests {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn exchanging_a_file_with_a_directory_leaves_no_instant_without_the_path() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("durable-file-exchange-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (file, folder) = (dir.join("a"), dir.join("b"));
        std::fs::write(&file, b"x").unwrap();
        std::fs::create_dir(&folder).unwrap();
        let stop = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let watcher = scope.spawn(|| {
                let mut missing = 0u32;
                while !stop.load(Ordering::Relaxed) {
                    if std::fs::symlink_metadata(&file).is_err() {
                        missing += 1;
                    }
                }
                missing
            });
            for _ in 0..2000 {
                super::exchange_paths(&file, &folder).unwrap();
            }
            stop.store(true, Ordering::Relaxed);
            assert_eq!(
                watcher.join().unwrap(),
                0,
                "the path was missing during an exchange"
            );
        });
        // An even number of swaps put them back.
        assert!(file.is_file() && folder.is_dir());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    use super::{is_own_temporary, next_temp_name, read_capped, ReadCappedError};

    // One byte past the cap is a named too-large error, apart from an unreadable path.
    #[test]
    fn capped_read_returns_bytes_up_to_the_cap_and_names_too_large_apart_from_io() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("durable-file-cap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("f");
        std::fs::write(&file, b"abcd").unwrap();
        assert_eq!(read_capped(&file, 4).unwrap(), b"abcd");
        assert!(matches!(
            read_capped(&file, 3),
            Err(ReadCappedError::TooLarge)
        ));
        assert!(matches!(
            read_capped(&dir.join("absent"), 3),
            Err(ReadCappedError::Io(_))
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // The exported predicate is its own contract now: callers outside this crate judge names they did
    // not create, so it must accept exactly the shape `next_temp_name` emits and nothing near it.
    // `sweep_stale_temps` proves which names it deletes from a directory, not how a lone name judges.
    #[test]
    fn temp_name_predicate_accepts_its_own_shape_and_nothing_near_it() {
        assert!(is_own_temporary(&next_temp_name()));
        assert!(is_own_temporary(".durable-file-123-0.tmp"));
        for rejected in [
            ".durable-file-not-ours.tmp",
            ".durable-file--5.tmp",
            ".durable-file-1-.tmp",
            ".durable-file-1-2-3.tmp",
            ".durable-file-1-2.txt",
            "durable-file-1-2.tmp",
            "",
        ] {
            assert!(!is_own_temporary(rejected), "matched {rejected}");
        }
    }
}
