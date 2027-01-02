//! A status fact written under an older claim epoch by a machine that no longer holds the claim is held out of
//! the fold and listed for review (host-aware-claims, two-level fencing).

use fgos_work_item::model::event::{ArtifactClaimSet, ArtifactStatusSet, Event};
use fgos_work_item::model::view::View;

use super::support::{envelope, sequenced};

const PLAN: &str = "plan:261221-1051-demo";

fn claim_at(epoch: u64, host: &str, key: &str) -> Event {
    Event::ArtifactClaimSet(ArtifactClaimSet {
        artifact: PLAN.into(),
        holder: "lead".into(),
        host: host.into(),
        base: None,
        claim_ref: None,
        epoch: Some(epoch),
        claim_id: None,
        deviation: None,
        envelope: envelope("", key),
    })
}

fn status_from(machine: &str, seen: Option<u64>, status: &str, key: &str) -> Event {
    let mut env = envelope("", key);
    env.writer.machine = machine.into();
    env.claim_epoch = seen;
    Event::ArtifactStatusSet(ArtifactStatusSet {
        artifact: PLAN.into(),
        status: status.into(),
        reason: None,
        lifts: None,
        envelope: env,
    })
}

#[test]
fn an_old_epoch_status_from_a_machine_that_lost_the_claim_is_held_out_and_listed() {
    let view = View::fold(sequenced(vec![
        claim_at(1, "m-old", "c1"),
        claim_at(2, "m-new", "c2"),
        status_from("m-old", Some(1), "done", "s1"),
    ]));
    assert_eq!(
        view.artifacts[PLAN].status, None,
        "the old fact never lands"
    );
    let held = &view.stale_epoch_events;
    assert_eq!(held.len(), 1);
    assert_eq!(
        (
            held[0].claim_epoch,
            held[0].current_epoch,
            held[0].holder_host.as_str()
        ),
        (1, 2, "m-new")
    );
}

#[test]
fn a_status_from_the_current_holder_or_at_the_current_epoch_or_without_an_epoch_applies() {
    let view = View::fold(sequenced(vec![
        claim_at(1, "m-old", "c1"),
        claim_at(2, "m-new", "c2"),
        status_from("m-new", Some(1), "ready", "s1"),
        status_from("m-old", Some(2), "running", "s2"),
        status_from("m-old", None, "done", "s3"),
    ]));
    assert!(view.stale_epoch_events.is_empty());
    assert_eq!(view.artifacts[PLAN].status.as_deref(), Some("done"));
}

#[test]
fn a_claim_is_lost_when_origin_names_another_machine_or_a_higher_epoch_than_the_one_recorded() {
    use fgos_work_item::{claim_lost, ClaimHolder};
    let origin = |host: &str, epoch: u64| ClaimHolder {
        holder: "lead".into(),
        host: host.into(),
        handle: "sam".into(),
        epoch,
        base: String::new(),
        claim_ref: String::new(),
        id: String::new(),
    };
    assert!(claim_lost(PLAN, &origin("m1", 2), "m1", 2).is_none());
    assert!(claim_lost(PLAN, &origin("m1", 1), "m1", 2).is_none());
    let lost = |o| claim_lost(PLAN, &o, "m1", 2).expect("lost").code;
    assert_eq!(lost(origin("m2", 2)), "claim-lost");
    assert_eq!(lost(origin("m1", 3)), "claim-lost");
}

#[test]
fn a_row_and_a_plan_take_set_and_cleared_pin_and_preference_from_their_events() {
    use fgos_work_item::model::event::{ArtifactHostSet, FactsSet};
    let facts = |host: Option<Option<&str>>, prefer: Option<Option<&str>>, key: &str| {
        Event::FactsSet(FactsSet {
            host: host.map(|h| h.map(str::to_owned)),
            prefer_host: prefer.map(|h| h.map(str::to_owned)),
            id: "p-aaaaaaaa".into(),
            title: None,
            domain: None,
            work_type: None,
            priority: None,
            area: None,
            park_reason: None,
            not_before: None,
            waiting_on: None,
            value: None,
            intent: None,
            text: None,
            note_append: None,
            copied: false,
            envelope: envelope("", key),
        })
    };
    let plan_hosts = |host: Option<Option<&str>>, prefer: Option<Option<&str>>, key: &str| {
        Event::ArtifactHostSet(ArtifactHostSet {
            artifact: PLAN.into(),
            host: host.map(|h| h.map(str::to_owned)),
            prefer_host: prefer.map(|h| h.map(str::to_owned)),
            widen: None,
            envelope: envelope("", key),
        })
    };
    let view = View::fold(sequenced(vec![
        super::support::created("p-aaaaaaaa", "todo"),
        facts(Some(Some("m2")), Some(Some("m3")), "f1"),
        facts(None, Some(None), "f2"),
        plan_hosts(Some(Some("m2")), Some(Some("m3")), "h1"),
        plan_hosts(Some(None), None, "h2"),
    ]));
    let row = &view.items["p-aaaaaaaa"];
    assert_eq!(
        (row.host.as_deref(), row.prefer_host.as_deref()),
        (Some("m2"), None)
    );
    let plan = &view.artifacts[PLAN];
    assert_eq!(
        (plan.host.as_deref(), plan.prefer_host.as_deref()),
        (None, Some("m3"))
    );
}
