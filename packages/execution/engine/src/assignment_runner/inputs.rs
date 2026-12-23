//! What is recorded before the worker starts: the sha256 of each file already dirty in the checkout and the evaluator baseline that ties them to the run.

use std::fs;
use std::io;
use std::path::Path;

use fgos_execution::handoff::sha256_hex;
use fgos_run_supervisor::controller::proof::publish_immutable_proof;
use serde_json::{json, Map, Value};

use crate::contract::effective::compute_sha256_digest;
use crate::transport::visibility_session::iso_now;

/// The existence and sha256 of one file dirty before the launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirtySnapshot {
    pub hash: Option<String>,
    pub exists: bool,
}

/// The existence and sha256 of each file dirty before the launch, so a later change to one is seen. A file that
/// cannot be read leaves no entry.
pub fn snapshot_dirty_before_files(
    dir: &Path,
    dirty_before: &[String],
) -> Vec<(String, DirtySnapshot)> {
    dirty_before
        .iter()
        .filter_map(|rel| {
            let full = dir.join(rel);
            let snapshot = if full.exists() {
                DirtySnapshot {
                    hash: Some(sha256_hex(&fs::read(&full).ok()?)),
                    exists: true,
                }
            } else {
                DirtySnapshot {
                    hash: None,
                    exists: false,
                }
            };
            Some((rel.clone(), snapshot))
        })
        .collect()
}

/// What the evaluator baseline records of the checkout before the launch.
pub struct Baseline<'a> {
    pub run_dir: &'a Path,
    pub run_id: &'a str,
    pub assignment_id: &'a str,
    pub cwd: &'a str,
    pub git_before: Option<&'a str>,
    pub dirty_before: &'a [String],
    pub dirty_before_snapshots: &'a [(String, DirtySnapshot)],
    pub captured_at: Option<&'a str>,
}

/// The evaluator baseline body (dirty files with their hashes, HEAD) before its digest is added.
pub fn evaluator_baseline_body(baseline: &Baseline<'_>) -> Value {
    let mut snapshots = Map::new();
    for (path, snapshot) in baseline.dirty_before_snapshots {
        snapshots.insert(
            path.clone(),
            json!({ "exists": snapshot.exists, "sha256": snapshot.hash }),
        );
    }
    json!({
        "contract": "evaluator-baseline.v1",
        "runId": baseline.run_id,
        "assignmentId": baseline.assignment_id,
        "cwd": baseline.cwd,
        "gitBefore": baseline.git_before,
        "gitBeforeSource": "pre-launch",
        "dirtyBefore": baseline.dirty_before,
        "dirtyBeforeSnapshots": Value::Object(snapshots),
        "capturedAt": baseline.captured_at.map(str::to_string).unwrap_or_else(iso_now),
    })
}

/// Publish the Evaluator Baseline before launch; returns its digest. A baseline already published stands.
pub fn publish_evaluator_baseline(baseline: &Baseline<'_>) -> io::Result<String> {
    let body = evaluator_baseline_body(baseline);
    let digest = compute_sha256_digest(&body);
    let mut record = body;
    record["digest"] = json!(digest);
    publish_immutable_proof(
        &baseline
            .run_dir
            .join("controller")
            .join("evaluator-baseline.json"),
        &record,
    )?;
    Ok(digest)
}
