//! Consent on a case's milestones: how an owner's gate answer reaches them. An answer to an input gate, or an
//! approval of a consent gate, achieves each milestone the step produces (or the ones the answer names) with a
//! `gate-answer` receipt; a clarification of a consent gate achieves nothing. A milestone that needs a verify receipt
//! is reached only by the settle that carries one. The receipt names the human gate door's grant (the `q-` id the
//! approval was recorded under), which admission asks the door about.

use serde_json::{json, Map, Value};

use crate::ledger::state::{assign, key_of, or_null};
use crate::projection::{is_delivery_milestone, items, Ctx};

/// Fold one `gate.answer` event's payload into the projection's milestones.
pub(crate) fn fold_gate_answer(ctx: &mut Ctx, p: &Value) {
    let step = key_of(p.get("stepId"));
    let step_mode = ctx
        .legacy
        .get("steps")
        .and_then(|s| s.get(&step))
        .and_then(|s| s.get("gate"))
        .and_then(|g| g.get("mode"))
        .filter(|m| !m.is_null());
    let mode = step_mode
        .or_else(|| p.get("mode").filter(|m| !m.is_null()))
        .cloned()
        .unwrap_or(json!("consent"));
    let approved = p.get("approved") == Some(&Value::Bool(true));
    if !(mode == json!("input") || approved) {
        return;
    }
    let mut receipt = Map::new();
    receipt.insert("kind".into(), json!("gate-answer"));
    receipt.insert("evaluator".into(), json!("gate-answer"));
    receipt.insert("passed".into(), json!(true));
    receipt.insert("approved".into(), json!(approved));
    receipt.insert("answeredAt".into(), or_null(p.get("answeredAt")));
    assign(&mut receipt, "stepId", p.get("stepId").cloned());
    receipt.insert("grant".into(), or_null(p.get("grant")));
    let receipt = Value::Object(receipt);
    let targets: Vec<String> = match p.get("milestones").filter(|v| !v.is_null()) {
        Some(named) => items(Some(named)).iter().map(|m| key_of(Some(m))).collect(),
        None => ctx.produces(p.get("stepId")),
    };
    let consent = mode == json!("consent");
    for id in targets {
        if is_delivery_milestone(ctx.guide, &id) {
            continue;
        }
        ctx.achieve(
            &id,
            p.get("subjectDigest"),
            vec![
                ("receipt", Some(receipt.clone())),
                ("consent", Some(json!(consent))),
            ],
        );
    }
}

/// Why the human gate door holds no grant for a subject: its refusal code (`consent-missing`, `consent-stale`, ...)
/// and the sentence it gave. Anything the door cannot answer refuses too, under its own code, so consent fails toward
/// asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentRefusal {
    pub code: String,
    pub detail: String,
}

/// The human gate door's `require`, as the Workflow asks it: the grant covering a subject, or why there is none. The
/// host wires it in process; a test passes a fake.
pub trait ConsentPort {
    fn require(&self, subject: &Value) -> Result<Value, ConsentRefusal>;
}

/// The human gate door's subject of a Workflow gate step, bound to the digest of what its question shows.
pub fn workflow_step_subject(case_id: &str, step_id: &str, digest: Option<&str>) -> Value {
    let mut subject = Map::new();
    subject.insert("kind".into(), json!("workflow-step"));
    subject.insert("ref".into(), json!(format!("case:{case_id}#{step_id}")));
    if let Some(digest) = digest {
        subject.insert("digest".into(), json!(digest));
    }
    Value::Object(subject)
}
