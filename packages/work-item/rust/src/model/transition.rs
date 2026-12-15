//! Layer-a status transitions: the table is the vocabulary's, with its five conditions. `doing` is derived
//! from a claim and is never a stored status, so it is never a transition target.

use serde_json::Value;

use super::refusal::{code, Refusal};
use super::vocabulary::{vocabulary, Condition};

/// Facts about the caller and the item that a condition reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct TransitionCtx<'a> {
    /// The caller holds the item's active claim (holder-only).
    pub caller_holds_claim: bool,
    /// The reason the writer gave (reason-required).
    pub reason: Option<&'a str>,
    /// The caller is a person, not an agent (person-only).
    pub caller_is_person: bool,
    /// The item's stage is the last the workflow declares (after-last-stage).
    pub after_last_stage: bool,
    /// A plan whose status is done closes the item: it cites it under `source` and not under `keepOpen`
    /// (plan-closed).
    pub plan_closed: bool,
}

fn refuse(from: &str, to: &str, condition: Option<&str>) -> Refusal {
    Refusal::new(code::TRANSITION_NOT_ALLOWED)
        .with("from", from)
        .with("to", to)
        .with("condition", condition.map_or(Value::Null, Value::from))
}

/// Allow or refuse `from` -> `to`. An absent edge and a failed condition both refuse with
/// `transition-not-allowed`; the carried `condition` names the failed one, or is null for an absent edge.
pub fn check_status_transition(
    from: &str,
    to: &str,
    ctx: &TransitionCtx<'_>,
) -> Result<(), Refusal> {
    let Some(edge) = vocabulary().transition(from, to) else {
        return Err(refuse(from, to, None));
    };
    let satisfied = match edge.condition {
        None => true,
        Some(Condition::HolderOnly) => ctx.caller_holds_claim,
        Some(Condition::ReasonRequired) => ctx.reason.is_some_and(|r| !r.trim().is_empty()),
        Some(Condition::PersonOnly) => ctx.caller_is_person,
        Some(Condition::AfterLastStage) => ctx.after_last_stage,
        Some(Condition::PlanClosed) => ctx.plan_closed,
    };
    if satisfied {
        Ok(())
    } else {
        Err(refuse(from, to, edge.condition.map(Condition::name)))
    }
}
