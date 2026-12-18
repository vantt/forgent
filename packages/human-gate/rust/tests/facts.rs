//! `decide` from the facts of the action: the risk class comes from the paths written or deleted, from deleting
//! tracked files and from reach outside the worktree, never from words; a raised reason only turns `auto` into
//! `ask`; facts that cannot be read deny by name. The size, open-item and cost axes: `tests/decide.rs`.

use fgos_human_gate::decide::{decide, risk_class, Decision, Verdict, COST_REVERSIBLE};
use fgos_human_gate::frame::RiskClass;
use fgos_human_gate::risk::{classes_from_config, PathClass};
use fgos_human_gate::subject::{
    child_footprints, ApprovedScope, Facts, Hint, Subject, SubjectKind, WorkFacts,
};
use serde_json::json;

const CLEAN: &str = "# plan\n\n## Outstanding questions\n\nNone\n";

fn classes() -> Vec<PathClass> {
    classes_from_config(&json!({
        "riskPaths": { "classes": {
            "migrations": { "risk": "high", "patterns": ["**/migrations/**"] },
            "ci": { "risk": "medium", "patterns": [".github/workflows/**"] }
        } }
    }))
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

/// A context gate on a light item with a clear artifact, whose action has `facts`.
fn subject(kind: SubjectKind, facts: Facts, raise: &[&str]) -> Subject {
    Subject {
        facts,
        raise: strings(raise),
        hint: Hint {
            work: Some(WorkFacts {
                size: Some("light".into()),
                footprint: Vec::new(),
            }),
            artifact_text: Some(CLEAN.into()),
            plan_text: Some(CLEAN.into()),
            cost: Some(COST_REVERSIBLE.into()),
            approved_scope: None,
        },
        ..Subject::new(kind, "work:w-1")
    }
}

fn writes(list: &[&str]) -> Facts {
    Facts {
        writes: strings(list),
        ..Facts::default()
    }
}

fn decided(subject: &Subject) -> Decision {
    decide(subject, "heavy", &classes())
}

#[test]
fn the_class_comes_from_the_written_paths_and_only_a_low_class_runs_alone() {
    let rows: &[(&[&str], RiskClass, Verdict, &[&str])] = &[
        (
            &["src/a.rs", "docs/b.md"],
            RiskClass::Low,
            Verdict::Auto,
            &[],
        ),
        (
            &["src/a.rs", ".github/workflows/ci.yml"],
            RiskClass::Medium,
            Verdict::Ask,
            &["risk:medium", "risk-path:ci"],
        ),
        (
            &["db/migrations/001.sql", ".github/workflows/ci.yml"],
            RiskClass::High,
            Verdict::Ask,
            &["risk:high", "risk-path:migrations", "risk-path:ci"],
        ),
    ];
    for kind in [SubjectKind::Context, SubjectKind::Plan] {
        for (paths, class, verdict, reasons) in rows {
            let s = subject(kind, writes(paths), &[]);
            assert_eq!(risk_class(&s, &classes()), *class, "{kind:?} {paths:?}");
            let got = decided(&s);
            assert_eq!(
                (got.decision, got.reasons.clone()),
                (*verdict, strings(reasons)),
                "{kind:?} {paths:?}"
            );
        }
    }
}

#[test]
fn deleting_tracked_files_or_reaching_outside_the_worktree_is_high_whatever_the_paths() {
    let deletes = Facts {
        deletes: strings(&["docs/old.md"]),
        ..Facts::default()
    };
    let reach = Facts {
        outside_reach: strings(&["/etc/hosts"]),
        ..writes(&["docs/a.md"])
    };
    for (facts, reason) in [(deletes, "deletes-tracked-files"), (reach, "outside-reach")] {
        let s = subject(SubjectKind::Context, facts, &[]);
        assert_eq!(risk_class(&s, &[]), RiskClass::High, "{reason}");
        let got = decide(&s, "heavy", &[]);
        assert_eq!(got.decision, Verdict::Ask, "{reason}");
        assert_eq!(got.reasons, ["risk:high", reason], "{reason}");
    }
}

#[test]
fn the_items_own_words_never_change_the_decision() {
    // The hint carries no title or description any more: a risky word has nowhere to be read. The only words a
    // policy reads are the gated artifact's mechanical open-item markers (`tests/decide.rs`).
    let s = subject(SubjectKind::Context, writes(&["src/auth/payment.rs"]), &[]);
    assert_eq!(decided(&s).decision, Verdict::Auto);
}

#[test]
fn a_raised_reason_turns_auto_into_ask_and_never_into_auto() {
    let low = subject(
        SubjectKind::Plan,
        writes(&["src/a.rs"]),
        &["blast radius: 40 callers"],
    );
    let got = decided(&low);
    assert_eq!(
        (got.decision, got.reasons),
        (Verdict::Ask, strings(&["raised:blast radius: 40 callers"]))
    );
    let high = subject(
        SubjectKind::Plan,
        writes(&["db/migrations/1.sql"]),
        &["agent judgment"],
    );
    let got = decided(&high);
    assert_eq!(got.decision, Verdict::Ask);
    assert_eq!(
        got.reasons.last().map(String::as_str),
        Some("raised:agent judgment")
    );
}

#[test]
fn a_merge_asks_only_for_high_facts_of_its_real_diff_at_any_level() {
    // A merge has no Work hint: its facts are the real diff, and the level, size, artifact and cost never enter.
    let merge = |facts: Facts, raise: &[&str]| Subject {
        facts,
        raise: strings(raise),
        digest: Some("patch-1".into()),
        ..Subject::new(SubjectKind::Merge, "work:w-1")
    };
    for level in ["off", "heavy"] {
        for (facts, verdict, reasons) in [
            (writes(&["src/a.rs"]), Verdict::Auto, Vec::<&str>::new()),
            (
                writes(&[".github/workflows/ci.yml"]),
                Verdict::Auto,
                Vec::new(),
            ),
            (
                writes(&["db/migrations/1.sql"]),
                Verdict::Ask,
                vec!["risk:high", "risk-path:migrations"],
            ),
            (
                Facts {
                    deletes: strings(&["docs/old.md"]),
                    ..writes(&["src/a.rs"])
                },
                Verdict::Ask,
                vec!["risk:high", "deletes-tracked-files"],
            ),
        ] {
            let got = decide(&merge(facts.clone(), &[]), level, &classes());
            assert_eq!(
                (got.decision, got.reasons),
                (verdict, strings(&reasons)),
                "{facts:?} at {level}"
            );
        }
    }
    let raised = decide(
        &merge(writes(&["src/a.rs"]), &["owner asked"]),
        "heavy",
        &classes(),
    );
    assert_eq!(
        (raised.decision, raised.reasons),
        (Verdict::Ask, strings(&["raised:owner asked"]))
    );
}

/// A merge of `facts` whose hint carries an approved scope of `scope` (none when `scope` is `None`).
fn scoped_merge(facts: Facts, scope: Option<&[&str]>, raise: &[&str]) -> Subject {
    let mut subject = Subject {
        facts,
        raise: strings(raise),
        digest: Some("patch-1".into()),
        ..Subject::new(SubjectKind::Merge, "work:w-1")
    };
    subject.hint.approved_scope = scope.map(|paths| ApprovedScope {
        paths: strings(paths),
        source: "plan:p@b1".into(),
    });
    subject
}

// New rule: no other test gives a merge an approved scope. Inside the scope, with every high class it writes named by
// an entry that holds the write, a high merge runs alone and says why; every other case keeps today's reasons exactly.
#[test]
fn a_high_merge_inside_an_approved_scope_naming_each_class_runs_alone_and_anything_else_asks_as_today(
) {
    let classes = classes_from_config(&json!({
        "riskPaths": { "classes": {
            "migrations": { "risk": "high", "patterns": ["**/migrations/**"] },
            "gate": { "risk": "high", "patterns": ["packages/human-gate/**"] },
            "contracts": { "risk": "high", "patterns": ["packages/*/contracts/**"] },
            "ci": { "risk": "medium", "patterns": [".github/workflows/**"] }
        } }
    }));
    let scope: &[&str] = &[
        "packages/human-gate/rust/src/**",
        "packages/land/contracts/**",
        "db/migrations/1.sql",
        "docs/**",
        ".github/workflows/**",
    ];
    let inside = || {
        writes(&[
            "packages/human-gate/rust/src/decide.rs",
            "packages/land/contracts/land.v1.json",
            "db/migrations/1.sql",
            "docs/a.md",
            ".github/workflows/ci.yml",
        ])
    };
    let today = |facts: &Facts, raise: &[&str]| {
        decide(&scoped_merge(facts.clone(), None, raise), "off", &classes)
    };
    let granted = decide(&scoped_merge(inside(), Some(scope), &[]), "off", &classes);
    assert_eq!(
        (granted.decision, granted.reasons),
        (Verdict::Auto, strings(&["approved-scope:plan:p@b1"]))
    );
    let with = |extra: &[&str]| {
        let mut facts = inside();
        facts.writes.extend(strings(extra));
        facts
    };
    let asks: Vec<(&str, Facts, Vec<&str>, &[&str])> = vec![
        (
            "one write outside the scope",
            with(&["src/outside.rs"]),
            vec![],
            scope,
        ),
        (
            "a high write outside the scope",
            with(&["packages/git/src/lib.rs"]),
            vec![],
            scope,
        ),
        (
            "one deletion inside the scope",
            Facts {
                deletes: strings(&["docs/old.md"]),
                ..inside()
            },
            vec![],
            scope,
        ),
        (
            "reach outside the worktree",
            Facts {
                outside_reach: strings(&["/etc/hosts"]),
                ..inside()
            },
            vec![],
            scope,
        ),
        ("a raised reason", inside(), vec!["owner asked"], scope),
        (
            "a class reached only through packages/**",
            inside(),
            vec![],
            &["packages/**", "db/**", "docs/**", ".github/**"],
        ),
        ("a class reached only through **", inside(), vec![], &["**"]),
        // One listed file of a class does not open the rest of that class through a wide glob.
        (
            "a named class written outside its naming entry",
            writes(&["packages/human-gate/rust/tests/decide.rs"]),
            vec![],
            &["packages/human-gate/README.md", "packages/**"],
        ),
        // A class whose patterns start with `**` is named only by a concrete entry.
        (
            "a leading-** class through a glob",
            writes(&["db/migrations/2.sql"]),
            vec![],
            &["db/migrations/**"],
        ),
        ("an empty scope", inside(), vec![], &[]),
    ];
    for (case, facts, raise, entries) in asks {
        let got = decide(
            &scoped_merge(facts.clone(), Some(entries), &raise),
            "off",
            &classes,
        );
        let want = today(&facts, &raise);
        assert_eq!(
            want.decision,
            Verdict::Ask,
            "{case}: the case is high today"
        );
        assert_eq!(
            (got.decision, got.reasons),
            (want.decision, want.reasons),
            "{case}"
        );
    }
    // A merge below high runs alone as today and records no scope basis.
    let low = decide(
        &scoped_merge(writes(&["docs/a.md"]), Some(scope), &[]),
        "off",
        &classes,
    );
    assert_eq!((low.decision, low.reasons), (Verdict::Auto, Vec::new()));
}

/// This repository's effective config (the bundled standard under its own `.fgos/config.yaml`), with no machine-wide
/// file.
fn repo_classes() -> Vec<PathClass> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let home = std::env::temp_dir().join(format!("fgos-human-gate-facts-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let home_text = home.display().to_string();
    let snapshot = fgos_config::machine::project_snapshot(&root, |name| {
        (name == fgos_config::machine::HOME_VAR).then(|| home_text.clone())
    })
    .expect("the repository's config reads");
    let _ = std::fs::remove_dir(&home);
    classes_from_config(&snapshot.value)
}

/// A concrete path `pattern` matches: `**` reads as one segment `a`, and `*` inside a segment as `x`.
fn sample(pattern: &str) -> String {
    pattern
        .split('/')
        .map(|segment| {
            if segment == "**" {
                "a".to_owned()
            } else {
                segment.replace('*', "x")
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

// Every pattern shape in use: no other test reads every class of the bundled standard and this repository's config
// against the naming rule. One naming entry each grants; the wide globs above it ask.
#[test]
fn every_class_pattern_in_use_is_named_by_one_entry_and_never_by_a_wide_glob() {
    let classes = repo_classes();
    let mut seen = 0;
    for class in classes.iter().filter(|c| c.risk == RiskClass::High) {
        for pattern in &class.patterns {
            seen += 1;
            let path = sample(pattern);
            let merge = |entries: &[&str]| {
                decide(
                    &scoped_merge(writes(&[path.as_str()]), Some(entries), &[]),
                    "off",
                    &classes,
                )
            };
            assert_eq!(
                merge(&[]).decision,
                Verdict::Ask,
                "{}: {pattern} -> {path} is high",
                class.name
            );
            // A literal-prefix glob inside the pattern names it; a pattern that starts with `**` takes the path itself.
            let naming = match pattern.strip_suffix("/**") {
                Some(q) if !q.split('/').any(|s| s == "**") => format!("{}/**", sample(q)),
                _ => path.clone(),
            };
            assert_eq!(
                merge(&[naming.as_str()]).decision,
                Verdict::Auto,
                "{}: {pattern} named by {naming}",
                class.name
            );
            let first = path.split('/').next().unwrap();
            let wide = format!("{first}/**");
            let one_segment_class = pattern.split('/').count() == 2 && pattern.ends_with("/**");
            if !one_segment_class && wide != naming {
                assert_eq!(
                    merge(&[wide.as_str()]).decision,
                    Verdict::Ask,
                    "{}: {pattern} through {wide}",
                    class.name
                );
            }
            assert_eq!(
                merge(&["**"]).decision,
                Verdict::Ask,
                "{}: {pattern} through **",
                class.name
            );
        }
    }
    assert!(
        seen >= 10,
        "the config holds the classes this test reads: {seen}"
    );
}

#[test]
fn a_size_the_level_does_not_cover_asks_even_when_the_class_is_low() {
    let s = subject(SubjectKind::Context, writes(&["src/a.rs"]), &[]);
    let got = decide(&s, "off", &classes());
    assert_eq!(
        (got.decision, got.reasons),
        (Verdict::Ask, strings(&["size-not-covered"]))
    );
}

#[test]
fn missing_work_facts_deny_by_name_and_never_run_alone() {
    for kind in [SubjectKind::Context, SubjectKind::Plan] {
        let mut s = subject(kind, writes(&["src/a.rs"]), &[]);
        s.hint.work = None;
        let got = decided(&s);
        assert_eq!(
            (got.decision, got.reasons),
            (Verdict::Deny, strings(&["work-facts-missing"])),
            "{kind:?}"
        );
    }
}

#[test]
fn a_plans_children_write_their_footprints_and_malformed_children_add_nothing() {
    let children = json!([
        { "title": "one", "footprint": ["db/migrations/2.sql", "src/a.rs"] },
        { "title": "two", "footprint": "not an array" },
        null,
        42,
        { "footprint": [7, "docs/c.md"] }
    ]);
    assert_eq!(
        child_footprints(&children),
        strings(&["db/migrations/2.sql", "src/a.rs", "docs/c.md"])
    );
    for bad in [
        json!(null),
        json!("not an array"),
        json!({ "footprint": ["x"] }),
    ] {
        assert!(child_footprints(&bad).is_empty(), "{bad}");
    }
}
