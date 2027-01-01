//! The host provider behind `fgos questions [list] [--all] [--answered]`, `show`, `ask`, `answer`, `ack` and
//! `cancel`. The crate `fgos-questions` owns every rule (shape, ref, who may answer or close, the fold); this module
//! wires its ports: the stream of owner questions in the Store (`StoreLogDoor::open_stream`), the caller from
//! Identity, and the open gates of the Workflow cases.
//!
//! The list prints what waits for the owner first ("needs you: N"), then one line per question, then the Work
//! section (the open Workflow gates). The Work section is fail-open: when it cannot be read the list says
//! `work-sources: unavailable <reason>` and still exits 0 with the store's questions. A refusal of the crate keeps its stable code
//! (`packages/questions/contracts/refusals.v1.json`) in the message and takes the exit status of the code's category.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::OnceLock;

use super::portfolio::question_ports::IdentityCaller;
use super::store_host::kept_rules::{kept_question, QUESTIONS_FOLD};
pub(crate) use super::supervision::now_ms;
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_identity::shared::EntryLog;
use fgos_questions::caller::CallerSource;
use fgos_questions::record::STREAM;
use fgos_questions::store::{Fold, LogOpener, LoggedEvent, Question, QuestionLog, State};
use fgos_questions::usecase::{shown_label, shown_options, Done, Questions, ShownOption, Which};
use fgos_questions::Refusal;
use fgos_store_core::state::{FieldValue, Query};
use serde_json::{json, Value};

pub const READ_OPERATION_ID: &str = "questions.read";
pub const WRITE_OPERATION_ID: &str = "questions.write";

/// The sub-commands of the verb. A call with none is `list`.
pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["list", "show", "ask", "answer", "ack", "cancel"];
/// The sub-command a call without one runs.
pub const DEFAULT_SUBCOMMAND: &str = "list";

/// The write sub-commands: the ones the invocation doors count as writing the shared store.
pub const WRITE_SUBCOMMANDS: &[&str] = &["ask", "answer", "ack", "cancel"];

/// How many characters of a gate's question the list shows; `--json` carries all of it.
const WORK_QUESTION_WIDTH: usize = 120;

const REFUSALS: &str = include_str!("../../../../packages/questions/contracts/refusals.v1.json");

const fn descriptor(
    id: &'static str,
    request: &'static str,
    outcome: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(id),
        operation_id: OperationId::from_static(id),
        component_class: Cow::Borrowed("questions"),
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

pub const READ_DESCRIPTOR: ProviderDescriptor = descriptor(
    READ_OPERATION_ID,
    "questions.read.request",
    "questions.read.outcome",
);
pub const WRITE_DESCRIPTOR: ProviderDescriptor = descriptor(
    WRITE_OPERATION_ID,
    "questions.write.request",
    "questions.write.outcome",
);

/// The operation a call of `sub` runs.
pub fn operation_for(sub: &str) -> &'static str {
    if WRITE_SUBCOMMANDS.contains(&sub) {
        WRITE_OPERATION_ID
    } else {
        READ_OPERATION_ID
    }
}

/// What the caller asked of `fgos questions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verb {
    List {
        which: WhichList,
    },
    Show {
        id: String,
    },
    Ask {
        reference: Option<String>,
        /// `--input <file>`; `None` with `--input -` reads the payload from stdin.
        input: Option<String>,
        migrated: bool,
        supersedes: Option<String>,
    },
    Answer {
        id: String,
        option: Option<String>,
        text: Option<String>,
        source: Option<String>,
        on_word_of: Option<String>,
    },
    Ack {
        id: String,
    },
    Cancel {
        id: String,
        reason: Option<String>,
    },
}

/// Which questions a list shows (the crate's `Which`, made comparable).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhichList {
    Open,
    Answered,
    All,
}

impl Verb {
    pub fn sub(&self) -> &'static str {
        match self {
            Verb::List { .. } => "list",
            Verb::Show { .. } => "show",
            Verb::Ask { .. } => "ask",
            Verb::Answer { .. } => "answer",
            Verb::Ack { .. } => "ack",
            Verb::Cancel { .. } => "cancel",
        }
    }
}

/// One call. `root` is the project the doors resolved; it is the caller's checkout a ref is checked in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionsRequest {
    pub root: PathBuf,
    pub verb: Verb,
    pub json: bool,
    /// The payload of `ask --input -`.
    pub stdin: Option<Vec<u8>>,
}

impl QuestionsRequest {
    pub fn operation_id(&self) -> &'static str {
        operation_for(self.verb.sub())
    }
}

// ---------------------------------------------------------------------------------------------
// The ports

/// The crate's log port over the clone's questions ledger.
struct StreamLog(super::identity_log::StoreLog);

fn passed(refusal: fgos_identity::Refusal) -> Refusal {
    Refusal::new(refusal.reason, refusal.detail)
}

impl StreamLog {
    /// The kept questions in `state`, or all of them, in the order they were asked; `None` when a newer rule wrote
    /// the kept state.
    fn kept(
        &self,
        states: &[Option<fgos_questions::store::State>],
    ) -> Result<Option<Fold>, Refusal> {
        let mut found = BTreeMap::new();
        for state in states {
            let wanted = match state {
                Some(state) => {
                    let name = serde_json::to_value(state)
                        .map_err(|e| Refusal::new("corrupt-log", e.to_string()))?;
                    vec![(
                        "state".to_owned(),
                        FieldValue::Text(name.as_str().unwrap_or_default().to_owned()),
                    )]
                }
                None => Vec::new(),
            };
            let query = Query {
                wanted,
                ..Query::default()
            };
            let Some(kept) = self.0.kept(QUESTIONS_FOLD, &query).map_err(passed)? else {
                return Ok(None);
            };
            found.extend(kept.rows.iter().filter_map(|row| kept_question(&row.value)));
        }
        Ok(Some(Fold::from_questions(found.into_values())))
    }
}

impl QuestionLog for StreamLog {
    fn append(&self, event_type: &str, payload: Value) -> Result<(), Refusal> {
        EntryLog::append(&self.0, event_type, payload).map_err(passed)
    }

    fn read(&self) -> Result<Vec<LoggedEvent>, Refusal> {
        let (events, _) = EntryLog::read(&self.0).map_err(passed)?;
        Ok(events
            .into_iter()
            .map(|event| LoggedEvent {
                event_type: event.event_type,
                payload: event.payload,
            })
            .collect())
    }

    fn folded(&self) -> Result<Fold, Refusal> {
        match self.kept(&[None])? {
            Some(fold) => Ok(fold),
            None => Ok(fgos_questions::store::fold(&self.read()?)),
        }
    }

    fn folded_in(&self, states: &[fgos_questions::store::State]) -> Result<Fold, Refusal> {
        let states: Vec<_> = states.iter().copied().map(Some).collect();
        match self.kept(&states)? {
            Some(fold) => Ok(fold),
            None => self.folded(),
        }
    }

    fn platform_supported(&self) -> bool {
        fgos_store_open::platform_supported()
    }
}

/// Opens the owner-question stream of the clone a directory is in, written as `writer`.
pub struct HostLogOpener {
    writer: String,
}

impl HostLogOpener {
    pub fn new(writer: impl Into<String>) -> Self {
        Self {
            writer: writer.into(),
        }
    }

    /// The opener of a reader: it appends nothing, so no session is its writer.
    pub fn reader() -> Self {
        Self::new("questions-reader")
    }
}

impl LogOpener for HostLogOpener {
    fn open(&self, dir: &Path) -> Result<Option<Box<dyn QuestionLog>>, Refusal> {
        let log = super::identity_log::StoreLogDoor
            .open_store(dir, &self.writer, STREAM)
            .map_err(passed)?;
        Ok(log.map(|log| Box::new(StreamLog(log)) as Box<dyn QuestionLog>))
    }
}

#[cfg(unix)]
/// The receipt hook folds the questions ledger itself, never the potentially stale question view.
pub(super) fn receipt_fold(dir: &Path) -> Option<fgos_questions::store::Fold> {
    let log = super::identity_log::StoreLogDoor
        .open_store(dir, "questions-reader", STREAM)
        .ok()??;
    StreamLog(log).folded().ok()
}

// ---------------------------------------------------------------------------------------------
// Refusals

/// The exit category a refusal code carries in the contract; a code the contract does not list (a Store
/// pass-through such as `store-append-failed`) is an unexpected failure.
fn category_of(code: &str) -> &'static str {
    static CATEGORIES: OnceLock<Vec<(String, String)>> = OnceLock::new();
    let table = CATEGORIES.get_or_init(|| {
        let contract: Value = serde_json::from_str(REFUSALS).expect("refusals.v1.json is JSON");
        contract["refusals"]
            .as_array()
            .map(|all| {
                all.iter()
                    .filter_map(|r| {
                        Some((
                            r["code"].as_str()?.to_owned(),
                            r["category"].as_str()?.to_owned(),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    let category = table
        .iter()
        .find(|(known, _)| known == code)
        .map_or("unexpected", |(_, category)| category.as_str());
    match category {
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

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

// ---------------------------------------------------------------------------------------------
// Rendering

/// The age of an instant as one short word (`4m`, `3h`, `2d`); `?` for a stamp that is not RFC 3339.
fn age(asked_at: &str, now_ms: i64) -> String {
    let Some(then) = parse_rfc3339_millis(asked_at) else {
        return "?".to_owned();
    };
    let seconds = ((now_ms - then) / 1000).max(0);
    match seconds {
        s if s < 3600 => format!("{}m", s / 60),
        s if s < 86_400 => format!("{}h", s / 3600),
        s => format!("{}d", s / 86_400),
    }
}

/// The option the owner reads first, with the letter of its place on screen: the recommended one when there is
/// one. The order and the letter come from the crate's `shown_options`, which the answer door also reads, so the
/// command printed for the owner and the letter it accepts cannot drift.
fn recommended(question: &Question) -> Option<ShownOption<'_>> {
    shown_options(&question.asked.parts.options)
        .into_iter()
        .find(|shown| shown.option.recommended == Some(true))
}

/// The words of the `Recommendation:` line: the recommended option as the owner reads it, under the letter of its
/// place on screen (always `A`, since it is shown first) and with no hand letter of the asker's left in front. The
/// owner must never see two letters for one option, so the asker's own recommendation string is not printed beside a
/// lettered option. A question that recommends no option (a discovery question, or one stored before options
/// existed) has no place to name, and keeps the asker's words.
fn recommendation_text(question: &Question) -> String {
    match recommended(question) {
        Some(shown) => shown_label(&shown),
        None => question.asked.parts.recommendation.clone(),
    }
}

/// The command that answers a store question: the recommended option when there is one, named by its letter.
fn answer_command(question: &Question) -> String {
    let id = &question.asked.id;
    match recommended(question) {
        Some(shown) => format!("fgos questions answer {id} --option {}", shown.letter),
        None => format!("fgos questions answer {id} --text \"<answer>\""),
    }
}

/// The plan directory a question's ref names (`plan:<dir>` or `plan:<dir>#phase-<nn>`).
fn plan_dir(reference: &str) -> Option<&str> {
    let dir = reference.strip_prefix("plan:")?.split('#').next()?;
    (!dir.is_empty() && !dir.contains(['/', '\\']) && dir != "..").then_some(dir)
}

/// The rank of a plan priority (`P0` before `P1` ...); a priority that is not `P<n>` ranks with none.
fn priority_rank(priority: &str) -> Option<u32> {
    priority.strip_prefix('P')?.parse().ok()
}

/// The priority the plan a question's ref names holds in its front matter, read under `root`.
fn plan_priority(root: &Path, reference: &str) -> Option<String> {
    let path = root
        .join("plans")
        .join(plan_dir(reference)?)
        .join("plan.md");
    let text = std::fs::read_to_string(path).ok()?;
    super::observe_sources::plan_text::plan_fields(&text).priority
}

/// Questions in the order the owner should read them: by the priority of the plan the question's ref names, then
/// the oldest first. A question with no plan ref, or whose plan has no readable priority, follows all that have one.
/// What a question blocks is free text, so it is no sort key.
fn ordered(
    mut questions: Vec<Question>,
    priority_of: impl Fn(&str) -> Option<String>,
) -> Vec<Question> {
    let mut keyed: Vec<(u32, Question)> = questions
        .drain(..)
        .map(|q| {
            let rank = priority_of(&q.asked.origin.value)
                .and_then(|p| priority_rank(&p))
                .unwrap_or(u32::MAX);
            (rank, q)
        })
        .collect();
    keyed.sort_by(|(ra, a), (rb, b)| {
        (ra, &a.asked.asked_at, &a.asked.id).cmp(&(rb, &b.asked.asked_at, &b.asked.id))
    });
    keyed.into_iter().map(|(_, q)| q).collect()
}

fn state_word(state: State) -> &'static str {
    match state {
        State::Open => "open",
        State::Defaulted => "defaulted",
        State::Answered => "answered",
        State::Acked => "acked",
        State::Cancelled => "cancelled",
    }
}

/// The state `list` and `show` report: a defaulted question stays `defaulted` until an answer
/// (or cancel) arrives, even after the asker acks the default, so `answer still accepted` and
/// `fgos coding plan check` (`domains/coding/rust/src/host.rs`) never mistake an acked default for
/// an owner answer. The ack itself stays visible in its own `acked` field.
fn display_state(question: &Question) -> State {
    if question.state == State::Acked && question.answer.is_none() {
        State::Defaulted
    } else {
        question.state
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The short name of a machine id, as the owner reads it.
fn short_name(machine: &str) -> String {
    fgos_identity::machine::handle(machine, None)
}

fn question_row(question: &Question, now: i64) -> Value {
    let asked = &question.asked;
    let state = display_state(question);
    let recommended = recommended(question).map(|shown| shown.option.label.clone());
    let mut row = json!({
        "id": asked.id,
        "state": state_word(state),
        "headline": asked.headline,
        "blocks": asked.blocks,
        "stage": asked.stage,
        "ref": asked.origin.value,
        "askedAt": asked.asked_at,
        "age": age(&asked.asked_at, now),
        "asker": {
            "handle": asked.asker.handle,
            "roles": asked.asker.roles,
            "machine": asked.asker.machine,
            "machineHandle": short_name(&asked.asker.machine),
        },
        "recommended": recommended,
    });
    if let Some(to) = &asked.to {
        row["to"] = json!(to);
    }
    if let Some(deadline) = &asked.deadline {
        row["deadline"] = json!(deadline);
    }
    if let Some(boundary) = &asked.boundary {
        row["boundary"] = json!(boundary);
    }
    if let Some(pending) = &question.delivery_pending {
        row["deliveryPending"] = json!(pending);
    }
    if let Some(defaulted) = &question.defaulted {
        row["defaulted"] = json!(defaulted);
    }
    if let Some(acked) = &question.acked {
        row["acked"] = json!(acked);
    }
    if matches!(state, State::Open | State::Defaulted) {
        row["answerCommand"] = json!(answer_command(question));
    }
    if state == State::Defaulted {
        row["answerStillAccepted"] = json!(true);
    }
    row
}

fn question_line(question: &Question, now: i64) -> String {
    let asked = &question.asked;
    let mut line = format!(
        "{}  {}  asked on: {}  [recommended: {}]  blocks: {}  age: {}",
        asked.id,
        one_line(&asked.headline),
        short_name(&asked.asker.machine),
        recommended(question).map_or_else(|| "none".to_owned(), |shown| shown_label(&shown)),
        one_line(&asked.blocks),
        age(&asked.asked_at, now),
    );
    if let Some(to) = &asked.to {
        line.push_str(&format!("  to: {}", one_line(to.reference())));
    }
    if let Some(pending) = &question.delivery_pending {
        line.push_str(&format!(
            "  delivery-pending: {}",
            one_line(&pending.reason)
        ));
    }
    match display_state(question) {
        State::Open => {
            line.push_str(&format!("  answer: {}", answer_command(question)));
        }
        State::Defaulted => {
            let taken = question
                .defaulted
                .as_ref()
                .map(|d| one_line(&d.default))
                .or_else(|| asked.parts.default.as_deref().map(one_line))
                .unwrap_or_default();
            let ack = question.acked.as_ref().map_or(String::new(), |acked| {
                format!("; acked by {}", one_line(&acked.by))
            });
            line.push_str(&format!(
                "  (defaulted: {taken}{ack}; answer still accepted)  answer: {}",
                answer_command(question)
            ));
        }
        other => {
            line.push_str(&format!("  ({})", state_word(other)));
        }
    }
    line
}

fn show_data(question: &Question) -> Result<Value, CategorisedRefusal> {
    let mut shown = serde_json::to_value(question)
        .map_err(|e| refused(&Refusal::new("store-io", format!("show: {e}"))))?;
    let state = display_state(question);
    shown["state"] = json!(state_word(state));
    if state == State::Defaulted {
        shown["answerStillAccepted"] = json!(true);
    }
    Ok(json!({ "question": shown }))
}

fn show_text(question: &Question) -> String {
    let asked = &question.asked;
    let parts = &asked.parts;
    let mut out = vec![
        format!("{}  {}", asked.id, one_line(&asked.headline)),
        format!(
            "state: {}  stage: {}  ref: {}  blocks: {}",
            state_word(display_state(question)),
            asked.stage,
            asked.origin.value,
            one_line(&asked.blocks)
        ),
        format!(
            "asked by {} on {} ({}) at {}",
            asked.asker.handle,
            short_name(&asked.asker.machine),
            if asked.asker.roles.is_empty() {
                "no role".to_owned()
            } else {
                asked.asker.roles.join(", ")
            },
            asked.asked_at
        ),
        String::new(),
        format!("What is happening: {}", parts.what),
        format!("Cause: {}", parts.cause),
        "Options:".to_owned(),
    ];
    for shown in shown_options(&parts.options) {
        let option = shown.option;
        let mark = if option.recommended == Some(true) {
            " (recommended)"
        } else {
            ""
        };
        out.push(format!(
            "  {}{}: {}\n      gain: {}\n      harm: {}\n      cost: {}",
            shown_label(&shown),
            mark,
            option.does,
            option.gain,
            option.harm,
            option.cost
        ));
    }
    out.push(format!("Recommendation: {}", recommendation_text(question)));
    if let Some(default) = parts
        .default
        .as_deref()
        .filter(|text| !text.trim().is_empty())
    {
        out.push(format!("Default if no answer: {default}"));
    }
    out.push(format!(
        "Scope of the answer: allows {}; forbids {}",
        parts.scope.allows, parts.scope.forbids
    ));
    if let Some(deadline) = &asked.deadline {
        out.push(format!("Deadline: {deadline}"));
    }
    if let Some(boundary) = &asked.boundary {
        out.push(format!("Boundary: {}", boundary.as_str()));
    }
    if let Some(defaulted) = &question.defaulted {
        out.push(String::new());
        let suffix = if question.answer.is_none() && question.state != State::Cancelled {
            " (answer still accepted)"
        } else {
            ""
        };
        out.push(format!(
            "Defaulted at {} (deadline {}): {}{}",
            defaulted.at, defaulted.deadline, defaulted.default, suffix
        ));
    }
    if let Some(answer) = &question.answer {
        out.push(String::new());
        out.push(format!(
            "Answered at {} by {}{}: option {}, text {}",
            answer.answered_at,
            answer.by,
            answer
                .via
                .as_ref()
                .map_or(String::new(), |via| format!(" via {via}")),
            answer.option.as_deref().unwrap_or("-"),
            answer.text.as_deref().unwrap_or("-"),
        ));
    }
    for conflict in &question.conflicts {
        out.push(format!(
            "Conflict: a later answer at {} by {} (option {}, text {}) lost to the first",
            conflict.answered_at,
            conflict.by,
            conflict.option.as_deref().unwrap_or("-"),
            conflict.text.as_deref().unwrap_or("-"),
        ));
    }
    if let Some(acked) = &question.acked {
        out.push(format!("Acknowledged at {} by {}", acked.at, acked.by));
    }
    if let Some(cancelled) = &question.cancelled {
        out.push(format!(
            "Cancelled at {} by {}: {}",
            cancelled.at, cancelled.by, cancelled.reason
        ));
    }
    out.join("\n")
}

// ---------------------------------------------------------------------------------------------
// The Work section

/// What the Work section holds for the owner (the open Workflow gates), or why it could not be read.
pub type WorkSection = Result<Value, String>;

/// Reads the Work section: the open gates of the Workflow cases of the main checkout. The reason of a failure is
/// one line.
pub fn read_work_section(root: &Path) -> WorkSection {
    let main = match fgos_git::main_checkout_root(root) {
        Ok(Some(main)) => main,
        Ok(None) => return Err("not inside a repository".to_owned()),
        Err(error) => return Err(one_line(&error.cause)),
    };
    let mut gates = fgos_workflow::records::open_gate_questions(&main);
    // A gate is read from this machine's own case directory and its answer command works only here.
    if let Ok(machine) = fgos_identity::machine::read(&fgos_holder_lock::state_root().0) {
        for gate in &mut gates {
            gate["machine"] = json!(machine);
            gate["machineHandle"] = json!(short_name(&machine));
        }
    }
    Ok(json!({ "gates": gates }))
}

/// How many items of the Work section wait for the owner: the open gates of a case. A case whose ledger cannot be
/// read comes as a gate with no step (`workflow:<runId>`, no `#`): it is listed for the owner to look at, but is no
/// question to answer, so it does not count.
fn work_count(section: &Value) -> usize {
    section["gates"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|gate| gate["ref"].as_str().is_some_and(|r| r.contains('#')))
        .count()
}

/// The first `max` characters of `text`, marked when cut: a gate's question can be its whole five-part text.
fn clipped(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let head: String = text.chars().take(max).collect();
    format!("{head}...")
}

/// One line per open gate: its ref, the machine it waits on, its question (cut at [`WORK_QUESTION_WIDTH`]) and the
/// command that answers it.
fn work_lines(section: &Value) -> Vec<String> {
    section["gates"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|gate| {
            let text = |field: &str| one_line(gate[field].as_str().unwrap_or(""));
            let machine = match text("machineHandle") {
                name if name.is_empty() => name,
                name => format!("on {name}  "),
            };
            format!(
                "{}  {machine}{}  answer: {}",
                text("ref"),
                clipped(&text("question"), WORK_QUESTION_WIDTH),
                text("answerDoor"),
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// The verbs

/// What a call needs from the process: the Work section reader and the clock, so a test gives its own.
pub struct Environment<'a> {
    pub work: &'a dyn Fn(&Path) -> WorkSection,
    pub now_ms: i64,
}

fn warn(warning: Option<String>) {
    if let Some(warning) = warning {
        eprintln!("fgos: warning: {warning}");
    }
}

/// The input of `ask`: the file or stdin payload as JSON, with the flags that name a field applied on top.
fn ask_input(
    request: &QuestionsRequest,
    reference: &Option<String>,
    input: &Option<String>,
    migrated: bool,
    supersedes: &Option<String>,
) -> Result<Value, CategorisedRefusal> {
    let bytes = match input {
        Some(path) => std::fs::read(path)
            .map_err(|e| validation(format!("questions ask cannot read --input {path}: {e}")))?,
        None => request.stdin.clone().ok_or_else(|| {
            validation("questions ask needs --input <file|->, and stdin was empty")
        })?,
    };
    let mut value: Value = serde_json::from_slice(&bytes)
        .map_err(|e| validation(format!("questions ask: the input is not JSON ({e})")))?;
    let object = value
        .as_object_mut()
        .ok_or_else(|| validation("questions ask: the input is not a JSON object"))?;
    if let Some(reference) = reference {
        object.insert("ref".into(), json!(reference));
    }
    if migrated {
        object.insert("migrated".into(), json!(true));
    }
    if let Some(old) = supersedes {
        object.insert("supersedes".into(), json!(old));
    }
    object.entry("migrated").or_insert(json!(false));
    Ok(value)
}

fn present(request: &QuestionsRequest, data: Value, text: String) -> VerbAnswer {
    VerbAnswer {
        data,
        exit: 0,
        text: (!request.json).then(|| format!("{text}\n")),
    }
}

/// Runs one call. Reads and writes are the crate's; this only shapes the answer.
pub fn answer(
    request: &QuestionsRequest,
    log: &dyn QuestionLog,
    caller: &dyn CallerSource,
    env: &Environment,
) -> Result<VerbAnswer, CategorisedRefusal> {
    let checkout = request.root.as_path();
    let cache_dir = checkout.join(".fgos").join("cache");
    let questions = Questions {
        log,
        caller,
        facts: &HostFacts,
        checkout,
        cache_dir: &cache_dir,
    };
    let pass = |r: Refusal| refused(&r);
    match &request.verb {
        Verb::List { which } => {
            let crate_which = match which {
                WhichList::Open => Which::Open,
                WhichList::Answered => Which::Answered,
                WhichList::All => Which::All,
            };
            let Done { value, warning } = questions.list(crate_which).map_err(pass)?;
            warn(warning);
            let work = if *which == WhichList::Answered {
                None
            } else {
                Some((env.work)(checkout))
            };
            let rows = ordered(value.questions, |reference| {
                plan_priority(checkout, reference)
            });
            let waiting_in_work = match &work {
                Some(Ok(section)) => work_count(section),
                _ => 0,
            };
            let needs_you = value.needs_you + waiting_in_work;
            let mut data = json!({
                "needsYou": needs_you,
                "questions": rows.iter().map(|q| question_row(q, env.now_ms)).collect::<Vec<_>>(),
            });
            let mut text = vec![format!("needs you: {needs_you}")];
            text.extend(rows.iter().map(|q| question_line(q, env.now_ms)));
            match &work {
                Some(Ok(section)) => {
                    data["work"] = section.clone();
                    let lines = work_lines(section);
                    if !lines.is_empty() {
                        text.push(format!("work ({}):", lines.len()));
                        text.extend(lines.into_iter().map(|line| format!("  {line}")));
                    }
                }
                Some(Err(reason)) => {
                    data["work"] = json!({ "unavailable": reason });
                    text.push(format!("work-sources: unavailable {reason}"));
                }
                None => {}
            }
            Ok(present(request, data, text.join("\n")))
        }
        Verb::Show { id } => {
            let Done { value, warning } = questions.show(id).map_err(pass)?;
            warn(warning);
            let data = show_data(&value)?;
            Ok(present(request, data, show_text(&value)))
        }
        Verb::Ask {
            reference,
            input,
            migrated,
            supersedes,
        } => {
            let mut input = ask_input(request, reference, input, *migrated, supersedes)?;
            // The owner approves a plan once: a frame line `ready` would refuse is refused before they see it.
            let word = |at: &str| input.pointer(at).and_then(Value::as_str).unwrap_or("");
            if let Some(rule) = super::backlog_host::frame_line_problem(
                word("/stage"),
                word("/ref"),
                word("/parts/scope/allows"),
            ) {
                return Err(pass(Refusal::unclear("parts.scope.allows", rule)));
            }
            // An approval asked on a branch names the text it approves.
            super::backlog_host::stamp_approved_text(checkout, &mut input).map_err(|why| {
                use super::backlog_host::AskedText;
                pass(match why {
                    AskedText::Written(why) => Refusal::unclear("parts.scope.allows", why),
                    AskedText::Unnamed(why) => Refusal::new("ref-invalid", why),
                })
            })?;
            let Done { value, warning } = questions.ask(&input).map_err(pass)?;
            warn(warning);
            Ok(present(request, json!({ "id": value }), value))
        }
        Verb::Answer {
            id,
            option,
            text,
            source,
            on_word_of,
        } => {
            let Done { warning, .. } = questions
                .answer(
                    id,
                    option.as_deref(),
                    text.as_deref(),
                    source.as_deref(),
                    on_word_of.as_deref(),
                )
                .map_err(pass)?;
            warn(warning);
            super::message_bus::send::announce_answer(checkout);
            Ok(present(
                request,
                json!({ "id": id, "state": "answered" }),
                format!("answered {id}"),
            ))
        }
        Verb::Ack { id } => {
            let Done { warning, .. } = questions.ack(id).map_err(pass)?;
            warn(warning);
            Ok(present(
                request,
                json!({ "id": id, "state": "acked" }),
                format!("acked {id}"),
            ))
        }
        Verb::Cancel { id, reason } => {
            let Done { warning, .. } = questions
                .cancel(id, reason.as_deref().unwrap_or(""))
                .map_err(pass)?;
            warn(warning);
            Ok(present(
                request,
                json!({ "id": id, "state": "cancelled" }),
                format!("cancelled {id}"),
            ))
        }
    }
}

/// The caller of this process, as Identity knows it.
fn process_caller() -> IdentityCaller {
    IdentityCaller {
        state_root: fgos_holder_lock::state_root().0,
        pid: std::process::id(),
        pane: None,
    }
}

/// The head-request verb and arguments of a write sub-command: `ask` carries the parsed input and its flags, the
/// others their own fields. The caller is never an argument; the supervisor's envelope names it.
#[cfg(unix)]
fn head_call(request: &QuestionsRequest) -> Result<(&'static str, Value), CategorisedRefusal> {
    Ok(match &request.verb {
        Verb::Ask {
            reference,
            input,
            migrated,
            supersedes,
        } => {
            let payload = ask_input(request, &None, input, false, &None)?;
            let mut args = json!({ "input": payload, "migrated": migrated });
            if let Some(reference) = reference {
                args["ref"] = json!(reference);
            }
            if let Some(old) = supersedes {
                args["supersedes"] = json!(old);
            }
            ("questions ask", args)
        }
        Verb::Ack { id } => ("questions ack", json!({ "id": id })),
        Verb::Cancel { id, reason } => (
            "questions cancel",
            json!({ "id": id, "reason": reason.as_deref().unwrap_or("") }),
        ),
        Verb::Answer {
            id, option, text, ..
        } => {
            let mut args = json!({ "id": id });
            if let Some(option) = option {
                args["option"] = json!(option);
            }
            if let Some(text) = text {
                args["text"] = json!(text);
            }
            ("questions answer", args)
        }
        Verb::List { .. } | Verb::Show { .. } => {
            return Err(validation("only a write goes through the request socket"))
        }
    })
}

/// The text a head write prints, the same words the local call prints.
#[cfg(unix)]
fn head_text(verb: &Verb, data: &Value) -> String {
    if let Some(ticket) = data["ticket"].as_str() {
        // The write is still waiting on a lock: it is not recorded yet, so say how to read its outcome.
        return format!("ticket {ticket}: fgos ticket wait {ticket}");
    }
    let id = data["id"].as_str().unwrap_or("");
    match verb {
        Verb::Ask { .. } => id.to_owned(),
        Verb::Answer { .. } => format!("answered {id}"),
        Verb::Ack { .. } => format!("acked {id}"),
        _ => format!("cancelled {id}"),
    }
}

/// A write of a confined head: asked of its supervisor through the host's one confined arm, answered with the data
/// the head route (`head_questions`) returned.
#[cfg(unix)]
fn through_host_arm(request: &QuestionsRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let (verb, args) = head_call(request)?;
    let data = super::supervision::confined_request(verb, &args, "q").map_err(|e| {
        let text = e.explanation();
        refused(&Refusal::new(e.code, text))
    })?;
    let text = head_text(&request.verb, &data);
    Ok(present(request, data, text))
}

/// Opens the stream and runs the call in the real process: the writer of an append is the caller's session. Inside a
/// confined head (its request socket variable is set) a write goes through that socket instead.
fn run(request: &QuestionsRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    #[cfg(unix)]
    if WRITE_SUBCOMMANDS.contains(&request.verb.sub())
        && super::supervision::head_socket().is_some()
    {
        return through_host_arm(request);
    }
    let caller = process_caller();
    let writer = if WRITE_SUBCOMMANDS.contains(&request.verb.sub()) {
        caller.caller().map_err(|r| refused(&r))?.session_id
    } else {
        String::new()
    };
    let opener = if writer.is_empty() {
        HostLogOpener::reader()
    } else {
        HostLogOpener::new(writer)
    };
    let log = opener
        .open(&request.root)
        .map_err(|r| refused(&r))?
        .ok_or_else(|| {
            refused(&Refusal::new(
                "store-no-repository",
                "there is no repository to hold the question store",
            ))
        })?;
    answer(
        request,
        log.as_ref(),
        &caller,
        &Environment {
            work: &read_work_section,
            now_ms: now_ms(),
        },
    )
}

/// The provider of the two operations.
pub struct QuestionsProvider {
    descriptor: ProviderDescriptor,
}

impl QuestionsProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for QuestionsProvider {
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
            let request = request
                .input
                .downcast_ref::<QuestionsRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not QuestionsRequest".into())
                })?;
            let output: Box<dyn std::any::Any + Send> = match run(request) {
                Ok(answer) => Box::new(answer),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor().outcome_contract.clone(),
                output,
            ))
        })
    }
}

/// The clock, id mint, role rule, machine names, checkout head and durable view write the verbs need, from
/// Identity, Git and the durable-file primitive.
pub struct HostFacts;

impl fgos_questions::facts::Facts for HostFacts {
    /// What the claims of the head roles say, read as the land reads it; claims that cannot be read name none.
    fn claimed_discussions(&self, root: &Path, roles: &[String]) -> Vec<String> {
        let dirs: Vec<String> = std::fs::read_dir(root.join("plans/discussions"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        roles
            .iter()
            .filter(|role| role.starts_with("head:"))
            .filter_map(|role| super::head_claim::discussion_claims(root, role).ok())
            .flat_map(|claims| dirs.iter().filter(move |dir| claims.owns(dir)).cloned())
            .collect()
    }

    fn now(&self) -> String {
        fgos_identity::text::iso_utc_now()
    }

    fn mint_question_id(&self) -> Result<String, String> {
        fgos_identity::random(fgos_identity::RandomKind::Question).map_err(|e| e.to_string())
    }

    fn role_problem(&self, role: &str) -> Option<&'static str> {
        fgos_identity::directory::role_problem(role)
    }

    fn machine_names(&self) -> Vec<String> {
        let root = fgos_holder_lock::state_root().0;
        // Unreadable pins must not stop every question: this machine's own names remain.
        let ids = fgos_identity::presence::known_machines(&root).unwrap_or_else(|_| {
            fgos_identity::machine::read(&root)
                .into_iter()
                .collect::<Vec<_>>()
        });
        let mut names: Vec<String> = ids
            .into_iter()
            .flat_map(|id| {
                let short = short_name(&id);
                [id, short]
            })
            .collect();
        names.extend(fgos_identity::machine::read_alias(&root).ok().flatten());
        names
    }

    fn checkout_head(&self, root: &Path) -> Result<(String, String), String> {
        use fgos_git::{GitDriver, HeadFact, Inspect};
        let fault = |e: &dyn std::fmt::Debug| format!("the checkout cannot be read: {e:?}");
        let (driver, repo) = GitDriver::open_at(root)
            .map_err(|e| fault(&e))?
            .ok_or_else(|| format!("{} is not in a repository", root.display()))?;
        match driver.resolve_head(&repo).map_err(|e| fault(&e))? {
            HeadFact::Attached { target, commit } => {
                let name = target.as_str();
                Ok((
                    name.strip_prefix("refs/heads/").unwrap_or(name).to_owned(),
                    commit.as_str().to_owned(),
                ))
            }
            HeadFact::Detached { commit } => Ok(("HEAD".to_owned(), commit.as_str().to_owned())),
            HeadFact::Unborn { .. } => Err("the checkout has no commit yet".to_owned()),
        }
    }

    fn replace_file(&self, dir: &Path, file: &str, bytes: &[u8]) -> Result<(), String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        fgos_durable_file::replace_durably(dir, file, bytes)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_questions::facts::Facts;

    fn git(dir: &Path, args: &[&str]) {
        let status = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    fn scratch(label: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-host-facts-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_checkout_head_maps_a_real_repository_to_branch_and_commit_or_a_worded_error() {
        // The driver opens on the process state root; no test of this process re-points it, since a
        // sibling test opening a driver meanwhile would read a root it did not choose.
        let outside = scratch("outside");
        let err = HostFacts.checkout_head(&outside).unwrap_err();
        assert!(err.contains("not in a repository"), "{err}");

        let repo = scratch("repo");
        git(&repo, &["init", "-q", "-b", "work"]);
        let err = HostFacts.checkout_head(&repo).unwrap_err();
        assert!(err.contains("no commit yet"), "{err}");

        std::fs::write(repo.join("a.txt"), "a").unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "init"]);
        let out = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&repo)
            .output()
            .unwrap();
        let commit = String::from_utf8(out.stdout).unwrap().trim().to_owned();

        assert_eq!(
            HostFacts.checkout_head(&repo).unwrap(),
            ("work".to_owned(), commit.clone())
        );

        git(&repo, &["checkout", "-q", "--detach"]);
        assert_eq!(
            HostFacts.checkout_head(&repo).unwrap(),
            ("HEAD".to_owned(), commit)
        );
    }

    #[test]
    fn a_refusal_exits_with_the_category_its_code_has_in_the_contract() {
        for (code, exit) in [
            ("question-unknown", 4),
            ("question-already-answered", 3),
            ("answer-not-owner", 2),
            ("on-word-of-required", 2),
            ("question-unclear", 4),
            ("store-lock-timeout", 7),
            ("store-append-failed", 1),
        ] {
            let refusal = refused(&Refusal::new(code, "why"));
            assert_eq!(refusal.exit_code(), exit, "{code}");
            assert_eq!(refusal.message, format!("why [{code}]"));
        }
    }

    #[test]
    fn a_long_gate_question_is_cut_in_the_list_and_whole_in_the_data() {
        let long = "x".repeat(300);
        let section = json!({ "gates": [{ "ref": "workflow:r#s", "question": long, "answerDoor": "fgos workflow answer r" }] });
        let lines = work_lines(&section);
        assert_eq!(lines.len(), 1);
        assert!(
            lines[0].contains(&format!("{}...", "x".repeat(WORK_QUESTION_WIDTH))),
            "{}",
            lines[0]
        );
        assert!(!lines[0].contains(&"x".repeat(WORK_QUESTION_WIDTH + 1)));
        assert!(lines[0].ends_with("answer: fgos workflow answer r"));
    }

    #[test]
    fn a_question_and_a_gate_show_the_short_name_of_their_machine() {
        let q = question("q-abc", "plan:p", "2026-11-26T00:00:00Z");
        let asker = &question_row(&q, 0)["asker"];
        assert_eq!(asker["machine"], "far-box-abcdef");
        assert_eq!(asker["machineHandle"], "far-box");
        assert!(question_line(&q, 0).starts_with("q-abc  h  asked on: far-box  "));
        assert!(show_text(&q).contains("asked by a on far-box (no role)"));

        let section = json!({ "gates": [{ "ref": "workflow:r#s", "question": "q", "answerDoor": "d", "machineHandle": "far-box" }] });
        assert_eq!(
            work_lines(&section),
            ["workflow:r#s  on far-box  q  answer: d"]
        );
    }

    #[test]
    fn an_unreadable_case_is_listed_but_not_counted_as_waiting_for_the_owner() {
        let section = json!({
            "gates": [
                { "ref": "workflow:r1#s1", "question": "q", "answerDoor": "d" },
                { "ref": "workflow:r2", "question": "unreadable workflow case: x", "answerDoor": "d" }
            ]
        });
        assert_eq!(work_count(&section), 1);
        assert_eq!(work_lines(&section).len(), 2);
    }

    #[test]
    fn an_age_is_the_largest_whole_unit() {
        let now = parse_rfc3339_millis("2026-11-19T12:00:00.000Z").unwrap();
        assert_eq!(age("2026-11-19T11:56:00.000Z", now), "4m");
        assert_eq!(age("2026-11-19T09:00:00.000Z", now), "3h");
        assert_eq!(age("2026-11-17T12:00:00.000Z", now), "2d");
        assert_eq!(age("not a stamp", now), "?");
    }

    #[test]
    fn the_host_catalog_declares_the_operations_the_providers_serve() {
        for provider in [READ_DESCRIPTOR, WRITE_DESCRIPTOR] {
            let entry = fgos_host_runtime::CATALOG
                .iter()
                .find(|entry| entry.operation_id == provider.operation_id)
                .expect("declared in the host catalog");
            assert_eq!(entry.request_contract, provider.request_contract);
            assert_eq!(entry.outcome_contract, provider.outcome_contract);
            assert_eq!(entry.owning_component_id, "questions");
        }
        assert_eq!(operation_for("list"), READ_OPERATION_ID);
        assert_eq!(operation_for("answer"), WRITE_OPERATION_ID);
    }

    fn question(id: &str, reference: &str, asked_at: &str) -> Question {
        let asked = serde_json::from_value(json!({
            "id": id, "askedAt": asked_at, "stage": "s", "headline": "h", "blocks": "zzz free text",
            "ref": { "value": reference, "branch": "b", "commit": "c" },
            "asker": { "sessionId": "s", "handle": "a", "roles": [], "machine": "far-box-abcdef" },
            "parts": {
                "what": "w", "cause": "c", "options": [], "recommendation": "r",
                "scope": { "allows": "a", "forbids": "f" }
            },
            "migrated": false
        }))
        .expect("asked shape");
        Question {
            state: State::Open,
            delivery_pending: None,
            asked,
            defaulted: None,
            answer: None,
            conflicts: Vec::new(),
            acked: None,
            cancelled: None,
        }
    }

    // Recipient behavior belongs to the crate tests; this checks only list rendering.
    #[test]
    fn list_rows_and_lines_expose_pending_recipient_delivery() {
        let mut q = question("q-abc", "plan:p", "2026-11-26T00:00:00Z");
        q.asked.to = Some(fgos_questions::record::Recipient::Party {
            reference: "customer:42".into(),
        });
        q.delivery_pending = Some(fgos_questions::record::DeliveryPending {
            id: q.asked.id.clone(),
            reason: "channel-unavailable".into(),
            at: q.asked.asked_at.clone(),
        });
        let row = question_row(&q, 0);
        assert_eq!(row["to"], json!({"kind": "party", "ref": "customer:42"}));
        assert_eq!(row["deliveryPending"]["reason"], "channel-unavailable");
        let line = question_line(&q, 0);
        assert!(line.contains("to: customer:42"));
        assert!(line.contains("delivery-pending: channel-unavailable"));
    }

    #[test]
    fn questions_list_by_plan_priority_then_oldest_first_and_unprioritised_last() {
        let priority = |reference: &str| match plan_dir(reference)? {
            "a" => Some("P2".to_owned()),
            "b" | "c" => Some("P0".to_owned()),
            _ => None,
        };
        let sorted = ordered(
            vec![
                question("q1", "discussion:x#Q1", "2026-11-01T00:00:00.000Z"),
                question("q2", "plan:a", "2026-11-01T00:00:00.000Z"),
                question("q3", "plan:c#phase-02", "2026-11-03T00:00:00.000Z"),
                question("q4", "plan:b", "2026-11-02T00:00:00.000Z"),
            ],
            priority,
        );
        let ids: Vec<&str> = sorted.iter().map(|q| q.asked.id.as_str()).collect();
        assert_eq!(ids, ["q4", "q3", "q2", "q1"]);
    }

    #[test]
    fn a_plan_priority_is_read_from_the_plan_front_matter_under_the_root() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-qs-prio-{}", std::process::id()));
        let plan = dir.join("plans").join("p1");
        std::fs::create_dir_all(&plan).unwrap();
        std::fs::write(
            plan.join("plan.md"),
            "---\ncontract: plan-v1\npriority: P1\n---\n",
        )
        .unwrap();
        assert_eq!(
            plan_priority(&dir, "plan:p1#phase-01").as_deref(),
            Some("P1")
        );
        assert_eq!(plan_priority(&dir, "plan:missing"), None);
        assert_eq!(plan_priority(&dir, "plan:../x"), None);
        assert_eq!(plan_priority(&dir, "case:r1"), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn defaulted_question_keeps_state_defaulted_and_shows_ack_separately_in_list_and_show() {
        let mut q = question("q-def", "plan:p", "2026-11-26T00:00:00Z");
        q.state = State::Defaulted;
        q.defaulted = Some(fgos_questions::record::Defaulted {
            id: "q-def".into(),
            at: "2026-11-26T02:00:00Z".into(),
            default: "keep store A".into(),
            deadline: "2026-11-26T02:00:00Z".into(),
        });
        assert_eq!(question_row(&q, 0)["state"], "defaulted");
        assert_eq!(question_row(&q, 0)["answerStillAccepted"], true);
        assert_eq!(show_data(&q).unwrap()["question"]["state"], "defaulted");
        assert!(show_text(&q).contains("state: defaulted"));

        // After acking the default (before any owner answer arrives), list and show still report
        // state `defaulted` and `answer still accepted`, while exposing `acked` separately.
        q.state = State::Acked;
        q.acked = Some(fgos_questions::record::Acked {
            id: "q-def".into(),
            by: "asker".into(),
            at: "2026-11-26T02:05:00Z".into(),
        });
        let row = question_row(&q, 0);
        assert_eq!(row["state"], "defaulted");
        assert_eq!(row["answerStillAccepted"], true);
        assert_eq!(row["acked"]["by"], "asker");
        assert!(row["answerCommand"].is_string());
        let line = question_line(&q, 0);
        assert!(line.contains("defaulted: keep store A; acked by asker; answer still accepted"));

        let shown = show_data(&q).unwrap();
        assert_eq!(shown["question"]["state"], "defaulted");
        assert_eq!(shown["question"]["answerStillAccepted"], true);
        assert_eq!(shown["question"]["acked"]["by"], "asker");
        let shown_text = show_text(&q);
        assert!(shown_text.contains("state: defaulted"));
        assert!(shown_text.contains("(answer still accepted)"));
        assert!(shown_text.contains("Acknowledged at 2026-11-26T02:05:00Z by asker"));

        // Once an owner answer arrives and is acked, state becomes `acked`.
        q.answer = Some(fgos_questions::record::Answered {
            id: "q-def".into(),
            option: Some("A".into()),
            text: None,
            by: "owner".into(),
            via: None,
            answered_at: "2026-11-26T03:00:00Z".into(),
            answerer: None,
            channel: None,
            untrusted: false,
            writer: None,
            on_word_of: None,
        });
        assert_eq!(question_row(&q, 0)["state"], "acked");
        assert!(question_row(&q, 0)["answerStillAccepted"].is_null());
        assert_eq!(show_data(&q).unwrap()["question"]["state"], "acked");
    }
}
