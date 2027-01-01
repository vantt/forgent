//! Schema wiring proofs: help owns each verb's flags and description; documented refusals must have
//! a constructor on that verb's path, not merely an entry in the model's refusal registry.
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn source(path: &str) -> String {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap()
}

fn contract(name: &str) -> Value {
    serde_json::from_str(&source(&format!("packages/work-item/contracts/{name}"))).unwrap()
}

#[test]
fn schema_flags_and_descriptions_equal_the_manifest_used_by_help() {
    // routing.rs checks routed verbs; this proof checks schema coverage and per-verb parameters.
    let schema = contract("backlog-door.v1.json");
    let manifest: Value = serde_json::from_str(&source(
        "packages/host-runtime/contracts/command-manifest.json",
    ))
    .unwrap();
    let backlog = manifest["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|command| command["name"] == "backlog")
        .unwrap();
    assert_eq!(
        schema["commonFlags"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        vec!["--json"]
    );
    assert_eq!(
        schema["verbs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|verb| verb["verb"].as_str().unwrap())
            .collect::<BTreeSet<_>>(),
        backlog["subcommands"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        "schema verbs must equal help's backlog subcommands"
    );
    for verb in schema["verbs"].as_array().unwrap() {
        let name = verb["verb"].as_str().unwrap();
        let help = &backlog["subcommands"][name];
        assert_eq!(
            verb["description"], help["description"],
            "{name}: description"
        );
        let flags: Map<String, Value> = help["parameters"]["properties"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(flag, definition)| (format!("--{flag}"), definition.clone()))
            .collect();
        assert_eq!(
            verb["arguments"],
            Value::Object(flags),
            "{name}: flags, types and descriptions"
        );
        assert_eq!(
            verb["required"], help["parameters"]["required"],
            "{name}: required flags"
        );
    }
}

// Extract one function (including its closures), using its own closing indentation. This deliberately
// checks constructor sites rather than comments or arbitrary occurrences of a registered code string.
fn function(path: &str, name: &str) -> String {
    let text = source(path);
    let start = text
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("{path}: missing function {name}"));
    let line = text[..start].rfind('\n').map_or(0, |n| n + 1);
    let indent: String = text[line..].chars().take_while(|c| *c == ' ').collect();
    let end = text[start..]
        .find(&format!("\n{indent}}}"))
        .unwrap_or_else(|| panic!("{path}: missing end of {name}"));
    text[start..start + end].to_owned()
}

fn constructors(text: &str) -> BTreeSet<String> {
    // Host refusals are defined at their literal constructor sites, not in the model registry.
    // `refusal(` is the checkpoint's own constructor (`wiring/backlog_checkpoint.rs`).
    // `refused(` is the print's (`wiring/backlog_print.rs`).
    let mut codes: BTreeSet<String> = ["Refusal::new(", "code:", "refusal(", "refused("]
        .into_iter()
        .flat_map(|marker| text.split(marker).skip(1))
        .filter_map(|tail| tail.trim_start().strip_prefix('"'))
        .map(|tail| tail.split('"').next().unwrap().to_owned())
        .collect();
    // PortfolioRefusal variants acquire their code through thiserror's Display and From<...>.
    // Require both the declared error prefix and a variant constructor on the recorded path.
    let portfolio = source("apps/fgos/src/wiring/portfolio.rs");
    let mut lines = portfolio.lines();
    while let Some(line) = lines.next() {
        if let Some(error) = line.trim().strip_prefix("#[error(\"") {
            if let Some((code, _)) = error.split_once(": ") {
                let variant = lines.next().unwrap().trim().split('(').next().unwrap();
                if text.contains(&format!("PortfolioRefusal::{variant}(")) {
                    codes.insert(code.to_owned());
                }
            }
        }
    }
    codes
}

#[test]
fn every_refusal_code_the_schema_names_is_registered() {
    // The model registry includes future and field-verdict codes; membership alone proved too little.
    // Keep the paths explicit: importing a field refusal is a successful answer, not a door refusal.
    const DOOR: &str = "apps/fgos/src/wiring/backlog_door.rs";
    const HOST: &str = "apps/fgos/src/wiring/backlog_host.rs";
    const ORIGIN: &str = "apps/fgos/src/wiring/origin_ref.rs";
    const PORTFOLIO: &str = "apps/fgos/src/wiring/portfolio.rs";
    const CHECKS: &str = "packages/work-item/rust/src/model/checks.rs";
    const VALUE: &str = "packages/work-item/rust/src/model/value.rs";
    const STAGE: &str = "packages/work-item/rust/src/model/stage.rs";
    const ARTIFACT: &str = "packages/work-item/rust/src/model/artifact.rs";
    const LAYER: &str = "packages/work-item/rust/src/model/layer.rs";
    const ITEM: &str = "packages/work-item/rust/src/render/item.rs";
    const CHECKPOINT: &str = "apps/fgos/src/wiring/backlog_checkpoint.rs";
    const PRINT: &str = "apps/fgos/src/wiring/backlog_print.rs";
    let schema = contract("backlog-door.v1.json");
    let registry = contract("work-item-refusals.v1.json");
    let model_codes: BTreeSet<&str> = registry["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["code"].as_str().unwrap())
        .collect();
    let host_codes = constructors(&format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        source(DOOR),
        source(ORIGIN),
        source(HOST),
        source(PORTFOLIO),
        source(CHECKPOINT),
        source(PRINT)
    ));
    for verb in schema["verbs"].as_array().unwrap() {
        let name = verb["verb"].as_str().unwrap();
        // The checkpoint and the print are not door calls: their refusals sit on their own paths.
        let mut paths = if matches!(name, "checkpoint" | "print") {
            Vec::new()
        } else {
            vec![(DOOR, name)]
        };
        if !matches!(name, "show" | "query" | "checkpoint" | "print") {
            paths.extend([
                (PORTFOLIO, "resolve_caller"),
                (HOST, "serialize_write"),
                (HOST, "hold"),
            ]);
        }
        if matches!(name, "set" | "link" | "import") {
            paths.extend([
                (DOOR, "append_all"),
                (DOOR, "envelope"),
                (CHECKS, "check_base_version"),
                (CHECKS, "check_idempotency"),
            ]);
        }
        if name == "set" {
            paths.extend([
                (DOOR, "set_text"),
                (DOOR, "given_text"),
                (DOOR, "closed_fences"),
                (HOST, "text_write"),
                (HOST, "row_file_body"),
            ]);
        }
        match name {
            "add" => paths.extend([
                (PORTFOLIO, "add_backlog_row"),
                (PORTFOLIO, "add_row"),
                (PORTFOLIO, "read_row_text"),
                (PORTFOLIO, "read_value_block"),
                (PORTFOLIO, "read_request_input"),
                (PORTFOLIO, "format_backlog_item"),
                (PORTFOLIO, "render_backlog_item"),
                (CHECKS, "check_classification"),
                (VALUE, "check_value_facts"),
                (STAGE, "not_derivable"),
            ]),
            "set" => paths.extend([
                (HOST, "check_ready"),
                (HOST, "serve_call"),
                (DOOR, "item_parts<'f>"),
                (HOST, "plan_at_tip"),
                (DOOR, "judge_close"),
                (DOOR, "set_artifact"),
                (DOOR, "set_artifact_hosts"),
                (DOOR, "check_hosts"),
                (ARTIFACT, "check_artifact_status"),
                (CHECKS, "check_item_exists"),
                (CHECKS, "check_classification"),
                (CHECKS, "check_goal_target"),
                (CHECKS, "check_is_goal"),
                (CHECKS, "check_strategic_theme"),
                (VALUE, "check_value_facts"),
                (STAGE, "check_ceiling"),
                (STAGE, "derive_stage"),
                (STAGE, "not_derivable"),
                (LAYER, "check_layer_c"),
            ]),
            "link" => paths.extend([
                (CHECKS, "check_item_exists"),
                (CHECKS, "check_accept"),
                (CHECKS, "check_link"),
                (CHECKS, "check_not_self"),
            ]),
            "query" => paths.extend([(CHECKS, "check_item_exists"), (DOOR, "query_ordered")]),
            "import" => paths.extend([
                (HOST, "run_call"),
                (DOOR, "import_new"),
                (DOOR, "closed_fences"),
                (ITEM, "item_of_text"),
                (ITEM, "refuse_by_hand"),
                (CHECKS, "check_item_exists"),
                (CHECKS, "check_classification"),
                (CHECKS, "check_link"),
                (STAGE, "check_ceiling"),
                (STAGE, "not_derivable"),
                (LAYER, "check_layer_c"),
            ]),
            "claim" => paths.extend([
                (HOST, "serve_call"),
                (DOOR, "advance"),
                (DOOR, "handoff"),
                (DOOR, "take_over"),
                (HOST, "standing_of"),
                (DOOR, "release"),
                (DOOR, "record_claim"),
                (DOOR, "claim_deviation"),
                (DOOR, "refuse_held"),
                (ORIGIN, "git_error"),
                (DOOR, "holder_at"),
                (ORIGIN, "read"),
                (ORIGIN, "read_advertised"),
                (ORIGIN, "publish"),
                (ORIGIN, "publish_signed"),
                (DOOR, "check_claim_kept"),
                (ORIGIN, "check_signature"),
                ("packages/work-item/rust/src/lib.rs", "claim_lost"),
                (DOOR, "publish"),
                (DOOR, "delete"),
                (DOOR, "create"),
                (DOOR, "append_all"),
                (DOOR, "envelope"),
                (CHECKS, "check_base_version"),
                (CHECKS, "check_idempotency"),
                (
                    "packages/work-item/rust/src/model/artifact.rs",
                    "check_claim_fact_path",
                ),
            ]),
            "show" => paths.extend([(DOOR, "show_over"), (HOST, "row_file_body")]),
            "checkpoint" => paths.extend([
                (CHECKPOINT, "under_slot"),
                (CHECKPOINT, "render"),
                (CHECKPOINT, "open_record"),
                (CHECKPOINT, "checkpoint_load"),
            ]),
            "print" => paths.extend(
                [
                    "run",
                    "door_refusal",
                    "print",
                    "open",
                    "target",
                    "fetch",
                    "git_failed",
                    "lock",
                    "record_positions",
                    "in_worktree",
                    "write_failed",
                    "row_files",
                    "render",
                    "last_print",
                    "commit",
                    "repo_at",
                    "land_print",
                ]
                .map(|function| (PRINT, function)),
            ),
            _ => panic!("no refusal path recorded for {name}"),
        }
        let used = paths
            .into_iter()
            .map(|(path, name)| function(path, name))
            .collect::<Vec<_>>()
            .join("\n");
        let literals = constructors(&used);
        for code in verb["refusals"].as_array().unwrap() {
            let code = code.as_str().unwrap();
            assert!(
                model_codes.contains(code) || host_codes.contains(code),
                "{name}: unregistered refusal {code}"
            );
            let constant = format!(
                "Refusal::new(code::{})",
                code.replace('-', "_").to_uppercase()
            );
            // A constant must also exist in the model, and its value must really be this code.
            let definition = format!(
                "pub const {}: &str = \"{code}\";",
                code.replace('-', "_").to_uppercase()
            );
            let uses_constant = used.contains(&constant)
                && source("packages/work-item/rust/src/model/refusal.rs").contains(&definition);
            assert!(
                literals.contains(code) || uses_constant,
                "{name}: {code} is registered but has no refusal constructor on its door path"
            );
        }
    }
}
