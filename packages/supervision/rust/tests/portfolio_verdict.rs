//! The portfolio verdict is the referee's answer over every plan: blocking findings for a broken plan graph or
//! footprint, collisions between active plans reported, finished plans never dangling.
use fgos_supervision::portfolio::{read_plan, Parked, Phase, Plan};
use fgos_supervision::portfolio_verdict::portfolio_verdict;
use serde_json::{json, Value};

fn plan(dir: &str, status: &str, blocked_by: &[&str], footprint: &[&str]) -> Plan {
    let list = |items: &[&str]| {
        if items.is_empty() {
            "[]".to_owned()
        } else {
            format!(
                "[{}]",
                items
                    .iter()
                    .map(|i| format!("\"{i}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    };
    let table = if status == "ready" || status == "running" {
        "| id | title | depends-on | footprint | wave | status |\n|---|---|---|---|---|---|\n| p1 | one | - | src/x | 1 | draft |\n"
    } else {
        ""
    };
    let text = format!(
        "---\ncontract: plan-v1\ntitle: t\nstatus: {status}\npriority: P2\ncreated: 2026-11-19\nblockedBy: {}\nfootprint: {}\n---\n\n# t\n\n{table}",
        list(blocked_by),
        list(footprint),
    );
    read_plan(dir, &text).expect("the plan text is readable")
}

fn codes(answer: &Value) -> Vec<(String, Vec<String>)> {
    answer["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["code"].as_str().unwrap().to_owned(),
                f["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|n| n.as_str().unwrap().to_owned())
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn a_blocked_by_cycle_between_plans_rejects_as_cycle() {
    let plans = [
        plan("a", "draft", &["b"], &["src/a"]),
        plan("b", "draft", &["a"], &["src/b"]),
    ];
    let answer = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(answer["verdict"], "reject");
    assert!(codes(&answer).iter().any(|(code, _)| code == "cycle"));
}

#[test]
fn a_blocked_by_naming_no_plan_rejects_as_a_dangling_edge() {
    let plans = [plan("a", "draft", &["gone"], &["src/a"])];
    let answer = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(answer["verdict"], "reject");
    assert_eq!(
        codes(&answer),
        vec![("dangling-edge".to_owned(), vec!["a".to_owned()])]
    );
}

#[test]
fn a_ready_plan_with_an_empty_footprint_rejects_by_name() {
    let plans = [plan("a", "ready", &[], &[])];
    let answer = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(answer["verdict"], "reject");
    assert_eq!(
        codes(&answer),
        vec![("footprint-empty".to_owned(), vec!["a".to_owned()])]
    );
}

#[test]
fn a_ready_plan_with_an_invalid_footprint_entry_rejects_by_name() {
    let plans = [plan("a", "ready", &[], &["../outside"])];
    let answer = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(answer["verdict"], "reject");
    assert!(codes(&answer)
        .iter()
        .any(|(code, nodes)| code == "footprint-entry-invalid" && nodes == &["a".to_owned()]));
}

#[test]
fn two_active_plans_sharing_a_path_are_reported_as_a_collision() {
    let plans = [
        plan("a", "ready", &[], &["src/shared"]),
        plan("b", "running", &[], &["src/shared"]),
    ];
    let answer = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(
        answer["collisions"],
        json!([{"a": "a", "b": "b", "shared": ["src/shared"]}])
    );
    assert_eq!(answer["verdict"], "accept-with-advice");
}

#[test]
fn a_finished_plan_claims_nothing_and_a_blocked_by_on_it_is_not_dangling() {
    let plans = [
        plan("old", "done", &[], &["src/shared"]),
        plan("a", "ready", &["old"], &["src/shared"]),
    ];
    let answer = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(answer["verdict"], "accept");
    assert_eq!(answer["collisions"], json!([]));
}

#[test]
fn focus_keeps_only_the_findings_naming_that_plan() {
    let plans = [
        plan("a", "ready", &[], &[]),
        plan("b", "draft", &["gone"], &["src/b"]),
    ];
    let whole = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(codes(&whole).len(), 2);
    let focused = portfolio_verdict(&plans, &[], Some("b")).unwrap();
    assert_eq!(
        codes(&focused),
        vec![("dangling-edge".to_owned(), vec!["b".to_owned()])]
    );
}

#[test]
fn a_focus_naming_no_plan_is_refused_not_accepted() {
    let plans = [plan("a", "ready", &[], &["src/a"])];
    let refusal = portfolio_verdict(&plans, &[], Some("zzz")).unwrap_err();
    assert_eq!(refusal.code, "plan-not-found");
}

#[test]
fn an_unreadable_plan_directory_is_a_read_only_node_so_a_blocked_by_on_it_is_not_dangling() {
    let plans = [plan("a", "ready", &["broken"], &["src/a"])];
    let answer = portfolio_verdict(&plans, &["broken".to_owned()], None).unwrap();
    assert_eq!(answer["verdict"], "accept");
    let focused = portfolio_verdict(&plans, &["broken".to_owned()], Some("broken")).unwrap();
    assert_eq!(focused["verdict"], "accept");
}

/// The shared fixture portfolio: `plans/` under tests/fixtures/portfolio. The coding pack's plan check reads the
/// same directory and attributes these findings to the plans they name
/// (`domains/coding/rust/tests/plan_check.rs`, `the_shared_fixture_portfolio_attributes_the_referees_findings_to_the_plans_it_names`).
fn fixture_plans() -> Vec<Plan> {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/portfolio/plans");
    let mut dirs: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    dirs.sort();
    dirs.iter()
        .map(|dir| {
            let text = std::fs::read_to_string(root.join(dir).join("plan.md")).unwrap();
            read_plan(dir, &text).expect("the fixture plan is readable")
        })
        .collect()
}

#[test]
fn the_fixture_portfolio_reports_a_cycle_a_dangling_edge_and_an_overlap_but_nothing_for_a_finished_plan(
) {
    let answer = portfolio_verdict(&fixture_plans(), &[], None).unwrap();
    assert_eq!(answer["verdict"], "reject");
    let found = codes(&answer);
    assert_eq!(
        found
            .iter()
            .filter(|(code, _)| code == "cycle")
            .map(|(_, nodes)| nodes.clone())
            .collect::<Vec<_>>(),
        vec![vec!["cycle-a".to_owned(), "cycle-b".to_owned()]]
    );
    assert!(found.contains(&("dangling-edge".to_owned(), vec!["dangling".to_owned()])));
    assert!(found.iter().all(|(code, _)| matches!(
        code.as_str(),
        "cycle" | "dangling-edge" | "exclusion-reported"
    )));
    assert_eq!(
        answer["collisions"],
        json!([{"a": "overlap-one", "b": "overlap-two", "shared": ["src/shared/"]}])
    );
}

#[test]
fn a_free_text_park_line_holds_its_unfinished_plan() {
    let parked = |dir: &str, status: &str, lifts: &str| {
        let mut plan = plan(dir, status, &[], &[]);
        plan.phases = vec![Phase {
            id: "2".into(),
            title: "two".into(),
            depends_on: Vec::new(),
            footprint: Vec::new(),
            wave: None,
            status: "parked".into(),
            file: None,
            parked: Some(Parked {
                reason: "why".into(),
                lifts: lifts.into(),
            }),
        }];
        plan
    };
    let plans = [
        parked("free", "draft", "supervisor"),
        parked("named", "draft", "q-abc123 and p-abc123"),
        parked("over", "done", "secretary"),
    ];
    let answer = portfolio_verdict(&plans, &[], None).unwrap();
    assert_eq!(
        codes(&answer),
        [(
            "parked-lifts-not-checkable".to_owned(),
            vec!["free".to_owned()]
        )]
    );
    assert_eq!(answer["verdict"], json!("reject"));
}
