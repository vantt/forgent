//! The two laws read from a workflow about the head that runs it: whether it needs the owner, and what its branch may
//! land.

use std::collections::BTreeSet;
use std::fs;

use fgos_workflow::definition::compile::compile_fixture;
use fgos_workflow::definition::laws::{approver_lost_records, land_scope, needs_owner};
use fgos_workflow::definition::{validate_workflow, workflow_catalog, CatalogEntry, Source};
use serde_json::json;

/// A workflow `demo/talk` run by the head `runner`, putting out `output` and closed by a milestone `acceptedBy`.
fn talk(runner: &str, output: &str, accepted_by: &str, tail: &str) -> String {
    format!(
        "runner: {{ kind: role, ref: {runner} }}\noutput:\n  - {{ {output} }}\n\
         milestones:\n  - {{ id: done, acceptedBy: \"{accepted_by}\" }}\nsteps:\n  - id: s\n    operations:\n      - id: op\n\
         activities:\n  - {{ id: act, produces: [done], operation: s/op, effects: none, proof: none }}\nclosure: [done]\n{tail}"
    )
}

const SETTLED: &str = "artifact: discussion, status: settled";

fn catalog(source: &str) -> Vec<CatalogEntry> {
    catalog_of(&[("talk", source)])
}

fn catalog_of(files: &[(&str, &str)]) -> Vec<CatalogEntry> {
    let root = tempfile::tempdir().unwrap();
    let workflows = root.path().join("domains/demo/workflows");
    fs::create_dir_all(&workflows).unwrap();
    for (name, source) in files {
        fs::write(workflows.join(format!("{name}.yaml")), source).unwrap();
    }
    compile_fixture(root.path()).unwrap();
    workflow_catalog(None, root.path(), None).unwrap()
}

#[test]
fn an_unapproved_weaker_project_form_makes_every_head_need_the_owner() {
    let shipped = catalog(&talk("writer", SETTLED, "owner", ""));
    // The project hands the workflow to another head and drops the owner from its closing milestone.
    let weaker = catalog(&talk("editor", SETTLED, "reviewer", ""));
    let heads = ["writer", "editor", "a-head-that-runs-no-workflow"];
    let record = json!({ "loosened": { "demo/talk": [
        { "activity": "writer", "change": "approver-lost", "question": "q-1" },
    ] } });
    // What the host hands in: the personas of the records whose question the owner answered `Approve`.
    let approved = |compiled: &serde_json::Value, answer: &str| -> BTreeSet<String> {
        approver_lost_records(compiled)
            .into_iter()
            .filter(|_| answer == "Approve")
            .map(|(persona, _)| persona)
            .collect()
    };
    for (how, compiled, answer, needed) in [
        ("no record", json!({}), "Approve", true),
        ("unapproved record", record.clone(), "Reject", true),
        ("the owner's Approve", record, "Approve", false),
    ] {
        let approved = approved(&compiled, answer);
        for head in heads {
            assert_eq!(
                needs_owner(&weaker, &shipped, head, &approved),
                needed,
                "{how}: {head}"
            );
        }
    }

    // Opening one workflow stays a doubt while another still binds the same head.
    let other = talk("writer", "artifact: plan, status: ready", "owner", "");
    let shipped = catalog_of(&[
        ("talk", &talk("writer", SETTLED, "owner", "")),
        ("draft", &other),
    ]);
    let weaker = catalog_of(&[
        ("talk", &talk("editor", SETTLED, "reviewer", "")),
        ("draft", &other),
    ]);
    for head in heads {
        assert!(
            needs_owner(&weaker, &shipped, head, &BTreeSet::new()),
            "{head}"
        );
    }
}

#[test]
fn a_shipped_workflow_the_project_does_not_define_is_in_force_as_shipped() {
    let shipped = catalog(&talk("writer", SETTLED, "owner", ""));
    let unrelated = talk("editor", "artifact: plan, status: done", "reviewer", "");
    for project in [catalog_of(&[("notes", &unrelated)]), Vec::new()] {
        assert!(needs_owner(&project, &shipped, "writer", &BTreeSet::new()));
        assert!(!needs_owner(&project, &shipped, "editor", &BTreeSet::new()));
    }
}

#[test]
fn the_runner_of_an_end_state_needs_the_owner_when_some_part_of_accepted_by_is_the_owner_alone() {
    let none = BTreeSet::new();
    for (accepted_by, needed) in [
        ("owner", true),
        ("reviewer and owner", true),
        ("owner and reviewer", true),
        ("reviewer or owner", false),
        ("reviewer", false),
        ("runner", false),
        // Text that does not parse is a doubt, and a doubt needs the owner.
        ("approve door", true),
        ("reviewer and", true),
        ("Reviewer", true),
    ] {
        let form = catalog(&talk("writer", SETTLED, accepted_by, ""));
        assert_eq!(
            needs_owner(&form, &form, "writer", &none),
            needed,
            "{accepted_by}"
        );
        assert!(!needs_owner(&form, &form, "other", &none), "{accepted_by}");
    }
    for (output, needed) in [
        ("artifact: plan, status: ready", true),
        ("artifact: plan, status: done", false),
    ] {
        let form = catalog(&talk("writer", output, "owner", ""));
        assert_eq!(
            needs_owner(&form, &form, "writer", &none),
            needed,
            "{output}"
        );
    }
}

#[test]
fn a_form_weaker_than_the_shipped_one_counts_only_with_the_owners_recorded_approve() {
    let shipped = catalog(&talk("writer", SETTLED, "owner", ""));
    let weaker = catalog(&talk("writer", SETTLED, "reviewer", ""));
    assert!(needs_owner(&weaker, &shipped, "writer", &BTreeSet::new()));
    let approved = BTreeSet::from(["writer".to_string()]);
    assert!(!needs_owner(&weaker, &shipped, "writer", &approved));
    // An approve never weakens a form that still asks.
    assert!(needs_owner(&shipped, &shipped, "writer", &approved));

    let compiled = json!({ "loosened": { "demo/talk": [
        { "activity": "writer", "change": "approver-lost", "question": "q-1" },
        { "activity": "act", "change": "removed", "question": "q-2" },
    ] } });
    assert_eq!(
        approver_lost_records(&compiled),
        [("writer".to_string(), "q-1".to_string())]
    );
}

#[test]
fn a_definition_that_cannot_be_used_makes_every_head_need_the_owner_and_land_its_own_only() {
    let mut form = catalog(&talk(
        "writer",
        SETTLED,
        "reviewer",
        "land: { scope: [own, \"new:notes\"] }\n",
    ));
    assert_eq!(
        land_scope(&form, "writer").new_under,
        BTreeSet::from(["notes".to_string()])
    );
    form[0].refusal = Some("cannot be validated".into());
    assert!(needs_owner(&form, &form, "anyone", &BTreeSet::new()));
    let scope = land_scope(&form, "writer");
    assert!(scope.own && scope.new_under.is_empty());
}

#[test]
fn a_heads_land_scope_is_what_its_workflow_declares_and_its_own_directory_without_one() {
    let declared = catalog(&talk(
        "writer",
        SETTLED,
        "owner",
        "land: { scope: [\"new:plans/notes\"] }\n",
    ));
    let scope = land_scope(&declared, "writer");
    assert!(!scope.own);
    assert_eq!(scope.new_under, BTreeSet::from(["plans/notes".to_string()]));
    let bare = catalog(&talk("writer", SETTLED, "owner", ""));
    assert_eq!(bare[0].workflow.get("land"), None);
    for scope in [
        land_scope(&bare, "writer"),
        land_scope(&declared, "a-head-that-runs-no-workflow"),
    ] {
        assert!(scope.own && scope.new_under.is_empty(), "{scope:?}");
    }
}

#[test]
fn a_land_entry_that_is_no_known_word_or_plain_directory_is_refused() {
    let with = |land: serde_json::Value| {
        validate_workflow(
            &json!({ "id": "demo/talk", "steps": [{ "id": "s" }], "land": land }),
            Source::Registered,
        )
    };
    assert!(with(json!({ "scope": ["own", "new:plans/notes"] })).is_ok());
    for land in [
        json!({ "scope": [] }),
        json!({ "scope": ["all"] }),
        json!({ "scope": ["new:"] }),
        json!({ "scope": ["new:/etc"] }),
        json!({ "scope": ["new:plans/../.."] }),
        json!({ "scope": ["new:.fgos"] }),
        json!({ "scope": ["new:plans/*"] }),
        json!({ "scope": ["own"], "more": 1 }),
        json!(["own"]),
    ] {
        let refused = with(land.clone()).expect_err(&land.to_string()).message;
        assert!(refused.contains("land"), "{refused}");
    }
}
