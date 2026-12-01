//! Types for declared check contracts, four-state verdicts, eval suites, and named refusal errors.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Closed set of checker kinds (VE-D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckKind {
    Command,
    Assert,
    Trace,
    State,
    Judge,
    Human,
}

impl CheckKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "command" => Some(Self::Command),
            "assert" => Some(Self::Assert),
            "trace" => Some(Self::Trace),
            "state" => Some(Self::State),
            "judge" => Some(Self::Judge),
            "human" => Some(Self::Human),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Assert => "assert",
            Self::Trace => "trace",
            Self::State => "state",
            Self::Judge => "judge",
            Self::Human => "human",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            "critical" => Some(Self::Critical),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OnExhausted {
    Escalate,
    Fail,
}

impl OnExhausted {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "escalate" => Some(Self::Escalate),
            "fail" => Some(Self::Fail),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OnMissingEvidence {
    Inconclusive,
}

impl OnMissingEvidence {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "inconclusive" => Some(Self::Inconclusive),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FailurePolicy {
    pub repair_rounds: u32,
    pub on_exhausted: OnExhausted,
    pub on_missing_evidence: OnMissingEvidence,
}

/// Command specification for `command` and `state` checks (never interpolated into a shell string here).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CommandRun {
    Shell(String),
    Argv(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum JsonPathSpec {
    Path(String),
    Query {
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        equals: Option<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        exists: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        matches: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssertionSpec {
    Schema(Value),
    Regex(String),
    JsonPath(JsonPathSpec),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StateAdapter {
    Command(CommandRun),
    Detailed {
        run: CommandRun,
        #[serde(rename = "timeoutMs", skip_serializing_if = "Option::is_none")]
        timeout_ms: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RubricDimension {
    Name(String),
    Structured(Map<String, Value>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CheckParams {
    Command {
        run: CommandRun,
        #[serde(rename = "timeoutMs")]
        timeout_ms: u64,
        #[serde(rename = "verdictJson", default)]
        verdict_json: bool,
    },
    Assert {
        artifact: String,
        #[serde(flatten)]
        target: AssertionSpec,
    },
    Trace {
        #[serde(rename = "mustCall", default)]
        must_call: Vec<String>,
        #[serde(rename = "mustNotCall", default)]
        must_not_call: Vec<String>,
        #[serde(rename = "writesWithin", default)]
        writes_within: Vec<String>,
    },
    State {
        adapter: StateAdapter,
        #[serde(rename = "timeoutMs", skip_serializing_if = "Option::is_none")]
        timeout_ms: Option<u64>,
        assertion: AssertionSpec,
    },
    Judge {
        rubric: Vec<RubricDimension>,
        #[serde(rename = "allowUnknown")]
        allow_unknown: bool,
    },
    Human {
        question: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckDef {
    pub id: String,
    pub kind: CheckKind,
    pub params: CheckParams,
    pub required: bool,
    pub severity: Severity,
    pub hard_gate: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckContract {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub checks: Vec<CheckDef>,
    pub policy: FailurePolicy,
}

/// Four-state check verdict (VE-D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerdictStatus {
    Pass,
    Fail,
    Inconclusive,
    NotApplicable,
}

impl VerdictStatus {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pass" => Some(Self::Pass),
            "fail" => Some(Self::Fail),
            "inconclusive" => Some(Self::Inconclusive),
            "not-applicable" => Some(Self::NotApplicable),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Inconclusive => "inconclusive",
            Self::NotApplicable => "not-applicable",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckVerdict {
    pub verdict: VerdictStatus,
    pub expected: Value,
    pub observed: Value,
    pub evidence: Value,
    pub severity: Severity,
    pub hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl CheckVerdict {
    /// Whether this verdict counts as passing a check (VE-D6: inconclusive never passes a required check,
    /// and not-applicable requires a non-empty reason).
    pub fn counts_as_pass(&self, required: bool) -> bool {
        match self.verdict {
            VerdictStatus::Pass => true,
            VerdictStatus::NotApplicable => self
                .reason
                .as_deref()
                .is_some_and(|r| !r.trim().is_empty()),
            VerdictStatus::Fail => false,
            VerdictStatus::Inconclusive => {
                let _ = required;
                false
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SuiteKind {
    Capability,
    Regression,
}

impl SuiteKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "capability" => Some(Self::Capability),
            "regression" => Some(Self::Regression),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CaseContractRef {
    Id(String),
    Inline(CheckContract),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvalCase {
    pub id: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub should_trigger: Option<bool>,
    pub contract: CaseContractRef,
    pub hard_gate: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvalSuite {
    pub id: String,
    pub kind: SuiteKind,
    pub subjects: Vec<String>,
    pub k: u32,
    pub pass_k: f64,
    pub cases: Vec<EvalCase>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CheckContractError {
    #[error("{origin}: unknown {what} kind '{kind}' (at {path})")]
    CheckKindUnknown {
        origin: String,
        what: &'static str,
        path: String,
        kind: String,
    },
    #[error("{origin}: missing or invalid field at '{path}': {detail}")]
    CheckFieldMissing {
        origin: String,
        path: String,
        detail: String,
    },
    #[error("{origin}: duplicate {scope} id '{id}'")]
    CheckIdDuplicate {
        origin: String,
        scope: &'static str,
        id: String,
    },
    #[error("{origin}: invalid suite threshold '{field}': {detail}")]
    SuiteKInvalid {
        origin: String,
        field: &'static str,
        detail: String,
    },
    #[error("{origin}: suite '{suite_id}' case '{case_id}' references unknown check contract '{contract_id}'")]
    SuiteContractUnknown {
        origin: String,
        suite_id: String,
        case_id: String,
        contract_id: String,
    },
    #[error("{what} '{id}' is declared twice: first in {first}, then in {second}")]
    SourceDuplicate {
        what: &'static str,
        id: String,
        first: String,
        second: String,
    },
    #[error("{origin}: invalid JSON: {message}")]
    Parse { origin: String, message: String },
    #[error("{origin}: I/O error: {message}")]
    Io { origin: String, message: String },
    #[error("{origin}: canonical JSON error: {message}")]
    CanonicalJson { origin: String, message: String },
}

impl CheckContractError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::CheckKindUnknown { .. } => "check-kind-unknown",
            Self::CheckFieldMissing { .. } => "check-field-missing",
            Self::CheckIdDuplicate { .. } => "check-id-duplicate",
            Self::SuiteKInvalid { .. } => "suite-k-invalid",
            Self::SuiteContractUnknown { .. } => "suite-contract-unknown",
            Self::SourceDuplicate { .. } => "source-duplicate",
            Self::Parse { .. } => "parse-error",
            Self::Io { .. } => "io-error",
            Self::CanonicalJson { .. } => "canonical-json-error",
        }
    }
}
