//! The `store` config section as a typed value: its minimums, its defaults from the bundled standard, and
//! what a refused config file means for the Store's triggers. Every reader of these keys asks here; none
//! re-reads a key or re-applies a minimum.
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

use crate::detect::NoDetectors;
use crate::machine::{context, global_dir};
use crate::session::session_class;
use crate::snapshot::{snapshot, Context, Snapshot, SnapshotError, SnapshotRequest};

/// The section, every key set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreConfig {
    /// The git remote the store publishes to and fetches from.
    pub remote: String,
    pub seal_interval_sec: u64,
    pub seal_coalesce_sec: u64,
    /// Seconds between syncs with the remote; 0 turns the timer off.
    pub sync_interval_sec: u64,
    /// Seconds between comparisons with the linked machines.
    pub compare_interval_sec: u64,
    /// Whether the pace of pushes follows the copies other machines hold.
    pub pace_by_copies: bool,
    /// The sync interval while no other machine holds a copy.
    pub alone_interval_sec: u64,
    /// The sync interval while a link is down.
    pub link_down_interval_sec: u64,
    /// How long a link is down before that interval applies.
    pub link_down_after_sec: u64,
    pub retention_days: u64,
    /// The project's own durable place and retention, by ledger id.
    pub ledgers: BTreeMap<String, LedgerOverride>,
}

/// One entry of `store.ledgers`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LedgerOverride {
    /// Whether git is the ledger's durable place.
    pub durable_git: bool,
    /// Days its events are kept; `None` is forever.
    pub keep_days: Option<u32>,
}

/// A value of the section that breaks its rule; `name` is the dotted key (`seal.intervalSec`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(pub String);

impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "store-config: invalid {}", self.0)
    }
}

impl std::error::Error for Invalid {}

/// Why the section could not be had: no home directory to find the global files in, a value of the section that
/// breaks its rule, or a config file the snapshot refused or could not read.
#[derive(Debug)]
pub enum ReadError {
    HomeUnset,
    Invalid(Invalid),
    Snapshot(SnapshotError),
}

impl ReadError {
    /// The fixed word a trigger reports this failure under: the refusal's own code for a refused file, the section's
    /// `store-config` for a value that breaks a rule, and the one missing-home id.
    pub fn code(&self) -> &str {
        match self {
            Self::HomeUnset => crate::machine::HOME_UNSET_ID,
            Self::Invalid(_) => "store-config",
            Self::Snapshot(SnapshotError::Refused(list)) => list
                .first()
                .map_or("config-refused", |refusal| refusal.code),
            Self::Snapshot(_) => "config-io",
        }
    }
}

/// Largest integer a JavaScript number holds exactly: the bound a numeric key shares with the Node readers.
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn invalid(name: &str) -> Invalid {
    Invalid(name.into())
}

/// The entries of `ledgers`: each gives both keys, and a ledger with a durable place is kept forever.
fn ledgers(value: Option<&Value>) -> Result<BTreeMap<String, LedgerOverride>, Invalid> {
    let Some(value) = value else {
        return Ok(BTreeMap::new());
    };
    let entries = value.as_object().ok_or_else(|| invalid("ledgers"))?;
    let mut out = BTreeMap::new();
    for (name, entry) in entries {
        let bad = || Invalid(format!("ledgers.{name}"));
        let durable_git = match entry["durable"].as_str() {
            Some("git") => true,
            Some("none") => false,
            _ => return Err(bad()),
        };
        let keep = &entry["keep"];
        let keep_days = if keep == "forever" {
            None
        } else {
            let days = keep
                .as_u64()
                .and_then(|days| u32::try_from(days).ok())
                .filter(|days| *days > 0);
            Some(days.ok_or_else(bad)?)
        };
        if durable_git && keep_days.is_some() {
            return Err(bad());
        }
        out.insert(
            name.clone(),
            LedgerOverride {
                durable_git,
                keep_days,
            },
        );
    }
    Ok(out)
}

/// The integer keys `keys` (`(key, minimum)`) of one sub-section: absent is empty, anything else that is no object breaks
/// the rule; each value is the section's, else the standard's, a whole number from its minimum to the safe-integer bound.
fn numbers<const N: usize>(
    input: &Value,
    standard: &Value,
    section: &str,
    keys: [(&str, u64); N],
) -> Result<[u64; N], Invalid> {
    static ABSENT: Value = Value::Null;
    let own = match input.get(section) {
        None => &ABSENT,
        Some(value) if value.is_object() => value,
        Some(_) => return Err(invalid(section)),
    };
    let mut out = [0; N];
    for (slot, (key, minimum)) in out.iter_mut().zip(keys) {
        let value = own.get(key).unwrap_or(&standard[section][key]);
        let whole = value
            .as_f64()
            .filter(|n| n.fract() == 0.0 && n.abs() <= MAX_SAFE_INTEGER);
        *slot = match whole {
            Some(n) if n >= minimum as f64 => n as u64,
            _ => return Err(Invalid(format!("{section}.{key}"))),
        };
    }
    Ok(out)
}

impl StoreConfig {
    /// The section value `section` (`None` when the key is absent) over the bundled standard: a key left unset
    /// takes the standard's value. Keys are checked in the order seal, compare, sync, retention, ledgers, remote.
    pub fn from_section(section: Option<&Value>, ctx: &Context) -> Result<Self, Invalid> {
        let standard = ctx.standard.value().get("store").unwrap_or(&Value::Null);
        let empty = Value::Object(Default::default());
        let input = match section {
            None => &empty,
            Some(value) if value.is_object() => value,
            Some(_) => return Err(invalid("store")),
        };
        let [seal_interval_sec, seal_coalesce_sec] = numbers(
            input,
            standard,
            "seal",
            [("intervalSec", 1), ("coalesceSec", 1)],
        )?;
        let [compare_interval_sec] = numbers(input, standard, "compare", [("intervalSec", 1)])?;
        let [sync_interval_sec] = numbers(input, standard, "sync", [("intervalSec", 0)])?;
        let [alone_interval_sec, link_down_interval_sec, link_down_after_sec] = numbers(
            input,
            standard,
            "sync",
            [
                ("aloneIntervalSec", 1),
                ("linkDownIntervalSec", 1),
                ("linkDownAfterSec", 1),
            ],
        )?;
        let pace_by_copies = input
            .get("sync")
            .and_then(|sync| sync.get("paceByCopies"))
            .unwrap_or(&standard["sync"]["paceByCopies"])
            .as_bool()
            .ok_or_else(|| invalid("sync.paceByCopies"))?;
        let [retention_days] = numbers(input, standard, "retention", [("days", 1)])?;
        let ledgers = ledgers(input.get("ledgers"))?;
        let remote = match input.get("remote").unwrap_or(&standard["remote"]) {
            Value::String(remote) if !remote.is_empty() => remote.clone(),
            _ => return Err(invalid("remote")),
        };
        let config = Self {
            remote,
            seal_interval_sec,
            seal_coalesce_sec,
            sync_interval_sec,
            compare_interval_sec,
            pace_by_copies,
            alone_interval_sec,
            link_down_interval_sec,
            link_down_after_sec,
            retention_days,
            ledgers,
        };
        Ok(config)
    }

    /// The `store` section of a whole config value (absent means every default).
    pub fn from_config(config: &Value, ctx: &Context) -> Result<Self, Invalid> {
        Self::from_section(config.get("store"), ctx)
    }

    /// What a refusal of the config files means for a trigger: a config that never publishes
    /// (`sync.intervalSec` 0), so a trigger still seals and never publishes against the user's real setting.
    /// `None` when the refusal must reach the caller instead: a `strict` caller (it reports on or acts for the
    /// user), a refusal that names an `store` value, and a failure that is no refusal of a file.
    pub fn when_refused(error: &SnapshotError, strict: bool, ctx: &Context) -> Option<Self> {
        let SnapshotError::Refused(all) = error else {
            return None;
        };
        let about_store = all.iter().any(|refusal| {
            refusal
                .path
                .as_deref()
                .is_some_and(|at| at == "store" || at.starts_with("store."))
        });
        if strict || about_store {
            return None;
        }
        let standard = Self::from_section(None, ctx).ok()?;
        Some(Self {
            sync_interval_sec: 0,
            ..standard
        })
    }

    /// The section of one snapshot of a project: its validated values, or, when the snapshot was refused, what
    /// [`Self::when_refused`] makes of it for this caller. The one reading rule of every in-process and addon reader.
    pub fn from_snapshot(
        held: Result<&Snapshot, SnapshotError>,
        strict: bool,
        ctx: &Context,
    ) -> Result<Self, ReadError> {
        match held {
            Ok(snapshot) => {
                Self::from_section(snapshot.value.get("store"), ctx).map_err(ReadError::Invalid)
            }
            Err(error) => match Self::when_refused(&error, strict, ctx) {
                Some(degraded) => Ok(degraded),
                None => Err(ReadError::Snapshot(error)),
            },
        }
    }

    /// The section the config files of the project at `root` give, for a reader holding only its root and the process
    /// environment (`lookup`): the root is also the trusted root, so the caller passes the main checkout.
    pub fn read_project(
        root: &Path,
        lookup: impl Fn(&str) -> Option<String>,
        strict: bool,
    ) -> Result<Self, ReadError> {
        let global_dir = global_dir(&lookup).ok_or(ReadError::HomeUnset)?;
        let ctx = context(&NoDetectors).map_err(|e| ReadError::Snapshot(e.into()))?;
        let request = SnapshotRequest {
            project_root: root.into(),
            trusted_root: root.into(),
            global_dir,
            class: session_class(lookup),
        };
        match snapshot(&ctx, &request) {
            Ok(held) => Self::from_snapshot(Ok(&held), strict, &ctx),
            Err(error) => Self::from_snapshot(Err(error), strict, &ctx),
        }
    }
}
