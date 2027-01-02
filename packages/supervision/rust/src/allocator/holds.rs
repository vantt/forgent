//! The owner's holds: a scope, a level and an optional end. Every level stops new work in its scope; a `pause` also
//! has running work told to stop at its next safe point.

use fgos_identity::text::iso_utc_secs;

use super::snapshot::{Item, Phase, Snapshot};
use crate::ledger::{Entry, Hold, HoldLevel, HoldScope};

/// How often a hold with no end is recalled to the owner.
const RECALL_SECS: u64 = 86_400;

/// Whether the hold has not passed its end.
pub fn standing(hold: &Hold, now: u64) -> bool {
    hold.until
        .as_deref()
        .is_none_or(|until| iso_utc_secs(until).is_none_or(|at| at > now))
}

/// Whether the scope of `hold` takes in this phase of this item. A machine scope takes in no item.
fn covers(hold: &Hold, item: &Item, phase: &Phase) -> bool {
    match &hold.scope {
        HoldScope::All => true,
        HoldScope::NeedsPerson => phase.person.is_some() || phase.may_reach_person,
        HoldScope::Domain(domain) => *domain == item.domain,
        HoldScope::Workflow(workflow) => *workflow == phase.key.workflow,
        HoldScope::Goal(goal) => item.goal.as_ref() == Some(goal),
        HoldScope::Item(id) => *id == item.id,
        HoldScope::Machine(_) => false,
    }
}

/// The first standing hold that covers this phase of this item. A machine scope covers no item: see
/// [`on_machine`].
pub fn on_item<'a>(holds: &'a [Hold], now: u64, item: &Item, phase: &Phase) -> Option<&'a Hold> {
    holds
        .iter()
        .find(|hold| standing(hold, now) && covers(hold, item, phase))
}

/// The first hold among `holds` at level `pause` that covers this running entry, by its machine or, when its phase
/// row is known, by the phase of its item.
pub fn pausing<'a>(snapshot: &'a Snapshot, entry: &Entry) -> Option<&'a Hold> {
    let holds = &snapshot.ledger.holds;
    let now = snapshot.taken_at;
    let pauses = |hold: &&Hold| hold.level == HoldLevel::Pause;
    let on_it = |hold: &Hold| match &hold.scope {
        HoldScope::Machine(id) => *id == entry.machine,
        _ => snapshot
            .items
            .iter()
            .find(|i| i.id == entry.phase.item)
            .zip(snapshot.phases.iter().find(|p| p.key == entry.phase))
            .is_some_and(|(item, phase)| covers(hold, item, phase)),
    };
    holds
        .iter()
        .filter(pauses)
        .find(|hold| standing(hold, now) && on_it(hold))
}

/// The instant of the latest daily recall of a hold with no end that is due at `now`, else that of its first one:
/// a day after it was placed, then every day. A hold with an end, or placed at an unknown time, is never recalled.
pub fn recall_instant(hold: &Hold, now: u64) -> Option<u64> {
    if hold.until.is_some() {
        return None;
    }
    let since = iso_utc_secs(hold.since.as_deref()?)?;
    let days = (now.saturating_sub(since) / RECALL_SECS).max(1);
    Some(since + days * RECALL_SECS)
}

/// The first standing hold on starting anything on this machine.
pub fn on_machine<'a>(holds: &'a [Hold], now: u64, machine: &str) -> Option<&'a Hold> {
    holds.iter().find(|hold| {
        standing(hold, now) && matches!(&hold.scope, HoldScope::Machine(id) if id == machine)
    })
}
