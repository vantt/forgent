//! The plan lint's owning proof: it replays `packages/execution/contracts/plan-lint/vectors.v1.json`, the answers the
//! Node lint gave (moved from `test/report/capability-plan-lint.test.mjs`), with the machine's tool and pattern
//! answers the vector recorded. The few cases no vector holds (a YAML block that does not parse, a CRLF plan) are
//! below it.

use fgos_execution::plan_lint::{lint_phase, lint_plan, render, with_descriptions, LintHost};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::PathBuf;

struct Recorded {
    unserved: HashSet<String>,
    patterns: HashSet<String>,
}

impl LintHost for Recorded {
    fn unserved(&self, capability: &str) -> bool {
        self.unserved.contains(capability)
    }
    fn known_pattern(&self, name: &str) -> bool {
        self.patterns.contains(name)
    }
}

fn strings(value: &Value) -> HashSet<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn plan_lint_answers_every_recorded_vector_as_the_node_lint_did() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contracts/plan-lint/vectors.v1.json");
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let vectors = doc["vectors"].as_array().unwrap();
    assert!(vectors.len() >= 50, "{} vectors", vectors.len());
    for (index, vector) in vectors.iter().enumerate() {
        let host = Recorded {
            unserved: strings(&vector["unserved"]),
            patterns: strings(&vector["knownPatterns"]),
        };
        let text = vector["text"].as_str().unwrap();
        let cell = vector["cellId"].as_str();
        let answer = match vector["mode"].as_str().unwrap() {
            "plan" => lint_plan(text, cell, &host),
            _ => lint_phase(text, cell, &host).unwrap(),
        };
        assert_eq!(answer.to_json(), vector["answer"], "vector {index}: {text}");
    }
}

fn none() -> Recorded {
    Recorded {
        unserved: HashSet::new(),
        patterns: HashSet::new(),
    }
}

#[test]
fn a_phase_unit_block_that_is_not_yaml_is_a_hard_syntax_error() {
    let answer = lint_phase("- unit: broken\n  writes: [a, b\n", None, &none()).unwrap();
    assert!(!answer.ok);
    assert_eq!(answer.findings[0]["code"], "unit.syntax-error");
    assert_eq!(answer.findings[0]["line"], 1);
}

#[test]
fn a_crlf_plan_is_read_like_its_lf_twin() {
    let lf = lint_plan(
        "- unit: apply\n  capability: Code Implement\n",
        None,
        &none(),
    );
    let crlf = lint_plan(
        "- unit: apply\r\n  capability: Code Implement\r\n",
        None,
        &none(),
    );
    assert_eq!(crlf, lf);
    assert_eq!(lf.findings[0]["code"], "capability.invalid-shape");
}

#[test]
fn the_readable_report_lists_each_unit_with_its_description_then_the_findings() {
    let units = [
        json!({ "unit": "apply", "capability": "code:implement", "source": "unit-block", "description": "coding implementation" }),
    ];
    let findings = [
        json!({ "line": null, "severity": "hard", "code": "capability.undeclared", "message": "m" }),
    ];
    let text = render("plan.md", false, &units, &findings);
    assert_eq!(
        text,
        "fgos plan-lint: plan.md\nFAILED -- hard findings present\n\n[unit-block] apply :: code:implement -- coding implementation\n\nFindings:\n  HARD capability.undeclared (line -): m\n"
    );
}

#[test]
fn a_unit_is_described_by_its_exact_entry_else_its_prefix_entry() {
    let runner = json!({ "capabilities": {
        "code:implement": { "description": "implement" },
        "code:*": { "description": "code work" },
        "code:debug": { "description": null },
        "review": {}
    } });
    let units = [
        json!({ "capability": "code:implement" }),
        json!({ "capability": "code:debug" }),
        json!({ "capability": "review" }),
        json!({ "capability": null }),
    ];
    let described: Vec<Value> = with_descriptions(&units, &runner)
        .into_iter()
        .map(|u| u["description"].clone())
        .collect();
    assert_eq!(
        described,
        vec![
            json!("implement"),
            json!("code work"),
            Value::Null,
            Value::Null
        ]
    );
}
