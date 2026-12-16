//! CLI presenter for `apps/fgos`.
//!
//! Formats native kernel outcomes and errors for presentation to stdout/stderr.
//! Emits exactly one `fgos.v1` envelope; the vectors under `test/rust-host/vectors/envelope/` pin its bytes.

use crate::cli_projector::ProjectError;
use crate::invocation_doors::Ended;
use fgos_host_runtime::{CategorisedRefusal, ProviderError, ProviderOutcome};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;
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
    fgos_host_runtime::civil_time::format_system_time_utc(time)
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

/// Presents a provider invocation failure on stderr and returns the process exit code.
pub fn present_error(err: &ProviderError) -> i32 {
    match err {
        ProviderError::NoBinding(refuse) => {
            eprintln!("fgos: error: selection refused (no binding): {}", refuse);
            1
        }
        ProviderError::CallerAdmissionDenied(refuse) => {
            eprintln!("fgos: error: admission refused: {}", refuse);
            1
        }
        ProviderError::SelectedProviderCapabilityDenied(refuse) => {
            eprintln!("fgos: error: grant refused: {}", refuse);
            1
        }
        _ => {
            eprintln!("fgos: error: invocation failed: {}", err);
            1
        }
    }
}

/// Presents a call that could not be projected into a request: a verb's categorised refusal exits with its
/// category, a plain failure exits as unexpected.
pub fn present_projection_error(err: &ProjectError) -> Ended {
    match err {
        ProjectError::Refused(refusal) => Ended {
            code: refusal.report(),
            failure: Some(refusal.message.clone()),
        },
        ProjectError::Failed(message) => {
            eprintln!("fgos: error: {message}");
            Ended {
                code: fgos_host_runtime::exit_codes::unexpected(),
                failure: Some(message.clone()),
            }
        }
    }
}

/// The categorised refusal a completed operation answers with, if it is one.
pub fn refusal_of(outcome: &ProviderOutcome) -> Option<&CategorisedRefusal> {
    match outcome {
        ProviderOutcome::Completed { output, .. } => output.downcast_ref::<CategorisedRefusal>(),
        ProviderOutcome::Parked { .. } => None,
    }
}

/// A mailbox verb's answer: its contract text and a newline (nothing when
/// the verb wrote its frames itself), or with `--json` the envelope; a
/// warning line on stderr; the verb's own exit status.
fn present_mailbox(answer: &crate::wiring::mailbox_verbs::MailboxAnswer) -> i32 {
    if let Some(warning) = &answer.warning {
        eprintln!("{warning}");
    }
    let out = if answer.json {
        match wrap_envelope(&answer.data, None) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("fgos: error: {err}");
                return 1;
            }
        }
    } else if answer.already_written || answer.text.is_empty() {
        String::new()
    } else {
        format!("{}\n", answer.text)
    };
    let _ = std::io::stdout().write_all(out.as_bytes());
    answer.exit
}

/// A verb answer that decides its own exit status: its text when it has one, else the envelope of its data,
/// and the exit status the verb asked for.
fn present_answer(answer: &fgos_host_runtime::VerbAnswer) -> i32 {
    let printed = match &answer.text {
        Some(text) => Ok(text.clone()),
        None => wrap_envelope(&answer.data, None),
    };
    match printed {
        Ok(text) => {
            let _ = std::io::stdout().write_all(text.as_bytes());
            answer.exit
        }
        Err(err) => {
            eprintln!("fgos: error: {err}");
            1
        }
    }
}

/// A typed refusal as one stdout line of JSON, the failure channel for a
/// caller that asked for `--json`: `error` is the human message (the same
/// string stderr carries), `reason` the stable code, `candidates` the sessions
/// it concerns (`{id, handle, liveness}`; empty when none). It carries no
/// `contract`, so
/// it never passes for a success envelope (docs/platform/work-state/contracts/cli-io-contract.md: the error
/// path is not wrapped; success and failure differ by exit code).
pub fn refusal_json(refusal: &fgos_identity::Refusal) -> String {
    serde_json::json!({
        "error": refusal.detail,
        "reason": refusal.reason,
        "candidates": refusal.candidates,
    })
    .to_string()
}

/// Presents a successful provider outcome and returns the process exit code.
/// `json` is whether the caller passed `--json`.
pub fn present_outcome(outcome: &ProviderOutcome, json: bool) -> i32 {
    if let Some(refusal) = refusal_of(outcome) {
        return refusal.report();
    }
    match outcome {
        ProviderOutcome::Completed { output, .. } => {
            if let Some(answer) =
                output.downcast_ref::<crate::wiring::mailbox_verbs::MailboxAnswer>()
            {
                return present_mailbox(answer);
            }
            if let Some(refusal) = output.downcast_ref::<fgos_identity::Refusal>() {
                eprintln!("fgos: error: {} [{}]", refusal.detail, refusal.reason);
                if json {
                    println!("{}", refusal_json(refusal));
                }
                return fgos_identity::Refusal::EXIT;
            }
            if let Some(answer) = output.downcast_ref::<fgos_host_runtime::VerbAnswer>() {
                return present_answer(answer);
            }
            let formatted =
                if let Some(show) = output.downcast_ref::<fgos_distribution::BuildShowOutcome>() {
                    if let Some(runtime) = &show.runtime {
                        let mut data_val = match serde_json::to_value(show) {
                            Ok(v) => v,
                            Err(e) => {
                                return {
                                    eprintln!("fgos: error: {}", e);
                                    1
                                }
                            }
                        };
                        if let serde_json::Value::Object(ref mut map) = data_val {
                            map.remove("runtime");
                            map.insert(
                                "projectRoot".to_string(),
                                serde_json::to_value(&runtime.project_root)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "workspaceId".to_string(),
                                serde_json::to_value(&runtime.workspace_id)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "workHistoryRoot".to_string(),
                                serde_json::to_value(&runtime.work_history_root)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "workStateId".to_string(),
                                serde_json::to_value(&runtime.work_state_id)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "machineReleaseStore".to_string(),
                                serde_json::to_value(&runtime.machine_release_store)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "artifactDigest".to_string(),
                                serde_json::to_value(&runtime.artifact_digest)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "previousArtifactDigest".to_string(),
                                serde_json::to_value(&runtime.previous_artifact_digest)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "releaseVersion".to_string(),
                                serde_json::to_value(&runtime.release_version)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "schemaVersion".to_string(),
                                serde_json::to_value(runtime.schema_version)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "manifestSchemaVersion".to_string(),
                                serde_json::to_value(runtime.schema_version)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "stateSchemas".to_string(),
                                serde_json::to_value(&runtime.state_schemas)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "components".to_string(),
                                serde_json::to_value(&runtime.components)
                                    .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "legacyNode".to_string(),
                                serde_json::to_value(
                                    runtime
                                        .components
                                        .as_ref()
                                        .and_then(|c| c.legacy_node.as_ref()),
                                )
                                .unwrap_or(serde_json::Value::Null),
                            );
                            map.insert(
                                "host".to_string(),
                                serde_json::Value::String(runtime.host.clone()),
                            );
                        }
                        wrap_envelope(&data_val, None)
                    } else {
                        wrap_envelope(show, None)
                    }
                } else if let Some(show) =
                    output.downcast_ref::<crate::wiring::gate_level::LevelShowOutcome>()
                {
                    wrap_envelope(show, None)
                } else if let Some(json) = output.downcast_ref::<fgos_host_runtime::JsonOutcome>() {
                    wrap_envelope(&json.0, None)
                } else if let Some(val) = output.downcast_ref::<serde_json::Value>() {
                    wrap_envelope(val, None)
                } else if let Some(s) = output.downcast_ref::<String>() {
                    wrap_envelope(s, None)
                } else {
                    eprintln!("fgos: error: unsupported outcome payload type");
                    return 1;
                };

            match formatted {
                Ok(bytes_str) => {
                    let _ = std::io::stdout().write_all(bytes_str.as_bytes());
                    0
                }
                Err(err) => {
                    eprintln!("fgos: error: {}", err);
                    1
                }
            }
        }
        ProviderOutcome::Parked { reason, .. } => {
            eprintln!("fgos: parked: {}", reason);
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_iso8601() {
        let ts = format_iso8601(SystemTime::now());
        assert!(
            ts.ends_with('Z'),
            "timestamp must end with Z timezone: {}",
            ts
        );
        let regex_pattern = regex_lite_like_check(&ts);
        assert!(
            regex_pattern,
            "timestamp must match ISO 8601 pattern: {}",
            ts
        );
    }

    fn regex_lite_like_check(s: &str) -> bool {
        // Expected: YYYY-MM-DDTHH:mm:ss.sssZ (24 chars)
        if s.len() != 24 {
            return false;
        }
        let b = s.as_bytes();
        b[4] == b'-'
            && b[7] == b'-'
            && b[10] == b'T'
            && b[13] == b':'
            && b[16] == b':'
            && b[19] == b'.'
            && b[23] == b'Z'
    }

    /// The committed `fgos.v1` envelope vectors: each is exactly what the presenter prints for its data.
    const ENVELOPE_VECTORS: [&str; 2] = [
        include_str!("../../../test/rust-host/vectors/envelope/version.json"),
        include_str!("../../../test/rust-host/vectors/envelope/list.json"),
    ];

    #[test]
    fn every_envelope_vector_is_what_the_presenter_prints_for_its_data() {
        for text in ENVELOPE_VECTORS {
            let vector: serde_json::Value = serde_json::from_str(text).expect("a vector parses");
            let name = vector["name"].as_str().unwrap();
            let data = &vector["data"];
            // The hash input is the compact JSON of the data, on one line; the hash is its sha256 hex.
            let compact = serde_json::to_string(data).unwrap();
            assert_eq!(compact, vector["compact_hash_input"], "{name}");
            assert!(!compact.contains('\n'), "{name}");
            let hash = compute_data_hash(&compact);
            assert_eq!(hash, vector["data_hash"], "{name}");
            assert_eq!(hash.len(), 64, "{name}");
            assert!(
                hash.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                "{name}"
            );
            assert_ne!(compute_data_hash(&format!("{compact} ")), hash, "{name}");
            // The envelope: four keys in contract order, the data unchanged, two-space pretty with one LF at the end.
            let generated_at = vector["envelope"]["generated_at"].as_str().unwrap();
            let printed = wrap_envelope(data, Some(generated_at.to_string())).unwrap();
            assert_eq!(printed, vector["envelope_bytes"], "{name}");
            let parsed: serde_json::Value = serde_json::from_str(&printed).unwrap();
            let keys: Vec<&str> = parsed
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(
                keys,
                ["contract", "generated_at", "data_hash", "data"],
                "{name}"
            );
            assert_eq!(parsed["contract"], "fgos.v1", "{name}");
            assert_eq!(&parsed["data"], data, "{name}");
            assert!(
                printed.ends_with("}\n") && !printed.ends_with("\n\n") && !printed.contains('\r'),
                "{name}"
            );
            assert!(
                !printed.contains('\t') && printed.contains("\n  \"data_hash\": "),
                "{name}"
            );
            assert_eq!(vector["has_trailing_newline"], true, "{name}");
            assert_eq!(vector["exit_code"], 0, "{name}");
            // The time is a shape, never a fixed string: the vector's and a live one both have it.
            for stamp in [generated_at.to_string(), format_iso8601(SystemTime::now())] {
                assert!(regex_lite_like_check(&stamp), "{name}: {stamp}");
                let year: u32 = stamp[..4].parse().unwrap();
                let predicate = &vector["timestamp_predicate"];
                assert!(
                    year as u64 >= predicate["min_year"].as_u64().unwrap(),
                    "{name}: {stamp}"
                );
                assert!(
                    year as u64 <= predicate["max_year"].as_u64().unwrap(),
                    "{name}: {stamp}"
                );
            }
        }
    }

    #[test]
    fn test_serialization_corpus_object_insertion_order() {
        let fixture_str = include_str!(
            "../../../test/rust-host/vectors/serialization/object-insertion-order.json"
        );
        let fixture: serde_json::Value =
            serde_json::from_str(fixture_str).expect("fixture must parse");
        let input_val = &fixture["input_value"];
        let compact = serde_json::to_string(input_val).unwrap();
        assert_eq!(compact, fixture["compact_bytes"].as_str().unwrap());
        let pretty = serde_json::to_string_pretty(input_val).unwrap();
        assert_eq!(pretty, fixture["pretty_bytes"].as_str().unwrap());
    }

    #[test]
    fn test_serialization_corpus_integer_limits() {
        let fixture_str =
            include_str!("../../../test/rust-host/vectors/serialization/integer-limits.json");
        let fixture: serde_json::Value =
            serde_json::from_str(fixture_str).expect("fixture must parse");
        let input_val = &fixture["input_value"];
        let compact = serde_json::to_string(input_val).unwrap();
        assert_eq!(compact, fixture["compact_bytes"].as_str().unwrap());
        let pretty = serde_json::to_string_pretty(input_val).unwrap();
        assert_eq!(pretty, fixture["pretty_bytes"].as_str().unwrap());
    }

    #[test]
    fn test_serialization_corpus_negative_zero() {
        let fixture_str =
            include_str!("../../../test/rust-host/vectors/serialization/negative-zero.json");
        let fixture: serde_json::Value =
            serde_json::from_str(fixture_str).expect("fixture must parse");
        let input_val = &fixture["input_value"];
        let compact = serde_json::to_string(input_val).unwrap();
        assert_eq!(compact, fixture["compact_bytes"].as_str().unwrap());
        let pretty = serde_json::to_string_pretty(input_val).unwrap();
        assert_eq!(pretty, fixture["pretty_bytes"].as_str().unwrap());
    }

    #[test]
    fn test_serialization_corpus_floating_exponent_formatting() {
        let fixture_str = include_str!(
            "../../../test/rust-host/vectors/serialization/floating-exponent-formatting.json"
        );
        let fixture: serde_json::Value =
            serde_json::from_str(fixture_str).expect("fixture must parse");
        let input_val = &fixture["input_value"];
        let compact = serde_json::to_string(input_val).unwrap();
        assert_eq!(compact, fixture["compact_bytes"].as_str().unwrap());
        let pretty = serde_json::to_string_pretty(input_val).unwrap();
        assert_eq!(pretty, fixture["pretty_bytes"].as_str().unwrap());
    }

    #[test]
    fn test_serialization_corpus_unicode_control_characters() {
        let fixture_str = include_str!(
            "../../../test/rust-host/vectors/serialization/unicode-control-characters.json"
        );
        let fixture: serde_json::Value =
            serde_json::from_str(fixture_str).expect("fixture must parse");
        let input_val = &fixture["input_value"];
        let compact = serde_json::to_string(input_val).unwrap();
        assert_eq!(compact, fixture["compact_bytes"].as_str().unwrap());
        let pretty = serde_json::to_string_pretty(input_val).unwrap();
        assert_eq!(pretty, fixture["pretty_bytes"].as_str().unwrap());
    }

    #[test]
    fn test_serialization_corpus_nested_arrays_maps() {
        let fixture_str =
            include_str!("../../../test/rust-host/vectors/serialization/nested-arrays-maps.json");
        let fixture: serde_json::Value =
            serde_json::from_str(fixture_str).expect("fixture must parse");
        let input_val = &fixture["input_value"];
        let compact = serde_json::to_string(input_val).unwrap();
        assert_eq!(compact, fixture["compact_bytes"].as_str().unwrap());
        let pretty = serde_json::to_string_pretty(input_val).unwrap();
        assert_eq!(pretty, fixture["pretty_bytes"].as_str().unwrap());
    }

    #[test]
    fn test_serialization_corpus_null_booleans() {
        let fixture_str =
            include_str!("../../../test/rust-host/vectors/serialization/null-booleans.json");
        let fixture: serde_json::Value =
            serde_json::from_str(fixture_str).expect("fixture must parse");
        let input_val = &fixture["input_value"];
        let compact = serde_json::to_string(input_val).unwrap();
        assert_eq!(compact, fixture["compact_bytes"].as_str().unwrap());
        let pretty = serde_json::to_string_pretty(input_val).unwrap();
        assert_eq!(pretty, fixture["pretty_bytes"].as_str().unwrap());
    }

    fn refused(category: &'static str) -> ProviderOutcome {
        ProviderOutcome::completed(
            fgos_host_runtime::ContractRef::from_static("probe.request", "1.0.0"),
            Box::new(CategorisedRefusal::new(category, "no thanks")),
        )
    }

    #[test]
    fn a_categorised_refusal_exits_with_its_category_and_names_its_text_to_the_doors() {
        for (category, code) in [("precondition", 2), ("validation", 4), ("lock-timeout", 7)] {
            let outcome = refused(category);
            assert_eq!(present_outcome(&outcome, false), code, "{category}");
            assert_eq!(
                present_outcome(&outcome, true),
                code,
                "{category} with --json"
            );
            assert_eq!(refusal_of(&outcome).unwrap().message, "no thanks");
        }
    }

    #[test]
    fn a_projection_error_exits_with_its_category_or_as_unexpected() {
        let refusal = ProjectError::Refused(CategorisedRefusal::new("validation", "bad call"));
        let ended = present_projection_error(&refusal);
        assert_eq!(ended.code, 4);
        assert_eq!(ended.failure.as_deref(), Some("bad call"));
        let plain = ProjectError::Failed("broken".into());
        let ended = present_projection_error(&plain);
        assert_eq!(ended.code, fgos_host_runtime::exit_codes::unexpected());
        assert_eq!(ended.failure.as_deref(), Some("broken"));
    }
}
