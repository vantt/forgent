use std::fs;
use std::path::{Path, PathBuf};

use fgos_agent_protocol::direct::{adapter_for, newest_result};
use fgos_agent_protocol::{Activity, BlockedReason, ExitInfo, Outcome};
use serde_json::{json, Value};

const CLIS: [&str; 5] = ["claude", "codex", "agy", "pi", "omp"];

fn fixture_dir(cli: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../contracts/fixtures/direct")
        .join(cli)
}

fn expected(expect: &Value, outbox: &Path) -> Outcome {
    match expect["kind"].as_str().unwrap() {
        "completed" => Outcome::Completed {
            result_path: outbox.join(expect["resultFile"].as_str().unwrap()),
        },
        "exited" => Outcome::Exited {
            code: expect["code"].as_i64().map(|c| c as i32),
        },
        "blocked" => Outcome::Blocked(match expect["reason"].as_str().unwrap() {
            "login" => BlockedReason::Login,
            "usage-limit" => BlockedReason::UsageLimit,
            "provider-error" => BlockedReason::ProviderError,
            other => panic!("unknown reason {other}"),
        }),
        other => panic!("unknown kind {other}"),
    }
}

#[test]
fn every_cli_vector_classifies_as_recorded() {
    let outbox = Path::new("/run/outbox");
    for cli in CLIS {
        let doc: Value = serde_json::from_str(
            &fs::read_to_string(fixture_dir(cli).join("vectors.json")).unwrap(),
        )
        .unwrap();
        let adapter = adapter_for(cli);
        assert_eq!(adapter.cli(), cli);
        let vectors = doc["vectors"].as_array().unwrap();
        assert!(vectors.len() >= 5, "{cli} has too few vectors");
        for vector in vectors {
            let result = vector["resultFile"].as_str().map(|name| outbox.join(name));
            let exit = ExitInfo {
                code: vector["exitCode"].as_i64().map(|c| c as i32),
            };
            let got = adapter.classify(
                exit,
                vector["captureTail"].as_str().unwrap(),
                vector["stdoutTail"].as_str().unwrap_or_default(),
                result.as_deref(),
            );
            assert_eq!(
                got,
                expected(&vector["expect"], outbox),
                "{cli}: {}",
                vector["name"]
            );
            if let Some(want) = vector.get("expectSignal") {
                let signal = adapter.provider_signal(
                    vector["captureTail"].as_str().unwrap(),
                    vector["stdoutTail"].as_str().unwrap_or_default(),
                );
                assert_eq!(
                    signal.map(|s| s.to_json()).as_ref(),
                    Some(want),
                    "{cli}: {} signal",
                    vector["name"]
                );
            }
        }
    }
}

#[test]
fn only_a_provider_stop_of_a_direct_run_names_a_receipt_reason() {
    let reasons = [
        BlockedReason::TrustDialog,
        BlockedReason::Login,
        BlockedReason::UsageLimit,
        BlockedReason::ProviderError,
    ]
    .map(|reason| Outcome::Blocked(reason).receipt_reason());
    assert_eq!(
        reasons,
        [
            Some("direct:blocked:trust-dialog".to_string()),
            Some("direct:blocked:login".into()),
            Some("direct:blocked:usage-limit".into()),
            Some("direct:blocked:provider-error".into())
        ]
    );
    for ended in [
        Outcome::NeedsHuman,
        Outcome::Exited { code: Some(1) },
        Outcome::Completed {
            result_path: PathBuf::from("/run/outbox/result-1.json"),
        },
    ] {
        assert_eq!(
            ended.receipt_reason(),
            None,
            "{ended:?} names no provider stop"
        );
    }
}

#[test]
fn unknown_cli_is_named_generic_and_still_has_its_last_words_read() {
    let adapter = adapter_for("some-other-cli");
    assert_eq!(adapter.cli(), "generic");
    let login = "No API key found for openrouter.\n";
    assert_eq!(
        adapter.classify(ExitInfo { code: Some(1) }, login, "", None),
        Outcome::Blocked(BlockedReason::Login)
    );
    let done = Path::new("/run/outbox/result-1.json");
    assert_eq!(
        adapter.classify(ExitInfo { code: Some(0) }, login, "", Some(done)),
        Outcome::Completed {
            result_path: done.to_path_buf()
        }
    );
}

#[test]
fn cli_name_is_matched_case_insensitively() {
    assert_eq!(adapter_for(" Claude ").cli(), "claude");
}

#[test]
fn newest_result_takes_the_highest_number() {
    let outbox = Path::new("/run/outbox");
    let names = [
        "result-2.json",
        "result-10.json",
        "result-x.json",
        "agent-1.json",
        "result-3.json.tmp",
        "result-+99.json",
    ];
    assert_eq!(
        newest_result(outbox, names),
        Some(outbox.join("result-10.json"))
    );
    assert_eq!(newest_result(outbox, ["agent-1.json"]), None);
    assert_eq!(
        newest_result(outbox, ["result-007.json", "result-00.json"]),
        None,
        "leading zeros are not issued names"
    );
    assert_eq!(
        newest_result(outbox, ["result-0.json"]),
        Some(outbox.join("result-0.json"))
    );
}

#[test]
fn activity_counts_growth() {
    let adapter = adapter_for("pi");
    assert_eq!(adapter.activity_from(""), Activity::Quiet);
    assert_eq!(adapter.activity_from("  \n\n"), Activity::Quiet);
    assert_eq!(adapter.activity_from("compiling...\n"), Activity::Output);
    assert_eq!(
        adapter.activity_from("{\"type\":\"message_end\"}\n"),
        Activity::Output
    );
    assert!(Activity::Output.is_active() && !Activity::Quiet.is_active());
}

#[test]
fn later_api_key_wording_on_a_line_still_blocks() {
    let adapter = adapter_for("claude");
    let tail = "the api key you gave is wrong; api key invalid\n";
    assert_eq!(
        adapter.classify(ExitInfo { code: Some(1) }, tail, "", None),
        Outcome::Blocked(BlockedReason::Login)
    );
}

#[test]
fn provider_signal_reads_only_the_named_fields_within_their_bounds() {
    use fgos_agent_protocol::provider_signal;
    let signal = |lines: &[&str]| provider_signal(lines).map(|s| s.to_json());
    assert_eq!(
        signal(&["ERROR: usage limit reached, resets in 2 hours 30 min and counting."]),
        Some(json!({ "resetHint": "resets in 2 hours 30 min" }))
    );
    assert_eq!(
        signal(&[
            "error: Individual quota reached. Resets in 123h15m37s.",
            "AGY_ERROR: {\"short_error\":\"RESOURCE_EXHAUSTED (code 429)\",\"error_code\":429}"
        ]),
        Some(json!({ "resetHint": "Resets in 123h15m37s" })),
        "a Gemini quota stop names its multi-day reset as run-together units"
    );
    assert_eq!(signal(&["resets in a while", "nothing here"]), None);
    assert_eq!(
        signal(&["Error: API error (99): x", "api error (600)"]),
        None,
        "a status outside 100-599 is not read"
    );
    assert_eq!(
        signal(&[
            "\"status\": \"lower\"",
            &format!("\"status\": \"{}\"", "A".repeat(65))
        ]),
        None,
        "a status word is 1-64 of A-Z and underscore"
    );
    let long = format!("resets in {}", "1 hour ".repeat(20));
    assert_eq!(
        signal(&[&long]),
        None,
        "a reset phrase over 80 characters is dropped"
    );
    assert_eq!(
        signal(&[
            "Provider requested 300000ms wait",
            "Error: Foo API error (503): {"
        ]),
        Some(json!({ "status": 503, "requestedWaitMs": 300000 }))
    );
}

#[test]
fn a_last_event_with_only_an_error_status_still_gives_a_signal() {
    let adapter = adapter_for("omp");
    let event = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorStatus":429}}"#;
    assert_eq!(
        adapter
            .provider_signal("", &format!("{event}\n"))
            .map(|s| s.to_json()),
        Some(json!({ "status": 429 }))
    );
    let working = r#"{"type":"message_end","message":{"role":"assistant","stopReason":"stop","errorStatus":429}}"#;
    assert_eq!(adapter.provider_signal("", &format!("{working}\n")), None);
}

#[test]
fn a_402_error_status_is_usage_limit_and_a_recovered_turn_hides_an_earlier_error() {
    let adapter = adapter_for("pi");
    let settled_402 = concat!(
        r#"{"type":"message_end","message":{"role":"assistant","stopReason":"error","errorStatus":402,"errorMessage":"Payment Required"}}"#,
        "\n",
        r#"{"type":"agent_settled","aborted":false}"#,
        "\n"
    );
    assert_eq!(
        adapter.classify(ExitInfo { code: Some(0) }, "", settled_402, None),
        Outcome::Blocked(BlockedReason::UsageLimit)
    );
    assert_eq!(
        adapter
            .provider_signal("", settled_402)
            .map(|s| s.to_json()),
        Some(json!({ "status": 402 }))
    );

    let recovered = concat!(
        r#"{"type":"turn_end","message":{"role":"assistant","stopReason":"error","errorStatus":402,"errorMessage":"402: {\"message\":\"This request requires more credits\"}"}}"#,
        "\n",
        r#"{"type":"agent_end","messages":[{"role":"assistant","stopReason":"stop"}]}"#,
        "\n",
        r#"{"type":"agent_settled","aborted":false}"#,
        "\n"
    );
    assert_eq!(
        adapter.classify(ExitInfo { code: Some(0) }, "", recovered, None),
        Outcome::Exited { code: Some(0) }
    );
    assert_eq!(adapter.provider_signal("", recovered), None);
}

#[test]
fn a_last_error_event_with_no_status_is_the_providers_fault_even_on_exit_0() {
    let adapter = adapter_for("pi");
    let dropped = concat!(
        r#"{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":"Decode transfer failed: NIXL_ERR_REMOTE_DISCONNECT"}}"#,
        "\n",
        r#"{"type":"agent_settled","aborted":false}"#,
        "\n"
    );
    assert_eq!(
        adapter.stdout_stop(dropped),
        Some(BlockedReason::ProviderError)
    );
}
