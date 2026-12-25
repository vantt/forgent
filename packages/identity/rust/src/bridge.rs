//! The bridge key of each machine: how a machine tells the others, through the
//! Event Store, which key and addresses its message-bus answers on, and which
//! of those records this machine may connect to.
//!
//! A record is signed with the machine key under its own domain text. It is
//! trusted only when the machine it names is another machine whose pin the
//! owner confirmed, the signature holds under exactly the pinned key, and it
//! names the project in whose store it was found. Reading never pins an
//! unknown machine. A checked record is kept per project under
//! `<state root>/identity/bridge-peers/<project id>/<machine>.json`, so
//! [`usable_peers`] reads files only and judges the pins of this moment.
//!
//! The newest signed `at` under a machine's present key wins, never the order
//! of the store: an old record published again changes nothing.

use crate::machine::{self, private_dir};
use crate::pins::{self, Pin, PinState};
use crate::project::valid_project_id;
use crate::refusal::Refusal;
use crate::shared::{EntryLog, RawEvent};
use crate::signing::{self, Signature};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

pub const BRIDGE_PUBLISHED: &str = "identity.bridge-published";
/// Prefix of the signed bytes, so a bridge signature is never valid for another purpose.
const DOMAIN: &str = "fgos-bridge-key/1\n";
const MAX_BRIDGE_KEY_LENGTH: usize = 256;
const MAX_ADDRESSES: usize = 16;

/// Where a machine's message-bus is reached and the key it proves there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoint {
    /// The public key of the bus. Identity carries it and does not read it.
    pub bridge_key: String,
    pub addresses: Vec<IpAddr>,
    pub port: u16,
}

/// The payload of `identity.bridge-published`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BridgeRecord {
    pub project: String,
    pub machine: String,
    #[serde(flatten)]
    pub endpoint: Endpoint,
    /// Milliseconds since the Unix epoch on the publisher's clock, later at every record it publishes.
    pub at: u64,
    pub sig: Signature,
}

/// A machine this one may connect to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Peer {
    pub machine: String,
    #[serde(flatten)]
    pub endpoint: Endpoint,
    pub at: u64,
    /// The projects in whose store this machine's record was found; it reaches no other.
    pub projects: Vec<String>,
}

fn refuse(reason: &'static str, detail: impl Into<String>) -> Refusal {
    Refusal {
        reason,
        detail: detail.into(),
        candidates: Vec::new(),
    }
}

fn check(project: &str, endpoint: &Endpoint) -> Result<(), Refusal> {
    let key = &endpoint.bridge_key;
    if !valid_project_id(project) {
        return Err(refuse(
            "invalid-bridge-record",
            format!("{project:?} is not a project id"),
        ));
    }
    if key.is_empty()
        || key.len() > MAX_BRIDGE_KEY_LENGTH
        || !key.bytes().all(|c| c == b' ' || c.is_ascii_graphic())
        || endpoint.addresses.is_empty()
        || endpoint.addresses.len() > MAX_ADDRESSES
        || endpoint.port == 0
    {
        return Err(refuse(
            "invalid-bridge-record",
            format!("a bridge record needs a printable key of at most {MAX_BRIDGE_KEY_LENGTH} bytes, 1 to {MAX_ADDRESSES} addresses and a port"),
        ));
    }
    Ok(())
}

/// The canonical bytes the signature covers: the payload as received, without `sig`, under [`DOMAIN`].
fn signed_bytes(payload: &Value) -> Result<Vec<u8>, Refusal> {
    let mut unsigned = payload.clone();
    if let Some(object) = unsigned.as_object_mut() {
        object.remove("sig");
    }
    let canonical = fgos_canonical_json::canonical_json(&unsigned)
        .map_err(|e| refuse("invalid-payload", e.to_string()))?;
    Ok(format!("{DOMAIN}{canonical}").into_bytes())
}

/// The record this machine publishes in `project`, signed with its key.
pub fn signed_record(
    state_root: &Path,
    project: &str,
    endpoint: &Endpoint,
    at: u64,
) -> Result<Value, Refusal> {
    check(project, endpoint)?;
    let machine = own_machine(state_root)?;
    let mut payload = json!({
        "project": project,
        "machine": machine,
        "bridgeKey": endpoint.bridge_key,
        "addresses": endpoint.addresses,
        "port": endpoint.port,
        "at": at,
    });
    let signature = signing::sign(state_root, &signed_bytes(&payload)?)?;
    payload["sig"] = serde_json::to_value(signature).expect("Signature always serializes");
    Ok(payload)
}

fn own_machine(state_root: &Path) -> Result<String, Refusal> {
    machine::read(state_root).map_err(|e| refuse("machine-id-missing", e.to_string()))
}

/// The records of `machine` in `events` that name `project` and claim `public_key`, newest `at` first. Nothing is
/// verified yet.
fn claimed<'a>(
    events: &'a [RawEvent],
    project: &str,
    machine: &str,
    public_key: &str,
) -> Vec<(BridgeRecord, &'a Value)> {
    let mut records: Vec<(BridgeRecord, &Value)> = events
        .iter()
        .filter(|event| event.event_type == BRIDGE_PUBLISHED)
        .filter_map(|event| {
            let record = BridgeRecord::deserialize(&event.payload).ok()?;
            let ours = record.project == project
                && record.machine == machine
                && record.sig.machine_id == machine
                && record.sig.public_key == public_key
                && check(&record.project, &record.endpoint).is_ok();
            ours.then_some((record, &event.payload))
        })
        .collect();
    records.sort_by_key(|(record, _)| std::cmp::Reverse(record.at));
    records
}

/// Whether the signature of `record` holds for the payload it came in. A signature that does not hold is `false`;
/// anything that stops the check (no `ssh-keygen`, unreadable pins) is a refusal.
fn holds(state_root: &Path, record: &BridgeRecord, payload: &Value) -> Result<bool, Refusal> {
    match signing::verify(state_root, &signed_bytes(payload)?, &record.sig) {
        Ok(_) => Ok(true),
        Err(e) if matches!(e.reason, "bad-signature" | "invalid-signature") => Ok(false),
        Err(e) => Err(e),
    }
}

/// Publishes this machine's record of `project` when the newest one it has in `log` under its present key says
/// another endpoint, or there is none. Its `at` is later than that record's even when the clock went back. Returns
/// whether an event was appended.
pub fn publish(
    state_root: &Path,
    log: &dyn EntryLog,
    project: &str,
    endpoint: &Endpoint,
) -> Result<bool, Refusal> {
    let mut endpoint = endpoint.clone();
    endpoint.addresses.sort();
    endpoint.addresses.dedup();
    check(project, &endpoint)?;
    let (events, _) = log.read()?;
    let me = own_machine(state_root)?;
    let mut previous = None;
    for (record, payload) in claimed(&events, project, &me, &signing::own_public_key(state_root)?) {
        if holds(state_root, &record, payload)? {
            previous = Some(record);
            break;
        }
    }
    if previous.as_ref().is_some_and(|p| p.endpoint == endpoint) {
        return Ok(false);
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    let at = previous.map_or(now, |p| now.max(p.at.saturating_add(1)));
    log.append(
        BRIDGE_PUBLISHED,
        signed_record(state_root, project, &endpoint, at)?,
    )?;
    Ok(true)
}

fn peers_dir(state_root: &Path) -> PathBuf {
    state_root.join("identity").join("bridge-peers")
}

/// The kept record of `machine` in `project`; `None` when there is none or the file is not that record.
fn kept(state_root: &Path, project: &str, machine: &str) -> Option<BridgeRecord> {
    let path = peers_dir(state_root)
        .join(project)
        .join(format!("{machine}.json"));
    let record: BridgeRecord = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    (record.project == project && record.machine == machine && record.sig.machine_id == machine)
        .then_some(record)
}

/// Whether `held` already covers `record`: the same key and no older.
fn covers(held: Option<&BridgeRecord>, record: &BridgeRecord) -> bool {
    held.is_some_and(|held| held.sig.public_key == record.sig.public_key && held.at >= record.at)
}

fn keep(state_root: &Path, record: &BridgeRecord) -> Result<bool, Refusal> {
    let _lock = pins::lock(state_root)?;
    if covers(
        kept(state_root, &record.project, &record.machine).as_ref(),
        record,
    ) {
        return Ok(false);
    }
    let dir = peers_dir(state_root).join(&record.project);
    let failed = |detail: String| refuse("bridge-peer-write-failed", detail);
    private_dir(&dir).map_err(|e| failed(format!("{}: {e}", dir.display())))?;
    let mut bytes = serde_json::to_vec(record).expect("BridgeRecord always serializes");
    bytes.push(b'\n');
    fgos_durable_file::replace_durably_with_mode(
        &dir,
        &format!("{}.json", record.machine),
        &bytes,
        0o600,
    )
    .map_err(|e| failed(e.to_string()))?;
    Ok(true)
}

/// The pins the owner confirmed, without this machine's own.
fn confirmed_others(state_root: &Path) -> Result<Vec<Pin>, Refusal> {
    let me = machine::read(state_root).ok();
    Ok(pins::list(state_root)?
        .into_iter()
        .filter(|pin| pin.state == PinState::Confirmed && me.as_ref() != Some(&pin.machine_id))
        .collect())
}

/// Reads the bridge records of `log`, the log of `project`, and keeps the newest one of each confirmed other
/// machine. A record already kept is not checked again. Returns how many kept records changed.
pub fn read_records(
    state_root: &Path,
    log: &dyn EntryLog,
    project: &str,
) -> Result<usize, Refusal> {
    if !valid_project_id(project) {
        return Err(refuse(
            "invalid-bridge-record",
            format!("{project:?} is not a project id"),
        ));
    }
    let (events, _) = log.read()?;
    let mut changed = 0;
    for pin in confirmed_others(state_root)? {
        let held = kept(state_root, project, &pin.machine_id);
        for (record, payload) in claimed(&events, project, &pin.machine_id, &pin.public_key) {
            if covers(held.as_ref(), &record) {
                break;
            }
            if holds(state_root, &record, payload)? {
                changed += usize::from(keep(state_root, &record)?);
                break;
            }
        }
    }
    Ok(changed)
}

/// Every machine this one may connect to now: its pin is confirmed, and a kept record was signed by the pinned key.
/// Reads files only. A pin that was forgotten or changed removes the peer. An unreadable pin store is a refusal, so
/// a caller treats it as "no peer".
pub fn usable_peers(state_root: &Path) -> Result<Vec<Peer>, Refusal> {
    let dir = peers_dir(state_root);
    let mut projects: Vec<String> = match fs::read_dir(&dir) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| valid_project_id(name))
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            return Err(refuse(
                "bridge-peers-unreadable",
                format!("{}: {e}", dir.display()),
            ))
        }
    };
    projects.sort();
    let mut peers: BTreeMap<String, Peer> = BTreeMap::new();
    for pin in confirmed_others(state_root)? {
        for project in &projects {
            let Some(record) = kept(state_root, project, &pin.machine_id)
                .filter(|record| record.sig.public_key == pin.public_key)
            else {
                continue;
            };
            let peer = peers.entry(pin.machine_id.clone()).or_insert_with(|| Peer {
                machine: pin.machine_id.clone(),
                endpoint: record.endpoint.clone(),
                at: record.at,
                projects: Vec::new(),
            });
            peer.projects.push(project.clone());
            if record.at > peer.at {
                peer.at = record.at;
                peer.endpoint = record.endpoint;
            }
        }
    }
    Ok(peers.into_values().collect())
}

/// The confirmed other machines with no record in `project` under their pinned key.
pub fn missing_peers(state_root: &Path, project: &str) -> Result<Vec<String>, Refusal> {
    Ok(confirmed_others(state_root)?
        .into_iter()
        .filter(|pin| {
            !kept(state_root, project, &pin.machine_id)
                .is_some_and(|record| record.sig.public_key == pin.public_key)
        })
        .map(|pin| pin.machine_id)
        .collect())
}
