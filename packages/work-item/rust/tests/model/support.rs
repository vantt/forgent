//! Event builders shared by the model tests.

use fgos_work_item::model::event::{
    ArtifactClaimReleased, ArtifactClaimSet, ArtifactStatusSet, Created, Envelope, Event,
    LinkChange, StatusSet, Writer,
};

pub fn envelope(base: &str, key: &str) -> Envelope {
    Envelope {
        writer: Writer {
            kind: Some("session".into()),
            session_id: None,
            handle: "alice".into(),
            roles: vec![],
            persona: None,
            pane: None,
            machine: "m1".into(),
            author: None,
            commit: None,
        },
        base_version: base.into(),
        idempotency_key: key.into(),
        at: "2026-12-10T00:00:00Z".into(),
        claim_epoch: None,
    }
}

pub fn created(id: &str, status: &str) -> Event {
    Event::Created(Box::new(Created {
        id: id.into(),
        title: format!("title {id}"),
        domain: "coding".into(),
        work_type: "feature".into(),
        priority: "P2".into(),
        area: "work".into(),
        status: status.into(),
        status_b: None,
        status_c: None,
        status_category: "backlog".into(),
        stage: None,
        step: None,
        workflow: None,
        workflow_digest: None,
        goal: None,
        goal_rank: None,
        reviewed: None,
        active: None,
        ceiling: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        links: None,
        origin: None,
        created: "2026-12-10".into(),
        created_by: None,
        text: None,
        envelope: envelope("", &format!("create-{id}")),
    }))
}

pub fn status_set(id: &str, status: &str, base: &str, key: &str) -> Event {
    Event::StatusSet(StatusSet {
        id: id.into(),
        status: status.into(),
        status_b: None,
        status_c: None,
        status_category: "todo".into(),
        reason: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        envelope: envelope(base, key),
    })
}

pub fn link(id: &str, relation: &str, target: &str, base: &str, key: &str) -> Event {
    Event::LinkAdded(LinkChange::held(id, relation, target, envelope(base, key)))
}

pub fn artifact_status(address: &str, status: &str, key: &str) -> Event {
    Event::ArtifactStatusSet(ArtifactStatusSet {
        artifact: address.into(),
        status: status.into(),
        reason: None,
        lifts: None,
        envelope: envelope("", key),
    })
}

pub fn claim(address: &str, key: &str) -> Event {
    claim_deviating(address, key, None)
}

/// A claim that records a take other than the advice, or none.
pub fn claim_deviating(
    address: &str,
    key: &str,
    deviation: Option<fgos_work_item::model::event::Deviation>,
) -> Event {
    Event::ArtifactClaimSet(ArtifactClaimSet {
        artifact: address.into(),
        holder: "lead".into(),
        host: "machine-1".into(),
        base: None,
        claim_ref: None,
        epoch: None,
        claim_id: None,
        deviation,
        envelope: envelope("", key),
    })
}

pub fn release(address: &str, key: &str) -> Event {
    Event::ArtifactClaimReleased(ArtifactClaimReleased {
        artifact: address.into(),
        holder: "lead".into(),
        host: "machine-1".into(),
        reason: None,
        envelope: envelope("", key),
    })
}

pub fn sequenced(events: Vec<Event>) -> Vec<(u64, Event)> {
    events
        .into_iter()
        .enumerate()
        .map(|(i, e)| (i as u64 + 1, e))
        .collect()
}

/// One value fact (`field` is mission, tier, effort or risk) written by `set` with `evidence`.
pub fn facts_of(
    field: &str,
    value: &str,
    evidence: &str,
) -> fgos_work_item::model::value::ValueFacts {
    use fgos_work_item::model::value::{Fact, ValueFacts};
    let fact = Some(Fact {
        value: value.into(),
        evidence: evidence.into(),
        source: "set".into(),
    });
    let mut facts = ValueFacts::default();
    match field {
        "mission" => facts.mission = fact,
        "tier" => facts.tier = fact,
        "effort" => facts.effort = fact,
        _ => facts.risk = fact,
    }
    facts
}

pub fn value_set(
    id: &str,
    facts: fgos_work_item::model::value::ValueFacts,
    base: &str,
    key: &str,
) -> Event {
    Event::FactsSet(fgos_work_item::model::event::FactsSet {
        host: None,
        prefer_host: None,
        intent: None,
        id: id.into(),
        title: None,
        domain: None,
        work_type: None,
        priority: None,
        area: None,
        park_reason: None,
        not_before: None,
        waiting_on: None,
        value: Some(Box::new(facts)),
        text: None,
        note_append: None,
        copied: false,
        envelope: envelope(base, key),
    })
}
