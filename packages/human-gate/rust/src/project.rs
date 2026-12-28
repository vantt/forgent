//! The projection: a pure fold of the door's stream and the answers of its own asks, rebuilt on every read (no cache
//! file). For each subject (its ref and kind) it yields the pending asks, the grants and the declines.

use crate::channel::{is_human_route, HOOK_CLAUDE_FORWARDED};
use crate::frame::Frame;
use crate::log::{Event, LoggedEvent};
use crate::subject::{Subject, SubjectKind};
use serde::Serialize;

/// What the owner-question store holds about one ask of the door.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskState {
    /// Not answered yet, or not yet synced to this clone.
    Open,
    Answered {
        option: Option<String>,
        /// The route the questions door recorded (`via`).
        via: Option<String>,
        /// An external channel attested the answerer: never a human grant.
        external: bool,
        at: String,
    },
    /// Cancelled: neither pending nor granted.
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pending {
    pub ask_id: String,
    pub frame: Frame,
    pub approve_option: String,
    pub asked_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GrantSource {
    /// `human-gate.auto`: the policy let the subject run.
    Policy,
    /// An approving answer through a human channel.
    Answer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Grant {
    pub source: GrantSource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ask_id: Option<String>,
    pub frame: Frame,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    /// The writer (`src`) of the event the grant stands on, when the store named it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writer: Option<String>,
    /// The machine (`origin`) of that event, when the store named it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    pub at: String,
    /// The reasons a policy grant was recorded with (`approved-scope:<source>` for a merge granted on its approved
    /// scope); empty for an answer and for an ordinary policy grant.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeclineReason {
    /// The answer chose another option than the approving one.
    Declined,
    /// The approving option, but relayed or attested, not given through a human channel.
    NotHumanChannel,
    /// The question was cancelled.
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Decline {
    pub ask_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    pub reason: DeclineReason,
}

/// The gate state of one subject.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectState {
    pub kind: SubjectKind,
    #[serde(rename = "ref")]
    pub reference: String,
    pub pending: Vec<Pending>,
    pub grants: Vec<Grant>,
    pub declines: Vec<Decline>,
}

/// The ask ids the stream holds, in order: the projection needs their answers.
pub fn ask_ids(events: &[LoggedEvent]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match Event::parse(event) {
            Some(Event::Asked(asked)) => Some(asked.ask_id),
            _ => None,
        })
        .collect()
}

/// The approving option of `ask_id` when it asked the consent of a merge; `None` for every other question.
pub fn merge_ask(events: &[LoggedEvent], ask_id: &str) -> Option<String> {
    events.iter().find_map(|event| match Event::parse(event) {
        Some(Event::Asked(asked))
            if asked.ask_id == ask_id && asked.subject.kind == SubjectKind::Merge =>
        {
            Some(asked.approve_option)
        }
        _ => None,
    })
}

/// Folds the stream in the store's order with `answer`, which tells what the questions store holds for an ask id.
/// Subjects come in the order they first appear.
pub fn project(events: &[LoggedEvent], answer: &dyn Fn(&str) -> AskState) -> Vec<SubjectState> {
    let mut out: Vec<SubjectState> = Vec::new();
    for event in events {
        let Some(parsed) = Event::parse(event) else {
            continue;
        };
        let subject: &Subject = match &parsed {
            Event::Asked(asked) => &asked.subject,
            Event::Auto(auto) => &auto.subject,
        };
        let at = match out
            .iter()
            .position(|s| s.kind == subject.kind && s.reference == subject.reference)
        {
            Some(at) => at,
            None => {
                out.push(SubjectState {
                    kind: subject.kind,
                    reference: subject.reference.clone(),
                    pending: Vec::new(),
                    grants: Vec::new(),
                    declines: Vec::new(),
                });
                out.len() - 1
            }
        };
        let state = &mut out[at];
        match parsed {
            Event::Auto(auto) => state.grants.push(Grant {
                source: GrantSource::Policy,
                ask_id: None,
                frame: auto.frame,
                via: None,
                writer: event.writer.clone(),
                origin: event.origin.clone(),
                at: auto.at,
                reasons: auto.reasons,
            }),
            Event::Asked(asked) => match answer(&asked.ask_id) {
                AskState::Open => state.pending.push(Pending {
                    ask_id: asked.ask_id,
                    frame: asked.frame,
                    approve_option: asked.approve_option,
                    asked_at: asked.asked_at,
                }),
                AskState::Closed => state.declines.push(Decline {
                    ask_id: asked.ask_id,
                    option: None,
                    via: None,
                    reason: DeclineReason::Cancelled,
                }),
                AskState::Answered {
                    option,
                    via,
                    external,
                    at,
                } => {
                    let approves = option.as_deref() == Some(asked.approve_option.as_str());
                    // A click a confined head forwarded can be forged by that head, so it never grants a merge.
                    let forged_merge = state.kind == SubjectKind::Merge
                        && via
                            .as_deref()
                            .is_some_and(|route| HOOK_CLAUDE_FORWARDED.contains(&route));
                    if approves && !forged_merge && is_human_route(via.as_deref(), external) {
                        state.grants.push(Grant {
                            source: GrantSource::Answer,
                            ask_id: Some(asked.ask_id),
                            frame: asked.frame,
                            via,
                            // The answer lives in the questions store, whose writer the door does not read.
                            writer: None,
                            origin: None,
                            at,
                            reasons: Vec::new(),
                        });
                    } else {
                        state.declines.push(Decline {
                            ask_id: asked.ask_id,
                            option,
                            via,
                            reason: if approves {
                                DeclineReason::NotHumanChannel
                            } else {
                                DeclineReason::Declined
                            },
                        });
                    }
                }
            },
        }
    }
    out
}
