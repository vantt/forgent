//! The door's operations: `decide`, `ask`, `grant`, `require` and `show`. Each runs over the ports (the gate log,
//! the asker that reaches the owner-question store, the clock) and refuses by a code of
//! `packages/human-gate/contracts/refusals.v1.json`. The crate writes no adapter: the host wires them.

use crate::channel::is_agent_channel;
use crate::decide::{decide, risk_class, Decision, Verdict};
use crate::frame::{coverage, Coverage, Frame, RiskClass};
use crate::log::{Asked, Auto, Event, GateLog, LoggedEvent, ASKED, AUTO};
use crate::project::{ask_ids, project, AskState, Grant, SubjectState};
use crate::risk::PathClass;
use crate::subject::Subject;
use crate::Refusal;
use serde_json::{json, Value};

/// What the owner-question store holds about one ask id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskAnswer {
    pub ask_id: String,
    pub state: AskState,
}

/// The port to the owner-question store. Its refusals pass through by name (`answer-not-owner`, ...).
pub trait Asker {
    /// Asks a question of the `questions-input.v1.json` shape; returns its `q-` id.
    fn ask(&self, input: &Value) -> Result<String, Refusal>;
    /// Answers `ask_id` with `option` as the owner, recording `source` as the route (`via`). The questions door's
    /// owner check runs here.
    fn answer_as_owner(
        &self,
        ask_id: &str,
        option: &str,
        source: Option<&str>,
    ) -> Result<(), Refusal>;
    /// What the store holds for each id; an id it does not know (not synced yet) may be left out, and reads as open.
    fn answers(&self, ask_ids: &[String]) -> Result<Vec<AskAnswer>, Refusal>;
}

pub trait Clock {
    /// The current time as an RFC 3339 UTC string.
    fn now(&self) -> String;
}

/// The policy: whether a subject may run without a human, and its risk class.
pub trait Policy {
    fn decide(&self, subject: &Subject) -> Decision;
    fn risk(&self, subject: &Subject) -> RiskClass;
}

/// The project's policy: [`decide`] at its gate-bypass level under its `riskPaths` classes, and the risk class of a
/// subject from its facts ([`risk_class`]).
pub struct LevelPolicy {
    pub level: String,
    pub classes: Vec<PathClass>,
}

impl Policy for LevelPolicy {
    fn decide(&self, subject: &Subject) -> Decision {
        decide(subject, &self.level, &self.classes)
    }

    fn risk(&self, subject: &Subject) -> RiskClass {
        risk_class(subject, &self.classes)
    }
}

/// What `grant` answers.
#[derive(Debug, Clone, Copy)]
pub enum GrantTarget<'a> {
    /// A pending ask of the door, by its `q-` id.
    Ask(&'a str),
    /// A subject: its pending ask is answered, or, when none exists, the door asks and answers at once.
    Subject(&'a Subject),
}

/// The answer `grant` recorded.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Granted {
    pub ask_id: String,
    pub option: String,
}

/// Why `merge_consent` lets a merge run.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase", tag = "by")]
pub enum Consent {
    /// The policy lets it run alone; recorded as `human-gate.auto`.
    Policy,
    /// A grant already covers it (the same digest).
    Grant { grant: Grant },
    /// The caller is the owner on a human channel: its own call is the answer, recorded as a grant of `ask_id`.
    #[serde(rename_all = "camelCase")]
    Caller { ask_id: String, option: String },
}

/// The wiring of one call.
pub struct Door<'a> {
    pub log: &'a dyn GateLog,
    pub asker: &'a dyn Asker,
    pub clock: &'a dyn Clock,
    pub policy: &'a dyn Policy,
    /// The calling process's channel ([`crate::channel::caller_channel`]).
    pub channel: Option<&'a str>,
}

fn payload<P: serde::Serialize>(value: &P) -> Result<Value, Refusal> {
    serde_json::to_value(value)
        .map_err(|e| Refusal::new("event-store-io", format!("event payload: {e}")))
}

/// `consent-subject-unknown` for a digest-bound subject without a digest.
fn known(subject: &Subject) -> Result<(), Refusal> {
    if subject.kind.digest_bound() && subject.digest.is_none() {
        return Err(Refusal::new(
            "consent-subject-unknown",
            format!(
                "{} {} is digest-bound and carries no digest",
                subject.kind.as_str(),
                subject.reference
            ),
        ));
    }
    Ok(())
}

/// The question the door asks when a terminal grants a subject nobody asked about yet, or when a merge needs the
/// owner (`reasons`: why the policy asked; empty for a grant nobody asked about).
fn default_question(subject: &Subject, reasons: &[String]) -> Value {
    let kind = subject.kind.as_str();
    let cause = if reasons.is_empty() {
        "A guarded step runs only with a grant of the human gate door.".to_owned()
    } else {
        format!(
            "A guarded step runs only with a grant of the human gate door; the policy asked because: {}.",
            reasons.join(", ")
        )
    };
    let what = match &subject.digest {
        Some(digest) => format!(
            "The {kind} step of {} (digest {digest}) waits for a human gate.",
            subject.reference
        ),
        None => format!(
            "The {kind} step of {} waits for a human gate.",
            subject.reference
        ),
    };
    let option = |label: &str, does: &str, recommended: bool| {
        json!({
            "label": label,
            "does": does,
            "gain": if recommended { "the step runs now" } else { "nothing changes" },
            "harm": if recommended { "the step runs inside its frame without another look" } else { "the step waits" },
            "cost": "none",
            "recommended": recommended,
        })
    };
    json!({
        "stage": "gate",
        "ref": subject.reference,
        "headline": format!("Approve this {kind} step?"),
        "blocks": format!("the {kind} step of {}", subject.reference),
        "parts": {
            "what": what,
            "cause": cause,
            "options": [
                option("approve", "grants the step inside its frame", true),
                option("decline", "keeps the step from running", false),
            ],
            "recommendation": "approve",
            "default": "Without an answer the step does not run.",
            "scope": {
                "allows": "this step, inside the paths, capabilities and risk class of its frame",
                "forbids": "anything outside that frame",
            },
        },
    })
}

impl Door<'_> {
    fn events(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        self.log.read()
    }

    fn states(&self, events: &[LoggedEvent]) -> Result<Vec<SubjectState>, Refusal> {
        let ids = ask_ids(events);
        let answers = if ids.is_empty() {
            Vec::new()
        } else {
            self.asker.answers(&ids)?
        };
        let answer = |id: &str| {
            answers
                .iter()
                .find(|a| a.ask_id == id)
                .map_or(AskState::Open, |a| a.state.clone())
        };
        Ok(project(events, &answer))
    }

    fn state_of(&self, subject: &Subject) -> Result<Option<SubjectState>, Refusal> {
        Ok(self
            .states(&self.events()?)?
            .into_iter()
            .find(|s| s.kind == subject.kind && s.reference == subject.reference))
    }

    fn frame(&self, subject: &Subject) -> Frame {
        Frame::of(subject, self.policy.risk(subject))
    }

    /// The policy's decision. `auto` is recorded as `human-gate.auto`, a policy grant of the subject's own frame.
    pub fn decide(&self, subject: &Subject) -> Result<Decision, Refusal> {
        let decision = self.policy.decide(subject);
        if decision.decision == Verdict::Auto {
            let auto = Auto {
                subject: subject.recorded(),
                frame: self.frame(subject),
                reasons: decision.reasons.clone(),
                at: self.clock.now(),
            };
            self.log.append(AUTO, payload(&auto)?)?;
        }
        Ok(decision)
    }

    /// Asks the owner-question store about `subject` with the question `input` (its ref is set to the subject's;
    /// its first option is the approving one) and records the ask. Refuses `ask-pending` when an ask with the same
    /// frame waits for an answer.
    pub fn ask(&self, subject: &Subject, input: &Value) -> Result<String, Refusal> {
        known(subject)?;
        let frame = self.frame(subject);
        if let Some(state) = self.state_of(subject)? {
            if let Some(pending) = state.pending.iter().find(|p| p.frame == frame) {
                return Err(Refusal::new(
                    "ask-pending",
                    format!(
                        "{} {} already waits for an answer to {}",
                        subject.kind.as_str(),
                        subject.reference,
                        pending.ask_id
                    ),
                )
                .pending(&pending.ask_id));
            }
        }
        let approve_option = input["parts"]["options"][0]["label"]
            .as_str()
            .filter(|label| !label.is_empty())
            .ok_or_else(|| {
                Refusal::new(
                    "approve-option-missing",
                    "the question has no option; the first option is the approving one",
                )
            })?
            .to_owned();
        let mut input = input.clone();
        if let Some(object) = input.as_object_mut() {
            object.insert("ref".into(), Value::String(subject.reference.clone()));
        }
        let ask_id = self.asker.ask(&input)?;
        let asked = Asked {
            ask_id: ask_id.clone(),
            subject: subject.recorded(),
            frame,
            approve_option,
            asked_at: self.clock.now(),
        };
        self.log.append(ASKED, payload(&asked)?)?;
        Ok(ask_id)
    }

    /// Answers an ask of the door as the owner with `option` (default: its approving option), recording `source`
    /// as the route. For a subject with no pending ask, asks first. Refuses `agent-channel-cannot-grant` for an
    /// agent channel before anything is written; the questions door's refusals pass through unchanged.
    pub fn grant(
        &self,
        target: GrantTarget<'_>,
        option: Option<&str>,
        source: Option<&str>,
    ) -> Result<Granted, Refusal> {
        if is_agent_channel(self.channel) {
            return Err(Refusal::new(
                "agent-channel-cannot-grant",
                "an agent channel never grants; a human answers on a terminal, the dashboard or the Claude hook",
            ));
        }
        let (ask_id, approve_option) = match target {
            GrantTarget::Ask(id) => {
                let asked = self
                    .events()?
                    .iter()
                    .find_map(|event| match Event::parse(event) {
                        Some(Event::Asked(asked)) if asked.ask_id == id => Some(asked),
                        _ => None,
                    })
                    .ok_or_else(|| {
                        Refusal::new("ask-unknown", format!("the door asked nothing as {id}"))
                    })?;
                (asked.ask_id, asked.approve_option)
            }
            GrantTarget::Subject(subject) => {
                known(subject)?;
                let frame = self.frame(subject);
                let pending = self
                    .state_of(subject)?
                    .and_then(|s| s.pending.into_iter().find(|p| p.frame == frame));
                match pending {
                    Some(p) => (p.ask_id, p.approve_option),
                    None => {
                        let input = default_question(subject, &[]);
                        let id = self.ask(subject, &input)?;
                        (id, "approve".to_owned())
                    }
                }
            }
        };
        let option = option.unwrap_or(&approve_option).to_owned();
        self.asker.answer_as_owner(&ask_id, &option, source)?;
        Ok(Granted { ask_id, option })
    }

    /// The grant that covers `subject`, or the refusal by name: `consent-subject-unknown`, `consent-stale`,
    /// `grant-outside-frame`, `consent-missing` (naming a pending ask when one exists).
    pub fn require(&self, subject: &Subject) -> Result<Grant, Refusal> {
        known(subject)?;
        let state = self.state_of(subject)?;
        let risk = self.policy.risk(subject);
        let (grants, pending) = match state {
            Some(s) => (s.grants, s.pending),
            None => (Vec::new(), Vec::new()),
        };
        let mut stale = false;
        for grant in &grants {
            match coverage(&grant.frame, subject, risk) {
                Coverage::Covered => return Ok(grant.clone()),
                Coverage::Stale => stale = true,
                Coverage::Outside => {}
            }
        }
        let what = format!("{} {}", subject.kind.as_str(), subject.reference);
        if stale {
            return Err(Refusal::new(
                "consent-stale",
                format!("the grant for {what} is for another digest"),
            ));
        }
        if !grants.is_empty() {
            return Err(Refusal::new(
                "grant-outside-frame",
                format!("a grant for {what} exists, but this step goes outside its frame"),
            ));
        }
        let missing = Refusal::new("consent-missing", format!("no grant for {what}"));
        Err(match pending.last() {
            Some(p) => Refusal {
                detail: format!("no grant for {what}; {} waits for an answer", p.ask_id),
                ..missing
            }
            .pending(&p.ask_id),
            None => missing,
        })
    }

    /// The consent of a merge about to run, on the facts of its real diff and its digest: `decide`, and an `auto`
    /// runs (recorded); else a grant that covers the subject (the same digest); else the caller's own answer when
    /// it is the owner on a human channel (running the merge is the consent; the door asks and answers at once).
    /// Else the door asks once (or names the ask already waiting for this digest) and refuses
    /// `merge-consent-missing` with that q- id; the owner answers it on a terminal, the dashboard or the Claude hook.
    pub fn merge_consent(&self, subject: &Subject) -> Result<Consent, Refusal> {
        known(subject)?;
        let decision = self.decide(subject)?;
        if decision.decision == Verdict::Auto {
            return Ok(Consent::Policy);
        }
        match self.require(subject) {
            Ok(grant) => return Ok(Consent::Grant { grant }),
            Err(r)
                if matches!(
                    r.code.as_str(),
                    "consent-missing" | "consent-stale" | "grant-outside-frame"
                ) => {}
            Err(r) => return Err(r),
        }
        let frame = self.frame(subject);
        let pending = self
            .state_of(subject)?
            .and_then(|s| s.pending.into_iter().find(|p| p.frame == frame));
        let (ask_id, option) = match pending {
            Some(p) => (p.ask_id, p.approve_option),
            None => (
                self.ask(subject, &default_question(subject, &decision.reasons))?,
                "approve".to_owned(),
            ),
        };
        if !is_agent_channel(self.channel) {
            match self.asker.answer_as_owner(&ask_id, &option, None) {
                Ok(()) => return Ok(Consent::Caller { ask_id, option }),
                Err(r) if r.code == "answer-not-owner" => {}
                Err(r) => return Err(r),
            }
        }
        Err(Refusal::new(
            "merge-consent-missing",
            format!(
                "{} {} needs the owner's consent ({}); {ask_id} waits for an answer: at a terminal (fgos gate grant --ask {ask_id}), on the dashboard, or in the Claude AskUserQuestion prompt",
                subject.kind.as_str(),
                subject.reference,
                decision.reasons.join(", ")
            ),
        )
        .pending(&ask_id))
    }

    /// The gate state of every subject, or of those whose ref is `reference`. Display only.
    pub fn show(&self, reference: Option<&str>) -> Result<Vec<SubjectState>, Refusal> {
        let mut states = self.states(&self.events()?)?;
        if let Some(reference) = reference {
            states.retain(|s| s.reference == reference);
        }
        Ok(states)
    }
}
