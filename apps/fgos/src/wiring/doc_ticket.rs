//! `fgos doc ticket --input <file> --answer <locate answer> [--json]`: the documentation write door's `write` moment,
//! served by the host. The writer hands in its ticket (the claim, the decision, the place it chose and the locate
//! file that `knowledge attest` takes) and the answer `fgos doc locate --json` gave; the checks of
//! `docWriterDoor.moments.write` judge the ticket and, when none that blocks fails, it is saved in
//! `.fgos-doc/tickets/` at the root of the checkout the call stands in. What the checks find is the crate's; this
//! module hands them the working tree, Convention in process, the backlog and the plans of the main checkout (a
//! worker's own edit of a plan footprint never counts as a request), and the moment's configuration. It writes no
//! prose and nothing outside the ticket directory.

use super::doc_locate::{linked_checkout, read_caller_file};
use crate::routing::Call;
use fgos_config::ladder::{door_settings, DoorCheck, OnFail};
use fgos_documentation::writer_door::answer::AnswerFacts;
use fgos_documentation::writer_door::checks::{
    judge_write, Fail, Kind, PlanFacts, RequestWorld, Step, World, WriteReport,
};
use fgos_documentation::writer_door::store;
use fgos_documentation::writer_door::ticket::Ticket;
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome, VerbAnswer,
};
use fgos_supervision::plan_guard::{frontmatter_entries, string_key_in, string_list};
use std::borrow::Cow;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::SystemTime;

pub const OPERATION_ID: &str = "doc.ticket";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("documentation"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("doc.ticket.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("doc.ticket.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// One call, as the projector read it: the text of both files, read from the caller's working directory.
#[derive(Debug, Clone)]
pub struct DocTicketRequest {
    pub root: PathBuf,
    pub input: String,
    pub answer: String,
    pub json: bool,
}

fn validation(message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new("validation", message)
}

/// Reads `doc ticket --input <file> --answer <file> [--json]`.
pub fn project_request(
    args: &[OsString],
    root: PathBuf,
) -> Result<DocTicketRequest, CategorisedRefusal> {
    let call = Call::new(args);
    let file = |flag: &str| -> Result<String, CategorisedRefusal> {
        let name = call
            .value(flag)
            .map_err(validation)?
            .ok_or_else(|| validation(format!("doc ticket requires --{flag} <file>")))?;
        read_caller_file(&name, flag)
    };
    Ok(DocTicketRequest {
        root,
        input: file("input")?,
        answer: file("answer")?,
        json: call.switch("json").map_err(validation)?,
    })
}

pub(super) fn fail_of(on_fail: OnFail) -> Fail {
    match on_fail {
        OnFail::Refuse => Fail::Refuse,
        OnFail::Return => Fail::Return,
        OnFail::Record => Fail::Record,
    }
}

pub(super) fn step_of(check: &DoorCheck) -> Step {
    Step {
        name: check.name.clone(),
        on_fail: fail_of(check.on_fail),
        project_command: check.run.is_some(),
    }
}

/// The working tree of the checkout the writer stands in, Convention, and the backlog and plans of the main
/// checkout.
struct HostWorld {
    here: PathBuf,
    main: PathBuf,
    /// The project holds fgOS's own platform documents, which Convention's rules describe.
    platform: bool,
}

impl World for HostWorld {
    fn exists(&self, path: &str) -> bool {
        self.here.join(path).exists()
    }

    fn read(&self, path: &str) -> Result<String, String> {
        std::fs::read_to_string(self.here.join(path)).map_err(|e| e.to_string())
    }

    fn classify(&mut self, path: &str) -> Result<Option<Kind>, String> {
        if !self.platform {
            return Ok(None);
        }
        convention_kind(path)
    }

    fn placement_blocks(&mut self, path: &str) -> Result<Vec<String>, String> {
        if !self.platform {
            return Ok(Vec::new());
        }
        let outcome =
            fgos_convention::check_paths(&[path.to_owned()]).map_err(|e| e.to_string())?;
        Ok(outcome
            .violations
            .into_iter()
            .filter(|v| v.posture == Some(fgos_convention::Posture::Block))
            .map(|v| v.message)
            .collect())
    }
}

impl RequestWorld for HostWorld {
    fn row_open(&mut self, id: &str) -> Result<Option<bool>, String> {
        row_open_in(&self.main, id)
    }

    fn plan(&mut self, dir: &str) -> Result<Option<PlanFacts>, String> {
        plan_facts(&self.main, dir)
    }
}

/// Whether the backlog row of the trusted main checkout is open; `None` when there is no such row.
pub(super) fn row_open_in(main: &Path, id: &str) -> Result<Option<bool>, String> {
    let reader = fgos_identity::resolve::resolve_current().id.to_string();
    let row = super::backlog_host::row(main, &reader, id)
        .map_err(|refusal| super::backlog_door::refusal_text(&refusal))?;
    Ok(row.map(|row| {
        let status = row
            .get("status")
            .and_then(|s| s.as_str())
            .unwrap_or_default();
        !fgos_work_item::query::is_resolved(status)
    }))
}

/// Convention's kind of the path, in process; `None` where it classifies nothing.
pub(super) fn convention_kind(path: &str) -> Result<Option<Kind>, String> {
    let answered =
        fgos_convention::classify_paths(&[path.to_owned()]).map_err(|e| e.to_string())?;
    Ok(match answered.classifications.into_iter().next() {
        Some(fgos_convention::ClassifyEntry::Classified { outcome, .. }) => Some(Kind {
            name: outcome.kind,
            generated: outcome.generated,
        }),
        _ => None,
    })
}

/// The plan of `plans/<dir>/` in the trusted main checkout: its status and footprint. `None` when there is none. A
/// worker's own edit of a footprint in its worktree is never read.
pub(super) fn plan_facts(main: &Path, dir: &str) -> Result<Option<PlanFacts>, String> {
    if dir.is_empty() || dir.contains('/') || dir.contains('\\') || dir == ".." || dir == "." {
        return Err(format!("{dir:?} is not a plan directory name"));
    }
    let file = format!("plans/{dir}/plan.md");
    let bytes = match std::fs::read(main.join(&file)) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{file}: {e}")),
    };
    let footprint = string_list(&frontmatter_entries(&file, &bytes)?, "footprint")?;
    Ok(Some(PlanFacts {
        status: string_key_in(&file, &bytes, "status").unwrap_or_default(),
        footprint,
    }))
}

fn read_json(text: &str, what: &str) -> Result<serde_json::Value, CategorisedRefusal> {
    serde_json::from_str(text)
        .map_err(|e| validation(format!("doc ticket: {what} is not valid JSON: {e}")))
}

fn text_of(report: &WriteReport, saved: Option<&str>) -> String {
    let mut text = match saved {
        Some(file) => format!("doc ticket saved: {file}"),
        None => "doc ticket not saved: a check refused it".to_owned(),
    };
    for finding in report.blocking() {
        let _ = write!(text, "\n{finding}");
    }
    for check in report
        .groups
        .iter()
        .flatten()
        .filter(|c| !c.passed && !c.blocks())
    {
        for finding in &check.findings {
            let _ = write!(text, "\nrecorded on the ticket, {}: {finding}", check.name);
        }
    }
    for skipped in &report.skipped {
        let _ = write!(text, "\nnot run, {}: {}", skipped.name, skipped.reason);
    }
    text
}

fn answer(request: &DocTicketRequest) -> Result<VerbAnswer, CategorisedRefusal> {
    let input = read_json(&request.input, "--input")?;
    let located = read_json(&request.answer, "--answer")?;
    let facts = AnswerFacts::from_value(&located)
        .map_err(|e| validation(format!("doc ticket: --answer: {e}")))?;
    let ticket = Ticket::from_input(&input, facts.intended.clone(), facts.search())
        .map_err(|refusal| validation(refusal.message))?;
    let linked = linked_checkout()?;
    let here = linked
        .as_ref()
        .map_or_else(|| request.root.clone(), |(worktree, _)| worktree.clone());
    let main = linked.map_or_else(|| request.root.clone(), |(_, main)| main);
    let settings = door_settings(&main).map_err(|e| CategorisedRefusal::new("precondition", e))?;
    let groups: Vec<Vec<Step>> = settings
        .write
        .iter()
        .map(|group| group.iter().map(step_of).collect())
        .collect();
    let mut world = HostWorld {
        platform: here
            .join(fgos_documentation::doc_checks::GOVERNANCE)
            .exists(),
        here: here.clone(),
        main,
    };
    let report = judge_write(&ticket, &facts, &groups, &mut world);
    let mut data = serde_json::json!({
        "saved": false,
        "id": ticket.id,
        "decision": ticket.decision.as_str(),
        "intended": ticket.intended.to_value(),
        "checks": report.groups,
        "skipped": report.skipped,
    });
    if !report.passed {
        return Ok(VerbAnswer {
            text: (!request.json).then(|| text_of(&report, None)),
            data,
            exit: 1,
        });
    }
    let text = serde_json::to_string_pretty(&ticket.to_value())
        .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))?;
    let file = store::save(&here, &ticket.id, &text, SystemTime::now()).map_err(|e| {
        CategorisedRefusal::unexpected(format!("doc ticket: the ticket could not be saved: {e}"))
    })?;
    let shown = relative(&here, &file);
    data["saved"] = true.into();
    data["file"] = shown.clone().into();
    Ok(VerbAnswer {
        text: (!request.json).then(|| text_of(&report, Some(&shown))),
        data,
        exit: 0,
    })
}

fn relative(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The provider of `doc.ticket`.
pub struct DocTicketProvider {
    descriptor: ProviderDescriptor,
}

impl DocTicketProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl OperationProvider for DocTicketProvider {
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
                .downcast_ref::<DocTicketRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not DocTicketRequest".into())
                })?;
            let contract = self.descriptor.outcome_contract.clone();
            Ok(match answer(request) {
                Ok(verb_answer) => ProviderOutcome::completed(contract, Box::new(verb_answer)),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}
