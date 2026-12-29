//! The live machine register: what this machine last heard of another over the
//! bridge, one file per machine under `<state root>/identity/live/`. It is a
//! view to show, apart from presence: the presence judge, the claim door and
//! everything else that decides whether a machine is gone never read it.

use crate::machine::{self, private_dir, valid_machine_id};
use crate::pins;
use crate::presence::Line;
use crate::refusal::Refusal;
use crate::text::iso_utc_now;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const VERSION: u32 = 1;
const MAX_HANDLE_LENGTH: usize = 64;
const MAX_RUN_LENGTH: usize = 128;
/// The size cap of a status message on the wire.
const MAX_FIELDS_BYTES: usize = 4096;

/// What the link to the machine last did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub up: bool,
    /// This machine's clock.
    pub received_at: String,
}

/// A status as its sender sent it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Names one run of the sender; `sent_at_ms` orders statuses only within it.
    pub run: String,
    /// The sender's clock.
    pub sent_at_ms: u64,
    /// An object; Identity does not read it.
    pub fields: Value,
}

/// A status with the time this machine got it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Received {
    pub received_at: String,
    #[serde(flatten)]
    pub status: Status,
}

/// One machine's entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Live {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Link>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Received>,
}

#[derive(Serialize, Deserialize)]
struct File {
    v: u32,
    #[serde(flatten)]
    live: Live,
}

fn refuse(reason: &'static str, detail: impl Into<String>) -> Refusal {
    Refusal {
        reason,
        detail: detail.into(),
        candidates: Vec::new(),
    }
}

fn directory(state_root: &Path) -> PathBuf {
    state_root.join("identity").join("live")
}

/// The entry of `machine`; `None` when nothing was heard of it or the file cannot be read.
pub fn read(state_root: &Path, machine: &str) -> Option<Live> {
    if !valid_machine_id(machine) {
        return None;
    }
    let path = directory(state_root).join(format!("{machine}.json"));
    let file: File = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    (file.v == VERSION).then_some(file.live)
}

/// Changes the entry of another machine under the identity trust lock; `change` answers whether to write.
fn update(
    state_root: &Path,
    machine: &str,
    change: impl FnOnce(&mut Live) -> bool,
) -> Result<bool, Refusal> {
    if !valid_machine_id(machine) {
        return Err(refuse(
            "invalid-machine-id",
            format!("{machine:?} is not a machine id"),
        ));
    }
    if machine::read(state_root).is_ok_and(|own| own == machine) {
        return Err(refuse(
            "live-self-refused",
            "the live register holds other machines only",
        ));
    }
    let _lock = pins::lock(state_root)?;
    let mut live = read(state_root, machine).unwrap_or_default();
    if !change(&mut live) {
        return Ok(false);
    }
    let dir = directory(state_root);
    let failed = |detail: String| refuse("live-write-failed", detail);
    private_dir(&dir).map_err(|e| failed(format!("{}: {e}", dir.display())))?;
    let mut bytes = serde_json::to_vec(&File { v: VERSION, live }).expect("Live always serializes");
    bytes.push(b'\n');
    fgos_durable_file::replace_durably_with_mode(&dir, &format!("{machine}.json"), &bytes, 0o600)
        .map_err(|e| failed(e.to_string()))?;
    Ok(true)
}

/// Records that the link to `machine` is up or down; the latest call wins.
pub fn note_link(state_root: &Path, machine: &str, up: bool) -> Result<(), Refusal> {
    update(state_root, machine, |live| {
        live.link = Some(Link {
            up,
            received_at: iso_utc_now(),
        });
        true
    })
    .map(|_| ())
}

/// Records a status of `machine`. One older than the held status of the same run changes nothing; returns whether it
/// was taken.
pub fn note_status(
    state_root: &Path,
    machine: &str,
    handle: &str,
    status: Status,
) -> Result<bool, Refusal> {
    let printable = |text: &str, max: usize| {
        !text.is_empty() && text.len() <= max && !text.chars().any(char::is_control)
    };
    if !printable(handle, MAX_HANDLE_LENGTH)
        || !printable(&status.run, MAX_RUN_LENGTH)
        || !status.fields.is_object()
        || status.fields.to_string().len() > MAX_FIELDS_BYTES
    {
        return Err(refuse(
            "invalid-status",
            "a status needs a handle, a run and an object of at most 4096 bytes",
        ));
    }
    update(state_root, machine, |live| {
        let older = live.status.as_ref().is_some_and(|held| {
            held.status.run == status.run && status.sent_at_ms < held.status.sent_at_ms
        });
        if older {
            return false;
        }
        live.handle = Some(handle.to_owned());
        live.status = Some(Received {
            received_at: iso_utc_now(),
            status,
        });
        true
    })
}

/// The presence lines as `identity presence` shows them: each with a `live` field when something was heard of that
/// machine. The verdicts are the ones given.
pub fn shown_with(state_root: &Path, lines: &[Line]) -> Vec<Value> {
    lines
        .iter()
        .map(|line| {
            let mut value = serde_json::to_value(line).expect("Line always serializes");
            if let (Some(object), Some(live)) =
                (value.as_object_mut(), read(state_root, &line.machine))
            {
                object.insert(
                    "live".into(),
                    serde_json::to_value(live).expect("Live always serializes"),
                );
            }
            value
        })
        .collect()
}
