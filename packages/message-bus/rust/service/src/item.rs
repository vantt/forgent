//! The channel table, the item, the answer and the refusal words, as `channels.v1.json` declares them. Channel
//! names and limits are read from the contract, never repeated here.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

/// What a sender is promised.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Service {
    /// One machine, with an answer.
    Call,
    /// Best effort, no answer awaited.
    Cast,
}

impl Service {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Call => "call",
            Self::Cast => "cast",
        }
    }
}

/// How the receiving side hands items to the receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Delivery {
    Each,
    Merge,
}

/// What kind of exchange a channel carries. A channel without one carries a component's own goods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Reaches every subscriber; nobody answers.
    Event,
    /// Changes nothing; one receiver, one reply.
    Query,
    /// Asks to act; one receiver, one reply.
    Command,
}

/// One row of the channel table.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: Option<Kind>,
    /// Who takes an `event` on the receiving machine.
    #[serde(default)]
    pub subscribers: Vec<String>,
    pub service: Service,
    pub delivery: Delivery,
    /// Cap on the serialised body.
    pub max_bytes: usize,
    /// How long after its creation an item is still worth delivering.
    pub deadline_ms: u64,
    /// Items of this channel an outbox holds at most.
    pub outbox_cap: usize,
    /// Items of this channel that may wait for, or be on the way to, one peer.
    pub peer_queue: usize,
    /// Cap on the serialised body of one part or final answer of a reply.
    #[serde(default)]
    pub reply_max_bytes: usize,
    /// Parts of one reply that may be unconfirmed.
    #[serde(default)]
    pub reply_window: usize,
}

impl Channel {
    /// Whether the channel's reply is the receiver's own: parts, a final answer, and the caller may cancel.
    pub fn replies(&self) -> bool {
        matches!(self.kind, Some(Kind::Query | Kind::Command))
    }
}

/// The channel table of the contract.
pub fn channels() -> &'static [Channel] {
    #[derive(Deserialize)]
    struct Contract {
        channels: Vec<Channel>,
    }
    static CHANNELS: OnceLock<Vec<Channel>> = OnceLock::new();
    CHANNELS.get_or_init(|| {
        serde_json::from_str::<Contract>(include_str!("../../../contracts/channels.v1.json"))
            .expect("the channel contract is part of this build")
            .channels
    })
}

/// The row of `name`, if the table has one.
pub fn channel(name: &str) -> Option<&'static Channel> {
    channels().iter().find(|row| row.name == name)
}

/// One thing to carry. `body` is read by the sender and the receiver only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub v: u32,
    pub id: String,
    pub channel: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Set by the receiving bus from the peer's proved key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The sending clone's id, by the sending machine's own word: routes, never grants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clone: Option<String>,
    /// The clone the item is for; absent means every clone of the project on the receiving machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_clone: Option<String>,
    /// Waits for the new items of its project.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub catch_up: bool,
    /// The id of an earlier call of this checkout to cancel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancels: Option<String>,
    pub created_at_ms: u64,
    pub deadline_ms: u64,
    pub body: Value,
}

/// Why an item was not carried or not taken: the contract's refusal words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotRunning,
    UnknownChannel,
    TooLarge,
    Expired,
    QueueFull,
    NotReady,
    Unreachable,
    Cancelled,
}

impl Refusal {
    pub const ALL: [Refusal; 8] = [
        Self::NotRunning,
        Self::UnknownChannel,
        Self::TooLarge,
        Self::Expired,
        Self::QueueFull,
        Self::NotReady,
        Self::Unreachable,
        Self::Cancelled,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotRunning => "not-running",
            Self::UnknownChannel => "unknown-channel",
            Self::TooLarge => "too-large",
            Self::Expired => "expired",
            Self::QueueFull => "queue-full",
            Self::NotReady => "not-ready",
            Self::Unreachable => "unreachable",
            Self::Cancelled => "cancelled",
        }
    }
}

/// What a receiver says about one item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub id: String,
    pub answer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// One line of a receiver: its answer, and what a reply carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    #[serde(flatten)]
    pub answer: Answer,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

impl From<Answer> for Reply {
    fn from(answer: Answer) -> Self {
        Self { answer, body: None }
    }
}

impl Answer {
    pub fn refusal(id: &str, refusal: Refusal) -> Self {
        Self {
            id: id.to_owned(),
            answer: refusal.as_str().to_owned(),
            code: None,
        }
    }
}
