//! The `label` op of `fgos internal context-engine`: the label door of the held outside units. The rules of the door
//! (order of the refusals, writer from the channel, an owner label kept over an agent label) and the prompt text are
//! the crate's (`fgos_agent_context_engine::outside`); this file reads the request, finds the rules in force and
//! frames the result.

use std::path::Path;

use fgos_agent_context_engine::outside::{find_unit, label_prompt, set_label, Stored, Writer};
use fgos_agent_context_engine::refusal::Refusal;
use fgos_agent_context_engine::store::{check_repository, label_candidates, Nearest};
use serde_json::{json, Value};

use super::{open_project, refusal_json};

/// How many in-force rules the prompt offers as clash candidates.
const CANDIDATES: usize = 5;

/// Why the op could not answer: a request that does not match the contract, or the machinery failing.
pub(super) enum Failure {
    Invalid(String),
    Failed(String),
}

fn refused(refusals: &[Refusal]) -> Value {
    json!({
        "ok": false,
        "refusals": refusals.iter().map(refusal_json).collect::<Vec<_>>(),
    })
}

pub(super) fn run(
    root: &Path,
    as_of: &str,
    request: &Value,
    channel: Writer,
    prompt: Option<&str>,
) -> Result<Value, Failure> {
    let project = open_project(root).map_err(Failure::Failed)?;
    // The rules in force are the clash targets; a refusal about another unit never stops a label.
    let checked = match check_repository(
        &project.paths,
        as_of,
        &project.owners,
        &project.live,
        Nearest::Skip,
    ) {
        Ok(checked) => checked,
        Err(refusals) => return Ok(refused(&refusals)),
    };
    let repo = &project.paths.repo_root;
    if let Some(unit_ref) = prompt {
        let unit = match find_unit(repo, unit_ref) {
            Ok(unit) => unit,
            Err(refusal) => return Ok(refused(&[refusal])),
        };
        let found = label_candidates(
            &project.paths,
            &checked.corpus,
            &checked.in_force,
            &unit.text,
            CANDIDATES,
        );
        let text = match &found {
            Ok(candidates) => label_prompt(&unit, Ok(candidates), &project.live),
            Err(why) => label_prompt(&unit, Err(&why.0), &project.live),
        };
        return Ok(json!({ "ok": true, "unit": unit.unit_ref(), "prompt": text }));
    }
    let unit_ref = request
        .get("unit")
        .and_then(Value::as_str)
        .filter(|unit| !unit.is_empty())
        .ok_or_else(|| {
            Failure::Invalid("unit must be a non-empty string, <toolDir>/<unit>".into())
        })?;
    let body = request
        .get("label")
        .filter(|label| label.is_object())
        .ok_or_else(|| Failure::Invalid("label must be a JSON object".into()))?;
    match set_label(
        repo,
        unit_ref,
        body,
        channel,
        &checked.in_force,
        &project.live,
    ) {
        Err(refusal) => Ok(refused(&[refusal])),
        Ok(Stored::Written(label)) => Ok(json!({
            "ok": true, "refusals": [], "unit": unit_ref, "stored": true, "label": label.to_value(),
        })),
        Ok(Stored::KeptOwner(label)) => Ok(json!({
            "ok": true, "refusals": [], "unit": unit_ref, "stored": false, "kept": "owner",
            "label": label.to_value(),
        })),
    }
}
