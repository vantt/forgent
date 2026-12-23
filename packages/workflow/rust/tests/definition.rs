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
    let replaced: Value = serde_json::from_str(&text.replace(shown, placeholder)).expect("JSON");
    slashed_under(replaced, placeholder)
}

/// The vectors spell every path under a placeholder with `/`; a Windows path under it keeps its `\` until here,
/// whether the string is the path or a message that quotes it.
fn slashed_under(value: Value, placeholder: &str) -> Value {
    match value {
        Value::String(text) if cfg!(windows) && text.contains(placeholder) => {
            let mut out = String::new();
            let mut rest = text.as_str();
            while let Some(at) = rest.find(placeholder) {
                let (before, from) = rest.split_at(at);
                out.push_str(before);
                // The path runs to the quote that closes it, or to the end of the string.
                let end = from.find('"').unwrap_or(from.len());
                out.push_str(&from[..end].replace('\\', "/"));
                rest = &from[end..];
            }
            out.push_str(rest);
            Value::String(out)
        }
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|v| slashed_under(v, placeholder))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (k, slashed_under(v, placeholder)))
                .collect(),
        ),
        other => other,
    }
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

// ---- the shipped definitions ---------------------------------------------------------------------------------------
//
// The vectors above freeze answers; the tests below read the live catalog of this repository, so an edit to a shipped
// workflow file that breaks one of its stated properties fails here.

/// The repository whose `domains/*/workflows/` ship (the crate sits at `packages/workflow/rust`).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The live catalog, every file of it read, parsed and validated with no problem.
fn shipped() -> Vec<CatalogEntry> {
    let root = repo_root();
    let mut unreadable = Vec::new();
    let entries = workflow_catalog(None, &root, Some(&mut unreadable)).expect("the catalog walks");
    assert!(
        unreadable.is_empty(),
        "unreadable shipped workflows: {unreadable:?}"
    );
    entries
}

fn shipped_workflow(id: &str) -> Value {
    shipped()
        .into_iter()
        .find(|entry| entry.id == id)
        .unwrap_or_else(|| panic!("{id} is in the catalog"))
        .workflow
}

/// The sample domain the engine behaviour is proved with, so an edit to a shipped workflow turns no engine test red.
fn fixtures_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn sample_catalog() -> Vec<CatalogEntry> {
    workflow_catalog(None, &fixtures_root(), None).expect("the sample catalog walks")
}

fn sample_workflow(id: &str) -> Value {
    sample_catalog()
        .into_iter()
        .find(|entry| entry.id == id)
        .unwrap_or_else(|| panic!("{id} is a sample workflow"))
        .workflow
}

fn steps_of(workflow: &Value) -> &Vec<Value> {
    workflow["steps"].as_array().expect("steps")
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| item["id"].as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn units_of(workflow: &Value) -> Vec<&Value> {
    steps_of(workflow)
        .iter()
        .flat_map(|step| step["units"].as_array().into_iter().flatten())
        .collect()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|v| v.as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// `[stepId, unit0 capability, unit0 pattern]` of every step, and each step's dependsOn.
fn chain(workflow: &Value) -> (Vec<String>, Vec<Vec<String>>) {
    let steps = steps_of(workflow);
    (
        steps
            .iter()
            .map(|s| s["id"].as_str().unwrap().to_string())
            .collect(),
        steps.iter().map(|s| strings(&s["dependsOn"])).collect(),
    )
}

fn first_unit(step: &Value) -> &Value {
    &step["units"][0]["template"]
}

#[test]
fn the_shipped_discussion_workflows_declare_their_steps_patterns_and_gates() {
    // delphi: two blind panel rounds, each followed by a solo synthesis; round 2 sees the summary and its own proposal.
    let delphi = shipped_workflow("delphi");
    let (steps, deps) = chain(&delphi);
    assert_eq!(
        steps,
        [
            "blind-proposals",
            "feedback-synthesis",
            "second-round",
            "final-consensus"
        ]
    );
    assert_eq!(
        deps,
        vec![
            vec![],
            vec!["blind-proposals".to_string()],
            vec!["feedback-synthesis".to_string()],
            vec!["second-round".to_string()],
        ]
    );
    let s = steps_of(&delphi);
    for (i, capability, pattern) in [
        (0, "delphi:propose", "panel"),
        (1, "delphi:synthesize", "solo"),
        (2, "delphi:propose", "panel"),
        (3, "delphi:synthesize", "solo"),
    ] {
        assert_eq!(
            first_unit(&s[i])["capability"],
            json!(capability),
            "delphi step {i}"
        );
        assert_eq!(
            first_unit(&s[i])["pattern"],
            json!(pattern),
            "delphi step {i}"
        );
    }
    assert_eq!(
        first_unit(&s[2])["inputs"],
        json!([
            { "step": "feedback-synthesis", "label": "group summary" },
            { "step": "blind-proposals", "sameSeat": true, "label": "your own previous proposal" },
        ])
    );
    assert!(first_unit(&s[3]).get("inputs").is_none());

    // nominal-group: a panel, a solo share, a human gate on the vote, a solo ranking.
    let nominal = shipped_workflow("nominal-group");
    let (steps, deps) = chain(&nominal);
    assert_eq!(
        steps,
        [
            "silent-generation",
            "round-robin-sharing",
            "voting-ranking",
            "final-ranking"
        ]
    );
    assert_eq!(
        deps,
        vec![
            vec![],
            vec!["silent-generation".to_string()],
            vec!["round-robin-sharing".to_string()],
            vec!["voting-ranking".to_string()],
        ]
    );
    let s = steps_of(&nominal);
    assert_eq!(
        first_unit(&s[0])["capability"],
        json!("nominal-group:generate")
    );
    assert_eq!(first_unit(&s[0])["pattern"], json!("panel"));
    assert_eq!(
        first_unit(&s[1])["capability"],
        json!("nominal-group:share")
    );
    assert_eq!(first_unit(&s[1])["pattern"], json!("solo"));
    assert_eq!(
        s[2]["gate"]["kind"],
        json!("human"),
        "voting-ranking declares a human gate"
    );
    assert_eq!(first_unit(&s[3])["capability"], json!("nominal-group:rank"));
    assert_eq!(first_unit(&s[3])["pattern"], json!("solo"));

    // group-cognition: a researcher panel, a judged debate, a solo synthesis.
    let cognition = shipped_workflow("group-cognition");
    let (steps, deps) = chain(&cognition);
    assert_eq!(
        steps,
        ["sense-making", "dialectical-inquiry", "action-synthesis"]
    );
    assert_eq!(
        deps,
        vec![
            vec![],
            vec!["sense-making".to_string()],
            vec!["dialectical-inquiry".to_string()],
        ]
    );
    let s = steps_of(&cognition);
    for (i, capability, pattern) in [
        (0, "group-cognition:explore", "panel"),
        (1, "group-cognition:critique", "debate"),
        (2, "group-cognition:synthesize", "solo"),
    ] {
        assert_eq!(
            first_unit(&s[i])["capability"],
            json!(capability),
            "group-cognition step {i}"
        );
        assert_eq!(
            first_unit(&s[i])["pattern"],
            json!(pattern),
            "group-cognition step {i}"
        );
    }

    // business-discussion: six steps, the fifth a human gate.
    let business = shipped_workflow("business-discussion");
    let (steps, _) = chain(&business);
    assert_eq!(
        steps,
        [
            "framing",
            "perspectives",
            "critique",
            "synthesis",
            "approval",
            "action-plan"
        ]
    );
    assert_eq!(steps_of(&business)[4]["gate"]["kind"], json!("human"));
}

#[test]
fn the_independent_panel_steps_of_the_council_like_workflows_run_blind_and_nothing_else_does() {
    let blind = |id: &str| -> Vec<String> {
        units_of(&shipped_workflow(id))
            .into_iter()
            .filter(|u| u["template"]["blind"] == json!(true))
            .map(|u| u["id"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(blind("delphi"), ["propose-round-1", "propose-round-2"]);
    assert_eq!(blind("nominal-group"), ["generate-ideas"]);
    assert_eq!(blind("group-cognition"), ["sense-making-panel"]);
    assert_eq!(blind("architecture-advisory"), ["shape-proposals"]);
    assert_eq!(blind("business-discussion"), ["explore-perspectives"]);
}

#[test]
fn the_critique_checkers_of_business_discussion_read_the_supplied_artifact_not_the_latest_commit() {
    let workflow = shipped_workflow("business-discussion");
    let unit = units_of(&workflow)
        .into_iter()
        .find(|u| u["id"] == json!("challenge-assumptions"))
        .expect("challenge-assumptions");
    for role in ["reviewer", "red-team"] {
        let text = unit["template"]["params"]["roleTasks"][role]
            .as_str()
            .unwrap_or_else(|| panic!("{role} has a task"));
        for needle in [
            "Context refs",
            "artifact the task names",
            "Do not look at git history unless the task names a commit",
            "{objective}",
        ] {
            assert!(text.contains(needle), "{role} task carries {needle:?}");
        }
    }
}

#[test]
fn the_seven_councils_ship_in_the_council_domain_and_keep_their_workflow_ids() {
    let root = repo_root();
    let catalog = shipped();
    for id in [
        "architecture-advisory",
        "architecture-advisory-reopen",
        "business-discussion",
        "council-lite",
        "delphi",
        "group-cognition",
        "nominal-group",
    ] {
        let entry = catalog
            .iter()
            .find(|e| e.id == id)
            .unwrap_or_else(|| panic!("{id} is in the catalog"));
        assert_eq!(entry.workflow["id"], json!(id));
        assert_eq!(
            entry.source.owning_domain.as_deref(),
            Some("council"),
            "{id}"
        );
        assert_eq!(
            entry.source.source_path.canonicalize().unwrap(),
            root.join("domains/council/workflows")
                .join(format!("{id}.yaml")),
            "{id}"
        );
    }
    assert!(
        !root.join("domains/council/registry.yaml").exists(),
        "council is not a Work domain"
    );
}

#[test]
fn the_advice_skills_route_to_the_named_discussion_workflows() {
    let root = repo_root();
    let read = |rel: &str| fs::read_to_string(root.join(rel)).unwrap_or_else(|_| panic!("{rel}"));
    let advise = read("core/skills/fgos-advise/SKILL.md");
    for id in [
        "delphi",
        "nominal-group",
        "group-cognition",
        "council-lite",
        "business-discussion",
    ] {
        assert!(advise.contains(id), "fgos-advise references {id}");
    }
    assert!(advise.contains("references/request-kinds-and-routes.md"));
    assert!(root
        .join("core/skills/fgos-advise/references/request-kinds-and-routes.md")
        .exists());
    assert!(
        !root.join("core/skills/fgos-panel").exists(),
        "the retired fgos-panel skill stays gone"
    );
    for old in [
        "core.coordination-protocol.deliberation-delphi-chain",
        "core.coordination-protocol.deliberation-nominal-group-chain",
    ] {
        assert!(!advise.contains(old), "fgos-advise does not route to {old}");
    }
    let thinking = read("core/skills/fgos-group-thinking/SKILL.md");
    for needle in [
        "delphi",
        "nominal-group",
        "group-cognition",
        "council-lite",
        "business-discussion",
        "fgos workflow start",
    ] {
        assert!(
            thinking.contains(needle),
            "fgos-group-thinking references {needle}"
        );
    }
}

/// The council workflows (the Node test's "core workflows": every file of `domains/council/workflows/`).
fn councils() -> Vec<Value> {
    shipped()
        .into_iter()
        .filter(|e| e.source.owning_domain.as_deref() == Some("council"))
        .map(|e| e.workflow)
        .collect()
}

fn shipped_loop_of(pattern: Option<&str>) -> Option<String> {
    let catalog = fgos_config::standard::shipped_runner_catalog();
    fgos_execution::patterns::loop_of(pattern.map(|p| json!(p)).as_ref(), Some(&catalog))
}

fn is_multi_seat(unit: &Value) -> bool {
    let pattern = unit["template"]["pattern"].as_str();
    let looped = shipped_loop_of(pattern).or_else(|| pattern.map(str::to_string));
    matches!(looped.as_deref(), Some("panel" | "debate"))
}

#[test]
fn every_panel_and_debate_unit_of_every_council_declares_explicit_seats_and_its_role_tasks_name_them(
) {
    let mut seen = 0;
    for workflow in councils() {
        let id = workflow["id"].as_str().unwrap().to_string();
        for unit in units_of(&workflow) {
            let template = &unit["template"];
            let at = format!("{id}/{}", unit["id"].as_str().unwrap());
            if is_multi_seat(unit) {
                seen += 1;
                let seats = template["seats"].as_array().map_or(0, Vec::len);
                assert!(seats >= 3, "{at} declares seats");
                for key in ["members", "role", "synthesizeRole"] {
                    assert!(
                        template["params"].get(key).is_none_or(Value::is_null),
                        "{at} carries no params.{key}"
                    );
                }
            }
            // roleTasks are keyed by declared seats (or the synthesizer).
            if let (Some(tasks), Some(seats)) = (
                template["params"]["roleTasks"].as_object(),
                template["seats"].as_array(),
            ) {
                let mut known: Vec<&str> =
                    seats.iter().filter_map(|s| s["seat"].as_str()).collect();
                known.push("synthesizer");
                for key in tasks.keys() {
                    assert!(
                        known.contains(&key.as_str()),
                        "{at} roleTasks.{key} names a declared seat"
                    );
                }
            }
        }
    }
    assert_eq!(
        seen, 8,
        "architecture-advisory, nominal-group, group-cognition (panel and debate), council-lite, business-discussion, delphi twice"
    );
}

#[test]
fn architecture_advisory_seats_its_lenses_with_a_frontier_system_seat_and_group_cognition_a_flagship_judge(
) {
    let architecture = shipped_workflow("architecture-advisory");
    let shape = units_of(&architecture)
        .into_iter()
        .find(|u| u["id"] == json!("shape-proposals"))
        .expect("shape-proposals");
    let seats: Vec<Value> = shape["template"]["seats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            json!([
                s["seat"],
                s["role"],
                s.get("tier").cloned().unwrap_or(Value::Null)
            ])
        })
        .collect();
    assert_eq!(
        Value::Array(seats),
        json!([
            ["system", "producer", "frontier"],
            ["alternative", "producer", null],
            ["constraint", "producer", null],
            ["synthesis", "synthesizer", null],
        ])
    );
    let tasks: Vec<&String> = shape["template"]["params"]["roleTasks"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(tasks, ["system", "alternative", "constraint"]);

    let cognition = shipped_workflow("group-cognition");
    let debate = units_of(&cognition)
        .into_iter()
        .find(|u| u["template"]["pattern"] == json!("debate"))
        .expect("a debate unit");
    assert_eq!(
        debate["template"]["seats"],
        json!([
            { "seat": "thesis", "role": "producer" },
            { "seat": "antithesis", "role": "producer" },
            { "seat": "judge", "role": "judge", "tier": "flagship" },
        ])
    );
}

#[test]
fn seats_reseat_only_the_generic_member_seats_of_a_shipped_council_and_leave_curated_lenses_alone()
{
    let loop_of = shipped_loop_of;
    let personas = Map::new();
    let options = SeatOptions {
        context_refs: &[],
        personas: &personas,
        loop_of: &loop_of,
    };
    let generic = shipped_workflow("group-cognition");
    let expanded = expand_workflow_seats(
        &generic,
        &json!(["first lens", "second lens", "third lens", "fourth lens"]),
        &options,
    )
    .expect("generic seats re-seat");
    let panel = units_of(&expanded.workflow)
        .into_iter()
        .find(|u| u["template"]["pattern"] == json!("panel"))
        .expect("a panel unit");
    let seats: Vec<&str> = panel["template"]["seats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["seat"].as_str().unwrap())
        .collect();
    assert_eq!(
        seats,
        ["member-1", "member-2", "member-3", "member-4", "synthesis"]
    );
    assert!(panel["template"]["params"]["roleTasks"]["member-4"]
        .as_str()
        .unwrap()
        .contains("fourth lens"));
    assert_eq!(
        expanded.provenance["seats"].as_array().map(Vec::len),
        Some(4)
    );

    let curated = shipped_workflow("architecture-advisory");
    let refused = expand_workflow_seats(&curated, &json!(["a lens", "b lens"]), &options)
        .err()
        .expect("a curated panel is refused");
    assert!(
        refused.message.contains("fixes its own seats"),
        "{}",
        refused.message
    );
}

// ---- the guide each shipped workflow carries ------------------------------------------------------------------------

#[test]
fn every_shipped_workflow_carries_a_guide_and_rebuilding_it_yields_the_same_guide() {
    let catalog = shipped();
    assert!(!catalog.is_empty());
    for entry in &catalog {
        let guide = &entry.workflow["guide"];
        assert!(guide.is_object(), "{} carries a guide", entry.id);
        assert_eq!(guide["id"], json!(entry.id));
        assert!(
            guide["frameDefaults"].is_object() || entry.workflow["runner"]["kind"] == "role",
            "{} states its frame defaults (a head-run hop may run no case)",
            entry.id
        );
        let again = validate_workflow(&entry.workflow, Source::Registered)
            .expect("a built definition builds again");
        assert_eq!(again["guide"], *guide, "{}", entry.id);
    }
}

#[test]
fn a_shipped_playbook_becomes_one_activity_per_step_in_step_order_with_dependencies_as_entry_milestones(
) {
    let playbooks: Vec<CatalogEntry> = shipped()
        .into_iter()
        .filter(|e| e.workflow["guide"]["kind"] == json!("playbook"))
        .collect();
    assert!(!playbooks.is_empty());
    for entry in &playbooks {
        let (wf, id) = (&entry.workflow, &entry.id);
        let guide = &wf["guide"];
        assert_eq!(ids(&guide["activities"]), ids(&wf["steps"]), "{id}");
        for (step, activity) in steps_of(wf)
            .iter()
            .zip(guide["activities"].as_array().unwrap())
        {
            let at = format!("{id}/{}", step["id"].as_str().unwrap());
            let entry_milestones: Vec<String> = strings(&step["dependsOn"])
                .iter()
                .map(|dep| format!("{dep}.settled"))
                .collect();
            assert_eq!(strings(&activity["entry"]), entry_milestones, "{at}");
            let settled = format!("{}.settled", step["id"].as_str().unwrap());
            assert!(strings(&activity["produces"]).contains(&settled), "{at}");
            assert_eq!(
                strings(&activity["unit"]["units"]),
                ids(&step["units"]),
                "{at}"
            );
            let writes = step["units"].as_array().into_iter().flatten().any(|u| {
                u["template"]["writes"]
                    .as_array()
                    .is_some_and(|w| !w.is_empty())
            });
            assert_eq!(activity["effects"] == json!("writes"), writes, "{at}");
        }
        let decisions = guide["decisions"].as_array().unwrap();
        for decision in decisions {
            assert_eq!(
                decision["listedRoutesOnly"],
                json!(true),
                "{id} decision at {}",
                decision["at"]
            );
        }
        let gated: Vec<String> = steps_of(wf)
            .iter()
            .filter(|s| s.get("gate").is_some_and(|g| !g.is_null()))
            .map(|s| format!("{}.settled", s["id"].as_str().unwrap()))
            .collect();
        let decided: Vec<String> = decisions
            .iter()
            .filter(|d| {
                d.get("gate")
                    .is_some_and(|g| !g.is_null() && g != &json!(false))
            })
            .map(|d| d["at"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(decided, gated, "{id}");
    }
}

#[test]
fn the_architecture_advisory_chain_keeps_its_single_parent_entry_milestones_and_blind_seat_must() {
    let guide = shipped_workflow("architecture-advisory")["guide"].clone();
    let chain: Vec<Value> = guide["activities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| json!([a["id"], a["entry"]]))
        .collect();
    assert_eq!(
        Value::Array(chain),
        json!([
            ["framing", []],
            ["shaping", ["framing.settled"]],
            ["critique", ["shaping.settled"]],
            ["synthesis", ["critique.settled"]],
            ["explanation", ["synthesis.settled"]],
            ["close", ["explanation.settled"]],
        ])
    );
    let must: Vec<Value> = guide["must"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| json!([m["guard"], m["subject"]]))
        .collect();
    assert_eq!(
        Value::Array(must),
        json!([["independence-blind", "shaping.settled"]])
    );
    assert_eq!(guide["closure"], json!(["close.settled"]));
}

#[test]
fn content_publish_binds_consent_to_the_approved_copy_and_leaves_the_channel_unenforced() {
    let guide = shipped_workflow("marketing/content-publish")["guide"].clone();
    let settled: Vec<&str> = guide["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m.get("settledBy").is_some_and(|s| !s.is_null()))
        .map(|m| m["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        settled,
        [
            "brief-ready",
            "draft-reviewed",
            "copy-approved",
            "publish-recorded"
        ]
    );
    let activity = |id: &str| {
        guide["activities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == json!(id))
            .cloned()
            .unwrap_or_else(|| panic!("activity {id}"))
    };
    assert_eq!(
        activity("approval")["produces"],
        json!(["approval.settled", "copy-approved"])
    );
    let must: Vec<Value> = guide["must"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| json!([m["guard"], m.get("subject").cloned().unwrap_or(Value::Null)]))
        .collect();
    assert_eq!(
        Value::Array(must),
        json!([
            ["human-consent", "copy-approved"],
            ["write-scope-isolation", null]
        ])
    );
    assert_eq!(
        guide["unenforced"][0]["id"],
        json!("published-on-the-channel")
    );
    assert_eq!(activity("publish")["effects"], json!("writes"));
}

#[test]
fn a_guide_lets_an_early_read_start_off_the_should_route_while_integration_waits_for_verified_work()
{
    use fgos_workflow::admission::consent::{ConsentPort, ConsentRefusal};
    use fgos_workflow::admission::rules::admit_proposal;
    use fgos_workflow::projection::{guide_of_events, project_case};

    struct Granted;
    impl ConsentPort for Granted {
        fn require(&self, _subject: &Value) -> Result<Value, ConsentRefusal> {
            Ok(json!({ "source": "answer", "askId": "q-granted" }))
        }
    }
    let workflow = sample_workflow("sample/deliver");
    let frame = json!({ "dispatches": 8, "mutatingDispatches": 4, "fallbackPerSeat": 2, "deviationsBeforeAsk": 2, "rigorFloor": "standard" });
    let mut events = vec![
        json!({ "type": "workflow.start", "payload": { "workflowId": "sample/deliver", "workflow": workflow } }),
        json!({ "type": "case.opened", "payload": { "caseId": "case-1", "kind": "guide",
            "guide": { "id": "sample/deliver", "sha256": "sha256:guide" }, "frame": frame, "requestDigest": "sha256:request" } }),
    ];
    let project = |events: &[Value]| {
        project_case(
            events,
            &Default::default(),
            &json!({}),
            &guide_of_events(events),
        )
    };
    let propose = |events: &[Value], proposal: Value| {
        let bindings = match proposal["worktree"].as_str() {
            Some(w) => {
                let mut map = Map::new();
                map.insert(w.to_string(), json!({ "answer": "unbound" }));
                Value::Object(map)
            }
            None => json!({}),
        };
        admit_proposal(
            &project(events),
            &proposal,
            &bindings,
            "rsv-1",
            "",
            &Granted,
        )
        .unwrap()
        .to_json()
    };
    let code = |answer: &Value| answer["refused"]["code"].clone();

    let early = propose(&events, json!({ "activity": "read-child" }));
    assert_eq!(
        early["refused"]["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["code"].clone())
            .collect::<Vec<_>>(),
        vec![json!("entry-milestone-unmet")],
        "there is nothing to read before the frame is agreed"
    );

    events.push(json!({ "type": "reservation", "payload": { "reservationId": "r-check", "activity": "check-frame", "writes": [], "counters": { "dispatches": 1, "mutatingDispatches": 0 } } }));
    events.push(json!({ "type": "settle", "payload": { "reservationId": "r-check", "outcome": "pass", "receipts": [],
        "achieved": [{ "milestone": "frame-agreed", "subjectDigest": "sha256:plan" }], "seatLaunchesUsed": 1, "activity": "check-frame", "blind": false } }));
    let read = propose(&events, json!({ "activity": "read-child" }));
    assert!(
        read["reservation"].is_object(),
        "a read of work not yet verified is admitted: {read}"
    );
    assert_eq!(
        read["events"][0]["payload"]["routeKind"],
        json!("may-instead"),
        "and it costs no deviation"
    );
    events.extend(read["events"].as_array().unwrap().iter().cloned());
    assert_eq!(project(&events)["deviations"], json!(0));

    let integrate = propose(
        &events,
        json!({ "activity": "join-children", "writes": ["src/**"], "worktree": "/wt/i" }),
    );
    assert_eq!(code(&integrate), json!("entry-milestone-unmet"));
    assert!(integrate["refused"]["condition"]
        .as_str()
        .unwrap()
        .contains("child-verified"));
}

// ---- chaining by declared artifacts: input, output, runner and the workType variants ----------------------------

fn chained(extra: Value) -> Value {
    let mut raw = json!({
        "id": "t/plan",
        "steps": [{ "id": "planning", "skill": "fgos-coding-planning" }],
        "milestones": [{ "id": "decisions-locked" }, { "id": "plan-validated" }],
        "activities": [
            { "id": "shape-plan", "entry": ["decisions-locked"], "produces": ["plan-validated"], "effects": "none" },
            { "id": "validate-plan", "entry": ["decisions-locked"], "produces": ["plan-validated"], "effects": "none" },
            { "id": "scout-blast-radius", "entry": ["decisions-locked"], "produces": [], "effects": "none" }
        ],
        "input": { "artifact": "discussion", "status": "settled", "stage": "plan" },
        "output": [{ "artifact": "plan", "status": "ready" }, { "items": "discoveredFrom" }],
        "runner": { "kind": "role", "ref": "planner", "maxRounds": 1 }
    });
    for (key, value) in extra.as_object().unwrap() {
        if value.is_null() {
            raw.as_object_mut().unwrap().remove(key);
        } else {
            raw[key] = value.clone();
        }
    }
    raw
}

fn refusal(raw: &Value) -> String {
    validate_workflow(raw, Source::Registered)
        .expect_err("refused")
        .message
}

#[test]
fn a_workflow_declares_its_input_output_and_runner_and_rebuilding_it_keeps_them() {
    let built = validate_workflow(&chained(json!({})), Source::Registered).unwrap();
    assert_eq!(
        built["input"],
        json!({ "artifact": "discussion", "status": "settled", "stage": "plan" })
    );
    assert_eq!(
        built["output"],
        json!([{ "artifact": "plan", "status": "ready" }, { "items": "discoveredFrom" }])
    );
    assert_eq!(
        built["runner"],
        json!({ "kind": "role", "ref": "planner", "maxRounds": 1 })
    );
    let again = validate_workflow(&built, Source::Registered).unwrap();
    assert_eq!(
        again, built,
        "a built definition builds again to the same JSON"
    );
}

#[test]
fn a_definition_that_names_a_stage_by_its_old_word_loads_and_keeps_that_word() {
    let input = json!({ "artifact": "discussion", "status": "open", "stage": "exploring" });
    let built = validate_workflow(&chained(json!({ "input": input })), Source::Registered).unwrap();
    assert_eq!(built["input"], input);
}

#[test]
fn a_workflow_without_chaining_keys_normalizes_without_them() {
    let raw = chained(json!({ "input": null, "output": null, "runner": null }));
    let built = validate_workflow(&raw, Source::Registered).unwrap();
    for key in ["input", "output", "runner"] {
        assert!(
            built.get(key).is_none(),
            "{key} is written only when declared"
        );
    }
    assert!(built["guide"].get("variants").is_none());
}

/// A workflow whose one activity names the operation `count-pallets`, held by its step under `role`.
fn with_operation(role: &str, activity: Value) -> Value {
    let mut row = json!({ "id": "count", "entry": ["decisions-locked"], "produces": [], "effects": "none", "operation": "yard/count-pallets" });
    for (key, value) in activity.as_object().unwrap() {
        row[key] = value.clone();
    }
    chained(json!({
        "steps": [{ "id": "yard", "operations": [{ "id": "count-pallets", "taskSpec": "count-pallets", "role": role }] }],
        "activities": [row],
    }))
}

#[test]
fn an_activity_that_names_an_operation_declares_a_proof_and_writes_only_under_a_writing_role() {
    let built = validate_workflow(
        &with_operation(
            "implementer",
            json!({ "proof": "none", "effects": "writes" }),
        ),
        Source::Registered,
    )
    .unwrap();
    assert_eq!(built["guide"]["activities"][0]["proof"], json!("none"));
    let cases = [
        (
            "implementer",
            json!({}),
            "activities[0] (\"count\") names an operation and needs \"proof\": one of [review-verdict, gate-verdict, none]",
        ),
        (
            "implementer",
            json!({ "proof": "photo" }),
            "activities[0] (\"count\") proof must be one of [review-verdict, gate-verdict, none]",
        ),
        (
            "researcher",
            json!({ "proof": "none", "effects": "writes" }),
            "has effects \"writes\", but its operation \"yard/count-pallets\" has the read-only role \"researcher\"",
        ),
        (
            "implementer",
            json!({ "proof": "none", "operation": "yard/count-palets" }),
            "operation \"yard/count-palets\" is not held by the steps",
        ),
        (
            "implementer",
            json!({ "proof": "none", "operation": "count-pallets" }),
            "operation \"count-pallets\" is not held by the steps",
        ),
    ];
    for (role, activity, expected) in cases {
        let message = refusal(&with_operation(role, activity.clone()));
        assert!(message.contains(expected), "{activity}: {message}");
    }
}

#[test]
fn a_bad_input_output_or_runner_is_refused_by_name() {
    let cases = [
        (
            json!({ "runner": { "kind": "pool", "ref": "x" } }),
            "runner.kind must be one of [role, case]",
        ),
        (
            json!({ "runner": { "kind": "role", "ref": "" } }),
            "runner.ref must be a non-empty string",
        ),
        (
            json!({ "runner": { "kind": "role", "ref": "lead", "maxRounds": -1 } }),
            "runner.maxRounds must be a non-negative integer",
        ),
        (
            json!({ "runner": { "kind": "role", "ref": "lead", "maxRounds": 1.5 } }),
            "runner.maxRounds must be a non-negative integer",
        ),
        (
            json!({ "runner": { "kind": "role", "ref": "lead", "model": "big" } }),
            "runner contains disallowed infrastructure field \"model\"",
        ),
        (
            json!({ "input": { "artifact": "plan", "status": " " , "stage": "execute" } }),
            "input.status must be a non-empty string",
        ),
        (
            json!({ "input": { "artifact": "plan", "status": "ready", "stage": "nowhere" } }),
            "input.stage must be the root stage",
        ),
        (json!({ "output": [] }), "output must be a non-empty array"),
        (
            json!({ "output": [{ "items": "everything" }] }),
            "output[0] puts out new items only as { items: discoveredFrom }",
        ),
    ];
    for (extra, expected) in cases {
        let message = refusal(&chained(extra.clone()));
        assert!(message.contains(expected), "{extra}: {message}");
    }
}

#[test]
fn a_decision_and_the_purpose_carry_a_variant_per_work_type_read_like_the_row_itself() {
    let raw = chained(json!({
        "purpose": "Turn locked decisions into a validated plan.",
        "variants": { "bug": { "purpose": "Turn locked decisions into a validated plan, cause shown before the edit." } },
        "decisions": [{
            "at": "decisions-locked", "should": ["shape-plan", "validate-plan"], "reason": "a validated plan is the frame",
            "variants": { "bug": { "should": "validate-plan", "mayInstead": ["scout-blast-radius", "shape-plan"], "reason": "the cause first" } }
        }]
    }));
    let built = validate_workflow(&raw, Source::Registered).unwrap();
    assert_eq!(
        built["guide"]["decisions"][0]["variants"],
        json!({ "bug": { "should": ["validate-plan"], "reason": "the cause first", "mayInstead": ["scout-blast-radius", "shape-plan"] } })
    );
    assert_eq!(
        built["guide"]["variants"]["bug"]["purpose"],
        json!("Turn locked decisions into a validated plan, cause shown before the edit.")
    );
    assert_eq!(
        validate_workflow(&built, Source::Registered).unwrap(),
        built
    );

    let no_reason = chained(
        json!({ "decisions": [{ "at": "decisions-locked", "should": "shape-plan", "reason": "r",
        "variants": { "bug": { "should": "validate-plan" } } }] }),
    );
    assert!(refusal(&no_reason).contains(
        "variants.bug (at \"decisions-locked\") has a SHOULD route and needs a \"reason\""
    ));
    let expression = chained(
        json!({ "decisions": [{ "at": "decisions-locked", "should": "shape-plan", "reason": "r",
        "variants": { "bug": { "when": "x" } } }] }),
    );
    assert!(
        refusal(&expression).contains("a guide holds no expressions"),
        "{}",
        refusal(&expression)
    );
    let unknown = chained(json!({ "variants": { "bug": { "title": "x" } } }));
    assert!(refusal(&unknown).contains("variants.bug has unknown key \"title\""));
}

// ---- the route table of an item's chain (workflowFor) -------------------------------------------------------------

#[test]
fn every_shipped_route_table_loads() {
    use fgos_workflow::definition::route_table;
    let catalog = shipped();
    let tables: Vec<PathBuf> = fs::read_dir(repo_root().join("domains"))
        .expect("the domains are readable")
        .map(|entry| entry.expect("a domain").path())
        .filter(|domain| domain.join("registry.yaml").is_file())
        .collect();
    assert!(!tables.is_empty());
    for domain in tables {
        route_table(&domain, &catalog).unwrap_or_else(|e| panic!("{}", e.message));
    }
}

#[test]
fn a_work_types_own_route_row_wins_over_the_any_row() {
    use fgos_workflow::definition::{route_for, route_table};
    let table = route_table(&fixtures_root().join("domains/sample"), &sample_catalog())
        .expect("the sample table loads");
    let next = |work_type: &str, artifact: &str, status: &str| {
        route_for(&table, work_type, artifact, status).map(|row| row["should"].clone())
    };
    assert_eq!(
        next("feature", "item", "init"),
        Some(json!(["sample/discover"]))
    );
    assert_eq!(next("bug", "item", "init"), Some(json!(["sample/shape"])));
    assert_eq!(
        next("bug", "plan", "ready"),
        Some(json!(["sample/deliver"])),
        "a work type with no row of its own reads the any row"
    );
    assert_eq!(
        next("feature", "plan", "running"),
        None,
        "no row is judgement, never a guess"
    );
    let done = route_for(&table, "feature", "plan", "done").unwrap();
    assert_eq!(done["mayInstead"], json!(["sample/cleanup", "none"]));
}

#[test]
fn a_route_row_without_a_reason_or_to_an_undeclared_workflow_is_refused_when_the_table_loads() {
    use fgos_workflow::definition::route_table;
    let tmp = tempfile::tempdir().unwrap();
    let domain = tmp.path().join("domains/demo");
    fs::create_dir_all(domain.join("workflows")).unwrap();
    fs::write(
        domain.join("workflows/one.yaml"),
        "id: demo/one\nsteps:\n  - id: s\n",
    )
    .unwrap();
    let catalog = workflow_catalog(Some(tmp.path()), tmp.path(), None).unwrap();
    let load = |rows: &str| {
        fs::write(
            domain.join("registry.yaml"),
            format!("domain: demo\n{rows}"),
        )
        .unwrap();
        route_table(&domain, &catalog)
    };
    assert_eq!(load("").unwrap(), json!({}), "no table is an empty table");
    let ok = load("workflowFor:\n  \"*\":\n    \"plan:ready\": { should: demo/one, reason: r, mayInstead: [none] }\n").unwrap();
    assert_eq!(ok["*"]["plan:ready"]["listedRoutesOnly"], json!(false));
    let no_reason =
        load("workflowFor:\n  \"*\":\n    \"plan:ready\": { should: demo/one }\n").unwrap_err();
    assert!(
        no_reason
            .message
            .contains("has a SHOULD route and needs a \"reason\""),
        "{}",
        no_reason.message
    );
    let undeclared =
        load("workflowFor:\n  \"*\":\n    \"plan:ready\": { should: demo/two, reason: r }\n")
            .unwrap_err();
    assert!(
        undeclared
            .message
            .contains("routes to \"demo/two\", which is not a workflow of domain \"demo\""),
        "{}",
        undeclared.message
    );
    let other_domain =
        load("workflowFor:\n  bug:\n    \"plan:ready\": { should: coding/plan, reason: r }\n")
            .unwrap_err();
    assert!(
        other_domain.message.contains("routes to \"coding/plan\""),
        "{}",
        other_domain.message
    );
    let bad_key =
        load("workflowFor:\n  \"*\":\n    plan: { should: demo/one, reason: r }\n").unwrap_err();
    assert!(
        bad_key
            .message
            .contains("must be keyed \"<artifact>:<status>\""),
        "{}",
        bad_key.message
    );
    let expression = load(
        "workflowFor:\n  \"*\":\n    \"plan:ready\": { should: demo/one, reason: r, when: x }\n",
    )
    .unwrap_err();
    assert!(
        expression.message.contains("unknown key \"when\""),
        "{}",
        expression.message
    );
}
