//! The definition kernel replays the answers the Node kernel gave (`packages/workflow/contracts/definition/`): every
//! normalized definition byte for byte as `JSON.stringify` wrote it, and every refusal by class and sentence.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use fgos_execution::js;
use fgos_workflow::definition::seats::{
    expand_workflow_seats, normalize_seats, seated_panel_units, SeatOptions,
};
use fgos_workflow::definition::units::translate_units_to_workflow;
use fgos_workflow::definition::{
    json_sha256, validate_workflow, validate_workflow_checked, workflow_catalog, CatalogEntry,
    DefinitionError, Source,
};
use serde_json::{json, Map, Value};

fn vectors(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../contracts/definition")
        .join(name);
    serde_json::from_str(&fs::read_to_string(&path).expect("the vectors are readable"))
        .expect("the vectors are JSON")
}

fn cases(file: &Value) -> &Vec<Value> {
    file["cases"].as_array().expect("cases")
}

fn error_json(error: &DefinitionError) -> Value {
    json!({ "name": error.class.name(), "message": error.message })
}

/// The answer as the vectors write it: `{ ok }`, `{ okSha256 }` for a large one, or `{ error }`.
fn answer(result: Result<Value, DefinitionError>, expected: &Value) -> Value {
    match result {
        Ok(value) if expected.get("okSha256").is_some() => {
            json!({ "okSha256": json_sha256(&value) })
        }
        Ok(value) => json!({ "ok": value }),
        Err(error) => json!({ "error": error_json(&error) }),
    }
}

fn expected_answer(case: &Value) -> Value {
    let mut out = Map::new();
    for key in ["ok", "okSha256", "error"] {
        if let Some(value) = case.get(key) {
            out.insert(key.into(), value.clone());
        }
    }
    Value::Object(out)
}

/// Every case whose answer differs, as `(index, expected, actual)` text; empty when all agree.
struct Mismatches(Vec<String>);

impl Mismatches {
    fn check(&mut self, index: usize, expected: &Value, actual: &Value) {
        let (expected, actual) = (js::json(expected), js::json(actual));
        if expected != actual {
            self.0.push(format!(
                "case {index}:\n  expected {}\n  actual   {}",
                clip(&expected),
                clip(&actual)
            ));
        }
    }
    fn assert_none(self, what: &str, total: usize) {
        assert!(
            self.0.is_empty(),
            "{} of {total} {what} vectors differ:\n{}",
            self.0.len(),
            self.0
                .iter()
                .take(8)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

fn clip(text: &str) -> String {
    if text.len() > 600 {
        format!("{}...", &text[..text.floor_char_boundary(600)])
    } else {
        text.to_string()
    }
}

#[test]
fn every_definition_the_node_kernel_validated_normalizes_and_refuses_the_same() {
    let file = vectors("validate.v1.json");
    let mut mismatches = Mismatches(Vec::new());
    for (index, case) in cases(&file).iter().enumerate() {
        let source = Source::from_option(case["source"].as_str());
        let result = if case["checked"] == true {
            validate_workflow_checked(&case["raw"], source)
        } else {
            validate_workflow(&case["raw"], source)
        };
        mismatches.check(index, &expected_answer(case), &answer(result, case));
    }
    mismatches.assert_none("validate", cases(&file).len());
}

fn loop_table(case: &Value) -> HashMap<String, String> {
    case["loops"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(pattern, lp)| lp.as_str().map(|lp| (pattern.clone(), lp.to_string())))
        .collect()
}

#[test]
fn every_seat_list_and_expansion_answers_as_the_node_kernel_did() {
    let file = vectors("seats.v1.json");
    let mut mismatches = Mismatches(Vec::new());
    for (index, case) in cases(&file).iter().enumerate() {
        let loops = loop_table(case);
        let loop_of = |pattern: Option<&str>| pattern.and_then(|p| loops.get(p).cloned());
        let actual = match case["kind"].as_str() {
            Some("normalizeSeats") => match normalize_seats(&case["given"]) {
                Ok(seats) => json!({ "ok": seats }),
                Err(error) => json!({ "error": error_json(&error) }),
            },
            Some("expandSeats") => {
                let refs: Vec<String> = case["options"]["contextRefs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|r| r.as_str().map(str::to_string))
                    .collect();
                let personas = case["options"]["personas"]
                    .as_object()
                    .cloned()
                    .unwrap_or_default();
                let options = SeatOptions {
                    context_refs: &refs,
                    personas: &personas,
                    loop_of: &loop_of,
                };
                match expand_workflow_seats(&case["base"], &case["seats"], &options) {
                    Ok(expansion) => json!({ "ok": {
                        "provenance": expansion.provenance,
                        "workflowSha256": json_sha256(&expansion.workflow),
                    } }),
                    Err(error) => json!({ "error": error_json(&error) }),
                }
            }
            Some("seatedPanelUnits") => {
                let units = Value::Array(seated_panel_units(&case["workflow"], &loop_of));
                answer(Ok(units), case)
            }
            other => panic!("unknown seats vector kind {other:?}"),
        };
        mismatches.check(index, &expected_answer(case), &actual);
    }
    mismatches.assert_none("seats", cases(&file).len());
}

fn with_placeholder(value: &Value, path: &Path, placeholder: &str) -> Value {
    let text = serde_json::to_string(value).expect("JSON");
    let shown = serde_json::to_string(&path.display().to_string()).expect("JSON");
    let shown = &shown[1..shown.len() - 1];
    serde_json::from_str(&text.replace(shown, placeholder)).expect("JSON")
}

#[test]
fn every_units_file_translates_as_the_node_kernel_did() {
    let file = vectors("units.v1.json");
    let mut mismatches = Mismatches(Vec::new());
    let mut replayed = 0;
    for (index, case) in cases(&file).iter().enumerate() {
        let Some(text) = case["text"].as_str() else {
            continue;
        };
        replayed += 1;
        let dir = tempfile::tempdir().expect("a temporary directory");
        let path = dir
            .path()
            .join(case["fileName"].as_str().expect("fileName"));
        fs::write(&path, text).expect("the units file is written");
        let actual = match translate_units_to_workflow(&path) {
            Ok(workflow) => json!({ "ok": workflow }),
            Err(error) => json!({ "error": error_json(&error) }),
        };
        let actual = with_placeholder(&actual, &path, "<FILE>");
        mismatches.check(index, &expected_answer(case), &actual);
    }
    assert!(replayed > 20, "the units vectors carry their texts");
    mismatches.assert_none("units", cases(&file).len());
}

/// Lay out the files a recorded root held: a name ending in `/` is a directory, a file names its text's digest.
fn materialize(snap: &Value, files: &Value) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temporary root");
    let mut names: Vec<(&String, &Value)> = snap.as_object().expect("a snapshot").iter().collect();
    names.sort_by_key(|(name, _)| name.len());
    for (name, digest) in names {
        let path = dir.path().join(name.trim_end_matches('/'));
        if name.ends_with('/') {
            fs::create_dir_all(&path).expect("a directory");
        } else {
            fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
            let text = files[digest.as_str().expect("a digest")]
                .as_str()
                .expect("a recorded text");
            fs::write(&path, text).expect("a file");
        }
    }
    dir
}

/// A `.json` definition that does not parse is named by the JSON parser's own reason, which V8 and serde word
/// differently; everything up to the reason must agree.
fn json_parse_reason_cut(answer: &Value) -> Value {
    let mut answer = answer.clone();
    if let Some(lines) = answer["ok"]["unreadable"].as_array_mut() {
        for line in lines {
            let text = line.as_str().unwrap_or_default();
            const MARK: &str = ".json: cannot be parsed: ";
            if let Some(at) = text.find(MARK) {
                *line = Value::String(text[..at + MARK.len()].to_string());
            }
        }
    }
    answer
}

fn shown(path: Option<&PathBuf>) -> Value {
    path.map_or(Value::Null, |p| Value::String(p.display().to_string()))
}

fn entry_json(entry: &CatalogEntry) -> Value {
    json!({
        "id": entry.id,
        "source": {
            "root": entry.source.root.name(),
            "sourcePath": entry.source.source_path.display().to_string(),
            "workflowDir": shown(entry.source.workflow_dir.as_ref()),
            "owningDomain": entry.source.owning_domain,
        },
        "overridesShipped": entry.overrides_shipped,
        "workflowSha256": json_sha256(&entry.workflow),
        "rawSha256": json_sha256(&entry.raw),
    })
}

#[test]
fn every_catalog_the_node_loader_walked_lists_the_same_definitions_and_problems() {
    let file = vectors("catalog.v1.json");
    let files = &file["files"];
    let mut mismatches = Mismatches(Vec::new());
    for (index, case) in cases(&file).iter().enumerate() {
        let snap = &case["snap"];
        let project = snap["project"]
            .is_object()
            .then(|| materialize(&snap["project"], files));
        let payload = snap["payload"]
            .is_object()
            .then(|| materialize(&snap["payload"], files));
        let project_root = project.as_ref().map(|d| d.path().to_path_buf());
        let payload_root = match (&payload, &project_root) {
            (Some(p), _) => p.path().to_path_buf(),
            (None, Some(project)) => project.clone(),
            (None, None) => panic!("case {index} has no root"),
        };
        let mut unreadable = Vec::new();
        let collect = case["collect"] == true;
        let result = workflow_catalog(
            project_root.as_deref(),
            &payload_root,
            collect.then_some(&mut unreadable),
        );
        let mut actual = match result {
            Ok(entries) => json!({ "ok": {
                "entries": entries.iter().map(entry_json).collect::<Vec<_>>(),
                "unreadable": if collect { json!(unreadable) } else { Value::Null },
            } }),
            Err(error) => json!({ "error": error_json(&error) }),
        };
        if let Some(project) = &project_root {
            actual = with_placeholder(&actual, project, "<project>");
        }
        actual = with_placeholder(&actual, &payload_root, "<payload>");
        mismatches.check(
            index,
            &json_parse_reason_cut(&expected_answer(case)),
            &json_parse_reason_cut(&actual),
        );
    }
    mismatches.assert_none("catalog", cases(&file).len());
}
