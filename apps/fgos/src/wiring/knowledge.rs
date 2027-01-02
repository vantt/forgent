//! The knowledge registry's verbs, served by the host. The write verbs are here: `topic register|rename`, `doc
//! reserve|register|promote|supersede|retire` and `knowledge attest|handoff`. Each reads its arguments the way the
//! Node CLI did (positionals before flags, the same refusal texts), then writes one registry event through the
//! documentation crate's writer (`fgos_documentation::knowledge::writer`), which folds the project stream, applies
//! the event and appends it only when the fold accepts it. The verbs that only read the registry (`knowledge
//! status`, `docs-index`, `decision-index`) are in `knowledge_views`.
//!
//! This module is the store side of that writer: [`ProjectLog`] reads the `project` stream (legacy history,
//! then the store's sequence) and appends after the cover it read, so a writer that moved the stream in between
//! makes the append stale and the whole write is judged again. A capture handoff names an admission request item:
//! a backlog row of the work-item record, or a work item added on the same stream before rows replaced them.

use super::store_host::kept_rules::DOCUMENTATION_FOLD;
use crate::routing::Call;
use fgos_documentation::knowledge::resolve::{registered_unit, resolve_doc_path, Resolved};
use fgos_documentation::knowledge::view::{Doc, Lifecycle, View};
use fgos_documentation::knowledge::writer::{write, KnowledgeLog, LogFailure, WriteError, Written};
use fgos_documentation::knowledge::{EventKind, KnowledgeEvent, RequestItems, STREAM};
use fgos_git::{Inspect, PathValue};
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_store_core::order::Positions;
use fgos_store_core::ports::ledger::{Decision, EventInput, Ledger, Written as LedgerWritten};
use fgos_store_core::{
    envelope::Envelope,
    split::{interleave, Split},
    state::Query,
};
use serde_json::{json, Map, Value};
use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use super::store_host::{self, StoreClone};

/// The verbs that record a registry event.
pub const OPERATION_ID: &str = "knowledge.write";
/// `knowledge status`: reads the registry and the docs tree, writes nothing.
pub const READ_OPERATION_ID: &str = "knowledge.read";
/// `docs-index` and `decision-index`: each regenerates one file of the docs tree.
pub const INDEX_OPERATION_ID: &str = "knowledge.index";

const fn descriptor(
    operation_id: &'static str,
    request_contract: &'static str,
    outcome_contract: &'static str,
) -> ProviderDescriptor {
    ProviderDescriptor {
        provider_id: Cow::Borrowed(operation_id),
        operation_id: OperationId::from_static(operation_id),
        component_class: Cow::Borrowed("documentation"),
        mechanism: Cow::Borrowed("builtin"),
        lifecycle: ProviderLifecycle::Singleton,
        request_contract: ContractRef::from_static(request_contract, "1.0.0"),
        outcome_contract: ContractRef::from_static(outcome_contract, "1.0.0"),
        allowed_hosts: &["cli"],
        allowed_modes: &["sync"],
        capabilities: &[],
        replacement: None,
        concurrency: None,
        health: None,
    }
}

pub const DESCRIPTOR: ProviderDescriptor = descriptor(
    OPERATION_ID,
    "knowledge.write.request",
    "knowledge.write.outcome",
);
pub const READ_DESCRIPTOR: ProviderDescriptor = descriptor(
    READ_OPERATION_ID,
    "knowledge.read.request",
    "knowledge.read.outcome",
);
pub const INDEX_DESCRIPTOR: ProviderDescriptor = descriptor(
    INDEX_OPERATION_ID,
    "knowledge.index.request",
    "knowledge.index.outcome",
);

/// The sub-commands `topic` and `knowledge` serve.
pub const TOPIC_SUBCOMMANDS: &[&str] = &["register", "rename"];
pub const KNOWLEDGE_SUBCOMMANDS: &[&str] = &["attest", "handoff", "status"];

/// The `doc` sub-verbs that write the registry; `locate` and `index` are `doc_locate`'s.
pub const DOC_SUBCOMMANDS: &[&str] = &["promote", "register", "reserve", "retire", "supersede"];

/// How many times a write is judged again when another writer moved the stream between its read and its append.
const APPEND_ATTEMPTS: usize = 8;
/// The most bytes of a doc a `HEAD` check reads; a doc is far smaller.
const HEAD_READ_BYTES: usize = 32 * 1024 * 1024;

/// A flag's value as the shared parser gives it: text, or `true` for a flag given bare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Arg {
    Text(String),
    Bare,
}

impl Arg {
    fn value(&self) -> Value {
        match self {
            Arg::Text(text) => Value::String(text.clone()),
            Arg::Bare => Value::Bool(true),
        }
    }

    pub(super) fn truthy(&self) -> bool {
        matches!(self, Arg::Text(t) if !t.is_empty()) || *self == Arg::Bare
    }

    fn text(&self) -> Option<&str> {
        match self {
            Arg::Text(t) => Some(t),
            Arg::Bare => None,
        }
    }
}

/// One call, as the projector read it. `root` is the project the doors resolved; `cwd` resolves the files a call
/// names.
#[derive(Debug, Clone)]
pub struct KnowledgeRequest {
    pub root: PathBuf,
    cwd: PathBuf,
    verb: String,
    sub: Option<String>,
    positional: Vec<String>,
    flags: BTreeMap<String, Arg>,
}

pub(super) fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// Reads a `topic`, `doc` or `knowledge` call. Checks of the values are the verb's, in the order the Node arm made
/// them, so the first refusal is the same.
pub fn project_request(args: &[OsString], root: PathBuf) -> KnowledgeRequest {
    let call = Call::new(args);
    let parsed = call.parsed();
    let flags = parsed
        .flags
        .iter()
        .filter_map(|(name, value)| {
            let last = match value {
                FlagValue::One(scalar) => Some(scalar),
                FlagValue::Many(all) => all.last(),
            }?;
            Some((
                name.clone(),
                match last {
                    FlagScalar::Str(text) => Arg::Text(text.clone()),
                    FlagScalar::Bool => Arg::Bare,
                },
            ))
        })
        .collect();
    KnowledgeRequest {
        root,
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        verb: args
            .first()
            .map(|v| v.to_string_lossy().into_owned())
            .unwrap_or_default(),
        sub: parsed.positional.first().cloned(),
        positional: parsed.positional.clone(),
        flags,
    }
}

impl KnowledgeRequest {
    /// `positional[index] ?? flags[name]`: a positional wins, even an empty one.
    fn arg(&self, index: usize, flag: &str) -> Option<Arg> {
        match self.positional.get(index) {
            Some(text) => Some(Arg::Text(text.clone())),
            None => self.flag(flag),
        }
    }

    pub(super) fn flag(&self, name: &str) -> Option<Arg> {
        self.flags.get(name).cloned()
    }

    /// A value that must be given: present, not empty, not a bare flag.
    fn required(value: Option<Arg>, message: &str) -> Result<String, CategorisedRefusal> {
        match value {
            Some(Arg::Text(text)) if !text.is_empty() => Ok(text),
            _ => Err(validation(message)),
        }
    }

    /// `parseListFlag`: comma-separated, trimmed, empty entries dropped; absent or bare is empty.
    fn list(&self, name: &str) -> Vec<Value> {
        match self.flag(name) {
            Some(Arg::Text(text)) => text
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| Value::String(s.to_owned()))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// A payload with the fields a call gave; an absent one is left out, as JSON drops `undefined`.
fn payload(fields: &[(&str, Option<Value>)]) -> Value {
    let mut map = Map::new();
    for (name, value) in fields {
        if let Some(value) = value {
            map.insert((*name).to_owned(), value.clone());
        }
    }
    Value::Object(map)
}

fn text(value: &str) -> Option<Value> {
    Some(Value::String(value.to_owned()))
}

fn opt(arg: Option<Arg>) -> Option<Value> {
    arg.map(|a| a.value())
}

// ---------------------------------------------------------------------------------------------
// The documentation ledger, as the registry's log

/// The registry's log over `project:documentation` of one clone, read as one with `project`. A read remembers how far it read and the work
/// items added so far; the append after it is refused as stale when the stream moved. The backlog rows are read
/// from the work-item record once, the first time a handoff names an id the stream did not add.
struct ProjectLog<'a> {
    root: &'a Path,
    rows: OnceCell<Result<BTreeSet<String>, String>>,
    ledger: RefCell<Split>,
    writer: String,
    read_to: RefCell<Positions>,
    items: RefCell<HashSet<String>>,
}

const STALE: &str = "stale-cursor";

/// Whether an event of this type changes what a registry write was judged on. The shared ledger carries the events
/// of other components too, which must not make a write give up.
fn judged_on(event_type: &str) -> bool {
    event_type == "work.add" || EventKind::parse(event_type).is_some()
}

fn log_failure(code: &str, detail: impl Into<String>) -> LogFailure {
    LogFailure {
        code: code.to_owned(),
        detail: detail.into(),
    }
}

impl KnowledgeLog for ProjectLog<'_> {
    fn read(&self) -> Result<Vec<KnowledgeEvent>, LogFailure> {
        let opening = |e: String| log_failure("store-open-failed", e);
        let legacy =
            fgos_store_open::legacy_events(self.root, None).map_err(|e| opening(e.to_string()))?;
        let (kept, read_to) = self.kept().map_err(opening)?;
        let of = |event: &Value| KnowledgeEvent {
            event_type: event["type"].as_str().unwrap_or_default().to_owned(),
            payload: event.get("payload").cloned().unwrap_or(Value::Null),
            ts: event["ts"].as_str().unwrap_or_default().to_owned(),
        };
        let mut events: Vec<KnowledgeEvent> = legacy.iter().map(|e| of(&e.event)).collect();
        events.extend(kept.into_iter().map(|e| KnowledgeEvent {
            event_type: e.event_type,
            payload: e.payload,
            ts: e.ts,
        }));
        *self.items.borrow_mut() = events
            .iter()
            .filter(|e| e.event_type == "work.add")
            .filter_map(|e| e.payload["id"].as_str().map(str::to_owned))
            .collect();
        *self.read_to.borrow_mut() = read_to;
        Ok(events)
    }

    fn append(&self, kind: EventKind, payload: Value, ts: &str) -> Result<Value, LogFailure> {
        let input = EventInput {
            event_type: kind.as_str().to_owned(),
            schema_version: 1,
            payload,
            ts: ts.to_owned(),
        };
        let refused = |e: String| log_failure("store-append-failed", e);
        let read_to = self.read_to.borrow().clone();
        // Judged against what was read: a later event the registry reads means it is judged again.
        let written = self
            .ledger
            .borrow_mut()
            .append_after(&read_to, &mut |newer| {
                Ok(if !newer.iter().any(|e| judged_on(&e.event_type)) {
                    Decision::Write(vec![input.clone()])
                } else {
                    Decision::Changed("the stream moved".into())
                })
            })
            .map_err(|e| refused(e.to_string()))?;
        let ack = match written {
            LedgerWritten::Appended(ack) => ack,
            LedgerWritten::Changed(why) => return Err(log_failure(STALE, why)),
        };
        let stored = self
            .ledger
            .borrow()
            .read(&read_to)
            .map_err(|e| refused(e.to_string()))?
            .events
            .into_iter()
            .find(|e| e.origin == ack.origin && e.stream == ack.stream && e.seq == ack.first_seq)
            .ok_or_else(|| refused("the store acknowledged no event".into()))?;
        serde_json::to_value(stored).map_err(|e| refused(e.to_string()))
    }
}

impl RequestItems for ProjectLog<'_> {
    fn exists(&self, id: &str) -> bool {
        self.items.borrow().contains(id)
            || self
                .rows
                .get_or_init(|| {
                    super::backlog_host::row_ids(self.root, &self.writer)
                        .map_err(|refusal| super::backlog_door::refusal_text(&refusal))
                })
                .as_ref()
                .is_ok_and(|rows| rows.contains(id))
    }
}

impl ProjectLog<'_> {
    /// The documentation events of both ledgers and how far the read went, from the kept rows; the ledgers are read
    /// whole only when there are none.
    fn kept(&self) -> Result<(Vec<Envelope>, Positions), String> {
        let state = self
            .ledger
            .borrow_mut()
            .select(DOCUMENTATION_FOLD, &Query::default())
            .map_err(|e| e.to_string())?;
        if state.behind {
            let reading = self
                .ledger
                .borrow()
                .read(&Positions::new())
                .map_err(|e| e.to_string())?;
            return Ok((reading.events, reading.positions));
        }
        let (mut old, mut own) = (Vec::new(), Vec::new());
        // The fold also keeps its counter, under another key.
        for row in state
            .rows
            .into_iter()
            .filter(|row| row.key.starts_with("e:"))
        {
            let event: Envelope = serde_json::from_value(row.value).map_err(|e| e.to_string())?;
            if event.stream == "project" {
                old.push(event);
            } else {
                own.push(event);
            }
        }
        Ok((interleave(old, own), state.covers))
    }

    /// `refused` as the caller reports it, unless the work-item record could not be read: then no request item
    /// was judged against the rows, and the unreadable record is the answer.
    fn judged(&self, refused: CategorisedRefusal) -> CategorisedRefusal {
        match self.rows.get() {
            Some(Err(why)) => CategorisedRefusal::unexpected(format!(
                "the work-item record could not be read to resolve a request item: {why}"
            )),
            _ => refused,
        }
    }
}

/// The registry of the project at `root`: its clone's store, opened once per call.
pub(super) struct Registry {
    clone: StoreClone,
    root: PathBuf,
}

impl Registry {
    pub(super) fn open(root: &Path) -> Result<Self, CategorisedRefusal> {
        let clone = store_host::clone_at(root)
            .map_err(CategorisedRefusal::unexpected)?
            .ok_or_else(|| {
                validation(format!(
                    "{} is not in a repository: the knowledge registry has no store",
                    root.display()
                ))
            })?;
        Ok(Self {
            clone,
            root: root.to_path_buf(),
        })
    }

    fn log(&self) -> Result<ProjectLog<'_>, CategorisedRefusal> {
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let ledger = store_host::split_ledger(&self.root, STREAM, &writer)
            .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?
            .ok_or_else(|| CategorisedRefusal::unexpected("store-no-repository"))?;
        Ok(ProjectLog {
            root: &self.root,
            rows: OnceCell::new(),
            ledger: RefCell::new(ledger),
            writer,
            read_to: RefCell::default(),
            items: RefCell::default(),
        })
    }

    /// The clone whose store the registry is read from.
    pub(super) fn store(&self) -> &StoreClone {
        &self.clone
    }

    /// The registry as the stream holds it now.
    pub(super) fn view(&self) -> Result<View, CategorisedRefusal> {
        self.read().map(|(view, _)| view)
    }

    /// The registry as the stream holds it now, with the captures of the same stream that recorded a doc path.
    pub(super) fn read(&self) -> Result<(View, Vec<(String, String)>), CategorisedRefusal> {
        let log = self.log()?;
        let events = log.read().map_err(log_refusal)?;
        let view = fgos_documentation::knowledge::fold::fold(&events, &log)
            .map_err(|e| log.judged(unfoldable(&e.refusal.message, e.index)))?;
        Ok((
            view,
            fgos_documentation::knowledge::enduser_index::captures(&events),
        ))
    }

    /// Writes one event, judged again from a fresh read while another writer keeps moving the stream.
    fn write(&self, kind: EventKind, payload: Value) -> Result<Written, CategorisedRefusal> {
        let log = self.log()?;
        for _ in 0..APPEND_ATTEMPTS {
            match write(
                &log,
                &log,
                kind,
                payload.clone(),
                &fgos_identity::text::iso_utc_now(),
            ) {
                Ok(written) => return Ok(written),
                Err(WriteError::Log(failure)) if failure.code == STALE => continue,
                Err(WriteError::Refused(refusal)) => {
                    return Err(log.judged(validation(refusal.message)))
                }
                Err(WriteError::Unfoldable(e)) => {
                    return Err(log.judged(unfoldable(&e.refusal.message, e.index)))
                }
                Err(WriteError::Log(failure)) => return Err(log_refusal(failure)),
            }
        }
        Err(CategorisedRefusal::unexpected(
            "the knowledge registry could not be written: the store kept moving",
        ))
    }
}

fn log_refusal(failure: LogFailure) -> CategorisedRefusal {
    CategorisedRefusal::unexpected(format!("{}: {}", failure.code, failure.detail))
}

fn unfoldable(message: &str, index: usize) -> CategorisedRefusal {
    CategorisedRefusal::unexpected(format!(
        "the knowledge registry's history does not fold (event {index}): {message}"
    ))
}

/// Whether `relative` is committed at the `HEAD` of the clone; any failure answers no.
pub(super) fn exists_at_head(clone: &StoreClone, relative: &str) -> bool {
    let Ok(Some(head)) = clone.driver.resolve_commit_ref(&clone.repo, "HEAD") else {
        return false;
    };
    clone
        .driver
        .read_paths_at(
            &clone.repo,
            &head,
            &[relative.as_bytes().to_vec()],
            HEAD_READ_BYTES,
        )
        .map(|reads| {
            reads
                .iter()
                .any(|r| matches!(r.value, PathValue::Blob(_) | PathValue::NotABlob(_)))
        })
        .unwrap_or(false)
}

/// The error code a failed read reports, as Node names it (`ENOENT`, ...), else the error's text.
fn io_code(error: &std::io::Error) -> String {
    match error.raw_os_error() {
        Some(libc_code) => match libc_code {
            2 => "ENOENT".into(),
            13 => "EACCES".into(),
            21 => "EISDIR".into(),
            20 => "ENOTDIR".into(),
            _ => error.to_string(),
        },
        None => error.to_string(),
    }
}

impl KnowledgeRequest {
    fn read_file(&self, file: &str) -> Result<String, std::io::Error> {
        std::fs::read_to_string(self.cwd.join(file))
    }

    /// `--locate-file`: the writer's locate decision, read from a file so no drafted text is spliced into a shell
    /// command; the fold owns every check of its content.
    fn locate_file(&self, verb: &str, file: &str) -> Result<Value, CategorisedRefusal> {
        let text = self.read_file(file).map_err(|e| {
            validation(format!(
                "knowledge {verb}: cannot read --locate-file '{file}': {}",
                io_code(&e)
            ))
        })?;
        serde_json::from_str(&text).map_err(|e| {
            validation(format!(
                "knowledge {verb}: --locate-file '{file}' is not valid JSON: {e}"
            ))
        })
    }
}

/// The answer of a registry write: the stored event and the registry after it.
fn written(written: Written) -> Result<VerbAnswer, CategorisedRefusal> {
    let view = serde_json::to_value(&written.view)
        .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
    Ok(answer(json!({ "event": written.event, "view": view })))
}

pub(super) fn answer(data: Value) -> VerbAnswer {
    VerbAnswer {
        data,
        exit: 0,
        text: None,
    }
}

// ---------------------------------------------------------------------------------------------
// The verbs

pub fn run(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let sub = request.sub.as_deref().unwrap_or_default();
    match (request.verb.as_str(), sub) {
        ("docs-index", _) => super::knowledge_views::docs_index(request),
        ("decision-index", _) => super::knowledge_views::decision_index(request),
        ("knowledge", "status") => super::knowledge_views::status(request),
        ("topic", "register") => topic_register(request),
        ("topic", "rename") => topic_rename(request),
        ("doc", "reserve") => doc_reserve(request),
        ("doc", "register") => doc_register(request),
        ("doc", "promote") => doc_promote(request),
        ("doc", "supersede") => {
            let r = Registry::open(&request.root)?;
            written(r.write(
                EventKind::DocSupersede,
                payload(&[
                    ("docId", opt(request.flag("doc-id"))),
                    ("topicId", opt(request.arg(1, "topic-id"))),
                    ("role", opt(request.arg(2, "role"))),
                    ("supersededBy", opt(request.flag("superseded-by"))),
                ]),
            )?)
        }
        ("doc", "retire") => {
            let r = Registry::open(&request.root)?;
            written(r.write(
                EventKind::DocRetire,
                payload(&[
                    ("docId", opt(request.flag("doc-id"))),
                    ("topicId", opt(request.arg(1, "topic-id"))),
                    ("role", opt(request.arg(2, "role"))),
                ]),
            )?)
        }
        ("knowledge", "attest") => attest(request),
        ("knowledge", "handoff") => handoff(request),
        (verb, sub) => Err(validation(format!("{verb}: unknown subcommand \"{sub}\"."))),
    }
}

fn topic_register(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let topic = KnowledgeRequest::required(
        request.arg(1, "topic-id"),
        "topic register requires topicId positional or --topic-id",
    )?;
    let slug = KnowledgeRequest::required(
        request.flag("purpose-slug"),
        "topic register requires --purpose-slug",
    )?;
    let title = request
        .flag("purpose-title")
        .map_or_else(|| Value::String(slug.clone()), |a| a.value());
    let r = Registry::open(&request.root)?;
    written(r.write(
        EventKind::TopicRegister,
        payload(&[
            ("topicId", text(&topic)),
            ("purposeSlug", text(&slug)),
            ("purposeTitle", Some(title)),
            ("entities", Some(Value::Array(request.list("entities")))),
        ]),
    )?)
}

fn topic_rename(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let topic = KnowledgeRequest::required(
        request.arg(1, "topic-id"),
        "topic rename requires topicId positional or --topic-id",
    )?;
    let r = Registry::open(&request.root)?;
    written(r.write(
        EventKind::TopicRename,
        payload(&[
            ("topicId", text(&topic)),
            ("newPurposeSlug", opt(request.flag("new-purpose-slug"))),
            ("newPurposeTitle", opt(request.flag("new-purpose-title"))),
        ]),
    )?)
}

/// The slot a `doc reserve|register` names: topic, role and current path, positional or by flag.
fn doc_slot(
    request: &KnowledgeRequest,
    sub: &str,
) -> Result<(String, String, String), CategorisedRefusal> {
    Ok((
        KnowledgeRequest::required(
            request.arg(1, "topic-id"),
            &format!("doc {sub} requires topicId"),
        )?,
        KnowledgeRequest::required(request.arg(2, "role"), &format!("doc {sub} requires role"))?,
        KnowledgeRequest::required(
            request.arg(3, "doc-path"),
            &format!("doc {sub} requires currentPath"),
        )?,
    ))
}

fn defaulted(request: &KnowledgeRequest, flag: &str, default: &str) -> Option<Value> {
    Some(
        request
            .flag(flag)
            .map_or_else(|| Value::String(default.to_owned()), |a| a.value()),
    )
}

fn doc_reserve(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let (topic, role, path) = doc_slot(request, "reserve")?;
    let r = Registry::open(&request.root)?;
    written(r.write(
        EventKind::DocReserve,
        payload(&[
            ("topicId", text(&topic)),
            ("role", text(&role)),
            ("currentPath", text(&path)),
            ("framework", defaulted(request, "framework", "diataxis")),
            ("mode", defaulted(request, "mode", "explanation")),
            ("docId", opt(request.flag("doc-id"))),
        ]),
    )?)
}

fn doc_register(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let (topic, role, path) = doc_slot(request, "register")?;
    let r = Registry::open(&request.root)?;
    written(r.write(
        EventKind::DocRegister,
        payload(&[
            ("topicId", text(&topic)),
            ("role", text(&role)),
            ("currentPath", text(&path)),
            ("framework", defaulted(request, "framework", "diataxis")),
            ("mode", defaulted(request, "mode", "explanation")),
            (
                "docLifecycle",
                defaulted(request, "lifecycle", "provisional"),
            ),
            ("aliases", Some(Value::Array(request.list("aliases")))),
            (
                "sourceCaptureIds",
                Some(Value::Array(request.list("source-captures"))),
            ),
            ("docId", opt(request.flag("doc-id"))),
        ]),
    )?)
}

fn has_alias(doc: &Doc, path: &str) -> bool {
    doc.aliases.iter().any(|a| a.as_str() == Some(path))
}

fn doc_promote(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let topic = request.arg(1, "topic-id");
    let role = request.arg(2, "role");
    let doc_path = request.flag("doc-path");
    let r = Registry::open(&request.root)?;
    let view = r.view()?;
    let target: Option<&Doc> = match (&topic, &role, &doc_path) {
        (Some(t), Some(ro), _) if t.truthy() && ro.truthy() => match (t.text(), ro.text()) {
            (Some(t), Some(ro)) => view.slot_doc(t, ro),
            _ => None,
        },
        (_, _, Some(path)) if path.truthy() => {
            match path.text().and_then(|p| resolve_doc_path(&view, p)) {
                Some(Resolved::Many(docs)) => {
                    let ids: Vec<&str> = docs.iter().map(|d| d.doc_id.as_str()).collect();
                    return Err(validation(format!(
                    "doc promote: --doc-path \"{}\" resolves ambiguously to {} docs ({}) — use --topic-id/--role to name the exact doc instead.",
                    path.text().unwrap_or_default(),
                    ids.len(),
                    ids.join(", ")
                )));
                }
                Some(Resolved::One(doc)) => Some(doc),
                None => None,
            }
        }
        _ => None,
    };
    let Some(target) = target else {
        return Err(validation(
            "doc promote: no reserved or provisional doc found for given parameters. Remedy: use 'fgos doc reserve' or 'fgos doc register' to register doc slot first.",
        ));
    };
    if target.doc_lifecycle == Lifecycle::Reserved {
        return Err(validation(format!(
            "doc promote: cannot promote doc '{}' from 'reserved' state. Remedy: register it as provisional first ('fgos doc register').",
            target.doc_id
        )));
    }
    if target.doc_lifecycle != Lifecycle::Provisional {
        return Err(validation(format!(
            "doc promote: doc '{}' is in '{}' state, must be 'provisional'. Remedy: check doc lifecycle state via 'fgos knowledge status'.",
            target.doc_id,
            target.doc_lifecycle.as_str()
        )));
    }
    if let Some(path) = doc_path.as_ref().filter(|p| p.truthy()).and_then(Arg::text) {
        if target.current_path != path && has_alias(target, path) {
            return Err(validation(format!(
                "doc promote: path '{path}' is an alias for currentPath '{0}'. Remedy: pass official currentPath '{0}' to promote.",
                target.current_path
            )));
        }
    }
    if let Some(active) = view
        .active_docs(&target.topic_id, &target.role)
        .find(|d| d.doc_id != target.doc_id)
    {
        return Err(validation(format!(
            "doc promote: activeDoc({}, {}) already exists: '{}'. Remedy: supersede the existing active doc.",
            target.topic_id, target.role, active.current_path
        )));
    }
    if !exists_at_head(&r.clone, &target.current_path) {
        return Err(validation(format!(
            "doc promote: file '{0}' is not committed at git HEAD. Remedy: commit file '{0}' to git HEAD before promoting.",
            target.current_path
        )));
    }
    written(r.write(
        EventKind::DocPromote,
        payload(&[
            ("docId", text(&target.doc_id)),
            ("topicId", text(&target.topic_id)),
            ("role", text(&target.role)),
        ]),
    )?)
}

fn attest(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let doc_path = KnowledgeRequest::required(
        request
            .flag("doc-path")
            .or_else(|| request.positional.get(1).cloned().map(Arg::Text)),
        "knowledge attest requires --doc-path",
    )?;
    let r = Registry::open(&request.root)?;
    let view = r.view()?;
    if !exists_at_head(&r.clone, &doc_path) {
        return Err(validation(format!(
            "knowledge attest: path '{doc_path}' is not committed at git HEAD. Remedy: commit file '{doc_path}' to git HEAD first."
        )));
    }
    // The registry-membership gate is itself gated by docRegistry.enforce (default false), so retrospective items
    // are never deadlocked before the registry is bootstrapped; the HEAD check above always applies.
    let enforce = fgos_config::provider::effective_value(&request.root, "docRegistry.enforce")
        .map_err(|e| CategorisedRefusal::unexpected(format!("{e:?}")))?
        == Some(Value::Bool(true));
    let capture = KnowledgeRequest::required(
        request.flag("capture-id"),
        "knowledge attest requires --capture-id",
    )?;
    let target = match registered_unit(&view, &doc_path) {
        Some(doc) => doc,
        // Enforcement is off and no single live doc carries this path: say so instead of "attested: true".
        None if !enforce => {
            return Ok(answer(json!({
                "attested": false,
                "reason": "docRegistry.enforce is off and this path does not resolve to a single registered currentPath",
                "docPath": doc_path,
                "captureId": capture,
            })));
        }
        None => {
            return Err(validation(match resolve_doc_path(&view, &doc_path) {
                Some(Resolved::Many(docs)) => {
                    let ids: Vec<&str> = docs.iter().map(|d| d.doc_id.as_str()).collect();
                    format!(
                        "knowledge attest: path '{doc_path}' resolves ambiguously to {} docs ({}) — fail-closed rather than guess which one to attest.",
                        ids.len(),
                        ids.join(", ")
                    )
                }
                Some(Resolved::One(doc)) => format!(
                    "knowledge attest: path '{doc_path}' is an ALIAS, not currentPath '{0}'. Remedy: use official currentPath '{0}'.",
                    doc.current_path
                ),
                None => format!(
                    "knowledge attest: path '{doc_path}' is not registered in knowledge registry. Remedy: run 'fgos doc reserve' or 'fgos doc register' first."
                ),
            }));
        }
    };
    let locate = match request.flag("locate-file") {
        None => None,
        Some(file) => Some(request.locate_file(
            "attest",
            &KnowledgeRequest::required(
                Some(file),
                "knowledge attest requires a path after --locate-file",
            )?,
        )?),
    };
    r.write(
        EventKind::DocAttest,
        payload(&[
            ("docId", text(&target.doc_id)),
            ("topicId", text(&target.topic_id)),
            ("role", text(&target.role)),
            ("captureId", text(&capture)),
            ("locate", locate),
        ]),
    )?;
    Ok(answer(json!({
        "attested": true,
        "docId": target.doc_id,
        "currentPath": target.current_path,
        "captureId": capture,
    })))
}

fn handoff(request: &KnowledgeRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let need = |flag: &str, message: &str| KnowledgeRequest::required(request.flag(flag), message);
    let capture = need("capture-id", "knowledge handoff requires --capture-id")?;
    let request_id = need("request", "knowledge handoff requires --request")?;
    let claim = need("claim", "knowledge handoff requires --claim")?;
    let material_file = need(
        "material-file",
        "knowledge handoff requires --material-file",
    )?;
    let locate_file = need("locate-file", "knowledge handoff requires --locate-file")?;
    let material = request.read_file(&material_file).map_err(|e| {
        validation(format!(
            "knowledge handoff: cannot read --material-file '{material_file}': {}",
            io_code(&e)
        ))
    })?;
    let locate = request.locate_file("handoff", &locate_file)?;
    let decision = match request.flag("decision") {
        None => None,
        Some(arg) => Some(KnowledgeRequest::required(
            Some(arg),
            "knowledge handoff requires create or no-place after --decision",
        )?),
    };
    let r = Registry::open(&request.root)?;
    r.write(
        EventKind::CaptureHandoff,
        payload(&[
            ("captureId", text(&capture)),
            ("requestId", text(&request_id)),
            ("claim", text(&claim)),
            ("material", text(&material)),
            ("locate", Some(locate)),
            ("decision", decision.as_deref().and_then(text)),
        ]),
    )?;
    Ok(answer(json!({
        "handedOff": true,
        "captureId": capture,
        "requestId": request_id,
    })))
}

/// The provider of `knowledge.write`.
pub struct KnowledgeProvider {
    descriptor: ProviderDescriptor,
}

impl KnowledgeProvider {
    pub fn for_descriptor(descriptor: ProviderDescriptor) -> Self {
        Self { descriptor }
    }
}

impl OperationProvider for KnowledgeProvider {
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
            events.record_event(&format!("{}.invoked", self.descriptor.provider_id));
            let request = request
                .input
                .downcast_ref::<KnowledgeRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not KnowledgeRequest".into())
                })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match run(request) {
                Ok(answer) => ProviderOutcome::completed(contract, Box::new(answer)),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_event_the_registry_reads_makes_a_write_judged_again() {
        assert!(EventKind::ALL.iter().all(|k| judged_on(k.as_str())));
        assert!(judged_on("work.add"));
        for other in ["work.move", "choice.answered", "supervision.keeper-start"] {
            assert!(!judged_on(other), "{other}");
        }
    }
}
