//! The backlog door schema (`packages/work-item/contracts/backlog-door.v1.json`) must not drift from the door:
//! its verb list is the one the CLI routes, and every refusal code it names is a registered work-item refusal.
#[allow(dead_code)]
#[path = "../src/wiring/authority_model_dir.rs"]
mod authority_model_dir;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn contract(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/work-item/contracts")
        .join(name);
    serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap()
}

#[test]
fn schema_verbs_equal_the_verbs_the_backlog_door_routes() {
    let schema = contract("backlog-door.v1.json");
    let mut schema_verbs: Vec<&str> = schema["verbs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["verb"].as_str().unwrap())
        .collect();
    schema_verbs.sort_unstable();
    let mut door_verbs: Vec<&str> = portfolio::BACKLOG_SUBCOMMANDS.to_vec();
    door_verbs.sort_unstable();
    assert_eq!(schema_verbs, door_verbs);
}

#[test]
fn every_refusal_code_the_schema_names_is_registered() {
    let schema = contract("backlog-door.v1.json");
    let registry = contract("work-item-refusals.v1.json");
    let known: BTreeSet<&str> = registry["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["code"].as_str().unwrap())
        .collect();
    for verb in schema["verbs"].as_array().unwrap() {
        for code in verb["refusals"].as_array().into_iter().flatten() {
            let code = code.as_str().unwrap();
            assert!(
                known.contains(code),
                "verb {} names unregistered refusal {code}",
                verb["verb"]
            );
        }
    }
}
