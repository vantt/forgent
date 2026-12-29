//! Run result: the writer, the readers and the attribution replay the vectors the Node modules recorded
//! (`test/golden-recorders/run-result.recorder.mjs`), and the readers replay the phase-00 corpus.

use fgos_execution::run_result::attribution::{
    classify_pre_existing_dirt, DirtDisposition, PreExistingDirt,
};
use fgos_execution::run_result::vocabulary as vocab;
use fgos_execution::run_result::{
    attribute_claim_evidence_refs, attribute_workspace_changes, claim_report_path,
    evaluate_attribution_policy, interpret_run_result, is_assessment_required, is_verdict_seat,
    legacy_confidence, legacy_status, normalize_run_result_v3, read_settled_result,
    render_agent_result_claim_instructions, run_outcome, validate_agent_result_claim_contract,
    validate_run_result_v2, validate_run_result_v3, Attribution, ClaimContext, PolicyInput,
    RunOutcome, WorkspaceObservation,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn contracts() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contracts")
}

fn vector(name: &str) -> Value {
    let text = std::fs::read_to_string(contracts().join("run-result").join(name))
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Equality that also demands the same key order, which is what the written bytes carry.
fn same_bytes(label: &str, got: &Value, want: &Value) {
    assert_eq!(
        serde_json::to_string(got).unwrap(),
        serde_json::to_string(want).unwrap(),
        "{label}"
    );
}

fn strs(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

fn outcome_json(o: &RunOutcome) -> Value {
    o.to_json()
}

#[test]
fn vocabularies_and_contract_names_match_the_node_release() {
    let v = vector("vocabularies.json");
    assert_eq!(
        v["contract"],
        json!({"id": vocab::RUN_RESULT_CONTRACT_ID, "version": vocab::RUN_RESULT_CONTRACT_VERSION})
    );
    assert_eq!(strs(&v["executionStatuses"]), vocab::EXECUTION_STATUSES);
    assert_eq!(strs(&v["assessmentVerdicts"]), vocab::ASSESSMENT_VERDICTS);
    assert_eq!(strs(&v["confidenceLevels"]), vocab::CONFIDENCE_LEVELS);
    assert_eq!(strs(&v["failureFamilies"]), vocab::FAILURE_FAMILIES);
    assert_eq!(strs(&v["policyDispositions"]), vocab::POLICY_DISPOSITIONS);
    assert_eq!(strs(&v["deliveryModes"]), vocab::DELIVERY_MODES);
    assert_eq!(strs(&v["provenanceValues"]), vocab::PROVENANCE_VALUES);
    assert_eq!(
        strs(&v["recognizedLegacyStatuses"]),
        vocab::RECOGNIZED_LEGACY_STATUSES
    );
    assert_eq!(
        v["leaseConflictFailureCode"],
        vocab::LEASE_CONFLICT_FAILURE_CODE
    );
    same_bytes(
        "corrupt classification",
        &fgos_execution::run_result::corrupt_classification(),
        &v["corruptClassification"],
    );
    assert_eq!(
        strs(&v["attributionLevels"]),
        fgos_execution::run_result::attribution::ATTRIBUTION_LEVELS
    );
    assert_eq!(
        v["claimContract"],
        json!({"id": "agent-result-claim", "version": 2})
    );
    assert_eq!(
        strs(&v["claimStatuses"]),
        fgos_execution::run_result::claim::ALLOWED_AGENT_CLAIM_STATUSES
    );
    assert_eq!(
        v["frictionsMax"],
        fgos_execution::run_result::claim::CLAIM_FRICTIONS_MAX
    );
    assert_eq!(
        v["frictionFieldMax"],
        fgos_execution::run_result::claim::CLAIM_FRICTION_FIELD_MAX
    );
}

#[test]
fn the_writer_writes_the_bytes_node_wrote_for_every_outcome_class() {
    for case in vector("writer.json").as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let record = normalize_run_result_v3(&case["input"], "2026-11-19T01:02:03.000Z");
        same_bytes(name, &record, &case["record"]);
        assert_eq!(
            legacy_status(&record),
            case["status"].as_str().unwrap(),
            "{name}: status"
        );
        assert_eq!(
            legacy_confidence(&record),
            case["confidence"],
            "{name}: confidence"
        );
    }
}

#[test]
fn a_record_without_a_settled_time_takes_the_clock_it_is_given() {
    let record = normalize_run_result_v3(&json!({"runId": "r"}), "2026-11-19T01:02:03.000Z");
    assert_eq!(record["settledAt"], "2026-11-19T01:02:03.000Z");
}

#[test]
fn the_previous_node_release_reads_what_the_rust_writer_wrote() {
    // The writer test pins Rust's bytes to Node's; Node's own reading of those bytes is the recorded `nodeRead`.
    for case in vector("writer.json").as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let record = normalize_run_result_v3(&case["input"], "2026-11-19T01:02:03.000Z");
        let read = interpret_run_result(&record, None);
        let node = &case["nodeRead"];
        assert_eq!(
            !read.corrupt,
            node["valid"].as_bool().unwrap(),
            "{name}: valid"
        );
        assert_eq!(
            read.status,
            node["status"].as_str().unwrap(),
            "{name}: status"
        );
        assert_eq!(read.confidence, node["confidence"], "{name}: confidence");
        assert_eq!(
            outcome_json(&run_outcome(&record, None)),
            node["outcome"],
            "{name}: outcome"
        );
    }
}

fn expected_run_id(case: &Value) -> Option<&str> {
    case["expectedRunId"].as_str()
}

#[test]
fn readers_give_v1_v2_v3_and_corrupt_records_the_reading_node_gave() {
    let readers = vector("readers.json");
    for case in readers["records"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let read = interpret_run_result(&case["record"], expected_run_id(case));
        let want = &case["read"];
        same_bytes(&format!("{name}: record"), &read.record, &want["record"]);
        assert_eq!(
            read.status,
            want["status"].as_str().unwrap(),
            "{name}: status"
        );
        assert_eq!(read.confidence, want["confidence"], "{name}: confidence");
        assert_eq!(
            read.corrupt,
            want["corrupt"].as_bool().unwrap(),
            "{name}: corrupt"
        );
    }
}

#[test]
fn validators_name_the_same_reasons_for_v2_and_v3() {
    let readers = vector("readers.json");
    for case in readers["records"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = expected_run_id(case);
        let reasons = |v: &fgos_execution::run_result::Validation| {
            v.reasons.iter().map(|r| json!(r)).collect::<Vec<_>>()
        };
        if let Some(want) = case.get("validateV2") {
            let got = validate_run_result_v2(&case["record"], expected);
            assert_eq!(
                got.valid,
                want["valid"].as_bool().unwrap(),
                "{name}: v2 valid"
            );
            assert_eq!(
                got.corrupt,
                want["corrupt"].as_bool().unwrap(),
                "{name}: v2 corrupt"
            );
            assert_eq!(
                Value::Array(reasons(&got)),
                want["reasons"],
                "{name}: v2 reasons"
            );
        }
        let want = &case["validateV3"];
        let got = validate_run_result_v3(&case["record"], expected);
        assert_eq!(
            got.valid,
            want["valid"].as_bool().unwrap(),
            "{name}: v3 valid"
        );
        assert_eq!(
            got.corrupt,
            want["corrupt"].as_bool().unwrap(),
            "{name}: v3 corrupt"
        );
        assert_eq!(
            Value::Array(reasons(&got)),
            want["reasons"],
            "{name}: v3 reasons"
        );
        let derived = got
            .derived_outcome
            .map(|o| json!({"category": o.category, "reason": o.reason}));
        assert_eq!(
            derived.unwrap_or(Value::Null),
            want.get("derivedOutcome").cloned().unwrap_or(Value::Null),
            "{name}: v3 derived outcome"
        );
    }
}

#[test]
fn run_outcome_reads_every_record_under_every_evidence_floor_as_node_did() {
    let readers = vector("readers.json");
    let floors = readers["floors"].as_array().unwrap();
    for case in readers["records"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        for (floor, want) in floors.iter().zip(case["outcomes"].as_array().unwrap()) {
            let got = run_outcome(&case["record"], (!floor.is_null()).then_some(floor));
            assert_eq!(&outcome_json(&got), want, "{name} under floor {floor}");
        }
    }
}

#[test]
fn deriving_an_outcome_from_a_classification_matches_the_recorded_rows() {
    for row in vector("readers.json")["deriveOutcomes"].as_array().unwrap() {
        let got = fgos_run_result::derive_outcome(&row["classification"]);
        assert_eq!(
            json!({"category": got.category, "reason": got.reason}),
            row["outcome"],
            "{}",
            row["classification"]
        );
    }
}

#[test]
fn readers_replay_the_phase_00_corpus_and_the_settled_read_of_each_run() {
    let readers = vector("readers.json");
    for case in readers["corpus"].as_array().unwrap() {
        let dir = case["dir"].as_str().unwrap();
        let run_dir = contracts().join("corpus").join(dir);
        let run_id = case["runId"].as_str().unwrap();
        let text = std::fs::read_to_string(run_dir.join("result.json")).unwrap();
        let record: Value = serde_json::from_str(&text).unwrap();
        let read = interpret_run_result(&record, Some(run_id));
        assert_eq!(
            read.status,
            case["status"].as_str().unwrap(),
            "{dir}: status"
        );
        assert_eq!(read.confidence, case["confidence"], "{dir}: confidence");
        assert_eq!(
            read.corrupt,
            case["corrupt"].as_bool().unwrap(),
            "{dir}: corrupt"
        );
        assert_eq!(
            run_outcome(&record, None).category,
            case["category"].as_str().unwrap(),
            "{dir}: category"
        );
        let settled = read_settled_result(&run_dir, run_id);
        assert_eq!(
            settled.is_some(),
            case["settledReadable"].as_bool().unwrap(),
            "{dir}: settled readable"
        );
        if let Some(settled) = settled {
            same_bytes(
                &format!("{dir}: settled record"),
                &settled.record,
                &case["settledRead"],
            );
        }
        assert!(
            read_settled_result(&run_dir, "run_other").is_none(),
            "{dir}: another run id never reads settled"
        );
    }
}

#[test]
fn a_directory_without_a_readable_sound_result_has_no_settled_result() {
    let edges = vector("readers.json")["settledEdges"].clone();
    assert_eq!(edges["missingFile"], Value::Null);
    assert_eq!(edges["invalidJson"], Value::Null);
    assert_eq!(edges["corruptRecord"], Value::Null);
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("run-result-edges-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(read_settled_result(&dir, "r").is_none());
    std::fs::write(dir.join("result.json"), "{not json").unwrap();
    assert!(read_settled_result(&dir, "r").is_none());
    std::fs::write(
        dir.join("result.json"),
        r#"{"contract":{"id":"assignment-run-result","version":3},"runId":"r"}"#,
    )
    .unwrap();
    assert!(read_settled_result(&dir, "r").is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn hash_map(value: Option<&Value>) -> BTreeMap<String, String> {
    value
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

/// The list a `{paths|writeScope}`-shaped declaration names, or `None` when there is none or it is not a list.
fn declared_list(value: Option<&Value>, first: &str, second: &str) -> Option<Vec<String>> {
    let declaration = value.filter(|v| !v.is_null())?;
    let chosen = declaration
        .get(first)
        .filter(|v| !v.is_null() && *v != &json!(false))
        .or_else(|| declaration.get(second))
        .filter(|v| v.is_array())?;
    Some(string_list(Some(chosen)))
}

#[test]
fn workspace_changes_are_attributed_with_the_levels_node_gave() {
    for case in vector("attribution.json")["workspace"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let input = &case["in"];
        let pre = string_list(input.get("preLaunchDirt"));
        let post = string_list(input.get("postRunDirt"));
        let coverage = declared_list(input.get("declaredCoverage"), "paths", "writeScope");
        let attested = declared_list(
            input.get("adapterAttestation"),
            "writtenPaths",
            "attestedPaths",
        );
        let got = attribute_workspace_changes(&WorkspaceObservation {
            pre_launch_dirt: &pre,
            post_run_dirt: &post,
            dirty_before_hashes: hash_map(input.get("dirtyBeforeHashes")),
            post_run_hashes: hash_map(input.get("postRunHashes")),
            declared_coverage: coverage.as_deref(),
            attested_paths: attested.as_deref(),
        })
        .unwrap();
        same_bytes(
            name,
            &serde_json::to_value(got).unwrap(),
            &case["out"]["ok"],
        );
    }
}

#[test]
fn worker_claim_evidence_refs_are_correlated_and_never_proven() {
    for case in vector("attribution.json")["claimRefs"].as_array().unwrap() {
        let refs = case["in"]
            .get("evidenceRefs")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        same_bytes(
            "claim refs",
            &serde_json::to_value(attribute_claim_evidence_refs(&refs)).unwrap(),
            &case["out"],
        );
    }
}

#[test]
fn the_policy_refuses_only_proven_writes_and_reports_correlated_ones_as_warnings() {
    for case in vector("attribution.json")["policy"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let input = &case["in"];
        let attributions: Vec<Attribution> =
            serde_json::from_value(input.get("attributions").cloned().unwrap_or(json!([])))
                .unwrap();
        let scope = input
            .get("writeScope")
            .filter(|v| v.is_array())
            .map(|v| string_list(Some(v)));
        let mutated = string_list(input.get("mutatedDirtyBeforeFiles"));
        let got = evaluate_attribution_policy(&PolicyInput {
            attributions: &attributions,
            is_read_only: input.get("isReadOnly") == Some(&json!(true)),
            write_scope: scope.as_deref(),
            mutated_dirty_before_files: &mutated,
            contradictory_claim: input.get("contradictoryClaim") == Some(&json!(true)),
            pre_existing_dirt: &[],
        })
        .unwrap();
        same_bytes(
            name,
            &serde_json::to_value(got).unwrap(),
            &case["out"]["ok"],
        );
    }
}

fn claim_context(context: &Value) -> ClaimContext {
    let assignment = context.get("assignment").cloned().unwrap_or(Value::Null);
    let pick = |key: &str| {
        context
            .get(key)
            .filter(|v| !v.is_null())
            .or_else(|| assignment.get(key).filter(|v| !v.is_null()))
            .cloned()
    };
    ClaimContext {
        role: pick("role").and_then(|v| v.as_str().map(str::to_string)),
        operation: pick("operation").and_then(|v| v.as_str().map(str::to_string)),
        posture_verdict: pick("posture").map(|p| p.get("verdict") == Some(&json!(true))),
    }
}

#[test]
fn claim_validation_refuses_and_accepts_exactly_the_claims_node_did() {
    for case in vector("claim.json")["validate"].as_array().unwrap() {
        let got =
            validate_agent_result_claim_contract(&case["value"], &claim_context(&case["context"]));
        let want = &case["out"];
        assert_eq!(
            got.valid,
            want["valid"].as_bool().unwrap(),
            "{} in {}",
            case["value"],
            case["context"]
        );
        assert_eq!(
            got.reason.as_deref(),
            want["reason"].as_str(),
            "{} in {}",
            case["value"],
            case["context"]
        );
    }
}

/// A wrong brief is said only on a blocked claim, with the premise and evidence for it.
#[test]
fn a_wrong_brief_needs_a_blocked_status_a_problem_and_evidence() {
    let check = |status: &str, wrong: serde_json::Value| {
        let claim = json!({ "contract": { "id": "agent-result-claim", "version": 2 }, "status": status,
            "summary": "s", "blocker": "b", "wrongBrief": wrong });
        validate_agent_result_claim_contract(&claim, &claim_context(&json!({}))).valid
    };
    let shaped = json!({ "problem": "no such file", "evidence": ["ls src"] });
    assert!(check("blocked", shaped.clone()));
    assert!(!check("done", shaped));
    assert!(!check(
        "blocked",
        json!({ "problem": "no such file", "evidence": [] })
    ));
    assert!(!check("blocked", json!("the brief is wrong")));
}

#[test]
fn a_checker_seat_and_a_recheck_operation_require_an_assessment() {
    for case in vector("claim.json")["verdictSeat"].as_array().unwrap() {
        let context = claim_context(&case["context"]);
        assert_eq!(
            is_verdict_seat(&context),
            case["verdictSeat"].as_bool().unwrap(),
            "{}",
            case["context"]
        );
        assert_eq!(
            is_assessment_required(&context),
            case["assessmentRequired"].as_bool().unwrap(),
            "{}",
            case["context"]
        );
        assert_eq!(
            case["requirement"]["required"],
            is_assessment_required(&context),
            "{}",
            case["context"]
        );
    }
}

#[test]
fn claim_instructions_read_the_same_to_the_worker() {
    for case in vector("claim.json")["render"].as_array().unwrap() {
        let text = render_agent_result_claim_instructions(&claim_context(&case["context"]));
        assert_eq!(text, case["text"].as_str().unwrap(), "{}", case["context"]);
    }
}

#[test]
fn a_claim_file_pairs_with_the_report_beside_it() {
    for case in vector("claim.json")["reportPath"].as_array().unwrap() {
        assert_eq!(
            claim_report_path(case["in"].as_str().unwrap()),
            case["out"].as_str().unwrap(),
            "{}",
            case["in"]
        );
    }
}

fn dirt_hashes(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(p, h)| ((*p).to_string(), (*h).to_string()))
        .collect()
}

fn classify_dirt(
    dirty: &[&str],
    before: &[(&str, &str)],
    now: &[(&str, &str)],
) -> Vec<PreExistingDirt> {
    let dirty: Vec<String> = dirty.iter().map(|p| (*p).to_string()).collect();
    let scope = vec!["src/**".to_string()];
    classify_pre_existing_dirt(
        &dirty,
        &dirt_hashes(before),
        &dirt_hashes(now),
        Some(&scope),
        &[],
    )
    .unwrap()
}

#[test]
fn only_the_runs_own_merge_conflicts_may_be_gone_at_settle() {
    let dirty = ["src/conflict.rs", "src/conflict.rs.bak"].map(String::from);
    let got = classify_pre_existing_dirt(
        &dirty,
        &dirt_hashes(&[("src/conflict.rs", "h1"), ("src/conflict.rs.bak", "h2")]),
        &dirt_hashes(&[]),
        Some(&["src/**".to_string()]),
        &["src/conflict.rs".to_string(), "src/*".to_string()],
    )
    .unwrap();
    assert_eq!(got[0].disposition, DirtDisposition::Commit);
    assert_eq!(got[0].after_hash, None);
    assert_eq!(
        got[1].disposition,
        DirtDisposition::Refused("pre-existing-dirt-vanished".into())
    );
}

#[test]
fn a_file_dirty_before_a_passing_run_is_committed_inside_writes_and_named_and_left_outside() {
    let got = classify_dirt(
        &["src/a.rs", "docs/b.md"],
        &[("src/a.rs", "h1"), ("docs/b.md", "h2")],
        &[("src/a.rs", "h1x"), ("docs/b.md", "h2")],
    );
    assert_eq!(got[0].disposition, DirtDisposition::Commit);
    assert_eq!(got[0].before_hash.as_deref(), Some("h1"));
    assert_eq!(got[1].disposition, DirtDisposition::OutsideWrites);
}

#[test]
fn pre_existing_dirt_the_run_cannot_judge_is_refused_by_name_never_inconclusive() {
    let unrecorded = classify_dirt(&["src/a.rs"], &[], &[("src/a.rs", "h1")]);
    let vanished = classify_dirt(&["src/a.rs"], &[("src/a.rs", "h1")], &[("src/a.rs", "")]);
    assert_eq!(
        unrecorded[0].disposition,
        DirtDisposition::Refused("pre-existing-dirt-unrecorded".into())
    );
    assert_eq!(
        vanished[0].disposition,
        DirtDisposition::Refused("pre-existing-dirt-vanished".into())
    );
    let verdict = evaluate_attribution_policy(&PolicyInput {
        pre_existing_dirt: &vanished,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(verdict.code.as_deref(), Some("pre-existing-dirt-vanished"));
}

// ---- the discovered-work channel (RUL45) ----

/// A malformed body, a block with no title, a non-object body and an unclosed fence yield no block and no error; the
/// fence line may carry more words; a title is trimmed and the optional fields are read when they are strings.
#[test]
fn discovered_blocks_are_parsed_fail_safe() {
    use fgos_execution::run_result::discovered::{parse_discovered_blocks, DiscoveredBlock};
    let text = "x\n```fgos-discovered extra\n{\"title\": \"  A  \", \"description\": \"d\"}\n```\n\
        ```fgos-discovered\nnot json\n```\n```fgos-discovered\n{\"title\": \"\"}\n```\n\
        ```fgos-discovered\n[1]\n```\n```fgos-discovered\n{\"title\": \"B\"}\n```\n\
        ```fgos-discovered\n{\"title\": \"never closed\"}\n";
    assert_eq!(
        parse_discovered_blocks(text),
        vec![
            DiscoveredBlock {
                title: "A".into(),
                description: Some("d".into()),
            },
            DiscoveredBlock {
                title: "B".into(),
                description: None,
            },
        ]
    );
    assert!(parse_discovered_blocks("").is_empty());
}

/// The instruction a worker reads offers a title and a description and names no priority: the order reads value facts,
/// not P1-P3, so a priority a worker wrote would set a field nothing reads.
#[test]
fn the_discovered_report_instruction_offers_no_priority() {
    use fgos_execution::run_result::discovered::DISCOVERED_REPORT_INSTRUCTION as text;
    assert!(text.contains("\"title\"") && text.contains("\"description\""));
    assert!(!text.to_lowercase().contains("priority") && !text.contains("P1"));
}

/// One run acts on at most the cap, counting the rest; the same title (case and whitespace aside) across its texts is
/// one block.
#[test]
fn discovered_blocks_are_capped_and_deduped_by_title_across_a_runs_texts() {
    use fgos_execution::run_result::discovered::{blocks_to_capture, DISCOVERY_CAP};
    let block = |t: &str| format!("```fgos-discovered\n{{\"title\": \"{t}\"}}\n```\n");
    let many: String = (0..DISCOVERY_CAP + 3)
        .map(|n| block(&format!("item {n}")))
        .collect();
    let report = format!("{}{}", block("ITEM   0"), block("extra"));
    let (kept, dropped) = blocks_to_capture([many.as_str(), report.as_str()]);
    assert_eq!(kept.len(), DISCOVERY_CAP);
    assert_eq!(
        dropped, 4,
        "3 past the cap in the output and 1 in the report"
    );
    assert_eq!(kept[0].title, "item 0");
}

/// A title in a log line is one line, clamped: an untrusted title cannot forge a second log line.
#[test]
fn a_discovered_title_is_collapsed_and_clamped_before_it_reaches_a_log_line() {
    use fgos_execution::run_result::discovered::log_title;
    assert_eq!(
        log_title("a\n\nfgos: forged line\tx"),
        "a fgos: forged line x"
    );
    let long = "y".repeat(500);
    let logged = log_title(&long);
    assert_eq!(logged.chars().count(), 121);
    assert!(logged.ends_with('…'));
}

// ---- the evidence shape of review and validate claims ----

fn exists_in(files: &'static [&'static str]) -> impl Fn(&str) -> bool {
    move |path: &str| files.contains(&path)
}

/// A review counts only when `evidenceRefs` names a candidate diff and a verify result (a placeholder value is no
/// ref), and its claim carries a finding table its verdict agrees with: only an open P0 or P1 row makes the verdict
/// `findings`, a P2 or P3 row rides a `pass`, and a malformed row is named by its id.
#[test]
fn a_review_claim_needs_a_diff_ref_a_verify_ref_and_a_finding_table_its_verdict_agrees_with() {
    use fgos_execution::run_result::evidence::{evidence_gaps, EvidenceInput, REVIEW_VERDICT};
    let exists = exists_in(&[]);
    let gaps = |claim: Value| {
        evidence_gaps(
            REVIEW_VERDICT,
            &EvidenceInput {
                claim: Some(&claim),
                report: None,
                plan: None,
                exists: &exists,
            },
        )
    };
    let review = |refs: Value, verdict: &str, findings: Value| {
        gaps(
            json!({"evidenceRefs": refs, "assessment": {"verdict": verdict}, "findings": findings}),
        )
    };
    let refs = json!(["evidence:candidate-diff", "verify:cargo-test-ok"]);
    let row = |id: &str, severity: &str, disposition: &str| {
        json!({"id": id, "severity": severity, "route": "patch",
               "evidence": "src/a.rs:12 unwraps a None", "disposition": disposition})
    };

    // The refs: a candidate diff and a verify result, in any of their spellings.
    assert!(review(refs.clone(), "pass", json!([])).is_empty());
    assert!(review(
        json!(["diff:abc123..def456", "evidence:verify-unit"]),
        "pass",
        json!([])
    )
    .is_empty());
    assert!(review(json!(["diff:abc", "test:npm-test"]), "pass", json!([])).is_empty());
    let thin = review(json!(["diff:TODO", "looks good"]), "pass", json!([]));
    assert_eq!(thin.len(), 2, "{thin:?}");
    assert!(thin[0].contains("candidate diff") && thin[1].contains("verify result"));

    // The table: P2 and P3 ride a pass; an open P0 or P1 is what makes the verdict findings.
    assert!(review(
        refs.clone(),
        "pass",
        json!([row("F1", "P2", "open"), row("F2", "P3", "open")])
    )
    .is_empty());
    assert!(review(
        refs.clone(),
        "findings",
        json!([row("F1", "P1", "open"), row("F2", "P3", "open")])
    )
    .is_empty());
    let nit_blocks = review(refs.clone(), "findings", json!([row("F1", "P2", "open")]));
    assert_eq!(nit_blocks.len(), 1, "{nit_blocks:?}");
    assert!(nit_blocks[0].contains("no open P0 or P1"), "{nit_blocks:?}");
    let defect_passes = review(refs.clone(), "pass", json!([row("F1", "P0", "open")]));
    assert_eq!(defect_passes.len(), 1, "{defect_passes:?}");
    assert!(
        defect_passes[0].contains("F1") && defect_passes[0].contains("pass"),
        "{defect_passes:?}"
    );
    // A P0 the driver rejected or deferred is no longer open.
    assert!(review(
        refs.clone(),
        "pass",
        json!([row("F1", "P0", "rejected"), row("F2", "P1", "deferred")])
    )
    .is_empty());
    assert!(review(refs.clone(), "pass", json!([row("F1", "P0", "accepted")])).len() == 1);

    // A malformed row is named by its id: missing id or evidence (a placeholder is missing), an unknown severity,
    // route or disposition.
    let mut no_id = row("x", "P3", "open");
    no_id.as_object_mut().unwrap().remove("id");
    let bad = review(
        refs.clone(),
        "pass",
        json!([
            no_id,
            {"id": "F2", "severity": "P3", "route": "patch", "evidence": "TODO", "disposition": "open"},
            row("F3", "P9", "open"),
            {"id": "F4", "severity": "P3", "route": "later", "evidence": "a.rs:1", "disposition": "open"},
            row("F5", "P3", "maybe"),
        ]),
    );
    assert_eq!(bad.len(), 5, "{bad:?}");
    assert!(bad[0].contains("row 1") && bad[0].contains("id"), "{bad:?}");
    for (gap, (id, field)) in bad[1..].iter().zip([
        ("F2", "evidence"),
        ("F3", "severity"),
        ("F4", "route"),
        ("F5", "disposition"),
    ]) {
        assert!(gap.contains(id) && gap.contains(field), "{gap}");
    }

    // A claim with no table, or no verdict the table can agree with, is told what to add.
    let bare = gaps(json!({"evidenceRefs": refs, "summary": "fine"}));
    assert_eq!(bare.len(), 2, "{bare:?}");
    assert!(
        bare[0].contains("assessment.verdict") && bare[1].contains("finding table"),
        "{bare:?}"
    );
    assert_eq!(gaps(json!({"summary": "fine"})).len(), 4);
    // Another kind asks for nothing.
    assert!(evidence_gaps(
        "advisory",
        &EvidenceInput {
            claim: None,
            report: None,
            plan: None,
            exists: &exists
        }
    )
    .is_empty());
}

/// A validation scores the six reality-gate dimensions PASS or FAIL with a concrete citation, and backs every
/// medium+ risk of the plan with a cited feasibility row, from claim keys or report lines; a missing piece is named.
#[test]
fn a_validate_claim_needs_a_cited_reality_gate_and_a_row_per_medium_plus_risk() {
    use fgos_execution::run_result::evidence::{evidence_gaps, EvidenceInput, GATE_VERDICT};
    let exists = exists_in(&["packages/a/src/lib.rs", "plan.md"]);
    let plan = "## Risks\n\n| Risk | Level | Mitigation |\n|---|---|---|\n| Cache drift | high | x |\n| Typo | low | y |\n\n- flood: medium\n";
    let gate = json!({
        "modeFit": "PASS packages/a/src/lib.rs:12",
        "repo-fit": "PASS cargo test -p a",
        "assumptions": "PASS evidence:read-lib",
        "smallerPath": "FAIL https://example.invalid/doc",
        "proof_surface": "PASS verify:unit",
        "impactAnalysisPosture": "PASS fgos dispatch decide",
    });
    let gaps = |claim: Value, report: Option<&str>| {
        evidence_gaps(
            GATE_VERDICT,
            &EvidenceInput {
                claim: Some(&claim),
                report,
                plan: Some(plan),
                exists: &exists,
            },
        )
    };
    let full = json!({"realityGate": gate, "feasibilityMatrix": [
        {"risk": "Cache drift", "evidence": "read packages/a/src/lib.rs"},
        {"risk": "flood", "evidence": "ran cargo test -p a"},
    ]});
    assert!(gaps(full, None).is_empty());
    // The same facts as report lines count too.
    let report = "Reality gate\n- Mode fit: PASS packages/a/src/lib.rs\n- Repo fit: PASS (cargo test -p a)\n\
        - Assumptions: PASS evidence:read\n- Smaller path: FAIL https://example.invalid\n\
        - Proof surface: PASS verify:unit\n- Impact-analysis posture: PASS fgos dispatch decide\n\
        Feasibility\n- Cache drift: covered, see packages/a/src/lib.rs:3\n- flood: capped, npm test passes\n";
    assert!(gaps(json!({"summary": "s"}), Some(report)).is_empty());
    // A row may keep the backticks and `_` of the plan's cell: both sides are compared without the marks.
    let marked = "| Risk | Level |\n|---|---|\n| A retry of `start_sync` | high |\n";
    for row in ["A retry of `start_sync`", "A retry of start_sync"] {
        let claim = json!({"realityGate": gate,
            "feasibilityMatrix": {row: "read packages/a/src/lib.rs"}});
        let input = EvidenceInput {
            claim: Some(&claim),
            report: None,
            plan: Some(marked),
            exists: &exists,
        };
        assert!(evidence_gaps(GATE_VERDICT, &input).is_empty(), "{row}");
    }
    // Uncited, unscored and uncovered parts are each named.
    let thin = json!({"realityGate": {"mode": "PASS", "repo": "fine packages/a/src/lib.rs"},
        "feasibilityMatrix": {"Cache drift": "should work"}});
    let named = gaps(thin, None);
    assert!(
        named.iter().any(|g| g.contains("\"mode fit\"")),
        "{named:?}"
    );
    assert!(
        named.iter().any(|g| g.contains("\"repo fit\"")),
        "{named:?}"
    );
    assert!(
        named
            .iter()
            .any(|g| g.contains("row \"Cache drift\" carries no")),
        "{named:?}"
    );
    assert!(
        named.iter().any(|g| g.contains("risk \"flood\"")),
        "{named:?}"
    );
    assert!(!named.iter().any(|g| g.contains("Typo")), "{named:?}");
}

/// The validate-plan task spec shows the seat the claim shape the settle reads (RUL-WF-43); its example must pass the
/// shape check, so a seat that copies it is never refused `receipt-evidence-missing` for form (row p-3garyquwvj).
#[test]
fn the_validate_plan_task_spec_example_passes_the_reality_gate_shape_check() {
    use fgos_execution::run_result::evidence::{evidence_gaps, EvidenceInput, GATE_VERDICT};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    // A Windows checkout may hold the file with CRLF line ends.
    let spec = std::fs::read_to_string(root.join("domains/coding/task-specs/validate-plan.md"))
        .unwrap()
        .replace("\r\n", "\n");
    let block = spec
        .split("```json\n")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .expect("the task spec carries a json example");
    let claim: Value = serde_json::from_str(block).unwrap();
    let exists = |path: &str| root.join(path).exists();
    let gaps = evidence_gaps(
        GATE_VERDICT,
        &EvidenceInput {
            claim: Some(&claim),
            report: None,
            plan: None,
            exists: &exists,
        },
    );
    assert!(gaps.is_empty(), "{gaps:?}");
}

/// The medium+ risks of a plan come from its risk table and its `- name: level` lines, never from a low row, and a risk
/// keeps the identifiers it names, so a feasibility row copied from the plan matches.
#[test]
fn the_medium_plus_risks_of_a_plan_are_read_from_its_risk_table_and_list() {
    use fgos_execution::run_result::evidence::medium_plus_risks;
    let plan = "| Risk | Severity |\n|---|---|\n| **Lock loss** | High |\n| Slow start | Low |\n| `Drift` | medium |\n\ntext\n- burst: critical\n- calm: low\n";
    assert_eq!(medium_plus_risks(plan), ["Lock loss", "Drift", "burst"]);
    let named = "| Risk | Level |\n|---|---|\n| __Retry `start_sync`__ | high |\n";
    assert_eq!(medium_plus_risks(named), ["Retry start_sync"]);
}
