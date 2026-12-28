//! Observation contracts and types.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubjectKind {
    Run,
    Session,
    Executor,
    Case,
    Work,
}

impl SubjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SubjectKind::Run => "run",
            SubjectKind::Session => "session",
            SubjectKind::Executor => "executor",
            SubjectKind::Case => "case",
            SubjectKind::Work => "work",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Subject {
    pub kind: SubjectKind,
    pub id: String,
}

impl Subject {
    pub fn parse(s: &str) -> Option<Self> {
        let (kind_str, id) = s.split_once(':')?;
        let kind = match kind_str {
            "run" => SubjectKind::Run,
            "session" => SubjectKind::Session,
            "executor" => SubjectKind::Executor,
            "case" => SubjectKind::Case,
            "work" => SubjectKind::Work,
            _ => return None,
        };
        Some(Self {
            kind,
            id: id.to_string(),
        })
    }

    pub fn to_string_repr(&self) -> String {
        format!("{}:{}", self.kind.as_str(), self.id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub ts: String,
    pub subject: Subject,
    pub kind: String, // e.g. "run.settled"
    pub attrs: serde_json::Map<String, serde_json::Value>,
    pub source: &'static str,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Window {
    pub since: Option<String>,
    pub until: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("failed to read observation source '{source_id}': {message}")]
    ReadFailed {
        source_id: &'static str,
        message: String,
    },
    #[error("io error for observation source '{0}': {1}")]
    Io(&'static str, #[source] std::io::Error),
    #[error("parse error for observation source '{source_id}': {message}")]
    ParseFailed {
        source_id: &'static str,
        message: String,
    },
}
pub trait ObservationSource: Send + Sync {
    fn source_id(&self) -> &'static str;
    fn observations(&self, root: &Path, w: &Window) -> Result<Vec<Observation>, SourceError>;
}

/// A v2 source: it returns records, and states the kinds it projects so the registry can check them.
/// The v1 `ObservationSource` stays until its sources move.
pub trait RecordSource: Send + Sync {
    fn source_id(&self) -> &'static str;
    /// Every kind this source can return; each must be declared in the registry.
    fn kinds(&self) -> &[&str];
    fn records(
        &self,
        root: &Path,
        w: &Window,
    ) -> Result<Vec<crate::record::types::Record>, SourceError>;

    /// [`Self::records`] as one shared read, which queries run together hold without copying it. A source that
    /// already holds its records answers its own here. The answer may hold records outside the window, so the
    /// caller filters by its own bounds.
    fn shared_records(
        &self,
        root: &Path,
        w: &Window,
    ) -> Result<std::sync::Arc<Vec<crate::record::types::Record>>, SourceError> {
        self.records(root, w).map(std::sync::Arc::new)
    }
}

/// One settled unit summary, as its owner wrote it. Observe reads the body without interpreting where it is stored.
#[derive(Debug, Clone)]
pub struct SettledUnitSummary {
    /// The unit directory name, unique per unit.
    pub unit: String,
    /// The validated settlement instant (RFC 3339).
    pub settled_at: String,
    pub body: serde_json::Map<String, serde_json::Value>,
}

/// One reader-owned scan: summaries are windowed and ordered by settlement; structural counts are root-wide.
#[derive(Debug, Default)]
pub struct UnitSummaryScan {
    pub summaries: Vec<SettledUnitSummary>,
    pub summary_dirs_seen: usize,
    pub summaries_missing: usize,
    pub summaries_unusable: usize,
    pub summaries_skipped_by_reason: std::collections::BTreeMap<&'static str, usize>,
    pub summaries_outside_window: usize,
}

/// Injected by the host so Observe never interprets execution storage or lifecycle.
pub type UnitSummaryScanner = fn(&Path, &Window) -> Result<UnitSummaryScan, SourceError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutcomeEntryRecord {
    pub id: String,
    pub predicted: Option<serde_json::Value>,
    pub actual: Option<serde_json::Value>,
    #[serde(rename = "docType")]
    pub doc_type: Option<serde_json::Value>,
    #[serde(rename = "docPath")]
    pub doc_path: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementChannelRecord {
    pub count: usize,
    #[serde(rename = "byKindRole")]
    pub by_kind_role: std::collections::HashMap<String, usize>,
    pub recent: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningChannelRecord {
    pub count: usize,
    pub recent: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissingOutcomeNagRecord {
    pub count: usize,
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkOutcomesRecord {
    pub outcomes: Vec<OutcomeEntryRecord>,
    pub settlement: Option<SettlementChannelRecord>,
    pub learning: Option<LearningChannelRecord>,
    #[serde(rename = "missingOutcomeNag")]
    pub missing_outcome_nag: Option<MissingOutcomeNagRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkEntropySignalsRecord {
    pub missing_actual: u64,
    pub stale_doing: u64,
    pub stage_entry: u64,
    pub awaiting_human: u64,
    pub total_outcomes_with_actual: u64,
    pub total_settlements: u64,
}

pub trait WorkObservationSource: Send + Sync {
    fn read_outcomes_report(
        &self,
        root: &Path,
        filter_id: Option<&str>,
    ) -> Result<WorkOutcomesRecord, SourceError>;

    fn read_entropy_signals(&self, root: &Path) -> Result<WorkEntropySignalsRecord, SourceError>;
}

#[derive(Debug, Clone)]
pub struct ObserveRequest {
    pub operation: String,
    pub sub: String,
    pub args: Vec<String>,
    pub root: PathBuf,
    pub stdin: Option<Vec<u8>>,
}
