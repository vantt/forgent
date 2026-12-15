//! `fgos workflow status|records|propose|answer|close|prune`: thin wiring over `fgos-workflow`. `status`, `records`
//! and `propose` only read; `answer`, `close` and `prune` write a case through its `advance` hold. `start`, `resume`,
//! `gate` and `operations` still run on the legacy payload.
//!
//! `status` answers a case's run state with its projection (`case`), the process that advances it (`advance`), the
//! bindings judgment and the seat providers; an id that names no case is refused `case-not-found`. `records` answers
//! the scheduling records of every open case and the ids of the closed ones; a broken ledger fails the read, never
//! becomes an empty case. `--dir <root>` reads another project.
//!
//! `propose` reads a plan's slice list (`--slices <file>`, with `--plan`, `--guide`, `--worktree`, `--branch`) or sizes
//! a request with no plan (`--request "<text>"`, with `--writes`, `--verify`, `--worktree`) and answers the proposal,
//! as text unless `--json`; it exits 1 when anything was refused. The checkout it reads is the caller's worktree, the
//! case ledgers and config those of its main checkout (`--dir` names one root for both).

use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use fgos_execution::tools::unserved_tool_ability;
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
use fgos_workflow::admission::consent::{workflow_step_subject, ConsentPort, ConsentRefusal};
use fgos_workflow::bindings::{bindings_dir, SENTINEL_NAME};
use fgos_workflow::close::{
    close_case_under_hold, prune_finished_cases, Closed, DAY_MS, DEFAULT_PRUNE_DAYS,
};
use fgos_workflow::definition::catalog::load_workflow;
use fgos_workflow::digests::step_subject_digest;
use fgos_workflow::ledger::{project_workflow_state, read_events, LedgerError};
use fgos_workflow::lock::{acquire_advance, try_acquire_advance};
use fgos_workflow::projection::{read_case_projection, CaseRead};
use fgos_workflow::propose::classify::{slice_table_for, SliceTable};
use fgos_workflow::propose::frame::PatternCatalog;
use fgos_workflow::propose::validate::{FsRepo, RepoReads};
use fgos_workflow::propose::{
    propose_from_request, propose_from_slices, render_proposal_text, ProposePorts, Refused,
    SliceProposal, DEFAULT_GUIDE,
};
use fgos_workflow::runtime::{
    drain_case_inbox, gate_mode_of_step, record_gate_answer_round, GateAnswer,
};
use serde_json::{json, Value};

use super::run;
use super::seat_binding::{HostMachine, HostProbe};
use super::unit_run_host::machine::{load_runner_config, shipped_catalog};
use crate::routing::Call;

pub const OPERATION_ID: &str = "workflow.read";

/// The sub-commands the host serves; the rest of `workflow` is the legacy payload's.
pub const SUBCOMMANDS: &[&str] = &["answer", "close", "propose", "prune", "records", "status"];

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("workflow"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("workflow.read.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("workflow.read.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// One read as the shared parser saw it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowRead {
    Status {
        root: PathBuf,
        case_id: String,
    },
    Records {
        root: PathBuf,
    },
    Propose(Box<ProposeAsk>),
    Answer(Box<AnswerAsk>),
    Close {
        root: PathBuf,
        case_id: String,
        reason: Option<String>,
    },
    Prune {
        root: PathBuf,
        older_than: Option<String>,
        apply: bool,
    },
}

/// One `workflow answer`: the gate, the answer, and how the case goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerAsk {
    pub root: PathBuf,
    pub cwd: PathBuf,
    pub dir: Option<String>,
    pub case_id: String,
    pub step: String,
    pub answer: String,
    pub approved: bool,
    /// Without `--foreground` a playbook case is advanced by a detached process.
    pub detached: bool,
    pub worktree: Option<String>,
}

/// The flags of one `workflow propose`, and where it was asked from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProposeAsk {
    pub cwd: PathBuf,
    pub dir: Option<PathBuf>,
    pub slices: Option<String>,
    pub plan: Option<String>,
    pub guide: Option<String>,
    pub request: Option<String>,
    pub writes: Option<String>,
    pub verify: Option<String>,
    pub worktree: Option<String>,
    pub branch: Option<String>,
    pub json: bool,
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// Reads `workflow status <id> [--run-id <id>|--id <id>] [--dir <root>]` and `workflow records [--dir <root>]`. `root` is the
/// project the doors found; `--dir` names another one.
pub fn project_request(
    args: &[OsString],
    root: Result<PathBuf, String>,
) -> Result<WorkflowRead, CategorisedRefusal> {
    let call = Call::new(args);
    let dir = call.value("dir").map_err(validation)?;
    if call.sub_word() == Some("propose") {
        let flag = |name: &str| call.value(name).map_err(validation);
        let cwd = std::env::current_dir()
            .map_err(|e| CategorisedRefusal::new("precondition", e.to_string()))?;
        let dir = match dir {
            Some(dir) => Some(
                std::path::absolute(&dir).map_err(|e| validation(format!("--dir {dir}: {e}")))?,
            ),
            None => None,
        };
        return Ok(WorkflowRead::Propose(Box::new(ProposeAsk {
            cwd,
            dir,
            slices: flag("slices")?,
            plan: flag("plan")?,
            guide: flag("guide")?,
            request: flag("request")?,
            writes: flag("writes")?,
            verify: flag("verify")?,
            worktree: flag("worktree")?,
            branch: flag("branch")?,
            json: call.switch("json").map_err(validation)?,
        })));
    }
    let root = match dir {
        Some(dir) => {
            std::path::absolute(&dir).map_err(|e| validation(format!("--dir {dir}: {e}")))?
        }
        None => root.map_err(|e| CategorisedRefusal::new("precondition", e))?,
    };
    // `--foreground <id>`: the parser hands the id to the flag, as Node's did.
    let (detached, swallowed) = match call.flags().flag("foreground") {
        None => (true, None),
        Some(FlagValue::One(FlagScalar::Str(text))) if text == "false" => (true, None),
        Some(FlagValue::One(FlagScalar::Str(text))) if text != "true" => {
            (false, Some(text.clone()))
        }
        Some(_) => (false, None),
    };
    let case_id = |usage: &str| -> Result<String, CategorisedRefusal> {
        let given = match call.parsed().positional.get(1) {
            Some(id) => Some(id.clone()),
            None => match call.value("run-id").map_err(validation)? {
                Some(id) => Some(id),
                None => call.value("id").map_err(validation)?.or(swallowed.clone()),
            },
        };
        given.filter(|id| !id.is_empty()).ok_or_else(|| {
            validation(format!(
                "workflow {} requires a workflowRunId: {usage}",
                call.sub_word().unwrap_or_default()
            ))
        })
    };
    let required = |name: &str, message: &str| -> Result<String, CategorisedRefusal> {
        match call.flags().flag(name) {
            Some(FlagValue::One(FlagScalar::Str(text))) => Ok(text.clone()),
            _ => Err(validation(message.to_string())),
        }
    };
    let truly = |name: &str| match call.flags().flag(name) {
        Some(FlagValue::One(FlagScalar::Bool)) => true,
        Some(FlagValue::One(FlagScalar::Str(text))) => text == "true",
        _ => false,
    };
    match call.sub_word() {
        Some("answer") => Ok(WorkflowRead::Answer(Box::new(AnswerAsk {
            case_id: case_id(
                "fgos workflow answer <id> --step <stepId> --answer <text> [--approve]",
            )?,
            step: required("step", "workflow answer requires --step <stepId>")?,
            answer: required("answer", "workflow answer requires --answer <text>")?,
            approved: truly("approve"),
            detached,
            worktree: call.value("worktree").map_err(validation)?,
            dir: call.value("dir").map_err(validation)?,
            cwd: std::env::current_dir()
                .map_err(|e| CategorisedRefusal::new("precondition", e.to_string()))?,
            root,
        }))),
        Some("close") => Ok(WorkflowRead::Close {
            case_id: case_id("fgos workflow close <id>")?,
            reason: call.value("reason").map_err(validation)?,
            root,
        }),
        Some("prune") => Ok(WorkflowRead::Prune {
            older_than: call.value("older-than").map_err(validation)?,
            apply: truly("apply"),
            root,
        }),
        Some("records") => Ok(WorkflowRead::Records { root }),
        Some("status") => {
            let id = match call.parsed().positional.get(1) {
                Some(id) => Some(id.clone()),
                None => match call.value("run-id").map_err(validation)? {
                    Some(id) => Some(id),
                    None => call.value("id").map_err(validation)?,
                },
            };
            let case_id = id.filter(|id| !id.is_empty()).ok_or_else(|| {
                validation("workflow status requires a workflowRunId: fgos workflow status <id>")
            })?;
            Ok(WorkflowRead::Status { root, case_id })
        }
        other => Err(validation(format!(
            "workflow: the host serves {}, not {}",
            SUBCOMMANDS.join(", "),
            other.unwrap_or("(none)")
        ))),
    }
}

/// The answer of one read.
pub fn answer(read: &WorkflowRead, now_ms: i64) -> Result<VerbAnswer, CategorisedRefusal> {
    let data = match read {
        WorkflowRead::Status { root, case_id } => {
            fgos_workflow::status::status_workflow(root, case_id, now_ms)
                .map_err(|e| validation(e.message))?
        }
        WorkflowRead::Records { root } => records(root)?,
        WorkflowRead::Propose(ask) => return propose(ask),
        WorkflowRead::Answer(ask) => answer_case(ask).map_err(refused_by)?,
        WorkflowRead::Close {
            root,
            case_id,
            reason,
        } => close_case(root, case_id, reason.as_deref()).map_err(refused_by)?,
        WorkflowRead::Prune {
            root,
            older_than,
            apply,
        } => prune_cases(root, older_than.as_deref(), *apply, now_ms).map_err(refused_by)?,
    };
    Ok(VerbAnswer {
        data,
        exit: 0,
        text: None,
    })
}

/// The reads of a proposal over the real checkout, its main checkout's case ledgers and the running payload.
struct HostPorts {
    repo: FsRepo,
    main_root: PathBuf,
    payload_root: PathBuf,
    machine: HostMachine,
    runner: Value,
}

impl ProposePorts for HostPorts {
    fn repo(&self) -> &dyn RepoReads {
        &self.repo
    }
    fn head_commit(&self) -> Option<String> {
        fgos_git::GitDriver::head_commit_at(self.repo.root())
            .ok()
            .flatten()
    }
    fn find_inherit(
        &self,
        guide: &Value,
        request: &str,
        base_commit: Option<&str>,
    ) -> Option<Value> {
        fgos_workflow::inherit::find_inherit(&self.main_root, guide, request, base_commit)
    }
    fn slice_table(&self, domain: &str) -> Result<SliceTable, Refused> {
        slice_table_for(&self.payload_root, domain)
    }
    fn unserved(&self, capability: &str) -> bool {
        // A capability no tool executor names is a label the seat binds through the role, persona and tier tables;
        // only a tool ability needs its tool present.
        let probe = HostProbe::new(&self.machine, None);
        unserved_tool_ability(&self.runner, capability, &probe).is_some()
    }
}

fn refused(e: Refused) -> CategorisedRefusal {
    validation(e.message)
}

/// `workflow propose`: the proposal for a slice list or a request. Writes nothing.
fn propose(ask: &ProposeAsk) -> Result<VerbAnswer, CategorisedRefusal> {
    let (main_root, checkout_root) = match &ask.dir {
        Some(dir) => (dir.clone(), dir.clone()),
        None => {
            let repo = fgos_git::GitDriver::topology_at(&ask.cwd)
                .ok()
                .flatten()
                .ok_or_else(|| {
                    validation(format!(
                        "{} is not inside a git repository",
                        ask.cwd.display()
                    ))
                })?;
            let work_tree = repo
                .work_tree()
                .ok_or_else(|| {
                    validation(format!(
                        "{} is not inside a git working tree",
                        ask.cwd.display()
                    ))
                })?
                .to_path_buf();
            (repo.trusted_main_root().to_path_buf(), work_tree)
        }
    };
    if ask.slices.is_some() == ask.request.is_some() {
        return Err(validation(
            "workflow propose takes exactly one of --slices <file> (a plan's slice list) or --request \"<text>\" (a request with no plan)",
        ));
    }
    let runner = load_runner_config(&main_root).map_err(|e| validation(e.message))?;
    let payload_root =
        crate::active_payload_root().map_err(|e| CategorisedRefusal::new("precondition", e))?;
    let ports = HostPorts {
        repo: FsRepo::new(&checkout_root),
        main_root: main_root.clone(),
        payload_root,
        machine: HostMachine::new(None, None),
        runner: runner.clone(),
    };
    let data = if let Some(request) = &ask.request {
        if ask.plan.is_some() || ask.guide.is_some() {
            return Err(validation(
                "workflow propose --request sizes a request on its own; --plan and --guide belong to --slices",
            ));
        }
        let writes: Vec<String> = ask
            .writes
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect();
        let domain = DEFAULT_GUIDE.split('/').next().unwrap_or_default();
        let table = ports.slice_table(domain).map_err(refused)?;
        propose_from_request(
            request,
            &writes,
            ask.verify.as_deref(),
            ask.worktree.as_deref(),
            &table,
            &ports,
        )
        .map_err(refused)?
    } else {
        let slices = ask.slices.as_deref().unwrap_or_default();
        let manifest: Value = std::fs::read(ask.cwd.join(slices))
            .map_err(|e| e.to_string())
            .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string()))
            .map_err(|e| {
                validation(format!(
                    "the slice list {slices} cannot be read as JSON: {e}"
                ))
            })?;
        let id = ask.guide.as_deref().unwrap_or(DEFAULT_GUIDE);
        let entry = load_workflow(id, Some(&main_root), &ports.payload_root)
            .map_err(|e| validation(e.message))?;
        let mut guide = entry.workflow.get("guide").filter(|g| g.is_object()).cloned().ok_or_else(|| {
            validation(format!(
                "\"{id}\" has no guide part: propose needs a conductor guide such as {DEFAULT_GUIDE}"
            ))
        })?;
        guide["id"] = Value::String(id.to_string());
        let shipped = shipped_catalog();
        let catalog = PatternCatalog {
            runner_config: &runner,
            shipped: &shipped,
        };
        let proposal = SliceProposal {
            manifest: &manifest,
            plan: ask.plan.as_deref(),
            guide: &guide,
            worktree: ask.worktree.as_deref(),
            branch: ask.branch.as_deref(),
            table: None,
        };
        propose_from_slices(&proposal, &catalog, &ports).map_err(refused)?
    };
    let exit = i32::from(data["ok"] != Value::Bool(true));
    let text = (!ask.json).then(|| render_proposal_text(&data));
    Ok(VerbAnswer { data, exit, text })
}

// ---- the writers: answer, close, prune ------------------------------------------------------------------------

/// The human gate door's `require`, asked in process, as the Workflow's consent port.
struct HostConsent<'a>(&'a Path);

impl ConsentPort for HostConsent<'_> {
    fn require(&self, subject: &Value) -> Result<Value, ConsentRefusal> {
        super::human_gate::require_subject(self.0, subject).map_err(|r| ConsentRefusal {
            code: r.code,
            detail: r.detail,
        })
    }
}

/// A Workflow refusal as the CLI shows it: its sentence and its code, under the code's exit category.
fn refused_by(e: LedgerError) -> CategorisedRefusal {
    let category = match e.code {
        "case-not-found" => "not-found",
        "case-advance-busy" | "gate-already-answered" | "case-closed" => "conflict",
        "workflow-ledger-corrupt" | "workflow-ledger-unterminated" => "corrupt-log",
        "close-refused" | "gate-not-parked" | "nested-write-from-confined-worker" => "precondition",
        "gate-unknown" | "invalid-case-id" | "invalid-step-id" | "invalid-older-than"
        | "invalid-prune-age" | "consent-missing" => "validation",
        _ => return CategorisedRefusal::unexpected(format!("{} [{}]", e.message, e.code)),
    };
    CategorisedRefusal::new(category, format!("{} [{}]", e.message, e.code))
}

fn refusal(code: &'static str, message: String) -> LedgerError {
    LedgerError { code, message }
}

fn writable(dir: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::CString::new(dir.as_os_str().as_bytes())
            .is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
    }
    #[cfg(not(unix))]
    {
        std::fs::metadata(dir).is_ok_and(|m| !m.permissions().readonly())
    }
}

/// An answer is the owner's consent: no dispatched worker gives one, whatever its views of the ledger allow. The
/// refusal names what the worker's view lacks, when it lacks something.
fn refuse_a_worker(root: &Path, case_id: &str) -> Result<(), LedgerError> {
    if fgos_execution::dispatch_env::current_dispatch_depth() == 0.0 {
        return Ok(());
    }
    let run_dir = fgos_workflow::ledger::run_dir(root, case_id).ok();
    let bindings = bindings_dir(root);
    let why = if run_dir
        .as_deref()
        .is_some_and(|d| d.exists() && !writable(d))
    {
        "its view of the case ledger is read-only"
    } else if !bindings.join(SENTINEL_NAME).exists() {
        "it cannot see the real bindings directory"
    } else if !writable(&bindings) {
        "its view of the bindings is read-only"
    } else {
        "a gate answer is the owner's, never a worker's"
    };
    Err(refusal(
        "nested-write-from-confined-worker",
        format!("a writing dispatch from inside a confined worker is refused: {why}; a confined worker may dispatch read-only work only"),
    ))
}

/// A case as an agent reads it; one with no events is no case.
fn read_case(root: &Path, case_id: &str) -> Result<CaseRead, LedgerError> {
    let read = read_case_projection(root, case_id, false)?;
    if read.events.is_empty() {
        return Err(fgos_workflow::status::case_not_found(case_id));
    }
    Ok(read)
}

/// The grant an approval is recorded under (its q- id): the one that already covers the step's subject at this
/// digest, else one the caller grants now. The door refuses a caller with an agent CLI among its ancestors
/// (`answer-not-owner`); the refusal stops the answer and no round is written.
fn grant_of_approval(root: &Path, subject: &Value) -> Result<String, LedgerError> {
    let held = super::human_gate::require_subject(root, subject)
        .ok()
        .and_then(|grant| {
            grant
                .get("askId")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    if let Some(ask) = held {
        return Ok(ask);
    }
    super::human_gate::grant_subject(root, subject).map_err(|r| {
        let code = match r.code.as_str() {
            "answer-not-owner" => "answer-not-owner",
            "consent-missing" => "consent-missing",
            _ => "gate-refused",
        };
        refusal(
            code,
            format!(
                "gate answer refused by the human gate door: {} [{}]",
                r.detail, r.code
            ),
        )
    })
}

/// Keep the answer as a round (a file made once), with the digest of what the gate shows and, for an approval, the
/// door's grant, asked before the round is written so a refusal leaves nothing behind.
fn record_answer(ask: &AnswerAsk, consent: &HostConsent<'_>) -> Result<(), LedgerError> {
    let (root, case_id, step) = (&ask.root, ask.case_id.as_str(), ask.step.as_str());
    refuse_a_worker(root, case_id)?;
    let CaseRead { events, state, .. } = read_case(root, case_id)?;
    let mode = gate_mode_of_step(&events, step).ok_or_else(|| {
        refusal(
            "gate-unknown",
            format!("step \"{step}\" of \"{case_id}\" is not a gate; a gate answer needs a gate"),
        )
    })?;
    let parked = events
        .iter()
        .any(|e| e["type"] == "gate.park" && e["payload"]["stepId"].as_str() == Some(step));
    if !parked {
        return Err(refusal(
            "gate-not-parked",
            format!("gate \"{step}\" of \"{case_id}\" has not been asked yet; it can be answered only after it parks"),
        ));
    }
    let digest = step_subject_digest(&state, step, root);
    let grant = if ask.approved {
        Some(grant_of_approval(
            root,
            &workflow_step_subject(case_id, step, digest.as_deref()),
        )?)
    } else {
        None
    };
    let asked = state["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|q| q["stepId"].as_str() == Some(step))
        .and_then(|q| q.get("question"))
        .filter(|q| !q.is_null())
        .or_else(|| {
            state["steps"][step]["gate"]
                .get("question")
                .filter(|q| !q.is_null())
        })
        .cloned()
        .unwrap_or(json!(""));
    record_gate_answer_round(
        root,
        case_id,
        &events,
        &GateAnswer {
            step_id: step,
            answer: &ask.answer,
            approved: ask.approved,
            grant: grant.as_deref(),
            question: asked,
            subject_digest: digest.as_deref(),
            mode,
        },
        consent,
    )
    .map(drop)
}

/// The host's own `fgos workflow resume <id>`, which advances a playbook case until 3j makes it native.
fn resume_argv(ask: &AnswerAsk) -> Result<Vec<OsString>, LedgerError> {
    let exe = std::env::current_exe().map_err(|e| {
        refusal(
            "advance-unavailable",
            format!("the host cannot name itself: {e}"),
        )
    })?;
    let mut argv: Vec<OsString> = vec![
        exe.into_os_string(),
        "workflow".into(),
        "resume".into(),
        ask.case_id.clone().into(),
        "--dir".into(),
        ask.root.clone().into_os_string(),
    ];
    if let Some(worktree) = &ask.worktree {
        argv.push("--worktree".into());
        argv.push(ask.cwd.join(worktree).into_os_string());
    }
    argv.push("--foreground".into());
    Ok(argv)
}

/// Advance the answered playbook case in this call: the resume's own answer.
fn advance_in_foreground(ask: &AnswerAsk) -> Result<Value, LedgerError> {
    let argv = resume_argv(ask)?;
    let out = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(&ask.cwd)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| {
            refusal(
                "advance-unavailable",
                format!("the advance could not start: {e}"),
            )
        })?;
    let envelope: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    match envelope.get("data") {
        Some(data) if out.status.success() => Ok(data.clone()),
        _ => Err(refusal(
            "advance-failed",
            format!(
                "the answer is recorded, but advancing the case ended with {}; continue it with: fgos workflow resume {}",
                out.status, ask.case_id
            ),
        )),
    }
}

/// Hand advancing the answered case to a detached `fgos workflow resume <id> --foreground`; returns at once.
fn advance_detached(ask: &AnswerAsk) -> Result<Value, LedgerError> {
    let argv = resume_argv(ask)?;
    let log = fgos_workflow::ledger::run_dir(&ask.root, &ask.case_id)?.join("advance.log");
    let env = [(
        OsString::from("FGOS_WORKFLOW_ADVANCE_DETACHED"),
        OsString::from("1"),
    )];
    let pid = spawn_detached(&argv, &ask.cwd, &env, &log).map_err(|e| {
        refusal(
            "advance-unavailable",
            format!("cannot start the detached advance: {e}"),
        )
    })?;
    let mut state = project_workflow_state(&read_events(&ask.root, &ask.case_id, true)?);
    state["caseId"] = json!(ask.case_id);
    state["detached"] = json!({
        "pid": pid,
        "logPath": log.to_string_lossy(),
        "statusCommand": format!("fgos workflow status {}", ask.case_id),
    });
    Ok(state)
}

#[cfg(unix)]
fn spawn_detached(
    argv: &[OsString],
    cwd: &Path,
    env: &[(OsString, OsString)],
    log: &Path,
) -> std::io::Result<u32> {
    fgos_process::mapped::spawn_detached(argv, cwd, env, &[], Some(log))
}

#[cfg(not(unix))]
fn spawn_detached(
    argv: &[OsString],
    cwd: &Path,
    env: &[(OsString, OsString)],
    log: &Path,
) -> std::io::Result<u32> {
    let out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(log)?;
    let child = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(cwd)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(std::process::Stdio::null())
        .stdout(out.try_clone()?)
        .stderr(out)
        .spawn()?;
    Ok(child.id())
}

/// `workflow answer`: keep the answer as a round, then try `advance` once. Taken: the answer is folded into the
/// ledger, a conductor case answers its state, and a playbook case is advanced (in this call with `--foreground`,
/// else by a detached process started now). Held: the process that holds it records the answer before it acts.
fn answer_case(ask: &AnswerAsk) -> Result<Value, LedgerError> {
    let worktree_given = ask.worktree.as_deref().is_some_and(|w| !w.is_empty());
    let warning = run::dir_differs_warning(&ask.cwd, ask.dir.as_deref(), worktree_given);
    let consent = HostConsent(&ask.root);
    let hold = try_acquire_advance(&ask.root, &ask.case_id, Some(&consent))?;
    record_answer(ask, &consent)?;
    let mut answered = match hold {
        None => {
            let mut state = project_workflow_state(&read_events(&ask.root, &ask.case_id, true)?);
            state["recorded"] = json!(true);
            state["appliedBy"] = json!("live proposer");
            state
        }
        Some(hold) => {
            drain_case_inbox(&ask.root, &hold, &consent)?;
            let read = read_case(&ask.root, &ask.case_id)?;
            hold.release();
            if read.projection["kind"] == "guide" {
                let mut state = read.state;
                state["caseId"] = json!(ask.case_id);
                state["case"] = fgos_workflow::status::case_block(&read.projection);
                state
            } else if ask.detached {
                advance_detached(ask)?
            } else {
                advance_in_foreground(ask)?
            }
        }
    };
    if let (Some(warning), Some(object)) = (warning, answered.as_object_mut()) {
        let warnings = object.entry("warnings").or_insert_with(|| json!([]));
        if let Some(list) = warnings.as_array_mut() {
            list.push(warning);
        }
    }
    Ok(answered)
}

/// Retire finished cases once a case has closed, after its hold is released; an error or a held lock never changes
/// what closed.
fn prune_quietly(root: &Path, now_ms: i64) {
    let age = DEFAULT_PRUNE_DAYS as i64 * DAY_MS;
    let _ = prune_finished_cases(root, age, true, now_ms, &HostConsent(root));
}

/// `workflow close`: refused while a closure milestone is stale or a consent gate is parked, and while another
/// process holds `advance`. Closing with an attempt still alive keeps its binding, named.
fn close_case(root: &Path, case_id: &str, reason: Option<&str>) -> Result<Value, LedgerError> {
    let consent = HostConsent(root);
    let hold = acquire_advance(root, case_id, Some(&consent))?;
    read_case(root, case_id)?;
    let closed = close_case_under_hold(root, &hold, reason)?;
    hold.release();
    let (unbound, kept) = match closed {
        Closed::Done { unbound, kept } => (unbound, kept),
        Closed::AlreadyClosed => {
            return Err(refusal(
                "case-closed",
                format!("Workflow case \"{case_id}\" is already closed"),
            ))
        }
        Closed::Refused(reasons) => {
            return Err(refusal(
                "close-refused",
                format!(
                    "Workflow case \"{case_id}\" cannot close: {}",
                    reasons.join(", ")
                ),
            ))
        }
    };
    prune_quietly(root, super::supervision::now_ms());
    Ok(json!({ "closed": true, "caseId": case_id, "unbound": unbound, "kept": kept }))
}

/// `workflow prune [--older-than <N>d] [--apply]`: the cases that ended more than N days ago (14 by default) with the
/// Unit runs they name; a dry run unless `--apply`.
fn prune_cases(
    root: &Path,
    older_than: Option<&str>,
    apply: bool,
    now_ms: i64,
) -> Result<Value, LedgerError> {
    let given = older_than.map_or_else(|| format!("{DEFAULT_PRUNE_DAYS}d"), str::to_string);
    let days = given
        .strip_suffix('d')
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        .and_then(|n| n.parse::<i64>().ok())
        .ok_or_else(|| {
            refusal(
                "invalid-older-than",
                format!("--older-than takes a whole number of days such as 14d (got \"{given}\")"),
            )
        })?;
    let pruned = prune_finished_cases(root, days * DAY_MS, apply, now_ms, &HostConsent(root))?;
    let mut data = json!({ "applied": apply, "olderThanDays": days });
    if let (Some(object), Value::Object(rest)) = (data.as_object_mut(), pruned.to_json()) {
        object.extend(rest);
    }
    Ok(data)
}

fn records(root: &Path) -> Result<serde_json::Value, CategorisedRefusal> {
    fgos_workflow::records::workflow_records(root).map_err(|e| validation(e.0))
}

/// The provider of `workflow.read`.
pub struct WorkflowProvider {
    descriptor: ProviderDescriptor,
}

impl WorkflowProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for WorkflowProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for WorkflowProvider {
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
            events.record_event("workflow.read.invoked");
            let read = request
                .input
                .downcast_ref::<WorkflowRead>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not WorkflowRead".into())
                })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match answer(read, super::supervision::now_ms()) {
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
    fn a_status_call_takes_its_id_from_the_positional_or_the_flag_and_dir_overrides_the_project() {
        let root = Ok(PathBuf::from("/p"));
        assert_eq!(
            project_request(&os(&["workflow", "status", "wf-1"]), root.clone()).unwrap(),
            WorkflowRead::Status {
                root: PathBuf::from("/p"),
                case_id: "wf-1".into()
            }
        );
        assert_eq!(
            project_request(
                &os(&["workflow", "status", "--id", "wf-2", "--dir", "/q"]),
                root.clone()
            )
            .unwrap(),
            WorkflowRead::Status {
                root: PathBuf::from("/q"),
                case_id: "wf-2".into()
            }
        );
        let refused = project_request(&os(&["workflow", "status"]), root.clone()).unwrap_err();
        assert!(refused.message.contains("requires a workflowRunId"));
        assert_eq!(
            project_request(&os(&["workflow", "records", "--json"]), root.clone()).unwrap(),
            WorkflowRead::Records {
                root: PathBuf::from("/p")
            }
        );
    }

    #[test]
    fn the_writers_take_their_id_from_the_positional_a_flag_or_the_value_foreground_swallowed() {
        let root = Ok(PathBuf::from("/p"));
        let read = |args: &[&str]| project_request(&os(args), root.clone());
        let Ok(WorkflowRead::Answer(ask)) = read(&[
            "workflow",
            "answer",
            "--foreground",
            "wf-1",
            "--step",
            "s",
            "--answer",
            "a",
            "--approve",
        ]) else {
            panic!("an answer call");
        };
        assert_eq!(
            (ask.case_id.as_str(), ask.step.as_str(), ask.answer.as_str()),
            ("wf-1", "s", "a")
        );
        assert!(ask.approved && !ask.detached);
        let Ok(WorkflowRead::Answer(ask)) =
            read(&["workflow", "answer", "wf-2", "--step", "s", "--answer", "a"])
        else {
            panic!("an answer call");
        };
        assert!(
            !ask.approved && ask.detached,
            "without --foreground the case is advanced detached"
        );
        let refused = read(&["workflow", "answer", "wf-2", "--answer", "a"]).unwrap_err();
        assert!(refused.message.contains("requires --step"));
        assert_eq!(
            read(&["workflow", "close", "--run-id", "wf-3", "--reason", "done"]).unwrap(),
            WorkflowRead::Close {
                root: PathBuf::from("/p"),
                case_id: "wf-3".into(),
                reason: Some("done".into())
            }
        );
        assert_eq!(
            read(&["workflow", "prune", "--older-than", "3d", "--apply"]).unwrap(),
            WorkflowRead::Prune {
                root: PathBuf::from("/p"),
                older_than: Some("3d".into()),
                apply: true
            }
        );
    }

    #[test]
    fn a_prune_age_is_a_whole_number_of_days() {
        let empty = std::env::temp_dir().join(format!("fgos-prune-age-{}", std::process::id()));
        let refused = prune_cases(&empty, Some("2w"), false, 0).unwrap_err();
        assert_eq!(refused.code, "invalid-older-than");
        let dry = prune_cases(&empty, None, false, 0).unwrap();
        assert_eq!(
            dry,
            json!({ "applied": false, "olderThanDays": 14, "cases": [], "unitRuns": [], "kept": [], "bytes": 0 })
        );
    }
}
