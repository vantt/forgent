//! A plan's and a discussion's rendered fields, patched in place.

use fgos_work_item::model::refusal::code;
use fgos_work_item::render::artifact::authored_content;
use fgos_work_item::render::{artifact_fields_of_text, phase_rows, render_artifact, Field, Scope};

use crate::render::support::*;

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

#[test]
fn claim_facts_longer_than_the_file_has_are_replaced_without_shifting_each_other() {
    // The file orders its keys status, base, lead, host; each new value is a different length.
    let text = "---\nstatus: draft\nbase: aa\nlead: l\nhost: h\ntitle: t\n---\nbody\n";
    let view = view_of(vec![
        artifact_status("plan:alpha", "running", "k1"),
        claim(
            "plan:alpha",
            "lead:a-much-longer-holder",
            "fg-server-two-hundred",
            Some("0123456789abcdef0123456789abcdef01234567"),
            "k2",
        ),
    ]);
    let out = render_artifact(&view, "plan:alpha", text).unwrap();
    assert_eq!(
        out,
        "---\nstatus: running\nbase: 0123456789abcdef0123456789abcdef01234567\nlead: lead:a-much-longer-holder\nhost: fg-server-two-hundred\ntitle: t\n---\nbody\n"
    );
    // And shorter ones.
    let view = view_of(vec![claim("plan:alpha", "x", "y", Some("z"), "k1")]);
    let out = render_artifact(&view, "plan:alpha", &out).unwrap();
    assert_eq!(
        out,
        "---\nstatus: running\nbase: z\nlead: x\nhost: y\ntitle: t\n---\nbody\n"
    );
}

#[test]
fn comment_and_blank_lines_after_an_entry_survive_a_patch() {
    let text =
        "---\nstatus: draft\n# why it is draft\n\nlead: old\n  # indented note\n\ntitle: t\n---\n";
    let view = view_of(vec![
        artifact_status("plan:alpha", "ready", "k1"),
        claim("plan:alpha", "new-lead", "", None, "k2"),
    ]);
    assert_eq!(
        render_artifact(&view, "plan:alpha", text).unwrap(),
        "---\nstatus: ready\n# why it is draft\n\nlead: new-lead\n  # indented note\n\ntitle: t\n---\n"
    );
}

#[test]
fn an_inserted_line_uses_the_files_crlf() {
    let text = "---\r\nstatus: draft\r\ntitle: t\r\n---\r\nbody\r\n";
    let view = view_of(vec![
        artifact_status("plan:alpha", "ready", "k1"),
        claim("plan:alpha", "l", "h", None, "k2"),
    ]);
    assert_eq!(
        render_artifact(&view, "plan:alpha", text).unwrap(),
        "---\r\nstatus: ready\r\ntitle: t\r\nlead: l\r\nhost: h\r\n---\r\nbody\r\n"
    );
}

#[test]
fn claim_lines_go_when_the_view_holds_no_claim_for_a_known_artifact() {
    let text = "---\nstatus: ready\nlead: gone\nhost: h\nbase: abc\ntitle: t\n---\n";
    let view = view_of(vec![artifact_status("plan:alpha", "ready", "k1")]);
    assert_eq!(
        render_artifact(&view, "plan:alpha", text).unwrap(),
        "---\nstatus: ready\ntitle: t\n---\n"
    );
    let discussion = "---\nstatus: open\nplanner: gone\nhost: h\n---\n";
    let view = view_of(vec![artifact_status("discussion:ds-x", "open", "k1")]);
    assert_eq!(
        render_artifact(&view, "discussion:ds-x", discussion).unwrap(),
        "---\nstatus: open\n---\n"
    );
    // An artifact the view has never heard of is left alone.
    assert_eq!(
        render_artifact(&view_of(vec![]), "plan:alpha", text).unwrap(),
        text
    );
}

#[test]
fn a_phase_status_cell_keeps_the_note_after_its_status() {
    let text = "---\nstatus: ready\n---\n\n| id | status |\n|---|---|\n| 1 | running (waits on 2) |\n| 2 | draft |\n";
    let rows = phase_rows(text);
    assert_eq!(rows[0].status, "running");
    assert_eq!(&text[rows[0].token.clone()], "running");
    let view = view_of(vec![
        artifact_status("plan:alpha#phase-1", "done", "k1"),
        artifact_status("plan:alpha#phase-2", "done", "k2"),
    ]);
    assert_eq!(
        render_artifact(&view, "plan:alpha", text).unwrap(),
        "---\nstatus: ready\n---\n\n| id | status |\n|---|---|\n| 1 | done (waits on 2) |\n| 2 | done |\n"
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
