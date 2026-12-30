//! The Workflow definition kernel: the contract a definition file follows and the one validator that turns a raw
//! definition into the normalized form every reader uses (`validate`), the guide model read out of it (`guide`), the
//! step helpers (`steps`), the checks that need Execution's seat vocabulary (`checked`), the `--seats` panel
//! specialisation (`seats`), the one-off definition a units file stands for (`units`), the compiled form the
//! engine reads (`compile`), the one definition a follower reads (`show`) and the catalog of the definitions a project and the running payload ship (`catalog`).
//!
//! A normalized definition is JSON in the key order Node writes, because `guideSha256` and the seat expansion's base
//! digest hash that text; every refusal is the sentence Node's kernel wrote, so a caller sees one answer whichever
//! side answered.

pub mod catalog;
pub mod checked;
pub mod compile;
pub mod guide;
pub mod laws;
pub mod seats;
pub mod show;
pub mod steps;
pub mod units;
pub mod validate;

use std::fmt;

use serde_json::Value;
use sha2::{Digest, Sha256};

pub use catalog::{
    intent_for, load_workflow, route_for, route_table, workflow_catalog, CatalogEntry,
    CatalogSource, RootLabel, ON_INTENT,
};
pub use checked::validate_workflow_checked;
pub use guide::normalize_guide;
pub use validate::{validate_workflow, Source};

/// Which refusal a kernel function raised; [`ErrorClass::name`] is the Node error class it replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    /// A malformed definition (`WorkflowDefinitionError`).
    Definition,
    /// A malformed guide, before the definition wraps it (`GuideSchemaError`).
    Guide,
    /// A definition, seat list or units file a runner caller refuses (`RunnerConfigError`).
    Config,
    /// A seat or unit tier a units file may not carry (`SeatResolutionError`).
    Seat,
}

impl ErrorClass {
    pub fn name(self) -> &'static str {
        match self {
            ErrorClass::Definition => "WorkflowDefinitionError",
            ErrorClass::Guide => "GuideSchemaError",
            ErrorClass::Config => "RunnerConfigError",
            ErrorClass::Seat => "SeatResolutionError",
        }
    }
}

/// A refusal of the definition kernel: its class and the sentence that names the field and the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionError {
    pub class: ErrorClass,
    pub message: String,
}

impl DefinitionError {
    pub fn new(class: ErrorClass, message: impl Into<String>) -> Self {
        DefinitionError {
            class,
            message: message.into(),
        }
    }
    pub(crate) fn config(message: impl Into<String>) -> Self {
        DefinitionError::new(ErrorClass::Config, message)
    }
    /// The same sentence under the runner caller's class, as `validateWorkflowChecked` rethrows it.
    pub(crate) fn into_config(self) -> Self {
        DefinitionError::config(self.message)
    }
}

impl fmt::Display for DefinitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for DefinitionError {}

pub type Result<T> = std::result::Result<T, DefinitionError>;

/// `sha256(JSON.stringify(value))` as lowercase hex: the digest a case records of its guide and a seat expansion
/// of its base.
pub fn json_sha256(value: &Value) -> String {
    let digest = Sha256::digest(fgos_execution::js::json(value).as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

// ---- JavaScript reads of a JSON value shared by the modules ----

/// `typeof v === 'string' && v.trim().length > 0`.
pub(crate) fn is_text(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::String(s)) if !fgos_execution::js::trim(s).is_empty())
}

/// A plain object (not null, not an array).
pub(crate) fn is_object(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::Object(_)))
}

/// The trimmed text of a string value (empty kept), `None` for anything else.
pub(crate) fn trimmed(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(s)) => Some(fgos_execution::js::trim(s).to_string()),
        _ => None,
    }
}

/// The trimmed text of a non-blank string, `None` otherwise.
pub(crate) fn text_of(value: Option<&Value>) -> Option<String> {
    is_text(value).then(|| trimmed(value)).flatten()
}

/// A list of quoted names as a template literal prints `[${list.join(', ')}]`.
pub(crate) fn joined(list: &[&str]) -> String {
    list.join(", ")
}
