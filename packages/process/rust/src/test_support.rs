//! Helpers for tests that execute a file they just wrote (feature `test-support`, dev-dependency only).
//!
//! A file one test thread writes stays open for writing in any child another test thread forks at that
//! moment, and exec of it then fails with "text file busy" (ETXTBSY) until that child execs. Two doors:
//! [`install_executable`] writes the executed copy in a process of its own, so no fork here ever holds it
//! open and no retry is needed; [`retry_on_busy`] bounds a retry for a test that cannot write its own file
//! (production code wrote it).

use std::io;
#[cfg(unix)]
use std::path::Path;
use std::time::Duration;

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
        struct RemoveOnDrop(std::path::PathBuf);
        impl Drop for RemoveOnDrop {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let guard = RemoveOnDrop(
            std::env::temp_dir().join(format!("fgos-test-support-{}", std::process::id())),
        );
        let dir = &guard.0;
        let script = dir.join("nested/probe");
        install_script(&script, b"#!/bin/sh\nprintf ok\n");
        let out = std::process::Command::new(&script).output().unwrap();
        assert_eq!(out.stdout, b"ok");
        assert!(!dir.join("nested/probe.src").exists());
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
