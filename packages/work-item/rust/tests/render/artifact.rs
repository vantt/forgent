//! A plan's and a discussion's rendered fields, patched in place.

use fgos_work_item::model::refusal::code;
use fgos_work_item::render::{artifact_fields_of_text, phase_rows, render_artifact, Field, Scope};

use crate::support::*;

const PLAN: &str = "---\ncontract: plan-v1\ntitle: \"A plan\"\nstatus: draft\nfootprint:\n  - a/**\n---\n\n# Plan\n\nstatus: draft in prose stays\n\n| id | title | status |\n|---|---|---|\n| 1 | [One](phase-01.md) | ready |\n| 2 | Two | draft   |\n| 3 | Three | done |\n\n| other | status |\n|---|---|\n| x | draft |\n";

#[test]
fn a_plan_takes_status_claim_facts_and_phase_statuses_and_keeps_every_other_byte() {
    let base = "0123456789abcdef0123456789abcdef01234567";
    let view = view_of(vec![
        artifact_status("plan:alpha", "running", "k1"),
        claim("plan:alpha", "lead:abc", "fg-server2", Some(base), "k2"),
        artifact_status("plan:alpha#phase-1", "done", "k3"),
        artifact_status("plan:alpha#phase-2", "running", "k4"),
    ]);
    let out = render_artifact(&view, "plan:alpha", PLAN).unwrap();
    let expected = PLAN
        .replace("status: draft\nfootprint", "status: running\nfootprint")
        .replace(
            "---\n\n# Plan",
            &format!("lead: lead:abc\nhost: fg-server2\nbase: {base}\n---\n\n# Plan"),
        )
        .replace("| ready |", "| done |")
        .replace("| draft   |", "| running   |");
    assert_eq!(out, expected);
    // Rendering again changes nothing.
    assert_eq!(render_artifact(&view, "plan:alpha", &out).unwrap(), out);
}

#[test]
fn a_fact_the_view_does_not_hold_leaves_its_line_alone() {
    let view = view_of(vec![]);
    assert_eq!(render_artifact(&view, "plan:alpha", PLAN).unwrap(), PLAN);
}

#[test]
fn a_discussion_takes_status_planner_and_host() {
    let text = "---\nid: ds-x\nstatus: open\nsource:\n  - p-a\n---\n\nprose\n";
    let view = view_of(vec![
        artifact_status("discussion:ds-x", "settled", "k1"),
        claim("discussion:ds-x", "planner-1", "host-a", None, "k2"),
    ]);
    let out = render_artifact(&view, "discussion:ds-x", text).unwrap();
    assert_eq!(
        out,
        "---\nid: ds-x\nstatus: settled\nsource:\n  - p-a\nplanner: planner-1\nhost: host-a\n---\n\nprose\n"
    );
}

#[test]
fn an_address_that_is_not_a_plan_or_discussion_is_refused() {
    let view = view_of(vec![]);
    for address in ["plan:alpha#phase-1", "p-a", "task:x"] {
        assert_eq!(
            render_artifact(&view, address, PLAN).unwrap_err().code,
            code::UNKNOWN_ITEM
        );
    }
}

#[test]
fn the_phase_table_is_the_first_table_with_an_id_and_a_status_column() {
    let rows = phase_rows(PLAN);
    let got: Vec<(&str, &str)> = rows
        .iter()
        .map(|r| (r.id.as_str(), r.status.as_str()))
        .collect();
    assert_eq!(got, [("1", "ready"), ("2", "draft"), ("3", "done")]);
    for row in &rows {
        assert_eq!(PLAN[row.cell.clone()].trim(), row.status);
    }
}

#[test]
fn the_fields_of_a_plan_file_are_its_rendered_keys_and_phase_rows() {
    let fields = artifact_fields_of_text(Scope::Plan, PLAN).unwrap();
    let keys: Vec<&str> = fields.keys().map(String::as_str).collect();
    assert_eq!(keys, ["phase:1", "phase:2", "phase:3", "status"]);
    assert_eq!(fields["status"], Field::Str("draft".into()));
}
