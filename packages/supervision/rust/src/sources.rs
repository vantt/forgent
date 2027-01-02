//! Domain projections and their read ports. A failed source contributes no guessed records.
use crate::{
    keeper::*,
    portfolio::{all_parked, Halt, Plan},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct SourceError(pub String);

pub trait Source {
    fn records(&self) -> Result<Vec<Record>, SourceError>;
    fn closed(&self, item: &str) -> bool;
    /// Why the source projects nothing, when it can say (for example a keeper that is idle).
    fn status(&self) -> Option<String> {
        None
    }
}

/// Source-owned head facts. Only proven absence permits projecting a sleep deadline.
pub trait Heads {
    fn state(&self, role: &str) -> ActorState;
    fn sleep_until(&self, role: &str) -> Option<String>;
}

/// The wait of a head the allocator paused: no time ends it.
pub fn paused_wait(role: &str) -> WaitingOn {
    WaitingOn {
        kind: WaitKind::Event,
        reference: role.to_owned(),
        until: None,
    }
}

pub struct Plans<'a> {
    pub plans: &'a [Plan],
    pub heads: &'a dyn Heads,
}
impl Source for Plans<'_> {
    fn records(&self) -> Result<Vec<Record>, SourceError> {
        Ok(self
            .plans
            .iter()
            .filter(|p| p.status == "running")
            .map(|p| {
                let role = p.lead.as_deref();
                // A paused plan, or one told to pause, waits with no time limit until it is told to resume.
                let paused = matches!(p.halt, Some(Halt::Told | Halt::Paused));
                let waiting_on = role.filter(|_| paused).map(paused_wait).or_else(|| {
                    role.filter(|role| self.heads.state(role) == ActorState::NotLive)
                        .and_then(|role| self.heads.sleep_until(role))
                        // The keeper's codec is the authority for instants. Invalid wakeAt is not a wait.
                        .and_then(|until| {
                            serde_json::from_value::<WaitingOn>(serde_json::json!({
                                "kind": "time", "ref": role, "until": until
                            }))
                            .ok()
                        })
                });
                Record {
                    item: p.dir.clone(),
                    step: "lead".into(),
                    waiting_on,
                    // An unnamed running lead needs judgement, not a guessed Identity role; an
                    // all-parked plan has nothing for a lead to run, so no lead is started for it.
                    needs: role.filter(|_| !all_parked(p)).map(|role| Need {
                        kind: NeedKind::Role,
                        reference: role.into(),
                        max_rounds: None,
                    }),
                    hold: all_parked(p).then(|| "all-parked".to_owned()),
                    outcome: None,
                    reason: None,
                }
            })
            .collect())
    }
    fn closed(&self, item: &str) -> bool {
        self.plans
            .iter()
            .any(|p| p.dir == item && matches!(p.status.as_str(), "done" | "withdrawn"))
    }
}

/// A host verb's validated projection. No second case-ledger parser exists in Rust.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkflowCases {
    pub records: Vec<Record>,
    pub closed_items: Vec<String>,
    /// Items the seam held at their ceiling: shown, never started.
    #[serde(default)]
    pub stopped_at_ceiling: Vec<String>,
}
impl Source for WorkflowCases {
    fn records(&self) -> Result<Vec<Record>, SourceError> {
        Ok(self.records.clone())
    }
    fn closed(&self, item: &str) -> bool {
        self.closed_items.iter().any(|id| id == item)
    }
}

/// The newest owner question the secretary has not seen since her last start, by id. The wiring
/// answers through the question store's door, never its file.
pub trait OwnerInput {
    fn unseen(&self) -> Result<Option<String>, SourceError>;
}

/// The secretary's one record while owner input waits for her, its step naming the newest unseen
/// question so each new question is a new decision. No waiting: she is needed now.
pub struct Questions<'a> {
    pub role: &'a str,
    pub input: &'a dyn OwnerInput,
}
impl Source for Questions<'_> {
    fn records(&self) -> Result<Vec<Record>, SourceError> {
        Ok(if let Some(question) = self.input.unseen()? {
            vec![Record {
                item: "secretary".into(),
                step: format!("owner-input:{question}"),
                waiting_on: None,
                needs: Some(Need {
                    kind: NeedKind::Role,
                    reference: self.role.into(),
                    max_rounds: None,
                }),
                hold: None,
                outcome: None,
                reason: None,
            }]
        } else {
            vec![]
        })
    }
    fn closed(&self, _: &str) -> bool {
        false
    }
}

/// Need and question adapters supply facts; the keeper alone chooses actions.
pub trait Resolver {
    fn actor(&self, record: &Record) -> ActorState;
    fn answered(&self, question: &str) -> bool;
    fn start_hold(&self, record: &Record) -> Result<Option<String>, String>;
    /// The seat a start of this record would take; `None` when it takes none.
    fn seat(&self, _record: &Record) -> Option<Seat> {
        None
    }
}

/// The lead roles among `records` (the plans source's) that the keeper would start in this run were there room:
/// not live, and waiting on nothing. Each is a lead that is due but has no seat yet.
pub fn due_unseated(
    records: &[Record],
    heads: &dyn Heads,
    due: &BTreeSet<String>,
) -> BTreeSet<String> {
    records
        .iter()
        .filter(|r| r.outcome.is_none() && !wait_holds(r, due))
        .filter_map(|r| r.needs.as_ref())
        .filter(|need| need.kind == NeedKind::Role)
        .filter(|need| heads.state(&need.reference) == ActorState::NotLive)
        .map(|need| need.reference.clone())
        .collect()
}

/// A live reservation is authoritative; a recorded start protects the registration gap only.
pub fn capability_actor(
    record: &Record,
    last_start: Option<u64>,
    now: u64,
    start_window: u64,
) -> ActorState {
    if record
        .waiting_on
        .as_ref()
        .is_some_and(|w| w.kind == WaitKind::Actor)
    {
        ActorState::Live
    } else if last_start.is_some_and(|at| now.saturating_sub(at) < start_window) {
        ActorState::Unknown
    } else {
        ActorState::NotLive
    }
}

/// Record source state edges (unavailable, or idle with its reason), including the return to
/// normal so a subsequent outage or idle is observable again. An unchanged state records nothing.
pub fn source_status_decisions(
    names: &[String],
    states: &[Decision],
    past: &[Decision],
) -> Vec<Decision> {
    names
        .iter()
        .filter_map(|name| {
            let previous = past
                .iter()
                .rev()
                .find(|d| d.item == *name && d.step == "source");
            let failed = states.iter().find(|d| d.item == *name);
            let back = |reason: &str| Decision {
                item: name.clone(),
                step: "source".into(),
                action: Action::Hold,
                reason: reason.into(),
            };
            match (failed, previous.map(|d| d.reason.as_str())) {
                (Some(decision), _) if previous != Some(decision) => Some(decision.clone()),
                (None, Some("source-unavailable")) => Some(back("source-recovered")),
                (None, Some(r)) if r.starts_with("idle:") => Some(back("source-active")),
                _ => None,
            }
        })
        .collect()
}

pub struct Collected {
    pub inputs: Vec<Input>,
    pub caps: Caps,
    /// Sources that are not projecting normally: unavailable, or idle with a reason.
    pub states: Vec<Decision>,
}

/// Each source fails independently. Question answers clear only their own person wait. A wait whose
/// `until` is released by its open `due` event (`due`, the queue ids of the open `due` events) counts as no wait,
/// so its start is checked against the holds too.
pub fn collect_records(
    sources: &[(&str, Result<&dyn Source, SourceError>)],
    resolver: &dyn Resolver,
    starts: impl Into<Starts>,
    due: BTreeSet<String>,
) -> Result<Collected, String> {
    let mut result = Collected {
        inputs: vec![],
        caps: Caps {
            starts: starts.into(),
            takes: BTreeMap::new(),
            held: BTreeMap::new(),
            due,
        },
        states: vec![],
    };
    let mut seen = BTreeSet::new();
    for (name, source) in sources {
        let records = source
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|s| s.records());
        match records {
            Err(_) => result.states.push(Decision {
                item: (*name).into(),
                step: "source".into(),
                action: Action::Hold,
                reason: "source-unavailable".into(),
            }),
            Ok(records) => {
                if let Some(reason) = source.as_ref().ok().and_then(|s| s.status()) {
                    result.states.push(Decision {
                        item: (*name).into(),
                        step: "source".into(),
                        action: Action::Hold,
                        reason: format!("idle:{reason}"),
                    });
                }
                for mut record in records {
                    // Match the keeper's first projection per key before claiming any capacity.
                    if !seen.insert(record.key()) {
                        continue;
                    }
                    let item_closed = source.as_ref().is_ok_and(|s| s.closed(&record.item));
                    if record.waiting_on.as_ref().is_some_and(|w| {
                        w.kind == WaitKind::Person && resolver.answered(&w.reference)
                    }) {
                        record.waiting_on = None;
                    }
                    let actor = resolver.actor(&record);
                    if !item_closed
                        && actor == ActorState::NotLive
                        && record.outcome.is_none()
                        && !wait_holds(&record, &result.caps.due)
                        && record.needs.is_some()
                    {
                        if let Some(seat) = resolver.seat(&record) {
                            result.caps.takes.insert(record.key(), seat);
                        }
                        match resolver.start_hold(&record) {
                            Ok(None) => {}
                            Ok(Some(reason)) => {
                                result.caps.held.insert(record.key(), reason);
                            }
                            Err(_) => {
                                result
                                    .caps
                                    .held
                                    .insert(record.key(), "start-check-unavailable".into());
                            }
                        }
                    }
                    result.inputs.push(Input {
                        item_closed,
                        record,
                        actor,
                    });
                }
            }
        }
    }
    Ok(result)
}
