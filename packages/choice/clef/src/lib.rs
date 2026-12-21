//! The Clef adapter of the `ChoiceModel` port: Cloudflare Workers AI, model `clef-flash`, in the wire shape of
//! the owner's multica patch 0007. It is off unless both secret values resolve, fails open (every problem is a
//! `ModelError`), follows no redirect, never reads an error body, ends at its timeout, and lets neither the
//! account id nor the token reach a log, an error or `Debug`. Spec: `docs/platform/choice/spec.md` section 7.

use fgos_choice::{ChoiceModel, ModelError, RawAnswer, WireQuestion};
use fgos_secrets::SecretValue;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// The secret declarations of `core/config-standard/secrets.yaml`, and the one consumer allowed to read them.
pub const ACCOUNT_SECRET: &str = "FGOS_CLEF_ACCOUNT_ID";
pub const TOKEN_SECRET: &str = "FGOS_CLEF_TOKEN";
pub const CONSUMER: &str = "clef";

pub const DEFAULT_BASE_URL: &str = "https://api.cloudflare.com/client/v4";
pub const DEFAULT_MODEL: &str = "clef-flash";
pub const DEFAULT_TIMEOUT_MS: u64 = 1500;

/// The adapter's tuning, the three `choice.clef.*` config keys; the host reads them and passes them in, so the
/// adapter reads no config of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub model: String,
    pub timeout_ms: u64,
    pub base_url: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            model: DEFAULT_MODEL.to_owned(),
            timeout_ms: DEFAULT_TIMEOUT_MS,
            base_url: DEFAULT_BASE_URL.to_owned(),
        }
    }
}

pub struct Clef {
    account: String,
    token: SecretValue,
    settings: Settings,
    agent: ureq::Agent,
}

impl std::fmt::Debug for Clef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Clef")
            .field("model", &self.settings.model)
            .finish_non_exhaustive()
    }
}

/// An account id is 32 hex digits.
fn account_ok(account: &str) -> bool {
    account.len() == 32 && account.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Where the two values are searched, for a loud failure that names places and never a value.
pub fn missing_report(root: &Path) -> Vec<String> {
    [ACCOUNT_SECRET, TOKEN_SECRET]
        .iter()
        .filter_map(|name| {
            fgos_config::secrets_seam::resolve_for(root, name, CONSUMER)
                .err()
                .map(|e| format!("{name}: {e}"))
        })
        .collect()
}

impl Clef {
    /// The adapter with both values read through the secrets seam for consumer `clef`; `None` (the port's `off`)
    /// when either resolves from nowhere, is empty, or the account id is not 32 hex digits.
    pub fn from_project(root: &Path, settings: Settings) -> Option<Clef> {
        let account =
            fgos_config::secrets_seam::resolve_for(root, ACCOUNT_SECRET, CONSUMER).ok()?;
        let token = fgos_config::secrets_seam::resolve_for(root, TOKEN_SECRET, CONSUMER).ok()?;
        Clef::new(account.expose().trim(), token, settings)
    }

    pub fn new(account: &str, token: SecretValue, settings: Settings) -> Option<Clef> {
        if !account_ok(account) || token.expose().trim().is_empty() {
            return None;
        }
        // No redirect is followed (the token is never replayed elsewhere) and a 3xx is an answer, not an error.
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_millis(settings.timeout_ms)))
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .build()
            .into();
        Some(Clef {
            account: account.to_ascii_lowercase(),
            token,
            settings,
            agent,
        })
    }

    fn url(&self) -> String {
        format!(
            "{}/accounts/{}/ai/run/@cf/cloudflare/{}",
            self.settings.base_url.trim_end_matches('/'),
            self.account,
            self.settings.model
        )
    }
}

/// The multica wire body: `{model, state, questions: {id: {type: "choice", instructions, criteria}}}`.
fn body(model: &str, state: &Value, questions: &BTreeMap<String, WireQuestion>) -> Value {
    let questions: serde_json::Map<String, Value> = questions
        .iter()
        .map(|(id, q)| {
            (
                id.clone(),
                json!({"type": "choice", "instructions": q.instructions, "criteria": q.criteria}),
            )
        })
        .collect();
    json!({"model": model, "state": state, "questions": questions})
}

fn answers_of(response: &Value) -> Result<BTreeMap<String, RawAnswer>, ModelError> {
    if response.get("success").and_then(Value::as_bool) == Some(false) {
        return Err(ModelError::Malformed);
    }
    let answers = response
        .pointer("/result/answers")
        .and_then(Value::as_object)
        .ok_or(ModelError::Malformed)?;
    answers
        .iter()
        .map(|(id, raw)| {
            if let Some(kind) = raw.get("type").and_then(Value::as_str) {
                if kind != "choice" {
                    return Err(ModelError::Malformed);
                }
            }
            let choice = raw
                .get("choice")
                .and_then(Value::as_str)
                .ok_or(ModelError::Malformed)?;
            let probabilities = raw
                .get("probabilities")
                .and_then(Value::as_object)
                .ok_or(ModelError::Malformed)?
                .iter()
                .map(|(key, p)| {
                    p.as_f64()
                        .map(|p| (key.clone(), p))
                        .ok_or(ModelError::Malformed)
                })
                .collect::<Result<BTreeMap<_, _>, _>>()?;
            Ok((
                id.clone(),
                RawAnswer {
                    choice: choice.to_owned(),
                    probabilities,
                },
            ))
        })
        .collect()
}

impl ChoiceModel for Clef {
    fn id(&self) -> &str {
        &self.settings.model
    }

    fn ask(
        &self,
        state: &Value,
        questions: &BTreeMap<String, WireQuestion>,
    ) -> Result<BTreeMap<String, RawAnswer>, ModelError> {
        let payload = serde_json::to_vec(&body(&self.settings.model, state, questions))
            .map_err(|_| ModelError::Malformed)?;
        let sent = self
            .agent
            .post(&self.url())
            .header("Authorization", &format!("Bearer {}", self.token.expose()))
            .header("Content-Type", "application/json")
            .send(&payload[..]);
        let mut response = sent.map_err(|e| match e {
            ureq::Error::Timeout(_) => ModelError::Timeout,
            _ => ModelError::Unreachable,
        })?;
        let status = response.status().as_u16();
        if status != 200 {
            // Error bodies are never read: they can echo the request.
            return Err(ModelError::Http(status));
        }
        let bytes = response.body_mut().read_to_vec().map_err(|e| match e {
            ureq::Error::Timeout(_) => ModelError::Timeout,
            _ => ModelError::Malformed,
        })?;
        let parsed: Value = serde_json::from_slice(&bytes).map_err(|_| ModelError::Malformed)?;
        answers_of(&parsed)
    }
}
