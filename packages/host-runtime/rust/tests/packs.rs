//! The domain pack manifest reader (`fgos_host_runtime::packs`): the one place every shape rule of
//! `domain-pack.v1` is enforced. New file: the module is new.

use fgos_host_runtime::packs::{self, PackManifest, PlanModelDecl};

const PERSONAS: &[&str] = &["head", "lead", "planner"];

const GOOD: &str = "\
contract: domain-pack.v1
name: demo
version: 0.1.0
binary: fgos-demo
verbs:
  - name: tool
    invoke: fgos demo tool <run|show>
    description: A demo verb.
    subcommands:
      run:
        description: Run it.
        parameters:
          type: object
          properties:
            fast:
              type: boolean
            target:
              type: string
      show:
        description: Show it.
permissions:
  planner:
    - prefix: demo tool show
      decision: allow
      read: true
";

fn scene(text: &str) -> std::path::PathBuf {
    let root = fgos_process::test_support::temp_dir().join(format!(
        "fgos-packs-{}-{}",
        std::process::id(),
        text.len()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("domains/demo")).unwrap();
    std::fs::write(root.join("domains/demo/pack.yaml"), text).unwrap();
    root
}

fn refused(text: &str) -> &'static str {
    packs::parse(text, "demo", PERSONAS).unwrap_err().code
}

#[test]
fn a_pack_manifest_loads_its_verbs_and_rows_and_each_malformed_one_is_refused_by_name() {
    let root = scene(GOOD);
    let manifest: PackManifest = packs::load(&root, "demo", PERSONAS).unwrap();
    assert_eq!(manifest.binary, "fgos-demo");
    assert_eq!(manifest.verb_names(), ["tool"]);
    assert!(manifest.has("tool", "run") && !manifest.has("tool", "nope"));
    assert_eq!(
        manifest.flags("tool", Some("run")),
        ["dir", "json", "help", "fast", "target"]
    );
    assert_eq!(
        manifest.flags("tool", Some("show")),
        ["dir", "json", "help"]
    );
    assert_eq!(manifest.permissions["planner"].len(), 1);
    assert_eq!(manifest.generated_files, None);
    let generating = packs::parse(
        &format!("{GOOD}generatedFiles: verify.regenerate.files\n"),
        "demo",
        PERSONAS,
    )
    .unwrap();
    assert_eq!(
        generating.generated_files.as_deref(),
        Some("verify.regenerate.files")
    );
    assert_eq!(manifest.plan_model, None);
    let planning = packs::parse(
        &format!("{GOOD}planModel:\n  contract: demo-v1\n  files: briefs/*/brief.md\n  check: tool run\n"),
        "demo",
        PERSONAS,
    )
    .unwrap();
    assert_eq!(
        planning.plan_model,
        Some(PlanModelDecl {
            contract: "demo-v1".into(),
            files: "briefs/*/brief.md".into(),
            check: vec!["tool".into(), "run".into()],
        })
    );

    // Missing file, and a name that is not a word is refused before it is joined to a path.
    assert_eq!(
        packs::load(&root, "other", PERSONAS).unwrap_err().code,
        "pack-manifest-missing"
    );
    for name in ["../demo", "de/mo", "Demo", ""] {
        assert_eq!(
            packs::load(&root, name, PERSONAS).unwrap_err().code,
            "pack-manifest-invalid",
            "{name}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);

    assert_eq!(refused("contract: [unclosed\n"), "pack-manifest-invalid");
    assert_eq!(
        refused(&GOOD.replace("domain-pack.v1", "domain-pack.v2")),
        "pack-manifest-invalid"
    );
    assert_eq!(
        refused(&GOOD.replace("name: demo", "name: other")),
        "pack-name-mismatch"
    );
    assert_eq!(
        refused(&GOOD.replace("prefix: demo tool show", "prefix: other tool")),
        "pack-row-outside-namespace"
    );
    assert_eq!(
        refused(&GOOD.replace("prefix: demo tool show", "prefix: demo")),
        "pack-row-outside-namespace"
    );
    assert_eq!(
        refused(&GOOD.replace("prefix: demo tool show", "prefix: 'demo tool '")),
        "pack-row-outside-namespace"
    );
    assert_eq!(
        refused(&GOOD.replace("  planner:\n", "  nobody:\n")),
        "pack-manifest-invalid"
    );
    assert_eq!(
        refused(&GOOD.replace("      read: true\n", "      policy: node\n")),
        "pack-manifest-invalid"
    );
    for bad in ["''", "[a, b]", "7"] {
        assert_eq!(
            refused(&format!("{GOOD}generatedFiles: {bad}\n")),
            "pack-manifest-invalid",
            "{bad}"
        );
    }
    // A plan model is exactly contract, files and check; files is a repository-relative glob with a literal first
    // segment; check names a verb of the pack and its sub-command.
    let model = |contract: &str, files: &str, check: &str| {
        format!("{GOOD}planModel:\n  contract: {contract}\n  files: {files}\n  check: {check}\n")
    };
    for bad in [
        format!("{GOOD}planModel: plans/*/plan.md\n"),
        format!("{GOOD}planModel:\n  contract: demo-v1\n  files: briefs/*/brief.md\n"),
        format!(
            "{}  extra: x\n",
            model("demo-v1", "briefs/*/brief.md", "tool run")
        ),
        model("''", "briefs/*/brief.md", "tool run"),
        model("[a]", "briefs/*/brief.md", "tool run"),
        model("demo-v1", "'**/plan.md'", "tool run"),
        model("demo-v1", "'*/plan.md'", "tool run"),
        model("demo-v1", "/briefs/*/brief.md", "tool run"),
        model("demo-v1", "briefs/../brief.md", "tool run"),
        model("demo-v1", "briefs//brief.md", "tool run"),
        model("demo-v1", "briefs/a**/brief.md", "tool run"),
        model("demo-v1", "briefs/*/brief.md", "nope run"),
        model("demo-v1", "briefs/*/brief.md", "tool"),
        model("demo-v1", "briefs/*/brief.md", "tool nope"),
        model("demo-v1", "briefs/*/brief.md", "'tool run more'"),
    ] {
        assert_eq!(refused(&bad), "pack-manifest-invalid", "{bad}");
    }
    assert_eq!(
        refused(&GOOD.replace(
            "    subcommands:\n",
            "  - name: tool\n    invoke: x\n    description: y\n    subcommands:\n"
        )),
        "pack-manifest-invalid"
    );
}

#[test]
fn a_ticket_key_stands_only_on_an_allow_row_as_a_list_of_flag_names() {
    // New shape rule of a row; no other test reads `ticket`.
    let ticketed = |decision: &str, ticket: &str| {
        GOOD.replace(
            "      decision: allow\n",
            &format!("      decision: {decision}\n      ticket: {ticket}\n"),
        )
    };
    for good in ["{flags: [base, target-dir]}", "{flags: []}"] {
        let manifest = packs::parse(&ticketed("allow", good), "demo", PERSONAS).unwrap();
        assert!(manifest.permissions["planner"][0]["ticket"]["flags"].is_array());
    }
    for decision in ["deny", "ask"] {
        assert_eq!(
            refused(&ticketed(decision, "{flags: [base]}")),
            "pack-manifest-invalid",
            "{decision}"
        );
    }
    for bad in [
        "true",
        "[base]",
        "{}",
        "{flags: base}",
        "{flags: [--base]}",
        "{flags: [Base]}",
        "{flags: [7]}",
        "{flags: [worktree]}",
        "{flags: [json]}",
        "{flags: [base], wait: 1}",
    ] {
        assert_eq!(
            refused(&ticketed("allow", bad)),
            "pack-manifest-invalid",
            "{bad}"
        );
    }
}

#[test]
fn the_shipped_coding_pack_gives_a_lead_a_ticketed_verify_and_denies_every_other_head() {
    let checkout = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let coding = packs::load(&checkout, "coding", &["head", "lead"]).unwrap();
    assert_eq!(
        serde_json::to_value(&coding.permissions).unwrap(),
        serde_json::json!({
            "head": [{"prefix": "coding verify", "decision": "deny"}],
            "lead": [{"prefix": "coding verify", "decision": "allow", "ticket": {"flags": ["base", "moment"]}}],
        })
    );
}

#[test]
fn a_leaf_is_a_read_only_when_it_says_so_and_every_leaf_of_the_coding_pack_says_which_it_is() {
    // No other test reads `effect`: the manifest reader owns it.
    let marked = GOOD.replace(
        "        description: Show it.\n",
        "        description: Show it.\n        effect: read\n",
    );
    let manifest = packs::parse(&marked, "demo", PERSONAS).unwrap();
    // `run` declares no effect, so it counts as a write.
    assert_eq!(manifest.read_leaves(), [["demo", "tool", "show"]]);
    for bad in ["reads", "true", "''"] {
        let text = marked.replace("effect: read", &format!("effect: {bad}"));
        assert_eq!(refused(&text), "pack-manifest-invalid", "{bad}");
    }

    let checkout = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let coding = packs::load(&checkout, "coding", &["head", "lead"]).unwrap();
    for entry in &coding.verbs {
        let leaves: Vec<_> = match entry["subcommands"].as_object() {
            Some(subs) => subs.values().collect(),
            None => vec![entry],
        };
        for leaf in leaves {
            assert!(leaf["effect"].is_string(), "{}: {leaf}", entry["name"]);
        }
    }
}
