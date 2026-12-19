//! `fgos can-i <argv...>` outside a head: what the head permission table says about an argv, as a native operation.
//! Inside a head the request socket answers it (`routing::confined_head_call`); here the call runs locally under the
//! caller's own rights. The table is the one the head path reads (`fgos_session_host::forwarder::can_i`, read only):
//! with a head persona named in the environment the answer is that persona's row, with none the answer says plainly
//! that no head persona applies.

use fgos_host_runtime::{
    ContractRef, EventSink, HostInvocation, InvocationControl, JsonOutcome, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome,
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

pub const OPERATION_ID: &str = "can-i.decide";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("session-host"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("can-i.decide.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("can-i.decide.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

/// One `fgos can-i` invocation, as the projector read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanIRequest {
    pub cwd: PathBuf,
    /// The words after `can-i`, without `--json`.
    pub argv: Vec<String>,
    /// The head persona named in the environment (`FGOS_HEAD_PERSONA`), when it is one the table knows.
    pub persona: Option<String>,
}

/// Reads a call of `can-i` (`args[0]` is the verb): the leading `--json`, `--dir <path>` and a bare `--` are the
/// call's own; everything from the first other word on is the judged argv, flags included.
pub fn project_request(args: &[OsString]) -> CanIRequest {
    let mut words = args
        .iter()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .peekable();
    while let Some(word) = words.peek() {
        match word.as_str() {
            "--json" => {
                words.next();
            }
            "--dir" => {
                words.next();
                words.next();
            }
            "--" => {
                words.next();
                break;
            }
            _ => break,
        }
    }
    let argv = words.collect();
    let persona = std::env::var("FGOS_HEAD_PERSONA")
        .ok()
        .filter(|persona| fgos_session_host::permissions::knows(persona));
    CanIRequest {
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        argv,
        persona,
    }
}

/// The answer: `{decision, reason}` for a known head persona, `{decision: null, persona: null, reason}` outside a head.
pub fn answer(request: &CanIRequest) -> Value {
    if request.argv.is_empty() {
        return json!({ "decision": null, "persona": null, "reason": "usage: fgos can-i <verb> [args...]" });
    }
    match &request.persona {
        Some(persona) => {
            let (decision, reason) =
                fgos_session_host::forwarder::can_i(persona, &json!(request.argv), &request.cwd);
            json!({
                "decision": decision.as_str(),
                "persona": persona,
                "reason": format!("{reason} (outside a head: this is what {persona} would get inside one; the call itself runs locally under the caller's own rights)"),
            })
        }
        None => json!({
            "decision": null,
            "persona": null,
            "reason": "no head persona applies outside a head: the call runs locally under the caller's own rights",
        }),
    }
}

pub struct CanIProvider {
    descriptor: ProviderDescriptor,
}

impl CanIProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for CanIProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for CanIProvider {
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
            let request = request.input.downcast_ref::<CanIRequest>().ok_or_else(|| {
                ProviderError::SemanticValidation("input is not CanIRequest".into())
            })?;
            Ok(ProviderOutcome::completed(
                DESCRIPTOR.outcome_contract.clone(),
                Box::new(JsonOutcome(answer(request))),
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(persona: Option<&str>, words: &[&str]) -> CanIRequest {
        CanIRequest {
            cwd: std::env::temp_dir(),
            argv: words.iter().map(|w| (*w).to_owned()).collect(),
            persona: persona.map(str::to_owned),
        }
    }

    #[test]
    fn can_i_outside_a_head_says_no_persona_applies_and_a_named_persona_gets_its_table_row() {
        let outside = answer(&request(None, &["session", "read", "s1"]));
        assert!(outside["decision"].is_null() && outside["persona"].is_null());
        assert!(outside["reason"]
            .as_str()
            .unwrap()
            .contains("outside a head"));

        let persona = fgos_session_host::permissions::personas()[0];
        let inside = answer(&request(Some(persona), &["session", "read", "s1"]));
        assert_eq!(inside["persona"], persona);
        assert!(["allow", "ask", "deny"].contains(&inside["decision"].as_str().unwrap()));
    }

    #[test]
    fn can_i_judges_the_argv_whole_with_its_own_flags_and_keeps_only_leading_json_and_dir_for_itself(
    ) {
        let read = |words: &[&str]| {
            let mut all = vec![OsString::from("can-i")];
            all.extend(words.iter().map(OsString::from));
            project_request(&all).argv
        };
        let want: Vec<String> = ["release", "check", "--worktree", "/x"]
            .iter()
            .map(|w| (*w).to_owned())
            .collect();
        assert_eq!(read(&["release", "check", "--worktree", "/x"]), want);
        assert_eq!(
            read(&[
                "--json",
                "--dir",
                "/p",
                "release",
                "check",
                "--worktree",
                "/x"
            ]),
            want
        );
        assert_eq!(read(&["--", "release", "check", "--worktree", "/x"]), want);
        assert_eq!(read(&["land", "--json"]), ["land", "--json"]);
    }
}
