//! Every row of the vocabulary's transition table is allowed, a conditional row refuses when its condition
//! fails, and every pair absent from the table is refused. The artifact transitions are in `artifact`.

use fgos_work_item::model::refusal::code;
use fgos_work_item::model::transition::{check_status_transition, TransitionCtx};
use fgos_work_item::model::vocabulary::vocabulary;
use serde_json::Value;

fn satisfied() -> TransitionCtx<'static> {
    TransitionCtx {
        caller_holds_claim: true,
        reason: Some("rework needed"),
        caller_is_person: true,
        after_last_stage: true,
        plan_closed: true,
    }
}

#[test]
fn table_has_the_twenty_four_decided_rows() {
    assert_eq!(vocabulary().transitions.len(), 24);
}

#[test]
fn every_table_row_is_allowed_when_its_condition_holds() {
    for row in &vocabulary().transitions {
        check_status_transition(&row.from, &row.to, &satisfied())
            .unwrap_or_else(|e| panic!("{} -> {} refused: {e}", row.from, row.to));
    }
}

#[test]
fn every_conditional_row_refuses_naming_its_condition_when_unmet() {
    let unmet = TransitionCtx::default();
    let mut conditional = 0;
    for row in vocabulary()
        .transitions
        .iter()
        .filter(|r| r.condition.is_some())
    {
        conditional += 1;
        let refusal = check_status_transition(&row.from, &row.to, &unmet)
            .expect_err(&format!("{} -> {} must refuse", row.from, row.to));
        assert_eq!(refusal.code, code::TRANSITION_NOT_ALLOWED);
        assert_eq!(
            refusal.carries["condition"],
            Value::from(row.condition.unwrap().name()),
            "{} -> {}",
            row.from,
            row.to
        );
    }
    assert_eq!(
        conditional, 8,
        "holder-only, 2x reason-required, 2x person-only, after-last-stage, 2x plan-closed"
    );
}

#[test]
fn a_blank_reason_does_not_satisfy_reason_required() {
    let ctx = TransitionCtx {
        reason: Some("  "),
        ..satisfied()
    };
    for to in ["todo", "blocked"] {
        assert!(check_status_transition("awaiting-approval", to, &ctx).is_err());
    }
}

#[test]
fn every_pair_missing_from_the_table_is_refused_with_no_condition() {
    let vocab = vocabulary();
    let mut names: Vec<&str> = vocab.layer_a_statuses.keys().map(String::as_str).collect();
    names.push("not-a-status");
    let mut refused = 0;
    for from in &names {
        for to in &names {
            if vocab.transition(from, to).is_some() {
                continue;
            }
            let refusal = check_status_transition(from, to, &satisfied())
                .expect_err(&format!("{from} -> {to} has no row"));
            assert_eq!(refusal.code, code::TRANSITION_NOT_ALLOWED);
            assert_eq!(refusal.carries["condition"], Value::Null);
            assert_eq!(refusal.carries["from"], Value::from(*from));
            assert_eq!(refusal.carries["to"], Value::from(*to));
            refused += 1;
        }
    }
    assert_eq!(refused, 11 * 11 - 24);
}

#[test]
fn doing_is_derived_so_it_is_never_a_transition_target() {
    for from in vocabulary().layer_a_statuses.keys() {
        assert!(
            check_status_transition(from, "doing", &satisfied()).is_err(),
            "{from} -> doing"
        );
    }
}

#[test]
fn done_is_reached_from_delivered_and_from_an_open_row_only_when_a_plan_closed_it() {
    let not_closed = TransitionCtx {
        plan_closed: false,
        ..satisfied()
    };
    for from in vocabulary().layer_a_statuses.keys() {
        let open_row = from == "backlog" || from == "todo";
        if from == "delivered" {
            assert!(check_status_transition(from, "done", &satisfied()).is_ok());
        } else if open_row {
            assert!(
                check_status_transition(from, "done", &satisfied()).is_ok(),
                "{from} -> done with a closing plan"
            );
            let refusal = check_status_transition(from, "done", &not_closed)
                .expect_err(&format!("{from} -> done without a closing plan"));
            assert_eq!(refusal.carries["condition"], Value::from("plan-closed"));
        } else {
            assert!(
                check_status_transition(from, "done", &satisfied()).is_err(),
                "{from} -> done"
            );
        }
    }
}

#[test]
fn a_returned_review_item_goes_back_only_with_a_reason() {
    let refusal = check_status_transition("awaiting-approval", "todo", &TransitionCtx::default())
        .unwrap_err();
    assert_eq!(refusal.carries["condition"], Value::from("reason-required"));
}

#[test]
fn only_a_person_resumes_or_drops_a_paused_item() {
    let agent = TransitionCtx {
        caller_is_person: false,
        ..satisfied()
    };
    for to in ["todo", "wontfix"] {
        let refusal = check_status_transition("paused", to, &agent).unwrap_err();
        assert_eq!(refusal.carries["condition"], Value::from("person-only"));
    }
}
