//! Settlement and the post-receipt steps replay the vectors the Node modules recorded
//! (the settlement recorder, retired with the Node steps; the vectors stay): the files a settlement writes from a run directory, the
//! helpers around it, the three steps and the entry that runs them. Each scenario is a run directory built from
//! the recorded fixture files; the files Rust writes must be the bytes Node wrote, which is also what the previous
//! Node release reads back.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fgos_execution_engine::settlement::evidence::find_mutated_dirty_before_files;
use fgos_execution_engine::settlement::{
    classify_evidence_to_outcome_facts, compute_changed_files, declare_report,
    is_substantive_report_text, settle_refused_lease, settle_run_outcome, AccountsFaultSink,
    DiscoveredWorkSink, DiscoverySource, EvidenceInput, FaultRecordInput, FrictionSink, GitDoor,
    LeaseRefusal, ProviderFaultSink, RecordSink, RefusedLease, SettleInput, SettlementGit,
    SettlementPorts,
};
use fgos_execution_engine::steps::{
    cleanup_trust, finalize_home, find_worker_claim, provider_stop_of,
    resolve_worker_artifact_path, run_attempt_step, settle_attempt, terminal_stop_message,
    watch_writes_outside_workspace, AttemptHomeFinalizer, ConfinementHomes, FinalizedHome,
    HomeState, PaneScreen, StepError, StepOutcome, StepPorts,
};
use fgos_run_supervisor::controller::lease::{
    acquire_run_control, build_run_control_holder, settle_run_control, AcquireOptions,
    AcquireOutcome,
};
use serde_json::{json, Value};

// ---- fixtures ----------------------------------------------------------------------------------------------

fn contracts() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contracts/settlement")
}

fn vector(name: &str) -> Value {
    let text =
        std::fs::read_to_string(contracts().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

mod common;
use crate::common::Scratch;

impl Scratch {
    /// A directory inside this tree that keeps the whole tree alive while the child is held.
    fn into_child(self, name: &str) -> Child {
        Child {
            path: self.0.join(name),
            _tree: self,
        }
    }
}

/// A directory inside a scratch tree; the tree is removed when this goes out of scope.
struct Child {
    path: PathBuf,
    _tree: Scratch,
}

impl std::ops::Deref for Child {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.path
    }
}

impl AsRef<std::path::Path> for Child {
    fn as_ref(&self) -> &std::path::Path {
        &self.path
    }
}

fn scratch(label: &str) -> Scratch {
    common::scratch("settlement", label)
}

/// A file tree `{relative/path: string | object}`; objects are written as pretty JSON with a trailing newline.
fn lay(dir: &Path, files: &Value) {
    for (rel, body) in files.as_object().into_iter().flatten() {
        let file = dir.join(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let text = match body {
            Value::String(text) => text.clone(),
            other => format!("{}\n", serde_json::to_string_pretty(other).unwrap()),
        };
        std::fs::write(file, text).unwrap();
    }
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// A checkout with nothing in it: settlement tests hand over the dirty paths themselves.
struct NoGit;
impl SettlementGit for NoGit {
    fn head(&self, _: &Path) -> Option<String> {
        None
    }
    fn status_files(&self, _: &Path) -> Vec<String> {
        Vec::new()
    }
    fn committed_diff_files(&self, _: &Path, _: &str, _: &str) -> Vec<String> {
        Vec::new()
    }
}
struct NoFaults;
impl ProviderFaultSink for NoFaults {
    fn record(&self, _: &FaultRecordInput<'_>, _: Option<&Path>) -> Option<Value> {
        None
    }
}
/// Every record handed to the door, with the project root it was written for.
#[derive(Default)]
struct Records(std::sync::Mutex<Vec<(PathBuf, fgos_observe::record::types::Record)>>);
impl RecordSink for Records {
    fn write(
        &self,
        root: &Path,
        record: fgos_observe::record::types::Record,
    ) -> Result<(), String> {
        self.0.lock().unwrap().push((root.to_path_buf(), record));
        Ok(())
    }
}
#[derive(Default)]
struct Frictions(std::sync::Mutex<Vec<String>>);
impl FrictionSink for Frictions {
    fn record(&self, _: &Path, input: fgos_observe::friction::FrictionInput) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .push(format!("{}:{}", input.layer, input.error_class));
        Ok(())
    }
}
/// Every block handed to the port, with its source; the first title is answered as already captured.
#[derive(Default)]
struct Discoveries(std::sync::Mutex<Vec<(DiscoverySource, String)>>);
impl DiscoveredWorkSink for Discoveries {
    fn capture(
        &self,
        _: &Path,
        source: &DiscoverySource,
        block: &fgos_execution::run_result::discovered::DiscoveredBlock,
    ) -> Result<String, String> {
        let mut seen = self.0.lock().unwrap();
        seen.push((source.clone(), block.title.clone()));
        if seen.len() == 1 {
            Err("already captured".into())
        } else {
            Ok(format!("p-{}", seen.len()))
        }
    }
}
struct NoPane;
impl PaneScreen for NoPane {
    fn visible_screen(&self, _: &Path, _: &Value) -> String {
        String::new()
    }
}
struct NoHomes;
impl AttemptHomeFinalizer for NoHomes {
    fn finalize(&self, _: &Path, _: &str) -> Result<FinalizedHome, StepError> {
        Err(StepError::new("internal", "no homes in this test"))
    }
}

fn token_free(text: &str, token: &str) -> String {
    text.replace(token, "<token>")
}

const KEPT: [&str; 6] = [
    "exit.json",
    "evidence.json",
    "result.json",
    "run.json",
    "stdout.log",
    "stderr.log",
];

fn harvest(run_dir: &Path, names: &[&str], token: &str) -> BTreeMap<String, String> {
    names
        .iter()
        .filter_map(|name| {
            std::fs::read_to_string(run_dir.join(name))
                .ok()
                .map(|text| {
                    (
                        (*name).to_string(),
                        common::posix_text(&token_free(&text, token)),
                    )
                })
        })
        .collect()
}

fn expected_files(written: &Value) -> BTreeMap<String, String> {
    written
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string()))
        .collect()
}

fn acquire(run_dir: &Path) -> (u64, String) {
    let outcome = acquire_run_control(
        run_dir,
        &AcquireOptions {
            holder: build_run_control_holder("settlement-test"),
            purpose: Some("recorder".into()),
            ..AcquireOptions::default()
        },
    )
    .unwrap();
    match outcome {
        AcquireOutcome::Acquired {
            control_epoch,
            control_token,
        } => (control_epoch, control_token),
        other => panic!("run control not acquired: {other:?}"),
    }
}

// ---- pure helpers --------------------------------------------------------------------------------------------

#[test]
fn report_text_is_substantive_the_way_node_judged_it() {
    for case in vector("pure.json")["substantiveReport"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        assert_eq!(
            is_substantive_report_text(text),
            case["out"].as_bool().unwrap(),
            "{text:?}"
        );
    }
}

#[test]
fn a_receipt_reason_names_the_provider_stop_node_named() {
    for case in vector("pure.json")["providerStop"].as_array().unwrap() {
        let got = provider_stop_of(&case["receipt"], case["claimed"].as_bool().unwrap()).map(|stop| {
            json!({"adapterOutcome": stop.adapter_outcome, "cause": stop.cause, "signal": stop.signal.unwrap_or(Value::Null)})
        });
        assert_eq!(got.unwrap_or(Value::Null), case["out"], "{case}");
    }
}

#[test]
fn a_terminal_stop_reads_to_a_person_as_node_worded_it() {
    for case in vector("pure.json")["terminalStopMessage"]
        .as_array()
        .unwrap()
    {
        assert_eq!(
            terminal_stop_message(&case["receipt"], case["screen"].as_str().unwrap()),
            case["out"].as_str().unwrap(),
            "{case}"
        );
    }
}

#[test]
fn the_worker_claim_and_report_are_found_by_round_number_and_directory_order() {
    for case in vector("pure.json")["workerArtifacts"].as_array().unwrap() {
        let dir = scratch("artifacts");
        let files: Value = case["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f.as_str().unwrap().to_string(), json!("{}")))
            .collect::<serde_json::Map<_, _>>()
            .into();
        lay(&dir, &files);
        let rel = |p: PathBuf| {
            p.strip_prefix(&dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        };
        let name = &case["name"];
        assert_eq!(
            rel(resolve_worker_artifact_path(
                &dir,
                "result-",
                ".json",
                "agent-result.json"
            )),
            case["result"].as_str().unwrap(),
            "{name}"
        );
        assert_eq!(
            rel(resolve_worker_artifact_path(
                &dir,
                "report-",
                ".md",
                "agent-report.md"
            )),
            case["report"].as_str().unwrap(),
            "{name}"
        );
        let claim = find_worker_claim(&dir).map(rel);
        assert_eq!(claim.as_deref(), case["claim"].as_str(), "{name}");
    }
}

#[test]
fn changed_files_are_the_new_dirt_sorted() {
    for case in vector("pure.json")["changedFiles"].as_array().unwrap() {
        let got = compute_changed_files(
            &NoGit,
            Path::new("."),
            Some("same"),
            Some("same"),
            &strings(&case["before"]),
            &strings(&case["after"]),
        );
        assert_eq!(json!(got.changed_files), case["out"]["changedFiles"]);
        assert_eq!(
            Value::Object(got.reasons),
            case["out"]["changedFileReasons"]
        );
    }
}

#[test]
fn a_pre_launch_dirty_file_that_changed_or_went_missing_is_mutated() {
    let case = &vector("pure.json")["mutatedDirtyBefore"];
    let dir = scratch("mutated");
    lay(&dir, &case["files"]);
    let snapshots = fgos_execution_engine::settlement::evidence::snapshots_of(&case["snapshots"]);
    assert_eq!(
        json!(find_mutated_dirty_before_files(&dir, &snapshots)),
        case["out"]
    );
}

#[test]
fn a_report_is_declared_complete_only_when_the_seat_finished_on_its_own() {
    let report = [json!({"path": "r.md", "sha256": "x"})];
    let claim = json!({"status": "done"});
    assert_eq!(
        declare_report(&[], Some(&claim), false, None),
        json!({"complete": false, "incompleteReason": "no-report"})
    );
    assert_eq!(
        declare_report(&report, Some(&claim), true, None)["incompleteReason"],
        "seat-did-not-finish"
    );
    assert_eq!(
        declare_report(&report, Some(&claim), false, Some("SIGKILL"))["incompleteReason"],
        "seat-did-not-finish"
    );
    assert_eq!(
        declare_report(&report, None, false, None)["incompleteReason"],
        "seat-did-not-finish"
    );
    assert_eq!(
        declare_report(&report, Some(&claim), false, None),
        json!({"complete": true, "incompleteReason": null})
    );
}

#[test]
fn a_failed_claim_with_a_report_from_a_reviewer_is_findings_not_a_failure() {
    let assignment = json!({"role": "reviewer"});
    let claim = json!({"status": "failed"});
    let facts = classify_evidence_to_outcome_facts(&EvidenceInput {
        exit_code: Some(0),
        signal: None,
        is_timeout: false,
        agent_claim: Some(&claim),
        claim_invalid: false,
        worker_artifacts: &["run/outbox/report-1.md".to_string()],
        changed_files: &[],
        edited_sync_conflicts: &[],
        is_read_only: true,
        attribution_refusal_code: None,
        role: Some("reviewer"),
        assignment: &assignment,
        adapter_outcome: None,
    });
    assert_eq!(
        (facts.exec_status, facts.verdict),
        ("completed", "findings")
    );
}

#[test]
fn an_unclaimed_provider_stop_beats_an_inferred_pass_on_exit_zero() {
    let assignment = json!({"role": "producer", "mutation": "mutates-repo", "writes": ["src/**"]});
    let changed = vec!["src/a.rs".to_string()];
    let classify = |agent_claim| {
        classify_evidence_to_outcome_facts(&EvidenceInput {
            exit_code: Some(0),
            signal: None,
            is_timeout: false,
            agent_claim,
            claim_invalid: false,
            worker_artifacts: &[],
            changed_files: &changed,
            edited_sync_conflicts: &[],
            is_read_only: false,
            attribution_refusal_code: None,
            role: Some("producer"),
            assignment: &assignment,
            adapter_outcome: Some("provider-limit"),
        })
    };

    let facts = classify(None);
    assert_eq!(
        (facts.exec_status, facts.confidence_level, facts.verdict),
        ("failed", "failed", "not-applicable")
    );
    assert_eq!(
        facts.failure,
        Some(json!({"family": "provider", "code": "provider-limit"}))
    );
    assert_eq!(facts.policy, None);

    // Same provider-stopped input with a `done` claim keeps the pass.
    let claim = json!({"status": "done"});
    let claimed = classify(Some(&claim));
    assert_eq!(
        (
            claimed.exec_status,
            claimed.confidence_level,
            claimed.verdict
        ),
        ("completed", "verified", "pass")
    );
    assert_eq!(claimed.failure, None);
    assert_eq!(
        claimed.policy,
        Some(json!({"disposition": "allow", "code": Value::Null}))
    );
}

#[test]
fn an_unchanged_round_passes_only_on_a_runner_sync_merge_with_a_report() {
    let claim = json!({"status": "done"});
    let report = vec!["run/outbox/report-1.md".to_string()];
    let classify = |assignment: &Value, artifacts: &[String]| {
        let facts = classify_evidence_to_outcome_facts(&EvidenceInput {
            exit_code: Some(0),
            signal: None,
            is_timeout: false,
            agent_claim: Some(&claim),
            claim_invalid: false,
            worker_artifacts: artifacts,
            changed_files: &[],
            edited_sync_conflicts: &[],
            is_read_only: false,
            attribution_refusal_code: None,
            role: Some("producer"),
            assignment,
            adapter_outcome: None,
        });
        (facts.confidence_level, facts.verdict)
    };
    let merged = json!({"role": "producer", "syncMerge": "3ae9093786"});
    let plain = json!({"role": "producer"});

    assert_eq!(classify(&merged, &report), ("reported", "pass"));
    assert_eq!(classify(&merged, &[]), ("no-evidence", "inconclusive"));
    assert_eq!(classify(&plain, &report), ("no-evidence", "inconclusive"));
}

// ---- settlement ----------------------------------------------------------------------------------------------

fn run_settle(
    case: &Value,
) -> (
    Child,
    Result<(), fgos_execution_engine::settlement::SettlementError>,
    u64,
    String,
) {
    let tree = scratch("settle");
    let repo_root = PathBuf::clone(&tree);
    let run_dir = tree.into_child("run");
    std::fs::create_dir_all(&run_dir).unwrap();
    lay(&run_dir, &case["files"]);
    std::fs::write(
        run_dir.join("run.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&case["runMeta"]).unwrap()
        ),
    )
    .unwrap();
    let (epoch, token) = acquire(&run_dir);
    if case["preSettled"] == json!(true) {
        settle_run_control(&run_dir, epoch, &token, None).unwrap();
    }
    let args = &case["args"];
    let (epoch, token) = match (
        args.get("controlEpoch").and_then(Value::as_u64),
        args.get("controlToken").and_then(Value::as_str),
    ) {
        (Some(e), Some(t)) => (e, t.to_string()),
        _ => (epoch, token),
    };
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    let list = |key: &str| strings(&args[key]);
    let dirty_before = list("dirtyBefore");
    let dirty_after = list("dirtyAfter");
    let model_warnings: Vec<Value> = args
        .get("modelWarnings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let result_path: Option<Option<PathBuf>> = match args.get("agentResultPath") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(path) => Some(Some(run_dir.join(path.as_str().unwrap()))),
    };
    let error = args.get("executionError").map(|e| {
        (
            e["message"].as_str().unwrap().to_string(),
            e.get("code").and_then(Value::as_str).map(str::to_string),
        )
    });
    let ports = SettlementPorts {
        git: &NoGit,
        faults: &NoFaults,
    };
    let input = SettleInput {
        run_dir: &run_dir,
        run_meta: &case["runMeta"],
        assignment: &case["assignment"],
        control_epoch: epoch,
        control_token: &token,
        exit_code: args["exitCode"].as_i64(),
        signal: text("signal"),
        is_timeout: args["isTimeout"].as_bool().unwrap_or(false),
        duration_ms: args["durationMs"].as_i64(),
        settled_at: text("settledAt").unwrap(),
        stdout_text: text("stdoutText").unwrap_or(""),
        stderr_text: text("stderrText").unwrap_or(""),
        effective_cwd: &repo_root,
        git_before: text("gitBefore"),
        git_before_source: "pre-launch",
        git_after: text("gitAfter"),
        dirty_before: &dirty_before,
        dirty_after: Some(&dirty_after),
        dirty_before_snapshots: None,
        input_digests: args.get("inputDigests"),
        resolved_executor_id: text("resolvedExecutorId"),
        effective_policy: args.get("effectivePolicy"),
        executor_redirected: args["executorRedirected"].as_bool().unwrap_or(false),
        reasoning_effort: args.get("reasoningEffort"),
        model_warnings: &model_warnings,
        provider_capacity_selection: None,
        provider_capacity_evidence: None,
        execution_error: error.as_ref().map(|(m, c)| (m.as_str(), c.as_deref())),
        launch_command_id: text("launchCommandId"),
        adapter_outcome: text("adapterOutcome"),
        provider_stop_cause: text("providerStopCause"),
        provider_signal: args.get("providerSignal"),
        agent_result_path: result_path.as_ref().map(|p| p.as_deref()),
        attestation: None,
        dispatch_warnings: &[],
        adapter: text("adapter").unwrap(),
        repo_root: Some(&repo_root),
        cwd: Some(&repo_root),
        provider_capacity_runtime_dir: None,
        update_run_json: Some("settled"),
    };
    let outcome = settle_run_outcome(&ports, &input).map(|_| ());
    (run_dir, outcome, epoch, token)
}

#[test]
fn every_settlement_scenario_writes_the_files_node_wrote() {
    let vectors = vector("settle.json");
    for case in vectors["settle"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (run_dir, outcome, _, token) = run_settle(case);
        let mut names: Vec<&str> = KEPT.to_vec();
        if case["written"].get("result.superseded.json").is_some() {
            names.push("result.superseded.json");
        }
        match case["outcome"].get("error") {
            Some(error) => {
                let got = outcome.expect_err(name);
                assert_eq!(got.code, error["code"].as_str().unwrap(), "{name}");
                assert_eq!(got.message, error["message"].as_str().unwrap(), "{name}");
            }
            None => assert!(outcome.is_ok(), "{name}: {outcome:?}"),
        }
        let written = harvest(
            &run_dir,
            &names,
            if name == "superseded-controller" {
                "stale-token"
            } else {
                &token
            },
        );
        let expected = expected_files(&case["written"]);
        for (file, want) in &expected {
            assert_eq!(written.get(file), Some(want), "{name}: {file}");
        }
        assert_eq!(
            written.keys().collect::<Vec<_>>(),
            expected.keys().collect::<Vec<_>>(),
            "{name}: files written"
        );
    }
}

#[test]
fn a_run_of_no_work_item_settles_a_result_with_no_work_id() {
    let mut case = vector("settle.json")["settle"][0].clone();
    case["runMeta"].as_object_mut().unwrap().remove("workId");
    case["assignment"].as_object_mut().unwrap().remove("workId");
    let (run_dir, outcome, _, _) = run_settle(&case);
    assert!(outcome.is_ok(), "{outcome:?}");
    let result: Value =
        serde_json::from_str(&std::fs::read_to_string(run_dir.join("result.json")).unwrap())
            .unwrap();
    assert!(result.get("runId").is_some());
    assert!(result.get("workId").is_none(), "{result}");
}

#[test]
fn settling_twice_leaves_the_first_result_standing() {
    let case = &vector("settle.json")["settle"][0];
    let (run_dir, outcome, epoch, token) = run_settle(case);
    assert!(outcome.is_ok());
    let before = std::fs::read(run_dir.join("result.json")).unwrap();
    // The same token on a finished settlement is the retry of a crash after the commit: it never rewrites.
    let again = fgos_execution_engine::settlement::commit_run_settlement(
        &run_dir,
        "run_a_01",
        epoch,
        &token,
        &serde_json::from_slice(&before).unwrap(),
    );
    assert!(again.is_ok(), "{again:?}");
    assert_eq!(std::fs::read(run_dir.join("result.json")).unwrap(), before);
}

#[test]
fn a_refused_lease_settles_as_a_provider_failure() {
    for case in vector("settle.json")["refused"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let repo_root = scratch("refused");
        let run_dir = repo_root.join("run");
        std::fs::create_dir_all(&run_dir).unwrap();
        std::fs::write(
            run_dir.join("run.json"),
            "{\n  \"runId\": \"run_a_01\",\n  \"status\": \"running\"\n}\n",
        )
        .unwrap();
        let refusal = &case["refusal"];
        let result = settle_refused_lease(&RefusedLease {
            refusal: LeaseRefusal {
                reason: refusal["reason"].as_str().unwrap(),
                detail: refusal.get("detail").and_then(Value::as_str),
            },
            provider: "codex",
            run_dir: &run_dir,
            run_id: "run_a_01",
            repo_root: &repo_root,
            assignment: &case["assignment"],
            executor_id: "codex-cli",
            policy: &case["policy"],
        })
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            std::fs::read_to_string(run_dir.join("stderr.log")).unwrap(),
            case["stderr"].as_str().unwrap(),
            "{name}"
        );
        assert_eq!(
            std::fs::read_to_string(run_dir.join("evidence.json")).unwrap(),
            case["evidence"].as_str().unwrap(),
            "{name}"
        );
        for key in [
            "runId",
            "assignmentId",
            "workId",
            "executorId",
            "role",
            "operation",
            "runtime",
            "classification",
        ] {
            assert_eq!(
                common::posix(result.get(key).cloned().unwrap_or(Value::Null)),
                case["resultFields"][key],
                "{name}: {key}"
            );
        }
    }
}

#[test]
fn a_refused_lease_that_was_settled_by_another_path_answers_with_that_result() {
    let case = &vector("settle.json")["refused"][0];
    let repo_root = scratch("refused-twice");
    let run_dir = repo_root.join("run");
    std::fs::create_dir_all(&run_dir).unwrap();
    std::fs::write(
        run_dir.join("run.json"),
        "{\n  \"runId\": \"run_a_01\",\n  \"status\": \"running\"\n}\n",
    )
    .unwrap();
    let ask = || RefusedLease {
        refusal: LeaseRefusal {
            reason: "provider-capacity.no-account",
            detail: None,
        },
        provider: "codex",
        run_dir: &run_dir,
        run_id: "run_a_01",
        repo_root: &repo_root,
        assignment: &case["assignment"],
        executor_id: "codex-cli",
        policy: &case["policy"],
    };
    let first = settle_refused_lease(&ask()).unwrap();
    let second = settle_refused_lease(&ask()).unwrap();
    assert_eq!(first["classification"], second["classification"]);
}

// ---- steps ---------------------------------------------------------------------------------------------------

/// The workspaces a trust vector names (`/work/p`, ...) as a trust store holds them on this platform: absolute, with a
/// backslash escaped the way TOML and JSON strings both write it.
fn workspaces_native(text: &str) -> String {
    ["/work/p", "/work/q", "/work/other", "/work/z"]
        .iter()
        .fold(text.to_owned(), |text, workspace| {
            text.replace(
                workspace,
                &common::json_escaped(&common::native_abs(workspace)),
            )
        })
}

#[test]
fn cleanup_trust_takes_back_only_what_the_controller_wrote() {
    // The machine lock every trust-store edit takes lives under the state root: keep it inside scratch space.
    let state = scratch("trust-state");
    #[allow(unused_unsafe)]
    // SAFETY: no other test of this binary reads or writes FGOS_STATE_ROOT.
    unsafe {
        std::env::set_var("FGOS_STATE_ROOT", state.as_path());
    }
    for case in vector("steps.json")["cleanupTrust"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let run_dir = scratch("trust");
        let mut context = case["context"].clone();
        if let Some(object) = context.as_object_mut() {
            let store = object.remove("store").map(|store| match store {
                Value::String(text) => json!(workspaces_native(&text)),
                other => other,
            });
            if let Some(path) = object.get("projectPath").and_then(Value::as_str) {
                let native = common::native_abs(path);
                object.insert("projectPath".into(), json!(native));
            }
            let target = object
                .get("target")
                .and_then(Value::as_str)
                .map(str::to_string);
            if let Some(rel) = target.as_deref().and_then(|t| t.strip_prefix("<run>/")) {
                object.insert("target".into(), json!(run_dir.join(rel).to_string_lossy()));
                if let Some(store) = store {
                    lay(&run_dir, &json!({ rel: store }));
                }
            }
        }
        if !context.is_null() {
            lay(&run_dir, &json!({"controller/trust-context.json": context}));
        }
        let step = cleanup_trust(&run_dir).unwrap();
        let StepOutcome::Done(detail) = step else {
            panic!("{name}: retry")
        };
        assert_eq!(detail, case["result"]["detail"], "{name}");
        for (rel, after) in case["storeAfter"].as_object().unwrap() {
            assert_eq!(
                std::fs::read_to_string(run_dir.join(rel)).unwrap(),
                workspaces_native(after.as_str().unwrap()),
                "{name}: {rel}"
            );
        }
    }
}

fn attempt_fixture(case: &Value) -> (Child, Value, String) {
    let tree = scratch("attempt");
    let repo_root = PathBuf::clone(&tree);
    let run_dir = tree.into_child("attempt");
    let outbox_dir = run_dir.join("outbox");
    std::fs::create_dir_all(&run_dir).unwrap();
    lay(&outbox_dir, &case["outbox"]);
    let (epoch, token) = acquire(&run_dir);
    let mut files = serde_json::Map::new();
    let producer = json!({"assignmentId": "asgn_a", "workId": "w-1", "role": "producer", "operation": "edit", "mutation": "mutates-repo", "writes": ["src/**"]});
    files.insert("run.json".into(), case["runMeta"].clone());
    files.insert("assignment.json".into(), producer);
    let mut receipt = json!({"attemptId": "attempt-1"});
    receipt
        .as_object_mut()
        .unwrap()
        .extend(case["receipt"].as_object().unwrap().clone());
    files.insert("receipt.json".into(), receipt);
    files.insert(
        "side.json".into(),
        json!({"v": 1, "attemptId": "attempt-1", "controlEpoch": epoch, "controlToken": token}),
    );
    if case["noBaseline"] != json!(true) {
        files.insert(
            "controller/evaluator-baseline.json".into(),
            json!({"gitBefore": "aaa", "gitBeforeSource": "pre-launch", "dirtyBefore": []}),
        );
    }
    files.insert(
        "controller/settle-context.json".into(),
        json!({"repoRoot": repo_root.to_string_lossy(), "resolvedExecutorId": "claude"}),
    );
    files.insert("cap-out.log".into(), json!("captured stdout\n"));
    files.insert("cap-err.log".into(), json!(""));
    lay(&run_dir, &Value::Object(files));
    let envelope = json!({
        "v": 3, "attemptId": "attempt-1", "runDir": run_dir.to_string_lossy(), "cwd": repo_root.to_string_lossy(),
        "host": "direct", "sideFile": run_dir.join("side.json").to_string_lossy(),
        "launch": {"outboxDir": outbox_dir.to_string_lossy(), "capture": {"stdout": run_dir.join("cap-out.log").to_string_lossy(), "stderr": run_dir.join("cap-err.log").to_string_lossy()}},
        "steps": [{"stepId": "settle-attempt"}],
    });
    (run_dir, envelope, token)
}

fn step_json(result: Result<StepOutcome, StepError>) -> Value {
    match result {
        Ok(StepOutcome::Done(detail)) => json!({"result": "done", "detail": detail}),
        Ok(StepOutcome::Retry(reason)) => json!({"result": "retry", "reason": reason}),
        Err(err) => json!({"error": {"code": err.code, "message": err.message}}),
    }
}

#[test]
fn settle_attempt_settles_once_and_finds_its_receipt_on_a_second_run() {
    let friction = Frictions::default();
    let ports = StepPorts {
        records: &Records::default(),
        git: &NoGit,
        faults: &NoFaults,
        friction: &friction,
        discovered: &Discoveries::default(),
        pane: &NoPane,
        finalizer: &NoHomes,
    };
    for case in vector("steps.json")["settleAttempt"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (run_dir, envelope, token) = attempt_fixture(case);
        let first = step_json(settle_attempt(&run_dir, &envelope, &ports));
        let second = step_json(settle_attempt(&run_dir, &envelope, &ports));
        if case["first"].get("error").is_some() {
            assert_eq!(
                first["error"]["code"], case["first"]["error"]["code"],
                "{name}"
            );
            let want = case["first"]["error"]["message"].as_str().unwrap();
            let got = first["error"]["message"].as_str().unwrap();
            // The recorder's scratch path differs from this run's: compare the message up to its path.
            assert_eq!(
                got.split(" at ").next(),
                want.split(" at ").next(),
                "{name}"
            );
            assert_eq!(
                second["error"]["code"], case["second"]["error"]["code"],
                "{name}"
            );
            continue;
        }
        assert_eq!(
            token_free(&first.to_string(), &token),
            case["first"].to_string(),
            "{name}"
        );
        assert_eq!(second, case["second"], "{name}");
        let written = harvest(&run_dir, &KEPT, &token);
        for (file, want) in expected_files(&case["written"]) {
            assert_eq!(written.get(&file), Some(&want), "{name}: {file}");
        }
    }
}

/// The settle step's run-control token when the attempt's side file is gone or the control was already settled
/// in the crash window before `result.json` was published.
#[test]
fn settle_attempt_takes_its_run_control_token_from_the_side_file_else_only_from_a_dead_writer() {
    use fgos_run_supervisor::controller::lease::{control_dirs, list_generations};
    let friction = Frictions::default();
    let ports = StepPorts {
        records: &Records::default(),
        git: &NoGit,
        faults: &NoFaults,
        friction: &friction,
        discovered: &Discoveries::default(),
        pane: &NoPane,
        finalizer: &NoHomes,
    };
    let case = vector("steps.json")["settleAttempt"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "exited-with-claim")
        .unwrap()
        .clone();
    let generations = |run_dir: &Path| {
        list_generations(&control_dirs(run_dir).generations_dir)
            .unwrap()
            .len()
    };

    // Control settled, nothing published: the same token completes the publish with no new epoch.
    let (run_dir, envelope, token) = attempt_fixture(&case);
    let side: Value =
        serde_json::from_str(&std::fs::read_to_string(run_dir.join("side.json")).unwrap()).unwrap();
    let epoch = side["controlEpoch"].as_u64().unwrap();
    settle_run_control(&run_dir, epoch, &token, None).unwrap();
    assert!(!run_dir.join("result.json").exists());
    let before = generations(&run_dir);
    let done = step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(done["result"], "done", "{done}");
    assert!(run_dir.join("result.json").exists());
    assert_eq!(generations(&run_dir), before);

    // Side file gone while the control's writer lives: retry, nothing published.
    let (run_dir, envelope, _) = attempt_fixture(&case);
    std::fs::remove_file(run_dir.join("side.json")).unwrap();
    let waiting = step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(
        waiting,
        json!({"result": "retry", "reason": "run-control-held"})
    );
    assert!(!run_dir.join("result.json").exists());

    // Side file gone and the writer dead: the step takes a new epoch and settles.
    let (run_dir, envelope, _) = attempt_fixture(&case);
    std::fs::remove_file(run_dir.join("side.json")).unwrap();
    let mut gone = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--list")
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let dead_pid = gone.id();
    gone.wait().unwrap();
    let dir = control_dirs(&run_dir).generations_dir;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let file = entry.unwrap().path();
        let mut record: Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        if record.get("holder").is_some_and(Value::is_object) {
            record["holder"]["pid"] = json!(dead_pid);
            std::fs::write(&file, record.to_string()).unwrap();
        }
    }
    let taken = step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(taken["result"], "done", "{taken}");
    assert!(run_dir.join("result.json").exists());
}

#[test]
fn a_worker_friction_is_recorded_after_the_outcome_and_never_moves_it() {
    let friction = Frictions::default();
    let ports = StepPorts {
        records: &Records::default(),
        git: &NoGit,
        faults: &NoFaults,
        friction: &friction,
        discovered: &Discoveries::default(),
        pane: &NoPane,
        finalizer: &NoHomes,
    };
    let claim = json!({"contract": {"id": "agent-result-claim", "version": 2}, "status": "done", "summary": "s",
        "frictions": [{"kind": "awkward", "layer": "cli", "errorClass": "slow-start", "detail": "d"}, {"layer": "-bad", "errorClass": "x"}, {"layer": "cli", "errorClass": "Not-Lower"}]});
    let case = json!({"receipt": {"outcome": "exited", "outboxResult": "result-1.json", "gateExit": {"exitCode": 0, "exitedAt": "2026-11-19T00:00:00.000Z"}},
        "outbox": {"result-1.json": claim}, "runMeta": {"runId": "run_a_01", "assignmentId": "asgn_a", "workId": "w-1", "executorId": "claude", "status": "running"}});
    let (run_dir, envelope, _) = attempt_fixture(&case);
    let first = step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(first["detail"]["settled"], "now");
    assert_eq!(
        *friction.0.lock().unwrap(),
        vec!["cli:slow-start".to_string()]
    );
}

/// RUL45: the settle step hands each `fgos-discovered` block of the run's output to the port once, after the outcome
/// is written, deduped by title, with the run's work id as its source; a skip or a malformed block never moves the
/// outcome. No other test drives the discovered-work channel through settlement.
#[test]
fn discovered_blocks_go_to_the_port_once_after_the_outcome_and_never_move_it() {
    let discoveries = Discoveries::default();
    let friction = Frictions::default();
    let ports = StepPorts {
        records: &Records::default(),
        git: &NoGit,
        faults: &NoFaults,
        friction: &friction,
        discovered: &discoveries,
        pane: &NoPane,
        finalizer: &NoHomes,
    };
    let claim = json!({"contract": {"id": "agent-result-claim", "version": 2}, "status": "done", "summary": "s"});
    let case = json!({"receipt": {"outcome": "exited", "outboxResult": "result-1.json", "gateExit": {"exitCode": 0, "exitedAt": "2026-11-19T00:00:00.000Z"}},
        "outbox": {"result-1.json": claim}, "runMeta": {"runId": "run_d_01", "assignmentId": "asgn_d", "workId": "w-1", "executorId": "claude", "status": "running"}});
    let (run_dir, envelope, _) = attempt_fixture(&case);
    let fence = "```fgos-discovered";
    std::fs::write(
        run_dir.join("cap-out.log"),
        format!("done\n{fence}\n{{\"title\": \"Fix the cache\"}}\n```\n{fence}\nnot json\n```\n{fence}\n{{\"title\": \"fix  the CACHE\"}}\n```\n{fence}\n{{\"title\": \"Add a probe\"}}\n```\n"),
    )
    .unwrap();
    let first = step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(first["detail"]["settled"], "now");
    let seen = discoveries.0.lock().unwrap().clone();
    let titles: Vec<&str> = seen.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(titles, ["Fix the cache", "Add a probe"]);
    assert_eq!(seen[0].0.work_id.as_deref(), Some("w-1"));
    assert_eq!(seen[0].0.run_id, "run_d_01");
    assert!(run_dir.join("result.json").exists());
    // A second settle finds the receipt and captures nothing again.
    step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(discoveries.0.lock().unwrap().len(), 2);
}

#[test]
fn the_entry_answers_one_line_and_the_exit_code_the_host_route_expects() {
    let friction = Frictions::default();
    let ports = StepPorts {
        records: &Records::default(),
        git: &NoGit,
        faults: &NoFaults,
        friction: &friction,
        discovered: &Discoveries::default(),
        pane: &NoPane,
        finalizer: &NoHomes,
    };
    let entry = &vector("steps.json")["entry"];
    for case in entry.as_array().unwrap() {
        let run_dir = scratch("entry");
        if case.get("noEnvelope").is_none() {
            lay(
                &run_dir,
                &json!({"envelope.json": {"v": 3, "attemptId": "a", "steps": [{"stepId": "cleanup-trust"}]}}),
            );
        }
        let env: BTreeMap<String, String> = case
            .get("env")
            .and_then(Value::as_object)
            .map(|o| {
                o.iter()
                    .map(|(k, v)| (k.clone(), common::native_abs(v.as_str().unwrap())))
                    .collect()
            })
            .unwrap_or_else(|| {
                [
                    ("FGOS_STATE_ROOT".to_string(), common::native_abs("/s")),
                    ("HOME".to_string(), common::native_abs("/h")),
                ]
                .into()
            });
        // Windows names the home through USERPROFILE.
        let mut env = env;
        if cfg!(windows) {
            if let Some(home) = env.get("HOME").cloned() {
                env.insert("USERPROFILE".to_string(), home);
            }
        }
        let run = run_attempt_step(case["stepId"].as_str().unwrap(), &run_dir, &env, &ports);
        assert_eq!(
            i64::from(run.exit),
            case["exit"].as_i64().unwrap(),
            "{case}"
        );
        assert_eq!(run.line, case["line"], "{case}");
    }
}

#[test]
fn a_stray_write_is_a_path_outside_the_workspace_that_became_dirty_during_the_round() {
    struct Dirty(std::sync::Mutex<Vec<String>>);
    impl SettlementGit for Dirty {
        fn head(&self, _: &Path) -> Option<String> {
            None
        }
        fn status_files(&self, _: &Path) -> Vec<String> {
            self.0.lock().unwrap().clone()
        }
        fn committed_diff_files(&self, _: &Path, _: &str, _: &str) -> Vec<String> {
            Vec::new()
        }
    }
    let repo = Path::new("/repo");
    let git = Dirty(std::sync::Mutex::new(vec![
        "old.txt".into(),
        "work/inside.txt".into(),
    ]));
    let watch = watch_writes_outside_workspace(&git, repo, Path::new("/repo/work"), None);
    assert!(watch.watching());
    assert_eq!(watch.before(), ["old.txt".to_string()]);
    git.0
        .lock()
        .unwrap()
        .extend(["new.txt".to_string(), "work/also-inside.txt".to_string()]);
    assert_eq!(watch.stray_paths(), vec!["new.txt".to_string()]);
    // A worker given the repo root itself has no outside to write to.
    let root_watch = watch_writes_outside_workspace(&git, repo, repo, None);
    assert!(!root_watch.watching());
    assert!(root_watch.stray_paths().is_empty());
}

#[test]
fn the_git_door_reads_nothing_from_a_directory_that_is_no_repository() {
    let state = scratch("state");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let dir = scratch("not-a-repo");
    let door = GitDoor::new(&state).expect("git door opens on a state root");
    assert_eq!(door.head(&dir), None);
    assert!(door.status_files(&dir).is_empty());
    assert!(door.committed_diff_files(&dir, "a", "b").is_empty());
}

#[test]
fn a_dead_login_quarantines_the_account_that_ran_the_attempt_and_the_evidence_says_so() {
    let root = scratch("capacity");
    let (runtime, locks) = (root.join("runtime"), root.join("locks"));
    let run_dir = root.join("run");
    std::fs::create_dir_all(&run_dir).unwrap();
    let run_meta = json!({"runId": "run_a_01", "assignmentId": "asgn_a", "workId": "w-1", "status": "running"});
    std::fs::write(
        run_dir.join("run.json"),
        serde_json::to_string_pretty(&run_meta).unwrap(),
    )
    .unwrap();
    let (epoch, token) = acquire(&run_dir);
    let selection = json!({"status": "selected", "provider": "codex", "accountId": "acct1"});
    let evidence = json!({"contract": "provider-capacity-selection", "reasonCodes": ["selected"]});
    let signal = json!({"status": 401});
    let assignment = json!({"assignmentId": "asgn_a", "role": "producer", "operation": "edit", "mutation": "mutates-repo"});
    let faults = AccountsFaultSink::new(&locks);
    let ports = SettlementPorts {
        git: &NoGit,
        faults: &faults,
    };
    let input = SettleInput {
        run_dir: &run_dir,
        run_meta: &run_meta,
        assignment: &assignment,
        control_epoch: epoch,
        control_token: &token,
        exit_code: Some(1),
        signal: None,
        is_timeout: false,
        duration_ms: None,
        settled_at: "2026-11-19T00:00:00.000Z",
        stdout_text: "",
        stderr_text: "",
        effective_cwd: &root,
        git_before: None,
        git_before_source: "pre-launch",
        git_after: None,
        dirty_before: &[],
        dirty_after: Some(&[]),
        dirty_before_snapshots: None,
        input_digests: None,
        resolved_executor_id: None,
        effective_policy: None,
        executor_redirected: false,
        reasoning_effort: None,
        model_warnings: &[],
        provider_capacity_selection: Some(&selection),
        provider_capacity_evidence: Some(&evidence),
        execution_error: None,
        launch_command_id: None,
        adapter_outcome: Some("provider-limit"),
        provider_stop_cause: Some("credential"),
        provider_signal: Some(&signal),
        agent_result_path: None,
        attestation: None,
        dispatch_warnings: &[],
        adapter: "cli-spawn",
        repo_root: Some(&root),
        cwd: Some(&root),
        provider_capacity_runtime_dir: Some(&runtime),
        update_run_json: None,
    };
    settle_run_outcome(&ports, &input).unwrap();

    let evidence_json: Value =
        serde_json::from_str(&std::fs::read_to_string(run_dir.join("evidence.json")).unwrap())
            .unwrap();
    let recorded = &evidence_json["providerCapacity"];
    assert_eq!(
        (
            recorded["action"].as_str(),
            recorded["reasonCode"].as_str(),
            recorded["quarantineKind"].as_str()
        ),
        (Some("quarantine"), Some("auth-token"), Some("manual-clear"))
    );
    assert_eq!(recorded["quarantine"]["kind"], "manual-clear");
    let selection_file: Value = serde_json::from_str(
        &std::fs::read_to_string(run_dir.join("provider-capacity-selection.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        selection_file["reasonCodes"],
        json!(["selected", "auth-token"])
    );
    let state: Value =
        serde_json::from_str(&std::fs::read_to_string(runtime.join("state.json")).unwrap())
            .unwrap();
    assert_eq!(
        state["providers"]["codex"]["accounts"]["acct1"]["quarantine"]["kind"],
        "manual-clear"
    );
}

/// Settle a producer with `writes: ["src/**"]` over a checkout where `src/a.rs` and `docs/b.md` were dirty before
/// launch; returns `(evidence.json, result.json)`.
fn settle_over_pre_existing_dirt(
    passing: bool,
    record_snapshots: bool,
    delete_in_scope: bool,
) -> (Value, Value) {
    let state = if delete_in_scope {
        InScope::Deleted
    } else {
        InScope::Edited
    };
    settle_dirt(passing, Snapshots::of(record_snapshots), state, "done")
}

/// What became of the inherited file inside `writes` by settle time.
#[derive(Clone, Copy, PartialEq)]
enum InScope {
    Edited,
    Deleted,
    /// Deleted, and listed as a conflict of the merge the run left open.
    DeletedConflict,
    /// Replaced by a symbolic link.
    #[cfg_attr(not(unix), allow(dead_code))]
    Link,
}

/// What the baseline kept of the files dirty before launch.
#[derive(Clone, Copy)]
enum Snapshots {
    Recorded,
    /// A map with no entry for any dirty file.
    Empty,
    /// Only a second in-scope file, `src/c.rs`, is recorded (and dirty); `src/a.rs` was never recorded.
    OnlySecondFile,
    /// No `dirtyBeforeSnapshots` at all.
    Missing,
}

impl Snapshots {
    fn of(recorded: bool) -> Self {
        if recorded {
            Snapshots::Recorded
        } else {
            Snapshots::Empty
        }
    }
}

fn settle_dirt(
    passing: bool,
    snapshot_state: Snapshots,
    in_scope: InScope,
    claim_status: &str,
) -> (Value, Value) {
    settle_dirt_with_claim(passing, snapshot_state, in_scope, claim_status, None)
}

/// `claim_text`, when given, is written as the claim bytes exactly as they are.
fn settle_dirt_with_claim(
    passing: bool,
    snapshot_state: Snapshots,
    in_scope: InScope,
    claim_status: &str,
    claim_text: Option<&str>,
) -> (Value, Value) {
    settle_dirt_with_own_writes(
        passing,
        snapshot_state,
        in_scope,
        claim_status,
        claim_text,
        &[],
    )
}

/// As `settle_dirt_with_claim`; `own_writes` are files the round wrote itself, so they are dirty after the run and
/// not before it.
fn settle_dirt_with_own_writes(
    passing: bool,
    snapshot_state: Snapshots,
    in_scope: InScope,
    claim_status: &str,
    claim_text: Option<&str>,
    own_writes: &[&str],
) -> (Value, Value) {
    let root = scratch("pre-existing-dirt");
    let run_dir = root.join("run");
    std::fs::create_dir_all(run_dir.join("outbox")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/b.md"), "left alone").unwrap();
    let run_meta = json!({"runId": "run_a_01", "assignmentId": "asgn_a", "workId": "w-1", "status": "running"});
    std::fs::write(
        run_dir.join("run.json"),
        serde_json::to_string_pretty(&run_meta).unwrap(),
    )
    .unwrap();
    std::fs::write(
        run_dir.join("outbox/report-1.md"),
        "# Report\n\nDid the work and verified it.\n",
    )
    .unwrap();
    let mut claim = json!({"contract": {"id": "agent-result-claim", "version": 2}, "status": claim_status,
        "summary": "did it", "evidenceRefs": ["report-1.md"]});
    if claim_status == "blocked" {
        claim["blocker"] = json!("needs a decision");
    }
    std::fs::write(
        run_dir.join("outbox/result-1.json"),
        claim_text.map_or_else(|| serde_json::to_string(&claim).unwrap(), str::to_string),
    )
    .unwrap();
    let before_hash = fgos_execution::handoff::sha256_hex(b"inherited");
    let mut snapshots: BTreeMap<String, (bool, Option<String>)> = BTreeMap::new();
    if matches!(snapshot_state, Snapshots::Recorded) {
        snapshots.insert("src/a.rs".into(), (true, Some(before_hash.clone())));
        snapshots.insert("docs/b.md".into(), (true, Some("b".into())));
    }
    let mut dirty = vec!["src/a.rs".to_string(), "docs/b.md".to_string()];
    if matches!(snapshot_state, Snapshots::OnlySecondFile) {
        std::fs::write(root.join("src/c.rs"), "second inherited").unwrap();
        snapshots.insert("src/c.rs".into(), (true, Some("c-before".into())));
        dirty.push("src/c.rs".into());
    }
    let mut dirty_after = dirty.clone();
    for own in own_writes {
        std::fs::write(root.join(own), "own work").unwrap();
        dirty_after.push((*own).to_string());
    }
    match in_scope {
        InScope::Edited => {
            std::fs::write(root.join("src/a.rs"), "inherited and finished").unwrap();
        }
        InScope::Deleted | InScope::DeletedConflict => {}
        #[cfg(unix)]
        InScope::Link => std::os::unix::fs::symlink("../docs/b.md", root.join("src/a.rs")).unwrap(),
        #[cfg(not(unix))]
        InScope::Link => unreachable!("links are only made on unix"),
    }
    let (epoch, token) = acquire(&run_dir);
    let mut assignment = json!({"assignmentId": "asgn_a", "role": "producer", "operation": "edit",
        "mutation": "mutates-repo", "writes": ["src/**"]});
    if in_scope == InScope::DeletedConflict {
        assignment["syncConflicts"] = json!(["src/a.rs"]);
    }
    let result_path = run_dir.join("outbox/result-1.json");
    let ports = SettlementPorts {
        git: &NoGit,
        faults: &NoFaults,
    };
    let input = SettleInput {
        run_dir: &run_dir,
        run_meta: &run_meta,
        assignment: &assignment,
        control_epoch: epoch,
        control_token: &token,
        exit_code: Some(if passing { 0 } else { 1 }),
        signal: None,
        is_timeout: false,
        duration_ms: None,
        settled_at: "2026-11-19T00:00:00.000Z",
        stdout_text: "",
        stderr_text: "",
        effective_cwd: &root,
        git_before: None,
        git_before_source: "pre-launch",
        git_after: None,
        dirty_before: &dirty,
        dirty_after: Some(&dirty_after),
        dirty_before_snapshots: (!matches!(snapshot_state, Snapshots::Missing))
            .then_some(&snapshots),
        input_digests: None,
        resolved_executor_id: None,
        effective_policy: None,
        executor_redirected: false,
        reasoning_effort: None,
        model_warnings: &[],
        provider_capacity_selection: None,
        provider_capacity_evidence: None,
        execution_error: None,
        launch_command_id: None,
        adapter_outcome: None,
        provider_stop_cause: None,
        provider_signal: None,
        agent_result_path: Some(Some(result_path.as_path())),
        attestation: None,
        dispatch_warnings: &[],
        adapter: "cli-spawn",
        repo_root: Some(&root),
        cwd: Some(&root),
        provider_capacity_runtime_dir: None,
        update_run_json: None,
    };
    settle_run_outcome(&ports, &input).unwrap();
    assert!(
        result_path.exists(),
        "settlement keeps the worker's claim, rejected or not"
    );
    let read = |name: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(run_dir.join(name)).unwrap()).unwrap()
    };
    (read("evidence.json"), read("result.json"))
}

fn disposition_of(evidence: &Value, path: &str) -> Value {
    evidence["preExistingDirt"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["path"] == path)
        .unwrap()["disposition"]
        .clone()
}

#[test]
fn deleting_a_conflicted_file_of_the_runs_own_merge_settles_as_a_pass_to_commit() {
    let (evidence, result) =
        settle_dirt(true, Snapshots::Recorded, InScope::DeletedConflict, "done");
    assert_eq!(
        result["classification"]["assessment"]["verdict"], "pass",
        "{result:#}"
    );
    assert_eq!(
        disposition_of(&evidence, "src/a.rs"),
        json!({"kind": "commit"})
    );
}

#[test]
fn the_settled_result_keeps_the_inherited_files_settlement_judged() {
    let (evidence, result) = settle_dirt(true, Snapshots::Recorded, InScope::Edited, "done");
    assert_eq!(
        result["evidence"]["preExistingDirt"], evidence["preExistingDirt"],
        "{result:#}"
    );
    let kept = result["evidence"]["preExistingDirt"].as_array().unwrap();
    let a = kept.iter().find(|d| d["path"] == "src/a.rs").unwrap();
    assert_eq!(a["disposition"]["kind"], "commit");
    assert!(a["afterHash"].as_str().is_some_and(|h| !h.is_empty()));
}

const RAW_NEWLINE_CLAIM: &str = "{\"contract\": {\"id\": \"agent-result-claim\", \"version\": 2}, \"status\": \"done\",\n\"summary\": \"did it\nin two lines\", \"evidenceRefs\": [\"report-1.md\"]}";

#[test]
fn a_claim_with_a_raw_newline_in_a_string_is_repaired_logged_and_the_round_kept() {
    let (evidence, result) = settle_dirt_with_claim(
        true,
        Snapshots::Recorded,
        InScope::Edited,
        "done",
        Some(RAW_NEWLINE_CLAIM),
    );
    assert_eq!(result["agentClaim"]["summary"], "did it\nin two lines");
    assert_ne!(result["classification"]["policy"]["disposition"], "refuse");
    let repairs = result["evidence"]["claimRepairs"].as_array().unwrap();
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["line"], json!(2));
    assert_eq!(repairs[0]["code"], json!(10));
    assert_eq!(evidence["claimRepairs"], result["evidence"]["claimRepairs"]);
}

#[test]
fn a_truly_malformed_claim_still_refuses_the_round() {
    let (_, result) = settle_dirt_with_claim(
        true,
        Snapshots::Recorded,
        InScope::Edited,
        "done",
        Some("{\"status\": \"done\", \"summary\": "),
    );
    assert_eq!(result["agentClaim"], Value::Null, "{result:#}");
    assert_eq!(
        result["classification"]["policy"]["code"],
        "invalid-agent-result-claim"
    );
    assert!(result["evidence"].get("claimRepairs").is_none());
    let summary = result["runnerNote"]["summary"].as_str().unwrap();
    assert!(summary.ends_with("it is not valid JSON"), "{summary}");
}

// The malformed case above owns the unreadable claim; the schema rule a readable claim broke is named here.
#[test]
fn a_claim_that_fails_its_schema_names_the_broken_rule_bounded_in_the_run_result() {
    let claim = format!(
        "{{\"status\": \"{}\\n\", \"summary\": \"x\"}}",
        "z".repeat(2000)
    );
    let (_, result) = settle_dirt_with_claim(
        true,
        Snapshots::Recorded,
        InScope::Edited,
        "done",
        Some(&claim),
    );
    let summary = result["runnerNote"]["summary"].as_str().unwrap();
    assert!(summary.contains("status must be one of"), "{summary}");
    assert!(summary.len() < 400 && !summary.contains('\n'), "{summary}");
}

#[test]
fn a_blocked_claim_settles_blocked_even_when_in_scope_dirt_cannot_be_judged() {
    let (evidence, result) = settle_dirt(true, Snapshots::Empty, InScope::Edited, "blocked");
    let outcome = &result["classification"]["outcome"];
    assert_eq!(outcome["category"], "blocked", "{outcome}");
    assert_ne!(result["classification"]["policy"]["disposition"], "refuse");
    assert_eq!(disposition_of(&evidence, "src/a.rs")["kind"], "held");
}

#[test]
fn a_round_refused_by_name_leaves_no_inherited_file_marked_for_commit() {
    // `src/a.rs` cannot be judged; `src/c.rs` is judgeable but must be held, not left as `commit`.
    let (evidence, result) = settle_dirt(true, Snapshots::OnlySecondFile, InScope::Edited, "done");
    assert_eq!(
        result["classification"]["policy"]["code"],
        "pre-existing-dirt-unrecorded"
    );
    assert_eq!(disposition_of(&evidence, "src/c.rs")["kind"], "held");
    for d in evidence["preExistingDirt"].as_array().unwrap() {
        assert_ne!(d["disposition"]["kind"], "commit", "{d}");
    }
}

#[test]
fn a_baseline_with_no_dirty_snapshots_refuses_inherited_work_unrecorded_even_for_a_deleted_file() {
    for state in [InScope::Edited, InScope::Deleted] {
        let (evidence, result) = settle_dirt(true, Snapshots::Missing, state, "done");
        assert_eq!(
            result["classification"]["policy"]["code"],
            "pre-existing-dirt-unrecorded",
        );
        assert_eq!(
            disposition_of(&evidence, "src/a.rs")["code"],
            "pre-existing-dirt-unrecorded"
        );
        // The file outside the writes is still named: the evidence shape never turns on whether a before-state was
        // recorded, because that file is never committed either way.
        assert_eq!(
            disposition_of(&evidence, "docs/b.md")["kind"],
            "outside-writes"
        );
    }
    // A round that also wrote a file of its own did work, so the inherited in-scope file beside it cannot be left
    // out of the evidence: it is refused unrecorded, never silently excluded from the commit.
    let (evidence, result) = settle_dirt_with_own_writes(
        true,
        Snapshots::Missing,
        InScope::Edited,
        "done",
        None,
        &["src/own.rs"],
    );
    assert_eq!(result["evidence"]["changedFiles"], json!(["src/own.rs"]));
    assert_eq!(
        result["classification"]["policy"]["code"],
        "pre-existing-dirt-unrecorded",
    );
    assert_eq!(
        disposition_of(&evidence, "src/a.rs")["code"],
        "pre-existing-dirt-unrecorded"
    );
    assert_eq!(disposition_of(&evidence, "src/a.rs")["kind"], "refused");
    assert_eq!(
        disposition_of(&evidence, "docs/b.md")["kind"],
        "outside-writes"
    );
    for d in evidence["preExistingDirt"].as_array().unwrap() {
        assert_ne!(d["disposition"]["kind"], "commit", "{d}");
    }
    assert!(
        evidence["preExistingDirt"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["path"] != "src/own.rs"),
        "the file the round wrote itself is not inherited dirt: {}",
        evidence["preExistingDirt"]
    );
}

#[cfg(unix)]
#[test]
fn an_inherited_symbolic_link_inside_writes_is_refused_by_name_not_committed() {
    let (evidence, result) = settle_dirt(true, Snapshots::Recorded, InScope::Link, "done");
    assert_eq!(
        result["classification"]["policy"]["code"],
        "pre-existing-dirt-symlink"
    );
    assert_eq!(
        disposition_of(&evidence, "src/a.rs")["code"],
        "pre-existing-dirt-symlink"
    );
}

#[test]
fn a_passing_run_marks_pre_existing_dirt_inside_writes_for_commit_and_names_the_file_outside() {
    let (evidence, result) = settle_over_pre_existing_dirt(true, true, false);
    let dirt = evidence["preExistingDirt"].as_array().unwrap();
    let by_path = |p: &str| dirt.iter().find(|d| d["path"] == p).unwrap();
    assert_eq!(by_path("src/a.rs")["disposition"]["kind"], "commit");
    assert_eq!(
        by_path("src/a.rs")["beforeHash"],
        fgos_execution::handoff::sha256_hex(b"inherited")
    );
    assert_eq!(
        by_path("docs/b.md")["disposition"]["kind"],
        "outside-writes"
    );
    let policy = &result["classification"]["policy"];
    assert_eq!(policy["disposition"], "allow");
    assert_eq!(
        by_path("src/a.rs")["afterHash"],
        fgos_execution::handoff::sha256_hex(b"inherited and finished")
    );
    assert_eq!(result["classification"]["outcome"]["category"], "ok");
}

#[test]
fn a_failing_run_holds_pre_existing_dirt_and_commits_nothing() {
    let (evidence, _) = settle_over_pre_existing_dirt(false, true, false);
    let dirt = evidence["preExistingDirt"].as_array().unwrap();
    let a = dirt.iter().find(|d| d["path"] == "src/a.rs").unwrap();
    assert_eq!(a["disposition"]["kind"], "held");
}

#[test]
fn pre_existing_dirt_that_cannot_be_judged_is_refused_by_name_not_inconclusive() {
    let (_, unrecorded) = settle_over_pre_existing_dirt(true, false, false);
    assert_eq!(
        unrecorded["classification"]["policy"]["disposition"],
        "refuse"
    );
    assert_eq!(
        unrecorded["classification"]["policy"]["code"],
        "pre-existing-dirt-unrecorded"
    );
    let (_, vanished) = settle_over_pre_existing_dirt(true, true, true);
    assert_eq!(
        vanished["classification"]["policy"]["code"],
        "pre-existing-dirt-vanished"
    );
}

fn git(path: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(path)
        .args([
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn the_git_door_reads_head_dirt_and_the_committed_diff_of_a_real_checkout() {
    let state = scratch("state-real");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let repo_guard = scratch("repo");
    let repo = std::fs::canonicalize(&*repo_guard).unwrap();
    git(&repo, &["init", "-q", "--initial-branch=trunk"]);
    std::fs::write(repo.join("a.txt"), "one\n").unwrap();
    git(&repo, &["add", "a.txt"]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    let first = git(&repo, &["rev-parse", "HEAD"]);
    let door = GitDoor::new(&state).unwrap();
    assert_eq!(door.head(&repo).as_deref(), Some(first.as_str()));
    // Untracked files one by one; the store (`.fgos`) is never a change of the run.
    std::fs::create_dir_all(repo.join("sub")).unwrap();
    std::fs::write(repo.join("sub").join("b.txt"), "b\n").unwrap();
    std::fs::create_dir_all(repo.join(".fgos")).unwrap();
    std::fs::write(repo.join(".fgos").join("x"), "x\n").unwrap();
    assert_eq!(door.status_files(&repo), vec!["sub/b.txt".to_string()]);
    std::fs::write(repo.join("a.txt"), "two\n").unwrap();
    git(&repo, &["add", "a.txt"]);
    git(&repo, &["commit", "-q", "-m", "second"]);
    let second = git(&repo, &["rev-parse", "HEAD"]);
    assert_eq!(
        door.committed_diff_files(&repo, &first, &second),
        vec!["a.txt".to_string()]
    );
    assert!(door
        .committed_diff_files(&repo, &first, "no-such-ref")
        .is_empty());
    let changed = compute_changed_files(
        &door,
        &repo,
        Some(&first),
        Some(&second),
        &[],
        &["sub/b.txt".to_string()],
    );
    assert_eq!(
        changed.changed_files,
        vec!["a.txt".to_string(), "sub/b.txt".to_string()]
    );
}

struct Homes(Result<HomeState, &'static str>);
impl AttemptHomeFinalizer for Homes {
    fn finalize(&self, _: &Path, attempt_id: &str) -> Result<FinalizedHome, StepError> {
        assert_eq!(attempt_id, "attempt-1");
        let state = self
            .0
            .map_err(|code| StepError::new(code, "home of another attempt"))?;
        Ok(FinalizedHome {
            state,
            homes: 1,
            transcript_path: Some("protected/session".into()),
            home_layout: vec![json!({"name": ".codex"})],
            warnings: vec![],
        })
    }
}

#[test]
fn finalize_home_retries_a_kept_home_and_removes_the_side_file_only_once_the_home_is_done() {
    // The step's own decisions over what the Confinement Authority reports; the authority is a port here.
    let cases: [(&str, Result<HomeState, &str>, Value, bool); 4] = [
        (
            "kept",
            Ok(HomeState::CredentialHomeKept),
            json!({"result": "retry", "reason": "credential-home-kept"}),
            true,
        ),
        (
            "cleaned",
            Ok(HomeState::Cleaned),
            json!({"result": "done", "detail": {"homes": 1, "transcriptPath": "protected/session", "homeLayout": [{"name": ".codex"}], "warnings": []}}),
            false,
        ),
        (
            "held",
            Ok(HomeState::CredentialHomeHeld),
            json!({"result": "done", "detail": {"homes": 1, "transcriptPath": "protected/session", "homeLayout": [{"name": ".codex"}], "warnings": [], "outcome": "credential-home-held"}}),
            false,
        ),
        (
            "marker-mismatch",
            Err("home-marker-mismatch"),
            json!({"error": {"code": "home-marker-mismatch", "message": "home of another attempt"}}),
            true,
        ),
    ];
    for (name, state, want, side_stays) in cases {
        let run_dir = scratch("finalize-home");
        let side = run_dir.join("side.json");
        std::fs::write(&side, "{}").unwrap();
        let envelope = json!({"runDir": *run_dir, "attemptId": "attempt-1", "sideFile": side});
        let first = step_json(finalize_home(&envelope, &Homes(state), &Records::default()));
        assert_eq!(first, want, "{name}");
        assert_eq!(side.exists(), side_stays, "{name}: side file");
        // Run again after a crash: a removed side file is no error.
        let again = step_json(finalize_home(&envelope, &Homes(state), &Records::default()));
        assert_eq!(again, want, "{name}: second run");
    }
    let refused = finalize_home(
        &json!({"attemptId": "attempt-1"}),
        &Homes(Ok(HomeState::Cleaned)),
        &Records::default(),
    );
    assert_eq!(refused.unwrap_err().code, "envelope-invalid");
}

/// A real attempt home on disk: a pi login renewed inside it, an ownership marker of the attempt, the finalization
/// descriptor that names where the login goes back to, and the side file of the attempt.
struct RealHome {
    /// Holds the whole tree; it is removed when the home goes out of scope.
    _tree: Scratch,
    run_dir: PathBuf,
    home: PathBuf,
    side: PathBuf,
    pending: PathBuf,
}

fn real_home(label: &str, marker_attempt: &str) -> RealHome {
    use fgos_execution_engine::confinement::cleanup::write_ownership_marker_v2;
    let tree = scratch(label);
    let root = std::fs::canonicalize(&*tree).unwrap();
    let (run_dir, source, runtime) = (root.join("run"), root.join("source"), root.join("runtime"));
    let home = root.join("tmp").join("d1").join("h1");
    for dir in [&run_dir, &source, &home] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as f64;
    let login = |refresh: &str, expires: f64| {
        json!({ "openai-codex": { "type": "oauth", "access": "a", "refresh": refresh, "expires": expires } })
            .to_string()
    };
    std::fs::write(source.join("auth.json"), login("old", now + 3_600_000.0)).unwrap();
    std::fs::write(
        home.join("auth.json"),
        login("renewed", now + 8.0 * 3_600_000.0),
    )
    .unwrap();
    std::fs::create_dir_all(home.join("sessions")).unwrap();
    std::fs::write(home.join("sessions").join("s1.jsonl"), "{\"turn\":1}\n").unwrap();
    write_ownership_marker_v2(
        &home,
        Some(marker_attempt),
        Some(run_dir.to_str().unwrap()),
        Some("d1"),
        "private-home",
    )
    .unwrap();
    let target = json!({ "provider": "openai-codex", "accountId": "acct", "kind": "home-files", "home": source, "layout": "pi-auth-json", "runtimeDir": runtime });
    let descriptor = json!({ "contract": "confinement-finalization.v1", "cleanupState": "pending", "resources": [
        { "resourceId": "private-home", "pathRef": home, "sessionDir": "sessions", "credentialWriteBack": target }
    ] });
    let dir = run_dir.join("protected").join("confinement-finalization");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("attempt-1.json"), descriptor.to_string()).unwrap();
    let side = run_dir.join("side.json");
    std::fs::write(&side, "{}").unwrap();
    let pending = runtime.join("account-locks/openai-codex/acct/pending");
    RealHome {
        _tree: tree,
        run_dir,
        home,
        side,
        pending,
    }
}

#[test]
fn finalize_home_stages_a_renewed_login_keeps_the_session_and_removes_a_real_attempt_home() {
    use fgos_execution_engine::confinement::request::StageRenewedLogin;
    use fgos_execution_engine::credentials::{NoLocks, NoSqlite};
    let stage = StageRenewedLogin {
        sqlite: &NoSqlite,
        locks: &NoLocks,
    };
    let homes = ConfinementHomes { stage: &stage };
    let envelope =
        |h: &RealHome| json!({ "runDir": h.run_dir, "attemptId": "attempt-1", "sideFile": h.side });

    // The renewed login goes back beside the account's store, the session is kept, the home and side file go.
    let h = real_home("real-home-staged", "attempt-1");
    let done = step_json(finalize_home(&envelope(&h), &homes, &Records::default()));
    assert_eq!(done["result"], "done", "{done}");
    assert_eq!(done["detail"]["homes"], 1);
    assert_eq!(done["detail"]["transcriptPath"], "protected/session");
    assert!(!h.home.exists() && !h.side.exists());
    assert!(h.run_dir.join("protected/session/s1.jsonl").exists());
    let staged: Vec<PathBuf> = std::fs::read_dir(&h.pending)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(staged.len(), 1);
    assert!(std::fs::read_to_string(staged[0].join("auth.json"))
        .unwrap()
        .contains("renewed"));
    let descriptor: Value = serde_json::from_str(
        &std::fs::read_to_string(
            h.run_dir
                .join("protected/confinement-finalization/attempt-1.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(descriptor["cleanupState"], "cleaned");
    // Run again after a crash: nothing left to finalize, still done.
    assert_eq!(
        step_json(finalize_home(&envelope(&h), &homes, &Records::default()))["result"],
        "done"
    );

    // Staging fails where no copy is safe yet: the home and side file stay and the step asks to be run again.
    let h = real_home("real-home-kept", "attempt-1");
    std::fs::create_dir_all(h.pending.parent().unwrap()).unwrap();
    std::fs::write(&h.pending, "not a directory").unwrap();
    let kept = step_json(finalize_home(&envelope(&h), &homes, &Records::default()));
    assert_eq!(
        kept,
        json!({"result": "retry", "reason": "credential-home-kept"})
    );
    assert!(h.home.join("auth.json").exists() && h.side.exists());
    let record: Value = serde_json::from_str(
        &std::fs::read_to_string(h.home.parent().unwrap().join("attempt-home.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(record["credentialKept"]["attempts"], 1);

    // A home of another attempt is refused before anything is removed.
    let h = real_home("real-home-other", "attempt-2");
    let refused = step_json(finalize_home(&envelope(&h), &homes, &Records::default()));
    assert_eq!(refused["error"]["code"], "internal");
    assert!(refused["error"]["message"]
        .as_str()
        .unwrap()
        .starts_with("home-marker-mismatch: "));
    assert!(h.home.join("auth.json").exists() && h.side.exists());
}

#[test]
fn an_output_limit_stop_settles_with_the_limit_named_as_its_cause() {
    let friction = Frictions::default();
    let ports = StepPorts {
        records: &Records::default(),
        git: &NoGit,
        faults: &NoFaults,
        friction: &friction,
        discovered: &Discoveries::default(),
        pane: &NoPane,
        finalizer: &NoHomes,
    };
    let case = json!({"receipt": {"outcome": "output-limit", "reason": "stop-requested",
            "gateExit": {"exitCode": 143, "stoppedBy": "output-limit", "cause": "output-limit", "exitedAt": "2026-11-19T00:00:00.000Z"}},
        "runMeta": {"runId": "run_a_01", "assignmentId": "asgn_a", "workId": "w-1", "executorId": "deepseek", "status": "running"}});
    let (run_dir, envelope, _) = attempt_fixture(&case);
    let settled = step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(settled["result"], "done", "{settled}");
    let result: Value =
        serde_json::from_str(&std::fs::read_to_string(run_dir.join("result.json")).unwrap())
            .unwrap();
    assert_eq!(
        result.pointer("/classification/failure/cause"),
        Some(&json!("output-limit")),
        "{result}"
    );
    // The stop is a machine resource limit, not a question a person must answer: it settles as an infrastructure
    // failure that names the limit, never as a blocked outcome.
    assert_eq!(
        result.pointer("/classification/failure/family"),
        Some(&json!("resource")),
        "{result}"
    );
    assert_eq!(
        result.pointer("/classification/failure/code"),
        Some(&json!("output-limit")),
        "{result}"
    );
    assert_eq!(
        result.pointer("/classification/outcome/category"),
        Some(&json!("infra")),
        "{result}"
    );
}

/// One `fgos.doc.locate` record as a caged agent writes it: the id minted by the caller, no refs yet.
fn outbox_record(id: &str, kind: &str) -> fgos_observe::record::types::Record {
    use fgos_observe::record::types::{Basis, Origin, Record, SubjectRef, RECORD_VERSION};
    Record {
        v: RECORD_VERSION,
        id: id.to_owned(),
        kind: kind.to_owned(),
        ts: "2026-12-27T10:00:00.000Z".to_owned(),
        end_ts: None,
        subject: SubjectRef {
            kind: "session".to_owned(),
            id: "s-1".to_owned(),
        },
        refs: Vec::new(),
        attrs: BTreeMap::new(),
        measures: BTreeMap::new(),
        basis: Basis::Observed,
        origin: Origin::default(),
        redaction: None,
        detail: None,
    }
}

fn run_ref(id: &str) -> fgos_observe::record::types::SubjectRef {
    fgos_observe::record::types::SubjectRef {
        kind: "run".to_owned(),
        id: id.to_owned(),
    }
}

fn append_lines(outbox: &Path, lines: &[String]) {
    std::fs::create_dir_all(outbox).unwrap();
    let mut text = lines.join("\n");
    text.push('\n');
    std::fs::write(outbox.join("records.jsonl"), text).unwrap();
}

#[test]
fn the_outbox_records_of_a_caged_agent_reach_the_record_door_with_the_run_as_a_ref_and_a_bad_line_costs_only_itself(
) {
    use fgos_execution_engine::settlement::collect_outbox_records;
    let tree = scratch("outbox-records");
    let outbox = tree.join("outbox");
    let line = |r: &fgos_observe::record::types::Record| serde_json::to_string(r).unwrap();
    append_lines(
        &outbox,
        &[
            line(&outbox_record("r-1", "fgos.doc.locate")),
            "{not json".to_owned(),
            line(&outbox_record("r-2", "fgos.friction")),
            String::new(),
            line(&outbox_record("r-3", "fgos.doc.locate")),
            line(&outbox_record("r-5", "fgos.doc.write-check")),
        ],
    );
    let sink = Records::default();
    let written = collect_outbox_records(&sink, &tree, &outbox, &[run_ref("run-9")]);
    let got = sink.0.lock().unwrap();
    let ids: Vec<&str> = got.iter().map(|(_, r)| r.id.as_str()).collect();
    assert_eq!(
        ids,
        ["r-1", "r-3"],
        "only the locate kind (not write-check, not friction); the bad line is skipped"
    );
    assert_eq!(written, 2);
    assert!(got
        .iter()
        .all(|(root, r)| root == &*tree && r.refs == [run_ref("run-9")]));
    // The worker's line names no subject and no origin: both are the run's and the host's.
    assert!(got
        .iter()
        .all(|(_, r)| r.subject == run_ref("run-9")
            && r.origin.source == "documentation"
            && r.origin.component.as_deref() == Some("host")));
    drop(got);

    // With no run to attribute to, nothing is collected.
    assert_eq!(collect_outbox_records(&sink, &tree, &outbox, &[]), 0);

    // No file, and a file that is a link, collect nothing: the agent can write the outbox.
    let empty = scratch("outbox-none");
    assert_eq!(
        collect_outbox_records(&sink, &empty, &empty.join("outbox"), &[]),
        0
    );
    #[cfg(unix)]
    {
        let linked = scratch("outbox-link");
        let target = linked.join("elsewhere.jsonl");
        std::fs::write(
            &target,
            format!("{}\n", line(&outbox_record("r-4", "fgos.doc.locate"))),
        )
        .unwrap();
        std::fs::create_dir_all(linked.join("outbox")).unwrap();
        std::os::unix::fs::symlink(&target, linked.join("outbox/records.jsonl")).unwrap();
        assert_eq!(
            collect_outbox_records(&sink, &linked, &linked.join("outbox"), &[]),
            0
        );
    }
}

#[test]
fn outbox_lines_past_one_mebibyte_are_counted_into_one_last_record_so_the_number_of_calls_stays_right(
) {
    use fgos_execution_engine::settlement::{collect_outbox_records, OUTBOX_RECORDS_MAX_BYTES};
    let tree = scratch("outbox-cap");
    let outbox = tree.join("outbox");
    let mut record = outbox_record("r-0", "fgos.doc.locate");
    record.detail = Some("x".repeat(900));
    let one = serde_json::to_string(&record).unwrap().len() as u64 + 1;
    let total = OUTBOX_RECORDS_MAX_BYTES / one + 50;
    let lines: Vec<String> = (0..total)
        .map(|n| {
            let mut r = record.clone();
            r.id = format!("r-{n:05}");
            serde_json::to_string(&r).unwrap()
        })
        .collect();
    append_lines(&outbox, &lines);
    assert!(
        std::fs::metadata(outbox.join("records.jsonl"))
            .unwrap()
            .len()
            > OUTBOX_RECORDS_MAX_BYTES
    );
    let sink = Records::default();
    collect_outbox_records(&sink, &tree, &outbox, &[run_ref("run-1")]);
    let got = sink.0.lock().unwrap();
    let (last_root, stand_in) = got.last().unwrap();
    assert_eq!(last_root, &*tree);
    let counted = got.len() as u64 - 1;
    let dropped = stand_in.measures["fgos.doc.locate.dropped"]
        .as_u64()
        .unwrap();
    assert_eq!(
        counted + dropped,
        total,
        "every call is a record or is counted"
    );
    assert!(
        dropped >= 1 && stand_in.id.ends_with(":dropped"),
        "{stand_in:?}"
    );
    assert!(
        counted * one <= OUTBOX_RECORDS_MAX_BYTES,
        "no more is read than the cap"
    );
}

#[test]
fn a_settled_run_collects_its_outbox_records_without_moving_its_result_and_a_head_attempt_collects_at_finalize_home(
) {
    let case = vector("steps.json")["settleAttempt"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["first"].get("error").is_none())
        .unwrap()
        .clone();
    let (run_dir, envelope, token) = attempt_fixture(&case);
    let outbox = PathBuf::from(envelope["launch"]["outboxDir"].as_str().unwrap());
    let line = |id: &str| serde_json::to_string(&outbox_record(id, "fgos.doc.locate")).unwrap();
    append_lines(&outbox, &[line("w-1"), "garbage".to_owned(), line("w-2")]);
    let records = Records::default();
    let friction = Frictions::default();
    let ports = StepPorts {
        records: &records,
        git: &NoGit,
        faults: &NoFaults,
        friction: &friction,
        discovered: &Discoveries::default(),
        pane: &NoPane,
        finalizer: &NoHomes,
    };
    let first = step_json(settle_attempt(&run_dir, &envelope, &ports));
    assert_eq!(
        token_free(&first.to_string(), &token),
        case["first"].to_string()
    );
    let run_id = case["runMeta"]["runId"].as_str().unwrap();
    let got = records.0.lock().unwrap().clone();
    let ids: Vec<&str> = got.iter().map(|(_, r)| r.id.as_str()).collect();
    assert_eq!(ids, ["w-1", "w-2"]);
    assert!(got.iter().all(|(_, r)| r.refs == [run_ref(run_id)]));

    // finalize-home leaves a worker's records to its settle step, and takes a head's, which has none.
    let homes = Homes(Ok(HomeState::Cleaned));
    let sweep = Records::default();
    let mut worker = envelope.clone();
    worker["runDir"] = json!(run_dir.to_string_lossy());
    finalize_home(&worker, &homes, &sweep).unwrap();
    assert!(
        sweep.0.lock().unwrap().is_empty(),
        "a worker's run collects once, at settlement"
    );
    let mut head = worker.clone();
    head["steps"] = json!([{"stepId": "finalize-home"}]);
    finalize_home(&head, &homes, &sweep).unwrap();
    let swept: Vec<String> = sweep
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|(_, r)| r.id.clone())
        .collect();
    assert_eq!(swept, ["w-1", "w-2"]);
}
