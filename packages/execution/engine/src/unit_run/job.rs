//! A tool's job as a seat (OS-D15). A job binding (`transport: "job"`, bound by `fgos_execution::bind`) names an argv;
//! the seat runs it through the process door in the unit's worktree, bounded by the job's `timeoutSec`, and its end
//! becomes the seat's Run Result. The unit run then judges, commits and settles the seat exactly as it does an agent
//! seat; a job takes no account lease and leaves no assignment run directory.

use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use super::verify::{run_argv, Verdict};

/// The bound a job with no `timeoutSec` runs under: the run timeout ceiling (four hours).
const JOB_TIMEOUT_CEILING_SEC: u64 = 4 * 3600;

/// Whether a binding is a tool's job.
pub fn is_job(bound: &Value) -> bool {
    bound.get("transport").and_then(Value::as_str) == Some("job") && bound.get("job").is_some()
}

/// Run the job a binding names in `worktree` and answer its Run Result: the exit code and the output's tail and
/// digest under `job`, and a classification whose failure code says why a job did not pass (`job-exit`,
/// `job-timeout`, `job-not-started`).
pub fn run_job(bound: &Value, worktree: &Path) -> Value {
    let job = &bound["job"];
    let argv: Vec<String> = job["argv"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|arg| arg.as_str().map(str::to_string))
        .collect();
    let timeout_sec = job["timeoutSec"]
        .as_u64()
        .unwrap_or(JOB_TIMEOUT_CEILING_SEC);
    let ended = run_argv(&argv, worktree, Duration::from_secs(timeout_sec));
    let failure = match ended.verdict {
        Verdict::Pass => None,
        Verdict::Findings => Some("job-exit"),
        Verdict::Infrastructure("timeout") => Some("job-timeout"),
        Verdict::Infrastructure(_) => Some("job-not-started"),
    };
    let mut classification = match failure {
        None => json!({
            "execution": { "status": "completed", "exitCode": ended.status },
            "assessment": { "verdict": "pass" },
            "confidence": { "level": "verified" },
            "policy": { "disposition": "allow" },
            "failure": null,
        }),
        Some(code) => json!({
            "execution": { "status": "failed", "exitCode": ended.status },
            "assessment": { "verdict": "not-applicable" },
            "confidence": { "level": "failed" },
            "policy": { "disposition": "allow" },
            "failure": { "family": "unknown", "code": code },
        }),
    };
    let outcome = fgos_run_result::derive_outcome(&classification);
    classification["outcome"] = json!({ "category": outcome.category, "reason": outcome.reason });
    json!({
        "runId": null,
        "classification": classification,
        "job": {
            "executor": bound["executor"],
            "invocation": bound["invocation"],
            "argv": argv,
            "exitCode": ended.status,
            "how": ended.how,
            "tail": ended.tail,
            "outputDigest": ended.output_digest,
            "durationMs": ended.duration_ms,
        },
    })
}
