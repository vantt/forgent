//! The request, the answers and the decision record.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// One call: a caller name for the log, the state every question reads, and the questions by id.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChooseRequest {
    pub job: String,
    #[serde(default)]
    pub state: Value,
    pub questions: BTreeMap<String, Question>,
}

/// One question. `instructions` and `options` default to the kind's (its options come from the kind's builder
/// when it has one); a kind without options must be asked with them. `options` maps option id to meaning.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Question {
    pub kind: String,
    #[serde(default)]
    pub instructions: Option<String>,
    #[serde(default)]
    pub options: Option<BTreeMap<String, String>>,
}

/// What the port sends: keys `k1..kn` stand for the options, so the model never sees an option id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WireQuestion {
    pub instructions: String,
    pub criteria: BTreeMap<String, String>,
}

/// What the port returns for one question, before validation.
#[derive(Debug, Clone, PartialEq)]
pub struct RawAnswer {
    pub choice: String,
    pub probabilities: BTreeMap<String, f64>,
}

/// The answer to one question. A caller keeps today's behaviour on `Unsure` and `NoDecision`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "outcome", rename_all = "kebab-case")]
pub enum Outcome {
    #[serde(rename_all = "camelCase")]
    Chose {
        choice: String,
        p_top: f64,
        margin: f64,
        probabilities: BTreeMap<String, f64>,
        source: String,
    },
    #[serde(rename_all = "camelCase")]
    Unsure {
        best: String,
        runner_up: Option<String>,
        p_top: f64,
        margin: f64,
        probabilities: BTreeMap<String, f64>,
        source: String,
    },
    #[serde(rename_all = "camelCase")]
    NoDecision { reason: String },
}

/// The whole answer of one call: the decision id the record was given and one outcome per question.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Answered {
    pub decision_id: String,
    pub answers: BTreeMap<String, Outcome>,
}

/// One question of the record: ids and numbers only, never a text.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionRecord {
    pub kind: String,
    pub outcome: String,
    pub choice: Option<String>,
    pub p_top: Option<f64>,
    pub margin: Option<f64>,
    pub reason: Option<String>,
}

/// The one record of a call (`choice.answered`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnsweredRecord {
    pub job: String,
    pub adapter: String,
    pub latency_ms: u64,
    pub state_hash: String,
    pub questions: BTreeMap<String, QuestionRecord>,
}
