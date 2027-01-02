use fgos_convention::operations::{
    check_all, check_paths, classify, classify_paths, convention_name, convention_path,
    ConventionError, NameInput,
};
use fgos_convention::provider::ConventionRequest;
use fgos_convention::rules::{packaged_rules, parse_rules};
use serde::Deserialize;
use serde_json::Value;

const GOLDEN: &str = include_str!("../../contracts/convention.golden.v1.json");

#[derive(Deserialize)]
struct GoldenFile {
    contract: String,
    cases: Vec<GoldenCase>,
    #[serde(rename = "invalidRules")]
    invalid_rules: Vec<InvalidRuleCase>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InvalidRuleCase {
    name: String,
    rule_index: usize,
    shape: String,
    expected_error: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoldenCase {
    name: String,
    operation: String,
    input: Value,
    expected: Option<Value>,
    expected_error: Option<String>,
}

#[test]
fn golden_cases_are_the_behavior_source() {
    let fixture: GoldenFile = serde_json::from_str(GOLDEN).expect("golden fixture parses");
    assert_eq!(fixture.contract, "convention.golden.v1");
    for case in fixture.cases {
        let result = run_case(&case);
        match (&case.expected, &case.expected_error) {
            (Some(expected), None) => assert_eq!(result.unwrap(), *expected, "{}", case.name),
            (None, Some(expected_error)) => {
                assert_eq!(result.unwrap_err(), *expected_error, "{}", case.name);
            }
            _ => panic!("{} has an invalid expectation", case.name),
        }
    }
}

#[test]
fn every_initial_kind_has_generation_path_and_check_coverage() {
    let fixture: GoldenFile = serde_json::from_str(GOLDEN).unwrap();
    for kind in ["report", "plan", "journal"] {
        for operation in ["name", "path"] {
            assert!(
                fixture.cases.iter().any(|case| {
                    case.operation == operation && case.input["kind"].as_str() == Some(kind)
                }),
                "missing {operation} golden for {kind}"
            );
        }
    }
    for (kind, marker) in [
        ("report", "plans/reports/"),
        ("plan", "plans/261399-"),
        ("journal", "plans/journals/"),
    ] {
        assert!(
            fixture.cases.iter().any(|case| {
                case.operation == "check"
                    && case.expected.as_ref().is_some_and(|expected| {
                        expected["violations"].as_array().is_some_and(|violations| {
                            violations.iter().any(|violation| {
                                violation["path"]
                                    .as_str()
                                    .is_some_and(|path| path.starts_with(marker))
                            })
                        })
                    })
            }),
            "missing failing check golden for {kind}"
        );
    }
    assert!(fixture.cases.iter().any(|case| case.operation == "classify"
        && case
            .expected_error
            .as_deref()
            .is_some_and(|error| error.starts_with("unknown-kind:"))));
}

#[test]
fn every_stable_rule_error_has_a_golden_failure() {
    let fixture: GoldenFile = serde_json::from_str(GOLDEN).unwrap();
    let mut covered = std::collections::HashSet::new();
    for case in &fixture.cases {
        if let Some(error) = &case.expected_error {
            covered.insert(error.split(':').next().unwrap());
        }
        if let Some(violations) = case
            .expected
            .as_ref()
            .and_then(|expected| expected["violations"].as_array())
        {
            for violation in violations {
                covered.insert(violation["code"].as_str().unwrap());
            }
        }
    }
    for case in &fixture.invalid_rules {
        covered.insert(case.expected_error.split(':').next().unwrap());
    }
    for code in &packaged_rules().error_codes {
        assert!(covered.contains(code.as_str()), "missing golden for {code}");
    }
}

#[test]
fn rules_reject_unknown_shapes_from_golden_data() {
    let fixture: GoldenFile = serde_json::from_str(GOLDEN).unwrap();
    for case in fixture.invalid_rules {
        let mut value: Value =
            serde_json::from_str(include_str!("../../contracts/convention.rules.v1.json")).unwrap();
        value["rules"][case.rule_index]["shape"] = Value::String(case.shape);
        let error = parse_rules(&serde_json::to_string(&value).unwrap()).unwrap_err();
        assert_eq!(error.to_string(), case.expected_error, "{}", case.name);
    }
}

#[test]
fn rules_reject_equal_specificity_placement_overlap() {
    let mut value: Value =
        serde_json::from_str(include_str!("../../contracts/convention.rules.v1.json")).unwrap();
    value["rules"][4]["glob"] = Value::String("fixtures/<name>/spec.md".into());
    let error = parse_rules(&serde_json::to_string(&value).unwrap()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "invalid-rule: placement rules 'fixture-singleton' and 'fixture-collection' overlap at equal specificity"
    );
}

#[test]
fn typed_request_uses_the_versioned_wire_keys_and_defaults() {
    let request: ConventionRequest = serde_json::from_value(serde_json::json!({
        "operation": "name",
        "kind": "report",
        "type": "report",
        "slug": "x"
    }))
    .unwrap();
    assert!(request.paths.is_empty());
    assert!(!request.all);
    assert!(request.root.as_os_str().is_empty());
    let encoded = serde_json::to_value(request).unwrap();
    assert_eq!(encoded["type"], "report");
    assert!(encoded.get("artifactType").is_none());
    assert!(encoded.get("root").is_none());
    let schema: Value =
        serde_json::from_str(include_str!("../../contracts/convention.query.v1.json")).unwrap();
    assert_eq!(schema["$id"], "convention.query.request");
    assert_eq!(
        schema["definitions"]["outcome"]["$id"],
        "convention.query.outcome"
    );
}
// The outcome schema is the published contract; the classify golden outputs must
// carry exactly the properties it declares, so the two cannot drift apart. A many-path
// answer carries each entry with its path; a one-path library answer is that entry
// without the path.
#[test]
fn classify_golden_outputs_match_the_published_outcome_schema() {
    let schema: Value =
        serde_json::from_str(include_str!("../../contracts/convention.query.v1.json")).unwrap();
    let branch = schema["definitions"]["outcome"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .find(|branch| branch["properties"].get("classifications").is_some())
        .expect("classify branch of the outcome schema");
    let entries = branch["properties"]["classifications"]["items"]["oneOf"]
        .as_array()
        .unwrap();
    let keys_of = |value: &Value, field: &str| -> Vec<String> {
        let mut keys: Vec<String> = match field {
            "properties" => value["properties"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect(),
            _ => value["required"]
                .as_array()
                .unwrap()
                .iter()
                .map(|name| name.as_str().unwrap().to_owned())
                .collect(),
        };
        keys.sort_unstable();
        keys
    };
    for entry in entries {
        assert_eq!(
            keys_of(entry, "properties"),
            keys_of(entry, "required"),
            "the host always emits every declared field"
        );
    }
    let classified = entries
        .iter()
        .find(|entry| entry["properties"].get("cardinality").is_some())
        .map(|entry| keys_of(entry, "properties"))
        .expect("classified entry");
    let unclassified = entries
        .iter()
        .find(|entry| entry["properties"].get("error").is_some())
        .map(|entry| keys_of(entry, "properties"))
        .expect("unclassified entry");
    let sorted_keys = |value: &Value| -> Vec<String> {
        let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
        keys.sort_unstable();
        keys
    };
    let fixture: GoldenFile = serde_json::from_str(GOLDEN).unwrap();
    let (mut single, mut many) = (0, 0);
    for case in fixture
        .cases
        .iter()
        .filter(|case| case.operation == "classify")
    {
        let Some(expected) = &case.expected else {
            continue;
        };
        if let Some(list) = expected.get("classifications") {
            assert_eq!(
                sorted_keys(expected),
                vec!["classifications"],
                "{}",
                case.name
            );
            for item in list.as_array().unwrap() {
                let keys = sorted_keys(item);
                assert!(
                    keys == classified || keys == unclassified,
                    "{}: {keys:?}",
                    case.name
                );
            }
            many += 1;
        } else {
            let mut with_path = sorted_keys(expected);
            with_path.push("path".to_owned());
            with_path.sort_unstable();
            assert_eq!(with_path, classified, "{}", case.name);
            single += 1;
        }
    }
    assert!(single > 0 && many > 0);
}
// Owns guard 2, replacing the reservation-only proof: document placement is
// now installed. Guard 1's refusal cases live in golden_cases_are_the_behavior_source.
#[test]
fn documentation_placement_admits_constitution_shapes_and_refuses_unplaced_paths() {
    for (path, kind) in [
        ("docs/platform/README.md", "platform-portal"),
        ("docs/reading-map.md", "reading-map"),
        ("docs/platform/governance.md", "governance"),
        (
            "docs/platform/platform-foundations.md",
            "platform-foundations",
        ),
        ("docs/platform/architecture-map.md", "architecture"),
        ("docs/platform/component-boundary.md", "architecture"),
        ("docs/platform/vision.md", "vision"),
        (
            "docs/platform/intent-preservation-ledger.md",
            "intent-preservation-ledger",
        ),
        ("docs/platform/sample/README.md", "area-portal"),
        (
            "docs/platform/sample/subcomponents/child/README.md",
            "subcomponent-portal",
        ),
        (
            "docs/platform/sample/contracts/README.md",
            "collection-index",
        ),
        (
            "docs/platform/sample/subcomponents/child/contracts/README.md",
            "collection-index",
        ),
        ("docs/platform/sample/spec.md", "spec"),
        ("docs/platform/sample/subcomponents/child/spec.md", "spec"),
        ("docs/platform/sample/vision.md", "vision"),
        (
            "docs/platform/sample/architecture/design.md",
            "architecture",
        ),
        ("docs/platform/contracts/port.md", "contract"),
        ("docs/platform/sample/contracts/port.md", "contract"),
        ("docs/platform/decisions/one.md", "decision"),
        ("docs/platform/sample/decisions/one.md", "decision"),
        ("docs/platform/verification/README.md", "verification"),
        ("docs/platform/sample/verification/proof.md", "verification"),
        (
            "docs/platform/sample/verification/run/log.json",
            "evidence-payload",
        ),
        ("docs/platform/sample/operations/guide.md", "guide-runbook"),
        ("docs/platform/sample/playbooks/guide.md", "guide-runbook"),
        ("docs/platform/sample/vocabulary/terms.md", "vocabulary"),
        ("docs/platform/sample/proposals/idea.md", "proposal"),
        ("docs/platform/proposals/idea.md", "proposal"),
        ("docs/platform/sample/roadmap.md", "roadmap"),
        ("docs/platform/sample/roadmap/next.md", "roadmap"),
        ("docs/platform/sample/safe-rollout-plan.md", "rollout-plan"),
        ("docs/platform/sample/reports/proof.md", "history"),
        ("docs/platform/history/old.md", "history"),
        ("docs/history/feature/old.md", "history"),
        ("docs/knowledge/lesson.md", "knowledge"),
        ("docs/generated/index.md", "generated-doc"),
        (
            "docs/platform/documentation/history/switchboard.md",
            "history",
        ),
        (
            "docs/platform/documentation/operations/portals/root.md",
            "portal",
        ),
    ] {
        assert_eq!(classify(path).unwrap().kind, kind, "{path}");
        assert!(
            check_paths(&[path.into()]).unwrap().violations.is_empty(),
            "{path}"
        );
    }
    for path in [
        "docs/platform/unknown.md",
        "docs/platform/sample/spec-copy.md",
        "docs/platform/system/spec.md",
        "docs/platform/areas/sample/spec.md",
    ] {
        let result = check_paths(&[path.into()]).unwrap();
        assert_eq!(result.violations.len(), 1, "{path}");
        assert_eq!(
            result.violations[0].posture,
            Some(fgos_convention::rules::Posture::Block)
        );
    }
    assert!(check_paths(&[
        "docs/how-to/user.md".into(),
        "domains/sample/README.md".into()
    ])
    .unwrap()
    .violations
    .is_empty());
    // all walks nested rule scopes, not only initial report/journal globs, and never the
    // repository root: root rules have no scope, so a linked worktree's `.git` file and a
    // local untracked root file are judged only as explicit (staged) paths.
    let root = fgos_process::test_support::temp_dir()
        .join(format!("fgos-doc-placement-{}", std::process::id()));
    std::fs::create_dir_all(root.join("docs/platform/sample/contracts")).unwrap();
    std::fs::write(root.join(".git"), "gitdir: elsewhere").unwrap();
    std::fs::write(root.join("notes.txt"), "local").unwrap();
    std::fs::write(
        root.join("docs/platform/sample/contracts/good.md"),
        "# Good",
    )
    .unwrap();
    std::fs::write(root.join("docs/platform/sample/bad.md"), "# Bad").unwrap();
    let result = check_all(&root).unwrap();
    assert_eq!(result.checked, 2);
    assert_eq!(
        result
            .violations
            .iter()
            .map(|v| v.path.as_str())
            .collect::<Vec<_>>(),
        ["docs/platform/sample/bad.md"]
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn check_all_does_not_follow_a_scoped_directory_symlink() {
    use std::os::unix::fs::symlink;

    let root = fgos_process::test_support::temp_dir().join(format!(
        "fgos-convention-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let outside = root.with_extension("outside");
    std::fs::create_dir_all(outside.join("reports")).unwrap();
    std::fs::write(outside.join("reports/bad.md"), b"x").unwrap();
    std::fs::create_dir_all(&root).unwrap();
    symlink(&outside, root.join("plans")).unwrap();

    let result = check_all(&root).unwrap();
    assert_eq!(result.checked, 0, "{result:?}");
    assert!(result.violations.is_empty());

    std::fs::remove_dir_all(&root).unwrap();
    std::fs::remove_dir_all(&outside).unwrap();
}

fn run_case(case: &GoldenCase) -> Result<Value, String> {
    match case.operation.as_str() {
        "name" => {
            serde_json::to_value(convention_name(&name_input(&case.input)).map_err(error_code)?)
                .map_err(|error| error.to_string())
        }
        "path" => serde_json::to_value(
            convention_path(&name_input(&case.input), case.input["plan"].as_str())
                .map_err(error_code)?,
        )
        .map_err(|error| error.to_string()),
        "check" => {
            let paths = case.input["paths"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_str().unwrap().to_owned())
                .collect::<Vec<_>>();
            serde_json::to_value(check_paths(&paths).map_err(error_code)?)
                .map_err(|error| error.to_string())
        }
        "classify" if case.input.get("paths").is_some() => {
            let paths = case.input["paths"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_str().unwrap().to_owned())
                .collect::<Vec<_>>();
            serde_json::to_value(classify_paths(&paths).map_err(error_code)?)
                .map_err(|error| error.to_string())
        }
        "classify" => serde_json::to_value(
            classify(case.input["path"].as_str().unwrap()).map_err(error_code)?,
        )
        .map_err(|error| error.to_string()),
        other => panic!("unsupported golden operation {other}"),
    }
}

fn name_input(value: &Value) -> NameInput<'_> {
    NameInput {
        kind: value["kind"].as_str().unwrap(),
        artifact_type: value["type"].as_str(),
        slug: value["slug"].as_str().unwrap(),
        at: value["at"].as_str(),
        now_millis: 0,
        local_offset_seconds: 0,
    }
}

fn error_code(error: ConventionError) -> String {
    error.to_string()
}

#[test]
fn identifier_cases_are_the_behavior_source() {
    let fixture: Value = serde_json::from_str(GOLDEN).unwrap();
    let cases = fixture["identifierCases"]
        .as_array()
        .expect("identifierCases");
    assert!(!cases.is_empty());
    for case in cases {
        let rule = packaged_rules()
            .identifier(case["rule"].as_str().unwrap())
            .expect("identifier rule exists");
        let value = case["value"].as_str().unwrap();
        let got = rule.check(value).err();
        assert_eq!(got, case["expectedError"].as_str(), "{value:?}");
    }
}

#[test]
fn definition_file_cases_are_the_behavior_source() {
    let fixture: Value = serde_json::from_str(GOLDEN).unwrap();
    let cases = fixture["definitionFileCases"]
        .as_array()
        .expect("definitionFileCases");
    assert!(!cases.is_empty());
    let rules = packaged_rules();
    for case in cases {
        let rule = rules
            .definition_file(case["rule"].as_str().unwrap())
            .expect("definition file rule exists");
        let file_name = case["fileName"].as_str().unwrap();
        let got = rule.name_of(file_name, &rules.identifiers);
        assert_eq!(got, case["expectedName"].as_str(), "{file_name:?}");
    }
}

#[test]
fn a_worktrees_build_directories_are_its_own_and_no_worktree_can_name_a_heads_or_a_gates() {
    let trees = std::path::Path::new("/p-worktrees");
    let of = |path: &str| {
        let dirs = fgos_convention::worktree_build_directories(trees, std::path::Path::new(path))
            .expect("a named path");
        let name = |dir: &std::path::Path| {
            dir.strip_prefix(trees.join("targets"))
                .unwrap()
                .to_string_lossy()
                .into_owned()
        };
        (name(&dirs.workers), name(&dirs.gate))
    };
    assert_eq!(
        of("/p-worktrees/d-plan"),
        ("d-plan".into(), "gate-d-plan".into())
    );
    for (path, name) in [
        ("/p-worktrees/head-x", "head-x"),
        ("/p-worktrees/gate-x", "gate-x"),
        ("/elsewhere/d-plan", "d-plan"),
    ] {
        let (workers, gate) = of(path);
        let digest = workers
            .strip_suffix(&format!("-{name}"))
            .expect("digest in front");
        assert_eq!(digest.len(), 8, "{workers}");
        assert_eq!(gate, format!("gate-{workers}"));
        assert!(!workers.starts_with("head-") && !workers.starts_with("gate-"));
    }
}

#[test]
fn build_directories_answer_strings_and_refuse_a_path_outside_their_root() {
    let head = fgos_convention::build_directory("head");
    assert_eq!(head.path_for("lead"), "targets/head-lead");
    assert_eq!(head.entry_pattern(), Some(("targets", "head-", "")));
    assert_eq!(head.fixed_path(), "targets");
    for bad in ["/abs/dir", "a/../b", "{x}/dir"] {
        let mut value: Value =
            serde_json::from_str(include_str!("../../contracts/convention.rules.v1.json")).unwrap();
        value["buildDirectories"][0]["path"] = Value::String(bad.into());
        let error = parse_rules(&serde_json::to_string(&value).unwrap()).unwrap_err();
        assert_eq!(
            error.to_string(),
            "invalid-rule: build directory 'land' has invalid fields",
            "{bad}"
        );
    }
}

#[test]
fn a_gate_seat_and_the_branch_point_have_one_directory_for_each_variable() {
    use fgos_convention::{branch_point_cache_directory, build_directory, gate_seat_directory};
    let release = &build_directory("release").path;
    assert_eq!(
        gate_seat_directory(0, "CARGO_TARGET_DIR").as_ref(),
        Some(release),
        "the first seat keeps the release build"
    );
    let mut all = vec![release.clone()];
    for (seat, env) in [
        (0, "TOOL_CACHE"),
        (1, "CARGO_TARGET_DIR"),
        (1, "TOOL_CACHE"),
    ] {
        all.push(gate_seat_directory(seat, env).unwrap());
    }
    for env in ["CARGO_TARGET_DIR", "TOOL_CACHE"] {
        all.push(branch_point_cache_directory(env).unwrap());
    }
    let count = all.len();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), count, "{all:?}");
    for bad in ["", "1X", "A/B", "..", "A-B", "A=B"] {
        assert_eq!(gate_seat_directory(1, bad), None, "{bad}");
        assert_eq!(branch_point_cache_directory(bad), None, "{bad}");
    }
    assert_eq!(build_directory("branch-point-checkout").path, "verify-base");
    assert_eq!(
        build_directory("branch-point-cold-checkout").path_for("7"),
        "verify-base-7"
    );
}
