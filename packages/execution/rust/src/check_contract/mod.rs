//! Declared check contracts, four-state check verdicts, eval suites, three-source loading,
//! and suite preregistration freeze digests.
//!
//! Contracts and suites are data (`packages/execution/contracts/check-contract.v1.json` and
//! `eval-suite.v1.json`) treated as untrusted input: nothing here interpolates fields into shell
//! commands.

pub mod discover;
pub mod freeze;
pub mod registry;
pub mod types;
pub mod validate;

pub use discover::{
    discover_payload_checks, discover_payload_suites, discover_project_checks,
    discover_project_suites, SourceFile, MAX_DEPTH,
};
pub use freeze::{freeze_digest, GraderFile};
pub use registry::{CheckRegistry, EmbeddedSource, LoadedCheckContract, LoadedEvalSuite};
pub use types::{
    AssertionSpec, CaseContractRef, CheckContract, CheckContractError, CheckDef, CheckKind,
    CheckParams, CheckVerdict, CommandRun, EvalCase, EvalSuite, FailurePolicy, JsonPathSpec,
    OnExhausted, OnMissingEvidence, RubricDimension, Severity, StateAdapter, SuiteKind,
    VerdictStatus,
};
pub use validate::{
    parse_check_contract, parse_eval_suite, validate_check_contract_value,
    validate_eval_suite_value, validate_verdict_value,
};
