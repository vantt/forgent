//! Preregistration freeze digest for eval suites: sha256 over canonical JSON of the suite
//! and its resolved contracts plus the raw bytes of grader/fixture files.

use super::types::{CheckContract, CheckContractError, EvalSuite};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// A grader or fixture file included in a suite's freeze digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraderFile<'a> {
    pub path: &'a str,
    pub bytes: &'a [u8],
}

/// Deterministic `sha256:<hex>` digest over canonical JSON of `(suite, resolved_contracts)`
/// plus sorted `(path, bytes)` of `grader_files`.
pub fn freeze_digest(
    suite: &EvalSuite,
    resolved_contracts: &BTreeMap<String, CheckContract>,
    grader_files: &[GraderFile<'_>],
) -> Result<String, CheckContractError> {
    let payload = json!({
        "suite": suite,
        "contracts": resolved_contracts,
    });
    let canonical =
        fgos_canonical_json::canonical_json(&payload).map_err(|e| CheckContractError::CanonicalJson {
            origin: suite.id.clone(),
            message: e.to_string(),
        })?;

    let mut sorted_files: Vec<GraderFile<'_>> = grader_files.to_vec();
    sorted_files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));

    let mut hasher = Sha256::new();
    hasher.update(b"fgos-eval-freeze-v1\0");
    hasher.update((canonical.len() as u64).to_le_bytes());
    hasher.update(canonical.as_bytes());
    hasher.update((sorted_files.len() as u64).to_le_bytes());
    for file in sorted_files {
        hasher.update((file.path.len() as u64).to_le_bytes());
        hasher.update(file.path.as_bytes());
        hasher.update((file.bytes.len() as u64).to_le_bytes());
        hasher.update(file.bytes);
    }

    let hash = hasher.finalize();
    let hex: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!("sha256:{hex}"))
}
