//! Shared by the engine's integration tests; each test file declares `mod common;`.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Pins this test process's file-creation mask to 002, once. The recorded vectors were taken at umask 002 and the
/// code under test creates files and directories the way `mkdir -p` and `open` do (0777/0666 narrowed by the process
/// umask), so a vector that names a mode only means the same thing at one umask. Pinning it makes a test binary give
/// the same answer on a machine at umask 002 and on a runner at 022.
#[cfg(unix)]
pub fn pin_recorded_umask() {
    static PIN: std::sync::Once = std::sync::Once::new();
    // SAFETY: `umask` only swaps this process's file-creation mask and cannot fail.
    PIN.call_once(|| unsafe {
        libc::umask(0o002);
    });
}

#[cfg(not(unix))]
pub fn pin_recorded_umask() {}

/// A scratch directory removed when it goes out of scope, passed or failed, so a test leaves no tree behind.
pub struct Scratch(pub PathBuf);

impl std::ops::Deref for Scratch {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fresh scratch directory (its real path) named `fgos-{prefix}-{label}-{pid}-{n}`; two calls never share one.
pub fn scratch(prefix: &str, label: &str) -> Scratch {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-{prefix}-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    // Its real path in the plain spelling: the long name where the temp dir carries a short one, and no `\\?\` prefix
    // that a `/` joined onto it would turn into an invalid name.
    Scratch(fgos_process::path::plain_path(
        &std::fs::canonicalize(&dir).unwrap(),
    ))
}

// Each test binary that loads this file uses some of them.
#[allow(unused_imports)]
pub use fgos_process::vector_paths::{
    json_escaped, native, native_abs, native_text, posix, posix_str, posix_text,
};
