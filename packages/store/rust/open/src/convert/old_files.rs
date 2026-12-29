//! The open files of the older releases: per ledger an active log, closed segments, and the numbers already in git.
//! A clone's own events that are not yet in git are only here.

use crate::files::{io_error, Layout};
use fgos_store_core::{
    envelope::Envelope,
    error::{invalid, Error},
    ledger::LedgerId,
};
use fgos_store_git::open_log;
use serde_json::Value;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// The directory of a ledger's files: its id, except where a file name cannot hold a colon.
pub(crate) fn dir_name(ledger: &LedgerId) -> String {
    if cfg!(windows) {
        ledger.as_str().replacen(':', "+", 1)
    } else {
        ledger.as_str().to_owned()
    }
}

/// The directories of ledgers under the store's root, project ledgers only; the ids `local` and `branch:<slug>` of
/// old history are not kept by the new store and their files are left as they are.
pub(crate) fn ledger_dirs(layout: &Layout) -> Result<Vec<(LedgerId, PathBuf)>, Error> {
    let entries = match fs::read_dir(&layout.root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_error(&layout.root, e)),
    };
    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| io_error(&layout.root, e))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let name = if cfg!(windows) {
            name.replacen('+', ":", 1)
        } else {
            name.to_owned()
        };
        let Ok(ledger) = LedgerId::parse(&name) else {
            continue;
        };
        if ledger.is_project() && entry.path().is_dir() {
            dirs.push((ledger, entry.path()));
        }
    }
    dirs.sort();
    Ok(dirs)
}

/// Whether the files of the older form are still where the older releases read them.
pub(crate) fn live(layout: &Layout) -> Result<bool, Error> {
    Ok(ledger_dirs(layout)?.iter().any(|(_, dir)| {
        ["active.jsonl", "sealed.json", "hwm.json", "closed"]
            .iter()
            .any(|name| dir.join(name).exists())
    }))
}

/// Whether anything of the older form is left, moved aside included.
pub(crate) fn present(layout: &Layout) -> Result<bool, Error> {
    Ok(layout.root.join(REPLACED).exists() || live(layout)?)
}

/// Where a conversion and the way back move what they replace.
pub(crate) const REPLACED: &str = "replaced";

/// What the files of one ledger hold.
#[derive(Debug, Default)]
pub(crate) struct StreamFiles {
    pub(crate) events: Vec<Envelope>,
    /// The highest number the files say was given out: the receipt of what is in git, and the hint.
    pub(crate) given: u64,
}

fn optional(path: &Path) -> Result<Option<Vec<u8>>, Error> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(path, e)),
    }
}

fn last_seq(path: &Path) -> Result<u64, Error> {
    let Some(bytes) = optional(path)? else {
        return Ok(0);
    };
    serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|v| v.get("lastSeq").and_then(Value::as_u64))
        .ok_or_else(|| invalid(format!("{}: no lastSeq", path.display())))
}

/// Reads the files of one ledger. The active log is read before the segments are listed: a rotation between the two
/// moves events from the first to the second, so none is missed. A segment sealed meanwhile is gone, and in git,
/// which a caller reads after the files.
pub(crate) fn read(ledger: &LedgerId, dir: &Path) -> Result<StreamFiles, Error> {
    let mut files = StreamFiles::default();
    if let Some(bytes) = optional(&dir.join("active.jsonl"))? {
        files.events = open_log::committed(&bytes)?;
    }
    let closed = dir.join("closed");
    match fs::read_dir(&closed) {
        Ok(entries) => {
            for entry in entries {
                let path = entry.map_err(|e| io_error(&closed, e))?.path();
                if path.extension().is_some_and(|e| e == "jsonl") {
                    if let Some(bytes) = optional(&path)? {
                        files.events.extend(open_log::whole(&bytes)?);
                    }
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(io_error(&closed, e)),
    }
    if files.events.iter().any(|e| e.stream != ledger.as_str()) {
        return Err(invalid(format!(
            "{} holds events of another ledger",
            dir.display()
        )));
    }
    files.given = last_seq(&dir.join("sealed.json"))?.max(last_seq(&dir.join("hwm.json"))?);
    Ok(files)
}
