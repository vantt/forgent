//! The compiled form the engine reads: what puts a YAML edit in force, what stays in force when it cannot, and what
//! a compile refuses without the owner.

use std::fs;
use std::path::{Path, PathBuf};

use fgos_workflow::definition::compile::{
    compile, compile_fixture, source_units, verified_unit, Compile, Compiled,
};
use fgos_workflow::definition::laws::{approver_lost_records, needs_owner};
use fgos_workflow::definition::{load_workflow, route_table, workflow_catalog};
use fgos_workflow::records::{records_of_item, ItemFacts, Next};
use serde_json::{json, Value};

/// A root with one domain `demo`, removed when dropped.
struct Root(tempfile::TempDir);

impl Root {
    fn new() -> Self {
        Root(tempfile::tempdir().unwrap())
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, rel: &str, text: &str) -> &Self {
        let file = self.path().join(rel);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
        self
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.path().join(rel)).unwrap()
    }

    fn compiled(&self) -> Value {
        serde_json::from_str(&self.read("domains/demo/compiled.json")).unwrap()
    }
}

const ONE: &str = "domains/demo/workflows/one.yaml";
const TWO: &str = "domains/demo/workflows/two.yaml";
const FILE: &str = "domains/demo/compiled.json";

/// A guide of `demo` whose one activity is run by `role`, with `tail` lines of the activity and `must` rows.
fn guide(role: &str, activity: &str, must: &str) -> String {
    format!(
        "milestones:\n  - id: done\nsteps:\n  - id: s\n    operations:\n      - id: op\n        role: {role}\n\
         activities:\n  - id: act\n    produces: [done]\n    operation: s/op\n{activity}must:\n{must}"
    )
}

const ROW: &str = "  - { id: row, guard: milestone-reached, subject: done, reason: r }\n";

fn tight() -> String {
    guide(
        "reviewer",
        "    effects: none\n    proof: gate-verdict\n",
        ROW,
    )
}

/// A compile of `root` against its own file, as in a main checkout; `q-yes` is the one approval.
fn against_itself(root: &Root, loosened_by: Option<&str>, check: bool) -> Result<Compiled, String> {
    compile(&Compile {
        root: root.path(),
        main_root: root.path(),
        payload: None,
        source_checkout: false,
        check,
        loosened_by,
        approve: &|question, _| match question {
            "q-yes" => Ok(()),
            other => Err(format!("question {other} is not answered Approve")),
        },
        resolves: &|named| match named.name.starts_with("absent") {
            true => Err("nothing ships it".into()),
            false => Ok(()),
        },
        only: None,
    })
    .map_err(|problems| problems.join("\n"))
}

#[test]
fn an_edited_workflow_is_in_force_only_once_it_compiles_and_a_failed_compile_keeps_the_old_form() {
    let root = Root::new();
    root.write(ONE, "title: before\nsteps:\n  - id: s\n");
    compile_fixture(root.path()).unwrap();
    let title = || load_workflow("demo/one", None, root.path()).unwrap().raw["title"].clone();
    root.write(ONE, "title: after\nsteps:\n  - id: s\n");
    assert_eq!(title(), json!("before"));
    let stale = against_itself(&root, None, true).unwrap().stale;
    assert_eq!(stale, [format!("{FILE} is behind its source")]);

    let old = root.read(FILE);
    root.write(TWO, "steps: [\n").write(
        "domains/demo/workflows/three.yaml",
        "id: demo/one\nsteps:\n  - id: s\n",
    );
    let refused = compile_fixture(root.path()).unwrap_err().join("\n");
    assert!(
        refused.contains("domains/demo/workflows/two.yaml: cannot be parsed")
            && refused.contains("is defined twice"),
        "every bad file is named: {refused}"
    );
    assert_eq!(root.read(FILE), old);

    fs::remove_file(root.path().join(TWO)).unwrap();
    fs::remove_file(root.path().join("domains/demo/workflows/three.yaml")).unwrap();
    compile_fixture(root.path()).unwrap();
    assert_eq!(title(), json!("after"));
    assert!(against_itself(&root, None, true).unwrap().stale.is_empty());
}

#[test]
fn an_uncompiled_source_is_refused_by_name_with_the_command_that_compiles_it() {
    let root = Root::new();
    root.write(ONE, "steps:\n  - id: s\n")
        .write("domains/demo/registry.yaml", "domain: demo\n")
        // What a plain copy of the sources wrote: no source digests, so not a compiled form.
        .write(
            FILE,
            r#"{"contract":{"id":"domain-compiled","version":1},"registry":{},"workflows":{}}"#,
        );
    let refused = load_workflow("demo/one", None, root.path())
        .unwrap_err()
        .message;
    assert!(
        refused.contains("demo/one")
            && refused.contains("carries no source digests")
            && refused.contains("fgos workflow compile"),
        "{refused}"
    );
    let table = route_table(&root.path().join("domains/demo"), &[])
        .unwrap_err()
        .message;
    assert!(table.contains("is not compiled"), "{table}");
    compile_fixture(root.path()).unwrap();
    assert_eq!(
        root.compiled()["registry"],
        json!({ "domain": "demo" }),
        "the registry key the work-item door reads stays"
    );
    root.write(TWO, "steps:\n  - id: s\n");
    let new = load_workflow("demo/two", None, root.path())
        .unwrap_err()
        .message;
    assert!(new.contains("\"demo/two\" is not compiled"), "{new}");
}

#[test]
fn one_unreadable_workflow_leaves_the_others_and_holds_its_items_by_name() {
    let root = Root::new();
    root.write(
        ONE,
        "runner: { kind: role, ref: lead }\nsteps:\n  - id: s\n",
    )
    .write(TWO, "steps:\n  - id: s\n")
    .write(
        "domains/demo/registry.yaml",
        "workflowFor:\n  \"*\":\n    \"item:init\": { should: demo/two, reason: r }\n",
    );
    compile_fixture(root.path()).unwrap();
    // A compiled form written by a newer binary: a proof kind this one has no check for.
    let mut doc = root.compiled();
    doc["workflows"]["two"] = serde_yaml_like(&guide(
        "reviewer",
        "    effects: none\n    proof: a-new-kind\n",
        ROW,
    ));
    root.write(FILE, &doc.to_string());

    let mut unreadable = Vec::new();
    let catalog = workflow_catalog(None, root.path(), Some(&mut unreadable)).unwrap();
    assert!(load_workflow("demo/one", None, root.path()).is_ok());
    let refused = load_workflow("demo/two", None, root.path())
        .unwrap_err()
        .message;
    assert!(refused.contains("proof must be one of"), "{refused}");
    assert_eq!(unreadable.len(), 1, "{unreadable:?}");
    let routes = route_table(&root.path().join("domains/demo"), &catalog).unwrap();
    let facts = ItemFacts {
        item: "x".into(),
        artifact: "item".into(),
        status: "init".into(),
        ceiling: Some("discovery".into()),
        ..Default::default()
    };
    assert_eq!(
        records_of_item(&facts, &routes, &catalog),
        Next::Record(
            json!({ "item": "x", "step": "demo/two", "hold": "workflow-unreadable:demo/two" })
        )
    );
}

/// The guide text as the value a compiled file holds for it.
fn serde_yaml_like(text: &str) -> Value {
    let root = Root::new();
    let readable = text.replace("a-new-kind", "gate-verdict");
    root.write(ONE, &readable);
    compile_fixture(root.path()).unwrap();
    let mut value = root.compiled()["workflows"]["one"].clone();
    value["activities"][0]["proof"] = json!("a-new-kind");
    value
}

#[test]
fn a_change_that_loosens_is_refused_without_an_approved_question_and_is_recorded_with_one() {
    let loosened = [
        (
            guide("reviewer", "    effects: none\n    proof: none\n", ROW),
            "loses its proof gate-verdict",
        ),
        (
            guide(
                "implementer",
                "    effects: none\n    proof: gate-verdict\n",
                ROW,
            ),
            "no longer has a read-only role",
        ),
        (
            guide(
                "implementer",
                "    effects: writes\n    proof: gate-verdict\n",
                ROW,
            ),
            "gains effects: writes",
        ),
        (
            "milestones:\n  - id: done\nsteps:\n  - id: s\nactivities: []\n".to_string()
                + "must:\n"
                + ROW,
            "which owed a proof, is removed",
        ),
        (
            guide(
                "reviewer",
                "    effects: none\n    proof: gate-verdict\n",
                "  []\n",
            ),
            "must row \"row\" is removed",
        ),
    ];
    for (source, named) in loosened {
        let root = Root::new();
        root.write(ONE, &tight());
        against_itself(&root, None, false).unwrap();
        let old = root.read(FILE);
        root.write(ONE, &source);

        let refused = against_itself(&root, None, false).unwrap_err();
        assert!(
            refused.contains(named) && refused.contains("refresh it first"),
            "{named}: {refused}"
        );
        let refused = against_itself(&root, Some("q-no"), false).unwrap_err();
        assert!(refused.contains("q-no is not answered"), "{refused}");
        assert_eq!(root.read(FILE), old, "{named}");

        let done = against_itself(&root, Some("q-yes"), false).unwrap();
        assert!(!done.loosened.is_empty(), "{named}");
        assert_eq!(
            root.compiled()["loosened"]["demo/one"][0]["question"],
            json!("q-yes")
        );
        // A branch whose main checkout still holds the tight form does not ask again.
        let main = Root::new();
        main.write(FILE, &old);
        compile(&Compile {
            root: root.path(),
            main_root: main.path(),
            payload: None,
            source_checkout: false,
            check: false,
            loosened_by: None,
            approve: &|_, _| Err("asked again".into()),
            resolves: &|_| Ok(()),
            only: None,
        })
        .unwrap_or_else(|problems| panic!("{named}: {problems:?}"));
        assert!(against_itself(&root, None, true).unwrap().stale.is_empty());

        // Tightening again drops the record, so the same loosening asks again.
        root.write(ONE, &tight());
        against_itself(&root, None, false).unwrap();
        assert_eq!(root.compiled().get("loosened"), None, "{named}");
    }
}

/// A guide of `demo` whose head `runner` puts out a settled discussion closed by `milestone`.
fn bound(runner: &str, accepted_by: &str, closure: &str) -> String {
    format!(
        "runner: {{ kind: role, ref: {runner} }}\noutput:\n  - {{ artifact: discussion, status: settled }}\n\
         milestones:\n  - {{ id: asked, acceptedBy: runner }}\n  - {{ id: done, acceptedBy: {accepted_by} }}\n\
         steps:\n  - id: s\n    operations:\n      - id: op\n\
         activities:\n  - {{ id: act, entry: [asked], produces: [done], operation: s/op, effects: none, proof: none }}\nclosure: [{closure}]\n"
    )
}

#[test]
fn a_persona_that_no_longer_needs_the_owner_is_refused_at_compile_and_in_check_mode_without_a_question(
) {
    let held = bound("writer", "owner", "done");
    for (how, source) in [
        ("changed approver", bound("writer", "reviewer", "done")),
        ("removed milestone", bound("writer", "owner", "asked")),
        ("changed runner", bound("another", "owner", "done")),
    ] {
        let root = Root::new();
        root.write(ONE, &held);
        against_itself(&root, None, false).unwrap();
        let old = root.read(FILE);
        root.write(ONE, &source);
        let named = "persona \"writer\" no longer needs the owner";
        for check in [false, true] {
            let refused = against_itself(&root, None, check).unwrap_err();
            assert!(refused.contains(named), "{how}, check {check}: {refused}");
        }
        assert_eq!(root.read(FILE), old, "{how}");

        against_itself(&root, Some("q-yes"), false).unwrap();
        assert_eq!(
            root.compiled()["loosened"]["demo/one"][0],
            json!({ "activity": "writer", "change": "approver-lost", "question": "q-yes" }),
            "{how}"
        );
        assert!(against_itself(&root, None, true).unwrap().stale.is_empty());

        // Restoring the approver drops the record, so the same loosening asks again. A restored runner takes the head
        // the changed form named out, which is a loosening of its own.
        root.write(ONE, &held);
        against_itself(&root, Some("q-yes"), false).unwrap();
        assert!(
            !root.read(FILE).contains("\"activity\": \"writer\""),
            "{how}"
        );
    }
}

#[test]
fn every_form_that_takes_an_approval_from_the_shipped_one_is_asked_about_and_an_approve_lifts_it() {
    let settled = bound("writer", "owner", "done");
    let release = Root::new();
    release.write(ONE, &settled).write(TWO, &settled);
    compile_fixture(release.path()).unwrap();
    let payload: PathBuf = release.path().into();
    let shipped = workflow_catalog(None, release.path(), None).unwrap();

    // `writer` stays bound by the second workflow, or is bound by none.
    let opened = bound("writer", "reviewer", "done");
    for (how, two) in [
        ("still bound elsewhere", &settled),
        ("bound nowhere", &opened),
    ] {
        let project = Root::new();
        project.write(ONE, &opened).write(TWO, two);
        let ask = |loosened_by: Option<&str>, check: bool| {
            compile(&Compile {
                root: project.path(),
                main_root: project.path(),
                payload: Some(&payload),
                source_checkout: false,
                check,
                loosened_by,
                approve: &|_, _| Ok(()),
                resolves: &|_| Ok(()),
                only: None,
            })
        };
        let needed = || {
            let form = workflow_catalog(None, project.path(), None).unwrap();
            let approved = approver_lost_records(&project.compiled())
                .into_iter()
                .map(|(persona, _)| persona)
                .collect();
            needs_owner(&form, &shipped, "a-new-head", &approved)
        };
        // A first compile and a later one over a file with no record both ask.
        for unrecorded in ["first compile", "file without a record"] {
            for check in [false, true] {
                let refused = ask(None, check).unwrap_err().join("\n");
                assert!(
                    refused.contains("demo/one: persona \"writer\" no longer needs the owner"),
                    "{how}, {unrecorded}, check {check}: {refused}"
                );
            }
            // Writes the project's form with no shipped one to hold it against, so with no record.
            compile_fixture(project.path()).unwrap();
            assert!(needed(), "{how}, {unrecorded}");
        }

        ask(Some("q-yes"), false).unwrap();
        assert_eq!(
            project.compiled()["loosened"]["demo/one"][0],
            json!({ "activity": "writer", "change": "approver-lost", "question": "q-yes" }),
            "{how}"
        );
        assert!(!needed(), "{how}");
        assert!(ask(None, true).unwrap().stale.is_empty(), "{how}");
        ask(None, false).unwrap();
        assert!(!needed(), "{how}: the record is carried");
    }
}

#[test]
fn removing_an_override_puts_the_shipped_form_back_in_force_and_drops_its_approvals() {
    // No other owner of this: the tightenings above restore the project's own file; here the shipped one returns.
    let strict = bound("writer", "owner", "done") + "must:\n" + ROW;
    let relaxed = bound("writer", "reviewer", "done");
    let release = Root::new();
    release.write(ONE, &strict);
    compile_fixture(release.path()).unwrap();
    let payload: PathBuf = release.path().into();
    let shipped = workflow_catalog(None, release.path(), None).unwrap();

    let project = Root::new();
    project
        .write(ONE, &strict)
        .write(TWO, "steps:\n  - id: s\n");
    compile_fixture(project.path()).unwrap();
    let main = Root::new();
    main.write(FILE, &project.read(FILE));
    let ask = |main_root: &Path, loosened_by: Option<&str>, check: bool| {
        compile(&Compile {
            root: project.path(),
            main_root,
            payload: Some(&payload),
            source_checkout: false,
            check,
            loosened_by,
            approve: &|_, _| Ok(()),
            resolves: &|_| Ok(()),
            only: None,
        })
        .map_err(|problems| problems.join("\n"))
    };
    project.write(ONE, &relaxed);
    ask(project.path(), Some("q-yes"), false).unwrap();
    let records = project.compiled()["loosened"]["demo/one"].to_string();
    assert!(
        records.contains("approver-lost") && records.contains("must-removed"),
        "{records}"
    );

    fs::remove_file(project.path().join(ONE)).unwrap();
    ask(project.path(), None, false).unwrap();
    assert_eq!(project.compiled().get("loosened"), None);
    // A branch whose main checkout still holds the override loses nothing by removing it.
    ask(main.path(), None, false).unwrap();

    project.write(ONE, &relaxed);
    for check in [false, true] {
        let refused = ask(project.path(), None, check).unwrap_err();
        assert!(
            refused.contains("demo/one: persona \"writer\" no longer needs the owner"),
            "check {check}: {refused}"
        );
    }
    // Put in force without the shipped form to hold it against, it carries no approval.
    compile_fixture(project.path()).unwrap();
    let form = workflow_catalog(None, project.path(), None).unwrap();
    let approved = approver_lost_records(&project.compiled())
        .into_iter()
        .map(|(persona, _)| persona)
        .collect();
    assert!(needs_owner(&form, &shipped, "writer", &approved));
}

#[test]
fn in_the_source_checkout_deleting_a_workflow_is_a_loosening_the_owner_approves_once() {
    // No other owner of this: elsewhere the payload is what a deletion falls back to; here it is made from the sources.
    let held = bound("writer", "owner", "done") + "must:\n" + ROW;
    let release = Root::new();
    release.write(ONE, &held);
    compile_fixture(release.path()).unwrap();
    let payload: PathBuf = release.path().into();

    let project = Root::new();
    // The unit's only workflow: its deletion leaves no source, and the approval still has to be kept.
    project.write(ONE, &held);
    compile_fixture(project.path()).unwrap();
    // The main checkout still holds the workflow, so every later compile measures the deletion again.
    let main = Root::new();
    main.write(FILE, &project.read(FILE));
    let ask = |loosened_by: Option<&str>, check: bool| {
        compile(&Compile {
            root: project.path(),
            main_root: main.path(),
            payload: Some(&payload),
            source_checkout: true,
            check,
            loosened_by,
            approve: &|_, _| Ok(()),
            resolves: &|_| Ok(()),
            only: None,
        })
        .map_err(|problems| problems.join("\n"))
    };
    let old = project.read(FILE);
    fs::remove_file(project.path().join(ONE)).unwrap();
    for check in [false, true] {
        let refused = ask(None, check).unwrap_err();
        for named in [
            "persona \"writer\" no longer needs the owner",
            "must row \"row\" is removed",
        ] {
            assert!(refused.contains(named), "check {check}: {refused}");
        }
    }
    assert_eq!(project.read(FILE), old);

    ask(Some("q-yes"), false).unwrap();
    let records = project.compiled()["loosened"]["demo/one"].clone();
    assert!(ask(None, true).unwrap().stale.is_empty());
    ask(None, false).unwrap();
    assert_eq!(project.compiled()["loosened"]["demo/one"], records);
    assert_eq!(project.compiled()["workflows"], json!({}));
    let unit = source_units(project.path()).remove(0);
    assert!(verified_unit(project.path(), Some(&payload), true, &unit));

    // A route to the deleted workflow is not saved by the payload that still ships it.
    project.write(
        "domains/demo/registry.yaml",
        "workflowFor:\n  \"*\":\n    \"item:init\": { should: demo/one, reason: r }\n",
    );
    let refused = ask(None, true).unwrap_err();
    assert!(
        refused.contains("registry.yaml") && refused.contains("demo/one"),
        "{refused}"
    );
}

#[test]
fn a_compiled_file_is_verified_only_while_it_is_what_its_source_gives() {
    let root = Root::new();
    root.write(ONE, &bound("writer", "owner", "done"));
    compile_fixture(root.path()).unwrap();
    let unit = source_units(root.path()).remove(0);
    let verified = || verified_unit(root.path(), None, false, &unit);
    assert!(verified());
    let good = root.read(FILE);

    for hand_edited in [
        good.replace("\"acceptedBy\": \"owner\"", "\"acceptedBy\": \"reviewer\""),
        good.replace("\"ref\": \"writer\"", "\"ref\": \"another\""),
    ] {
        assert_ne!(hand_edited, good);
        root.write(FILE, &hand_edited);
        assert!(!verified());
        assert_eq!(root.read(FILE), hand_edited, "verifying writes nothing");
    }
    root.write(FILE, &good);
    root.write(ONE, &bound("writer", "reviewer", "done"));
    assert!(!verified(), "behind its source");
    fs::remove_file(root.path().join(FILE)).unwrap();
    assert!(!verified(), "missing");
}

#[test]
fn the_first_compile_of_a_project_reports_loosenings_against_the_release_and_refuses_none() {
    let release = Root::new();
    release.write(ONE, &tight());
    compile_fixture(release.path()).unwrap();
    let project = Root::new();
    project.write(
        ONE,
        &guide("reviewer", "    effects: none\n    proof: none\n", ROW),
    );
    let payload: PathBuf = release.path().into();
    let done = compile(&Compile {
        root: project.path(),
        main_root: project.path(),
        payload: Some(&payload),
        source_checkout: false,
        check: false,
        loosened_by: None,
        approve: &|_, _| Err("never asked".into()),
        resolves: &|_| Ok(()),
        only: None,
    })
    .unwrap();
    assert_eq!(
        done.loosened,
        ["demo/one: activity \"act\" loses its proof gate-verdict"]
    );
    assert_eq!(done.changed, ["changed demo/one"]);
}

#[test]
fn the_sample_fixture_is_compiled_from_its_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let done = compile(&Compile {
        root: &root,
        main_root: &root,
        payload: None,
        source_checkout: false,
        check: true,
        loosened_by: None,
        approve: &|_, _| Ok(()),
        resolves: &|_| Ok(()),
        only: None,
    })
    .unwrap();
    assert_eq!(done.stale, Vec::<String>::new());
}

#[test]
fn a_key_nothing_reads_fails_the_compile_but_not_the_load_of_the_form_in_force() {
    let root = Root::new();
    let good = "title: t\nsteps:\n  - id: s\n";
    root.write(ONE, good);
    compile_fixture(root.path()).unwrap();
    for (bad, at) in [
        (
            guide(
                "reviewer",
                "    effects: none\n    proof: gate-verdict\n    persona: p\n",
                ROW,
            ),
            "activity \"act\" has a key nothing reads: \"persona\"",
        ),
        (
            guide(
                "reviewer",
                "    effects: none\n    proof: gate-verdict\n    unit: { personna: p }\n",
                ROW,
            ),
            "activity \"act\" unit has a key nothing reads: \"personna\"",
        ),
        (
            guide(
                "reviewer\n        skill: x",
                "    effects: none\n    proof: gate-verdict\n",
                ROW,
            ),
            "operation \"s/op\" has a key nothing reads: \"skill\"",
        ),
    ] {
        root.write(ONE, &bad);
        let refused = against_itself(&root, None, true).unwrap_err();
        assert!(refused.contains(at), "{refused}");
    }

    // A compiled file that already holds such a key still loads.
    let mut compiled = root.compiled();
    compiled["workflows"]["one"]["steps"][0]["operations"] =
        json!([{ "id": "op", "leftover": true }]);
    root.write(FILE, &compiled.to_string());
    load_workflow("demo/one", None, root.path()).unwrap();
}

#[test]
fn a_task_spec_skill_or_persona_that_does_not_resolve_fails_the_compile_by_name() {
    let root = Root::new();
    for (written, at) in [
        (
            "steps:\n  - id: s\n    skill: absent-skill\n",
            "skill \"absent-skill\" does not resolve",
        ),
        (
            "steps:\n  - id: s\n    operations:\n      - { id: op, taskSpec: absent-spec }\n",
            "taskSpec \"absent-spec\" does not resolve",
        ),
        (
            "steps:\n  - id: s\n    units:\n      - id: u\n        template: { capability: c, persona: absent-persona }\n",
            "persona \"absent-persona\" does not resolve",
        ),
    ] {
        root.write(ONE, written);
        let refused = against_itself(&root, None, false).unwrap_err();
        assert!(refused.contains(at), "{refused}");
    }
    // A task-spec the file does not write is filled in from the operation's id and is not looked up.
    root.write(
        ONE,
        "steps:\n  - id: s\n    operations:\n      - id: absent-op\n",
    );
    against_itself(&root, None, false).unwrap();
}

#[test]
fn a_declaration_nothing_can_use_and_an_unreachable_closure_fail_the_compile_by_name() {
    let root = Root::new();
    let base = |activity: &str, tail: &str| {
        format!(
            "milestones:\n  - id: in\n  - id: done\nsteps:\n  - id: s\n    operations:\n      - id: op\n\
             activities:\n  - {{ id: act, entry: [in], produces: [done], effects: none, proof: gate-verdict, {activity} }}\n{tail}"
        )
    };
    for (text, at) in [
        (
            base("operation: none", ""),
            "operation \"s/op\" is named by no activity",
        ),
        (
            base(
                "operation: s/op, unit: { seatPersonas: { red-team: p } }",
                "",
            ),
            "activity \"act\" declares seatPersonas",
        ),
        (
            base("operation: s/op, unit: { kind: integrate, persona: p }", ""),
            "declares a persona, and an integrate activity",
        ),
        (
            base("operation: s/op", "closure: [done, in]\n")
                .replace("produces: [done]", "produces: []"),
            "closure milestone \"done\" is unreachable",
        ),
    ] {
        root.write(ONE, &text);
        let refused = against_itself(&root, None, false).unwrap_err();
        assert!(refused.contains(at), "{refused}");
    }
    root.write(ONE, &base("operation: s/op", "closure: [done]\n"));
    against_itself(&root, None, false).unwrap();
}
