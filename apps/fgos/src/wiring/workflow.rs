//! `fgos workflow status|records|show|propose|answer|close|prune|gate`: thin wiring over `fgos-workflow`. `status`,
//! `records`, `show` and `propose` only read; `answer`, `close` and `prune` write a case through its `advance` hold; `gate` runs the
//! project's declared check under the worktree's custody and settles it through the case port. `start` and `resume`
//! open and advance a case ([`super::workflow_start`]).
//!
//! `status` answers a case's run state with its projection (`case`), the process that advances it (`advance`), the
//! bindings judgment and the seat providers; an id that names no case is refused `case-not-found`. `records` answers
//! the scheduling records of every open case and the ids of the closed ones; a broken ledger fails the read, never
//! becomes an empty case. `--dir <root>` reads another project.
//!
//! `propose` reads a plan's slice list (`--slices <file>`, with `--plan`, `--guide`, `--worktree`, `--branch`) or sizes
//! a request with no plan (`--request "<text>"`, with `--writes`, `--verify`, `--worktree`) and answers the proposal,
//! as text unless `--json`; it exits 1 when anything was refused. The checkout it reads is the caller's worktree, the
//! case ledgers and config those of its main checkout (`--dir` names one root for both). A `--plan` is judged by the
//! plan check of the pack covering it before it is sliced.

use crate::wiring::instructions::name_resolves;
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_workflow::definition::compile::Named;
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use fgos_execution::tools::unserved_tool_ability;
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
use fgos_workflow::admission::consent::{workflow_step_subject, ConsentPort, ConsentRefusal};
use fgos_workflow::admission::port::{
    confined_write_refusal, confined_write_text, reservation_id_of, AdmissionHost, CasePort,
    CONFINED_WRITE_CODE,
};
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
    propose_from_request, propose_from_slices, render_proposal_text, routed_domain, routed_guide,
    PlanContract, ProposePorts, Refused, SliceProposal,
};
use fgos_workflow::runtime::{
    drain_case_inbox, gate_mode_of_step, record_gate_answer_round, GateAnswer,
};
use serde_json::{json, Value};

use super::run;
use super::seat_binding::{HostMachine, HostProbe};
use super::unit_run_host::machine::{load_runner_config, shipped_catalog};
use super::workflow_start::{ResumeAsk, StartAsk};
use crate::routing::Call;

pub const OPERATION_ID: &str = "workflow.read";

/// The sub-commands of `workflow`, all the host's.
pub const SUBCOMMANDS: &[&str] = &[
    "answer", "close", "compile", "gate", "propose", "prune", "records", "resume", "show", "start",
    "status",
];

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
    Show {
        root: PathBuf,
        workflow_id: String,
        json: bool,
    },
    Propose(Box<ProposeAsk>),
    Compile(Box<CompileAsk>),
    Answer(Box<AnswerAsk>),
    Close {
        root: PathBuf,
        case_id: String,
        reason: Option<String>,
    },
    Gate(Box<GateAsk>),
    Prune {
        root: PathBuf,
        older_than: Option<String>,
        apply: bool,
    },
    Start(Box<StartAsk>),
    Resume(Box<ResumeAsk>),
}

/// The flags of one `workflow compile`, and where it was asked from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompileAsk {
    pub cwd: PathBuf,
    pub dir: Option<PathBuf>,
    pub check: bool,
    pub loosened_by: Option<String>,
    pub json: bool,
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
    /// A bare `--foreground`: a settled run exits with its outcome's code.
    pub outcome_exit: bool,
    pub worktree: Option<String>,
}

/// One `workflow gate`: the case, the worktree and the paths its check tests, and the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateAsk {
    pub root: PathBuf,
    pub case_id: String,
    pub worktree: PathBuf,
    pub writes: Vec<String>,
    pub activity: Option<String>,
    pub timeout: Option<String>,
    pub reason: Option<String>,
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
    if call.sub_word() == Some("compile") {
        let cwd = std::env::current_dir()
            .map_err(|e| CategorisedRefusal::new("precondition", e.to_string()))?;
        let dir = match dir {
            Some(dir) => Some(
                std::path::absolute(&dir).map_err(|e| validation(format!("--dir {dir}: {e}")))?,
            ),
            None => None,
        };
        return Ok(WorkflowRead::Compile(Box::new(CompileAsk {
            cwd,
            dir,
            check: call.switch("check").map_err(validation)?,
            loosened_by: call.value("loosened-by").map_err(validation)?,
            json: call.switch("json").map_err(validation)?,
        })));
    }
    // `--foreground <id>`: the parser hands the id to the flag, as Node's did.
    let (detached, swallowed) = match call.flags().flag("foreground") {
        None => (true, None),
        Some(FlagValue::One(FlagScalar::Str(text))) if text == "false" => (true, None),
        Some(FlagValue::One(FlagScalar::Str(text))) if text != "true" => {
            (false, Some(text.clone()))
        }
        Some(_) => (false, None),
    };
    // A bare `--foreground` (never `--foreground <id>`): a foreground run that settles exits with its outcome's code.
    let outcome_exit = matches!(
        call.flags().flag("foreground"),
        Some(FlagValue::One(FlagScalar::Bool))
    );
    // A flag that needs a value: absent is `None`, a bare or empty use is refused with `message`.
    let field = |name: &str, message: &str| -> Result<Option<String>, CategorisedRefusal> {
        match call.flags().flag(name) {
            None => Ok(None),
            Some(FlagValue::One(FlagScalar::Str(text))) if !text.is_empty() => {
                Ok(Some(text.clone()))
            }
            Some(_) => Err(validation(message.to_string())),
        }
    };
    if call.sub_word() == Some("start") {
        return start_request(&call, dir, (detached, outcome_exit), swallowed, &field);
    }
    let named_root = dir.is_some();
    let root = match dir {
        Some(dir) => {
            std::path::absolute(&dir).map_err(|e| validation(format!("--dir {dir}: {e}")))?
        }
        None => root.map_err(|e| CategorisedRefusal::new("precondition", e))?,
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
            outcome_exit,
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
        Some("gate") => {
            let case_id = case_id("fgos workflow gate <id> --worktree <path> --writes <paths>")?;
            let worktree = required("worktree", "workflow gate requires --worktree <path>")?;
            let worktree = std::path::absolute(&worktree)
                .map_err(|e| validation(format!("--worktree {worktree}: {e}")))?;
            let writes = call
                .value("writes")
                .map_err(validation)?
                .map(|w| {
                    w.split(',')
                        .map(|s| fgos_execution::js::trim(s).to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            Ok(WorkflowRead::Gate(Box::new(GateAsk {
                case_id,
                worktree,
                writes,
                activity: call.value("activity").map_err(validation)?,
                timeout: call.value("timeout").map_err(validation)?,
                reason: call.value("reason").map_err(validation)?,
                root,
            })))
        }
        Some("records") => Ok(WorkflowRead::Records { root }),
        Some("show") => {
            let id = match call.parsed().positional.get(1) {
                Some(id) => Some(id.clone()),
                None => call.value("id").map_err(validation)?,
            };
            Ok(WorkflowRead::Show {
                // The definition in force is the main checkout's, also for a caller in a linked worktree.
                root: if named_root {
                    root
                } else {
                    main_checkout_of(root)
                },
                workflow_id: id.filter(|id| !id.is_empty()).ok_or_else(|| {
                    validation("workflow show requires a workflow id: fgos workflow show <id>")
                })?,
                json: call.switch("json").map_err(validation)?,
            })
        }
        Some("resume") => {
            let case_id = case_id("fgos workflow resume <id>")?;
            Ok(WorkflowRead::Resume(Box::new(ResumeAsk {
                case_id,
                seats: field("seats", "--seats requires pipe-separated lenses")?,
                timeout_given: call.flags().flag("timeout").is_some(),
                account_given: call.flags().flag("account").is_some(),
                worktree: call.value("worktree").map_err(validation)?,
                detached,
                outcome_exit,
                dir: call.value("dir").map_err(validation)?,
                cwd: std::env::current_dir()
                    .map_err(|e| CategorisedRefusal::new("precondition", e.to_string()))?,
                root,
            })))
        }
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
            "workflow: the sub-commands are {}, not {}",
            SUBCOMMANDS.join(", "),
            other.unwrap_or("(none)")
        ))),
    }
}

/// A flag that needs a value: absent is `None`, a bare or empty use is refused with the message given.
type FieldOf<'a> = dyn Fn(&str, &str) -> Result<Option<String>, CategorisedRefusal> + 'a;

/// `workflow start <workflowId>|--units <file> [flags]`: exactly one definition source; `--seats` rebuilds a
/// registered panel and never takes a units file.
fn start_request(
    call: &Call,
    dir: Option<String>,
    (detached, outcome_exit): (bool, bool),
    swallowed: Option<String>,
    field: &FieldOf<'_>,
) -> Result<WorkflowRead, CategorisedRefusal> {
    let workflow_id = match call.parsed().positional.get(1) {
        Some(id) => Some(id.clone()),
        None => call.value("id").map_err(validation)?.or(swallowed),
    };
    let units = field(
        "units",
        "--units requires a file path (YAML or JSON list of units)",
    )?;
    if workflow_id.is_some() == units.is_some() {
        return Err(validation(
            "workflow start requires exactly one of <workflowId> or --units <file>",
        ));
    }
    if units.is_some() && call.flags().flag("seats").is_some() {
        return Err(validation("--seats rebuilds a registered panel pattern; it cannot be used with --units (give each unit its own persona or prefer instead)"));
    }
    let raw = |scalar: &FlagScalar| match scalar {
        FlagScalar::Bool => Value::Bool(true),
        FlagScalar::Str(text) => Value::String(text.clone()),
    };
    let mut plan_flags = serde_json::Map::new();
    for name in ["plan", "phase"] {
        if let Some(FlagValue::One(scalar)) = call.flags().flag(name) {
            plan_flags.insert(name.into(), raw(scalar));
        }
    }
    let context_refs = call.flags().flag("context-ref").map(|v| match v {
        FlagValue::One(scalar) => json!([raw(scalar)]),
        FlagValue::Many(list) => Value::Array(list.iter().map(raw).collect()),
    });
    let effort = field(
        "effort",
        "--effort requires a level (low, medium, high, max)",
    )?;
    let timeout = field(
        "timeout",
        "--timeout requires a duration, e.g. 90m or 5400s",
    )?;
    let account = field("account", "--account requires pool/account (an account of a pool in ~/.fgos/private/accounts.yaml, for example openai/work)")?;
    let request = match call.flags().flag("request") {
        Some(FlagValue::One(FlagScalar::Str(text))) => Some(text.clone()),
        _ => None,
    };
    let stance_options = field(
        "stance-options",
        "--stance-options requires pipe-separated option labels",
    )?
    .map(|s| s.split('|').map(str::to_string).collect());
    let item = field("item", "--item requires the id of a backlog item")?;
    Ok(WorkflowRead::Start(Box::new(StartAsk {
        cwd: std::env::current_dir()
            .map_err(|e| CategorisedRefusal::new("precondition", e.to_string()))?,
        dir,
        workflow_id,
        units,
        effort,
        timeout,
        account,
        request,
        item,
        plan_flags,
        stance_options,
        context_refs,
        frame: field(
            "frame",
            "--frame requires key=value pairs, e.g. dispatches=3,rigorFloor=high",
        )?,
        seats: field("seats", "--seats requires pipe-separated lenses")?,
        parent_case: field("case", "--case requires the id of the parent case")?,
        inherit: field("inherit", "--inherit requires the id of a closed case")?,
        worktree: call.value("worktree").map_err(validation)?,
        detached,
        outcome_exit,
    })))
}

/// The exit of a foreground start, resume or answer: a run that settled (not `running`, with an outcome) exits with
/// its outcome's canonical code, as `fgos run` does; anything else exits 0.
fn settled_exit(data: &Value, outcome_exit: bool) -> i32 {
    match data.get("outcome").and_then(Value::as_str) {
        Some(outcome) if outcome_exit && data["status"] != "running" => {
            fgos_execution::outcome::exit_code_for_outcome(outcome)
        }
        _ => 0,
    }
}

/// The answer of one read.
pub fn answer(read: &WorkflowRead, now_ms: i64) -> Result<VerbAnswer, CategorisedRefusal> {
    let outcome_exit = match read {
        WorkflowRead::Answer(ask) => ask.outcome_exit,
        WorkflowRead::Start(ask) => ask.outcome_exit,
        WorkflowRead::Resume(ask) => ask.outcome_exit,
        _ => false,
    };
    let data = match read {
        WorkflowRead::Status { root, case_id } => {
            fgos_workflow::status::status_workflow(root, case_id, now_ms)
                .map_err(|e| validation(e.message))?
        }
        WorkflowRead::Records { root } => records(root)?,
        WorkflowRead::Propose(ask) => return propose(ask),
        WorkflowRead::Compile(ask) => return compile(ask),
        WorkflowRead::Show {
            root,
            workflow_id,
            json,
        } => return show(root, workflow_id, *json),
        WorkflowRead::Answer(ask) => answer_case(ask).map_err(refused_by)?,
        WorkflowRead::Close {
            root,
            case_id,
            reason,
        } => close_case(root, case_id, reason.as_deref(), false).map_err(refused_by)?,
        WorkflowRead::Gate(ask) => {
            // A gate that ran is a settled answer; it exits with the canonical code of its outcome, as `fgos run` does.
            let data = gate_case(ask)?;
            let exit = fgos_execution::outcome::exit_code_for_outcome(
                data["outcome"].as_str().unwrap_or_default(),
            );
            return Ok(VerbAnswer {
                data,
                exit,
                text: None,
            });
        }
        WorkflowRead::Prune {
            root,
            older_than,
            apply,
        } => prune_cases(root, older_than.as_deref(), *apply, now_ms).map_err(refused_by)?,
        WorkflowRead::Start(ask) => super::workflow_start::start(ask)?,
        WorkflowRead::Resume(ask) => super::workflow_start::resume(ask)?,
    };
    // The detached advance writes only its progress lines to its log: the result is read with `workflow status`.
    let detached_child = matches!(read, WorkflowRead::Resume(ask) if !ask.detached)
        && std::env::var(fgos_workflow::proposer::ADVANCE_DETACHED_ENV).as_deref() == Ok("1");
    Ok(VerbAnswer {
        exit: settled_exit(&data, outcome_exit),
        data,
        text: detached_child.then(String::new),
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
    fn find_plan_inherit(&self, guide: &Value, dir: &str, worktree: Option<&str>) -> Option<Value> {
        let worktree = worktree
            .map(PathBuf::from)
            .filter(|w| w.is_dir())
            .unwrap_or_else(|| self.main_root.clone());
        fgos_workflow::inherit::find_plan_inherit(
            &self.main_root,
            guide,
            dir,
            &worktree,
            &|commit| super::workflow_start::changed_since(&self.main_root, commit),
        )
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
    /// The check of the pack covering `plan` (`backlog_host::plan_check`, as the land guard asks it), over the
    /// checkout's plan; a check that cannot judge it is a broken contract, never a pass.
    fn plan_contract(&self, plan: &str) -> PlanContract {
        let file = self.repo.root().join(plan);
        match super::backlog_host::plan_check(
            plan,
            &[&file.to_string_lossy()],
            None,
            self.repo.root(),
        ) {
            Ok(super::backlog_host::PlanCheck::NotShipped) => PlanContract::Unchecked,
            Ok(super::backlog_host::PlanCheck::Passed(report)) => {
                PlanContract::Kept(report["plans"][0]["intent"].clone())
            }
            Ok(super::backlog_host::PlanCheck::Failed(rules)) => PlanContract::Broken(rules),
            Err(why) => {
                PlanContract::Broken(vec![format!("the plan check could not judge it: {why}")])
            }
        }
    }
}

fn refused(e: Refused) -> CategorisedRefusal {
    validation(e.message)
}

/// The route table of every domain that keeps a registry, in the project or in the running payload.
fn route_tables(
    main_root: &Path,
    payload_root: &Path,
) -> Result<Vec<(String, Value)>, CategorisedRefusal> {
    let domains: std::collections::BTreeSet<String> = [main_root, payload_root]
        .iter()
        .filter_map(|root| std::fs::read_dir(root.join("domains")).ok())
        .flatten()
        .flatten()
        .filter(|entry| entry.path().join("registry.yaml").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    domains
        .into_iter()
        .map(|domain| {
            let (table, _) =
                super::supervision::domain_routes(main_root, &domain).map_err(validation)?;
            Ok((domain, table))
        })
        .collect()
}

/// `(domain, workType)` of each work item the plan's `source` names; none with no plan, no readable plan or no such row.
fn source_rows(
    main_root: &Path,
    checkout_root: &Path,
    plan: Option<&str>,
) -> Result<Vec<(String, String)>, CategorisedRefusal> {
    let Some(cited) = plan
        .and_then(|plan| std::fs::read_to_string(checkout_root.join(plan)).ok())
        .and_then(|text| super::portfolio::citing_plan_of_text("", &text))
        .filter(|cited| !cited.source.is_empty())
    else {
        return Ok(Vec::new());
    };
    let view = super::backlog_host::view(main_root, "workflow-propose")
        .map_err(|r| validation(format!("the work-item record cannot be read: {}", r.code)))?;
    Ok(cited
        .source
        .iter()
        .filter_map(|id| view.items.get(id))
        .map(|item| (item.domain.clone(), item.work_type.clone()))
        .collect())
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
        let domain =
            routed_domain(&route_tables(&main_root, &ports.payload_root)?, &[]).map_err(refused)?;
        let table = ports.slice_table(&domain).map_err(refused)?;
        // Who would run this: the guide the domain routes a ready plan to. A domain that routes none keeps the
        // caller's --verify required.
        let guide = routed_guide(
            &route_tables(&main_root, &ports.payload_root)?,
            &domain,
            "*",
        )
        .ok()
        .and_then(|id| {
            let entry = load_workflow(&id, Some(&main_root), &ports.payload_root).ok()?;
            guide_of(&id, &entry.workflow)
        });
        propose_from_request(
            request,
            &writes,
            ask.verify.as_deref(),
            guide.as_ref(),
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
        let id = match &ask.guide {
            Some(id) => id.clone(),
            None => {
                let tables = route_tables(&main_root, &ports.payload_root)?;
                let rows = source_rows(&main_root, &checkout_root, ask.plan.as_deref())?;
                let domains: Vec<&str> = rows.iter().map(|(domain, _)| domain.as_str()).collect();
                let domain = routed_domain(&tables, &domains).map_err(refused)?;
                // Rows of different work types read the row every work type takes.
                let work_type = match rows.split_first() {
                    Some(((_, first), rest)) if rest.iter().all(|(_, t)| t == first) => first,
                    _ => "*",
                };
                routed_guide(&tables, &domain, work_type).map_err(refused)?
            }
        };
        let id = id.as_str();
        let entry = load_workflow(id, Some(&main_root), &ports.payload_root)
            .map_err(|e| validation(e.message))?;
        let guide = guide_of(id, &entry.workflow).ok_or_else(|| {
            validation(format!(
                "\"{id}\" has no guide part: propose needs a conductor guide"
            ))
        })?;
        let shipped = shipped_catalog();
        let catalog = PatternCatalog {
            runner_config: &runner,
            shipped: &shipped,
        };
        let proposal = SliceProposal {
            manifest: &manifest,
            plan: ask.plan.as_deref(),
            guide: &guide,
            steps: &entry.workflow["steps"],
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

/// The guide part of the workflow `id`, with its `id` and the `runner` of the definition; `None` without one.
fn guide_of(id: &str, workflow: &Value) -> Option<Value> {
    let mut guide = workflow.get("guide").filter(|g| g.is_object())?.clone();
    guide["id"] = Value::String(id.to_string());
    guide["runner"] = workflow["runner"].clone();
    Some(guide)
}

/// The main checkout of the linked worktree rooted at `root`; any other root is its own.
fn main_checkout_of(root: PathBuf) -> PathBuf {
    let Some(repo) = fgos_git::GitDriver::topology_at(&root).ok().flatten() else {
        return root;
    };
    let same = |a: &Path, b: &Path| a.canonicalize().ok() == b.canonicalize().ok();
    if repo.work_tree().is_some_and(|tree| same(tree, &root)) {
        repo.trusted_main_root().to_path_buf()
    } else {
        root
    }
}

/// `workflow show <id>`: the one definition in force for the project at `root`.
fn show(root: &Path, id: &str, json: bool) -> Result<VerbAnswer, CategorisedRefusal> {
    let payload = crate::active_payload_root().unwrap_or_else(|_| root.to_path_buf());
    let data = fgos_workflow::definition::show::show_workflow(id, Some(root), &payload)
        .map_err(|e| validation(e.message))?;
    let text = (!json).then(|| fgos_workflow::definition::show::render(&data));
    Ok(VerbAnswer {
        data,
        exit: 0,
        text,
    })
}

// ---- compile ----------------------------------------------------------------------------------------------------

/// Whether `question` is the owner's `Approve`, asked about a plan or about a case of `workflow`.
fn loosening_approval(main_root: &Path, question: &str, workflow: &str) -> Result<(), String> {
    let fold = super::backlog_host::owner_questions(main_root)
        .map_err(|why| format!("the question store cannot be read: {why}"))?;
    approval_of(&fold, main_root, question, workflow)
}

fn approval_of(
    fold: &fgos_questions::store::Fold,
    main_root: &Path,
    question: &str,
    workflow: &str,
) -> Result<(), String> {
    let asked = fold
        .questions()
        .find(|q| q.asked.id == question)
        .ok_or_else(|| format!("there is no owner question {question}"))?;
    if asked.state == fgos_questions::store::State::Cancelled
        || !super::backlog_host::approves(asked)
    {
        return Err(format!(
            "question {question} is not answered \"Approve\" by the owner"
        ));
    }
    let origin = asked.asked.origin.value.as_str();
    let about_the_workflow = origin.strip_prefix("case:").is_some_and(|rest| {
        let case = rest.split('#').next().unwrap_or_default();
        read_case_projection(main_root, case, true)
            .is_ok_and(|read| read.state["workflow"]["id"] == workflow)
    });
    if origin.starts_with("plan:") || about_the_workflow {
        Ok(())
    } else {
        Err(format!(
            "question {question} is about {origin}, not a plan or a case of {workflow}"
        ))
    }
}

/// `workflow compile`: checks every source of the root and writes the compiled form, or with `--check` judges it.
fn compile(ask: &CompileAsk) -> Result<VerbAnswer, CategorisedRefusal> {
    let repo = fgos_git::GitDriver::topology_at(ask.dir.as_deref().unwrap_or(&ask.cwd))
        .ok()
        .flatten();
    let work_tree = repo
        .as_ref()
        .and_then(|r| r.work_tree().map(Path::to_path_buf));
    let root = match &ask.dir {
        Some(dir) => dir.clone(),
        None => work_tree.clone().ok_or_else(|| {
            validation(format!(
                "{} is not inside a git working tree; name the root with --dir",
                ask.cwd.display()
            ))
        })?,
    };
    // Only a root that is a checkout has a main checkout other than itself.
    let same = |a: &Path, b: &Path| a.canonicalize().ok() == b.canonicalize().ok();
    let main_root = match (&repo, &work_tree) {
        (Some(repo), Some(tree)) if same(tree, &root) => repo.trusted_main_root().to_path_buf(),
        _ => root.clone(),
    };
    let payload = crate::active_payload_root().ok();
    let resolves = |named: &Named| name_resolves(named, &root, payload.as_deref());
    let done =
        fgos_workflow::definition::compile::compile(&fgos_workflow::definition::compile::Compile {
            root: &root,
            main_root: &main_root,
            payload: payload.as_deref(),
            source_checkout: fgos_distribution::launcher::source_checkout(&root),
            check: ask.check,
            loosened_by: ask.loosened_by.as_deref(),
            approve: &|question, workflow| loosening_approval(&main_root, question, workflow),
            resolves: &resolves,
            only: None,
        })
        .map_err(|problems| {
            validation(format!(
                "workflow compile wrote nothing:\n{}",
                problems.join("\n")
            ))
        })?;
    if !done.stale.is_empty() {
        return Err(validation(format!(
            "the compiled form is not in step with its source; run `{}`:\n{}",
            fgos_workflow::definition::compile::COMPILE_COMMAND,
            done.stale.join("\n")
        )));
    }
    let data = json!({
        "ok": true,
        "written": done.written,
        "changed": done.changed,
        "loosened": done.loosened,
    });
    let text = (!ask.json).then(|| {
        let mut lines: Vec<String> = done.changed.clone();
        lines.extend(done.loosened.iter().map(|l| format!("loosened: {l}")));
        lines.extend(done.written.iter().map(|w| format!("wrote {w}")));
        if lines.is_empty() {
            lines.push("the compiled form is in step".to_string());
        }
        lines.join("\n") + "\n"
    });
    Ok(VerbAnswer {
        data,
        exit: 0,
        text,
    })
}

// ---- the writers: answer, close, prune ------------------------------------------------------------------------

/// The human gate door's `require`, asked in process, as the Workflow's consent port.
pub(crate) struct HostConsent<'a>(pub(crate) &'a Path);

impl ConsentPort for HostConsent<'_> {
    fn require(&self, subject: &Value) -> Result<Value, ConsentRefusal> {
        super::human_gate::require_subject(self.0, subject).map_err(|r| ConsentRefusal {
            code: r.code,
            detail: r.detail,
        })
    }
}

/// A Workflow refusal as the CLI shows it: its sentence and its code, under the code's exit category.
pub(crate) fn refused_by(e: LedgerError) -> CategorisedRefusal {
    let category = match e.code {
        "case-not-found" => "not-found",
        "case-advance-busy"
        | "gate-already-answered"
        | "case-closed"
        | "case-exists"
        | "case-admission-busy" => "conflict",
        "workflow-ledger-corrupt" | "workflow-ledger-unterminated" => "corrupt-log",
        "close-refused" | "gate-not-parked" | "nested-write-from-confined-worker" => "precondition",
        "gate-unknown"
        | "invalid-case-id"
        | "invalid-step-id"
        | "invalid-older-than"
        | "invalid-prune-age"
        | "consent-missing"
        | "nothing-to-resume"
        | "frame-exhausted"
        | "frame-remaining-unknown" => "validation",
        _ => return CategorisedRefusal::unexpected(format!("{} [{}]", e.message, e.code)),
    };
    CategorisedRefusal::new(category, format!("{} [{}]", e.message, e.code))
}

fn refusal(code: &'static str, message: String) -> LedgerError {
    LedgerError { code, message }
}

pub(crate) fn writable(dir: &Path) -> bool {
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

/// `(commonDir, ref)` of the checkout `worktree` is: the Git common directory and the branch it has out (`HEAD` when
/// detached); both null outside a repository.
pub(crate) fn workflow_checkout(worktree: &Path) -> Result<(Value, Value), String> {
    let Some((driver, repo)) = fgos_git::GitDriver::open_at(worktree)
        .map_err(|e| format!("{} cannot be read as a checkout: {e:?}", worktree.display()))?
    else {
        return Ok((Value::Null, Value::Null));
    };
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let root = repo.work_tree().map(real);
    let common = json!(repo.common_dir().to_string_lossy());
    let mut cursor = None;
    loop {
        let page = driver
            .list_worktrees(&repo, cursor, 4096)
            .map_err(|e| format!("the worktrees cannot be listed: {e:?}"))?;
        for row in page.entries.into_iter().filter(|r| !r.bare) {
            if Some(real(Path::new(&*String::from_utf8_lossy(&row.path)))) == root {
                let reference = row.branch.as_ref().map_or_else(
                    || "HEAD".to_string(),
                    |b| b.as_str().trim_start_matches("refs/heads/").to_string(),
                );
                return Ok((common, json!(reference)));
            }
        }
        if page.complete {
            return Err("checkout registration not found".into());
        }
        cursor = page.next_cursor;
    }
}

/// What the case port asks of this machine: the human gate door of the project in process, Git for a worktree's
/// checkout, this process's dispatch depth and environment.
pub(crate) struct HostAdmission {
    root: PathBuf,
}

impl HostAdmission {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    /// The case port of the project at `root`.
    pub(crate) fn port(root: &Path) -> CasePort<HostAdmission> {
        CasePort::new(root, Self::new(root))
    }
}

impl ConsentPort for HostAdmission {
    fn require(&self, subject: &Value) -> Result<Value, ConsentRefusal> {
        HostConsent(&self.root).require(subject)
    }
}

impl AdmissionHost for HostAdmission {
    fn consent(&self) -> &dyn ConsentPort {
        self
    }
    fn checkout(&self, worktree: &Path) -> Result<(Value, Value), String> {
        workflow_checkout(worktree)
    }
    fn dispatch_depth(&self) -> f64 {
        fgos_execution::dispatch_env::current_dispatch_depth()
    }
    fn env(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }
    fn reservation_id(&self) -> Result<String, String> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        let random = fgos_identity::text::random_bytes::<4>()
            .map_err(|e| format!("no random bytes for a reservation id: {e}"))?;
        Ok(reservation_id_of(now, random))
    }
    fn writable(&self, dir: &Path) -> bool {
        writable(dir)
    }
}

/// `workflow gate`: admit the activity under the worktree's custody, run the command the registered workflow declares
/// on it there, and settle the result through the case port. The command is never one a caller or the worktree
/// supplies; with none declared the gate refuses by name, so a gate never passes for want of something to run.
fn gate_case(ask: &GateAsk) -> Result<Value, CategorisedRefusal> {
    use fgos_execution::admission::{Admission, CaseAdmission};
    use fgos_execution_engine::unit_run::verify as verdicts;
    if ask.writes.is_empty() {
        return Err(validation(
            "gate-writes-required: a gate names the paths it tests: pass --writes <paths>",
        ));
    }
    if !ask.worktree.exists() {
        return Err(validation(format!(
            "gate-worktree-missing: a gate runs in a worktree that exists: {}",
            ask.worktree.display()
        )));
    }
    let root = &ask.root;
    let cfg = load_runner_config(root).map_err(|e| validation(e.message))?;
    let (activity, command) = gate_command(root, &ask.case_id, ask.activity.as_deref())?;
    let limit = match &ask.timeout {
        Some(text) => {
            json!(fgos_execution::bind::parse_run_timeout(text, "--timeout").map_err(validation)?)
        }
        None => cfg.get("timeoutMs").cloned().unwrap_or(Value::Null),
    };
    if let Some(problem) = fgos_execution::bind::run_timeout_problem(&limit, "gate timeoutMs") {
        return Err(validation(problem));
    }
    let worktree = std::fs::canonicalize(&ask.worktree)
        .map_err(|e| validation(format!("{}: {e}", ask.worktree.display())))?;
    let activity = activity.as_str();
    let random = fgos_identity::text::random_bytes::<4>().map_err(|e| {
        CategorisedRefusal::unexpected(format!("no random bytes for the gate run: {e}"))
    })?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let hex: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let unit_run_id = format!("{}{now}-{hex}", fgos_workflow::runtime::GATE_RUN_PREFIX);
    let proposal = fgos_workflow::gate::gate_proposal(
        &ask.case_id,
        activity,
        &ask.writes,
        &worktree.to_string_lossy(),
        &unit_run_id,
        ask.reason.as_deref(),
    );
    let port = HostAdmission::port(root);
    // The command runs as a borrower of the worktree's custody lease, so killing the gate ends the command with it
    // and a reservation whose custody is free is provably dead. Custody is released before the settle, so the
    // worktree is quiet when the port gives its binding back.
    let mut admitted = None;
    let ran = fgos_execution_engine::unit_run::custody::run_under_custody(
        &worktree,
        &fgos_workflow::ledger::fgos_dir(root),
        |custody| {
            let answer = port.admit(&proposal);
            let go = matches!(answer, Ok(Admission::Admitted { .. }));
            admitted = Some(answer);
            if !go {
                return Value::Null;
            }
            // Only a tree that did not change while the check ran is the tree it tested.
            let before = verdicts::tested_tree_digest(&ask.writes, &worktree);
            let timeout = limit.as_u64();
            let verified =
                super::unit_run_host::verify::verify(&command, &worktree, timeout, Some(custody));
            let tested = before.filter(|d| {
                verdicts::tested_tree_digest(&ask.writes, &worktree).as_ref() == Some(d)
            });
            let mut answer = verdicts::answer_of_verify(&verified, "Gate command", &command);
            if let (Some(digest), verdicts::Verdict::Pass) = (tested, &verified.verdict) {
                answer["testedDigest"] = json!(digest);
            }
            json!({
                "verified": super::execution_routes::verified_json(&verified),
                "outcome": verdicts::outcome_of_verify(&verified),
                "answer": answer,
            })
        },
    )
    .map_err(|e| CategorisedRefusal::unexpected(format!("{}: {}", e.code, e.message)))?;
    let reservation_id = match admitted {
        Some(Ok(Admission::Admitted { reservation_id, .. })) => reservation_id,
        Some(Ok(Admission::Refused(r))) => {
            return Err(validation(format!(
                "case admission refused {}: {}",
                r.code, r.condition
            )))
        }
        Some(Err(e)) => {
            return Err(CategorisedRefusal::unexpected(format!(
                "{}: {}",
                e.code, e.message
            )))
        }
        None => {
            return Err(CategorisedRefusal::unexpected(
                "the gate was never admitted",
            ))
        }
    };
    let outcome = ran["outcome"]
        .as_str()
        .unwrap_or("execution-failure")
        .to_string();
    let gate = fgos_workflow::gate::gate_record(&command, &outcome, &ran["verified"]);
    let settle = fgos_workflow::gate::gate_settle(
        &ask.case_id,
        &outcome,
        &unit_run_id,
        &ran["answer"],
        &gate,
    );
    port.settle(&reservation_id, &settle)
        .map_err(|e| CategorisedRefusal::unexpected(format!("{}: {}", e.code, e.message)))?;
    let mut shown = gate;
    if outcome != "pass" {
        shown["tail"] = ran["verified"]["tail"].clone();
    }
    Ok(json!({
        "caseId": ask.case_id,
        "activity": activity,
        "reservationId": reservation_id,
        "outcome": outcome,
        "gate": shown,
    }))
}

/// The activity a gate of the case settles and the command its workflow declares on it, read from the definition
/// registered in the main checkout (or shipped), never from the worktree under test.
fn gate_command(
    root: &Path,
    case_id: &str,
    activity: Option<&str>,
) -> Result<(String, String), CategorisedRefusal> {
    let unreadable = |why: String| {
        validation(format!(
            "gate-command-missing: the gate command is declared as verify on the workflow's integrate activity: {why}"
        ))
    };
    let workflow_id = fgos_workflow::admission::port::workflow_id_of(root, case_id)
        .map_err(|e| unreadable(format!("{}: {}", e.code, e.message)))?
        .ok_or_else(|| unreadable(format!("case {case_id} names no workflow")))?;
    let main_root = main_checkout_of(root.to_path_buf());
    let payload =
        crate::active_payload_root().map_err(|e| CategorisedRefusal::new("precondition", e))?;
    let entry = load_workflow(&workflow_id, Some(&main_root), &payload)
        .map_err(|e| unreadable(e.message))?;
    let guide = guide_of(&workflow_id, &entry.workflow)
        .ok_or_else(|| unreadable(format!("\"{workflow_id}\" has no guide part")))?;
    let activity = activity
        .or_else(|| fgos_workflow::gate::integrate_activity(&guide))
        .unwrap_or(fgos_workflow::gate::GATE_ACTIVITY);
    let command = fgos_workflow::gate::declared_command(&guide, activity).ok_or_else(|| {
        unreadable(format!(
            "workflow \"{workflow_id}\" declares none on activity \"{activity}\""
        ))
    })?;
    Ok((activity.to_string(), command.to_string()))
}

/// An answer is the owner's consent: no dispatched worker gives one, whatever its views of the ledger allow. The
/// refusal names what the worker's view lacks, when it lacks something.
fn refuse_a_worker(root: &Path, case_id: &str) -> Result<(), LedgerError> {
    let host = HostAdmission::new(root);
    if host.dispatch_depth() == 0.0 {
        return Ok(());
    }
    let why = confined_write_refusal(&host, root, Some(case_id))
        .unwrap_or_else(|| "a gate answer is the owner's, never a worker's".into());
    Err(refusal(CONFINED_WRITE_CODE, confined_write_text(&why)))
}

/// A case as an agent reads it; one with no events is no case.
pub(crate) fn read_case(root: &Path, case_id: &str) -> Result<CaseRead, LedgerError> {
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

/// The worktree a case advanced from this call runs in: `--worktree` against the caller's directory, else the
/// checkout the caller's directory is in.
pub(crate) fn advance_worktree(cwd: &Path, worktree: Option<&str>) -> PathBuf {
    if let Some(given) = worktree.filter(|w| !w.is_empty()) {
        return cwd.join(given);
    }
    fgos_git::GitDriver::open_at(cwd)
        .ok()
        .flatten()
        .and_then(|(_, repo)| repo.work_tree().map(Path::to_path_buf))
        .unwrap_or_else(|| cwd.to_path_buf())
}

pub(crate) fn spawn_detached(
    argv: &[OsString],
    cwd: &Path,
    env: &[(OsString, OsString)],
    log: &Path,
) -> std::io::Result<u32> {
    fgos_process::spawn_detached(argv, cwd, env, &[], Some(log))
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
    let answered = match hold {
        None => {
            let mut state = project_workflow_state(&read_events(&ask.root, &ask.case_id, true)?);
            state["recorded"] = json!(true);
            state["appliedBy"] = json!("live proposer");
            state
        }
        Some(hold) => {
            drain_case_inbox(&ask.root, &hold, &consent)?;
            let read = read_case(&ask.root, &ask.case_id)?;
            if read.projection["kind"] == "guide" {
                hold.release();
                conductor_result(read, &ask.case_id)
            } else if ask.detached {
                hold.release();
                let worktree = ask
                    .worktree
                    .as_deref()
                    .filter(|w| !w.is_empty())
                    .map(|w| ask.cwd.join(w));
                super::workflow_start::spawn_advance(
                    &ask.root,
                    &ask.case_id,
                    &ask.cwd,
                    worktree.as_deref(),
                )?
            } else {
                // The answer's own advance, under the hold it took.
                let worktree = advance_worktree(&ask.cwd, ask.worktree.as_deref());
                let state = super::workflow_advance::advance_case(&ask.root, &worktree, hold)?;
                if state["status"] == "completed" {
                    prune_quietly(&ask.root, super::supervision::now_ms());
                }
                state
            }
        }
    };
    Ok(attach_warning(answered, warning))
}

/// An open case and the worktree root of every binding its ledger ever recorded, held now or since released (a
/// settled attempt releases its binding). `None` is a binding event that names no worktree.
pub(super) struct OpenCase {
    pub(super) case_id: String,
    pub(super) worktrees: Vec<Option<String>>,
}

/// Every open case of the project, and the ids of the cases whose ledger cannot be read, each with its code.
pub(super) fn open_cases(root: &Path) -> (Vec<OpenCase>, Vec<(String, &'static str)>) {
    let runs = fgos_execution::case_paths::runs_root(&fgos_workflow::ledger::fgos_dir(root));
    let mut ids: Vec<String> = std::fs::read_dir(runs)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|id| fgos_execution::case_paths::is_case_id(id))
        .collect();
    ids.sort();
    let (mut open, mut unreadable) = (Vec::new(), Vec::new());
    for case_id in ids {
        let read = match read_case_projection(root, &case_id, true) {
            Ok(read) => read,
            Err(e) => {
                unreadable.push((case_id, e.code));
                continue;
            }
        };
        if read.projection["open"] != Value::Bool(true) {
            continue;
        }
        let mut worktrees: Vec<Option<String>> = read
            .events
            .iter()
            .filter(|e| e["type"] == "binding")
            .map(|e| e["payload"]["worktreeRoot"].as_str().map(str::to_owned))
            .collect();
        worktrees.sort();
        worktrees.dedup();
        open.push(OpenCase { case_id, worktrees });
    }
    (open, unreadable)
}

/// A conductor case has nothing to run: its state with the case block is the answer.
pub(crate) fn conductor_result(read: CaseRead, case_id: &str) -> Value {
    let mut state = read.state;
    state["caseId"] = json!(case_id);
    state["case"] = fgos_workflow::status::case_block(&read.projection);
    state
}

/// `answered` with the `--dir` warning, when there is one, added to its `warnings`.
pub(crate) fn attach_warning(mut answered: Value, warning: Option<Value>) -> Value {
    if let (Some(warning), Some(object)) = (warning, answered.as_object_mut()) {
        let warnings = object.entry("warnings").or_insert_with(|| json!([]));
        if let Some(list) = warnings.as_array_mut() {
            list.push(warning);
        }
    }
    answered
}

/// Retire finished cases once a case has closed, after its hold is released; an error or a held lock never changes
/// what closed.
pub(crate) fn prune_quietly(root: &Path, now_ms: i64) {
    let age = DEFAULT_PRUNE_DAYS as i64 * DAY_MS;
    let _ = prune_finished_cases(root, age, true, now_ms, &HostConsent(root));
}

/// `workflow close`: refused while a closure milestone is stale or a consent gate is parked, and while another
/// process holds `advance`. Closing with an attempt still alive keeps its binding, named; with `keep_live` it is
/// refused `reservation-live` instead and the case stays open.
pub(super) fn close_case(
    root: &Path,
    case_id: &str,
    reason: Option<&str>,
    keep_live: bool,
) -> Result<Value, LedgerError> {
    let consent = HostConsent(root);
    let hold = acquire_advance(root, case_id, Some(&consent))?;
    let projection = read_case(root, case_id)?.projection;
    let live = projection["liveReservations"]
        .as_array()
        .is_some_and(|live| !live.is_empty());
    if keep_live && live && projection["open"] == Value::Bool(true) {
        return Err(refusal(
            "reservation-live",
            format!("Workflow case \"{case_id}\" has an attempt that has not settled"),
        ));
    }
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
    super::supervision::project_workflow_records(root).map_err(validation)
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
    #[test]
    fn only_the_owners_approve_about_a_plan_allows_a_loosening() {
        use fgos_questions::record::{
            Answered, Asked, Asker, Parts, QuestionOption, Ref, Scope, ANSWERED, ASKED,
        };
        use fgos_questions::store::{fold, LoggedEvent};
        let at = "2026-01-01T00:00:00Z";
        let option = |label: &str| QuestionOption {
            label: label.into(),
            does: "d".into(),
            gain: "g".into(),
            harm: "h".into(),
            cost: "c".into(),
            recommended: None,
        };
        let asked = |id: &str, about: &str| LoggedEvent {
            event_type: ASKED.into(),
            payload: serde_json::to_value(Asked {
                id: id.into(),
                to: None,
                asked_at: at.into(),
                asker: Asker {
                    session_id: "m/s".into(),
                    handle: "s".into(),
                    roles: Vec::new(),
                    persona: None,
                    pane: None,
                    machine: "m".into(),
                },
                stage: "approve-end-state".into(),
                origin: Ref {
                    value: about.into(),
                    branch: "main".into(),
                    commit: "0".repeat(40),
                },
                headline: "h".into(),
                blocks: "b".into(),
                parts: Parts {
                    what: "w".into(),
                    cause: "c".into(),
                    options: vec![option("Approve"), option("Change")],
                    recommendation: "Approve".into(),
                    default: None,
                    scope: Scope {
                        allows: "a".into(),
                        forbids: "f".into(),
                    },
                },
                migrated: false,
                supersedes: None,
                deadline: None,
                boundary: None,
            })
            .unwrap(),
        };
        let answered = |id: &str, chosen: &str| LoggedEvent {
            event_type: ANSWERED.into(),
            payload: serde_json::to_value(Answered {
                id: id.into(),
                option: Some(chosen.into()),
                text: None,
                by: "owner".into(),
                via: None,
                answered_at: at.into(),
                answerer: None,
                channel: None,
                untrusted: false,
                writer: None,
                on_word_of: None,
            })
            .unwrap(),
        };
        let fold = fold(&[
            asked("q-plan", "plan:261201-0000-demo"),
            answered("q-plan", "Approve"),
            asked("q-change", "plan:261201-0000-demo"),
            answered("q-change", "Change"),
            asked("q-work", "work:p-abc"),
            answered("q-work", "Approve"),
            asked("q-open", "plan:261201-0000-demo"),
        ]);
        let judge = |id: &str| approval_of(&fold, Path::new("."), id, "coding/deliver");
        assert_eq!(judge("q-plan"), Ok(()));
        for (id, why) in [
            ("q-change", "is not answered"),
            ("q-open", "is not answered"),
            ("q-work", "not a plan or a case of coding/deliver"),
            ("q-none", "there is no owner question"),
        ] {
            let refused = judge(id).unwrap_err();
            assert!(refused.contains(why), "{id}: {refused}");
        }
    }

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
                // A rooted path with no drive is made absolute on Windows.
                root: PathBuf::from(fgos_process::vector_paths::native_abs("/q")),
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

    // Moved from test/cli/verb-exit.test.mjs with the verb (3j): which workflow result asks for which exit.
    #[test]
    fn a_settled_foreground_run_exits_with_its_outcome_and_anything_else_exits_0() {
        let root = Ok(PathBuf::from("/p"));
        let bare = |args: &[&str]| match project_request(&os(args), root.clone()).unwrap() {
            WorkflowRead::Start(ask) => ask.outcome_exit,
            WorkflowRead::Resume(ask) => ask.outcome_exit,
            WorkflowRead::Answer(ask) => ask.outcome_exit,
            other => panic!("not a run call: {other:?}"),
        };
        assert!(bare(&["workflow", "start", "x", "--foreground"]));
        assert!(bare(&["workflow", "resume", "wf-1", "--foreground"]));
        assert!(
            !bare(&["workflow", "resume", "--foreground", "wf-1"]),
            "--foreground <id> takes the id"
        );
        assert!(!bare(&["workflow", "start", "x"]));
        assert_eq!(settled_exit(&json!({ "outcome": "findings" }), true), 14);
        assert_eq!(
            settled_exit(&json!({ "outcome": "findings", "status": "running" }), true),
            0
        );
        assert_eq!(settled_exit(&json!({ "outcome": "findings" }), false), 0);
        assert_eq!(settled_exit(&json!({ "outcome": null }), true), 0);
    }

    #[test]
    fn a_prune_age_is_a_whole_number_of_days() {
        let empty = fgos_process::test_support::temp_dir()
            .join(format!("fgos-prune-age-{}", std::process::id()));
        let refused = prune_cases(&empty, Some("2w"), false, 0).unwrap_err();
        assert_eq!(refused.code, "invalid-older-than");
        let dry = prune_cases(&empty, None, false, 0).unwrap();
        assert_eq!(
            dry,
            json!({ "applied": false, "olderThanDays": 14, "cases": [], "unitRuns": [], "kept": [], "bytes": 0 })
        );
    }
}
