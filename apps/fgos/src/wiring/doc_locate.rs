//! `fgos doc locate`, served by the host; the other `doc` sub-verbs stay in the payload. This module carries the
//! call to the `fgos-documentation` crate: what it hands over (the project, its corpus `<project>/docs`, the machine
//! model folder and the host's worker launcher), the answer as the `fgos.v1` envelope, and one `fgos.doc.locate`
//! record per call. What locate answers is the crate's; the index, its worker and its lifecycle verb belong to the
//! `doc-locate` search space (`search_space.rs`).

use super::agents::PayloadRoot;
use super::knowledge::Registry;
use super::search_space::{self, completed, HostLauncher, HostReadLock};
use crate::routing::Call;
use fgos_documentation::knowledge::view::View;
use fgos_documentation::locate::{locate, mark_registration};
use fgos_documentation::port::{Answer, IndexKind, LocateError, Query, Registration, TERMS_MAX};
use fgos_documentation::profile;
use fgos_documentation::scan::FsMentionScanner;
use fgos_documentation::space::{EmbedderChoice, EvalError, LocateHome, SpaceLocator};
use fgos_documentation::writer_door::ticket::Intended;
use fgos_execution_engine::confinement::driver::bwrap::CONFINED_MARKER_ENV;
use fgos_host_runtime::cli_args::{parse_args_repeating, FlagScalar, FlagValue, ParsedArgs};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_observe::record::store::{new_record_id, RecordDoor, WriteOutcome};
use fgos_observe::record::types::{
    AttrValue, Basis, Origin, Record, Redaction, SubjectRef, DETAIL_MAX_BYTES, RECORD_VERSION,
};
use fgos_semantic_search::{status, IndexHome, IndexState, DOC_LOCATE};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::{Duration, Instant};

pub const LOCATE_OPERATION_ID: &str = "doc.locate";

/// Set on the call main's installed `fgos` makes to build an index that never existed: its record says so, and the
/// count of real calls leaves it out.
pub const REFRESH_ENV: &str = "FGOS_DOC_LOCATE_REFRESH";

/// The environment variable that names the outbox of the attempt this call runs in, where a call that cannot write
/// main's store leaves its records for the host to collect when the attempt ends.
pub const OUTBOX_ENV: &str = fgos_execution_engine::settlement::ATTEMPT_OUTBOX_ENV;

/// The record kind of one locate call.
pub const LOCATE_KIND: &str = "fgos.doc.locate";

/// The redaction rule a locate record's `detail` follows: drafts only as sha256 digests, never their text, plus the
/// repository paths of the top candidates and of the documents the scan found that the search did not return. A term
/// is draft text, so it never appears.
const DETAIL_REDACTION_REV: &str = "doc-locate-draft-digests.v2";

pub const LOCATE_DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(LOCATE_OPERATION_ID),
    operation_id: OperationId::from_static(LOCATE_OPERATION_ID),
    component_class: Cow::Borrowed("documentation"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("doc.locate.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("doc.locate.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// One call, as the projector read it. `root` is the project the doors resolved.
#[derive(Debug, Clone)]
pub struct DocRequest {
    pub root: PathBuf,
    pub verb: DocVerb,
}

#[derive(Debug, Clone)]
pub enum DocVerb {
    Locate {
        query: Query,
        /// `--intend`: the place the writer meant to write before it searched; the ticket copies it from the answer.
        intend: Option<Intended>,
        json: bool,
    },
    /// `doc locate --eval <gold>`: the gold set's text (YAML `cases:`) with repository paths.
    LocateEval { gold: String, json: bool },
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// The flags of `doc locate` that collect every use; the shared parser keeps only the last use of any other flag.
const REPEATED_FLAGS: &[&str] = &["--draft", "--draft-file", "--area", "--question", "--exact"];

/// Every value of a flag that may repeat; a flag given without a value is refused.
fn values(parsed: &ParsedArgs, name: &str, sub: &str) -> Result<Vec<String>, CategorisedRefusal> {
    let scalar = |value: &FlagScalar| match value {
        FlagScalar::Str(text) => Ok(text.clone()),
        FlagScalar::Bool => Err(validation(format!("doc {sub} --{name} needs a value"))),
    };
    match parsed.flag(name) {
        None => Ok(Vec::new()),
        Some(FlagValue::One(value)) => Ok(vec![scalar(value)?]),
        Some(FlagValue::Many(all)) => all.iter().map(scalar).collect(),
    }
}

/// Reads `doc locate --draft <text>... --draft-file <path>... [--area <v>]... [--question <v>]... [--json]`,
/// and `doc locate --eval <gold> [--json]`. A draft or gold file is read here, so an unreadable one is the caller's
/// error.
pub fn project_request(args: &[OsString], root: PathBuf) -> Result<DocRequest, CategorisedRefusal> {
    let call = Call::new(args);
    let verb = match call.sub_word() {
        Some("locate") => {
            let repeated = parse_args_repeating(args.get(1..).unwrap_or_default(), REPEATED_FLAGS)
                .map_err(|e| validation(e.to_string()))?;
            let json = call.switch("json").map_err(validation)?;
            let mut parts = values(&repeated, "draft", "locate")?;
            for file in values(&repeated, "draft-file", "locate")? {
                parts.push(read_caller_file(&file, "draft-file")?);
            }
            if let Some(file) = call.value("eval").map_err(validation)? {
                if !parts.is_empty() {
                    return Err(validation(
                        "doc locate --eval measures a gold set; it takes no --draft or --draft-file",
                    ));
                }
                return Ok(DocRequest {
                    root,
                    verb: DocVerb::LocateEval {
                        gold: read_caller_file(&file, "eval")?,
                        json,
                    },
                });
            }
            DocVerb::Locate {
                query: Query {
                    parts,
                    area: values(&repeated, "area", "locate")?,
                    question: values(&repeated, "question", "locate")?,
                    exact: values(&repeated, "exact", "locate")?,
                },
                intend: call
                    .value("intend")
                    .map_err(validation)?
                    .map(|text| Intended::parse(&text))
                    .transpose()
                    .map_err(validation)?,
                json,
            }
        }
        other => {
            return Err(validation(format!(
                "no host-served doc sub-verb named {}",
                other.unwrap_or("")
            )))
        }
    };
    Ok(DocRequest { root, verb })
}

/// A file the caller named, relative to the working directory; an unreadable one is the caller's error.
pub(super) fn read_caller_file(file: &str, flag: &str) -> Result<String, CategorisedRefusal> {
    let path = if Path::new(file).is_absolute() {
        PathBuf::from(file)
    } else {
        std::env::current_dir().unwrap_or_default().join(file)
    };
    std::fs::read_to_string(&path)
        .map_err(|e| validation(format!("doc locate --{flag} {file}: {e}")))
}

/// The corpus of the project at `root`, or the caller's refusal when there is none.
fn docs_root(root: &Path, purpose: &str) -> Result<PathBuf, CategorisedRefusal> {
    let docs = root.join("docs");
    if docs.is_dir() {
        return Ok(docs);
    }
    Err(CategorisedRefusal::new(
        "precondition",
        format!(
            "no corpus to {purpose}: {} is not a directory [no-docs]",
            docs.display()
        ),
    ))
}

/// The linked worktree the call stands in and the main checkout it belongs to; `None` in the main checkout itself
/// or outside git. The project root the doors resolved is main's whenever the caller passed `--dir <main>`, which a
/// worktree without its own `.fgos/` must, so the worktree is read from the working directory. A checkout git does
/// not vouch for (`untrusted-worktree`, an unreadable main repository) is refused, never read as the main checkout:
/// the rule that main's copy of the config and scripts is used would be void.
pub(super) fn linked_checkout() -> Result<Option<(PathBuf, PathBuf)>, CategorisedRefusal> {
    let Some(cwd) = std::env::current_dir()
        .ok()
        .and_then(|dir| std::fs::canonicalize(dir).ok())
    else {
        return Ok(None);
    };
    let main = match fgos_git::main_checkout_root(&cwd) {
        Ok(Some(main)) => main,
        Ok(None) => return Ok(None),
        Err(e) => {
            return Err(CategorisedRefusal::new(
                "precondition",
                format!(
                    "the checkout at {} cannot be vouched for as main or as a linked worktree of it: {} \
                     [untrusted-worktree]",
                    cwd.display(),
                    e.cause
                ),
            ))
        }
    };
    let Some(top) = cwd.ancestors().find(|dir| dir.join(".git").exists()) else {
        return Ok(None);
    };
    Ok((top != main).then(|| (top.to_path_buf(), main)))
}

/// Opens the locator of the project at `root` over `docs`, starting the index worker when none runs. From a linked
/// worktree (`main` is its main checkout) it reads main's index over main's `docs/` and writes nothing: the index
/// records the directory it was built for, and opening it for another one would delete it.
fn open_locator(
    root: &Path,
    docs: &Path,
    main: Option<&Path>,
) -> Result<SpaceLocator, LocateError> {
    let model_dir = search_space::model_dir();
    match main {
        None => SpaceLocator::open(&LocateHome {
            project_root: root,
            docs_root: docs,
            model_dir: &model_dir,
            embedder: EmbedderChoice::Model,
            launcher: Some(&HostLauncher),
            read_lock: None,
            reader: false,
        }),
        Some(main) => SpaceLocator::open(&LocateHome {
            project_root: main,
            docs_root: &docs_root(main, "locate in").map_err(|e| LocateError::Failed(e.message))?,
            model_dir: &model_dir,
            embedder: EmbedderChoice::Model,
            launcher: None,
            read_lock: Some(&HostReadLock),
            reader: true,
        }),
    }
}

/// The knowledge registry the marks of one call are judged against: the main checkout's, where `knowledge attest`
/// runs, also when the call stands in a linked worktree. It opens the store for reading, without store admission.
fn read_registry(root: &Path) -> Result<View, String> {
    let main = linked_checkout()
        .map_err(|e| e.message)?
        .map(|(_, main)| main);
    Registry::open(main.as_deref().unwrap_or(root))
        .and_then(|registry| registry.view())
        .map_err(|e| e.message)
}

/// The locate answer, or the caller's refusal. From a linked worktree the mention scan reads the worktree, the
/// index is main's, and a candidate whose file is gone from the worktree is dropped.
pub(super) fn answer_locate(root: &Path, query: &Query) -> Result<Answer, CategorisedRefusal> {
    let linked = linked_checkout()?;
    let here = linked.as_ref().map_or(root, |(worktree, _)| worktree);
    let main = linked.as_ref().map(|(_, main)| main.clone());
    let docs = docs_root(here, "locate in")?;
    profile::check_region(&docs, &query.area, &query.question).map_err(validation)?;
    let mut answer = locate(
        || open_locator(root, &docs, main.as_deref()),
        &FsMentionScanner::new(&docs),
        query,
    )
    .map_err(|e| match e {
        LocateError::Invalid(message) => validation(message),
        LocateError::Failed(message) => CategorisedRefusal::unexpected(message),
    })?;
    if let Some(main) = &main {
        drop_missing(&mut answer, here);
        if std::env::var_os(CONFINED_MARKER_ENV).is_none() {
            refresh_main_index(main, query);
        }
    }
    Ok(answer)
}

/// Leaves out the candidates whose file is not in the worktree (main's index may hold a document this branch
/// removed or has not got yet), and numbers the rest again.
fn drop_missing(answer: &mut Answer, worktree: &Path) {
    for part in &mut answer.parts {
        part.candidates.retain(|c| worktree.join(&c.path).is_file());
        for (n, candidate) in part.candidates.iter_mut().enumerate() {
            candidate.rank = n + 1;
        }
    }
}

/// Asks main's installed `fgos` to bring its index up to date, detached, so only the active release ever writes
/// that index. Only when someone asks (no timer), and nothing starts while a worker holds the index. A space never
/// built on this machine is not built by `search-space status`: there the installed `fgos doc locate` runs in main
/// with the same draft, once, marked as a refresh so it is not counted.
fn refresh_main_index(main: &Path, query: &Query) {
    let installed = fgos_host_runtime::activation::workspace_shim_path(main);
    if !installed.is_file() {
        return;
    }
    let model_dir = search_space::model_dir();
    let home = IndexHome {
        project_root: main,
        model_dir: &model_dir,
        embedder: EmbedderChoice::Model,
    };
    let space = fgos_documentation::space::space();
    let seen = status(&space, &home, None);
    let (argv, env): (Vec<OsString>, Vec<(OsString, OsString)>) = match seen.state {
        _ if seen.worker_running => return,
        IndexState::Absent => {
            let mut argv: Vec<OsString> =
                vec![installed.into_os_string(), "doc".into(), "locate".into()];
            for part in query.parts.iter().filter(|p| !p.trim().is_empty()) {
                argv.extend(["--draft".into(), part.into()]);
            }
            (argv, vec![(REFRESH_ENV.into(), "1".into())])
        }
        _ => (
            vec![
                installed.into_os_string(),
                "search-space".into(),
                "status".into(),
                "--space".into(),
                DOC_LOCATE.into(),
                "--wait".into(),
                "1".into(),
            ],
            Vec::new(),
        ),
    };
    start_detached(&argv, main, &env);
}

#[cfg(unix)]
fn start_detached(argv: &[OsString], cwd: &Path, env: &[(OsString, OsString)]) {
    // A refresh that cannot start leaves the answer as it is; the next call asks again.
    let _ = fgos_process::mapped::spawn_detached(argv, cwd, env, &[], None);
}

#[cfg(not(unix))]
fn start_detached(_argv: &[OsString], _cwd: &Path, _env: &[(OsString, OsString)]) {}

/// The locate measurement over a gold set, only on a ready index: a partial index would measure the text branch
/// alone. Opening the locator starts the worker when none runs, so a later call finds the index ready.
fn answer_eval(root: &Path, gold: &str) -> Result<serde_json::Value, CategorisedRefusal> {
    let docs = docs_root(root, "measure")?;
    let locator = open_locator(root, &docs, None)
        .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
    locator.eval(gold).map_err(|e| match e {
        EvalError::NotReady {
            state,
            eta_s,
            worker_started,
        } => CategorisedRefusal::new(
            "precondition",
            format!(
                "the locate index is {}{}{}; run `fgos search-space status --space {DOC_LOCATE} --wait 900` and \
                 measure again [index-not-ready]",
                kind_name(state),
                eta_s
                    .map(|s| format!(", about {s} s left"))
                    .unwrap_or_default(),
                if worker_started {
                    "; the index worker was started"
                } else {
                    ""
                }
            ),
        ),
        EvalError::Invalid(why) => validation(why),
        EvalError::Failed(why) => CategorisedRefusal::unexpected(why),
    })
}

/// The measurement as a person reads it.
fn eval_text(out: &serde_json::Value) -> String {
    format!(
        "{} cases, {} with an owner: recall@3 {}, recall@10 {}; right section first {} of {}; {} misses\n",
        out["cases"],
        out["owned"],
        out["recall@3"],
        out["recall@10"],
        out["section"]["first"],
        out["section"]["cases"],
        out["misses"].as_array().map_or(0, Vec::len)
    )
}

/// The answer as a person reads it: the state when partial, then each part's candidates.
fn human(answer: &Answer) -> String {
    let mut out = String::new();
    if answer.partial {
        let _ = writeln!(out, "partial: index {}", kind_name(answer.state));
    }
    if let Some(action) = &answer.action {
        let _ = writeln!(out, "  {action}");
    }
    if let Some(stale) = answer.stale_documents.filter(|n| *n > 0) {
        let _ = writeln!(
            out,
            "the index is behind: {stale} document{} of the corpus changed since it was last written",
            if stale == 1 { "" } else { "s" }
        );
    }
    for (n, part) in answer.parts.iter().enumerate() {
        if answer.parts.len() > 1 {
            let _ = writeln!(out, "part {}:", n + 1);
        }
        if part.candidates.is_empty() {
            let _ = writeln!(out, "  no candidate");
        }
        for c in &part.candidates {
            let section = if c.section.is_empty() {
                String::new()
            } else {
                format!(" § {}", c.section.join(" > "))
            };
            let axes: Vec<String> = c.axes.iter().map(|(k, v)| format!("{k}={v}")).collect();
            let outside = if c.outside_region {
                " [outside region]"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "  {:>2}. {}{section} ({}){outside} [{}]",
                c.rank,
                c.path,
                axes.join(", "),
                registration_name(c.registration)
            );
        }
        if part.dropped_terms > 0 {
            let _ = writeln!(
                out,
                "  {} more terms were not scanned (at most {TERMS_MAX} per part)",
                part.dropped_terms
            );
        }
        for m in &part.mentions {
            let _ = writeln!(
                out,
                "  mentions of `{}`: {} section{}{}",
                m.term,
                m.total,
                if m.total == 1 { "" } else { "s" },
                if m.truncated {
                    format!(" (first {} listed)", m.sections.len())
                } else {
                    String::new()
                }
            );
            let mut sections: Vec<_> = m.sections.iter().collect();
            sections.sort_by_key(|s| !s.missed_by_search);
            for s in sections {
                let section = if s.section.is_empty() {
                    String::new()
                } else {
                    format!(" § {}", s.section.join(" > "))
                };
                let mark = if s.missed_by_search {
                    "[missed by search] "
                } else {
                    ""
                };
                let _ = writeln!(out, "    {mark}{}:{}{section}", s.path, s.line);
            }
        }
    }
    out
}

/// The sections the scan found in documents the search did not return, across parts: how many mentions in all, and
/// the documents (each once, in order of first appearance).
fn mention_counts(answer: &Answer) -> (usize, Vec<&str>) {
    let mut total = 0;
    let mut terms: Vec<&str> = Vec::new();
    let mut missed: Vec<&str> = Vec::new();
    for m in answer.parts.iter().flat_map(|p| &p.mentions) {
        if !terms.contains(&m.term.as_str()) {
            terms.push(&m.term);
            total += m.total;
        }
        for at in &m.sections {
            if at.missed_by_search && !missed.contains(&at.path.as_str()) {
                missed.push(&at.path);
            }
        }
    }
    (total, missed)
}

/// How a candidate's mark reads in the text form.
fn registration_name(registration: Registration) -> &'static str {
    match registration {
        Registration::Registered => "registered",
        Registration::Unregistered => "not registered",
        Registration::Unknown => "registration unknown",
    }
}

/// The `fgos.doc.locate.state` of a call that failed before it had an answer.
const FAILED_STATE: &str = "failed";

/// One `fgos.doc.locate` record: what was asked (only digests of the drafts, never their text) and what came back,
/// or `None` for a call that failed. Its id is minted here, so a record that travels through an attempt's outbox and
/// is collected twice is written once.
fn locate_record(
    query: &Query,
    answer: Option<&Answer>,
    took: Duration,
    refresh: bool,
    intend: Option<&Intended>,
) -> Record {
    let none = Answer {
        partial: true,
        state: IndexKind::Broken,
        action: None,
        parts: Vec::new(),
        group: None,
        index_updated_ms: None,
        stale_documents: None,
    };
    let answered = answer.is_some();
    let answer = answer.unwrap_or(&none);
    let mut detail = String::new();
    for part in &query.parts {
        let _ = writeln!(
            detail,
            "draft sha256:{:x}",
            Sha256::digest(part.trim().as_bytes())
        );
    }
    for (n, part) in answer.parts.iter().enumerate() {
        if let Some(top) = part.candidates.first() {
            let _ = writeln!(detail, "top {}: {}", n + 1, top.path);
        }
    }
    let (mentions, missed) = mention_counts(answer);
    for path in &missed {
        let _ = writeln!(detail, "missed by search: {path}");
    }
    let mut cut = detail.len().min(DETAIL_MAX_BYTES);
    while !detail.is_char_boundary(cut) {
        cut -= 1;
    }
    detail.truncate(cut);
    let state = if answered {
        kind_name(answer.state)
    } else {
        FAILED_STATE.to_owned()
    };
    let mut attrs = BTreeMap::new();
    if refresh {
        attrs.insert("fgos.doc.locate.refresh".to_owned(), AttrValue::Bool(true));
    }
    attrs.insert(
        "fgos.doc.locate.partial".to_owned(),
        AttrValue::Bool(answer.partial),
    );
    attrs.insert("fgos.doc.locate.state".to_owned(), AttrValue::Str(state));
    if let Some(intend) = intend {
        attrs.insert(
            "fgos.doc.locate.intended".to_owned(),
            AttrValue::Str(intend.label()),
        );
    }
    if !query.area.is_empty() {
        attrs.insert(
            "fgos.doc.locate.area".to_owned(),
            AttrValue::Str(query.area.join(",")),
        );
    }
    if !query.question.is_empty() {
        attrs.insert(
            "fgos.doc.locate.question".to_owned(),
            AttrValue::Str(query.question.join(",")),
        );
    }
    let candidates: usize = answer.parts.iter().map(|p| p.candidates.len()).sum();
    let measures = [
        ("fgos.doc.locate.duration", took.as_millis() as u64),
        (
            "fgos.doc.locate.parts",
            query.parts.iter().filter(|p| !p.trim().is_empty()).count() as u64,
        ),
        ("fgos.doc.locate.candidates", candidates as u64),
        ("fgos.doc.locate.mentions", mentions as u64),
        ("fgos.doc.locate.missed_by_search", missed.len() as u64),
    ];
    Record {
        v: RECORD_VERSION,
        id: new_record_id(),
        kind: LOCATE_KIND.to_owned(),
        ts: fgos_observe::time::now_iso(),
        end_ts: None,
        subject: SubjectRef {
            kind: "session".to_owned(),
            id: fgos_identity::resolve::resolve_current().id.to_string(),
        },
        refs: Vec::new(),
        attrs,
        measures: measures
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.into()))
            .collect(),
        basis: Basis::Observed,
        origin: Origin {
            source: "documentation".to_owned(),
            component: Some("host".to_owned()),
            host: Some(fgos_process::facts::host()),
            ..Origin::default()
        },
        redaction: (!detail.is_empty()).then(|| Redaction {
            rev: DETAIL_REDACTION_REV.to_owned(),
        }),
        detail: (!detail.is_empty()).then_some(detail),
    }
}

/// Writes the record of one call to main's store. Where that cannot be written (a cage whose store is read-only),
/// appends it to `records.jsonl` in the attempt's outbox, which the host collects when the attempt ends. A lost
/// record never changes the answer.
pub(super) fn write_record(
    store_root: &Path,
    payload_root: PayloadRoot,
    outbox: Option<&Path>,
    record: Record,
) {
    let door = RecordDoor::new(
        store_root.to_path_buf(),
        super::observe_declarations::embedded_declarations(),
        payload_root().ok(),
    );
    if let WriteOutcome::Failed(_) = door.write(record.clone()) {
        if let Some(outbox) = outbox {
            append_to_outbox(outbox, &record);
        }
    }
}

/// One line of `records.jsonl` in the outbox.
fn append_to_outbox(outbox: &Path, record: &Record) {
    use std::io::Write as _;
    let Ok(line) = serde_json::to_string(record) else {
        return;
    };
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(outbox.join(fgos_execution_engine::settlement::OUTBOX_RECORDS_FILE))
        .and_then(|mut file| writeln!(file, "{line}"));
}

fn answer(
    request: &DocRequest,
    payload_root: PayloadRoot,
) -> Result<VerbAnswer, CategorisedRefusal> {
    match &request.verb {
        DocVerb::Locate {
            query,
            intend,
            json,
        } => {
            let started = Instant::now();
            // The registry is read beside the search, and before the record so its duration includes the read.
            let (mut result, registry) = std::thread::scope(|scope| {
                let registry = scope.spawn(|| read_registry(&request.root));
                let result = answer_locate(&request.root, query);
                let registry = registry
                    .join()
                    .unwrap_or_else(|_| Err("the registry read panicked".to_owned()));
                (result, registry)
            });
            if let Ok(answer) = &mut result {
                mark_registration(answer, registry.as_ref().map_err(String::as_str));
            }
            // Every call counts: a refused or failed one leaves a record too.
            // A refused checkout already refused the answer above; the record then goes to the resolved root.
            let store_root = linked_checkout()
                .ok()
                .flatten()
                .map_or_else(|| request.root.clone(), |(_, main)| main);
            let outbox = std::env::var_os(OUTBOX_ENV).map(PathBuf::from);
            write_record(
                &store_root,
                payload_root,
                outbox.as_deref(),
                locate_record(
                    query,
                    result.as_ref().ok(),
                    started.elapsed(),
                    std::env::var_os(REFRESH_ENV).is_some(),
                    intend.as_ref(),
                ),
            );
            let answer = result?;
            let mut data = serde_json::to_value(&answer)
                .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
            if let Some(updated) = answer
                .index_updated_ms
                .and_then(|ms| fgos_host_runtime::civil_time::format_unix_millis_rfc3339(ms, 0))
            {
                data["indexUpdatedAt"] = serde_json::Value::String(updated);
            }
            if let Some(intend) = intend {
                data["intended"] = intend.to_value();
            }
            Ok(VerbAnswer {
                text: (!json).then(|| human(&answer)),
                data,
                exit: 0,
            })
        }
        DocVerb::LocateEval { gold, json } => {
            let out = answer_eval(&request.root, gold)?;
            let text = eval_text(&out);
            completed(&out, *json, text)
        }
    }
}

/// The wire name of an index state (`model-missing`, ...).
fn kind_name(kind: IndexKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The provider of `doc.locate`.
pub struct DocProvider {
    descriptor: ProviderDescriptor,
    payload_root: PayloadRoot,
}

impl DocProvider {
    pub fn new(payload_root: PayloadRoot) -> Self {
        Self {
            descriptor: LOCATE_DESCRIPTOR,
            payload_root,
        }
    }
}

impl OperationProvider for DocProvider {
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
            events.record_event(&format!("{LOCATE_OPERATION_ID}.invoked"));
            let request = request.input.downcast_ref::<DocRequest>().ok_or_else(|| {
                ProviderError::SemanticValidation("input is not DocRequest".into())
            })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match answer(request, self.payload_root) {
                Ok(verb_answer) => ProviderOutcome::completed(contract, Box::new(verb_answer)),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_locate_call_reads_repeated_drafts_draft_files_and_the_guessed_region() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-doc-locate-projector-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("draft.md");
        std::fs::write(&file, "from a file").unwrap();
        let request = project_request(
            &os(&[
                "doc",
                "locate",
                "--draft",
                "one",
                "--draft",
                "two",
                "--draft-file",
                file.to_str().unwrap(),
                "--area",
                "git",
                "--question",
                "choice",
                "--exact",
                "a.b (c)",
                "--exact",
                "second",
                "--json",
            ]),
            dir.clone(),
        )
        .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        match &request.verb {
            DocVerb::Locate { query, json, .. } => {
                assert_eq!(query.parts, vec!["one", "two", "from a file"]);
                assert_eq!(query.area, vec!["git"]);
                assert_eq!(query.question, vec!["choice"]);
                assert_eq!(query.exact, vec!["a.b (c)", "second"]);
                assert!(*json);
            }
            other => panic!("expected locate, got {other:?}"),
        }
    }

    #[test]
    fn an_unreadable_draft_file_and_a_sub_verb_the_host_does_not_serve_are_the_callers_errors() {
        let missing = project_request(
            &os(&["doc", "locate", "--draft-file", "/nonexistent/draft.md"]),
            PathBuf::new(),
        );
        assert_eq!(missing.unwrap_err().category, "validation");
        let retired = project_request(&os(&["doc", "index", "status"]), PathBuf::new());
        assert_eq!(retired.unwrap_err().category, "validation");
    }

    #[test]
    fn the_record_counts_mentions_and_names_missed_documents_but_never_a_term() {
        use fgos_documentation::port::{Candidate, Mention, MentionAt, Part};
        let at = |path: &str, missed: bool| MentionAt {
            path: path.into(),
            section: vec!["H".into()],
            line: 3,
            missed_by_search: missed,
            registration: Registration::Unknown,
        };
        let query = Query {
            parts: vec!["x".into()],
            exact: vec!["topsecretterm".into()],
            ..Query::default()
        };
        let answer = Answer {
            partial: false,
            state: IndexKind::Ready,
            action: None,
            parts: vec![Part {
                candidates: vec![Candidate {
                    rank: 1,
                    path: "docs/found.md".into(),
                    title: String::new(),
                    section: Vec::new(),
                    excerpt: None,
                    axes: BTreeMap::new(),
                    outside_region: false,
                    registration: Registration::Unknown,
                }],
                mentions: vec![Mention {
                    term: "topsecretterm".into(),
                    total: 30,
                    truncated: false,
                    sections: vec![
                        at("docs/found.md", false),
                        at("docs/missed.md", true),
                        at("docs/missed.md", true),
                    ],
                }],
                ..Part::default()
            }],
            group: None,
            index_updated_ms: None,
            stale_documents: None,
        };
        let mut answer = answer;
        let second_part = answer.parts[0].clone();
        answer.parts.push(second_part);
        let record = locate_record(&query, Some(&answer), Duration::from_millis(1), false, None);
        let detail = record.detail.clone().unwrap();
        assert!(!detail.contains("topsecretterm"), "{detail}");
        assert!(detail.contains("top 1: docs/found.md"), "{detail}");
        assert_eq!(
            detail.matches("missed by search: docs/missed.md").count(),
            1
        );
        assert!(detail.find("top 1").unwrap() < detail.find("missed by").unwrap());
        assert_eq!(
            record.measures["fgos.doc.locate.mentions"].as_u64(),
            Some(30),
            "a term counts once by its total, even when two parts carry it"
        );
        assert_eq!(
            record.measures["fgos.doc.locate.missed_by_search"].as_u64(),
            Some(1)
        );
        assert_eq!(record.redaction.unwrap().rev, "doc-locate-draft-digests.v2");
        let text = human(&answer);
        assert!(
            text.find("[missed by search] docs/missed.md:3").unwrap()
                < text.find("docs/found.md:3").unwrap(),
            "{text}"
        );
    }

    #[test]
    fn the_text_form_marks_each_candidate_and_prints_the_action_of_a_full_answer_too() {
        use fgos_documentation::port::{Candidate, Part};
        let candidate = |rank, registration| Candidate {
            rank,
            path: format!("docs/{rank}.md"),
            title: String::new(),
            section: Vec::new(),
            excerpt: None,
            axes: BTreeMap::new(),
            outside_region: false,
            registration,
        };
        let text = human(&Answer {
            partial: false,
            state: IndexKind::Ready,
            action: Some("the knowledge registry could not be read: gone".into()),
            parts: vec![Part {
                candidates: vec![
                    candidate(1, Registration::Registered),
                    candidate(2, Registration::Unregistered),
                    candidate(3, Registration::Unknown),
                ],
                ..Part::default()
            }],
            group: None,
            index_updated_ms: None,
            stale_documents: None,
        });
        assert!(
            text.contains("could not be read: gone") && !text.contains("partial"),
            "{text}"
        );
        for line in [
            "docs/1.md () [registered]",
            "docs/2.md () [not registered]",
            "docs/3.md () [registration unknown]",
        ] {
            assert!(text.contains(line), "{line}: {text}");
        }
    }

    #[test]
    fn the_record_keeps_draft_digests_never_the_draft_text() {
        let query = Query {
            parts: vec!["a secret draft sentence".into()],
            ..Query::default()
        };
        let answer = Answer {
            partial: true,
            state: fgos_documentation::port::IndexKind::Starting,
            action: None,
            parts: Vec::new(),
            group: None,
            index_updated_ms: None,
            stale_documents: None,
        };
        let record = locate_record(&query, Some(&answer), Duration::from_millis(7), false, None);
        let detail = record.detail.clone().unwrap();
        assert!(!detail.contains("secret"), "{detail}");
        assert!(detail.starts_with("draft sha256:"), "{detail}");
        assert_eq!(
            record.attrs["fgos.doc.locate.partial"],
            AttrValue::Bool(true)
        );
        let door = RecordDoor::new(
            std::env::temp_dir(),
            super::super::observe_declarations::embedded_declarations(),
            None,
        );
        assert!(!record.id.is_empty(), "the caller mints the id");
        assert_eq!(
            door.admits(&record),
            Ok(()),
            "the declared kind admits the record"
        );
    }

    #[test]
    fn a_failed_call_leaves_a_record_with_the_failed_state_and_a_refresh_call_says_so() {
        let query = Query {
            parts: vec!["a draft that never got an answer".into()],
            ..Query::default()
        };
        let failed = locate_record(&query, None, Duration::from_millis(3), false, None);
        assert_eq!(
            failed.attrs["fgos.doc.locate.state"],
            AttrValue::Str("failed".into())
        );
        assert_eq!(
            failed.measures["fgos.doc.locate.candidates"].as_u64(),
            Some(0)
        );
        assert!(!failed.attrs.contains_key("fgos.doc.locate.refresh"));
        let refresh = locate_record(&query, None, Duration::ZERO, true, None);
        assert_eq!(
            refresh.attrs["fgos.doc.locate.refresh"],
            AttrValue::Bool(true)
        );
        assert_ne!(failed.id, refresh.id, "every record has an id of its own");
        let door = RecordDoor::new(
            std::env::temp_dir(),
            super::super::observe_declarations::embedded_declarations(),
            None,
        );
        assert_eq!(
            door.admits(&failed),
            Ok(()),
            "the declared kind admits a failed call"
        );
        assert_eq!(door.admits(&refresh), Ok(()));
    }

    #[test]
    fn the_place_meant_before_the_search_is_read_from_intend_and_named_in_the_record_not_in_a_call_without_it(
    ) {
        let call = |extra: &[&str]| {
            let mut args = vec!["doc", "locate", "--draft", "a draft"];
            args.extend(extra);
            project_request(&os(&args), PathBuf::new())
        };
        let intended = |request: Result<DocRequest, CategorisedRefusal>| match request.unwrap().verb
        {
            DocVerb::Locate { intend, .. } => intend,
            other => panic!("expected locate, got {other:?}"),
        };
        assert_eq!(intended(call(&[])), None);
        assert_eq!(intended(call(&["--intend", "none"])), Some(Intended::None));
        let meant = intended(call(&["--intend", "docs/a.md#Rules"])).unwrap();
        assert_eq!(meant.label(), "docs/a.md#Rules");
        assert_eq!(
            call(&["--intend", "../a.md"]).unwrap_err().category,
            "validation"
        );
        let query = Query {
            parts: vec!["a draft".into()],
            ..Query::default()
        };
        let with = locate_record(&query, None, Duration::ZERO, false, Some(&meant));
        assert_eq!(
            with.attrs["fgos.doc.locate.intended"],
            AttrValue::Str("docs/a.md#Rules".into())
        );
        let without = locate_record(&query, None, Duration::ZERO, false, None);
        assert!(!without.attrs.contains_key("fgos.doc.locate.intended"));
        let door = RecordDoor::new(
            std::env::temp_dir(),
            super::super::observe_declarations::embedded_declarations(),
            None,
        );
        assert_eq!(
            door.admits(&with),
            Ok(()),
            "the kind declares the attribute"
        );
    }

    #[test]
    fn a_record_the_store_cannot_take_goes_to_the_outbox_and_a_stored_one_does_not() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-doc-locate-outbox-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let outbox = dir.join("outbox");
        std::fs::create_dir_all(&outbox).unwrap();
        // A store root that is a plain file cannot hold a store.
        let blocked = dir.join("not-a-directory");
        std::fs::write(&blocked, "x").unwrap();
        let query = Query {
            parts: vec!["draft".into()],
            ..Query::default()
        };
        let record = locate_record(&query, None, Duration::ZERO, false, None);
        write_record(
            &blocked,
            || Err("no payload".into()),
            Some(&outbox),
            record.clone(),
        );
        let text = std::fs::read_to_string(outbox.join("records.jsonl")).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 1, "{text}");
        let back: Record = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(
            back.id, record.id,
            "the line is the record, with its minted id"
        );
        assert_eq!(back.kind, LOCATE_KIND);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_candidate_whose_file_is_gone_from_the_worktree_is_dropped_and_the_rest_are_numbered_again()
    {
        use fgos_documentation::port::{Candidate, Part};
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-doc-locate-drop-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        std::fs::write(dir.join("docs/here.md"), "# Here\n").unwrap();
        let candidate = |rank, path: &str| Candidate {
            rank,
            path: path.into(),
            title: String::new(),
            section: Vec::new(),
            excerpt: None,
            axes: BTreeMap::new(),
            outside_region: false,
            registration: Registration::Unknown,
        };
        let mut answer = Answer {
            partial: false,
            state: IndexKind::Ready,
            action: None,
            parts: vec![Part {
                candidates: vec![candidate(1, "docs/gone.md"), candidate(2, "docs/here.md")],
                ..Part::default()
            }],
            group: None,
            index_updated_ms: None,
            stale_documents: None,
        };
        drop_missing(&mut answer, &dir);
        let kept = &answer.parts[0].candidates;
        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0].rank, kept[0].path.as_str()), (1, "docs/here.md"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
