//! `fgos choose` and `fgos choose settle`: the composition root of the Choice component. It asks the bind door for the
//! adapter of capability `choice-model` (the function `fgos dispatch decide --for choice-model` calls), builds the
//! Event Store adapter of the decision log, loads the kinds of the active release's payload and calls the use case.
//! The use case, the ports and the Clef adapter are `fgos-choice`, `fgos-choice-event-log` and `fgos-choice-clef`.
//!
//! The verb takes its question as flags, never a file: a path a confined head names is the head's own, and the host
//! must not open it, so `choose` reads no input path. `fgos choose --job <name> --text <text> --kind <kind>...` asks
//! each kind about the text (the question id is the kind); `fgos choose settle <decisionId> --question <id>
//! --pick <option id> --by <role>` records the caller's final pick against the model's record.
use super::backlog_classify;
use super::portfolio::{AddCaller, AddRefusal, DoorCall};
use crate::routing::Call;
use fgos_choice::kinds::Kinds;
use fgos_choice::{Answered, ChoiceModel, ChooseRequest as ChoiceRequest, DecisionLog};
use fgos_choice_clef::{Clef, Settings};
use fgos_choice_event_log::EventLog;
use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome,
    OperationId, OperationProvider, OperationRequest, ProviderDescriptor, ProviderError,
    ProviderLifecycle, ProviderOutcome,
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const OPERATION_ID: &str = "choose.run";
/// The capability the adapter is bound for.
pub const CAPABILITY: &str = "choice-model";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("choice"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("choose.run.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("choose.run.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// What one call asks, as the projector read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verb {
    Ask {
        job: String,
        text: String,
        kinds: Vec<String>,
    },
    Settle {
        decision: String,
        question: String,
        pick: String,
        by: String,
    },
}

/// One `fgos choose` invocation: where it ran, and the call or the reason it is malformed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooseRequest {
    pub cwd: PathBuf,
    pub dir: Option<String>,
    pub home: Option<PathBuf>,
    pub verb: Result<Verb, String>,
}

fn text_flag(call: &Call, name: &str) -> Option<String> {
    match call.parsed().flag(name) {
        Some(FlagValue::One(FlagScalar::Str(value))) => Some(value.clone()),
        _ => None,
    }
}

fn many_flag(call: &Call, name: &str) -> Vec<String> {
    match call.parsed().flag(name) {
        Some(FlagValue::One(FlagScalar::Str(value))) => vec![value.clone()],
        Some(FlagValue::Many(values)) => values
            .iter()
            .filter_map(|v| match v {
                FlagScalar::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn read_verb(call: &Call) -> Result<Verb, String> {
    let positional = &call.parsed().positional;
    let need = |name: &str| {
        text_flag(call, name)
            .filter(|v| !v.is_empty())
            .ok_or_else(|| format!("choose needs --{name}"))
    };
    match positional.first().map(String::as_str) {
        Some("settle") => Ok(Verb::Settle {
            decision: positional
                .get(1)
                .cloned()
                .ok_or("choose settle needs a decision id")?,
            question: need("question")?,
            pick: need("pick")?,
            by: need("by")?,
        }),
        None => {
            let kinds = many_flag(call, "kind");
            if kinds.is_empty() {
                return Err("choose needs at least one --kind".into());
            }
            Ok(Verb::Ask {
                job: need("job")?,
                text: need("text")?,
                kinds,
            })
        }
        Some(other) => Err(format!(
            "unknown choose word \"{other}\"; the only word is settle"
        )),
    }
}

/// Reads a call of `choose` (`args[0]` is the verb) through the shared parser.
pub fn project_choose_request(args: &[OsString]) -> ChooseRequest {
    let call = Call::new(args);
    ChooseRequest {
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        dir: call.named_dir(),
        home: fgos_config::machine::home_dir(|key| std::env::var(key).ok()),
        verb: read_verb(&call),
    }
}

// ---- the composition ---------------------------------------------------------------------------------------

/// The Clef tuning of the project's effective config; a key no layer sets keeps the adapter's default.
fn settings_of(root: &Path) -> Settings {
    let mut settings = Settings::default();
    let read = |key: &str| {
        fgos_config::provider::effective_value(root, &format!("choice.clef.{key}"))
            .ok()
            .flatten()
    };
    if let Some(model) = read("model").and_then(|v| v.as_str().map(str::to_owned)) {
        settings.model = model;
    }
    if let Some(ms) = read("timeoutMs").and_then(|v| v.as_u64()) {
        settings.timeout_ms = ms;
    }
    if let Some(base) = read("baseUrl").and_then(|v| v.as_str().map(str::to_owned)) {
        settings.base_url = base;
    }
    settings
}

/// The model the bind door names for `choice-model`: `clef` becomes the Clef adapter; no executor, an unknown one,
/// or Clef with a value missing gives none (`NoDecision{off}`).
pub fn adapter(root: &Path) -> Option<Box<dyn ChoiceModel>> {
    let decided = super::dispatch_decide::decide_purpose(root, CAPABILITY).ok()?;
    match decided.executor_id.as_deref() {
        Some("clef") => {
            Clef::from_project(root, settings_of(root)).map(|c| Box::new(c) as Box<dyn ChoiceModel>)
        }
        _ => None,
    }
}

/// The kinds of the active release's payload.
pub fn kinds() -> Result<Kinds, String> {
    let payload =
        crate::active_payload_root().map_err(|e| format!("the payload cannot be resolved: {e}"))?;
    Kinds::load(&payload).map_err(|e| e.to_string())
}

fn writer() -> String {
    fgos_identity::resolve::resolve_current().id.to_string()
}

/// One call of the use case over the project's log with `model`.
pub fn choose_with(
    root: &Path,
    request: &ChoiceRequest,
    model: Option<&dyn ChoiceModel>,
) -> Result<Answered, String> {
    let kinds = kinds()?;
    let log = EventLog::open(root, &writer()).map_err(|e| e.to_string())?;
    fgos_choice::choose(request, &kinds, model, &log).map_err(|e| e.to_string())
}

/// The domain a sure `domain` answer names for `state`, `None` for anything else: no adapter, an unsure answer,
/// a failed call or an unreadable payload. Nothing is recorded when there is no adapter to ask.
pub fn sure_domain(root: &Path, state: Value) -> Option<String> {
    let model = adapter(root)?;
    let request: ChoiceRequest = serde_json::from_value(json!({
        "job": "head-start",
        "state": state,
        "questions": {"domain": {"kind": "domain"}}
    }))
    .ok()?;
    match choose_with(root, &request, Some(&*model))
        .ok()?
        .answers
        .remove("domain")?
    {
        fgos_choice::Outcome::Chose { choice, .. } => Some(choice),
        _ => None,
    }
}

/// `fgos backlog classify`: the pass of `value_classify.rs` over the project's open rows, with the bound model, the
/// release's kinds and the Event Store log. A dry run needs none of them.
pub fn classify(
    root: &Path,
    payload_root: fn() -> Result<PathBuf, String>,
    call: &DoorCall,
    caller: &AddCaller,
) -> Result<Value, AddRefusal> {
    if call.dry_run {
        return backlog_classify::dry_run(root, call, caller);
    }
    let kinds = kinds().map_err(|detail| AddRefusal {
        code: "classify-kinds-unreadable".to_owned(),
        detail,
    })?;
    let log = EventLog::open(root, &caller.writer).map_err(|e| AddRefusal {
        code: "classify-log-unreadable".to_owned(),
        detail: e.to_string(),
    })?;
    let model = adapter(root);
    backlog_classify::run_with(
        root,
        payload_root,
        call,
        caller,
        model.as_deref(),
        &kinds,
        &log,
    )
}

fn answer(request: &ChooseRequest) -> Result<Value, CategorisedRefusal> {
    let validation = |m: String| CategorisedRefusal::new("validation", m);
    let verb = request.verb.clone().map_err(validation)?;
    let root = resolve_invocation_root(&RootRequest {
        cwd: &request.cwd,
        dir: request.dir.as_deref(),
        policy: RootPolicy::CallerTree,
        home: request.home.as_deref(),
    })
    .map_err(|r| CategorisedRefusal::new("validation", r.message))?
    .root;
    let failed = |m: String| CategorisedRefusal::new("precondition", m);
    match verb {
        Verb::Ask { job, text, kinds } => {
            let questions: BTreeMap<String, Value> = kinds
                .iter()
                .map(|k| (k.clone(), json!({"kind": k})))
                .collect();
            let asked: ChoiceRequest = serde_json::from_value(json!({
                "job": job, "state": {"text": text}, "questions": questions
            }))
            .map_err(|e| CategorisedRefusal::new("validation", e.to_string()))?;
            let model = adapter(&root);
            let answered = choose_with(&root, &asked, model.as_deref()).map_err(failed)?;
            serde_json::to_value(answered)
                .map_err(|e| CategorisedRefusal::unexpected(e.to_string()))
        }
        Verb::Settle {
            decision,
            question,
            pick,
            by,
        } => {
            let log = EventLog::open(&root, &writer()).map_err(|e| failed(e.to_string()))?;
            log.settled(&decision, &question, &pick, &by)
                .map_err(|e| failed(e.to_string()))?;
            Ok(json!({"decisionId": decision, "questionId": question, "pick": pick, "by": by}))
        }
    }
}

/// The provider of `choose.run`.
pub struct ChooseProvider {
    descriptor: ProviderDescriptor,
}

impl ChooseProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for ChooseProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for ChooseProvider {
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
                .downcast_ref::<ChooseRequest>()
                .ok_or_else(|| {
                    ProviderError::SemanticValidation("input is not ChooseRequest".into())
                })?;
            let contract = DESCRIPTOR.outcome_contract.clone();
            Ok(match answer(request) {
                Ok(value) => ProviderOutcome::completed(contract, Box::new(JsonOutcome(value))),
                Err(refusal) => ProviderOutcome::completed(contract, Box::new(refusal)),
            })
        })
    }
}
