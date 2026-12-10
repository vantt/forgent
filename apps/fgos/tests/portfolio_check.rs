//! Tests for portfolio check, item contract, and index generation (D-ADR0082, phase 2).

#[allow(dead_code)]
#[path = "../src/wiring/authority_model_dir.rs"]
mod authority_model_dir;
#[allow(dead_code)]
#[path = "../src/wiring/portfolio.rs"]
mod portfolio;

use std::fs;
use std::path::{Path, PathBuf};

use portfolio::{
    check_portfolio, create_item, format_backlog_item, generate_backlog_index, parse_discussion,
    read_backlog_item, BacklogItem, BacklogItemFields, CheckOptions, CreateItemRequest, Discussion,
    PlanRef, PortfolioRefusal,
};

/// A temporary directory removed when it goes out of scope, passed or failed, so a test leaves no tree behind.
struct TempDir(PathBuf);

impl std::ops::Deref for TempDir {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_dir(prefix: &str) -> TempDir {
    let dir = std::env::temp_dir().join(format!("fgos-{prefix}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    TempDir(dir)
}

#[test]
fn test_parse_backlog_item_valid() {
    let text = r#"---
id: p-rw5iadsp2p
title: Item contract, check and generated index
status: proposed
priority: P1
area: portfolio
created: 2026-11-21
---

# Why

Need unified portfolio schema.

# Done when

Check passes.

# Notes

Pre-plan detail.
"#;

    let item = read_backlog_item(Path::new("plans/backlog/p-rw5iadsp2p-item.md"), text).unwrap();
    assert_eq!(item.id, "p-rw5iadsp2p");
    assert_eq!(item.title, "Item contract, check and generated index");
    assert_eq!(item.status, "proposed");
    assert_eq!(item.priority, "P1");
    assert_eq!(item.area, "portfolio");
    assert_eq!(item.created, "2026-11-21");
    assert_eq!(item.why, "Need unified portfolio schema.");
    assert_eq!(item.done_when, "Check passes.");
    assert_eq!(item.notes, "Pre-plan detail.");

    // Rows written before minting keep their ids (convention rule `backlog-id`).
    for (legacy, file) in [
        ("p-d2dc4f2e", "plans/backlog/p-d2dc4f2e-item.md"),
        ("STR27", "plans/backlog/STR27-item.md"),
        (
            "wf-coding-cutover",
            "plans/backlog/wf-coding-cutover-item.md",
        ),
    ] {
        let legacy_text = text.replace("p-rw5iadsp2p", legacy);
        let parsed = read_backlog_item(Path::new(file), &legacy_text).unwrap();
        assert_eq!(parsed.id, legacy);
    }
}

#[test]
fn a_duplicate_frontmatter_key_is_refused() {
    let text = "---\nid: p-rw5iadsp2p\ntitle: T\nstatus: proposed\nstatus: done\npriority: P1\narea: portfolio\ncreated: 2026-11-21\n---\n\n# Why\nwhy\n# Done when\ndone\n# Notes\nnotes\n";
    let res = read_backlog_item(Path::new("dup.md"), text);
    assert!(
        matches!(res, Err(PortfolioRefusal::FrontmatterInvalid(_))),
        "{res:?}"
    );
}

#[test]
fn two_files_with_one_id_refuse_the_index() {
    let item = |filename: &str| BacklogItem {
        id: "p-nsngcpgoi2".to_string(),
        title: "Item".to_string(),
        status: "proposed".to_string(),
        priority: "P1".to_string(),
        area: "portfolio".to_string(),
        created: "2026-11-21".to_string(),
        created_by: None,
        filename: filename.to_string(),
        rel_path: PathBuf::from("plans/backlog").join(filename),
        why: String::new(),
        done_when: String::new(),
        notes: String::new(),
    };
    let res = generate_backlog_index(&[item("a.md"), item("b.md")], &[], &[]);
    assert!(
        matches!(res, Err(PortfolioRefusal::DuplicateId(_))),
        "{res:?}"
    );
}

#[test]
fn test_parse_backlog_item_missing_key() {
    let text = r#"---
id: p-rw5iadsp2p
status: proposed
priority: P1
area: portfolio
created: 2026-11-21
---

# Why
why
# Done when
done
# Notes
notes
"#;

    let res = read_backlog_item(Path::new("bad.md"), text);
    assert!(matches!(res, Err(PortfolioRefusal::KeyMissing(m)) if m.contains("'title'")));
}

#[test]
fn test_parse_backlog_item_invalid_status_and_priority() {
    let text_bad_status = r#"---
id: p-rw5iadsp2p
title: Valid title
status: in-progress
priority: P1
area: portfolio
created: 2026-11-21
---

# Why
why
# Done when
done
# Notes
notes
"#;

    let res1 = read_backlog_item(Path::new("bad.md"), text_bad_status);
    assert!(matches!(res1, Err(PortfolioRefusal::StatusUnknown(m)) if m.contains("in-progress")));

    let text_bad_priority = text_bad_status
        .replace("status: in-progress", "status: proposed")
        .replace("priority: P1", "priority: P9");

    let res2 = read_backlog_item(Path::new("bad.md"), &text_bad_priority);
    assert!(matches!(res2, Err(PortfolioRefusal::PriorityUnknown(m)) if m.contains("P9")));
}

#[test]
fn test_parse_backlog_item_missing_body_section() {
    let text_missing_notes = r#"---
id: p-rw5iadsp2p
title: Valid title
status: proposed
priority: P1
area: portfolio
created: 2026-11-21
---

# Why
why
# Done when
done
"#;

    let res = read_backlog_item(Path::new("bad.md"), text_missing_notes);
    assert!(matches!(res, Err(PortfolioRefusal::BodySectionMissing(m)) if m.contains("Notes")));
}

#[test]
fn test_parse_discussion_valid() {
    let text = r#"---
id: ds-234567abcd
title: Work data model
status: settled
source:
  - p-rw5iadsp2p
created: 2026-11-20
---

# Discussion content
"#;

    let d = parse_discussion(
        Path::new("plans/discussions/ds-234567abcd-shaping/DISCUSSION.md"),
        text,
    )
    .unwrap();
    assert_eq!(d.id, "ds-234567abcd");
    assert_eq!(d.title, "Work data model");
    assert_eq!(d.status, "settled");
    assert_eq!(d.source, vec!["p-rw5iadsp2p"]);

    let bad_status = text.replace("status: settled", "status: closed");
    let res_bad_status = parse_discussion(Path::new("bad.md"), &bad_status);
    assert!(
        matches!(res_bad_status, Err(PortfolioRefusal::StatusUnknown(m)) if m.contains("closed"))
    );

    let bad_id = text.replace("id: ds-234567abcd", "id: ds-bad_id!");
    let res_bad_id = parse_discussion(Path::new("bad.md"), &bad_id);
    assert!(matches!(res_bad_id, Err(PortfolioRefusal::InvalidId(_))));

    let scalar_source = text.replace("source:\n  - p-rw5iadsp2p", "source: \"p-rw5iadsp2p\"");
    let res_scalar_source = parse_discussion(Path::new("bad.md"), &scalar_source);
    assert!(matches!(
        res_scalar_source,
        Err(PortfolioRefusal::KeyMissing(m)) if m.contains("'source' must be a sequence")
    ));
}

#[test]
fn test_create_item() {
    let dir = temp_dir("portfolio-create-edit");
    let req = CreateItemRequest {
        id: Some("p-234567abcd".to_string()),
        slug: Some("test-item".to_string()),
        title: "Test Create Item".to_string(),
        status: Some("proposed".to_string()),
        priority: Some("P2".to_string()),
        area: Some("test".to_string()),
        created: "2026-11-21".to_string(),
        created_by: Some("shaper:sam".to_string()),
        why: Some("Because we need it".to_string()),
        done_when: Some("Tests pass".to_string()),
        notes: Some("Initial notes".to_string()),
    };

    let created = create_item(&dir, &req).unwrap();
    assert_eq!(created.id, "p-234567abcd");
    assert_eq!(created.filename, "p-234567abcd-test-item.md");
    assert!(created.full_path.exists());
    let created_text = fs::read_to_string(&created.full_path).unwrap();
    let created_item = read_backlog_item(&created.rel_path, &created_text).unwrap();
    assert_eq!(created_item.title, "Test Create Item");
    assert_eq!(created_item.status, "proposed");
    // The caller names the creation date and the author; the row records both as given.
    assert_eq!(created_item.created, "2026-11-21");
    assert_eq!(created_item.created_by.as_deref(), Some("shaper:sam"));
    assert!(
        created_text.contains("createdBy: shaper:sam"),
        "{created_text}"
    );

    // A later edit of an item's facts is the door's `set` (backlog_door.rs); no file edit remains.
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_generate_backlog_index() {
    let items = vec![
        BacklogItem {
            id: "p-nsngcpgoi2".to_string(),
            title: "Second item".to_string(),
            status: "in-flight".to_string(),
            priority: "P0".to_string(),
            area: "core".to_string(),
            created: "2026-11-20".to_string(),
            created_by: None,
            filename: "p-nsngcpgoi2-second.md".to_string(),
            rel_path: PathBuf::from("plans/backlog/p-nsngcpgoi2-second.md"),
            why: "why".to_string(),
            done_when: "done".to_string(),
            notes: "notes".to_string(),
        },
        BacklogItem {
            id: "p-rw5iadsp2p".to_string(),
            title: "First item".to_string(),
            status: "proposed".to_string(),
            priority: "P1".to_string(),
            area: "runner".to_string(),
            created: "2026-11-19".to_string(),
            created_by: None,
            filename: "p-rw5iadsp2p-first.md".to_string(),
            rel_path: PathBuf::from("plans/backlog/p-rw5iadsp2p-first.md"),
            why: "why".to_string(),
            done_when: "done".to_string(),
            notes: "notes".to_string(),
        },
    ];

    let discussions = vec![Discussion {
        id: "ds-234567abcd".to_string(),
        title: "Discussion Title".to_string(),
        status: "open".to_string(),
        source: vec!["p-nsngcpgoi2".to_string()],
        created: "2026-11-20".to_string(),
        dir: "ds-234567abcd-shaping".to_string(),
        rel_path: PathBuf::from("plans/discussions/ds-234567abcd-shaping/DISCUSSION.md"),
    }];

    let plans = vec![PlanRef {
        dir: "261120-1200-plan".to_string(),
        title: "Plan Title".to_string(),
        status: "running".to_string(),
        source: vec!["p-nsngcpgoi2".to_string()],
        rel_path: PathBuf::from("plans/261120-1200-plan/plan.md"),
    }];

    let index = generate_backlog_index(&items, &discussions, &plans).unwrap();
    assert!(index.contains("| ID | Title | Status | Priority | Area | Citing |"));

    let pos_p0 = index.find("p-nsngcpgoi2").unwrap();
    let pos_p1 = index.find("p-rw5iadsp2p").unwrap();
    assert!(pos_p0 < pos_p1, "P0 item must precede P1 item");

    assert!(
        index.contains("[ds-234567abcd](discussions/ds-234567abcd-shaping/DISCUSSION.md) (open)")
    );
    assert!(index.contains("[261120-1200-plan](261120-1200-plan/plan.md) (running)"));
}

#[test]
fn test_check_portfolio_clean() {
    let dir = temp_dir("portfolio-check-clean");
    let backlog_dir = dir.join("plans").join("backlog");
    let disc_dir = dir
        .join("plans")
        .join("discussions")
        .join("ds-234567abcd-disc");
    let plan_dir = dir.join("plans").join("261120-0625-plan");

    fs::create_dir_all(&backlog_dir).unwrap();
    fs::create_dir_all(&disc_dir).unwrap();
    fs::create_dir_all(&plan_dir).unwrap();

    let item_text = format_backlog_item(&BacklogItemFields {
        id: "p-rw5iadsp2p",
        title: "Portfolio Item",
        status: "in-flight",
        priority: "P1",
        area: "portfolio",
        created: "2026-11-21",
        why: "Why explanation",
        done_when: "Criteria met",
        notes: "Notes here",
    })
    .unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-item.md"), item_text).unwrap();

    let disc_text = r#"---
id: ds-234567abcd
title: Discussion Title
status: settled
source:
  - p-rw5iadsp2p
created: 2026-11-20
---

# Discussion
"#;
    fs::write(disc_dir.join("DISCUSSION.md"), disc_text).unwrap();

    let plan_text = r#"---
contract: plan-v1
title: Phase Plan
status: running
source:
  - p-rw5iadsp2p
  - ds-234567abcd
---

# Outcome
Plan outcome
"#;
    fs::write(plan_dir.join("plan.md"), plan_text).unwrap();

    // Matching index
    let items = vec![BacklogItem {
        id: "p-rw5iadsp2p".to_string(),
        title: "Portfolio Item".to_string(),
        status: "in-flight".to_string(),
        priority: "P1".to_string(),
        area: "portfolio".to_string(),
        created: "2026-11-21".to_string(),
        created_by: None,
        filename: "p-rw5iadsp2p-item.md".to_string(),
        rel_path: PathBuf::from("plans/backlog/p-rw5iadsp2p-item.md"),
        why: "".to_string(),
        done_when: "".to_string(),
        notes: "".to_string(),
    }];
    let discussions = vec![Discussion {
        id: "ds-234567abcd".to_string(),
        title: "Discussion Title".to_string(),
        status: "settled".to_string(),
        source: vec!["p-rw5iadsp2p".to_string()],
        created: "2026-11-20".to_string(),
        dir: "ds-234567abcd-disc".to_string(),
        rel_path: PathBuf::from("plans/discussions/ds-234567abcd-disc/DISCUSSION.md"),
    }];
    let plans = vec![PlanRef {
        dir: "261120-0625-plan".to_string(),
        title: "Phase Plan".to_string(),
        status: "running".to_string(),
        source: vec!["p-rw5iadsp2p".to_string(), "ds-234567abcd".to_string()],
        rel_path: PathBuf::from("plans/261120-0625-plan/plan.md"),
    }];

    let index = generate_backlog_index(&items, &discussions, &plans).unwrap();
    fs::write(dir.join("plans").join("backlog.md"), index).unwrap();

    let report = check_portfolio(&dir, &CheckOptions::default()).unwrap();
    assert!(report.ok);
    assert!(report.errors.is_empty());

    let _ = fs::remove_dir_all(&dir);
}

fn refused(item: &str, rule: &str) -> fgos_supervision::land::RefusedItem {
    fgos_supervision::land::RefusedItem {
        item: item.to_owned(),
        rule: rule.to_owned(),
    }
}

#[test]
fn test_check_portfolio_unknown_source() {
    let dir = temp_dir("portfolio-check-unknown-source");
    let disc_dir = dir
        .join("plans")
        .join("discussions")
        .join("ds-234567abcd-disc");
    fs::create_dir_all(&disc_dir).unwrap();

    let disc_text = r#"---
id: ds-234567abcd
title: Discussion Title
status: open
source:
  - p-234567nonx
created: 2026-11-20
---

# Content
"#;
    fs::write(disc_dir.join("DISCUSSION.md"), disc_text).unwrap();

    let report = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!report.ok);
    assert!(report
        .errors
        .iter()
        .any(|e| e.contains("cites non-existent backlog item 'p-234567nonx'")));
    assert!(report
        .refused_items
        .contains(&refused("p-234567nonx", "unknown-source")));

    // A plan citing a missing item names it the same way.
    let plan_dir = dir.join("plans").join("261120-0625-plan");
    fs::create_dir_all(&plan_dir).unwrap();
    fs::write(
        plan_dir.join("plan.md"),
        "---\ncontract: plan-v1\ntitle: Plan\nstatus: draft\nsource:\n  - p-345678nonx\n---\n",
    )
    .unwrap();
    let report = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(report
        .refused_items
        .contains(&refused("p-345678nonx", "unknown-source")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_check_portfolio_in_flight_uncited() {
    let dir = temp_dir("portfolio-check-in-flight-uncited");
    let backlog_dir = dir.join("plans").join("backlog");
    fs::create_dir_all(&backlog_dir).unwrap();

    let item_text = format_backlog_item(&BacklogItemFields {
        id: "p-rw5iadsp2p",
        title: "Uncited In-flight Item",
        status: "in-flight",
        priority: "P1",
        area: "portfolio",
        created: "2026-11-21",
        why: "Why",
        done_when: "Done",
        notes: "Notes",
    })
    .unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-item.md"), item_text).unwrap();

    let report = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!report.ok);
    assert!(report
        .errors
        .iter()
        .any(|e| e.contains("in-flight-uncited: backlog item 'p-rw5iadsp2p'")));
    assert!(report
        .refused_items
        .contains(&refused("p-rw5iadsp2p", "in-flight-uncited")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_check_portfolio_strict_missing_backlog_source() {
    let dir = temp_dir("portfolio-check-strict-missing-backlog");
    let disc_dir = dir
        .join("plans")
        .join("discussions")
        .join("ds-234567abcd-disc");
    fs::create_dir_all(&disc_dir).unwrap();

    let disc_text = r#"---
id: ds-234567abcd
title: Discussion Title
status: open
source: []
created: 2026-11-20
---

# Content
"#;
    fs::write(disc_dir.join("DISCUSSION.md"), disc_text).unwrap();

    // Strict mode -> error
    let report_strict = check_portfolio(
        &dir,
        &CheckOptions {
            strict: true,
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!report_strict.ok);
    assert!(report_strict
        .errors
        .iter()
        .any(|e| e.contains("missing-backlog-source")));

    // Non-strict -> warning
    let report_warn = check_portfolio(
        &dir,
        &CheckOptions {
            strict: false,
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(report_warn.ok);
    assert!(report_warn
        .warnings
        .iter()
        .any(|w| w.contains("missing-backlog-source")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_new_item_takes_a_minted_id_and_a_malformed_plan_source_is_unknown() {
    let dir = temp_dir("portfolio-new-id-and-source");
    for id in ["STR999", "wf-x", "p-deadbeef"] {
        let req = CreateItemRequest {
            id: Some(id.to_string()),
            slug: Some("x".to_string()),
            title: "T".to_string(),
            status: None,
            priority: None,
            area: None,
            created: "2026-11-21".to_string(),
            created_by: None,
            why: None,
            done_when: None,
            notes: None,
        };
        assert!(
            matches!(create_item(&dir, &req), Err(PortfolioRefusal::InvalidId(_))),
            "{id} must not be accepted for a new item"
        );
    }

    let plan_dir = dir.join("plans").join("some-plan");
    fs::create_dir_all(&plan_dir).unwrap();
    fs::write(
        plan_dir.join("plan.md"),
        "---\ncontract: plan-v1\ntitle: P\nstatus: draft\nsource:\n  - p-abc\n---\n",
    )
    .unwrap();
    let report = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        report.errors.iter().any(|e| e.contains("unknown-source")),
        "{:?}",
        report.errors
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_check_portfolio_drift_detection() {
    let dir = temp_dir("portfolio-check-drift");
    let backlog_dir = dir.join("plans").join("backlog");
    let plan_dir = dir.join("plans").join("261120-0625-plan");
    fs::create_dir_all(&backlog_dir).unwrap();
    fs::create_dir_all(&plan_dir).unwrap();

    // Item done with plan running
    let done_item = format_backlog_item(&BacklogItemFields {
        id: "p-rw5iadsp2p",
        title: "Done Item",
        status: "done",
        priority: "P1",
        area: "portfolio",
        created: "2026-11-21",
        why: "Why",
        done_when: "Done",
        notes: "Notes",
    })
    .unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-item.md"), done_item).unwrap();

    let plan_text = r#"---
contract: plan-v1
title: Running Plan
status: running
source:
  - p-rw5iadsp2p
---
"#;
    fs::write(plan_dir.join("plan.md"), plan_text).unwrap();

    let report1 = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!report1.ok);
    assert!(report1
        .errors
        .iter()
        .any(|e| e.contains("drift-done-item-plan-running")));

    // Item in-flight with all citing plans ended
    let inflight_item = format_backlog_item(&BacklogItemFields {
        id: "p-rw5iadsp2p",
        title: "Inflight Item",
        status: "in-flight",
        priority: "P1",
        area: "portfolio",
        created: "2026-11-21",
        why: "Why",
        done_when: "Done",
        notes: "Notes",
    })
    .unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-item.md"), inflight_item).unwrap();

    let done_plan_text = r#"---
contract: plan-v1
title: Done Plan
status: done
source:
  - p-rw5iadsp2p
---
"#;
    fs::write(plan_dir.join("plan.md"), done_plan_text).unwrap();

    let report2 = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!report2.ok);
    assert!(report2
        .errors
        .iter()
        .any(|e| e.contains("drift-in-flight-plans-ended")));
    assert!(report2
        .refused_items
        .contains(&refused("p-rw5iadsp2p", "drift-in-flight-plans-ended")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_land_that_closes_the_row_and_sets_its_plan_done_together_is_accepted_but_rows_done_under_a_running_plan_are_refused(
) {
    // Why no existing test owns it: the drift test proves the refusal and the plan-ended case apart, never the one
    // land that carries code, the row close and the plan close.
    let dir = temp_dir("index-builder-closing-land");
    let backlog_dir = dir.join("plans").join("backlog");
    let plan_dir = dir.join("plans").join("261120-0625-plan");
    fs::create_dir_all(&backlog_dir).unwrap();
    fs::create_dir_all(&plan_dir).unwrap();
    let done_item = format_backlog_item(&BacklogItemFields {
        id: "p-rw5iadsp2p",
        title: "Done Item",
        status: "done",
        priority: "P1",
        area: "portfolio",
        created: "2026-11-21",
        why: "Why",
        done_when: "Done",
        notes: "Notes",
    })
    .unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-item.md"), &done_item).unwrap();
    let committing = vec![
        "plans/backlog/p-rw5iadsp2p-item.md".to_owned(),
        "plans/261120-0625-plan/plan.md".to_owned(),
    ];
    let plan_with = |status: &str| {
        format!(
            "---\ncontract: plan-v1\ntitle: Plan\nstatus: {status}\nsource:\n  - p-rw5iadsp2p\n---\n"
        )
    };

    // The plan stays running: the rows done under it are refused, whatever else the land carries.
    fs::write(plan_dir.join("plan.md"), plan_with("running")).unwrap();
    match portfolio::generate_backlog_index_for_commit(
        &dir,
        &std::collections::HashSet::new(),
        &committing,
    ) {
        Err(portfolio::CommitIndexError::Invalid { items, .. }) => assert_eq!(
            items,
            vec![fgos_supervision::land::RefusedItem {
                item: "p-rw5iadsp2p".to_owned(),
                rule: "drift-done-item-plan-running".to_owned(),
            }]
        ),
        other => panic!("expected an invalid index, got {other:?}"),
    }

    // The same land sets the plan done: the row close is accepted and the index builds.
    fs::write(plan_dir.join("plan.md"), plan_with("done")).unwrap();
    let index = portfolio::generate_backlog_index_for_commit(
        &dir,
        &std::collections::HashSet::new(),
        &committing,
    )
    .expect("a land that closes the row and its plan together builds the index");
    assert!(index.contains("p-rw5iadsp2p"), "{index}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_index_builder_names_the_refused_item_and_rule_as_structured_data() {
    // Why no existing test owns it: the drift and duplicate rules were only proven as prose in the report's errors.
    let dir = temp_dir("index-builder-refusal");
    let backlog_dir = dir.join("plans").join("backlog");
    let plan_dir = dir.join("plans").join("261120-0625-plan");
    fs::create_dir_all(&backlog_dir).unwrap();
    fs::create_dir_all(&plan_dir).unwrap();
    let done_item = format_backlog_item(&BacklogItemFields {
        id: "p-rw5iadsp2p",
        title: "Done Item",
        status: "done",
        priority: "P1",
        area: "portfolio",
        created: "2026-11-21",
        why: "Why",
        done_when: "Done",
        notes: "Notes",
    })
    .unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-item.md"), &done_item).unwrap();
    fs::write(
        plan_dir.join("plan.md"),
        "---\ncontract: plan-v1\ntitle: Running Plan\nstatus: running\nsource:\n  - p-rw5iadsp2p\n---\n",
    )
    .unwrap();
    let committing = vec!["plans/backlog/p-rw5iadsp2p-item.md".to_owned()];

    let drift = portfolio::generate_backlog_index_for_commit(
        &dir,
        &std::collections::HashSet::new(),
        &committing,
    );
    match drift {
        Err(portfolio::CommitIndexError::Invalid { items, .. }) => assert_eq!(
            items,
            vec![fgos_supervision::land::RefusedItem {
                item: "p-rw5iadsp2p".to_owned(),
                rule: "drift-done-item-plan-running".to_owned(),
            }]
        ),
        other => panic!("expected an invalid index, got {other:?}"),
    }

    // A second file with the same id is a duplicate-id refusal naming that id.
    fs::remove_dir_all(&plan_dir).unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-twin.md"), &done_item).unwrap();
    let committing = vec![
        "plans/backlog/p-rw5iadsp2p-item.md".to_owned(),
        "plans/backlog/p-rw5iadsp2p-twin.md".to_owned(),
    ];
    let duplicate = portfolio::generate_backlog_index_for_commit(
        &dir,
        &std::collections::HashSet::new(),
        &committing,
    );
    match duplicate {
        Err(portfolio::CommitIndexError::Invalid { items, .. }) => assert!(
            items.contains(&fgos_supervision::land::RefusedItem {
                item: "p-rw5iadsp2p".to_owned(),
                rule: "duplicate-id".to_owned(),
            }),
            "{items:?}"
        ),
        other => panic!("expected an invalid index, got {other:?}"),
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_check_portfolio_index_drift() {
    let dir = temp_dir("portfolio-check-index-drift");
    let backlog_dir = dir.join("plans").join("backlog");
    fs::create_dir_all(&backlog_dir).unwrap();

    let item_text = format_backlog_item(&BacklogItemFields {
        id: "p-rw5iadsp2p",
        title: "Item",
        status: "proposed",
        priority: "P1",
        area: "portfolio",
        created: "2026-11-21",
        why: "Why",
        done_when: "Done",
        notes: "Notes",
    })
    .unwrap();
    fs::write(backlog_dir.join("p-rw5iadsp2p-item.md"), item_text).unwrap();

    // Missing index
    let report_missing = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!report_missing.ok);
    assert!(report_missing
        .errors
        .iter()
        .any(|e| e.contains("index-missing")));

    // Stale index
    fs::write(dir.join("plans").join("backlog.md"), "# Stale index\n").unwrap();
    let report_drift = check_portfolio(
        &dir,
        &CheckOptions {
            check_index: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!report_drift.ok);
    assert!(report_drift
        .errors
        .iter()
        .any(|e| e.contains("index-drift")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_classify_backlog_ref_reads_each_id_shape_once() {
    use fgos_supervision::land::BacklogRef;
    for (src, want) in [
        ("p-aaaaaaaaaa", BacklogRef::Minted),
        ("p-0123abcd", BacklogRef::Legacy),
        ("STR12", BacklogRef::Legacy),
        ("wf-some-flow", BacklogRef::Legacy),
        ("p-XYZ", BacklogRef::Invalid),
        (
            "plans/discussions/ds-aaaaaaaaaa-x/DISCUSSION.md",
            BacklogRef::NotBacklog,
        ),
    ] {
        assert_eq!(portfolio::classify_backlog_ref(src), want, "{src}");
    }
}

/// A project root that keeps the fgOS component model, holding one backlog row of each `(id, status, area)`.
fn project_with_rows(prefix: &str, rows: &[(&str, &str, &str)]) -> TempDir {
    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let dir = temp_dir(prefix);
    let model =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/component-authority/model");
    copy_tree(&model, &dir.join(".fgos/authority/model"));
    let backlog = dir.join("plans/backlog");
    fs::create_dir_all(&backlog).unwrap();
    for (id, status, area) in rows {
        let text = format_backlog_item(&BacklogItemFields {
            id,
            title: "Row",
            status,
            priority: "P2",
            area,
            created: "2026-12-01",
            why: "Why",
            done_when: "Done",
            notes: "Notes",
        })
        .unwrap();
        fs::write(backlog.join(format!("{id}-row.md")), text).unwrap();
    }
    dir
}

fn check_rows_only(dir: &Path) -> portfolio::PortfolioReport {
    check_portfolio(
        dir,
        &CheckOptions {
            check_index: false,
            ..CheckOptions::default()
        },
    )
    .unwrap()
}

#[test]
fn a_linked_worktree_of_a_project_finds_the_model_of_its_main_checkout_for_the_area_check() {
    fn git(dir: &Path, args: &[&str]) {
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=f@example.invalid",
            ])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
    let main = project_with_rows(
        "area-linked-main",
        &[("p-aaaaaaaaaa", "proposed", "platform-foundationz")],
    );
    // The model lives under `.fgos`, which a linked worktree does not carry: only the tracked plans are committed.
    git(&main, &["init", "-q", "--initial-branch=trunk"]);
    git(&main, &["add", "plans"]);
    git(&main, &["commit", "-qm", "base"]);
    let holder = temp_dir("area-linked-worktree");
    let linked = holder.join("linked");
    git(&main, &["worktree", "add", "-q", linked.to_str().unwrap()]);
    assert!(!linked.join(".fgos").exists());

    let report = check_rows_only(&linked);
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains("area-not-a-component")),
        "the worktree's check reads the main checkout's model: {:?}",
        report.errors
    );
}

#[test]
fn an_open_row_whose_area_names_no_component_is_an_error_of_that_row() {
    let dir = project_with_rows(
        "area-unknown",
        &[("p-aaaaaaaaaa", "proposed", "platform-foundationz")],
    );
    let report = check_rows_only(&dir);
    assert!(!report.ok);
    let error = report
        .errors
        .iter()
        .find(|e| e.contains("area-not-a-component"))
        .expect("the row's area is refused");
    assert!(
        error.starts_with("plans/backlog/p-aaaaaaaaaa-row.md: "),
        "{error}"
    );
    assert!(
        error.contains("platform-foundations"),
        "names the nearest id: {error}"
    );
    assert_eq!(
        report.refused_items,
        vec![refused("p-aaaaaaaaaa", "area-not-a-component")]
    );

    // The commit's index refuses the row only when the row counts in the commit.
    let committing = vec!["plans/backlog/p-aaaaaaaaaa-row.md".to_owned()];
    match portfolio::generate_backlog_index_for_commit(
        &dir,
        &std::collections::HashSet::new(),
        &committing,
    ) {
        Err(portfolio::CommitIndexError::Invalid { items, .. }) => {
            assert_eq!(items, vec![refused("p-aaaaaaaaaa", "area-not-a-component")])
        }
        other => panic!("expected an invalid index, got {other:?}"),
    }
    assert!(portfolio::generate_backlog_index_for_commit(
        &dir,
        &std::collections::HashSet::new(),
        &[],
    )
    .is_ok());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_open_row_may_name_its_component_by_id_or_by_alias() {
    let dir = project_with_rows(
        "area-names",
        &[
            ("p-aaaaaaaaaa", "proposed", "component-authority"),
            ("p-bbbbbbbbbb", "proposed", "ownership-registry"),
        ],
    );
    let report = check_rows_only(&dir);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(report.warnings.iter().all(|w| !w.starts_with("unplaced")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn open_rows_saying_unplaced_pass_with_one_warning_counting_and_naming_them() {
    let dir = project_with_rows(
        "area-unplaced",
        &[
            ("p-aaaaaaaaaa", "proposed", "unplaced"),
            ("p-bbbbbbbbbb", "proposed", "unplaced"),
            ("p-cccccccccc", "proposed", "config"),
        ],
    );
    let report = check_rows_only(&dir);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    let warning = report
        .warnings
        .iter()
        .find(|w| w.starts_with("unplaced"))
        .expect("unplaced rows warn");
    assert!(warning.contains("2 open backlog rows"), "{warning}");
    assert!(
        warning.contains("p-aaaaaaaaaa") && warning.contains("p-bbbbbbbbbb"),
        "{warning}"
    );
    assert!(!warning.contains("p-cccccccccc"), "{warning}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_done_or_dropped_row_keeps_a_free_text_area() {
    let dir = project_with_rows(
        "area-history",
        &[
            ("p-aaaaaaaaaa", "done", "general"),
            ("p-bbbbbbbbbb", "dropped", "mvp2-scope-test-infra"),
        ],
    );
    let report = check_rows_only(&dir);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(report.warnings.iter().all(|w| !w.starts_with("unplaced")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_project_with_no_component_model_keeps_free_text_areas() {
    let dir = project_with_rows("area-no-model", &[("p-aaaaaaaaaa", "proposed", "anything")]);
    fs::remove_dir_all(dir.join(".fgos/authority")).unwrap();
    let report = check_rows_only(&dir);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    let _ = fs::remove_dir_all(&dir);
}
