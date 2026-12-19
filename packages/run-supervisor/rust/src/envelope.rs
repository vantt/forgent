//! Envelope digest: `"sha256:" + hex(sha256(canonical JSON without "digest"))`, the rule of
//! `envelope.v3.json`; the vectors in `contracts/vectors/envelope-digest.v1.json` pin its bytes.

use serde_json::Value;
use sha2::{Digest, Sha256};

/// Largest integer both JavaScript and Rust represent exactly.
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// Why a value has no canonical form.
#[derive(Debug, PartialEq, Eq)]
pub enum CanonicalError {
    /// A number that is not an integer in the JavaScript safe range.
    UnsafeNumber(String),
}

/// Canonical JSON: object keys sorted, no whitespace, integers only.
pub fn canonical_json(value: &Value) -> Result<String, CanonicalError> {
    validate_numbers(value)?;
    // Every accepted number is a finite safe integer; the shared serializer
    // cannot fail after this envelope-specific validation.
    Ok(fgos_canonical_json::canonical_json(value).expect("validated safe integers"))
}

fn validate_numbers(value: &Value) -> Result<(), CanonicalError> {
    match value {
        Value::Number(n) => match n.as_i64() {
            Some(i) if i.unsigned_abs() <= MAX_SAFE_INTEGER => Ok(()),
            _ => Err(CanonicalError::UnsafeNumber(n.to_string())),
        },
        Value::Array(items) => items.iter().try_for_each(validate_numbers),
        Value::Object(map) => {
            // Preserve the previous serializer's first-error ordering.
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            keys.into_iter()
                .try_for_each(|key| validate_numbers(&map[key]))
        }
        _ => Ok(()),
    }
}

/// Digest of an envelope object: the `digest` key is excluded first.
pub fn digest(envelope: &Value) -> Result<String, CanonicalError> {
    let canonical = match envelope {
        Value::Object(map) => {
            let mut without = map.clone();
            without.remove("digest");
            canonical_json(&Value::Object(without))?
        }
        other => canonical_json(other)?,
    };
    Ok(format!("sha256:{:x}", Sha256::digest(canonical.as_bytes())))
}

/// Where an attempt is placed, `terminal` or `direct`: the envelope's (and the attempt intent's) `host`.
/// A record written before placement went through the Session Host names it `mode`; such a record can
/// still be on disk (a controller that wrote it before the upgrade, then adopt or recover after it), so the
/// old field is read where `host` is absent. Nothing writes `mode` any more.
pub fn host_of(record: &Value) -> Option<&str> {
    record["host"].as_str().or_else(|| record["mode"].as_str())
}

/// Read an envelope file and check what every consumer checks first: it is
/// JSON, `v` is 3, `protocolId` is 1 and the digest matches its content.
pub fn read_verified(path: &std::path::Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("envelope unreadable: {e}"))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("envelope is not JSON: {e}"))?;
    if value["v"] != 3 {
        return Err("envelope version is not 3".into());
    }
    if value["protocolId"] != 1 {
        return Err("envelope protocolId is not 1".into());
    }
    let claimed = value["digest"].as_str().ok_or("envelope has no digest")?;
    let actual = digest(&value).map_err(|e| format!("envelope has no canonical form: {e:?}"))?;
    if claimed != actual {
        return Err("envelope digest mismatch".into());
    }
    Ok(value)
}

/// Whether `hostBin` names the binary that is running now (both resolved
/// through symlinks). A release that wrote the envelope and a binary that
/// reads it must be the same one.
pub fn host_bin_is_current(envelope: &Value) -> bool {
    let Some(named) = envelope["hostBin"]
        .as_str()
        .and_then(|p| std::fs::canonicalize(p).ok())
    else {
        return false;
    };
    std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::canonicalize(p).ok())
        .is_some_and(|me| me == named)
}

/// The release a host path lies in: the digest directory after the last `releases` component of
/// `<state>/releases/<digest>/bin/fgos`, spelled `sha256:<hex>` (the store also writes `sha256-<hex>`). A host
/// outside a release store (a dev build) names none.
pub fn release_of_host_bin(host_bin: &str) -> Option<String> {
    let parts: Vec<_> = std::path::Path::new(host_bin).components().collect();
    let at = parts.iter().rposition(|c| c.as_os_str() == "releases")?;
    let dir = parts.get(at + 1)?.as_os_str().to_str()?;
    let hex = dir
        .strip_prefix("sha256:")
        .or_else(|| dir.strip_prefix("sha256-"))?;
    Some(format!("sha256:{hex}"))
}

/// The `artifactDigest` of the project's ready activation, if there is one.
pub fn active_release(project_root: &std::path::Path) -> Option<String> {
    fgos_host_runtime::activation::ready_activation(project_root)?["artifactDigest"]
        .as_str()
        .map(str::to_owned)
}

/// `(the head's release, the active one)` when the envelope's `hostBin` lies in a release other than the
/// active one: the head runs old code against a newer host and must be restarted. A dev host, or a project with
/// no ready activation, strands nobody.
pub fn stranded_on(envelope: &Value, project_root: &std::path::Path) -> Option<(String, String)> {
    let head = release_of_host_bin(envelope["hostBin"].as_str()?)?;
    let active = active_release(project_root)?;
    (head != active).then_some((head, active))
}

#[cfg(test)]
mod tests {
    use super::host_of;
    use serde_json::json;

    #[test]
    fn the_placement_is_read_from_host_and_from_mode_only_where_a_record_predates_host() {
        assert_eq!(host_of(&json!({"host": "terminal"})), Some("terminal"));
        assert_eq!(
            host_of(&json!({"host": "direct", "mode": "terminal"})),
            Some("direct")
        );
        // A record written before placement went through the Session Host.
        assert_eq!(host_of(&json!({"mode": "terminal"})), Some("terminal"));
        assert_eq!(host_of(&json!({})), None);
    }
}
