//! `fgos workflow status <id>` and `fgos workflow records`: thin wiring over `fgos-workflow`'s read side. Both read
//! only and answer the envelope; the other `workflow` sub-commands still run on the legacy payload.
//!
//! `status` answers a case's run state with its projection (`case`), the process that advances it (`advance`), the
//! bindings judgment and the seat providers; an id that names no case is refused `case-not-found`. `records` answers
//! the scheduling records of every open case and the ids of the closed ones; a broken ledger fails the read, never
//! becomes an empty case. `--dir <root>` reads another project.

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

use crate::routing::Call;

pub const OPERATION_ID: &str = "workflow.read";

/// The sub-commands the host serves; the rest of `workflow` is the legacy payload's.
pub const SUBCOMMANDS: &[&str] = &["records", "status"];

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
    };
    Ok(VerbAnswer {
        data,
        exit: 0,
        text: None,
    })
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
