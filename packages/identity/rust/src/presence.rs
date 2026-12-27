//! Machine presence: the record a machine publishes to origin to say it is alive, the judge that tells fresh from
//! stale, and the port the host adapts to origin. Pure: no Git and no network here; the adapter is
//! `apps/fgos/src/wiring/presence.rs`.
//!
//! A presence is `stale` when its value has not changed for the threshold, measured on the observer's own clock
//! from the moment the observer first saw that value. The record's own `at` is never compared with the observer's
//! clock, so two machines whose clocks differ by hours reach the same verdict (the claims plan, criterion 4).
//! A machine whose presence never existed is `unknown`, never `stale`: only a machine that was seen alive can be
//! judged gone.

use crate::machine::{self, valid_machine_id};
use crate::refusal::Refusal;
use crate::signing::{self, Signature};
use crate::text::iso_utc_now;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The signature domain of a presence record.
const DOMAIN: &str = "fgos-presence/1\n";

/// What a retirement says: who retired the machine and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retirement {
    /// The machine that made the retirement (its signature is the record's).
    pub by: String,
    pub reason: String,
}

/// What a machine says it can take, as it judged itself. An absent field was not said, never zero.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    /// How many more leads the machine can take.
    #[serde(rename = "freeLeads", default, skip_serializing_if = "Option::is_none")]
    pub free_leads: Option<u32>,
    /// Free starts by kind of room; the caller owns the names of the kinds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rooms: Option<BTreeMap<String, u32>>,
    /// The planners and leads the machine runs now, as its cap counts them.
    #[serde(
        rename = "plannersAndLeads",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub planners_and_leads: Option<u32>,
}

/// One presence record: a heartbeat of `machine`, or the retired marker another machine put in its place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceRecord {
    pub machine: String,
    pub handle: String,
    /// Grows by one at every publish of the ref.
    pub seq: u64,
    pub at: String,
    /// What the machine can take; a retirement never carries any of it.
    #[serde(flatten)]
    pub offer: Offer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retired: Option<Retirement>,
    pub sig: Signature,
}

fn refuse(reason: &'static str, detail: impl Into<String>) -> Refusal {
    Refusal {
        reason,
        detail: detail.into(),
        candidates: Vec::new(),
    }
}

/// The canonical bytes a record's signature covers: the record without `sig`, under [`DOMAIN`].
fn signed_bytes(record: &serde_json::Value) -> Result<Vec<u8>, Refusal> {
    let mut unsigned = record.clone();
    if let Some(object) = unsigned.as_object_mut() {
        object.remove("sig");
    }
    let canonical = fgos_canonical_json::canonical_json(&unsigned)
        .map_err(|e| refuse("invalid-payload", e.to_string()))?;
    Ok(format!("{DOMAIN}{canonical}").into_bytes())
}

impl PresenceRecord {
    /// A heartbeat of this machine, signed with its key.
    pub fn heartbeat(
        state_root: &Path,
        handle: &str,
        seq: u64,
        offer: Offer,
    ) -> Result<Self, Refusal> {
        let machine = machine_id(state_root)?;
        let handle = handle.to_owned();
        Self::signed(state_root, machine, handle, seq, offer, None)
    }

    /// The marker this machine puts in `machine`'s place: `machine` is retired, by this machine, for `reason`.
    pub fn retirement(
        state_root: &Path,
        machine: &str,
        seq: u64,
        reason: &str,
    ) -> Result<Self, Refusal> {
        let me = machine_id(state_root)?;
        if me == machine {
            return Err(refuse(
                "retire-self-refused",
                "a machine cannot retire itself; run the verb from another machine",
            ));
        }
        if !valid_machine_id(machine) {
            return Err(refuse(
                "invalid-machine-id",
                format!("{machine:?} is not a machine id"),
            ));
        }
        let retired = Retirement {
            by: me,
            reason: reason.to_owned(),
        };
        Self::signed(
            state_root,
            machine.to_owned(),
            String::new(),
            seq,
            Offer::default(),
            Some(retired),
        )
    }

    fn signed(
        state_root: &Path,
        machine: String,
        handle: String,
        seq: u64,
        offer: Offer,
        retired: Option<Retirement>,
    ) -> Result<Self, Refusal> {
        let mut value = serde_json::to_value(&offer).expect("Offer serializes");
        value["machine"] = machine.as_str().into();
        value["handle"] = handle.as_str().into();
        value["seq"] = seq.into();
        value["at"] = iso_utc_now().into();
        if let Some(retired) = &retired {
            value["retired"] = serde_json::to_value(retired).expect("Retirement serializes");
        }
        let sig = signing::sign(state_root, &signed_bytes(&value)?)?;
        Ok(Self {
            machine,
            handle,
            seq,
            at: value["at"].as_str().unwrap_or_default().to_owned(),
            offer,
            retired,
            sig,
        })
    }

    /// The value the observer remembers: it changes at every publish and at nothing else.
    pub fn value(&self) -> String {
        format!("{}:{}:{}", self.seq, self.at, self.retired.is_some())
    }

    /// The record a ref holds, from the value as it was received. `expected` is the machine id the ref is named for;
    /// a heartbeat is signed by that machine and a retirement by the machine it names as `by`. The signature is
    /// checked over `value` without `sig`, not over the parsed record, so a field this reader does not know keeps
    /// it valid. It is checked last: `signing::verify` pins an unknown signer's key on first sight.
    pub fn received(
        state_root: &Path,
        value: &serde_json::Value,
        expected: &str,
    ) -> Result<Self, Refusal> {
        let record =
            Self::deserialize(value).map_err(|e| refuse("presence-invalid", e.to_string()))?;
        if record.machine != expected {
            return Err(refuse(
                "presence-invalid",
                format!("the record is of {}, not of {expected}", record.machine),
            ));
        }
        let signer = match &record.retired {
            Some(r) => &r.by,
            None => &record.machine,
        };
        if &record.sig.machine_id != signer {
            return Err(refuse(
                "presence-invalid",
                format!("signed by {}, not by {signer}", record.sig.machine_id),
            ));
        }
        signing::verify(state_root, &signed_bytes(value)?, &record.sig)?;
        Ok(record)
    }
}

fn machine_id(state_root: &Path) -> Result<String, Refusal> {
    machine::read(state_root).map_err(|e| refuse("machine-id-missing", e.to_string()))
}

/// What the observer has seen of one machine's presence: the value, and when (on the observer's clock) it first
/// saw that value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    pub value: String,
    pub first_seen_secs: u64,
}

/// The verdict on one machine's presence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Verdict {
    /// No presence ref was ever seen: nothing proves the machine alive or gone.
    Unknown,
    /// The value changed within the threshold.
    #[serde(rename_all = "camelCase")]
    Fresh { age_secs: u64 },
    /// The value has not changed for the threshold or longer.
    #[serde(rename_all = "camelCase")]
    Stale { age_secs: u64 },
    /// Another machine retired it: its claims are takeable at once.
    #[serde(rename_all = "camelCase")]
    Retired { by: String, reason: String },
}

/// The judge: pure. `seen` is the observer's memory *after* it recorded `record`'s value (see [`observe`]); `now`
/// is the observer's own clock in seconds; `stale_after` the threshold T.
pub fn judge(
    record: Option<&PresenceRecord>,
    seen: Option<&Seen>,
    now: u64,
    stale_after: u64,
) -> Verdict {
    let Some(record) = record else {
        return Verdict::Unknown;
    };
    if let Some(r) = &record.retired {
        return Verdict::Retired {
            by: r.by.clone(),
            reason: r.reason.clone(),
        };
    }
    let first = seen
        .filter(|s| s.value == record.value())
        .map_or(now, |s| s.first_seen_secs);
    let age_secs = now.saturating_sub(first);
    if age_secs >= stale_after {
        Verdict::Stale { age_secs }
    } else {
        Verdict::Fresh { age_secs }
    }
}

fn seen_dir(state_root: &Path) -> PathBuf {
    state_root.join("identity").join("presence-seen")
}

/// Remembers `record`'s value for its machine as read from the presence origin `origin` (a file-name-safe key,
/// [`PresenceDoor::origin_key`]), on the observer's clock `now`: a value the observer already holds keeps its
/// first-seen time, a new value starts a new age. Returns what is now remembered. One small file per origin and
/// observed machine, replaced atomically: two projects' origins hold different values of one machine, and in one
/// file each read would restart the other's age.
pub fn observe(
    state_root: &Path,
    origin: &str,
    record: &PresenceRecord,
    now: u64,
) -> Result<Seen, Refusal> {
    let dir = seen_dir(state_root).join(origin);
    fs::create_dir_all(&dir).map_err(|e| refuse("presence-seen-unwritable", e.to_string()))?;
    let value = record.value();
    let previous: Option<Seen> = fs::read(dir.join(&record.machine))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if let Some(previous) = previous.filter(|p| p.value == value) {
        return Ok(previous);
    }
    let seen = Seen {
        value,
        first_seen_secs: now,
    };
    let mut bytes = serde_json::to_vec(&seen).expect("Seen serializes");
    bytes.push(b'\n');
    fgos_durable_file::replace_durably_with_mode(&dir, &record.machine, &bytes, 0o600)
        .map_err(|e| refuse("presence-seen-unwritable", e.to_string()))?;
    Ok(seen)
}

/// What one read of origin found for one machine.
#[derive(Debug, Clone, PartialEq, Eq)]
// One value per known machine, read and dropped at once: its size is not worth an indirection.
#[allow(clippy::large_enum_variant)]
pub enum Found {
    /// No presence ref of this machine exists on origin.
    Absent,
    Record(PresenceRecord),
    /// The ref exists but is not a valid record of the machine it is named for.
    Invalid(String),
}

/// The port to origin's presence refs; the host adapts it over Git (`apps/fgos/src/wiring/presence.rs`).
pub trait PresenceDoor: std::fmt::Debug + Send + Sync {
    /// Fetches the presence ref of each of `machines` and answers what each holds, in the same order.
    fn read(&self, machines: &[String]) -> Result<Vec<Found>, Refusal>;
    /// Publishes `record` as the new value of `refs/fgos/presence/<record.machine>`, without force.
    fn publish(&self, record: &PresenceRecord) -> Result<(), Refusal>;
    /// The file-name-safe key of the presence origin this door reads: what the observer's memory is kept under.
    fn origin_key(&self) -> Result<String, Refusal>;
    /// The threshold T: how long a value may stand unchanged before the presence is stale. The host reads it from
    /// `supervisor.claimTakeoverAfterSec`, where its default lives; this crate holds no copy.
    fn stale_after_secs(&self) -> Result<u64, Refusal>;
}

/// One machine's line of `identity presence`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub machine: String,
    #[serde(flatten)]
    pub verdict: Verdict,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// The `at` of the record the verdict judged: it names one episode of silence, since it changes only when the
    /// machine publishes again. Read by callers in process; not part of `identity presence`'s answer.
    #[serde(skip)]
    pub at: Option<String>,
    /// What the record says the machine can take; empty when it says none or there is no valid record. Read by
    /// callers in process; not part of `identity presence`'s answer.
    #[serde(skip)]
    pub offer: Offer,
    /// The record's machine handle; `None` without a valid record. Read by callers in process.
    #[serde(skip)]
    pub handle: Option<String>,
}

/// The machines this machine can ask about: itself and every machine whose key it pinned.
pub fn known_machines(state_root: &Path) -> Result<Vec<String>, Refusal> {
    let mut machines: BTreeMap<String, ()> = BTreeMap::new();
    if let Ok(me) = machine::read(state_root) {
        machines.insert(me, ());
    }
    for pin in crate::pins::list(state_root)? {
        machines.insert(pin.machine_id, ());
    }
    Ok(machines.into_keys().collect())
}

/// Reads and judges every known machine through `door`, on the observer's clock `now`.
pub fn survey(
    state_root: &Path,
    door: &dyn PresenceDoor,
    now: u64,
    stale_after: u64,
) -> Result<Vec<Line>, Refusal> {
    let machines = known_machines(state_root)?;
    let found = door.read(&machines)?;
    let origin = door.origin_key()?;
    let mut lines = Vec::new();
    for (machine, found) in machines.into_iter().zip(found) {
        let mut offer = Offer::default();
        let mut handle = None;
        let (verdict, detail, at) = match &found {
            Found::Absent => (Verdict::Unknown, None, None),
            Found::Invalid(why) => (Verdict::Unknown, Some(why.clone()), None),
            Found::Record(record) => {
                offer = record.offer.clone();
                handle = Some(record.handle.clone()).filter(|handle| !handle.is_empty());
                let seen = observe(state_root, &origin, record, now)?;
                (
                    judge(Some(record), Some(&seen), now, stale_after),
                    None,
                    Some(record.at.clone()),
                )
            }
        };
        lines.push(Line {
            machine,
            verdict,
            detail,
            at,
            offer,
            handle,
        });
    }
    Ok(lines)
}
