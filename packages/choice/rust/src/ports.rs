//! The two ports of the use case.
use crate::types::{AnsweredRecord, RawAnswer, WireQuestion};
use serde_json::Value;
use std::collections::BTreeMap;

/// Why a model gave no answer. The text is the `reason` of `NoDecision`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    Off,
    Timeout,
    Unreachable,
    Http(u16),
    Malformed,
}

impl ModelError {
    pub fn reason(&self) -> String {
        match self {
            ModelError::Off => "off".into(),
            ModelError::Timeout => "timeout".into(),
            ModelError::Unreachable => "unreachable".into(),
            ModelError::Http(status) => format!("http-{status}"),
            ModelError::Malformed => "malformed".into(),
        }
    }
}

/// A fast decision model: the (clipped) state and keyed questions in, one raw answer per question id out.
/// The raw answer is checked by the use case, never trusted.
pub trait ChoiceModel {
    fn id(&self) -> &str;
    fn ask(
        &self,
        state: &Value,
        questions: &BTreeMap<String, WireQuestion>,
    ) -> Result<BTreeMap<String, RawAnswer>, ModelError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogError(pub String);

impl std::fmt::Display for LogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The append-only record of decisions. `answered` returns the decision id the log minted.
pub trait DecisionLog {
    fn answered(&self, record: &AnsweredRecord) -> Result<String, LogError>;
    fn settled(
        &self,
        decision_id: &str,
        question_id: &str,
        pick: &str,
        by: &str,
    ) -> Result<(), LogError>;
}
