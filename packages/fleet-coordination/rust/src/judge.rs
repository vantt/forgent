//! The ordered judgement of one request. [`admit`] judges what the request says; [`judge`] judges it against the
//! facts of this machine. That the sending machine is a confirmed one is message-bus's proof, made before both.

use crate::declare::{is_id, Catalog, Kind};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// One refusal word per step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    BadRequest,
    NotListed,
    WrongChannel,
    BadFields,
    BadId,
    NoProject,
    CommandsOff,
    PlanNotApproved,
    NotAPlan,
    Held,
    NotAdmitted,
    FactUnknown,
    Expired,
}

impl Refusal {
    pub fn word(self) -> &'static str {
        match self {
            Refusal::BadRequest => "bad-request",
            Refusal::NotListed => "not-listed",
            Refusal::WrongChannel => "wrong-channel",
            Refusal::BadFields => "bad-fields",
            Refusal::BadId => "bad-id",
            Refusal::NoProject => "no-project",
            Refusal::CommandsOff => "commands-off",
            Refusal::PlanNotApproved => "plan-not-approved",
            Refusal::NotAPlan => "not-a-plan",
            Refusal::Held => "held",
            Refusal::NotAdmitted => "not-admitted",
            Refusal::FactUnknown => "fact-unknown",
            Refusal::Expired => "expired",
        }
    }
}

/// A request that is declared, listed, on its channel and well formed.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub call_id: String,
    /// The machine message-bus proved, never one the body names.
    pub sender: String,
    pub requested_by: String,
    pub op: String,
    pub kind: Kind,
    pub args: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Body {
    op: String,
    args: BTreeMap<String, Value>,
    requested_by: String,
}

/// Whether a delivered body is a reply: a request body refuses the field.
pub fn is_reply(body: &Value) -> bool {
    body.get("answer").is_some()
}

fn is_role(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b':' | b'_' | b'-'))
}

/// The steps that need only the request: listed, kind of the channel, exact fields, closed id and sender shapes.
/// `is_machine_id` is identity's one check of a machine id, passed in by the composition root: identity is
/// infrastructure, which this domain crate does not depend on.
pub fn admit(
    catalog: &Catalog,
    channel: Kind,
    call_id: &str,
    sender: &str,
    body: &Value,
    is_machine_id: fn(&str) -> bool,
) -> Result<Request, Refusal> {
    let body = Body::deserialize(body).map_err(|_| Refusal::BadRequest)?;
    if !is_role(&body.requested_by) {
        return Err(Refusal::BadRequest);
    }
    let operation = catalog.callable(&body.op).ok_or(Refusal::NotListed)?;
    if operation.kind != channel {
        return Err(Refusal::WrongChannel);
    }
    if body.args.len() != operation.args.len() {
        return Err(Refusal::BadFields);
    }
    let mut args = BTreeMap::new();
    for arg in &operation.args {
        let value = body
            .args
            .get(&arg.name)
            .and_then(Value::as_str)
            .filter(|value| arg.kind.admits(value))
            .ok_or(Refusal::BadFields)?;
        args.insert(arg.name.clone(), value.to_owned());
    }
    // A machine id also makes a valid ticket role, `head:fleet-<machine>`.
    if !is_id(call_id) || !is_machine_id(sender) {
        return Err(Refusal::BadId);
    }
    Ok(Request {
        call_id: call_id.to_owned(),
        sender: sender.to_owned(),
        requested_by: body.requested_by,
        op: body.op,
        kind: operation.kind,
        args,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    Draft,
    Ready,
    Running,
    Done,
}

/// What `session start` itself would bind the head to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundTask {
    Plan,
    Other,
}

/// The facts of a remote start; `None` is a fact that could not be read.
#[derive(Debug, Clone, Copy, Default)]
pub struct StartFacts {
    pub plan_status: Option<PlanStatus>,
    pub bound_task: Option<BoundTask>,
    pub held: Option<bool>,
    /// Whether an automatic start of this plan would be admitted on this machine now.
    pub auto_start_admitted: Option<bool>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Facts {
    pub project_present: bool,
    /// The machine's own switch; a query does not read it.
    pub commands_enabled: bool,
    /// Whether this machine already claimed this (sender, call id).
    pub claimed: bool,
    pub start: StartFacts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Run,
    /// The command was claimed before: answer its ticket, run nothing.
    Repeat,
    Refuse(Refusal),
}

pub const START: &str = "session-host.start";

pub fn judge(request: &Request, facts: &Facts) -> Verdict {
    if !facts.project_present {
        return Verdict::Refuse(Refusal::NoProject);
    }
    if request.kind == Kind::Query {
        return Verdict::Run;
    }
    if !facts.commands_enabled {
        return Verdict::Refuse(Refusal::CommandsOff);
    }
    if facts.claimed {
        return Verdict::Repeat;
    }
    if request.op == START {
        let persona = request.args.get("persona").map(String::as_str);
        if let Err(refusal) = start(persona.unwrap_or_default(), &facts.start) {
            return Verdict::Refuse(refusal);
        }
    }
    Verdict::Run
}

/// A remote start is never a person's override: a lead or planner only for a real unfinished plan, a lead only for
/// an approved one that an automatic start would take now; none of the three past a hold.
fn start(persona: &str, facts: &StartFacts) -> Result<(), Refusal> {
    let not_held = || match facts.held {
        Some(false) => Ok(()),
        Some(true) => Err(Refusal::Held),
        None => Err(Refusal::FactUnknown),
    };
    match persona {
        "lead" => {
            match facts.plan_status {
                Some(PlanStatus::Ready | PlanStatus::Running) => {}
                Some(_) => return Err(Refusal::PlanNotApproved),
                None => return Err(Refusal::FactUnknown),
            }
            not_held()?;
            match facts.auto_start_admitted {
                Some(true) => Ok(()),
                Some(false) => Err(Refusal::NotAdmitted),
                None => Err(Refusal::FactUnknown),
            }
        }
        "planner" => {
            match (facts.bound_task, facts.plan_status) {
                (Some(BoundTask::Other), _) | (_, Some(PlanStatus::Done)) => {
                    return Err(Refusal::NotAPlan)
                }
                (Some(BoundTask::Plan), Some(_)) => {}
                _ => return Err(Refusal::FactUnknown),
            }
            not_held()
        }
        "shaper" => not_held(),
        _ => Ok(()),
    }
}

/// What this machine knows of whoever runs `fleet start|stop`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sender<'a> {
    /// The head role the host set, `head:<persona>-<name>` or a short role; `None` for no head.
    pub head_role: Option<&'a str>,
    /// An agent session id is in the environment.
    pub agent_session: bool,
    /// An agent CLI is among the caller's ancestors.
    pub agent_ancestor: bool,
    /// The verb runs for an agent channel of the gateway.
    pub agent_channel: bool,
}

/// Who may order another machine: a supervisor or secretary head, or the owner, who is no head and no agent.
/// This guards against mistakes, not a hostile local process, which the design trusts.
pub fn may_order(sender: &Sender<'_>) -> bool {
    match sender.head_role {
        Some(role) => role
            .strip_prefix("head:")
            .and_then(|rest| rest.split_once('-'))
            .is_some_and(|(persona, _)| matches!(persona, "supervisor" | "secretary")),
        None => !(sender.agent_session || sender.agent_ancestor || sender.agent_channel),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SENDER: &str = "fg-server-abc123";

    fn known(sender: &str) -> bool {
        sender == SENDER
    }

    fn ask(channel: Kind, body: Value) -> Result<Request, Refusal> {
        admit(&Catalog::built_in(), channel, "c-1", SENDER, &body, known)
    }

    fn start_body(persona: &str) -> Value {
        json!({"op": START, "args": {"persona": persona, "name": "x"}, "requestedBy": "head:supervisor-main"})
    }

    #[test]
    fn a_request_is_refused_by_the_first_step_it_fails_with_that_steps_word() {
        let query = |op: &str, args: Value| json!({"op": op, "args": args, "requestedBy": "owner"});
        let cases = [
            (Kind::Query, json!({"op": "x"}), Refusal::BadRequest),
            (
                Kind::Query,
                json!({"op": "supervision.room", "args": {}, "requestedBy": "owner", "answer": "done"}),
                Refusal::BadRequest,
            ),
            (
                Kind::Query,
                query("config.patch", json!({})),
                Refusal::NotListed,
            ),
            (Kind::Query, start_body("lead"), Refusal::WrongChannel),
            (
                Kind::Command,
                query("supervision.room", json!({})),
                Refusal::WrongChannel,
            ),
            (
                Kind::Query,
                query("supervision.room", json!({"x": "y"})),
                Refusal::BadFields,
            ),
            (
                Kind::Query,
                query("session-host.ticket", json!({})),
                Refusal::BadFields,
            ),
            (
                Kind::Query,
                query("session-host.ticket", json!({"id": "../x"})),
                Refusal::BadFields,
            ),
            (
                Kind::Query,
                query("session-host.ticket", json!({"id": 1})),
                Refusal::BadFields,
            ),
            (Kind::Command, start_body("worker"), Refusal::BadFields),
        ];
        for (channel, body, want) in cases {
            assert_eq!(ask(channel, body.clone()), Err(want), "{body}");
        }
        let body = query("supervision.room", json!({}));
        let catalog = Catalog::built_in();
        for (id, sender) in [(".c", SENDER), ("a/b", SENDER), ("c", "Not A Machine")] {
            assert_eq!(
                admit(&catalog, Kind::Query, id, sender, &body, known),
                Err(Refusal::BadId)
            );
        }
        assert!(is_reply(&json!({"id": "c", "answer": "done"})) && !is_reply(&body));
    }

    #[test]
    fn a_command_needs_the_switch_runs_once_and_a_query_needs_neither() {
        let command = ask(Kind::Command, start_body("secretary")).unwrap();
        let mut facts = Facts::default();
        assert_eq!(judge(&command, &facts), Verdict::Refuse(Refusal::NoProject));
        facts.project_present = true;
        assert_eq!(
            judge(&command, &facts),
            Verdict::Refuse(Refusal::CommandsOff)
        );
        facts.commands_enabled = true;
        assert_eq!(judge(&command, &facts), Verdict::Run);
        facts.claimed = true;
        assert_eq!(judge(&command, &facts), Verdict::Repeat);
        let query = ask(
            Kind::Query,
            json!({"op": "supervision.room", "args": {}, "requestedBy": "owner"}),
        )
        .unwrap();
        facts.commands_enabled = false;
        assert_eq!(judge(&query, &facts), Verdict::Run);
    }

    // The verb's own guard: a permission row binds heads only, and the owner's case cannot be run by a test that
    // itself runs under an agent CLI.
    #[test]
    fn only_a_supervisor_or_secretary_head_and_the_owner_may_order_another_machine() {
        let head = |role| Sender {
            head_role: Some(role),
            ..Sender::default()
        };
        for role in ["head:supervisor-main", "head:secretary-miu"] {
            assert!(may_order(&head(role)), "{role}");
        }
        for role in [
            "head:lead-p-x",
            "head:planner-p-x",
            "head:shaper-a",
            "head:coach-a",
            "lead:MAIL",
            "head:supervisor",
        ] {
            assert!(!may_order(&head(role)), "{role}");
        }
        assert!(may_order(&Sender::default()));
        let session = Sender {
            agent_session: true,
            ..Sender::default()
        };
        let ancestor = Sender {
            agent_ancestor: true,
            ..Sender::default()
        };
        let channel = Sender {
            agent_channel: true,
            ..Sender::default()
        };
        for sender in [session, ancestor, channel] {
            assert!(!may_order(&sender), "{sender:?}");
        }
    }

    #[test]
    fn a_remote_start_passes_no_hold_and_takes_only_what_the_plan_rules_admit() {
        use PlanStatus::*;
        let facts = |status, task, held, admitted| StartFacts {
            plan_status: status,
            bound_task: task,
            held,
            auto_start_admitted: admitted,
        };
        let plan = Some(BoundTask::Plan);
        let (no, yes) = (Some(false), Some(true));
        let cases = [
            ("lead", facts(Some(Ready), plan, no, yes), Ok(())),
            ("lead", facts(Some(Running), plan, no, yes), Ok(())),
            (
                "lead",
                facts(Some(Draft), plan, no, yes),
                Err(Refusal::PlanNotApproved),
            ),
            (
                "lead",
                facts(Some(Done), plan, no, yes),
                Err(Refusal::PlanNotApproved),
            ),
            (
                "lead",
                facts(None, plan, no, yes),
                Err(Refusal::FactUnknown),
            ),
            (
                "lead",
                facts(Some(Ready), plan, yes, yes),
                Err(Refusal::Held),
            ),
            (
                "lead",
                facts(Some(Ready), plan, no, no),
                Err(Refusal::NotAdmitted),
            ),
            (
                "lead",
                facts(Some(Ready), plan, no, None),
                Err(Refusal::FactUnknown),
            ),
            ("planner", facts(Some(Draft), plan, no, None), Ok(())),
            (
                "planner",
                facts(Some(Done), plan, no, None),
                Err(Refusal::NotAPlan),
            ),
            (
                "planner",
                facts(None, Some(BoundTask::Other), no, None),
                Err(Refusal::NotAPlan),
            ),
            (
                "planner",
                facts(None, None, no, None),
                Err(Refusal::FactUnknown),
            ),
            (
                "planner",
                facts(Some(Draft), plan, yes, None),
                Err(Refusal::Held),
            ),
            ("shaper", facts(None, None, no, None), Ok(())),
            (
                "shaper",
                facts(None, None, None, None),
                Err(Refusal::FactUnknown),
            ),
            ("coach", facts(None, None, None, None), Ok(())),
        ];
        for (persona, facts, want) in cases {
            assert_eq!(start(persona, &facts), want, "{persona} {facts:?}");
        }
    }
}
