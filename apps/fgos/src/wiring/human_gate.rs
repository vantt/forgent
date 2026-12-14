//! `fgos gate check <id> --gate <contextApprove|validateApprove> ...`: the human gate door's decision for one of the
//! two skill-embedded gates, served natively. The item's facts come from the Work view (`WorkSource`), the level
//! from the project's config, and the decision from `fgos_human_gate::decide::decide_v0`.

use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome,
    OperationId, OperationProvider, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome,
};
use fgos_human_gate::decide::{decide_v0, Verdict};
use fgos_human_gate::subject::{ChildSpec, Subject, SubjectKind, WorkFacts};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const CHECK_OPERATION_ID: &str = "gate.check";

/// The sub-commands of `fgos gate`.
pub const AVAILABLE_SUBCOMMANDS: &[&str] = &["check"];

pub const CHECK_DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed("gate.check.builtin"),
    operation_id: OperationId::from_static(CHECK_OPERATION_ID),
    component_class: Cow::Borrowed("human-gate"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("gate.check.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("gate.check.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

const USAGE: &str =
    "fgos gate check <id> --gate <contextApprove|validateApprove> [--artifact <path>] [--plan <path>] [--children <json>] [--cost <REVERSIBLE|EXPENSIVE>]";

/// One `fgos gate check` call as the projector read it; the door checks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRequest {
    /// The project the invocation doors resolved, or why there is none.
    pub root: Result<PathBuf, String>,
    pub sub: Option<String>,
    pub id: Option<String>,
    pub gate: Option<String>,
    pub artifact: Option<String>,
    pub plan: Option<String>,
    pub children: Option<String>,
    pub cost: Option<String>,
}

/// Reads a call of `gate` (`args[0]` is the verb). A bare value flag reads as absent, which the door refuses.
pub fn project_request(args: &[OsString], root: Result<PathBuf, String>) -> CheckRequest {
    let call = crate::routing::Call::new(args);
    let value = |name: &str| call.value(name).ok().flatten().filter(|v| !v.is_empty());
    CheckRequest {
        root,
        sub: call.sub_word().map(str::to_owned),
        id: call.arguments().into_iter().next().or_else(|| value("id")),
        gate: value("gate"),
        artifact: value("artifact"),
        plan: value("plan"),
        children: value("children"),
        cost: value("cost"),
    }
}

fn refused(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", format!("gate check: {}", message.into()))
}

fn require<'a>(value: &'a Option<String>, message: &str) -> Result<&'a str, CategorisedRefusal> {
    value.as_deref().ok_or_else(|| refused(message))
}

fn read_text(path: &str, flag: &str) -> Result<String, CategorisedRefusal> {
    std::fs::read_to_string(path).map_err(|e| {
        CategorisedRefusal::unexpected(format!("gate check: cannot read --{flag} {path}: {e}"))
    })
}

/// The item `id` of the Work view the project's main checkout holds, or `None`.
fn work_item(root: &Path, id: &str) -> Option<Value> {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let state = fgos_work_state::WorkSource::read_state_json(&main)?;
    state["work"].get(id).cloned()
}

/// Checks the call, builds the subject and decides it.
pub fn check(request: &CheckRequest) -> Result<Value, CategorisedRefusal> {
    if request.sub.as_deref() != Some("check") {
        return Err(refused(format!(
            "unknown sub-command {:?}; usage: {USAGE}",
            request.sub.as_deref().unwrap_or("")
        )));
    }
    let id = require(&request.id, &format!("an item id is required: {USAGE}"))?;
    let gate = require(
        &request.gate,
        "--gate <contextApprove|validateApprove> is required",
    )?;
    let kind = SubjectKind::from_gate(gate).ok_or_else(|| {
        refused(format!(
            "--gate must be \"contextApprove\" or \"validateApprove\", got \"{gate}\""
        ))
    })?;
    let mut subject = Subject {
        kind,
        work: None,
        artifact_text: None,
        plan_text: None,
        child_specs: Vec::new(),
        cost: None,
    };
    match kind {
        SubjectKind::Context => {
            let path = require(
                &request.artifact,
                "--gate contextApprove requires --artifact <path>",
            )?;
            subject.artifact_text = Some(read_text(path, "artifact")?);
        }
        SubjectKind::Plan => {
            let path = require(
                &request.plan,
                "--gate validateApprove requires --plan <path>",
            )?;
            subject.plan_text = Some(read_text(path, "plan")?);
            if let Some(children) = &request.children {
                let parsed: Value = serde_json::from_str(children)
                    .map_err(|e| refused(format!("--children is not valid JSON: {e}")))?;
                subject.child_specs = ChildSpec::list_from(&parsed);
            }
            subject.cost = Some(
                require(
                    &request.cost,
                    "--gate validateApprove requires --cost <REVERSIBLE|EXPENSIVE>",
                )?
                .to_owned(),
            );
        }
    }
    let root = request
        .root
        .as_ref()
        .map_err(|e| CategorisedRefusal::new("precondition", format!("gate check: {e}")))?;
    let item = work_item(root, id)
        .ok_or_else(|| refused(format!("no work item \"{id}\" (work-item-unknown)")))?;
    subject.work = Some(WorkFacts::from_item(&item));
    let decision = decide_v0(&subject, &fgos_human_gate::level::read_level(root));
    Ok(json!({
        "canAutoApprove": decision.decision == Verdict::Auto,
        "decision": decision.decision,
        "reasons": decision.reasons,
    }))
}

pub struct CheckProvider {
    descriptor: ProviderDescriptor,
}

impl Default for CheckProvider {
    fn default() -> Self {
        Self {
            descriptor: CHECK_DESCRIPTOR,
        }
    }
}

impl OperationProvider for CheckProvider {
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
            events.record_event(&format!("{CHECK_OPERATION_ID}.invoked"));
            let request = request
                .input
                .downcast_ref::<CheckRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not CheckRequest".into())
                })?;
            let output: Box<dyn std::any::Any + Send> = match check(request) {
                Ok(answer) => Box::new(JsonOutcome(answer)),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                output,
            ))
        })
    }
}
