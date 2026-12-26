//! Artifact status transitions, claim facts and the claim-path rule.

use fgos_work_item::model::artifact::{
    check_artifact_status, check_claim_fact_path, kind_of, ArtifactKind, WritePath,
};
use fgos_work_item::model::refusal::code;
use fgos_work_item::model::view::View;
use fgos_work_item::Event;

use crate::model::support::*;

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
fn any_move_between_statuses_the_kind_declares_is_allowed() {
    // The vocabulary declares statuses and no edges, so no edge is invented: a settled discussion may reopen and
    // a done plan may be withdrawn.
    let statuses = |kind: &str| -> Vec<String> {
        fgos_work_item::model::vocabulary::vocabulary().artifacts[kind]
            .statuses
            .clone()
    };
    for (address, kind) in [(PLAN, "plan"), (DISCUSSION, "discussion")] {
        for from in statuses(kind) {
            for to in statuses(kind) {
                let v = view(vec![
                    artifact_status(address, &from, "a"),
                    claim(address, "b"),
                ]);
                check_artifact_status(&v, address, &to, Some("r"), Some("q-l"))
                    .unwrap_or_else(|e| panic!("{address} {from} -> {to}: {e}"));
            }
        }
    }
}

#[test]
fn a_status_the_kind_does_not_declare_is_refused() {
    for (address, to) in [
        (PLAN, "parked"),
        (PLAN, "settled"),
        (PHASE, "open"),
        (DISCUSSION, "running"),
        (DISCUSSION, "nonsense"),
    ] {
        let v = view(vec![artifact_status(address, "draft", "a")]);
        let refusal = check_artifact_status(&v, address, to, Some("r"), Some("q-l"))
            .expect_err(&format!("{address} -> {to}"));
        assert_eq!(
            refusal.code,
            code::TRANSITION_NOT_ALLOWED,
            "{address} -> {to}"
        );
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
    for (reason, lifts) in [(None, None), (Some("why"), None), (None, Some("q-lead"))] {
        let refusal = check_artifact_status(&v, PHASE, "parked", reason, lifts).unwrap_err();
        assert_eq!(refusal.code, code::TRANSITION_NOT_ALLOWED);
        assert_eq!(refusal.carries["condition"], "reason-required");
    }
    check_artifact_status(&v, PHASE, "parked", Some("waits on p-x"), Some("p-x")).unwrap();
}

#[test]
fn a_lifter_nothing_can_check_is_refused_and_told_the_accepted_forms() {
    // A phase the record already holds, and one it does not: both are refused.
    for v in [
        view(vec![artifact_status(PHASE, "ready", "a")]),
        view(Vec::new()),
    ] {
        let refusal = check_artifact_status(&v, PHASE, "parked", Some("why"), Some("supervisor"))
            .unwrap_err();
        assert_eq!(refusal.code, code::LIFTS_NOT_CHECKABLE);
        assert_eq!(refusal.carries["lifts"], "supervisor");
        assert!(refusal.to_string().contains("fgos questions ask"));
    }
}

#[test]
fn parked_phase_returns_to_draft_or_ready_or_is_withdrawn_and_a_plan_cannot_park() {
    let v = view(vec![artifact_status(PHASE, "parked", "a")]);
    for to in ["draft", "ready", "withdrawn"] {
        check_artifact_status(&v, PHASE, to, None, None)
            .unwrap_or_else(|e| panic!("parked -> {to}: {e}"));
    }
    let plan = view(vec![artifact_status(PLAN, "ready", "a")]);
    assert!(check_artifact_status(&plan, PLAN, "parked", Some("r"), Some("q-l")).is_err());
}

#[test]
fn a_claim_is_released_only_by_its_holder() {
    let v = view(vec![claim(PLAN, "a")]);
    v.check_claim_release(PLAN, "lead").unwrap();
    let refusal = v.check_claim_release(PLAN, "someone-else").unwrap_err();
    assert_eq!(refusal.code, code::CLAIM_NOT_HELD);
    assert_eq!(refusal.carries["ref"], PLAN);
    assert_eq!(refusal.carries["holder"], "someone-else");

    let unclaimed = view(vec![artifact_status(PLAN, "ready", "a")]);
    assert_eq!(
        unclaimed
            .check_claim_release(PLAN, "lead")
            .unwrap_err()
            .code,
        code::CLAIM_NOT_HELD
    );
    let released = view(vec![claim(PLAN, "a"), release(PLAN, "b")]);
    assert!(released.check_claim_release(PLAN, "lead").is_err());
}

#[test]
fn an_artifact_enters_the_store_at_any_status_its_kind_declares() {
    let empty = View::default();
    check_artifact_status(&empty, PLAN, "done", None, None).unwrap();
    check_artifact_status(&empty, DISCUSSION, "settled", None, None).unwrap();
    // The first status is the fact the file names, not a move: a plan whose file says `running` enters running
    // without a claim, and a phase whose file says `parked` enters parked without a reason.
    check_artifact_status(&empty, PLAN, "running", None, None).unwrap();
    check_artifact_status(&empty, PHASE, "parked", None, None).unwrap();
    assert!(check_artifact_status(&empty, DISCUSSION, "done", None, None).is_err());
    assert!(check_artifact_status(&empty, PLAN, "parked", Some("r"), Some("q-l")).is_err());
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

// Criterion 9 (VO-D5): the view keeps a recorded deviation with its claim and nothing for a claim without one.
#[test]
fn a_claim_that_carries_a_deviation_is_listed_and_one_without_is_not() {
    use fgos_work_item::model::event::Deviation;
    let v = view(vec![
        claim_deviating(PLAN, "a", None),
        claim_deviating(
            "plan:other",
            "b",
            Some(Deviation {
                advised: "p-1".into(),
                chosen: "p-2".into(),
                why: "owner asked".into(),
            }),
        ),
    ]);
    assert_eq!(v.deviations.len(), 1);
    let d = &v.deviations[0];
    assert_eq!(
        (
            d.artifact.as_str(),
            d.advised.as_str(),
            d.chosen.as_str(),
            d.why.as_str()
        ),
        ("plan:other", "p-1", "p-2", "owner asked")
    );
}

#[test]
fn a_discussion_answers_its_latest_status_and_one_claim_under_both_address_forms() {
    const SHORT: &str = "discussion:ds-x";
    const LONG: &str = "discussion:ds-x-a-topic";
    let status = |v: &View, at: &str| v.artifact(at).and_then(|a| a.status.clone());
    for (first, second) in [(SHORT, LONG), (LONG, SHORT)] {
        let v = view(vec![
            artifact_status(first, "settled", "a"),
            artifact_status(second, "open", "b"),
        ]);
        for at in [SHORT, LONG] {
            assert_eq!(
                status(&v, at).as_deref(),
                Some("open"),
                "{first} then {second}: {at}"
            );
        }
        // The short entry is what the wake view reads.
        assert_eq!(v.artifacts[SHORT].status.as_deref(), Some("open"));
    }
    // A form that enters the view through its claim starts with the status the discussion holds, and the claim is
    // found from either form.
    let v = view(vec![
        artifact_status(SHORT, "settled", "a"),
        claim(LONG, "b"),
    ]);
    assert_eq!(v.artifacts[LONG].status.as_deref(), Some("settled"));
    assert_eq!(v.claim_address(SHORT), Some(LONG));
    assert_eq!(v.claim_address(LONG), Some(LONG));
    // The claim's epoch holds against a status written under the other form by a machine that lost it.
    let Event::ArtifactClaimSet(mut taken) = claim(LONG, "c") else {
        unreachable!()
    };
    taken.epoch = Some(2);
    let Event::ArtifactStatusSet(mut late) = artifact_status(SHORT, "open", "d") else {
        unreachable!()
    };
    late.envelope.claim_epoch = Some(1);
    let held = view(vec![
        artifact_status(SHORT, "settled", "a"),
        Event::ArtifactClaimSet(taken),
        Event::ArtifactStatusSet(late),
    ]);
    assert_eq!(status(&held, LONG).as_deref(), Some("settled"));
    assert_eq!(held.stale_epoch_events.len(), 1);
    // Another discussion is another item.
    assert_eq!(v.claim_address("discussion:ds-y"), None);
    assert_eq!(status(&v, "discussion:ds-y-a-topic"), None);
}
