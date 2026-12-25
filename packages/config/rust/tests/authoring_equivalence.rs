//! Owning proof that the bundled standard files plus this repository's recorded differences read back
//! as this repository's tuned config (pinned in `authoring-source.config.json`), that no machine- or
//! owner-specific string is in the standard, and that the real `runner` keys sit in the files and
//! scopes the spec gives them. The generic scope and placement rules are owned by `golden_scope.rs`.

use std::fs;
use std::path::PathBuf;

use crate::common::{at, contracts, machine_differences, paths, put, remove, KeyPath as Path};
use fgos_config::bundle;
use fgos_config::detect::NoDetectors;
use fgos_config::grammar::doc_lines;
use fgos_config::schema::Schemas;
use fgos_config::snapshot::{snapshot, Context, SessionClass, SnapshotError, SnapshotRequest};
use fgos_config::standard::Standard;
use fgos_yaml_doc::Segment;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn read(path: PathBuf) -> String {
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn fixture() -> Value {
    serde_json::from_str(&read(contracts().join("fixtures/repo-differences.v1.json")))
        .expect("repo-differences.v1.json")
}

fn source_bytes() -> String {
    read(contracts().join("fixtures/authoring-source.config.json"))
}

fn segments(path: &Path) -> Vec<Segment> {
    path.iter().map(|k| Segment::Key(k.clone())).collect()
}

fn excluded(path: &Path, exclusions: &[Path]) -> bool {
    exclusions.iter().any(|e| path.starts_with(e))
}

/// Where `source` differs from `standard`: maps are compared per entry, a list or scalar is one leaf.
/// Returns (differences, standard-only).
fn compare(source: &Value, standard: &Value, exclusions: &[Path]) -> (Vec<Path>, Vec<Path>) {
    fn walk(s: &Value, t: &Value, p: &mut Path, ex: &[Path], d: &mut Vec<Path>, o: &mut Vec<Path>) {
        if excluded(p, ex) {
            return;
        }
        match (s.as_object(), t.as_object()) {
            (Some(sm), Some(tm)) => {
                for (key, value) in sm {
                    p.push(key.clone());
                    match tm.get(key) {
                        Some(other) => walk(value, other, p, ex, d, o),
                        None if !excluded(p, ex) => d.push(p.clone()),
                        None => {}
                    }
                    p.pop();
                }
                for key in tm.keys().filter(|k| !sm.contains_key(*k)) {
                    p.push(key.clone());
                    if !excluded(p, ex) {
                        o.push(p.clone());
                    }
                    p.pop();
                }
            }
            _ if s != t => d.push(p.clone()),
            _ => {}
        }
    }
    let (mut d, mut o) = (Vec::new(), Vec::new());
    walk(
        source,
        standard,
        &mut Vec::new(),
        exclusions,
        &mut d,
        &mut o,
    );
    d.sort();
    o.sort();
    (d, o)
}

/// The recorded differences as the project file and the global file hold them: what the project file
/// may not hold goes to the global file.
fn split_layers(source: &Value, differences: &[Path]) -> (Value, Value) {
    let machine = machine_differences(source, differences);
    let (mut project, mut global) = (json!({}), json!({}));
    for path in differences {
        let layer = if machine.contains(path) {
            &mut global
        } else {
            &mut project
        };
        put(layer, path, at(source, path).unwrap().clone());
    }
    (project, global)
}

fn temp(id: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-config-authoring-{id}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn request(dir: &std::path::Path) -> SnapshotRequest {
    SnapshotRequest {
        project_root: dir.join("project"),
        trusted_root: dir.join("project"),
        global_dir: dir.join("home/.fgos"),
        class: SessionClass::Unconfined,
    }
}

/// A snapshot with `project` as the project file and `global` as the global file (JSON is a legal
/// legacy config file), on the bundled schemas and standard.
fn read_back(
    id: &str,
    project: Option<&Value>,
    global: Option<&Value>,
) -> Result<Value, Vec<&'static str>> {
    let (schemas, digest) = Schemas::bundled().unwrap();
    let standard = Standard::bundled(&schemas).unwrap();
    let dir = temp(id);
    for (rel, value) in [
        ("project/.fgos/config.json", project),
        ("home/.fgos/config.json", global),
    ] {
        if let Some(value) = value {
            let path = dir.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, value.to_string()).unwrap();
        }
    }
    let ctx = Context {
        schemas: &schemas,
        standard: &standard,
        digest: &digest,
        detectors: &NoDetectors,
    };
    let got = snapshot(&ctx, &request(&dir));
    let _ = fs::remove_dir_all(&dir);
    match got {
        Ok(snap) => Ok(snap.value),
        Err(SnapshotError::Refused(found)) => Err(found.iter().map(|r| r.code).collect()),
        Err(SnapshotError::Io(e)) => panic!("{id}: {e}"),
    }
}

#[test]
fn the_pinned_source_is_the_file_the_fixture_names() {
    let fixture = fixture();
    let digest: String = Sha256::digest(source_bytes().as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        digest, fixture["source"]["sha256"],
        "authoring-source.config.json changed"
    );
}

#[test]
fn standard_files_plus_the_recorded_differences_read_back_as_the_tuned_config() {
    let fixture = fixture();
    let source: Value = serde_json::from_str(&source_bytes()).unwrap();
    let exclusions = paths(&fixture, "exclusions");
    let (schemas, _) = Schemas::bundled().unwrap();
    let standard = Standard::bundled(&schemas).unwrap();

    let (differences, standard_only) = compare(&source, standard.value(), &exclusions);
    assert_eq!(
        differences,
        paths(&fixture, "differences"),
        "differences found vs recorded"
    );
    assert_eq!(
        standard_only,
        paths(&fixture, "standard-only"),
        "standard-only paths found vs recorded"
    );
    for row in fixture["differences"].as_array().unwrap() {
        assert!(
            row["reason"].as_str().is_some_and(|r| !r.is_empty()),
            "{row}: reason"
        );
    }

    let (project, global) = split_layers(&source, &differences);
    let mut effective = read_back("equivalence", Some(&project), Some(&global))
        .unwrap_or_else(|codes| panic!("{codes:?}"));
    let mut expected = source.clone();
    for path in exclusions.iter().chain(&standard_only) {
        remove(&mut effective, path);
        remove(&mut expected, path);
    }
    assert_eq!(effective, expected);
}

/// Third-party tool executors are a project's choice: this repository's differences resolve `impact-analysis` to the
/// gitnexus tool executor, and a project with no differences has no tool executor and no pool for it, except fgOS's
/// own adapters for the capabilities fgOS itself consumes (`clef`, the `choice-model` adapter of `fgos choose`).
#[test]
fn impact_analysis_resolves_to_gitnexus_here_and_to_no_provider_in_a_fresh_project() {
    let fixture = fixture();
    let source: Value = serde_json::from_str(&source_bytes()).unwrap();
    let (project, global) = split_layers(&source, &paths(&fixture, "differences"));
    let here = read_back("impact-here", Some(&project), Some(&global)).unwrap();
    assert_eq!(
        here["runner"]["capabilities"]["impact-analysis"]["prefer"],
        "gitnexus"
    );
    let tool = &here["runner"]["executors"]["gitnexus"];
    assert_eq!(tool["kind"], "tool");
    assert_eq!(tool["for"], json!(["impact-analysis"]));

    let fresh = read_back("impact-fresh", None, None).unwrap();
    let tools: Vec<&String> = fresh["runner"]["executors"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, e)| e["kind"] == "tool")
        .map(|(id, _)| id)
        .collect();
    assert_eq!(
        tools,
        ["clef"],
        "the standard declares tool executors beyond fgOS's own adapters"
    );
    assert!(fresh["runner"]["capabilities"]["impact-analysis"]
        .get("prefer")
        .is_none());
}

#[test]
fn each_exclusion_is_explained_by_a_named_behaviour() {
    let source: Value = serde_json::from_str(&source_bytes()).unwrap();
    let (schemas, _) = Schemas::bundled().unwrap();
    let standard = Standard::bundled(&schemas).unwrap();

    // gateway is global-only: the same value is refused in a project file and fine in the global file.
    let gateway = json!({ "gateway": source["gateway"].clone() });
    let refused = read_back("gateway-project", Some(&gateway), None).unwrap_err();
    assert!(refused.contains(&"config-key-out-of-scope"), "{refused:?}");
    read_back(
        "gateway-global",
        None,
        Some(&json!({ "gateway": { "port": 4170 } })),
    )
    .unwrap();

    // lock has no schema: it is kept and reported as a key with no schema node.
    let lock = json!({ "lock": source["lock"].clone() });
    let kept = read_back("lock", Some(&lock), None).unwrap();
    assert_eq!(kept["lock"], source["lock"]);
    assert_eq!(
        schemas.undescribed(&lock),
        vec![segments(&vec!["lock".into()])]
    );

    // runner.$comment is in the source and in no standard file.
    assert!(source["runner"]["$comment"].is_array());
    assert!(standard.value()["runner"].get("$comment").is_none());
    for (name, text) in bundle::STANDARD {
        assert!(
            !text.contains("$comment"),
            "{name}: a standard file carries a $comment key"
        );
    }
}

#[test]
fn no_machine_or_owner_specific_string_is_in_the_standard_files() {
    let fixture = fixture();
    for needle in fixture["scrub-search-strings"].as_array().unwrap() {
        let needle = needle.as_str().unwrap();
        for (name, text) in bundle::STANDARD {
            let text = without_allowed(&fixture, text);
            assert!(!text.contains(needle), "{name}.yaml holds {needle:?}");
        }
    }
}

/// The text with each exactly allowed string removed, so a needle stays as strong for everything else.
fn without_allowed(fixture: &Value, text: &str) -> String {
    let mut kept = text.to_string();
    for allowed in fixture["scrub-allowed-strings"].as_array().unwrap() {
        kept = kept.replace(allowed.as_str().unwrap(), "");
    }
    kept
}

#[test]
fn the_scrub_needles_still_catch_what_is_not_exactly_allowed() {
    let fixture = fixture();
    let allowed = fixture["scrub-allowed-strings"][0].as_str().unwrap();
    assert_eq!(without_allowed(&fixture, allowed), "");
    let other = format!("{allowed}\n.gemini/antigravity-cli/other-token");
    assert!(without_allowed(&fixture, &other).contains("token"));
}

#[test]
fn the_tier_ladder_renders_one_doc_line_per_tier_from_the_seat_binding_contract() {
    let ladder: Value = serde_json::from_str(&read(
        contracts().join("../../seat-binding/contracts/seat-binding.tier-ladder.v1.json"),
    ))
    .unwrap();
    let mut want = vec!["@fgos:doc Tier ladder, weakest first:".to_string()];
    want.extend(ladder["tiers"].as_array().unwrap().iter().map(|t| {
        format!(
            "@fgos:doc {}: {}; self-check: {}; e.g. {}",
            t["name"].as_str().unwrap(),
            t["work"].as_str().unwrap(),
            t["selfCheck"].as_str().unwrap(),
            t["examples"].as_str().unwrap()
        )
    }));
    let (schemas, _) = Schemas::bundled().unwrap();
    let standard = Standard::bundled(&schemas).unwrap();
    for path in [
        "runner.modelPolicies",
        "runner.tierFallback",
        "runner.maxTier",
    ] {
        let path = fgos_yaml_doc::path::parse_path(path).unwrap();
        let node = schemas.resolve(&path).unwrap().node;
        let lines = doc_lines(node, standard.value_at(&path));
        assert!(
            lines.len() > want.len(),
            "{path:?}: the node's own line comes first"
        );
        assert_eq!(
            &lines[1..],
            &want[..],
            "{path:?}: ladder lines drifted from the contract"
        );
    }
}

#[test]
fn the_real_runner_keys_sit_in_the_files_scopes_and_sensitivities_the_spec_gives_them() {
    let (schemas, _) = Schemas::bundled().unwrap();
    let node = |path: &str| {
        schemas
            .resolve(&fgos_yaml_doc::path::parse_path(path).unwrap())
            .unwrap_or_else(|| panic!("{path}: no schema node"))
    };
    // Account pools live in the accounts file and nowhere else.
    for path in [
        "runner.llmAccounts.pool.acct",
        "runner.providers.openai.accounts.acct",
    ] {
        let found = node(path);
        assert_eq!(
            (found.file, found.scope),
            ("accounts", "global-only"),
            "{path}"
        );
        assert_eq!(found.sensitivity, "secret-reference", "{path}");
    }
    // The seat-binding keys exist in the project file only.
    for path in [
        "runner.capabilities.any.tier",
        "runner.capabilities.any.maxTier",
        "runner.roles.red-team",
        "runner.personas.any",
    ] {
        assert_eq!(node(path).scope, "project-only", "{path}");
    }
    // What runs on this machine is read from the trusted main checkout.
    for path in [
        "runner.executor",
        "runner.executors.any",
        "runner.capabilities.any.confinement",
        "runner.capabilities.any.verify",
    ] {
        let found = node(path);
        assert_eq!(
            (found.sensitivity, found.scope),
            ("command", "both"),
            "{path}"
        );
    }
    // What a program is, what it is called and how little it is confined is the machine's own file's.
    for path in [
        "runner.executor.command",
        "runner.executor.args",
        "runner.executors.any.confinement.backend",
        "runner.executors.any.confinement.privateHome",
        "runner.executors.any.confinement.isolatedSession",
        "runner.executors.any.invocations[0].command",
        "runner.executors.any.invocations[0].args",
        "runner.executors.any.invocations[0].permissionMode",
        "runner.executors.any.invocations[0].confinement.backend",
        "runner.capabilities.any.aliases",
    ] {
        assert_eq!(node(path).scope, "global-only", "{path}");
    }
    assert_eq!(node("runner.executor").absent, Some("detected"));

    // The same placement rules, through the snapshot: accounts out of the project file, seat keys out of the global file.
    let accounts = json!({ "runner": { "llmAccounts": { "pool": { "acct": { "label": "a" } } } } });
    assert_eq!(
        read_back("accounts-project", Some(&accounts), None).unwrap_err(),
        vec!["config-key-in-wrong-file"]
    );
    let seats = json!({ "runner": { "capabilities": { "x": { "tier": "standard" } } } });
    assert_eq!(
        read_back("seats-global", None, Some(&seats)).unwrap_err(),
        vec!["config-key-out-of-scope"]
    );
    read_back("seats-project", Some(&seats), None).unwrap();
}

#[test]
fn a_tier_cell_in_a_higher_layer_replaces_the_lower_layers_whole_cell_in_any_form() {
    // The standard holds an object at claude.mini and a string at claude.nano; the owner's global
    // file states a string and the project states an object, a list and a pooled string.
    let global = json!({ "runner": { "modelPolicies": { "claude": { "mini": "sonnet" } } } });
    let got = read_back("cell-string-over-object", None, Some(&global)).unwrap();
    assert_eq!(got["runner"]["modelPolicies"]["claude"]["mini"], "sonnet");

    let cells = [
        json!({ "model": "opus", "pool": "vertex" }),
        json!(["opus@vertex", { "model": "sonnet", "effort": "low" }]),
        json!("opus@vertex"),
    ];
    for (at, cell) in cells.into_iter().enumerate() {
        let project =
            json!({ "runner": { "modelPolicies": { "claude": { "nano": cell, "mini": cell } } } });
        let got = read_back(&format!("cell-form-{at}"), Some(&project), Some(&global)).unwrap();
        let policies = &got["runner"]["modelPolicies"]["claude"];
        assert_eq!(
            (&policies["nano"], &policies["mini"]),
            (&cell, &cell),
            "{cell}"
        );
    }
    for (at, bad) in [json!([]), json!({ "pool": "vertex" }), json!(""), json!(7)]
        .into_iter()
        .enumerate()
    {
        let project = json!({ "runner": { "modelPolicies": { "claude": { "nano": bad } } } });
        let refused = read_back(&format!("cell-bad-{at}"), Some(&project), None).unwrap_err();
        assert_eq!(refused, vec!["config-schema"], "{bad}");
    }
}
