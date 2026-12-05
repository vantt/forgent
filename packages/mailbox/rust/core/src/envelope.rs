//! The message header (spec §5.1 envelope, minus the body) and its states
//! (spec §5.2). The body lives apart from the snapshot; the core keeps only
//! its size and whether the store still holds it.
use crate::ids::{AttemptToken, Generation, MessageId, WriterKey};
use crate::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A recipient may reply.
    Message,
    /// Machine-made; never replied to, never counted by the loop guard,
    /// never wakes.
    Notice,
}

/// Why the sweep refused a message that was already recorded. Refusals at
/// `send` are answered to the sender and never stored (spec §5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RefusalReason {
    /// Still recorded after the record TTL.
    RecordTtl,
    /// Not finished within the allowed number of offers.
    OfferCap,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum MessageState {
    Recorded,
    InFlight {
        token: AttemptToken,
        deadline: Timestamp,
        generation: Generation,
    },
    Offered {
        at: Timestamp,
    },
    Refused {
        reason: RefusalReason,
        at: Timestamp,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub id: MessageId,
    /// Attribution, not authority (spec §5.1).
    pub from: WriterKey,
    /// `None` for a sender with no registered head (the runner, the CLI).
    pub from_generation: Option<Generation>,
    pub to: WriterKey,
    pub to_generation: Generation,
    /// Identity role intent; legacy snapshots and fixed addresses have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_role: Option<String>,
    /// The head role Identity gave the sender when it sent, stamped by the
    /// caller: where a reply goes once the sender's name no longer resolves,
    /// so the role's next holder reads it. `None` for a sender holding none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_role: Option<String>,
    /// The derived parent (spec §5.4); only this link feeds the guards.
    pub reply_to: Option<MessageId>,
    /// The caller's `--reply-to`, validated and kept for display only.
    pub reply_to_hint: Option<MessageId>,
    /// Chain depth, stored at append time so removing an ancestor never
    /// changes it.
    pub depth: u32,
    /// The sender's immutable permission to wake the recipient.
    pub wake: bool,
    /// Whether the wake takes effect; the nudge and the Stop drain read only
    /// this field.
    pub effective_wake: bool,
    pub body_bytes: u64,
    /// The body's size inside its frame once escaped and guttered, measured
    /// at send; `None` on a message recorded before it was kept, whose fit
    /// is then bounded by its byte count alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_rendered_bytes: Option<u64>,
    /// Whether the store still keeps the body.
    pub body_kept: bool,
    pub recorded_at: Timestamp,
    /// The time of the last state change.
    pub changed_at: Timestamp,
    pub offers: u32,
    /// Whether the recipient has replied to it (spec §5.4).
    pub answered: bool,
    pub state: MessageState,
    /// Where a message that came from another machine was signed; `None` for
    /// mail of this machine. Its sender is accounted by this origin, never by
    /// the shared `unregistered` identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    /// The sender asked for an acknowledgement within this many seconds
    /// (`--need-ack`); `None` for every unflagged message. The recipient's
    /// frame tells it to reply in one line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ack_within_sec: Option<u64>,
}

/// The verified origin of a message from another machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    /// The signer's machine id.
    pub machine: String,
    /// The message id the sender's machine gave it; with `machine` the dedupe key.
    pub id: String,
    /// The sender's Identity handle, when it passes the frame's label rule.
    pub handle: Option<String>,
    /// Whether the settlement of this message (offered, or refused) was
    /// already appended to the shared log for its sender.
    #[serde(default)]
    pub settled: bool,
}
