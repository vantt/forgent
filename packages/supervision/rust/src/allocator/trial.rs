//! Trying a policy without effect: the recorded form of one decision, the same snapshot decided again, and where two
//! answers differ. Nothing here reaches a ledger.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::policy::Policies;
use super::Decisions;
use crate::ledger::{Action, Body, PolicyRef};

/// The version of the recorded form.
pub const VERSION: u32 = 1;

/// The pair of policies of one decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pair {
    pub item: PolicyRef,
    pub machine: PolicyRef,
}

impl Pair {
    pub fn of(policies: &Policies) -> Pair {
        Pair {
            item: PolicyRef {
                name: policies.item.name().to_owned(),
                version: policies.item.version(),
            },
            machine: PolicyRef {
                name: policies.machine.name().to_owned(),
                version: policies.machine.version(),
            },
        }
    }
}

/// What one decision answered, kept beside the snapshot it was made on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
    pub v: u32,
    /// The project decided for: the other argument of a decision.
    pub project: String,
    pub policies: Pair,
    #[serde(with = "typed")]
    pub bodies: Vec<Body>,
}

/// A body is recorded with its event type, by which it is read back.
mod typed {
    use serde::de::{Deserialize, Deserializer, Error};
    use serde::ser::{Serialize, Serializer};
    use serde_json::Value;

    use crate::ledger::Body;

    pub fn serialize<S: Serializer>(bodies: &[Body], to: S) -> Result<S::Ok, S::Error> {
        let typed: Vec<(&str, &Body)> = bodies.iter().map(|b| (b.event_type(), b)).collect();
        typed.serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Body>, D::Error> {
        Vec::<(String, Value)>::deserialize(from)?
            .into_iter()
            .map(|(kind, payload)| {
                Body::decode(&kind, &payload)
                    .map_err(D::Error::custom)?
                    .ok_or_else(|| D::Error::custom(format!("{kind} is no ledger event")))
            })
            .collect()
    }
}

impl Answer {
    pub fn new(project: &str, policies: &Policies, decided: &Decisions) -> Answer {
        Answer {
            v: VERSION,
            project: project.to_owned(),
            policies: Pair::of(policies),
            bodies: decided.bodies.clone(),
        }
    }
}

/// What an answer says of one subject.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub action: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rule: String,
    /// The place in that machine's list, for a new assignment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<usize>,
}

/// One phase or entry the two answers do not say the same of; none where an answer is silent on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Difference {
    pub subject: String,
    pub recorded: Option<Choice>,
    pub replayed: Option<Choice>,
}

fn choices(bodies: &[Body]) -> BTreeMap<String, Choice> {
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    let choice = |action, machine: Option<String>, rule: &str| Choice {
        action,
        machine,
        rule: rule.to_owned(),
        place: None,
    };
    bodies
        .iter()
        .filter_map(|body| match body {
            Body::Assigned(a) => {
                let place = places.entry(&a.machine).or_default();
                *place += 1;
                let subject = format!("{}/{}/{}", a.phase.item, a.phase.workflow, a.phase.artifact);
                let mut said = choice("assign", Some(a.machine.clone()), &a.decision.rule);
                said.place = Some(*place);
                Some((subject, said))
            }
            Body::Directed(d) => {
                let action = match d.action {
                    Action::Move => "move",
                    Action::Pause => "pause",
                    Action::Resume => "resume",
                };
                let said = choice(action, d.machine.clone(), &d.decision.rule);
                Some((d.entry.clone(), said))
            }
            Body::Report(r) => Some((r.entry.clone(), choice("cancel", None, ""))),
            Body::PlaceRequested(_) => {
                Some(("place-request".to_owned(), choice("request", None, "")))
            }
            _ => None,
        })
        .collect()
}

/// Where `replayed` says something else than `recorded`.
pub fn differences(recorded: &[Body], replayed: &[Body]) -> Vec<Difference> {
    let (before, mut after) = (choices(recorded), choices(replayed));
    let mut all = Vec::new();
    for (subject, said) in before {
        let other = after.remove(&subject);
        if other.as_ref() != Some(&said) {
            all.push(Difference {
                subject,
                recorded: Some(said),
                replayed: other,
            });
        }
    }
    all.extend(after.into_iter().map(|(subject, said)| Difference {
        subject,
        recorded: None,
        replayed: Some(said),
    }));
    all.sort_by(|a, b| a.subject.cmp(&b.subject));
    all
}
