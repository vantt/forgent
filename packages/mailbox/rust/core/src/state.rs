//! The whole metadata snapshot of one project's mailbox (spec §6.4, minus
//! bodies). The store (V2) persists it as is; the core never sees a file.
//!
//! Snapshot rule: every field round-trips through `serde_json` from an owned
//! `String`. Collections are `BTreeMap`, `Vec` or `VecDeque`; every map key
//! is a `String` newtype or a unit-only serde enum (which `serde_json` writes
//! as a string); every enum is a serde enum and no field borrows.
//!
//! Versioning: the core owns the snapshot's shape, so it owns its version.
//! Every snapshot struct denies unknown fields, so an older core can never
//! read a newer snapshot and silently drop what it does not know (and so
//! reset a cap that is never reset). Deserializing a `MailboxState` refuses
//! unreadable versions; the store may read [`SnapshotVersion`]
//! first to tell a newer snapshot (never used, never overwritten) from an
//! older one.
use crate::ack::AckWatch;
use crate::counters::{Account, BoundedCounters};
use crate::envelope::Header;
use crate::ids::{MailId, WriterKey};
use crate::notices::{Notice, NoticeMark};
use crate::policy::LifetimeKey;
use crate::registry::Binding;
use crate::time::Timestamp;
use crate::wake::{Exchange, ExchangeKey, WakeLifetimeKey};
use serde::de::Error as _;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{BTreeMap, VecDeque};

/// The newest snapshot shape this core reads and writes.
pub const SNAPSHOT_SCHEMA_VERSION: u32 = 4;

/// The oldest version this core still reads. Writes use version 2 until
/// a header carries role intent (`to_role`), then version 3, and version 4
/// once a header carries the sender's reply role (`reply_role`). Version 2
/// added remote state; version 3 adds role intent; version 4 adds the reply
/// role, which a version 3 reader cannot parse. Legacy headers remain fixed addresses,
/// because their original role intent cannot be recovered safely.
const OLDEST_READABLE_VERSION: u32 = 1;

/// The version field alone, read before the whole snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotVersion {
    pub schema_version: u32,
}

/// Why a stored snapshot cannot be used by this core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotVersionError {
    /// Written by a newer core: the store must neither use nor overwrite it.
    Newer { found: u32, supported: u32 },
    /// Written by an older core; no migration exists yet.
    UnsupportedOlder { found: u32, supported: u32 },
}

impl SnapshotVersionError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Newer { .. } => "snapshot-newer",
            Self::UnsupportedOlder { .. } => "snapshot-unsupported-older",
        }
    }
}

impl std::fmt::Display for SnapshotVersionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (found, supported) = match self {
            Self::Newer { found, supported } | Self::UnsupportedOlder { found, supported } => {
                (found, supported)
            }
        };
        write!(f, "{}: found {found}, supported {supported}", self.code())
    }
}

impl std::error::Error for SnapshotVersionError {}

impl SnapshotVersion {
    /// Accepts every version with an implemented read migration.
    pub const fn check(&self) -> Result<(), SnapshotVersionError> {
        let found = self.schema_version;
        let supported = SNAPSHOT_SCHEMA_VERSION;
        if found > supported {
            Err(SnapshotVersionError::Newer { found, supported })
        } else if found < OLDEST_READABLE_VERSION {
            Err(SnapshotVersionError::UnsupportedOlder { found, supported })
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MailboxState {
    /// Always [`SNAPSHOT_SCHEMA_VERSION`]: deserialization refuses a newer
    /// or unreadable version and upgrades the readable older one, so a
    /// caller cannot skip the check.
    #[serde(deserialize_with = "current_schema_version")]
    schema_version: u32,
    /// The latest time any operation has seen. A wall clock that steps back
    /// is read as this time, so no window shrinks and no deadline grows.
    pub(crate) last_now: Timestamp,
    pub(crate) bindings: BTreeMap<WriterKey, Binding>,
    /// Mail headers in the order they were recorded.
    /// Stored as `messages`: records written by every release use that key.
    #[serde(rename = "messages")]
    pub(crate) mails: Vec<Header>,
    /// The notices lane, oldest first.
    pub(crate) notices: Vec<Notice>,
    /// When each sender last got a notice of each reason; kept apart from
    /// the lane so delivering a notice does not lift the window.
    pub(crate) notice_last: BTreeMap<NoticeMark, Timestamp>,
    pub(crate) counters: BoundedCounters,
    /// Send attempts per account inside the rolling window, at most
    /// `session.budget + 1` each.
    pub(crate) budget: BTreeMap<Account, VecDeque<Timestamp>>,
    /// Send attempts per registered sender generation; never reset.
    pub(crate) lifetime: BTreeMap<LifetimeKey, u32>,
    /// One exchange per pair of accounting identities.
    pub(crate) exchanges: BTreeMap<ExchangeKey, Exchange>,
    /// Effective wakes per registered sender generation and recipient.
    pub(crate) wake_lifetime: BTreeMap<WakeLifetimeKey, u32>,
    /// What ingest of mail from other machines keeps.
    #[serde(default)]
    pub(crate) remote: RemoteState,
    /// The sender's watches on mails that asked for an acknowledgement;
    /// empty, and so absent from the snapshot, until one is sent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) ack_watch: Vec<AckWatch>,
}

/// Ingest's own state: where it stopped reading the shared mail stream and
/// which mails it already took, so no mail lands twice.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteState {
    /// Whether the first ingest took its baseline: what the stream held then
    /// is never delivered.
    pub baselined: bool,
    /// The highest sequence number taken from each store origin.
    pub cursor: BTreeMap<String, u64>,
    /// `<signer machine>\n<mail id>` of every mail taken or refused,
    /// with the time it was; kept as long as the ingest horizon.
    pub seen: BTreeMap<String, Timestamp>,
    /// Refusals of mails that never became headers, kept until the
    /// sender is told: the settlement is written to the shared log after
    /// the hold that decided it, so a failure there must not lose it.
    #[serde(default)]
    pub refusals: Vec<RemoteRefusal>,
}

/// A refusal of a mail from another machine that its sender is yet to be told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteRefusal {
    /// The mail id its machine gave it.
    pub id: String,
    /// The refusal's code, as the same-machine mailbox names it.
    pub code: String,
}

impl Serialize for MailboxState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let version = if self.mails.iter().any(|header| header.reply_role.is_some()) {
            4
        } else if self.mails.iter().any(|header| header.to_role.is_some()) {
            3
        } else {
            2
        };
        let mut state = serializer
            .serialize_struct("MailboxState", 12 + usize::from(!self.ack_watch.is_empty()))?;
        state.serialize_field("schema_version", &version)?;
        state.serialize_field("last_now", &self.last_now)?;
        state.serialize_field("bindings", &self.bindings)?;
        state.serialize_field("messages", &self.mails)?;
        state.serialize_field("notices", &self.notices)?;
        state.serialize_field("notice_last", &self.notice_last)?;
        state.serialize_field("counters", &self.counters)?;
        state.serialize_field("budget", &self.budget)?;
        state.serialize_field("lifetime", &self.lifetime)?;
        state.serialize_field("exchanges", &self.exchanges)?;
        state.serialize_field("wake_lifetime", &self.wake_lifetime)?;
        state.serialize_field("remote", &self.remote)?;
        if !self.ack_watch.is_empty() {
            state.serialize_field("ack_watch", &self.ack_watch)?;
        }
        state.end()
    }
}

fn current_schema_version<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let schema_version = u32::deserialize(deserializer)?;
    SnapshotVersion { schema_version }
        .check()
        .map_err(D::Error::custom)?;
    Ok(SNAPSHOT_SCHEMA_VERSION)
}

impl Default for MailboxState {
    fn default() -> Self {
        Self {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            last_now: Timestamp::default(),
            bindings: BTreeMap::new(),
            mails: Vec::new(),
            notices: Vec::new(),
            notice_last: BTreeMap::new(),
            counters: BoundedCounters::default(),
            budget: BTreeMap::new(),
            lifetime: BTreeMap::new(),
            exchanges: BTreeMap::new(),
            wake_lifetime: BTreeMap::new(),
            remote: RemoteState::default(),
            ack_watch: Vec::new(),
        }
    }
}

impl MailboxState {
    pub fn new() -> Self {
        Self::default()
    }

    /// The stored binding of `key`, which the store judges before `register`.
    pub fn binding(&self, key: &WriterKey) -> Option<&Binding> {
        self.bindings.get(key)
    }

    /// Every binding, ordered by key.
    pub fn bindings(&self) -> impl Iterator<Item = &Binding> {
        self.bindings.values()
    }

    /// Every mail header, in the order they were recorded.
    pub fn mails(&self) -> impl Iterator<Item = &Header> {
        self.mails.iter()
    }

    pub fn mail(&self, id: &MailId) -> Option<&Header> {
        self.mails.iter().find(|h| &h.id == id)
    }

    pub fn last_now(&self) -> Timestamp {
        self.last_now
    }

    /// Moves the high-water mark forward and returns the time to use.
    pub(crate) fn advance(&mut self, now: Timestamp) -> Timestamp {
        self.last_now = self.last_now.max(now);
        self.last_now
    }
}
