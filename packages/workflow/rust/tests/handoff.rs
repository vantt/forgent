//! What a Workflow hands from one step to the next: the objective and inputs a Unit is given from the owner's request,
//! the earlier steps and the owner's gate answers (read from a hand-built case state), the "missing expertise" a gate
//! question quotes from a settled producer packet, and the write chain between writing Units. The cases are the ones
//! `test/workflow/unit-handoff.test.mjs` held when the Node hand-off went (phase 3j).

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use fgos_execution::handoff::sha256_hex;
use fgos_workflow::handoff::{
    assert_write_chains, build_unit_handoff, render_gate_question, single_write_base_of,
    unit_overrides_of, unit_pattern_of, GateReportError, RunSettings, WriteBase,
};
use serde_json::{json, Value};

const GATE_QUESTION: &str =
    "Bring in {{report:synthesis/synthesize-recommendation:missing expertise}} or not?";

struct Producer {
    root: tempfile::TempDir,
    state: Value,
    report: PathBuf,
}

/// A main checkout whose synthesis producer settled `report`, with an optional `packet-1.json` beside it written
/// before settlement or touched a day after it.
fn settled_producer(report: &str, packet: Option<&str>, touched_after: bool) -> Producer {
    let root = tempfile::tempdir().unwrap();
    let unit_run_id = "unit-run-gate";
    let run_dir = root
        .path()
        .join(".fgos/assignments")
        .join(unit_run_id)
        .join("producer/1/runs/01");
    std::fs::create_dir_all(&run_dir).unwrap();
    let report_file = run_dir.join("report-1.md");
    std::fs::write(&report_file, report).unwrap();
    let settled = SystemTime::now();
    if let Some(packet) = packet {
        let file = run_dir.join("packet-1.json");
        std::fs::write(&file, packet).unwrap();
        let mtime = if touched_after {
            settled + Duration::from_secs(86_400)
        } else {
            settled - Duration::from_secs(60)
        };
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(mtime)
            .unwrap();
    }
    let rel = report_file
        .strip_prefix(root.path())
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let settled_at = fgos_host_runtime::civil_time::format_system_time_utc(settled);
    let run_result = json!({
        "settledAt": settled_at,
        "settleReports": [{ "path": rel, "sha256": sha256_hex(report.as_bytes()) }],
        "evidence": { "artifacts": [rel] },
        "classification": { "outcome": { "category": "ok" } },
    });
    std::fs::write(run_dir.join("result.json"), run_result.to_string()).unwrap();
    let state = json!({ "steps": { "synthesis": { "units": { "synthesize-recommendation": {
        "status": "completed", "unitRunId": unit_run_id,
        "results": [{ "role": "producer", "round": 1, "runResult": run_result }],
    } } } } });
    Producer {
        root,
        state,
        report: report_file,
    }
}

fn question(p: &Producer) -> Result<String, GateReportError> {
    let gate = json!({ "id": "close", "gate": { "kind": "human", "mode": "input", "question": GATE_QUESTION } });
    render_gate_question(&gate, &p.state, p.root.path())
}

fn recommendation(packet: Value) -> String {
    let mut out = json!({ "recommendation": "Bound the design to its approved scope" });
    out.as_object_mut()
        .unwrap()
        .extend(packet.as_object().unwrap().clone());
    out.to_string()
}

#[test]
fn a_gate_quotes_the_producers_missing_expertise_from_its_settled_raw_json_report() {
    for expertise in [json!(["database sizing", "security review"]), json!([])] {
        let p = settled_producer(
            &recommendation(json!({ "missing expertise": expertise })),
            None,
            false,
        );
        assert_eq!(
            question(&p).unwrap(),
            format!("Bring in {expertise} or not?")
        );
    }
}

#[test]
fn a_missing_expertise_that_is_absent_or_not_a_list_of_names_is_refused() {
    for packet in [
        json!({}),
        json!({ "missing expertise": "" }),
        json!({ "missing expertise": "security" }),
        json!({ "missing expertise": [""] }),
        json!({ "missing expertise": [" "] }),
    ] {
        let p = settled_producer(&recommendation(packet.clone()), None, false);
        assert!(
            matches!(question(&p), Err(GateReportError::Refused { .. })),
            "{packet}"
        );
    }
}

#[test]
fn a_report_that_is_not_raw_json_is_not_searched_for_a_packet() {
    for report in [
        "```json\n{\"missing expertise\":[]}\n```",
        "# Advice\n{\"missing expertise\":[]}",
        "Here is the recommendation: {\"missing expertise\":[]}",
    ] {
        assert_eq!(
            question(&settled_producer(report, None, false)),
            Err(GateReportError::InvalidJson),
            "{report}"
        );
    }
}

#[test]
fn a_report_edited_after_it_settled_is_refused_before_its_packet_is_read() {
    let p = settled_producer(
        &recommendation(json!({ "missing expertise": [] })),
        None,
        false,
    );
    let mut text = std::fs::read_to_string(&p.report).unwrap();
    text.push_str("tampered");
    std::fs::write(&p.report, text).unwrap();
    match question(&p) {
        Err(GateReportError::Refused { reason, .. }) => {
            assert_eq!(reason.as_deref(), Some("report-changed-after-settle"))
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_gate_reads_the_report_then_an_untouched_packet_beside_it_with_either_key_spelling() {
    let cases = [
        (
            r#"{"missing_expertise":["database sizing"]}"#,
            None,
            r#"["database sizing"]"#,
        ),
        (
            "# Advice in prose",
            Some(r#"{"missing expertise":[]}"#),
            "[]",
        ),
        (
            "# Advice in prose",
            Some(r#"{"missing_expertise":["security review"]}"#),
            r#"["security review"]"#,
        ),
        (
            r#"{"missing expertise":["from report"]}"#,
            Some(r#"{"missing_expertise":["from packet"]}"#),
            r#"["from report"]"#,
        ),
    ];
    for (report, packet, expect) in cases {
        let p = settled_producer(report, packet, false);
        assert_eq!(question(&p).unwrap(), format!("Bring in {expect} or not?"));
    }
}

#[test]
fn a_touched_malformed_or_keyless_packet_is_ignored_and_the_prose_report_is_refused() {
    for (packet, touched) in [
        (r#"{"missing_expertise":[]}"#, true),
        ("{ not json", false),
        (r#"{"verdict":"x"}"#, false),
    ] {
        let p = settled_producer("# Advice in prose", Some(packet), touched);
        assert_eq!(question(&p), Err(GateReportError::InvalidJson), "{packet}");
    }
}

fn case_workflow(steps: Value) -> Value {
    let steps: Vec<Value> = steps
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let mut full = json!({ "dependsOn": [], "units": [] });
            full.as_object_mut()
                .unwrap()
                .extend(s.as_object().unwrap().clone());
            full
        })
        .collect();
    json!({ "id": "wf", "steps": steps })
}

fn settled_unit(unit_run_id: &str, seats: &[(&str, &str, u32)]) -> Value {
    let results: Vec<Value> = seats
        .iter()
        .map(|(seat, summary, round)| json!({ "seat": seat, "round": round, "runResult": { "agentClaim": { "summary": summary } } }))
        .collect();
    json!({ "status": "completed", "unitRunId": unit_run_id, "results": results })
}

fn handoff_of(
    workflow: &Value,
    step_id: &str,
    state: Value,
    template: Value,
) -> (String, Vec<String>) {
    let mut full_state =
        json!({ "workflowRunId": "wf-run-1", "request": null, "contextRefs": [], "steps": {} });
    full_state
        .as_object_mut()
        .unwrap()
        .extend(state.as_object().unwrap().clone());
    let mut full_template = json!({ "capability": "docs:write", "objective": "Do the task" });
    full_template
        .as_object_mut()
        .unwrap()
        .extend(template.as_object().unwrap().clone());
    let step = workflow["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == step_id)
        .unwrap();
    let h = build_unit_handoff(&full_template, &full_state, step, workflow);
    (h.objective, h.inputs)
}

const PANEL: [(&str, &str, u32); 4] = [
    ("member-1", "one", 1),
    ("member-2", "two", 1),
    ("member-3", "three", 1),
    ("synthesizer", "chair", 1),
];

fn refs(run: &str, seats: &[&str]) -> Vec<String> {
    seats
        .iter()
        .map(|s| format!("unit-run:{run}/{s}"))
        .collect()
}

#[test]
fn a_unit_gets_its_objective_the_owner_request_and_an_index_of_earlier_units_while_reports_travel_as_inputs(
) {
    let wf = case_workflow(json!([{ "id": "one" }, { "id": "two", "dependsOn": ["one"] }]));
    let state = json!({ "request": "Ship the pricing page by Friday", "steps": { "one": { "units": { "u1": settled_unit("unit-run-1", &[("producer", "first step summary", 1)]) } } } });
    let (objective, inputs) = handoff_of(
        &wf,
        "one",
        state.clone(),
        json!({ "objective": "Do the first thing" }),
    );
    assert_eq!(
        objective,
        "Do the first thing\n\nOwner request:\nShip the pricing page by Friday"
    );
    assert!(inputs.is_empty());
    let (objective, inputs) = handoff_of(
        &wf,
        "two",
        state,
        json!({ "objective": "Do the second thing" }),
    );
    assert_eq!(objective, "Do the second thing\n\nOwner request:\nShip the pricing page by Friday\n\nOutput of earlier steps (the full report of every seat is listed under Context refs; read them before answering):\n\n### one / u1 (unit run unit-run-1)\nSummary: first step summary");
    assert_eq!(inputs, vec!["unit-run:unit-run-1/producer"]);
    assert_eq!(
        handoff_of(&wf, "one", json!({}), json!({ "objective": "" })).0,
        ""
    );
}

#[test]
fn a_step_after_a_panel_gets_every_seats_report_once_whatever_the_rounds() {
    let wf = case_workflow(json!([{ "id": "panel" }, { "id": "after", "dependsOn": ["panel"] }]));
    let state = json!({ "steps": { "panel": { "units": { "p": settled_unit("unit-run-panel", &PANEL) } } } });
    assert_eq!(
        handoff_of(&wf, "after", state, json!({})).1,
        refs(
            "unit-run-panel",
            &["member-1", "member-2", "member-3", "synthesizer"]
        )
    );
    let reviewed = json!({ "steps": { "panel": { "units": { "p": settled_unit("unit-run-rev", &[("producer", "draft 1", 1), ("reviewer", "findings 1", 1), ("producer", "draft 2", 2), ("reviewer", "ok", 2)]) } } } });
    let (objective, inputs) = handoff_of(&wf, "after", reviewed, json!({}));
    assert_eq!(inputs, refs("unit-run-rev", &["producer", "reviewer"]));
    assert!(
        objective.ends_with("### panel / p (unit run unit-run-rev)\nSummary: ok"),
        "{objective}"
    );
}

#[test]
fn a_unit_with_no_unit_run_is_left_out_and_one_with_no_settled_result_is_listed_with_no_input() {
    let wf = case_workflow(json!([{ "id": "one" }, { "id": "two", "dependsOn": ["one"] }]));
    let state = json!({ "steps": { "one": { "units": { "scheduled": { "status": "running" }, "bare": { "unitRunId": "unit-run-bare", "results": [{ "seat": "producer" }] } } } } });
    let (objective, inputs) = handoff_of(&wf, "two", state, json!({}));
    assert!(inputs.is_empty());
    assert!(
        objective.ends_with("### one / bare (unit run unit-run-bare)"),
        "{objective}"
    );
    assert!(!objective.contains("scheduled"));
}

#[test]
fn anonymize_inputs_names_seats_seat_a_seat_b_and_nothing_else() {
    let wf = case_workflow(
        json!([{ "id": "independent-opinions" }, { "id": "cross-examine", "dependsOn": ["independent-opinions"] }]),
    );
    let state = json!({ "steps": { "independent-opinions": { "units": { "p": settled_unit("unit-run-panel", &PANEL) } } } });
    let (objective, inputs) = handoff_of(
        &wf,
        "cross-examine",
        state,
        json!({ "objective": "Cross-examine", "anonymizeInputs": true }),
    );
    assert_eq!(
        inputs,
        refs(
            "unit-run-panel",
            &["member-1", "member-2", "member-3", "synthesizer"]
        )
    );
    assert!(objective.contains("Output of earlier steps, anonymized "));
    for (i, summary) in ["one", "two", "three", "chair"].iter().enumerate() {
        assert!(objective.contains(&format!(
            "### seat-{}\nSummary: {summary}",
            ["A", "B", "C", "D"][i]
        )));
    }
    for leak in [
        "unit-run-panel",
        "independent-opinions",
        "panelist",
        "synthesizer",
        "unit run",
        "member-1",
    ] {
        assert!(!objective.contains(leak), "objective names {leak}");
    }
    let two = case_workflow(
        json!([{ "id": "a" }, { "id": "b" }, { "id": "c", "dependsOn": ["a", "b"] }]),
    );
    let state = json!({ "steps": { "a": { "units": { "x": settled_unit("unit-run-a", &[("producer", "from a", 1)]) } }, "b": { "units": { "y": settled_unit("unit-run-b", &[("producer", "from b", 1)]) } } } });
    let (objective, _) = handoff_of(&two, "c", state, json!({ "anonymizeInputs": true }));
    assert!(
        objective.ends_with("### seat-A\nSummary: from a\n\n### seat-B\nSummary: from b"),
        "{objective}"
    );
}

#[test]
fn declared_inputs_give_only_those_steps_in_order_and_a_same_seat_input_takes_no_number() {
    let wf = case_workflow(json!([
        { "id": "round-1" }, { "id": "summary", "dependsOn": ["round-1"] },
        { "id": "round-2", "dependsOn": ["summary"] }, { "id": "after", "dependsOn": ["round-2"] },
    ]));
    let state = json!({ "steps": {
        "round-1": { "units": { "p1": settled_unit("unit-run-p1", &PANEL) } },
        "summary": { "units": { "s": settled_unit("unit-run-s", &[("producer", "the summary", 1)]) } },
        "round-2": { "units": { "p2": settled_unit("unit-run-p2", &PANEL) } },
    } });
    let inputs = json!([{ "step": "summary", "label": "group summary" }, { "step": "round-1", "sameSeat": true, "label": "your own previous proposal" }]);
    let (objective, got) = handoff_of(
        &wf,
        "round-2",
        state.clone(),
        json!({ "anonymizeInputs": true, "inputs": inputs }),
    );
    assert_eq!(
        got,
        vec![
            "unit-run:unit-run-s/producer".to_string(),
            "unit-run:unit-run-p1/{seat}".to_string()
        ]
    );
    assert!(objective.contains("### seat-A (group summary)\nSummary: the summary\n\n### your own previous proposal\nIt is the file named \"own-previous\" under Context refs"), "{objective}");
    for leak in [
        "unit-run-p1",
        "round-1",
        "panelist",
        "synthesizer",
        "seat-B",
    ] {
        assert!(!objective.contains(leak), "objective names {leak}");
    }
    let reversed = json!([{ "step": "round-1", "sameSeat": true, "label": "your own previous proposal" }, { "step": "summary", "label": "group summary" }]);
    assert_eq!(
        handoff_of(&wf, "round-2", state.clone(), json!({ "inputs": reversed })).1,
        vec![
            "unit-run:unit-run-p1/{seat}".to_string(),
            "unit-run:unit-run-s/producer".to_string()
        ]
    );
    let (_, undeclared) = handoff_of(&wf, "after", state, json!({}));
    for run in ["unit-run-p1", "unit-run-s", "unit-run-p2"] {
        assert!(undeclared
            .iter()
            .any(|i| i.starts_with(&format!("unit-run:{run}/"))));
    }
    assert_eq!(undeclared.len(), 9);
}

#[test]
fn a_gate_answer_reaches_the_gated_step_and_every_step_after_it_as_a_ref_and_one_line() {
    let wf = case_workflow(json!([
        { "id": "prep" }, { "id": "vote", "dependsOn": ["prep"] }, { "id": "side", "dependsOn": ["prep"] },
        { "id": "final", "dependsOn": ["vote"] }, { "id": "after", "dependsOn": ["final"] },
    ]));
    let answer = format!(
        "Option B first. {}END-OF-ANSWER",
        "because of cost ".repeat(20)
    );
    let state = json!({ "steps": { "vote": { "answer": answer } } });
    for step in ["vote", "final", "after"] {
        let (objective, inputs) = handoff_of(&wf, step, state.clone(), json!({}));
        assert_eq!(inputs, vec!["gate-answer:wf-run-1/vote"], "{step}");
        assert!(objective
            .to_lowercase()
            .contains("owner's answer at the \"vote\" gate"));
        assert!(objective.contains(answer[..200].trim_end()));
        assert!(!objective.contains("END-OF-ANSWER"));
    }
    for step in ["prep", "side"] {
        let (objective, inputs) = handoff_of(&wf, step, state.clone(), json!({}));
        assert!(inputs.is_empty(), "{step}");
        assert!(!objective.contains("Option B first"));
    }
    let lines = handoff_of(
        &wf,
        "vote",
        json!({ "steps": { "vote": { "answer": "first line\n\n  second\tline" } } }),
        json!({}),
    )
    .0;
    assert!(
        lines.contains("the \"vote\" gate): first line second line"),
        "{lines}"
    );
    assert!(handoff_of(
        &wf,
        "vote",
        json!({ "steps": { "vote": { "answer": null } } }),
        json!({})
    )
    .1
    .is_empty());
}

#[test]
fn run_level_context_refs_go_only_to_a_step_that_builds_on_nothing_after_the_templates_own() {
    let wf = case_workflow(json!([{ "id": "root" }, { "id": "later", "dependsOn": ["root"] }]));
    let state = json!({ "contextRefs": ["owner.txt"] });
    assert_eq!(
        handoff_of(
            &wf,
            "root",
            state.clone(),
            json!({ "contextRefs": ["template.txt"] })
        )
        .1,
        vec!["template.txt", "owner.txt"]
    );
    assert_eq!(
        handoff_of(&wf, "root", state.clone(), json!({})).1,
        vec!["owner.txt"]
    );
    assert_eq!(
        handoff_of(
            &wf,
            "later",
            state,
            json!({ "contextRefs": ["template.txt"] })
        )
        .1,
        vec!["template.txt"]
    );
}

#[test]
fn a_template_pattern_travels_with_its_params() {
    let template = json!({ "capability": "docs:write", "pattern": "panel", "params": { "roleTasks": { "chair": "TASK for: {objective}" } } });
    assert_eq!(
        unit_pattern_of(&template),
        json!({ "pattern": "panel", "params": { "roleTasks": { "chair": "TASK for: {objective}" } } })
    );
    assert_eq!(
        unit_pattern_of(&json!({ "capability": "docs:write" })),
        json!("solo")
    );
    assert_eq!(
        unit_pattern_of(&json!({ "pattern": "reviewed" })),
        json!("reviewed")
    );
}

#[test]
fn a_panel_unit_pins_each_seat_persona_and_the_run_settings_fold_after_them() {
    let loop_of = |p: Option<&str>| (p == Some("panel")).then(|| "panel".to_string());
    let unit = json!({ "id": "u", "template": { "pattern": "panel" } });
    let personas = [json!({ "seat": "m1", "name": "skeptic", "digest": "d", "text": "t" })];
    let effort = json!("high");
    let account = json!("openai/work");
    let got = unit_overrides_of(
        &unit,
        &personas,
        RunSettings {
            effort: Some(&effort),
            timeout_ms: None,
            account: Some(&account),
        },
        &loop_of,
    );
    assert_eq!(got[0]["scope"], json!({ "unit": "u", "seat": "m1" }));
    assert_eq!(
        got[0]["personaPin"],
        json!({ "name": "skeptic", "digest": "d", "text": "t" })
    );
    assert_eq!(got[0]["reasoningEffort"], json!("high"));
    assert!(got.iter().any(|o| o.get("scope").is_none()
        && o["account"] == json!("openai/work")
        && o["origin"] == json!("workflow")));
    let solo = unit_overrides_of(
        &json!({ "id": "u", "template": {} }),
        &personas,
        RunSettings::default(),
        &loop_of,
    );
    assert!(solo.is_empty(), "a seat persona binds panel units only");
}

#[test]
fn a_writing_unit_starts_from_the_nearest_writer_it_builds_on_and_two_unchained_writers_are_refused(
) {
    let w = |id: &str| json!({ "id": id, "template": { "writes": ["src/"] } });
    let chained = case_workflow(json!([
        { "id": "a", "units": [w("ua")] }, { "id": "read", "dependsOn": ["a"] },
        { "id": "b", "dependsOn": ["read"], "units": [w("ub")] },
    ]));
    assert_eq!(
        single_write_base_of(&chained, "b"),
        Some(WriteBase {
            step_id: "a".into(),
            unit_id: "ua".into()
        })
    );
    assert!(assert_write_chains(&chained).is_ok());
    let forked = case_workflow(json!([
        { "id": "a", "units": [w("ua")] }, { "id": "b", "units": [w("ub")] },
        { "id": "c", "dependsOn": ["a", "b"], "units": [w("uc")] },
    ]));
    assert_eq!(single_write_base_of(&forked, "c"), None);
    let refused = assert_write_chains(&forked).unwrap_err();
    assert!(
        refused.contains("unit \"uc\" writes and builds on more than one writing unit (ua, ub)"),
        "{refused}"
    );
}
