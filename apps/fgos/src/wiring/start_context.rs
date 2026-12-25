//! `fgos internal start-context compose --protocol 1 [--root <dir>]`: the start text of an agent, composed by
//! `fgos-agent-start-context` (docs/platform/agent-start-context/spec.md).
//!
//! The request is stdin, one JSON `StartRequest` (`packages/agent-start-context/contracts/start-request.v1.json`).
//! The project root is `--root`, else the current directory. The answer is one framed line on stdout, behind
//! [`PREFIX`]: `{ v, protocol, op, result }` with a `StartContext`, `{ v, protocol, op, refusal: { code, message,
//! missing } }` for a named refusal (exit 1), or `{ v, protocol, op, error: { code, message } }` for a failure of the
//! machinery.
//!
//! The adapters: the rule set is the project's `.fgos/instructions/effective/rules.json`, read through the agent
//! context engine's reader; the fact registry is the engine's when-keys with the host's live values (the same
//! `LiveValues` the engine's door uses); each call writes one `fgos.start.context` record through Observe's record
//! door; each registered contributor row gets its adapter here ([`adapter`]). No delivery has a budget yet.
//!
//! The held outside units of the set (text other tools wrote into files an agent CLI reads) are placed by the crate;
//! this host reads, for them, whether a tool is present and which units a CLI already reads from sources above the
//! project ([`outside`]). `fgos internal start-context table [--json] [--root <dir>]` shows what each start costs
//! in outside text, before and after, without starting anything ([`table`]).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;

use fgos_agent_start_context::{
    compose, registered_contributors, AceFacts, AceRules, Contributor, OutsideLoad, Payload,
    PersonaLookup, Personas, Ports, RecordSink, Refusal, RuleSet, StartContext, StartKind,
    StartRecord, StartRequest,
};
use fgos_host_runtime::cli_args::{parse_args, FlagScalar, FlagValue};
use fgos_observe::record::store::{new_record_id, RecordDoor};
use fgos_observe::record::types::{AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION};
use fgos_session_host::rotation::contributor::{HandoffContributor, HANDOFF_CONTRIBUTOR};
use fgos_session_host::rotation::handoff::lineage_dir;
use serde_json::{json, Value};

use super::context_engine::values::LiveValues;
use super::unit_run_host::machine::fgos_dir;

mod outside;
mod table;
pub(crate) mod worker;

pub(crate) use outside::switch_off_in;
use outside::OutsideAdapters;

pub const PROTOCOL: u64 = 1;
/// The prefix of the answer line; any other stdout line is stray output.
pub const PREFIX: &str = "\u{1e}FGOS-START-CONTEXT ";
pub const EXIT_REFUSED: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_VERSION_MISMATCH: i32 = 3;
pub const EXIT_INVALID_REQUEST: i32 = 65;
pub const EXIT_FAILED: i32 = 70;

const RECORD_KIND: &str = "fgos.start.context";
const RULES: &str = "instructions/effective/rules.json";
/// The release's core rules, compiled from this tree's `core/instructions` by `npm run build:skills` and built into
/// the binary, so every project's agents get them whether or not it compiled a set of its own.
const SHIPPED_RULES: &[u8] =
    include_bytes!("../../../../packages/agent-context-engine/shipped/core-rules.json");

/// The rule set a session start composes over: the project's set (its bytes, or none when it compiled none, which is
/// an empty set) with the shipped set merged under it. A set that does not verify refuses.
fn session_rules(project: Option<&[u8]>, shipped: &[u8]) -> Result<AceRules, Refusal> {
    let own = match project {
        Some(bytes) => AceRules::read(bytes)?,
        None => AceRules::empty(),
    };
    Ok(own.with_shipped(AceRules::read(shipped)?))
}

/// The bytes of the project's compiled set; `None` when it has none. An unreadable file reads as empty bytes, which
/// no reader accepts.
fn project_rule_bytes(root: &std::path::Path) -> Option<Vec<u8>> {
    match std::fs::read(fgos_dir(root).join(RULES)) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => Some(Vec::new()),
    }
}

pub fn main(args: &[String]) -> i32 {
    // `table` takes no request on stdin and answers plain text or JSON, not a framed line.
    if args.first().is_some_and(|op| op == "table") {
        return table::main(args);
    }
    let mut input = String::new();
    let (code, line) = match std::io::stdin().read_to_string(&mut input) {
        Ok(_) => run(args, &input),
        Err(e) => error(
            "compose",
            "invalid-request",
            &format!("stdin cannot be read: {e}"),
            EXIT_INVALID_REQUEST,
        ),
    };
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(format!("{PREFIX}{line}\n").as_bytes());
    let _ = out.flush();
    code
}

fn error(op: &str, code: &str, message: &str, exit: i32) -> (i32, Value) {
    (
        exit,
        json!({ "v": 1, "protocol": PROTOCOL, "op": op, "error": { "code": code, "message": message } }),
    )
}

fn refused(refusal: &Refusal) -> (i32, Value) {
    (
        EXIT_REFUSED,
        json!({ "v": 1, "protocol": PROTOCOL, "op": "compose", "refusal": {
            "code": refusal.code.as_str(), "message": refusal.message, "missing": refusal.missing } }),
    )
}

/// The route without a process around it: the exit code and the answer line, which the caller frames.
pub fn run(args: &[String], input: &str) -> (i32, Value) {
    let parsed = match parse_args(&args.iter().map(OsString::from).collect::<Vec<_>>()) {
        Ok(parsed) => parsed,
        Err(err) => return error("", "usage", &err.to_string(), EXIT_USAGE),
    };
    let op = parsed.positional.first().map(String::as_str).unwrap_or("");
    if op != "compose" || parsed.positional.len() > 1 {
        return error(op, "usage", "the one op is compose", EXIT_USAGE);
    }
    if let Some((name, _)) = parsed
        .flags
        .iter()
        .find(|(name, _)| name != "protocol" && name != "root")
    {
        return error(
            op,
            "usage",
            &format!("unknown argument --{name}"),
            EXIT_USAGE,
        );
    }
    match parsed.flag("protocol") {
        Some(FlagValue::One(FlagScalar::Str(v))) if v == &PROTOCOL.to_string() => {}
        _ => {
            return error(
                op,
                "protocol-mismatch",
                &format!("this route speaks --protocol {PROTOCOL}"),
                EXIT_VERSION_MISMATCH,
            )
        }
    }
    let root = match parsed.flag("root") {
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        Some(FlagValue::One(FlagScalar::Str(dir))) => PathBuf::from(dir),
        Some(_) => return error(op, "usage", "--root needs a directory", EXIT_USAGE),
    };
    let request_json: Value = match serde_json::from_str(input.trim()) {
        Ok(value) => value,
        Err(e) => {
            return error(
                op,
                "invalid-request",
                &format!("the request is not JSON: {e}"),
                EXIT_INVALID_REQUEST,
            )
        }
    };
    let mut request = match StartRequest::from_json(&request_json) {
        Ok(request) => request,
        Err(refusal) => return refused(&refusal),
    };
    fill_language(&root, &mut request);
    let bytes = project_rule_bytes(&root);
    let session = matches!(
        request.start_kind(),
        Some(StartKind::Head | StartKind::Worker | StartKind::HandOpened)
    );
    // Setup and agent files project the project's own set into its files; only a session gets the shipped one.
    let read = if session {
        session_rules(bytes.as_deref(), SHIPPED_RULES)
    } else {
        AceRules::read(bytes.as_deref().unwrap_or_default())
    };
    let rules = match read {
        Ok(rules) => rules,
        Err(refusal) => return refused(&refusal),
    };
    let live = match LiveValues::read(&root) {
        Ok(live) => live,
        Err(e) => return error(op, "live-values-unreadable", &e, EXIT_FAILED),
    };
    let sink = ObserveSink {
        root: root.clone(),
        start: request.start_kind().map(|k| k.as_str()).unwrap_or(""),
        launch: request.launch.clone(),
    };
    let outside = outside_adapters(&root, &rules);
    match compose_start(
        &root,
        &request,
        &rules,
        &live,
        &sink,
        outside.as_ref(),
        true,
        None,
    ) {
        Ok(context) => (
            0,
            json!({ "v": 1, "protocol": PROTOCOL, "op": "compose", "result": context_json(&request, &context) }),
        ),
        Err(Failure::Refused(refusal)) => refused(&refusal),
        Err(Failure::Unwired(message)) => error(op, "contributor-unwired", &message, EXIT_FAILED),
    }
}

/// Fills the `language` fact of a request that does not carry it from `startContext.languages` (set, or detected
/// from the marker files at the project root), so every start kind gets it with no change to its builder. Only ids
/// of the marker table count: a value no rule can name would otherwise refuse the start. A read failure or no
/// language leaves the fact out; it never refuses a start.
fn fill_language(root: &std::path::Path, request: &mut StartRequest) {
    if request.has_fact("language") {
        return;
    }
    let Ok(Some(Value::Array(items))) =
        fgos_config::provider::effective_value(root, "startContext.languages")
    else {
        return;
    };
    let known = fgos_config::detect::language_ids();
    let languages: Vec<String> = items
        .iter()
        .filter_map(|item| item.as_str())
        .filter(|id| known.iter().any(|k| k == id))
        .map(str::to_owned)
        .collect();
    if !languages.is_empty() {
        request.list_facts.insert("language".to_owned(), languages);
    }
}

/// Why `compose_start` gave no context.
enum Failure {
    Refused(Refusal),
    /// A registered contributor row has no adapter in this host: a host defect.
    Unwired(String),
}

/// The outside-text adapters, built only when the set holds an outside unit.
fn outside_adapters(root: &std::path::Path, rules: &AceRules) -> Option<OutsideAdapters> {
    rules
        .rules()
        .iter()
        .any(|rule| rule.origin.is_some())
        .then(|| OutsideAdapters::new(root))
}

/// The one composition of a start over the project at `root`: the same ports for a real start and for the table's
/// dry compose (which has no record to write and no live handoff to read, so it passes a no-op sink and
/// `with_contributors: false`).
#[allow(clippy::too_many_arguments)]
fn compose_start(
    root: &std::path::Path,
    request: &StartRequest,
    rules: &AceRules,
    live: &dyn fgos_agent_context_engine::when_keys::ValueSource,
    sink: &dyn RecordSink,
    outside: Option<&OutsideAdapters>,
    with_contributors: bool,
    pinned_persona: Option<&str>,
) -> Result<StartContext, Failure> {
    let facts = AceFacts::new(live);
    // An agent file projects the definitions of the tree it is written into, so its personas resolve from the root
    // alone (`scripts/project-agents.mjs`); every other start reads the active payload's definitions under the
    // project's own.
    let install = if request.start_kind() == Some(StartKind::AgentFile) {
        root.to_path_buf()
    } else {
        crate::active_payload_root().unwrap_or_else(|_| root.to_path_buf())
    };
    let personas = HostPersonas {
        project: root.to_path_buf(),
        install,
        domain: request.facts.get("domain").cloned(),
        pinned: pinned_persona.map(str::to_owned),
    };
    let rows = if with_contributors {
        registered_contributors()
    } else {
        Vec::new()
    };
    let mut adapters: Vec<Option<Box<dyn Contributor>>> = Vec::with_capacity(rows.len());
    for row in &rows {
        adapters.push(adapter(&row.id, request, root).map_err(Failure::Unwired)?);
    }
    let ports = Ports {
        rules,
        facts: &facts,
        record: sink,
        personas: Some(&personas),
        contributors: rows
            .iter()
            .zip(&adapters)
            .filter_map(|(row, found)| found.as_deref().map(|a| (row.clone(), a)))
            .collect(),
        budget_bytes: None,
        tools: outside.map(|o| &o.presence as &dyn fgos_agent_start_context::ToolPresence),
        twins: outside.map(|o| &o.twins as &dyn fgos_agent_start_context::UnselectableSources),
    };
    compose(request, &ports).map_err(Failure::Refused)
}

/// The adapter of one registered contributor row for this start, or None when the start lacks what the adapter
/// reads (a handoff needs the head's persona and session name). A row with no adapter in this host is a defect.
fn adapter(
    id: &str,
    request: &StartRequest,
    root: &std::path::Path,
) -> Result<Option<Box<dyn Contributor>>, String> {
    match id {
        HANDOFF_CONTRIBUTOR => {
            let name = request.payloads.iter().find_map(|p| match p {
                Payload::Session { name } => Some(name.clone()),
                _ => None,
            });
            let (Some(persona), Some(name)) = (request.facts.get("persona"), name) else {
                return Ok(None);
            };
            Ok(lineage_dir(&fgos_dir(root), persona, &name)
                .ok()
                .map(|lineage| {
                    Box::new(HandoffContributor {
                        lineage,
                        project_root: Some(root.to_path_buf()),
                    }) as Box<dyn Contributor>
                }))
        }
        other => Err(format!(
            "the contributor row {other:?} has no adapter in this host"
        )),
    }
}

/// The answer in the shape of start-context.v1.json; `outsideBlocks` is a setup start's alone.
fn context_json(request: &StartRequest, context: &StartContext) -> Value {
    let mut answer = json!({
        "blocks": context.blocks.iter().map(|b| json!({ "id": b.id, "source": b.source, "text": b.text, "bytes": b.bytes })).collect::<Vec<_>>(),
        "matched": context.matched,
        "ruleSetDigest": context.rule_set_digest,
        "record": context.record,
        "dropped": context.dropped.iter().map(|d| json!({ "id": d.id, "reason": d.reason.as_str() })).collect::<Vec<_>>(),
    });
    if request.start_kind() == Some(StartKind::Setup) {
        answer["outsideBlocks"] = Value::Array(
            context
                .outside_blocks
                .iter()
                .map(|b| {
                    json!({
                        "id": b.id,
                        "source": b.source,
                        "load": match b.load {
                            OutsideLoad::Inline => "inline",
                            _ => "skill",
                        },
                        "text": b.text,
                        "bytes": b.bytes,
                    })
                })
                .collect(),
        );
    }
    answer
}

/// Writes the per-start record through Observe's record door. A lost record never changes the answer.
struct ObserveSink {
    root: PathBuf,
    start: &'static str,
    /// The request's launch: written as the record's `start` ref.
    launch: Option<String>,
}

impl RecordSink for ObserveSink {
    fn append(&self, record: &StartRecord) -> String {
        let id = new_record_id();
        let mut attrs = BTreeMap::new();
        let mut put = |key: &str, value: String| {
            attrs.insert(format!("fgos.start.context.{key}"), AttrValue::Str(value));
        };
        put("delivery", record.delivery.clone());
        if !self.start.is_empty() {
            put("start", self.start.to_owned());
        }
        // One object: a single-string fact stays a string, a list fact is an array.
        let mut facts = json!(&record.facts);
        for (key, values) in &record.list_facts {
            facts[key] = json!(values);
        }
        put("facts", facts.to_string());
        put("ruleset", record.rule_set_digest.clone());
        if let Some(shipped) = &record.shipped {
            put("shipped_ruleset", shipped.digest.clone());
            put("shipped_replaced", shipped.replaced.join(","));
            put("project_refused", shipped.refused.join(","));
        }
        put("matched", record.matched.join(","));
        put(
            "blocks",
            record
                .blocks
                .iter()
                .map(|(id, bytes)| format!("{id}={bytes}"))
                .collect::<Vec<_>>()
                .join(","),
        );
        put(
            "dropped",
            record
                .dropped
                .iter()
                .map(|d| format!("{}={}", d.id, d.reason.as_str()))
                .collect::<Vec<_>>()
                .join(","),
        );
        let total: usize = record.blocks.iter().map(|(_, bytes)| bytes).sum();
        let mut measures = vec![
            ("fgos.start.context.bytes", total as u64),
            ("fgos.start.context.block_count", record.blocks.len() as u64),
            (
                "fgos.start.context.dropped_count",
                record.dropped.len() as u64,
            ),
        ];
        // The outside summary appears only for a start whose set holds an outside unit: per tool in the attribute,
        // summed over tools in the measures.
        if !record.outside.is_empty() {
            put(
                "outside",
                record
                    .outside
                    .iter()
                    .map(|o| {
                        format!(
                            "{}={}/{}/{}/{}",
                            o.tool,
                            o.inline_bytes,
                            o.skill_bytes,
                            o.skipped_bytes,
                            o.unselectable_bytes
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(","),
            );
            let sum = |f: fn(&fgos_agent_start_context::OutsideSummary) -> usize| {
                record.outside.iter().map(f).sum::<usize>() as u64
            };
            measures.extend([
                (
                    "fgos.start.context.outside_inline_bytes",
                    sum(|o| o.inline_bytes),
                ),
                (
                    "fgos.start.context.outside_skill_bytes",
                    sum(|o| o.skill_bytes),
                ),
                (
                    "fgos.start.context.outside_skipped_bytes",
                    sum(|o| o.skipped_bytes),
                ),
                (
                    "fgos.start.context.outside_unselectable_bytes",
                    sum(|o| o.unselectable_bytes),
                ),
            ]);
        }
        let observed = Record {
            v: RECORD_VERSION,
            id: id.clone(),
            kind: RECORD_KIND.to_owned(),
            ts: fgos_observe::time::now_iso(),
            end_ts: None,
            subject: SubjectRef {
                kind: "session".to_owned(),
                id: fgos_identity::resolve::resolve_current().id.to_string(),
            },
            refs: self
                .launch
                .iter()
                .map(|id| SubjectRef {
                    kind: "start".to_owned(),
                    id: id.clone(),
                })
                .collect(),
            attrs,
            measures: measures
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.into()))
                .collect(),
            basis: Basis::Observed,
            origin: Origin {
                source: "agent-start-context".to_owned(),
                component: Some("host".to_owned()),
                host: Some(fgos_process::facts::host()),
                ..Origin::default()
            },
            redaction: None,
            detail: None,
        };
        let _ = RecordDoor::new(
            self.root.clone(),
            super::observe_declarations::embedded_declarations(),
            None,
        )
        .write(observed);
        id
    }
}

/// The persona definitions of the project and the payload, through the host's one lookup.
struct HostPersonas {
    project: PathBuf,
    install: PathBuf,
    /// The start's `domain` fact: its `agents/` layer is searched too.
    domain: Option<String>,
    /// The persona text pinned at binding, read instead of a file.
    pinned: Option<String>,
}

impl Personas for HostPersonas {
    fn lookup(&self, persona: &str) -> PersonaLookup {
        super::unit_run_host::persona::persona_lookup(
            persona,
            self.pinned.as_deref(),
            &self.project,
            &self.install,
            self.domain.as_deref(),
        )
    }
}
