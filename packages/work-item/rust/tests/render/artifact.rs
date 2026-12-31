//! A plan's and a discussion's fields: the one line written back, and the lines read.

use fgos_work_item::model::refusal::code;
use fgos_work_item::render::artifact::authored_content;
use fgos_work_item::render::{artifact_fields_of_text, phase_rows, render_artifact, Field, Scope};

use crate::render::support::*;

const PLAN: &str = "---\ncontract: plan-v1\ntitle: \"A plan\"\nstatus: draft\nfootprint:\n  - a/**\n---\n\n# Plan\n\nstatus: draft in prose stays\n\n| id | title | status |\n|---|---|---|\n| 1 | [One](phase-01.md) | ready |\n| 2 | Two | draft   |\n| 3 | Three | done |\n\n| other | status |\n|---|---|\n| x | draft |\n";

#[test]
fn only_an_end_status_is_written_and_every_other_byte_stays() {
    let base = "0123456789abcdef0123456789abcdef01234567";
    let facts = |status: &str| {
        view_of(vec![
            artifact_status("plan:alpha", status, "k1"),
            claim("plan:alpha", "lead:abc", "fg-server2", Some(base), "k2"),
            artifact_status("plan:alpha#phase-1", "done", "k3"),
        ])
    };
    // A running status, the claim facts and the phase statuses stay in the record.
    for status in ["draft", "ready", "running"] {
        assert_eq!(
            render_artifact(&facts(status), "plan:alpha", PLAN).unwrap(),
            PLAN
        );
    }
    for status in ["done", "withdrawn"] {
        let out = render_artifact(&facts(status), "plan:alpha", PLAN).unwrap();
        let expected = PLAN.replace(
            "status: draft\nfootprint",
            &format!("status: {status}\nfootprint"),
        );
        assert_eq!(out, expected);
        // Once the file says it, nothing more is written.
        assert_eq!(
            render_artifact(&facts(status), "plan:alpha", &out).unwrap(),
            out
        );
    }
}

#[test]
fn a_discussion_takes_only_its_end_status_and_keeps_the_lines_it_already_has() {
    let text = "---\r\nid: ds-x\r\nstatus: open\r\nplanner: gone\r\nhost: h\r\n---\r\nprose\r\n";
    let claimed = view_of(vec![
        artifact_status("discussion:ds-x", "open", "k1"),
        claim("discussion:ds-x", "planner-1", "host-a", None, "k2"),
    ]);
    assert_eq!(
        render_artifact(&claimed, "discussion:ds-x", text).unwrap(),
        text
    );
    for status in ["settled", "paused"] {
        let view = view_of(vec![artifact_status("discussion:ds-x", status, "k1")]);
        assert_eq!(
            render_artifact(&view, "discussion:ds-x", text).unwrap(),
            text.replace("status: open", &format!("status: {status}"))
        );
    }
}

#[test]
fn a_fact_the_view_does_not_hold_leaves_its_line_alone() {
    let view = view_of(vec![]);
    assert_eq!(render_artifact(&view, "plan:alpha", PLAN).unwrap(), PLAN);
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
fn a_phase_status_is_the_leading_token_of_its_cell() {
    let text =
        "---\nstatus: ready\n---\n\n| id | status |\n|---|---|\n| 1 | running (waits on 2) |\n";
    let rows = phase_rows(text);
    assert_eq!(rows[0].status, "running");
    assert_eq!(&text[rows[0].token.clone()], "running");
}

#[test]
fn the_fields_of_a_plan_file_are_its_rendered_keys_and_phase_rows() {
    let fields = artifact_fields_of_text(Scope::Plan, PLAN).unwrap();
    let keys: Vec<&str> = fields.keys().map(String::as_str).collect();
    assert_eq!(keys, ["phase:1", "phase:2", "phase:3", "status"]);
    assert_eq!(fields["status"], Field::Str("draft".into()));
}

#[test]
fn comment_and_blank_lines_after_an_entry_survive_a_patch() {
    let text = "---\nstatus: draft\n# why it is draft\n\ntitle: t\n---\n";
    let view = view_of(vec![artifact_status("plan:alpha", "done", "k1")]);
    assert_eq!(
        render_artifact(&view, "plan:alpha", text).unwrap(),
        "---\nstatus: done\n# why it is draft\n\ntitle: t\n---\n"
    );
}

#[test]
fn a_blank_status_cell_is_no_field_so_the_record_keeps_its_own_status() {
    let text = "---\nstatus: ready\n---\n\n| id | title | status |\n|---|---|---|\n| 1 | One |  |\n| 2 | Two | done |\n";
    let fields = artifact_fields_of_text(Scope::Plan, text).unwrap();
    assert!(
        !fields.contains_key("phase:1"),
        "a blank cell says nothing about the phase: {fields:?}"
    );
    assert_eq!(fields.get("phase:2"), Some(&Field::Str("done".to_owned())));
}

#[test]
fn the_authored_content_of_a_plan_leaves_out_what_the_door_writes() {
    let written = |status: &str, claim: &str, phase: &str| {
        format!(
            "---\nstatus: {status}\n{claim}title: t\n---\n# p\n\n| id | status |\n|---|---|\n| 1 | {phase} |\n"
        )
    };
    let before = authored_content(&written("ready", "", "todo"));
    let after = authored_content(&written("in-progress", "lead: a\nhost: b\n", "done"));
    assert_eq!(before, after);
    assert_ne!(
        before,
        authored_content(&written("ready", "", "todo").replace("title: t", "title: u"))
    );
}
