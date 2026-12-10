//! Artifact status transitions, claim facts and the claim-path rule.

use fgos_work_item::model::artifact::{
    check_artifact_status, check_claim_fact_path, kind_of, ArtifactKind, WritePath,
};
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::view::View;

use crate::support::*;

fn view(events: Vec<fgos_work_item::Event>) -> View {
    View::fold(sequenced(events))
}

const PLAN: &str = "plan:alpha";
const PHASE: &str = "plan:alpha#phase-p1";
const DISCUSSION: &str = "discussion:ds-x";

#[test]
fn addresses_name_their_kind() {
    assert_eq!(kind_of(PLAN), Some(ArtifactKind::Plan));
    assert_eq!(kind_of(PHASE), Some(ArtifactKind::Phase));
    assert_eq!(kind_of(DISCUSSION), Some(ArtifactKind::Discussion));
    assert_eq!(kind_of("plan:"), None);
    assert_eq!(kind_of("plan:a b"), None);
    assert_eq!(kind_of("task:x"), None);
}

#[test]
fn plan_follows_draft_ready_running_done_and_may_be_withdrawn() {
    let ok = |from: &str, to: &str, claimed: bool| {
        let mut events = vec![artifact_status(PLAN, from, "a")];
        if claimed {
            events.push(claim(PLAN, "b"));
        }
        check_artifact_status(&view(events), PLAN, to, None, None).is_ok()
    };
    assert!(ok("draft", "ready", false));
    assert!(ok("ready", "running", true));
    assert!(ok("running", "done", true));
    assert!(ok("running", "ready", true));
    assert!(ok("ready", "draft", false));
    for from in ["draft", "ready", "running"] {
        assert!(ok(from, "withdrawn", true), "{from} -> withdrawn");
    }
}

#[test]
fn plan_edges_outside_the_table_are_refused() {
    for (from, to) in [
        ("draft", "running"),
        ("draft", "done"),
        ("ready", "done"),
        ("done", "ready"),
        ("done", "withdrawn"),
        ("withdrawn", "draft"),
        ("draft", "parked"),
        ("draft", "settled"),
    ] {
        let v = view(vec![artifact_status(PLAN, from, "a"), claim(PLAN, "b")]);
        let refusal =
            check_artifact_status(&v, PLAN, to, None, None).expect_err(&format!("{from} -> {to}"));
        assert_eq!(refusal.code, code::TRANSITION_NOT_ALLOWED, "{from} -> {to}");
    }
}

#[test]
fn plan_goes_running_only_with_a_claim_fact() {
    let v = view(vec![artifact_status(PLAN, "ready", "a")]);
    let refusal = check_artifact_status(&v, PLAN, "running", None, None).unwrap_err();
    assert_eq!(refusal.code, code::CLAIM_NOT_HELD);
    assert_eq!(refusal.carries["ref"], PLAN);

    let v = view(vec![artifact_status(PLAN, "ready", "a"), claim(PLAN, "b")]);
    check_artifact_status(&v, PLAN, "running", None, None).unwrap();

    let v = view(vec![
        artifact_status(PLAN, "ready", "a"),
        claim(PLAN, "b"),
        release(PLAN, "c"),
    ]);
    assert_eq!(
        check_artifact_status(&v, PLAN, "running", None, None)
            .unwrap_err()
            .code,
        code::CLAIM_NOT_HELD,
        "a released claim is no claim"
    );
}

#[test]
fn phase_parks_only_with_reason_and_lifter() {
    let v = view(vec![artifact_status(PHASE, "ready", "a")]);
    for (reason, lifts) in [(None, None), (Some("why"), None), (None, Some("lead"))] {
        let refusal = check_artifact_status(&v, PHASE, "parked", reason, lifts).unwrap_err();
        assert_eq!(refusal.code, code::TRANSITION_NOT_ALLOWED);
    }
    check_artifact_status(&v, PHASE, "parked", Some("waits on p-x"), Some("secretary")).unwrap();
}

#[test]
fn parked_phase_returns_to_draft_or_ready_or_is_withdrawn_and_a_plan_cannot_park() {
    let v = view(vec![artifact_status(PHASE, "parked", "a")]);
    for to in ["draft", "ready", "withdrawn"] {
        check_artifact_status(&v, PHASE, to, None, None)
            .unwrap_or_else(|e| panic!("parked -> {to}: {e}"));
    }
    assert!(check_artifact_status(&v, PHASE, "done", None, None).is_err());
    let plan = view(vec![artifact_status(PLAN, "ready", "a")]);
    assert!(check_artifact_status(&plan, PLAN, "parked", Some("r"), Some("l")).is_err());
}

#[test]
fn discussion_opens_pauses_and_settles() {
    let ok = |from: &str, to: &str| {
        check_artifact_status(
            &view(vec![artifact_status(DISCUSSION, from, "a")]),
            DISCUSSION,
            to,
            None,
            None,
        )
        .is_ok()
    };
    assert!(ok("open", "paused"));
    assert!(ok("paused", "open"));
    assert!(ok("open", "settled"));
    assert!(ok("paused", "settled"));
    assert!(!ok("settled", "open"));
    assert!(!ok("open", "running"));
    assert!(!ok("open", "open"));
}

#[test]
fn an_artifact_enters_the_store_at_any_status_its_kind_declares() {
    let empty = View::default();
    check_artifact_status(&empty, PLAN, "done", None, None).unwrap();
    check_artifact_status(&empty, DISCUSSION, "settled", None, None).unwrap();
    assert!(check_artifact_status(&empty, DISCUSSION, "done", None, None).is_err());
    assert!(check_artifact_status(&empty, PLAN, "parked", Some("r"), Some("l")).is_err());
}

#[test]
fn a_claim_fact_is_written_only_on_the_claim_path() {
    check_claim_fact_path(PLAN, "lead", WritePath::Claim).unwrap();
    let refusal = check_claim_fact_path(PLAN, "lead", WritePath::Other).unwrap_err();
    assert_eq!(refusal.code, code::CLAIM_NOT_HELD);
    assert_eq!(refusal.carries["holder"], "lead");
}

#[test]
fn claims_fold_into_the_artifact() {
    let v = view(vec![claim(PLAN, "a")]);
    let held = v.artifacts[PLAN].claim.as_ref().unwrap();
    assert_eq!(
        (held.holder.as_str(), held.host.as_str()),
        ("lead", "machine-1")
    );
}
