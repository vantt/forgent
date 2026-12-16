//! The `fgos.v1` envelope every `--json` answer is printed in: the host and every domain pack binary print through
//! this one module, so an answer looks the same whichever binary served it. The vectors under
//! `test/rust-host/vectors/envelope/` pin its bytes (owning proof: `apps/fgos/src/cli_presenter.rs` tests, which run
//! with the host's `serde_json` features).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::SystemTime;

/// The fgos.v1 envelope wrapping semantic data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FgosV1Envelope<T> {
    pub contract: String,
    pub generated_at: String,
    pub data_hash: String,
    pub data: T,
}

/// Formats a SystemTime into ISO 8601 UTC string (YYYY-MM-DDTHH:mm:ss.sssZ).
pub fn format_iso8601(time: SystemTime) -> String {
    crate::civil_time::format_system_time_utc(time)
}

/// Computes the sha256 hex digest of a compact JSON string.
pub fn compute_data_hash(compact_json: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(compact_json.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Wraps data into an `fgos.v1` envelope, pretty-printed with 2 spaces and trailing newline.
pub fn wrap_envelope<T: Serialize>(
    data: &T,
    generated_at: Option<String>,
) -> Result<String, String> {
    let compact_json = serde_json::to_string(data)
        .map_err(|e| format!("failed to serialize data to compact JSON: {}", e))?;
    let data_hash = compute_data_hash(&compact_json);
    let gen_at = generated_at.unwrap_or_else(|| format_iso8601(SystemTime::now()));

    let envelope = FgosV1Envelope {
        contract: "fgos.v1".to_string(),
        generated_at: gen_at,
        data_hash,
        data,
    };

    let mut pretty_json = serde_json::to_string_pretty(&envelope)
        .map_err(|e| format!("failed to serialize envelope to pretty JSON: {}", e))?;
    pretty_json.push('\n');
    Ok(pretty_json)
}
