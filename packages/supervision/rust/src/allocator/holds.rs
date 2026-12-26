//! The owner's holds: a scope, a level and an optional end. Every level stops new work in its scope; what a `pause`
//! does to running work is a direction the caller adds.

use fgos_identity::text::iso_utc_secs;

use super::snapshot::{Item, Phase};
use crate::ledger::{Hold, HoldScope};

fn standing(hold: &Hold, now: u64) -> bool {
    hold.until
        .as_deref()
        .is_none_or(|until| iso_utc_secs(until).is_none_or(|at| at > now))
}

/// The first standing hold that covers this phase of this item. A machine scope covers no item: see
/// [`on_machine`].
pub fn on_item<'a>(holds: &'a [Hold], now: u64, item: &Item, phase: &Phase) -> Option<&'a Hold> {
    holds.iter().find(|hold| {
        standing(hold, now)
            && match &hold.scope {
                HoldScope::All => true,
                HoldScope::NeedsPerson => phase.person.is_some() || phase.may_reach_person,
                HoldScope::Domain(domain) => *domain == item.domain,
                HoldScope::Workflow(workflow) => *workflow == phase.key.workflow,
                HoldScope::Goal(goal) => item.goal.as_ref() == Some(goal),
                HoldScope::Item(id) => *id == item.id,
                HoldScope::Machine(_) => false,
            }
    })
}

/// The first standing hold on starting anything on this machine.
pub fn on_machine<'a>(holds: &'a [Hold], now: u64, machine: &str) -> Option<&'a Hold> {
    holds.iter().find(|hold| {
        standing(hold, now) && matches!(&hold.scope, HoldScope::Machine(id) if id == machine)
    })
}
