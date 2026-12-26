//! Running work on the ledger: every claim a machine holds on a phase has one open entry, and the entry ends when
//! the claim does. [`settle`] answers the reports that make the ledger's open entries agree with the claims; the
//! machine that holds, or held, a claim writes them.

use crate::ledger::{Body, ClaimRef, Entry, FailReason, PhaseKey, Report, Reported, State};

/// One claim on the address of a phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub artifact: String,
    pub claim: ClaimRef,
    pub machine: String,
}

/// What the claims are judged by.
pub struct Facts<'a> {
    /// The machine that writes.
    pub machine: &'a str,
    /// Every claim the record holds, of any machine.
    pub claims: &'a [Held],
    /// Whether two addresses name one artifact.
    pub same: &'a dyn Fn(&str, &str) -> bool,
    /// How a run of this machine whose claim is gone ended, when not well: by its artifact.
    pub failure: &'a dyn Fn(&str) -> Option<FailReason>,
    /// Whether an entry opened now was found running, not started here.
    pub adopted: bool,
}

/// The reports for `state`. `phase` names the phase of a claim no assignment stands for; a claim it cannot name is
/// left without an entry for this time.
pub fn settle(
    state: &State,
    facts: &Facts<'_>,
    phase: &mut dyn FnMut(&Held) -> Option<PhaseKey>,
) -> Vec<Body> {
    let step = state.next_step();
    let started = state.started();
    let under = |entry: &Entry, held: &Held| {
        (facts.same)(&entry.phase.artifact, &held.artifact)
            && entry.claim.as_ref() == Some(&held.claim)
    };
    let mut bodies = Vec::new();
    for entry in &started {
        let on = |held: &&Held| (facts.same)(&held.artifact, &entry.phase.artifact);
        if facts.claims.iter().any(|held| under(entry, held)) {
            continue;
        }
        let mine = entry.machine == facts.machine;
        let (status, reason) = match facts.claims.iter().find(on) {
            // Another machine holds it now and says so itself.
            Some(held) if held.machine != facts.machine => continue,
            Some(_) if !mine => (Reported::Failed, Some(FailReason::MachineLost)),
            None if !mine => continue,
            _ => match (facts.failure)(&entry.phase.artifact) {
                Some(reason) => (Reported::Failed, Some(reason)),
                None => (Reported::Done, None),
            },
        };
        bodies.push(Body::Report(Report {
            step,
            entry: entry.entry.clone(),
            phase: entry.phase.clone(),
            machine: entry.machine.clone(),
            status,
            reason,
            waiting: None,
            run: entry.run.clone(),
            claim: entry.claim.clone(),
            adopted: entry.adopted,
        }));
    }
    for held in facts.claims.iter().filter(|c| c.machine == facts.machine) {
        if started.iter().any(|entry| under(entry, held)) {
            continue;
        }
        let (entry, phase) = match state.listed(&held.artifact, facts.machine) {
            Some(listed) => listed,
            None => {
                let Some(phase) = phase(held) else { continue };
                // Named by the claim, so two writers of one start write one entry.
                let id = format!("{}/{}/{}", facts.machine, held.claim.id, held.claim.epoch);
                // An ended entry is never reopened.
                let id = match state.knows(&id) && !started.iter().any(|e| e.entry == id) {
                    true => format!("{id}/{step}"),
                    false => id,
                };
                (id, phase)
            }
        };
        bodies.push(Body::Report(Report {
            step,
            entry,
            phase,
            machine: facts.machine.to_owned(),
            status: Reported::Running,
            reason: None,
            waiting: None,
            run: None,
            claim: Some(held.claim.clone()),
            adopted: facts.adopted,
        }));
    }
    bodies
}
