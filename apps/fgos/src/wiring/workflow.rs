//! `fgos workflow status <id>`, `fgos workflow records` and `fgos workflow propose`: thin wiring over `fgos-workflow`'s
//! read side and its proposal. All three only read; the other `workflow` sub-commands still run on the legacy payload.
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
use fgos_workflow::definition::catalog::load_workflow;
use fgos_workflow::propose::classify::{slice_table_for, SliceTable};
use fgos_workflow::propose::frame::PatternCatalog;
use fgos_workflow::propose::validate::{FsRepo, RepoReads};
use fgos_workflow::propose::{
    propose_from_request, propose_from_slices, render_proposal_text, ProposePorts, Refused,
    SliceProposal, DEFAULT_GUIDE,
};
use serde_json::Value;

use super::seat_binding::{HostMachine, HostProbe};
use super::unit_run_host::machine::{load_runner_config, shipped_catalog};
use crate::routing::Call;

pub const OPERATION_ID: &str = "workflow.read";

/// The sub-commands the host serves; the rest of `workflow` is the legacy payload's.
pub const SUBCOMMANDS: &[&str] = &["propose", "records", "status"];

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
    Status { root: PathBuf, case_id: String },
    Records { root: PathBuf },
    Propose(Box<ProposeAsk>),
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
    match call.sub_word() {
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
            project_request(&os(&["workflow", "records", "--json"]), root).unwrap(),
            WorkflowRead::Records {
                root: PathBuf::from("/p")
            }
        );
    }
}
