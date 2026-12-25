//! The message bus, a part `fgosd` keeps, installed beside `fgosd` by the same door under the same lock. It has a
//! record of its own, `message-bus.json`, and a digest of its own: it is replaced only by a release newer than
//! the one it came from, and goes back together with a `fgosd` that did not come up. A bus that cannot be
//! installed never fails `fgosd`. `fgosd` restarts the part when its file changes.

use crate::daemon_install::{newer, runs, Release};
use crate::machine_binary::{self, sha256_hex, Shipped, ShippedError};
use fgos_fgosd::files::{previous_of, Machine};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const RECORD: &str = "message-bus.json";

/// The program of the part, without the platform's suffix.
const NAME: &str = fgos_fgosd::parts::PARTS[0].program;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Installed {
    digest: String,
    source_time: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    #[serde(flatten)]
    now: Installed,
    /// While a replacement of `fgosd` is being tried: what was beside it before, `Some(None)` when nothing was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    undo: Option<Undo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Undo {
    before: Option<Installed>,
}

/// Where the bus is, beside the `fgosd` at `daemon`.
pub(crate) fn path(daemon: &Path) -> PathBuf {
    daemon.with_file_name(format!("{NAME}{}", std::env::consts::EXE_SUFFIX))
}

/// Puts the bus of `release` beside `daemon` when it should be there. `with_daemon` says that `fgosd` is being
/// replaced by the same release, so the replaced bus is kept to go back with it.
pub(crate) fn install(
    machine: &Machine,
    daemon: &Path,
    release: &Release,
    with_daemon: bool,
) -> Result<(), String> {
    let Some(shipped) = shipped(release)? else {
        return Ok(());
    };
    let bus = path(daemon);
    let record = read(machine)?;
    let here = std::fs::read(&bus).ok();
    let found = here.as_deref().map(sha256_hex);
    let undo = record.as_ref().and_then(|r| r.undo.clone());
    let undo = if with_daemon { undo } else { None };
    let next = Installed {
        digest: shipped.digest.clone(),
        source_time: shipped.created_at.clone(),
    };
    if found.as_deref() == Some(shipped.digest.as_str()) {
        // The same bytes built from a newer commit: an older release must not replace them afterwards.
        let held = record.as_ref().map(|r| &r.now);
        let later = newer(
            next.source_time.as_deref(),
            held.and_then(|h| h.source_time.as_deref()),
        );
        return match later || held.is_none() {
            true => write(machine, &Record { now: next, undo }),
            false => Ok(()),
        };
    }
    if let (Some(_), Some(record)) = (&found, &record) {
        // A record that names these bytes while the file holds others is a placement that was cut short.
        let unfinished = record.now.digest == shipped.digest;
        if !unfinished
            && !newer(
                shipped.created_at.as_deref(),
                record.now.source_time.as_deref(),
            )
        {
            return Ok(());
        }
    }
    runs(&bus, NAME, &shipped)
        .map_err(|why| format!("the release's {NAME} does not run: {why}"))?;
    let undo = match undo {
        Some(undo) => Some(undo),
        None if with_daemon => Some(Undo {
            before: match &here {
                Some(bytes) => {
                    machine_binary::keep_previous(&bus, bytes)
                        .map_err(|e| format!("could not keep {}: {e}", bus.display()))?;
                    Some(Installed {
                        digest: sha256_hex(bytes),
                        source_time: record.and_then(|r| r.now.source_time),
                    })
                }
                None => None,
            },
        }),
        None => None,
    };
    write(machine, &Record { now: next, undo })?;
    machine_binary::place(&bus, &shipped.bytes)
        .map_err(|e| format!("could not write {}: {e}", bus.display()))
}

/// The new `fgosd` came up: there is nothing to go back to.
pub(crate) fn keep(machine: &Machine) -> Result<(), String> {
    match read(machine)? {
        Some(record) if record.undo.is_some() => write(
            machine,
            &Record {
                now: record.now,
                undo: None,
            },
        ),
        _ => Ok(()),
    }
}

/// The previous `fgosd` is back, so the bus that was beside it goes back too.
pub(crate) fn put_back(machine: &Machine, daemon: &Path) -> Result<(), String> {
    let Some(Undo { before }) = read(machine)?.and_then(|r| r.undo) else {
        return Ok(());
    };
    let Some(before) = before else {
        return remove(machine, daemon);
    };
    let bus = path(daemon);
    let kept = previous_of(&bus);
    let bytes =
        std::fs::read(&kept).map_err(|e| format!("could not read {}: {e}", kept.display()))?;
    if sha256_hex(&bytes) != before.digest {
        return Err(format!(
            "{} no longer holds the previous {NAME}",
            kept.display()
        ));
    }
    machine_binary::place(&bus, &bytes)
        .map_err(|e| format!("could not write {}: {e}", bus.display()))?;
    write(
        machine,
        &Record {
            now: before,
            undo: None,
        },
    )
}

/// Takes the bus away with a first install that did not come up.
pub(crate) fn remove(machine: &Machine, daemon: &Path) -> Result<(), String> {
    let bus = path(daemon);
    #[cfg(windows)]
    let gone = match bus.exists() {
        true => machine_binary::move_aside(&bus),
        false => Ok(()),
    };
    #[cfg(not(windows))]
    let gone = std::fs::remove_file(&bus);
    for gone in [gone, std::fs::remove_file(machine.dir().join(RECORD))] {
        match gone {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("could not remove {NAME}: {e}"));
            }
            _ => {}
        }
    }
    Ok(())
}

fn shipped(release: &Release) -> Result<Option<Shipped>, String> {
    machine_binary::shipped(&release.dir, &release.artifact_digest, |manifest| {
        manifest.message_bus_file()
    })
    .map_err(|e| match e {
        ShippedError::Unverified(why) => format!("{NAME}-release-unverified: {why}"),
        ShippedError::Unreadable { path, source } => {
            format!("could not read {}: {source}", path.display())
        }
    })
}

/// A record that cannot be read is taken for none: the next replacement writes it again.
fn read(machine: &Machine) -> Result<Option<Record>, String> {
    match std::fs::read(machine.dir().join(RECORD)) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).ok()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("could not read {RECORD}: {e}")),
    }
}

fn write(machine: &Machine, record: &Record) -> Result<(), String> {
    let mut bytes = serde_json::to_vec(record).expect("a record always serializes");
    bytes.push(b'\n');
    std::fs::create_dir_all(machine.dir())
        .map_err(|e| format!("could not record the installed {NAME}: {e}"))?;
    fgos_durable_file::replace_durably_with_mode(&machine.dir(), RECORD, &bytes, 0o600)
        .map(|_| ())
        .map_err(|e| format!("could not record the installed {NAME}: {e}"))
}
