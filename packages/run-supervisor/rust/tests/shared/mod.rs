//! The helpers `portable` and `support` both use, and that neither platform's
//! half owns: the two waits every supervisor and gate test polls with, and the
//! tag that names a fixture directory after the test file that asked for it.
//! Nothing here touches an OS API, so both halves build everywhere.
#![allow(dead_code)]

use std::fs;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The text of `path` once it holds something, polled every 10 ms; panics after `limit`.
pub fn wait_for(path: &Path, limit: Duration) -> String {
    let start = Instant::now();
    loop {
        if let Ok(text) = fs::read_to_string(path) {
            if !text.trim().is_empty() {
                return text;
            }
        }
        assert!(start.elapsed() < limit, "{} never written", path.display());
        sleep(Duration::from_millis(10));
    }
}

/// Polls `cond` every 10 ms until it holds; panics naming `what` after `limit`.
pub fn wait_until(limit: Duration, what: &str, mut cond: impl FnMut() -> bool) {
    let start = Instant::now();
    while !cond() {
        assert!(start.elapsed() < limit, "timed out waiting for {what}");
        sleep(Duration::from_millis(10));
    }
}

/// The test file that owns a fixture directory. The aggregate `all` binary runs every file in one process with
/// one pid, so a directory named after the pid and a caller-chosen `name` is not unique: two files that pick the
/// same name would delete each other's fixture. `#[track_caller]` carries the calling file into the directory,
/// so every file has its own names.
#[track_caller]
pub fn owner_tag() -> String {
    let file = std::panic::Location::caller().file();
    let stem = file.rsplit(['/', '\\']).next().unwrap_or(file);
    stem.trim_end_matches(".rs")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}
