//! `fgos search-space status|stop|reset|run [--space <id>]`: the one lifecycle door of every search index, and the
//! host's side of the `fgos-semantic-search` crate. This module carries the index worker of an `external` space as a
//! detached process of this binary (the crate's `WorkerLauncher` port, implemented here and nowhere else), the
//! machine model folder every space reads, and the verb's answers as the `fgos.v1` envelope. Where an index lives,
//! what its states mean and when a worker may run are the crate's; this module holds no index path.

use crate::routing::Call;
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_semantic_search::{
    catalogue, reset, run_worker, start_worker, status, stop, EmbedderChoice, IndexHome,
    IndexState, IndexStatus, ReadLock, ResetOutcome, SearchError, SharedLock, Space, SpaceId,
    WorkerKind, WorkerLauncher, WorkerRequest, WorkerStart,
};
use std::borrow::Cow;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

/// The operation the verb runs under, as the operation catalog (`packages/host-runtime/rust/src/catalog.rs`) lists it.
pub const OPERATION_ID: &str = "search-space.lifecycle";

/// The words `fgos search-space` takes. `run` is the detached worker's entry; `status`, `stop` and `reset` are how
/// a person sees and repairs an index.
pub const SUBCOMMANDS: &[&str] = &["reset", "run", "status", "stop"];

/// How long `stop` and `reset` wait for the worker to release the index lock.
const WORKER_STOP_WAIT: Duration = Duration::from_secs(10);

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("semantic-search"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("search-space.lifecycle.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("search-space.lifecycle.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// The folder that holds the embedding model every space of this machine reads.
pub fn model_dir() -> PathBuf {
    fgos_holder_lock::state_root::model_root()
}

/// The index worker of an `external` space as a detached `fgos search-space run --space <id> --dir <root>`: it
/// leads its own session, writes to the log the space names, and the index's own lock keeps it the only worker of
/// the space.
pub struct HostLauncher;

/// The shared lock a reader holds on an index's build lock, over the host's one kernel-lock door
/// (`fgos-holder-lock`): the crate's `ReadLock` port, implemented here and nowhere else.
pub struct HostReadLock;

impl ReadLock for HostReadLock {
    fn try_shared(&self, file: &std::fs::File) -> std::io::Result<SharedLock> {
        use fgos_holder_lock::port::{lock_description, DescriptionLock, Mode, Wait};
        Ok(match lock_description(file, Mode::Sh, Wait::Try)? {
            DescriptionLock::Locked => SharedLock::Held,
            DescriptionLock::Held | DescriptionLock::Timeout { .. } => SharedLock::Busy,
        })
    }
}

impl WorkerLauncher for HostLauncher {
    #[cfg(unix)]
    fn start(&self, request: &WorkerRequest<'_>) -> std::io::Result<()> {
        let argv: Vec<OsString> = vec![
            std::env::current_exe()?.into_os_string(),
            "search-space".into(),
            "run".into(),
            "--space".into(),
            request.space.as_str().into(),
            "--dir".into(),
            request.project_root.as_os_str().to_owned(),
        ];
        // `search-space run` is served by the host itself.
        fgos_process::mapped::spawn_detached(
            &argv,
            request.project_root,
            &[],
            &[],
            Some(request.log),
        )
        .map(drop)
    }

    /// No detached spawn off Unix: the session reports the refusal and answers from whatever the index holds.
    #[cfg(not(unix))]
    fn start(&self, _request: &WorkerRequest<'_>) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "the index worker runs only on Unix hosts for now",
        ))
    }
}

/// One call, as the projector read it. `root` is the project the doors resolved.
#[derive(Debug, Clone)]
pub struct SpaceRequest {
    pub root: PathBuf,
    pub verb: SpaceVerb,
}

#[derive(Debug, Clone)]
pub enum SpaceVerb {
    /// `status` with no `--space`: every declared space with the state of its index.
    Catalogue {
        json: bool,
    },
    /// `wait`: seconds to wait for the index to be ready or broken before answering.
    Status {
        space: SpaceId,
        wait: Option<u64>,
        json: bool,
    },
    Stop {
        space: SpaceId,
        json: bool,
    },
    Reset {
        space: SpaceId,
        json: bool,
    },
    Run {
        space: SpaceId,
    },
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

fn precondition(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("precondition", message)
}

fn declared_ids() -> String {
    let ids: Vec<&str> = catalogue().iter().map(|space| space.id.as_str()).collect();
    ids.join(", ")
}

/// Reads `search-space status [--space <id>] [--wait <s>] [--json]`, `stop|reset --space <id> [--json]` and
/// `run --space <id>`. Only `status` may leave the space out: it then lists the catalogue.
pub fn project_request(
    args: &[OsString],
    root: PathBuf,
) -> Result<SpaceRequest, CategorisedRefusal> {
    let call = Call::new(args);
    let sub = match call.sub_word() {
        Some(sub) if SUBCOMMANDS.contains(&sub) => sub,
        other => {
            return Err(validation(format!(
                "search-space needs one of: {}{}",
                SUBCOMMANDS.join(", "),
                other.map(|o| format!(" (got \"{o}\")")).unwrap_or_default()
            )))
        }
    };
    let space = call
        .value("space")
        .map_err(validation)?
        .map(|id| SpaceId::parse(&id).map_err(|unknown| validation(unknown.to_string())))
        .transpose()?;
    let wait = call
        .value("wait")
        .map_err(validation)?
        .map(|w| {
            w.parse::<u64>().map_err(|_| {
                validation(format!(
                    "search-space status --wait takes whole seconds (got \"{w}\")"
                ))
            })
        })
        .transpose()?;
    let json = call.switch("json").map_err(validation)?;
    let named = |space: Option<SpaceId>| {
        space.ok_or_else(|| {
            validation(format!(
                "search-space {sub} needs --space <id>; declared: {} [space-required]",
                declared_ids()
            ))
        })
    };
    let verb = match (sub, space) {
        ("status", None) if wait.is_some() => {
            return Err(validation(
                "search-space status --wait waits for one index; name it with --space <id> [space-required]",
            ))
        }
        ("status", None) => SpaceVerb::Catalogue { json },
        ("status", Some(space)) => SpaceVerb::Status { space, wait, json },
        ("stop", space) => SpaceVerb::Stop {
            space: named(space)?,
            json,
        },
        ("reset", space) => SpaceVerb::Reset {
            space: named(space)?,
            json,
        },
        (_, space) => SpaceVerb::Run {
            space: named(space)?,
        },
    };
    Ok(SpaceRequest { root, verb })
}

/// What a person does about the index of `space` in `status`, in this door's verbs; empty when there is nothing to
/// do.
fn advice(space: &Space, status: &IndexStatus) -> String {
    let id = space.id.as_str();
    let builder = if space.door == "internal" {
        format!("its owner ({}) builds it on first use", space.owner)
    } else {
        format!("the first `{}` builds it", space.door)
    };
    match status.state {
        IndexState::Ready => String::new(),
        IndexState::Absent => format!("no index yet; {builder}"),
        IndexState::Starting | IndexState::Indexing if status.worker_running => {
            format!("the index worker is at work; `fgos search-space status --space {id} --wait 900` waits for it")
        }
        IndexState::Starting | IndexState::Indexing if space.worker == WorkerKind::External => {
            format!(
                "no index worker is running; `fgos search-space status --space {id} --wait 900` starts one and \
                 waits for the index"
            )
        }
        IndexState::Starting | IndexState::Indexing => format!(
            "the index is unfinished and advances only while its owner ({}) asks it",
            space.owner
        ),
        IndexState::ModelMissing => {
            "no usable embedding model; `fgos doctor --fix` fetches it".to_owned()
        }
        IndexState::Broken => format!(
            "the index cannot run ({}); `fgos search-space reset --space {id}` clears the worker's crash history \
             once the cause is fixed",
            status.reason.as_deref().unwrap_or("no reason given")
        ),
    }
}

fn index_home<'a>(root: &'a Path, model_dir: &'a Path) -> IndexHome<'a> {
    IndexHome {
        project_root: root,
        model_dir,
        embedder: EmbedderChoice::Model,
    }
}

/// Every declared space with the state of its index. Reads only: starts no worker and loads no model.
fn answer_catalogue(root: &Path, json: bool) -> Result<VerbAnswer, CategorisedRefusal> {
    let model_dir = model_dir();
    let home = index_home(root, &model_dir);
    let mut text = String::new();
    let mut rows = Vec::new();
    for space in catalogue() {
        let seen = status(&space.id, &home, None);
        let _ = writeln!(
            text,
            "{}: index {}{} (door: {}, owner: {})\n  {}",
            space.id,
            seen.state,
            if seen.worker_running {
                ", worker running"
            } else {
                ""
            },
            space.door,
            space.owner,
            space.question
        );
        rows.push(serde_json::json!({
            "id": space.id.as_str(),
            "question": space.question,
            "door": space.door,
            "owner": space.owner,
            "worker": space.worker.as_str(),
            "state": seen.state,
            "workerRunning": seen.worker_running,
        }));
    }
    completed(&serde_json::json!({ "spaces": rows }), json, text)
}

/// The index of one space, after waiting when asked. Waiting only makes sense while a worker embeds, so a wait on an
/// `external` space starts one; a bare status reads and writes nothing.
fn answer_status(
    root: &Path,
    space: &SpaceId,
    wait: Option<u64>,
    json: bool,
) -> Result<VerbAnswer, CategorisedRefusal> {
    let declared = space.space();
    if wait.is_some() && declared.worker == WorkerKind::External {
        match start_worker(space, root, &HostLauncher) {
            Ok(WorkerStart::Failed(why)) => {
                return Err(precondition(format!(
                    "the index worker did not start: {why} [worker-not-started]"
                )))
            }
            // A space never opened here has no corpus to work on: the status below says `absent`.
            Ok(_) | Err(SearchError::NeverOpened(_)) => {}
            Err(other) => return Err(CategorisedRefusal::unexpected(other.to_string())),
        }
    }
    let model_dir = model_dir();
    let seen = status(
        space,
        &index_home(root, &model_dir),
        wait.map(Duration::from_secs),
    );
    let action = advice(declared, &seen);
    let mut text = format!(
        "{space}: index {}{}: {} of {} chunks embedded, {} pending, {} failed{}\n",
        seen.state,
        if seen.worker_running {
            ", worker running"
        } else {
            ""
        },
        seen.indexed,
        seen.total,
        seen.pending,
        seen.failed,
        seen.eta_s
            .map(|s| format!(", about {s} s left"))
            .unwrap_or_default(),
    );
    if !action.is_empty() {
        let _ = writeln!(text, "  {action}");
    }
    let mut data =
        serde_json::to_value(&seen).map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
    data["space"] = serde_json::json!(space.as_str());
    data["action"] = serde_json::json!(action);
    completed(&data, json, text)
}

fn answer(request: &SpaceRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let root = request.root.as_path();
    match &request.verb {
        SpaceVerb::Catalogue { json } => answer_catalogue(root, *json),
        SpaceVerb::Status { space, wait, json } => answer_status(root, space, *wait, *json),
        SpaceVerb::Stop { space, json } => {
            let stopped =
                stop(space, root, WORKER_STOP_WAIT).map_err(|e| precondition(e.to_string()))?;
            let text = if stopped {
                "the index worker stopped\n"
            } else {
                "no index worker was running\n"
            };
            completed(
                &serde_json::json!({ "stopped": stopped }),
                *json,
                text.to_owned(),
            )
        }
        SpaceVerb::Reset { space, json } => {
            let outcome = reset(space, root, WORKER_STOP_WAIT)
                .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
            let text = match outcome {
                ResetOutcome::Reset { notes } => format!(
                    "the index worker's crash history is cleared; {notes} documents are queued again\n"
                ),
                ResetOutcome::NoIndex => "no search index exists yet\n".to_owned(),
                ResetOutcome::Busy => {
                    return Err(precondition(format!(
                        "an index worker is running; run `fgos search-space stop --space {space}` first [busy]"
                    )))
                }
            };
            completed(&outcome, *json, text)
        }
        SpaceVerb::Run { space } => {
            let model_dir = model_dir();
            match run_worker(space, &index_home(root, &model_dir)) {
                Ok(code) => Ok(VerbAnswer {
                    data: serde_json::json!({ "exit": code }),
                    exit: i32::from(code),
                    text: Some(String::new()),
                }),
                // A space whose worker is a thread of its caller, or one never opened here, is refused by name.
                Err(refused @ (SearchError::NotExternal(_) | SearchError::NeverOpened(_))) => {
                    Err(precondition(refused.to_string()))
                }
                Err(other) => Err(CategorisedRefusal::unexpected(other.to_string())),
            }
        }
    }
}

/// A completed answer: the data in the envelope, and `text` unless the call asked for JSON.
pub(crate) fn completed(
    data: &impl serde::Serialize,
    json: bool,
    text: String,
) -> Result<VerbAnswer, CategorisedRefusal> {
    Ok(VerbAnswer {
        data: serde_json::to_value(data)
            .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?,
        exit: 0,
        text: (!json).then_some(text),
    })
}

/// The provider of the lifecycle verb.
pub struct SearchSpaceProvider {
    descriptor: ProviderDescriptor,
}

impl SearchSpaceProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl OperationProvider for SearchSpaceProvider {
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
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let request = request
                .input
                .downcast_ref::<SpaceRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not SpaceRequest".into())
                })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match answer(request) {
                Ok(verb_answer) => ProviderOutcome::completed(contract, Box::new(verb_answer)),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_semantic_search::{DOC_LOCATE, RULES};

    fn project(args: &[&str]) -> Result<SpaceVerb, CategorisedRefusal> {
        let args: Vec<OsString> = std::iter::once(&"search-space")
            .chain(args)
            .map(OsString::from)
            .collect();
        project_request(&args, PathBuf::new()).map(|request| request.verb)
    }

    #[test]
    fn status_without_a_space_lists_the_catalogue_and_every_other_word_needs_one_declared_space() {
        assert!(matches!(
            project(&["status", "--json"]),
            Ok(SpaceVerb::Catalogue { json: true })
        ));
        match project(&["status", "--space", DOC_LOCATE, "--wait", "60"]) {
            Ok(SpaceVerb::Status { space, wait, json }) => {
                assert_eq!((space.as_str(), wait, json), (DOC_LOCATE, Some(60), false));
            }
            other => panic!("expected status, got {other:?}"),
        }
        assert!(matches!(
            project(&["run", "--space", RULES]),
            Ok(SpaceVerb::Run { .. })
        ));
        for words in [
            &["stop"][..],
            &["reset", "--json"],
            &["run"],
            &["status", "--wait", "5"],
        ] {
            let refused = project(words).unwrap_err();
            assert_eq!(refused.category, "validation", "{words:?}");
            assert!(
                refused.message.contains("[space-required]"),
                "{}",
                refused.message
            );
        }
        let unknown = project(&["stop", "--space", "nowhere"]).unwrap_err();
        assert_eq!(unknown.category, "validation");
        assert!(unknown.message.contains("nowhere"), "{}", unknown.message);
        for words in [&[][..], &["build"], &["status", "--wait", "soon"]] {
            assert_eq!(project(words).unwrap_err().category, "validation");
        }
    }

    #[test]
    fn the_advice_names_this_doors_verbs_and_starts_a_worker_only_for_a_space_that_has_a_process() {
        let seen = |state, worker_running| IndexStatus {
            state,
            worker_running,
            indexed: 0,
            pending: 0,
            total: 0,
            failed: 0,
            eta_s: None,
            reason: (state == IndexState::Broken).then(|| "disk full".to_owned()),
        };
        let space = |id: &str| SpaceId::parse(id).unwrap().space();
        let docs = space(DOC_LOCATE);
        assert_eq!(advice(docs, &seen(IndexState::Ready, true)), "");
        assert!(advice(docs, &seen(IndexState::Absent, false)).contains(&docs.door));
        assert!(advice(docs, &seen(IndexState::Indexing, false))
            .contains("`fgos search-space status --space doc-locate --wait 900` starts one"));
        assert!(advice(docs, &seen(IndexState::Indexing, true)).contains("waits for it"));
        assert!(advice(docs, &seen(IndexState::ModelMissing, false)).contains("fgos doctor --fix"));
        let broken = advice(docs, &seen(IndexState::Broken, false));
        assert!(
            broken.contains("(disk full)")
                && broken.contains("search-space reset --space doc-locate"),
            "{broken}"
        );
        let rules = space(RULES);
        let unfinished = advice(rules, &seen(IndexState::Indexing, false));
        assert!(
            !unfinished.contains("starts one") && unfinished.contains(&rules.owner),
            "a thread space has no worker process to start: {unfinished}"
        );
        assert!(advice(rules, &seen(IndexState::Absent, false)).contains("on first use"));
    }
}
