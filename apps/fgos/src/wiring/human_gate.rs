//! `fgos gate <check|ask|grant|require|show|risk>`: the human gate door, served natively. The crate
//! `fgos-human-gate` owns every rule (decide, frame coverage, the projection, the refusals); this module wires its
//! ports: the door's Event Store stream (`StoreLogDoor::open_store`), the owner-question store through the questions
//! door (`Questions` over its own stream, the caller from Identity), the clock, and the policy (the project's
//! gate-bypass level and `riskPaths` classes). A refusal keeps its stable code
//! (`packages/human-gate/contracts/refusals.v1.json`) in the message and takes the exit status of the code's category.

use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome,
    OperationId, OperationProvider, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome, VerbAnswer,
};
use fgos_human_gate::decide::Verdict;
use fgos_human_gate::log::{GateLog, LoggedEvent, STREAM};
use fgos_human_gate::ops::{AskAnswer, Asker, Clock, Door, GrantTarget, LevelPolicy, Policy};
use fgos_human_gate::project::AskState;
use fgos_human_gate::risk::{classes_from_config, iron_law, risk_of, IronLaw, PathClass};
use fgos_human_gate::subject::{child_footprints, Facts, Subject, SubjectKind, WorkFacts};
use fgos_human_gate::Refusal;
use fgos_identity::shared::EntryLog;
use fgos_questions::caller::CallerSource;
use fgos_questions::store::{fold, LogOpener, State};
use fgos_questions::usecase::Questions;
use serde_json::{json, Value};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::OnceLock;

use super::portfolio::question_ports::IdentityCaller;
use super::questions::{HostFacts, HostLogOpener};

pub const READ_OPERATION_ID: &str = "gate.read";
pub const WRITE_OPERATION_ID: &str = "gate.write";

/// The sub-commands of `fgos gate`.
pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["check", "ask", "grant", "require", "show", "risk"];
/// The sub-commands that write the door's stream or the question store.
pub const WRITE_SUBCOMMANDS: &[&str] = &["check", "ask", "grant"];

const REFUSALS: &str = include_str!("../../../../packages/human-gate/contracts/refusals.v1.json");

const fn descriptor(
    id: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(id),
        operation_id: OperationId::from_static(id),
        component_class: Cow::Borrowed("human-gate"),
        mechanism: Cow::Borrowed("builtin"),
        lifecycle: ProviderLifecycle::Singleton,
        request_contract: ContractRef::from_static(request, "1.0.0"),
        outcome_contract: ContractRef::from_static(outcome, "1.0.0"),
        allowed_hosts: &["cli"],
        allowed_modes: &["sync"],
        capabilities: &[],
        replacement: None,
        concurrency: None,
        health: None,
    }
}

pub const READ_DESCRIPTOR: ProviderDescriptor =
    descriptor(READ_OPERATION_ID, "gate.read.request", "gate.read.outcome");
pub const WRITE_DESCRIPTOR: ProviderDescriptor = descriptor(
    WRITE_OPERATION_ID,
    "gate.write.request",
    "gate.write.outcome",
);

/// The operation a call of `sub` runs.
pub fn operation_for(sub: &str) -> &'static str {
    if WRITE_SUBCOMMANDS.contains(&sub) {
        WRITE_OPERATION_ID
    } else {
        READ_OPERATION_ID
    }
}

/// Whether a call reads a payload from stdin: one of its file flags is `-`.
pub fn reads_stdin(args: &[OsString]) -> bool {
    let call = crate::routing::Call::new(args);
    ["subject", "input", "paths"]
        .iter()
        .any(|flag| call.value(flag).ok().flatten().as_deref() == Some("-"))
}

const CHECK_USAGE: &str =
    "fgos gate check <id> --gate <contextApprove|validateApprove> [--artifact <path>] [--plan <path>] [--children <json>] [--cost <REVERSIBLE|EXPENSIVE>] | fgos gate check --subject <file|->";

/// One `fgos gate` call as the projector read it; the door checks it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GateRequest {
    /// The project the invocation doors resolved, or why there is none.
    pub root: Option<Result<PathBuf, String>>,
    pub sub: Option<String>,
    pub id: Option<String>,
    pub gate: Option<String>,
    pub artifact: Option<String>,
    pub plan: Option<String>,
    pub children: Option<String>,
    pub cost: Option<String>,
    pub subject: Option<String>,
    pub input: Option<String>,
    pub ask: Option<String>,
    pub option: Option<String>,
    pub source: Option<String>,
    pub work: Option<String>,
    pub case: Option<String>,
    pub pending: bool,
    pub paths: Option<String>,
    pub json: bool,
    pub stdin: Option<Vec<u8>>,
}

/// Reads a call of `gate` (`args[0]` is the verb). A bare value flag reads as absent, which the door refuses.
pub fn project_request(
    args: &[OsString],
    root: Result<PathBuf, String>,
    stdin: Option<Vec<u8>>,
) -> GateRequest {
    let call = crate::routing::Call::new(args);
    let value = |name: &str| call.value(name).ok().flatten().filter(|v| !v.is_empty());
    let switch = |name: &str| call.switch(name).unwrap_or(false);
    GateRequest {
        root: Some(root),
        sub: call.sub_word().map(str::to_owned),
        id: call.arguments().into_iter().next().or_else(|| value("id")),
        gate: value("gate"),
        artifact: value("artifact"),
        plan: value("plan"),
        children: value("children"),
        cost: value("cost"),
        subject: value("subject"),
        input: value("input"),
        ask: value("ask"),
        option: value("option"),
        source: value("source"),
        work: value("work"),
        case: value("case"),
        pending: switch("pending"),
        paths: value("paths"),
        json: switch("json"),
        stdin,
    }
}

// ---------------------------------------------------------------------------------------------
// Refusals

fn validation(sub: &str, message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", format!("gate {sub}: {}", message.into()))
}

/// The exit category a refusal code carries in the contract; a code it does not list is unexpected.
fn category_of(code: &str) -> &'static str {
    static CATEGORIES: OnceLock<Vec<(String, String)>> = OnceLock::new();
    let table = CATEGORIES.get_or_init(|| {
        let contract: Value = serde_json::from_str(REFUSALS).expect("refusals.v1.json is JSON");
        contract["refusals"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                Some((
                    r["code"].as_str()?.to_owned(),
                    r["category"].as_str()?.to_owned(),
                ))
            })
            .collect()
    });
    match table
        .iter()
        .find(|(known, _)| known == code)
        .map_or("unexpected", |(_, category)| category.as_str())
    {
        "precondition" => "precondition",
        "conflict" => "conflict",
        "validation" => "validation",
        "not-found" => "not-found",
        "corrupt-log" => "corrupt-log",
        "lock-timeout" => "lock-timeout",
        _ => "unexpected",
    }
}

fn refused(refusal: &Refusal) -> CategorisedRefusal {
    let category = category_of(&refusal.code);
    let message = format!("{} [{}]", refusal.detail, refusal.code);
    if category == "unexpected" {
        CategorisedRefusal::unexpected(message)
    } else {
        CategorisedRefusal::new(category, message)
    }
}

// ---------------------------------------------------------------------------------------------
// The ports

/// The door's log port over the Event Store stream `project:human-gate`.
struct HostGateLog(super::identity_log::StoreLog);

impl GateLog for HostGateLog {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        self.0
            .append(event_type, payload)
            .map_err(|r| Refusal::new(r.reason, r.detail))
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        let (envelopes, _) = self
            .0
            .envelopes()
            .map_err(|r| Refusal::new(r.reason, r.detail))?;
        Ok(envelopes
            .into_iter()
            .map(|e| LoggedEvent {
                event_type: e.event_type,
                payload: e.payload,
                writer: Some(e.src),
                origin: Some(e.origin),
            })
            .collect())
    }
}

fn passed(r: fgos_questions::Refusal) -> Refusal {
    Refusal::new(r.code, r.detail)
}

/// The door's asker port over the questions door, run as the calling process.
struct HostAsker<'a> {
    root: &'a Path,
    caller: IdentityCaller,
    writer: String,
}

impl HostAsker<'_> {
    fn with<T>(
        &self,
        f: impl FnOnce(&Questions<'_>) -> Result<T, fgos_questions::Refusal>,
    ) -> Result<T, Refusal> {
        let log = HostLogOpener::new(self.writer.clone())
            .open(self.root)
            .map_err(passed)?
            .ok_or_else(no_repository)?;
        let cache = self.root.join(".fgos").join("cache");
        let questions = Questions {
            log: log.as_ref(),
            caller: &self.caller,
            facts: &HostFacts,
            checkout: self.root,
            cache_dir: &cache,
        };
        f(&questions).map_err(passed)
    }
}

fn warn(warning: Option<String>) {
    if let Some(warning) = warning {
        eprintln!("fgos: warning: {warning}");
    }
}

impl Asker for HostAsker<'_> {
    fn ask(&self, input: &Value) -> Result<String, Refusal> {
        self.with(|q| q.ask(input)).map(|done| {
            warn(done.warning);
            done.value
        })
    }

    fn answer_as_owner(&self, id: &str, option: &str, source: Option<&str>) -> Result<(), Refusal> {
        self.with(|q| q.answer(id, Some(option), None, source))
            .map(|done| warn(done.warning))
    }

    fn answers(&self, ids: &[String]) -> Result<Vec<AskAnswer>, Refusal> {
        let log = HostLogOpener::reader()
            .open(self.root)
            .map_err(passed)?
            .ok_or_else(no_repository)?;
        let fold = fold(&log.read().map_err(passed)?);
        Ok(ids
            .iter()
            .filter_map(|id| {
                let question = fold.get(id)?;
                let state = match question.state {
                    // A default applied at a deadline is never a human's consent: the ask stays pending and an
                    // answer is still accepted.
                    State::Open | State::Defaulted => AskState::Open,
                    State::Cancelled => AskState::Closed,
                    State::Answered | State::Acked => {
                        let answer = question.answer.as_ref()?;
                        AskState::Answered {
                            option: answer.option.clone(),
                            via: answer.via.clone(),
                            external: answer.answerer.is_some(),
                            at: answer.answered_at.clone(),
                        }
                    }
                };
                Some(AskAnswer {
                    ask_id: id.clone(),
                    state,
                })
            })
            .collect())
    }
}

fn no_repository() -> Refusal {
    Refusal::new(
        "event-store-no-repository",
        "there is no repository to hold the gate's stream",
    )
}

struct HostClock;

impl Clock for HostClock {
    fn now(&self) -> String {
        fgos_identity::text::iso_utc_now()
    }
}

/// The policy of the project: its gate-bypass level and its `riskPaths` classes.
fn project_policy(root: &Path) -> LevelPolicy {
    LevelPolicy {
        level: super::gate_level::read_level(root),
        classes: risk_classes(root),
    }
}

/// `riskPaths.classes` of the project's effective config; none when the config is refused.
fn risk_classes(root: &Path) -> Vec<PathClass> {
    fgos_config::machine::project_snapshot(root, |name| std::env::var(name).ok())
        .map(|snapshot| classes_from_config(&snapshot.value))
        .unwrap_or_default()
}

/// The caller of this process, as Identity knows it.
fn process_caller() -> IdentityCaller {
    IdentityCaller {
        state_root: fgos_holder_lock::state_root().0,
        pid: std::process::id(),
        pane: None,
    }
}

/// The door's stream of the clone at `root`, written as `writer`.
fn open_log(root: &Path, writer: &str) -> Result<HostGateLog, Refusal> {
    super::identity_log::StoreLogDoor
        .open_store(root, writer, STREAM)
        .map_err(|r| Refusal::new(r.reason, r.detail))?
        .map(HostGateLog)
        .ok_or_else(no_repository)
}

// ---------------------------------------------------------------------------------------------
// Inputs

/// The bytes of a file flag: the file, or stdin for `-`.
fn payload(
    request: &GateRequest,
    sub: &str,
    flag: &str,
    value: &str,
) -> Result<Vec<u8>, CategorisedRefusal> {
    if value == "-" {
        return request
            .stdin
            .clone()
            .ok_or_else(|| validation(sub, format!("--{flag} - needs a payload on stdin")));
    }
    std::fs::read(value).map_err(|e| validation(sub, format!("cannot read --{flag} {value}: {e}")))
}

fn json_of(bytes: &[u8], sub: &str, what: &str) -> Result<Value, CategorisedRefusal> {
    serde_json::from_slice(bytes).map_err(|e| validation(sub, format!("{what} is not JSON ({e})")))
}

/// The subject of a call: `--subject <file|->` (with `--input -` too, stdin is `{subject, input}`).
fn subject_of(request: &GateRequest, sub: &str) -> Result<Subject, CategorisedRefusal> {
    let flag = request
        .subject
        .as_deref()
        .ok_or_else(|| validation(sub, "--subject <file|-> is required"))?;
    let mut value = json_of(&payload(request, sub, "subject", flag)?, sub, "the subject")?;
    if flag == "-" && request.input.as_deref() == Some("-") {
        value = value["subject"].take();
    }
    Subject::parse(&value).map_err(|r| refused(&r))
}

/// The question of `ask`: `--input <file|->`.
fn question_of(request: &GateRequest) -> Result<Value, CategorisedRefusal> {
    let flag = request
        .input
        .as_deref()
        .ok_or_else(|| validation("ask", "--input <file|-> is required"))?;
    let value = json_of(
        &payload(request, "ask", "input", flag)?,
        "ask",
        "the question",
    )?;
    let mut question = if flag == "-" && request.subject.as_deref() == Some("-") {
        value["input"].clone()
    } else {
        value
    };
    let object = question
        .as_object_mut()
        .ok_or_else(|| validation("ask", "the question is not a JSON object"))?;
    object.entry("migrated").or_insert(json!(false));
    Ok(question)
}

/// The item `id` of the Work view the project's main checkout holds, or `None`.
fn work_item(root: &Path, id: &str) -> Option<Value> {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let state = fgos_work_state::WorkSource::read_state_json(&main)?;
    state["work"].get(id).cloned()
}

fn unknown_item(sub: &str, id: &str) -> CategorisedRefusal {
    validation(sub, format!("no work item \"{id}\" (work-item-unknown)"))
}

/// A `work:` subject must name an item the Work view holds.
fn check_work_ref(root: &Path, subject: &Subject, sub: &str) -> Result<(), CategorisedRefusal> {
    if let Some(rest) = subject.reference.strip_prefix("work:") {
        let id = rest.split('#').next().unwrap_or(rest);
        if work_item(root, id).is_none() {
            return Err(unknown_item(sub, id));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// The sub-commands

/// `check --subject`: the consent of a merge about to run, on its real diff and digest (`Door::merge_consent`).
fn check_merge(
    request: &GateRequest,
    root: &Path,
    door: &Door<'_>,
) -> Result<Value, CategorisedRefusal> {
    if request.id.is_some() || request.gate.is_some() {
        return Err(validation(
            "check",
            format!("give either <id> --gate or --subject, not both: {CHECK_USAGE}"),
        ));
    }
    let subject = subject_of(request, "check")?;
    if subject.kind != SubjectKind::Merge {
        return Err(refused(&Refusal::new(
            "subject-invalid",
            format!(
                "check --subject takes a merge subject, got {}; a skill gate is checked with <id> --gate",
                subject.kind.as_str()
            ),
        )));
    }
    check_work_ref(root, &subject, "check")?;
    let consent = door.merge_consent(&subject).map_err(|r| refused(&r))?;
    Ok(json!({ "consent": consent }))
}

/// `check`: the skill gates' decision; an `auto` is recorded as a policy grant when the store takes it. With
/// `--subject`, a merge's consent instead (`check_merge`).
fn check(request: &GateRequest, root: &Path, door: &Door<'_>) -> Result<Value, CategorisedRefusal> {
    if request.subject.is_some() {
        return check_merge(request, root, door);
    }
    let refuse = |m: &str| validation("check", m);
    let id = request
        .id
        .as_deref()
        .ok_or_else(|| refuse(&format!("an item id is required: {CHECK_USAGE}")))?;
    let gate = request
        .gate
        .as_deref()
        .ok_or_else(|| refuse("--gate <contextApprove|validateApprove> is required"))?;
    let kind = SubjectKind::from_gate(gate).ok_or_else(|| {
        refuse(&format!(
            "--gate must be \"contextApprove\" or \"validateApprove\", got \"{gate}\""
        ))
    })?;
    let read_text = |path: &str, flag: &str| {
        std::fs::read_to_string(path).map_err(|e| {
            CategorisedRefusal::unexpected(format!("gate check: cannot read --{flag} {path}: {e}"))
        })
    };
    let mut subject = Subject::new(kind, format!("work:{id}#{gate}"));
    let mut child_writes = Vec::new();
    match kind {
        SubjectKind::Plan => {
            let path = request
                .plan
                .as_deref()
                .ok_or_else(|| refuse("--gate validateApprove requires --plan <path>"))?;
            subject.hint.plan_text = Some(read_text(path, "plan")?);
            if let Some(children) = &request.children {
                let parsed: Value = serde_json::from_str(children)
                    .map_err(|e| refuse(&format!("--children is not valid JSON: {e}")))?;
                child_writes = child_footprints(&parsed);
            }
            subject.hint.cost = Some(request.cost.clone().ok_or_else(|| {
                refuse("--gate validateApprove requires --cost <REVERSIBLE|EXPENSIVE>")
            })?);
        }
        _ => {
            let path = request
                .artifact
                .as_deref()
                .ok_or_else(|| refuse("--gate contextApprove requires --artifact <path>"))?;
            subject.hint.artifact_text = Some(read_text(path, "artifact")?);
        }
    }
    let item = work_item(root, id).ok_or_else(|| unknown_item("check", id))?;
    let work = WorkFacts::from_item(&item);
    // What the step will write: the item's footprint and, at the plan gate, each child's.
    for path in work.footprint.iter().chain(&child_writes) {
        if !subject.facts.writes.contains(path) {
            subject.facts.writes.push(path.clone());
        }
    }
    subject.hint.work = Some(work);
    // The decision is the answer; its record is a policy grant a later `require` reads. A store that refuses the
    // record (no Event Store in this clone) leaves the answer standing and says so.
    let (decision, recorded) = match door.decide(&subject) {
        Ok(decision) => (decision, Value::Bool(true)),
        Err(refusal) => {
            let decision = door.policy.decide(&subject);
            let recorded = decision.decision == Verdict::Auto;
            if recorded {
                eprintln!("fgos: warning: the policy grant was not recorded: {refusal}");
            }
            (decision, Value::Bool(false))
        }
    };
    let mut answer = json!({
        "decision": decision.decision,
        "reasons": decision.reasons,
    });
    if decision.decision == Verdict::Auto {
        answer["recorded"] = recorded;
    }
    Ok(answer)
}

fn present(request: &GateRequest, data: Value, text: String) -> VerbAnswer {
    VerbAnswer {
        data,
        exit: 0,
        text: (!request.json).then(|| format!("{text}\n")),
    }
}

/// Runs one call with the door wired to the real stores, as the calling process.
fn run(request: &GateRequest) -> Result<Box<dyn std::any::Any + Send>, CategorisedRefusal> {
    let sub = request.sub.clone().unwrap_or_default();
    if !AVAILABLE_SUBCOMMANDS.contains(&sub.as_str()) {
        return Err(CategorisedRefusal::new(
            "validation",
            format!(
                "unknown gate subcommand \"{sub}\". Available: {}",
                AVAILABLE_SUBCOMMANDS.join(", ")
            ),
        ));
    }
    let root = match &request.root {
        Some(Ok(root)) => root.clone(),
        Some(Err(e)) => {
            return Err(CategorisedRefusal::new(
                "precondition",
                format!("gate {sub}: {e}"),
            ))
        }
        None => {
            return Err(CategorisedRefusal::new(
                "precondition",
                format!("gate {sub}: no project"),
            ))
        }
    };
    let policy = project_policy(&root);
    if sub == "risk" {
        let flag = request
            .paths
            .as_deref()
            .ok_or_else(|| validation("risk", "--paths <file|-> is required"))?;
        let value = json_of(&payload(request, "risk", "paths", flag)?, "risk", "--paths")?;
        let paths: Vec<String> = serde_json::from_value(value)
            .map_err(|_| validation("risk", "--paths must be a JSON array of paths"))?;
        let risk = serde_json::to_value(risk_of(&paths, &policy.classes)).unwrap_or_default();
        let text = format!("risk: {}", risk["riskClass"].as_str().unwrap_or("low"));
        return Ok(Box::new(present(request, risk, text)));
    }
    // A write is recorded as the caller's session; a caller Identity cannot name writes nothing.
    let caller = process_caller();
    let writer = if WRITE_SUBCOMMANDS.contains(&sub.as_str()) {
        Some(caller.caller().map(|c| c.session_id).map_err(passed))
    } else {
        None
    };
    let log = match &writer {
        None => open_log(&root, "human-gate-reader"),
        Some(Ok(writer)) => open_log(&root, writer),
        Some(Err(refusal)) => Err(refusal.clone()),
    };
    let asker = HostAsker {
        root: &root,
        caller,
        writer: writer.and_then(Result::ok).unwrap_or_default(),
    };
    let channel = fgos_human_gate::channel::caller_channel();
    let log: Box<dyn GateLog> = match log {
        Ok(log) => Box::new(log),
        // A skill gate's `check` answers without a store; every other call needs it.
        Err(refusal) if sub != "check" || request.subject.is_some() => {
            return Err(refused(&refusal))
        }
        Err(refusal) => Box::new(Unavailable(refusal)),
    };
    let door = Door {
        log: log.as_ref(),
        asker: &asker,
        clock: &HostClock,
        policy: &policy,
        channel: channel.as_deref(),
    };
    let pass = |r: Refusal| refused(&r);
    match sub.as_str() {
        "check" => Ok(Box::new(JsonOutcome(check(request, &root, &door)?))),
        "ask" => {
            let subject = subject_of(request, "ask")?;
            check_work_ref(&root, &subject, "ask")?;
            let question = question_of(request)?;
            let id = door.ask(&subject, &question).map_err(pass)?;
            let labels: Vec<&str> = question["parts"]["options"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|option| option["label"].as_str())
                .collect();
            let text = format!(
                "{id}\nanswer it at a terminal (fgos gate grant --ask {id}), on the dashboard, or in the Claude AskUserQuestion prompt: put [{id}] in the question text and offer these option labels exactly: {}",
                labels.join(" | ")
            );
            Ok(Box::new(present(request, json!({ "askId": id }), text)))
        }
        "grant" => {
            if let Some(source) = &request.source {
                if !source.starts_with(fgos_human_gate::channel::GATEWAY_PREFIX) {
                    return Err(refused(&Refusal::new(
                        "source-not-allowed",
                        format!("--source takes only gateway:<caller>, got {source:?}"),
                    )));
                }
            }
            let subject;
            let target = match (&request.ask, &request.subject) {
                (Some(ask), None) => GrantTarget::Ask(ask),
                (None, Some(_)) => {
                    subject = subject_of(request, "grant")?;
                    check_work_ref(&root, &subject, "grant")?;
                    GrantTarget::Subject(&subject)
                }
                _ => {
                    return Err(validation(
                        "grant",
                        "give exactly one of --ask <q-id> and --subject <file|->",
                    ))
                }
            };
            let granted = door
                .grant(target, request.option.as_deref(), request.source.as_deref())
                .map_err(pass)?;
            let text = format!("granted {} ({})", granted.ask_id, granted.option);
            Ok(Box::new(present(request, json!(granted), text)))
        }
        "require" => {
            let subject = subject_of(request, "require")?;
            let grant = door.require(&subject).map_err(pass)?;
            let text = format!("granted: {} {}", subject.kind.as_str(), subject.reference);
            Ok(Box::new(present(request, json!({ "grant": grant }), text)))
        }
        _ => {
            let mut states = door.show(None).map_err(pass)?;
            if let Some(id) = &request.work {
                let (exact, anchored) = (format!("work:{id}"), format!("work:{id}#"));
                states.retain(|s| s.reference == exact || s.reference.starts_with(&anchored));
            }
            if let Some(run) = &request.case {
                let anchored = format!("case:{run}#");
                states.retain(|s| s.reference.starts_with(&anchored));
            }
            if request.pending {
                states.retain(|s| !s.pending.is_empty());
            }
            let lines: Vec<String> = states
                .iter()
                .map(|s| {
                    format!(
                        "{} {}  pending: {}  grants: {}  declines: {}",
                        s.kind.as_str(),
                        s.reference,
                        s.pending
                            .iter()
                            .map(|p| p.ask_id.as_str())
                            .collect::<Vec<_>>()
                            .join(","),
                        s.grants.len(),
                        s.declines.len()
                    )
                })
                .collect();
            let text = if lines.is_empty() {
                "no gate state".to_owned()
            } else {
                lines.join("\n")
            };
            Ok(Box::new(present(
                request,
                json!({ "subjects": states }),
                text,
            )))
        }
    }
}

/// The door of the project at `root`, asked in process as the calling process: `require` reads, `grant` writes as the
/// caller's session. The Workflow's gate answers ask it here instead of through a nested `fgos gate`.
fn with_door<T>(
    root: &Path,
    write: bool,
    f: impl FnOnce(&Door<'_>) -> Result<T, Refusal>,
) -> Result<T, Refusal> {
    let caller = process_caller();
    let writer = if write {
        caller.caller().map(|c| c.session_id).map_err(passed)?
    } else {
        String::new()
    };
    let log = open_log(root, if write { &writer } else { "human-gate-reader" })?;
    let asker = HostAsker {
        root,
        caller,
        writer,
    };
    let policy = project_policy(root);
    let channel = fgos_human_gate::channel::caller_channel();
    f(&Door {
        log: &log,
        asker: &asker,
        clock: &HostClock,
        policy: &policy,
        channel: channel.as_deref(),
    })
}

/// `gate require` of `subject` in process: the grant covering it, or the door's refusal.
pub(crate) fn require_subject(root: &Path, subject: &Value) -> Result<Value, Refusal> {
    let subject = Subject::parse(subject)?;
    with_door(root, false, |door| door.require(&subject)).map(|grant| json!(grant))
}

/// `gate grant --subject` in process as the calling process: the q- id the grant was recorded under. The door
/// refuses a caller with an agent CLI among its ancestors (`answer-not-owner`).
pub(crate) fn grant_subject(root: &Path, subject: &Value) -> Result<String, Refusal> {
    let subject = Subject::parse(subject)?;
    with_door(root, true, |door| {
        door.grant(GrantTarget::Subject(&subject), None, None)
    })
    .map(|g| g.ask_id)
}

/// The merge subject of a branch about to land on the trunk, from the facts of its own diff. Its ref names the branch
/// in the Work ref form (every character a ref segment does not take reads `-`); the digest binds a grant to this
/// diff, so two branches whose names read the same never share one.
pub(crate) fn land_subject(
    branch: &str,
    writes: &[String],
    deletes: &[String],
    changed_lines: u64,
    digest: &str,
) -> Subject {
    let name: String = branch
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    Subject {
        facts: Facts {
            writes: writes.to_vec(),
            deletes: deletes.to_vec(),
            size_lines: Some(changed_lines),
            ..Facts::default()
        },
        digest: Some(digest.to_owned()),
        ..Subject::new(SubjectKind::Merge, format!("work:{name}"))
    }
}

/// `ironLaw.level` of the project's effective config; none when it is unset or the config is refused.
fn iron_law_level(root: &Path) -> Option<String> {
    fgos_config::machine::project_snapshot(root, |name| std::env::var(name).ok())
        .ok()
        .and_then(|snapshot| {
            snapshot.value["ironLaw"]["level"]
                .as_str()
                .map(str::to_owned)
        })
}

/// The trunk boundary of a land, asked in process as the calling process: the Iron Law on the paths `subject` writes
/// and deletes (`acknowledge_iron_law` is the caller's word that the failing test came first), then the door's
/// consent to the merge (`Door::merge_consent`). A policy answer the store cannot record still stands, as it does
/// for a skill gate.
pub(crate) fn land_consent(
    root: &Path,
    subject: &Subject,
    acknowledge_iron_law: bool,
) -> Result<(), Refusal> {
    let policy = project_policy(root);
    let facts = &subject.facts;
    let paths: Vec<String> = facts.writes.iter().chain(&facts.deletes).cloned().collect();
    let risk = risk_of(&paths, &policy.classes);
    let what = format!("land of {}", subject.reference);
    match iron_law(&risk, iron_law_level(root).as_deref(), acknowledge_iron_law) {
        IronLaw::Clear => {}
        IronLaw::Acknowledged => eprintln!(
            "fgos: {what}: Iron Law acknowledged with --acknowledge-iron-law. {}",
            risk.iron_law_matches()
        ),
        IronLaw::Warned => eprintln!(
            "fgos: warning: {what} trips the Iron Law, proceeding at ironLaw.level = \"warn\". {}",
            risk.iron_law_matches()
        ),
        IronLaw::Refused => {
            return Err(Refusal::new(
                "iron-law-unacknowledged",
                format!(
                    "{what} trips the Iron Law: a failing test must precede this change before it can land. {} Re-run with --acknowledge-iron-law to confirm the failing-test-first proof and proceed.",
                    risk.iron_law_matches()
                ),
            ))
        }
    }
    match with_door(root, true, |door| door.merge_consent(subject)) {
        Ok(_) => Ok(()),
        Err(refusal) if policy.decide(subject).decision == Verdict::Auto => {
            eprintln!("fgos: warning: the policy grant was not recorded: {refusal}");
            Ok(())
        }
        Err(refusal) => Err(refusal),
    }
}

/// A log for a clone with no store: reads empty, refuses appends with the reason the store gave.
struct Unavailable(Refusal);

impl GateLog for Unavailable {
    fn append(&self, _event_type: &str, _payload: Value) -> Result<(), Refusal> {
        Err(self.0.clone())
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        Ok(Vec::new())
    }
}

/// The provider of the two operations.
pub struct GateProvider {
    descriptor: ProviderDescriptor,
}

impl GateProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for GateProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{}.invoked", self.descriptor.operation_id));
            let request = request.input.downcast_ref::<GateRequest>().ok_or_else(|| {
                ProviderError::SemanticValidation("input is not GateRequest".into())
            })?;
            let output: Box<dyn std::any::Any + Send> = match run(request) {
                Ok(answer) => answer,
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                output,
            ))
        })
    }
}
