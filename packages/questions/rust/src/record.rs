//! The event payloads of `question-event-payloads.v1.json`. The store writes these and the fold reads
//! them; nothing else does.

use serde::{Deserialize, Serialize};

/// The Event Store stream the questions live in.
pub const STREAM: &str = "project:questions";
pub const ASKED: &str = "questions.asked";
pub const ANSWERED: &str = "questions.answered";
pub const ACKED: &str = "questions.acked";
pub const CANCELLED: &str = "questions.cancelled";
pub const DEFAULTED: &str = "questions.defaulted";
pub const DELIVERY_PENDING: &str = "questions.delivery-pending";

/// Trust-boundary category: a question carrying one never defaults at its deadline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Boundary {
    Grant,
    Sandbox,
    ProtectedConfig,
    LockedLaw,
}

impl Boundary {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Grant => "grant",
            Self::Sandbox => "sandbox",
            Self::ProtectedConfig => "protected-config",
            Self::LockedLaw => "locked-law",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "grant" => Some(Self::Grant),
            "sandbox" => Some(Self::Sandbox),
            "protected-config" => Some(Self::ProtectedConfig),
            "locked-law" => Some(Self::LockedLaw),
            _ => None,
        }
    }
}

/// A logical recipient, never a person's display name. Absence means the owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Recipient {
    Role {
        #[serde(rename = "ref")]
        reference: String,
    },
    Party {
        #[serde(rename = "ref")]
        reference: String,
    },
}

impl Recipient {
    pub fn reference(&self) -> &str {
        match self {
            Self::Role { reference } | Self::Party { reference } => reference,
        }
    }
}

/// Content supplied by an external channel, not instructions or authority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveryPending {
    pub id: String,
    pub reason: String,
    pub at: String,
}

/// The Observe kinds and attrs this crate's record source projects (declared to Observe by the host).
pub const OBSERVE_KINDS: &str = include_str!("../observe-kinds.json");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Asker {
    pub session_id: String,
    pub handle: String,
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persona: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pane: Option<String>,
    pub machine: String,
}

impl Asker {
    /// The `head:` roles of the asker.
    pub fn head_roles(&self) -> impl Iterator<Item = &String> {
        self.roles.iter().filter(|role| role.starts_with("head:"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ref {
    pub value: String,
    pub branch: String,
    pub commit: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestionOption {
    pub label: String,
    pub does: String,
    pub gain: String,
    pub harm: String,
    pub cost: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub allows: String,
    pub forbids: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parts {
    pub what: String,
    pub cause: String,
    pub options: Vec<QuestionOption>,
    pub recommendation: String,
    /// What the asker does, and when, if no answer comes. Absent on a question asked before the field
    /// existed and on a discovery question, which has no options to default to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    pub scope: Scope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Asked {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Recipient>,
    pub asked_at: String,
    pub asker: Asker,
    pub stage: String,
    #[serde(rename = "ref")]
    pub origin: Ref,
    pub headline: String,
    pub blocks: String,
    pub parts: Parts,
    pub migrated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<Boundary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Answered {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    pub answered_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answerer: Option<Recipient>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub untrusted: bool,
    /// The session that wrote the answer, kept when that caller is an agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub writer: Option<String>,
    /// Where the owner said it, named by an agent that records the answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_word_of: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Acked {
    pub id: String,
    pub by: String,
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cancelled {
    pub id: String,
    pub by: String,
    pub reason: String,
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Defaulted {
    pub id: String,
    pub at: String,
    pub default: String,
    pub deadline: String,
}

/// One event of the stream, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Asked(Box<Asked>),
    Answered(Answered),
    Acked(Acked),
    Cancelled(Cancelled),
    Defaulted(Defaulted),
}

impl Event {
    /// `None` for a type or payload this crate does not know, which the fold skips.
    pub fn parse(event_type: &str, payload: &serde_json::Value) -> Option<Self> {
        let value = payload.clone();
        match event_type {
            ASKED => serde_json::from_value(value)
                .ok()
                .map(|e| Self::Asked(Box::new(e))),
            ANSWERED => serde_json::from_value(value).ok().map(Self::Answered),
            ACKED => serde_json::from_value(value).ok().map(Self::Acked),
            CANCELLED => serde_json::from_value(value).ok().map(Self::Cancelled),
            DEFAULTED => serde_json::from_value(value).ok().map(Self::Defaulted),
            _ => None,
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Self::Asked(e) => &e.id,
            Self::Answered(e) => &e.id,
            Self::Acked(e) => &e.id,
            Self::Cancelled(e) => &e.id,
            Self::Defaulted(e) => &e.id,
        }
    }
}
