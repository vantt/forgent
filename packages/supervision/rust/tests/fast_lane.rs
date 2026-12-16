//! The fast-lane renderer and its refusals (plan 261213-0816-fast-lane-and-unblocking, criterion 2). No other test
//! proves them: the module is new. The rendered text is the golden fixture the plan check also proves
//! (`test/scripts/fixtures/fast-lane-plan/`).

use fgos_supervision::fast_lane::{check, render, Facts, FastLaneRefusal, Row, PHASE_FILE};
use fgos_supervision::portfolio::{read_plan, Plan};
use std::path::PathBuf;

fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../test/scripts/fixtures/fast-lane-plan")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn row() -> Row {
    Row {
        id: "p-abcdef2345".into(),
        title: "Fix one-hunk supervision edge case".into(),
        status: "open".into(),
        priority: "P2".into(),
        area: Some("supervision".into()),
        why: "The supervision edge case described in `p-abcdef2345` behaves as specified without waiting on a full planning cycle.".into(),
        done_when: "The behaviour described in `p-abcdef2345`'s Done when holds and is covered by its owning test.".into(),
    }
}

/// The fixture's own values of the fields a real render varies: directory, dates, base, host and lead.
fn fixture_facts(lead: Option<&str>) -> Facts {
    Facts {
        dir: "fast-lane-plan".into(),
        created: "2026-12-13".into(),
        base: "05af4367a8036875ea7eb8ef16d790ac19cb1f52".into(),
        host: "fg-server-sqs7es".into(),
        lead: lead.map(str::to_owned),
    }
}

#[test]
fn an_admitted_row_renders_the_golden_fast_lane_plan_and_phase_file_byte_for_byte() {
    let rendered = render(
        &row(),
        &fixture_facts(Some("head:lead-forgent-fast-lane-plan-00001")),
    );
    assert_eq!(rendered.plan_md, fixture("plan.md"));
    assert_eq!(rendered.phase_md, fixture(PHASE_FILE));
    assert_eq!(
        rendered.paths(),
        [
            "plans/fast-lane-plan/plan.md".to_owned(),
            format!("plans/fast-lane-plan/{PHASE_FILE}")
        ]
    );
    let plan = read_plan(&rendered.dir, &rendered.plan_md).unwrap();
    assert!(plan.is_fast());
    assert_eq!(plan.status, "running");
    assert_eq!(plan.source, ["p-abcdef2345"]);
}

#[test]
fn a_held_row_renders_the_same_plan_ready_and_without_a_lead() {
    let rendered = render(&row(), &fixture_facts(None));
    let plan = read_plan(&rendered.dir, &rendered.plan_md).unwrap();
    assert_eq!((plan.status.as_str(), plan.lead), ("ready", None));
    let expected = fixture("plan.md")
        .replace("status: running", "status: ready")
        .replace("lead: head:lead-forgent-fast-lane-plan-00001\n", "");
    assert_eq!(rendered.plan_md, expected);
}

fn plan_citing(dir: &str, status: &str, source: &str) -> Plan {
    let text = format!(
        "---\ntitle: t\nstatus: {status}\npriority: P2\ncreated: 2026-12-13\nsource:\n  - {source}\n---\n"
    );
    read_plan(dir, &text).unwrap()
}

#[test]
fn a_row_not_open_or_already_in_a_live_plans_source_is_refused_by_name_and_any_area_is_taken() {
    assert_eq!(check(&row(), &[]), Ok(()));

    let mut done = row();
    done.status = "done".into();
    assert_eq!(check(&done, &[]).unwrap_err().code(), "row-not-open");

    let cited = [plan_citing("261213-1200-x", "draft", "p-abcdef2345")];
    assert!(matches!(
        check(&row(), &cited),
        Err(FastLaneRefusal::RowAlreadyPlanned(_))
    ));
    let withdrawn = [plan_citing("261213-1200-x", "withdrawn", "p-abcdef2345")];
    assert_eq!(check(&row(), &withdrawn), Ok(()));

    // The area is a free label the plan prints: any non-blank one is taken, `unplaced` included; a blank one is not.
    for label in ["not-a-component", "unplaced"] {
        let mut elsewhere = row();
        elsewhere.area = Some(label.into());
        assert_eq!(check(&elsewhere, &[]), Ok(()), "{label}");
    }
    for blank in [None, Some(" ".to_owned())] {
        let mut none = row();
        none.area = blank;
        assert_eq!(check(&none, &[]).unwrap_err().code(), "row-area-missing");
    }
}

#[test]
fn a_rows_why_and_done_when_are_read_from_its_markdown_up_to_the_next_heading() {
    use fgos_supervision::fast_lane::row_section;
    let row = "---\nid: p-x\n---\n\n# Why\n\nIt breaks.\n\n```\n# not a heading\n```\n\n## Done when\n\nIt works.\n\n# Notes\n\nx\n";
    assert_eq!(
        row_section(row, "Why").as_deref(),
        Some("It breaks.\n\n```\n# not a heading\n```")
    );
    assert_eq!(row_section(row, "Done when").as_deref(), Some("It works."));
    assert_eq!(row_section(row, "Missing"), None);
}

#[test]
fn a_title_with_a_backslash_and_a_quote_reads_back_equal() {
    let mut with_specials = row();
    with_specials.title = r#"Fix \path\ "quoted" edge case"#.into();
    let rendered = render(&with_specials, &fixture_facts(None));
    let plan = read_plan(&rendered.dir, &rendered.plan_md).unwrap();
    assert_eq!(plan.title, with_specials.title);
}
