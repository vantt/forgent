//! The id of one ledger, and the key of one writer's line of events in it.
use crate::{
    envelope::{Envelope, Scope},
    error::{invalid, Error},
};

pub fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value.as_bytes()[value.len() - 1].is_ascii_alphanumeric()
}

/// `project` or `project:<slug>`: a ledger the store keeps. The ids `local` and `branch:<slug>` are still read,
/// because stored history and the positions it names hold them; the core neither declares nor writes such a ledger.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct LedgerId(String);

impl TryFrom<String> for LedgerId {
    type Error = Error;
    fn try_from(value: String) -> Result<Self, Error> {
        Self::parse(&value)
    }
}

impl From<LedgerId> for String {
    fn from(id: LedgerId) -> Self {
        id.0
    }
}

impl LedgerId {
    pub fn parse(value: &str) -> Result<Self, Error> {
        if value == "project"
            || value == "local"
            || value
                .strip_prefix("project:")
                .or_else(|| value.strip_prefix("branch:"))
                .is_some_and(valid_slug)
        {
            Ok(Self(value.into()))
        } else {
            Err(invalid("invalid stream id"))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn scope(&self) -> Scope {
        if self.0.starts_with("project") {
            Scope::Project
        } else if self.0 == "local" {
            Scope::Local
        } else {
            Scope::Branch
        }
    }
    pub fn is_project(&self) -> bool {
        self.scope() == Scope::Project
    }
}

impl std::fmt::Display for LedgerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// `<clone id>:<ledger>`, the key a position is kept under.
pub fn writer_key(clone: &str, ledger: &str) -> String {
    format!("{clone}:{ledger}")
}

pub fn stream_key(e: &Envelope) -> String {
    writer_key(&e.origin, &e.stream)
}

/// The ledger part of a writer key.
pub fn ledger_of(writer: &str) -> Option<&str> {
    writer.split_once(':').map(|(_, ledger)| ledger)
}
