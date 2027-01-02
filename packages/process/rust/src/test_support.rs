//! Helpers for tests that execute a file they just wrote (feature `test-support`, dev-dependency only).
//!
//! A file one test thread writes stays open for writing in any child another test thread forks at that
//! moment, and exec of it then fails with "text file busy" (ETXTBSY) until that child execs. Two doors:
//! [`install_executable`] writes the executed copy in a process of its own, so no fork here ever holds it
//! open and no retry is needed; [`retry_on_busy`] bounds a retry for a test that cannot write its own file
//! (production code wrote it). A third, [`Scratch`], is the one door for a test's scratch directory, and
//! [`temp_dir`] is what a test names its own fixture paths under.

use std::io;
#[cfg(unix)]
use std::path::Path;
use std::time::Duration;

/// A scratch directory under the temp dir that a test owns: its name starts with `prefix`, its path is
/// canonical in the plain spelling ([`canonical`]), and the directory is removed when the value is dropped, so it also leaves when the test fails
/// (a panic unwinds through the drop). A test that needs it past a call keeps the value alive.
pub struct Scratch {
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
}

impl Scratch {
    pub fn new(prefix: &str) -> Scratch {
        Scratch::new_in(&std::env::temp_dir(), prefix)
    }

    /// Like [`Scratch::new`], under `parent` instead of the temp dir.
    pub fn new_in(parent: &std::path::Path, prefix: &str) -> Scratch {
        let dir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(parent)
            .unwrap();
        let path = canonical(dir.path());
        Scratch { _dir: dir, path }
    }
}

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.path
    }
}

impl AsRef<std::path::Path> for Scratch {
    fn as_ref(&self) -> &std::path::Path {
        &self.path
    }
}

impl AsRef<std::ffi::OsStr> for Scratch {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.path.as_os_str()
    }
}

/// The real path of a directory just made, written so that Git, a shell and a `file:` URL take it: Windows
/// canonicalizes to the verbatim `\\?\` form, which all of them refuse.
fn canonical(path: &std::path::Path) -> std::path::PathBuf {
    crate::path::plain_path(&std::fs::canonicalize(path).unwrap())
}

/// The temp directory of this test process: what a test joins its fixture names to instead of
/// `std::env::temp_dir()`. Everything under it leaves when the process exits, after passing and after failing
/// tests alike, so no test has to remember a cleanup. A process killed by a signal leaves it behind, and so
/// does a failing test run on Windows, where `std::process::exit` runs no exit handler.
pub fn temp_dir() -> std::path::PathBuf {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| process_dir(&std::env::temp_dir()))
        .clone()
}

/// [`temp_dir`] under `/tmp`, for a unix socket: `sun_path` holds about 107 bytes, which a long `TMPDIR`
/// alone can fill.
#[cfg(unix)]
pub fn short_temp_dir() -> std::path::PathBuf {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| process_dir(std::path::Path::new("/tmp")))
        .clone()
}

/// A directory under `parent`, registered for removal at process exit. The name is short, for socket paths.
fn process_dir(parent: &std::path::Path) -> std::path::PathBuf {
    static OWNED: std::sync::Mutex<Vec<(u32, std::path::PathBuf)>> =
        std::sync::Mutex::new(Vec::new());
    let dir = tempfile::Builder::new()
        .prefix("t")
        .tempdir_in(parent)
        .unwrap();
    let path = canonical(&dir.keep());
    let mut owned = OWNED.lock().unwrap();
    #[cfg(any(unix, windows))]
    if owned.is_empty() {
        extern "C" fn remove_owned() {
            // A fork that exits must not remove the directory its parent is still using.
            if let Ok(owned) = OWNED.try_lock() {
                for (_, path) in owned.iter().filter(|(pid, _)| *pid == std::process::id()) {
                    remove_tree(path);
                }
            }
        }
        // SAFETY: registers a plain function that takes no arguments and unwinds nowhere.
        unsafe { libc::atexit(remove_owned) };
    }
    owned.push((std::process::id(), path.clone()));
    path
}

/// Removes `path`, including directories a test made read-only.
#[cfg(any(unix, windows))]
fn remove_tree(path: &std::path::Path) {
    if std::fs::remove_dir_all(path).is_ok() {
        return;
    }
    fn open_up(dir: &std::path::Path) {
        make_writable(dir);
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                open_up(&entry.path());
            }
        }
    }
    open_up(path);
    let _ = std::fs::remove_dir_all(path);
}

#[cfg(unix)]
fn make_writable(dir: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
}

#[cfg(windows)]
fn make_writable(dir: &std::path::Path) {
    if let Ok(metadata) = std::fs::metadata(dir) {
        let mut permissions = metadata.permissions();
        permissions.set_readonly(false);
        let _ = std::fs::set_permissions(dir, permissions);
    }
}

/// The file in a directory that names the process it belongs to.
#[cfg(any(unix, windows))]
const OWNER_RECORD: &str = ".owner";

/// Names this process as the owner of `dir`, a directory a test keeps after a failure for a person to look at.
/// [`remove_dead_dirs`] removes it once this process is gone.
#[cfg(any(unix, windows))]
pub fn record_owner(dir: &std::path::Path) {
    if let Some(owner) = crate::facts::self_identity() {
        let record = owner.to_record().to_json().to_string();
        std::fs::write(dir.join(OWNER_RECORD), record).unwrap();
    }
}

/// Removes the directories under `parent` whose name starts with `prefix`, whose owner record is at least `keep`
/// old and names a process that is provably dead. A directory with no readable record, or whose owner cannot be
/// judged from here, stays.
#[cfg(any(unix, windows))]
pub fn remove_dead_dirs(parent: &std::path::Path, prefix: &str, keep: Duration) {
    use crate::facts::{judge_here, Record, Verdict};
    for entry in std::fs::read_dir(parent).into_iter().flatten().flatten() {
        let named = entry.file_name().to_string_lossy().starts_with(prefix);
        if !named || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let record = entry.path().join(OWNER_RECORD);
        let old = std::fs::metadata(&record)
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age >= keep));
        let dead = old
            && std::fs::read(&record)
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .is_some_and(|value| judge_here(&Record::from_json(&value)) == Verdict::Dead);
        if dead {
            remove_tree(&entry.path());
        }
    }
}

const BUSY_TRIES: usize = 50;
const BUSY_PAUSE: Duration = Duration::from_millis(20);

/// Sets the modification time of a file or a directory. Windows refuses a time change through a read-only handle
/// and refuses to open a directory without backup semantics, so the handle asks for attribute-write access there.
pub fn set_modified(path: &std::path::Path, at: std::time::SystemTime) {
    let mut open = std::fs::OpenOptions::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        open.access_mode(FILE_WRITE_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    }
    #[cfg(not(windows))]
    open.read(true);
    open.open(path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(at))
        .unwrap();
}

/// Copies `from` to `to` with mode 0755 through `install`, which runs as its own process.
#[cfg(unix)]
pub fn install_executable(from: &Path, to: &Path) {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let status = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(from)
        .arg(to)
        .status()
        .unwrap();
    assert!(status.success(), "install {from:?} {to:?} failed");
}

/// Writes `bytes` as an executable at `to`: staged beside it as `<name>.src`, installed, staging removed.
#[cfg(unix)]
pub fn install_script(to: &Path, bytes: &[u8]) {
    let mut name = to.file_name().unwrap().to_os_string();
    name.push(".src");
    let staging = to.with_file_name(name);
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(&staging, bytes).unwrap();
    install_executable(&staging, to);
    std::fs::remove_file(&staging).unwrap();
}

/// Runs `start` until it stops answering "text file busy", at most [`BUSY_TRIES`] times with a short pause;
/// the last answer is returned as it came.
pub fn retry_on_busy<T>(mut start: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for _ in 1..BUSY_TRIES {
        match start() {
            Err(e) if e.kind() == io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(BUSY_PAUSE)
            }
            other => return other,
        }
    }
    start()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn an_installed_script_runs_and_leaves_no_staging_file() {
        let dir = Scratch::new("fgos-test-support-");
        let script = dir.join("nested/probe");
        install_script(&script, b"#!/bin/sh\nprintf ok\n");
        let out = std::process::Command::new(&script).output().unwrap();
        assert_eq!(out.stdout, b"ok");
        assert!(!dir.join("nested/probe.src").exists());
    }

    #[test]
    fn a_scratch_directory_is_removed_when_its_test_fails() {
        let kept = std::sync::Mutex::new(None);
        let failed = std::panic::catch_unwind(|| {
            let dir = Scratch::new("fgos-scratch-proof-");
            std::fs::write(dir.join("left"), b"x").unwrap();
            *kept.lock().unwrap() = Some(dir.to_path_buf());
            panic!("the test fails with the directory in use");
        });
        assert!(failed.is_err());
        let path = kept.lock().unwrap().take().unwrap();
        assert!(!path.exists(), "{} was leaked", path.display());
    }

    #[test]
    fn only_an_old_directory_of_a_dead_process_is_removed() {
        let parent = Scratch::new("fgos-owner-proof-");
        let keep = Duration::from_secs(3600);
        let past = std::time::SystemTime::now() - keep * 2;
        let dir = |name: &str| {
            let dir = parent.join(name);
            std::fs::create_dir_all(dir.join("held")).unwrap();
            dir
        };
        let owned_by_a_killed_process = |name: &str| {
            let dir = dir(name);
            let mut owner = std::process::Command::new("sleep")
                .arg("600")
                .spawn()
                .unwrap();
            let id = crate::ProcId(owner.id());
            let record = crate::facts::identity_of_child(id).unwrap().to_record();
            std::fs::write(dir.join(OWNER_RECORD), record.to_json().to_string()).unwrap();
            owner.kill().unwrap();
            owner.wait().unwrap();
            dir
        };
        let dead = owned_by_a_killed_process("w-dead");
        let fresh = owned_by_a_killed_process("w-fresh");
        let other_prefix = owned_by_a_killed_process("x-dead");
        let live = dir("w-live");
        record_owner(&live);
        let unowned = dir("w-unowned");
        for aged in [&dead, &other_prefix, &live] {
            set_modified(&aged.join(OWNER_RECORD), past);
        }

        remove_dead_dirs(&parent, "w-", keep);

        assert!(!dead.exists(), "the dead process's directory stayed");
        for kept in [fresh, other_prefix, live, unowned] {
            assert!(kept.exists(), "{} was removed", kept.display());
        }
    }

    #[test]
    fn a_start_answered_busy_is_tried_again_and_other_errors_come_back_at_once() {
        let mut calls = 0;
        let ok = retry_on_busy(|| {
            calls += 1;
            if calls < 3 {
                Err(io::ErrorKind::ExecutableFileBusy.into())
            } else {
                Ok(calls)
            }
        });
        assert_eq!(ok.unwrap(), 3);
        let mut calls = 0;
        let other: io::Result<()> = retry_on_busy(|| {
            calls += 1;
            Err(io::ErrorKind::NotFound.into())
        });
        assert_eq!(other.unwrap_err().kind(), io::ErrorKind::NotFound);
        assert_eq!(calls, 1);
    }
}
