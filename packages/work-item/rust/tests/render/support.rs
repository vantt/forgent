//! Builders shared by the render tests.

use fgos_work_item::model::event::{
    ArtifactClaimSet, ArtifactStatusSet, Created, Envelope, Event, Links, Writer,
};
use fgos_work_item::model::view::View;
use fgos_work_item::{DomainSpec, Registry};
use std::collections::BTreeMap;

pub fn envelope(key: &str) -> Envelope {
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
        base_version: String::new(),
        idempotency_key: key.into(),
        at: "2026-12-10T00:00:00Z".into(),
        claim_epoch: None,
    }
}

pub fn created(id: &str, title: &str, status: &str) -> Created {
    Created {
        id: id.into(),
        title: title.into(),
        domain: "coding".into(),
        work_type: "feature".into(),
        // No priority: P1-P3 are retired (VO-D10), so an item renders no `priority` line unless it is P0.
        priority: String::new(),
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
        links: Some(Links::default()),
        origin: None,
        created: "2026-12-10".into(),
        created_by: None,
        text: None,
        envelope: envelope(&format!("create-{id}")),
    }
}

pub fn view_of(events: Vec<Event>) -> View {
    View::fold(
        events
            .into_iter()
            .enumerate()
            .map(|(i, e)| (i as u64 + 1, e)),
    )
}

pub fn item_view(c: Created) -> View {
    view_of(vec![Event::Created(Box::new(c))])
}

pub fn artifact_status(address: &str, status: &str, key: &str) -> Event {
    Event::ArtifactStatusSet(ArtifactStatusSet {
        artifact: address.into(),
        status: status.into(),
        reason: None,
        lifts: None,
        envelope: envelope(key),
    })
}

pub fn claim(address: &str, holder: &str, host: &str, base: Option<&str>, key: &str) -> Event {
    Event::ArtifactClaimSet(ArtifactClaimSet {
        artifact: address.into(),
        holder: holder.into(),
        host: host.into(),
        base: base.map(str::to_string),
        claim_ref: None,
        epoch: None,
        claim_id: None,
        deviation: None,
        envelope: envelope(key),
    })
}

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Two domains: `coding` (the layer-a names are its layer b; features have a layer c) and `design` (its own
/// layer b).
pub struct TestRegistry;

impl Registry for TestRegistry {
    fn domain(&self, domain: &str) -> Option<DomainSpec> {
        match domain {
            "coding" => Some(DomainSpec {
                work_types: vec!["feature".into(), "bug".into()],
                layer_c: [(
                    "feature".to_string(),
                    map(&[("queued", "todo"), ("in-review", "awaiting-approval")]),
                )]
                .into_iter()
                .collect(),
                ..Default::default()
            }),
            "design" => Some(DomainSpec {
                work_types: vec!["asset".into()],
                layer_b: map(&[("drafting", "todo"), ("reviewing", "awaiting-approval")]),
                ..Default::default()
            }),
            _ => None,
        }
    }
}
