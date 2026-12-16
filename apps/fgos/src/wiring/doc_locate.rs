//! `fgos doc locate`, served by the host; the other `doc` sub-verbs stay in the payload. This module carries the
//! call to the `fgos-documentation` crate: what it hands over (the project, its corpus `<project>/docs`, the machine
//! model folder and the host's worker launcher), the answer as the `fgos.v1` envelope, and one `fgos.doc.locate`
//! record per call. What locate answers is the crate's; the index, its worker and its lifecycle verb belong to the
//! `doc-locate` search space (`search_space.rs`).

use super::agents::PayloadRoot;
use super::search_space::{self, completed, HostLauncher};
use crate::routing::Call;
use fgos_documentation::locate::locate;
use fgos_documentation::port::{Answer, IndexKind, LocateError, Query, TERMS_MAX};
use fgos_documentation::profile;
use fgos_documentation::scan::FsMentionScanner;
use fgos_documentation::space::{EmbedderChoice, EvalError, LocateHome, SpaceLocator};
use fgos_host_runtime::cli_args::{parse_args_repeating, FlagScalar, FlagValue, ParsedArgs};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_observe::record::store::RecordDoor;
use fgos_observe::record::types::{
    AttrValue, Basis, Origin, Record, Redaction, SubjectRef, DETAIL_MAX_BYTES, RECORD_VERSION,
};
use fgos_semantic_search::DOC_LOCATE;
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

/// The sub-verbs of `fgos doc` the host serves; the lifecycle sub-verbs (`reserve`, `register`, ...) stay in the payload.
pub const SUBCOMMANDS: &[&str] = &["locate"];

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
        json: bool,
    },
    /// `doc locate --eval <gold>`: the gold set's text (YAML `cases:`) with repository paths.
    LocateEval {
        gold: String,
        json: bool,
    },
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
fn read_caller_file(file: &str, flag: &str) -> Result<String, CategorisedRefusal> {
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

/// Opens the locator of the project at `root` over `docs`, starting the index worker when none runs.
fn open_locator(root: &Path, docs: &Path) -> Result<SpaceLocator, LocateError> {
    SpaceLocator::open(&LocateHome {
        project_root: root,
        docs_root: docs,
        model_dir: &search_space::model_dir(),
        embedder: EmbedderChoice::Model,
        launcher: Some(&HostLauncher),
    })
}

/// The locate answer, or the caller's refusal.
fn answer_locate(root: &Path, query: &Query) -> Result<Answer, CategorisedRefusal> {
    let docs = docs_root(root, "locate in")?;
    profile::check_region(&docs, &query.area, &query.question).map_err(validation)?;
    locate(
        || open_locator(root, &docs),
        &FsMentionScanner::new(&docs),
        query,
    )
    .map_err(|e| match e {
        LocateError::Invalid(message) => validation(message),
        LocateError::Failed(message) => CategorisedRefusal::unexpected(message),
    })
}

/// The locate measurement over a gold set, only on a ready index: a partial index would measure the text branch
/// alone. Opening the locator starts the worker when none runs, so a later call finds the index ready.
fn answer_eval(root: &Path, gold: &str) -> Result<serde_json::Value, CategorisedRefusal> {
    let docs = docs_root(root, "measure")?;
    let locator =
        open_locator(root, &docs).map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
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
        if let Some(action) = &answer.action {
            let _ = writeln!(out, "  {action}");
        }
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
                "  {:>2}. {}{section} ({}){outside}",
                c.rank,
                c.path,
                axes.join(", ")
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

/// One `fgos.doc.locate` record: what was asked (only digests of the drafts, never their text) and what came back.
fn locate_record(query: &Query, answer: &Answer, took: Duration) -> Record {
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
    let state = kind_name(answer.state);
    let mut attrs = BTreeMap::new();
    attrs.insert(
        "fgos.doc.locate.partial".to_owned(),
        AttrValue::Bool(answer.partial),
    );
    attrs.insert("fgos.doc.locate.state".to_owned(), AttrValue::Str(state));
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
        id: String::new(),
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

fn answer(
    request: &DocRequest,
    payload_root: PayloadRoot,
) -> Result<VerbAnswer, CategorisedRefusal> {
    match &request.verb {
        DocVerb::Locate { query, json } => {
            let started = Instant::now();
            let answer = answer_locate(&request.root, query)?;
            // The write door counts its own failures; a lost record never changes the answer.
            let _ = RecordDoor::new(
                request.root.clone(),
                super::observe_declarations::embedded_declarations(),
                payload_root().ok(),
            )
            .write(locate_record(query, &answer, started.elapsed()));
            let data = serde_json::to_value(&answer)
                .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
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
        let dir =
            std::env::temp_dir().join(format!("fgos-doc-locate-projector-{}", std::process::id()));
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
            DocVerb::Locate { query, json } => {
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
        };
        let mut answer = answer;
        let second_part = answer.parts[0].clone();
        answer.parts.push(second_part);
        let record = locate_record(&query, &answer, Duration::from_millis(1));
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
        };
        let record = locate_record(&query, &answer, Duration::from_millis(7));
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
        // The door mints the id when it writes; asking it ahead needs one.
        let minted = Record {
            id: fgos_observe::record::store::new_record_id(),
            ..record
        };
        assert_eq!(
            door.admits(&minted),
            Ok(()),
            "the declared kind admits the record"
        );
    }
}
