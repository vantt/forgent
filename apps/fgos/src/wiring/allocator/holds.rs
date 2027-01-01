//! The owner's holds on this machine: the `supervisor hold` and `release-hold` verbs, the check every start makes
//! immediately before it opens a new entry, and the daily recall of a hold with no end. What a hold covers is the
//! core's own rule (`allocator::holds` of supervision); here the facts it judges an address from are read.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fgos_supervision::allocator::holds::{on_item, on_machine, recall_instant};
use fgos_supervision::allocator::ports::{Ledger, PortError};
use fgos_supervision::allocator::snapshot::Item;
use fgos_supervision::ledger::{
    Body, Filters, Hold, HoldClosed, HoldLevel, HoldOpened, HoldScope, State,
};
use fgos_supervision::pull_notice::Notice;
use fgos_supervision::pull_order;
use fgos_work_item::model::view::View;
use serde_json::{json, Value};

use super::super::{backlog_host, head_claim, supervision};
use super::items::DEFAULT_DOMAIN;
use super::ledger::AllocationLedger;
use super::relay::{self, Sent};
use super::{entries, words};

/// The refusal as `(code, detail)`.
pub type Refused = (&'static str, String);

/// The code of a start a hold refuses; the hold's id follows it.
pub const HELD: &str = "held-by-hold";

/// What `supervisor hold` or `release-hold` asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Place {
        scope: HoldScope,
        level: HoldLevel,
        until: Option<String>,
        reason: String,
        /// The name of the hold; minted when none is given. One name stands in every project a hold is written to.
        id: Option<String>,
    },
    /// `None` releases every standing hold.
    Release { id: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldCommand {
    pub change: Change,
    pub every_project: bool,
}

fn now() -> u64 {
    u64::try_from(supervision::now_secs()).unwrap_or(0)
}

/// The holds of `state` not past their end.
fn standing_of(state: &State) -> Vec<Hold> {
    state
        .view(&Filters {
            seat_epoch: state.highest_seat_epoch(),
            claims: &BTreeMap::new(),
            now: now(),
            keep_secs: 0,
        })
        .holds
}

fn open(main: &Path) -> Result<Option<AllocationLedger>, PortError> {
    let (state, _) = fgos_holder_lock::state_root();
    AllocationLedger::open(main, &state, &supervision::writer())
}

/// The standing holds of the project at `main`, none outside a repository.
pub fn standing(main: &Path) -> Result<Vec<Hold>, PortError> {
    match open(main)? {
        Some(ledger) => Ok(standing_of(&ledger.read()?)),
        None => Ok(Vec::new()),
    }
}

/// What the holds are judged from, for the project at one main checkout. Each fact is read when a judgement first
/// asks for it and kept, so one value judges any number of addresses at the cost of reading once; with no hold
/// standing nothing but the holds is read. A caller about to start something takes a [`Facts::fresh`] one.
pub struct Facts {
    main: PathBuf,
    origin: Origin,
    standing: OnceCell<Result<Vec<Hold>, PortError>>,
    named: OnceCell<Result<entries::Named, PortError>>,
    view: OnceCell<Result<View, PortError>>,
}

/// How the claims of origin are asked.
enum Origin {
    /// The refs of the one address asked, each time.
    ByAddress,
    /// Every claim in one listing, kept for all addresses.
    Listed(OnceCell<head_claim::OriginClaims>),
}

impl Facts {
    /// For a judgement something is started on.
    pub fn fresh(main: &Path) -> Self {
        Self::reading(main, Origin::ByAddress)
    }

    /// For judging many addresses of one moment.
    pub fn shared(main: &Path) -> Self {
        Self::reading(main, Origin::Listed(OnceCell::new()))
    }

    fn reading(main: &Path, origin: Origin) -> Self {
        Self {
            main: main.to_path_buf(),
            origin,
            standing: OnceCell::new(),
            named: OnceCell::new(),
            view: OnceCell::new(),
        }
    }

    /// The first of `holds` that covers the phase a claim of `address` by `holder` stands for, on this machine.
    fn covering(
        &self,
        holds: &[Hold],
        address: &str,
        holder: &str,
    ) -> Result<Option<Hold>, PortError> {
        let machine = supervision::machine_id().map_err(|e| PortError {
            port: "rooms",
            detail: e,
        })?;
        if let Some(hold) = on_machine(holds, now(), &machine) {
            return Ok(Some(hold.clone()));
        }
        if holds
            .iter()
            .all(|h| matches!(h.scope, HoldScope::Machine(_)))
        {
            return Ok(None);
        }
        let named = self
            .named
            .get_or_init(|| {
                entries::Named::read(&self.main).map_err(|detail| PortError {
                    port: "items",
                    detail,
                })
            })
            .as_ref()
            .map_err(Clone::clone)?;
        let (phase, rows) = named.phase_of_claim(&self.main, address, holder)?;
        let mut items = rows.into_iter().map(|(id, domain, goal)| Item {
            id,
            domain,
            goal,
            value_class: 0,
            triaged: true,
            approved: true,
            blocked_by: Vec::new(),
            pin: None,
            pin_on: None,
            hint: None,
            claims: Vec::new(),
        });
        Ok(items.find_map(|item| on_item(holds, now(), &item, &phase).cloned()))
    }

    /// The standing hold that bars a new entry on `address`; none when no hold covers it, or when its claim already
    /// stands: a hold stops new entries only, so what restarts, rotates or wakes a head of a claimed phase goes on.
    fn bars(&self, address: &str, holder: &str) -> Result<Option<Hold>, PortError> {
        let holds = self
            .standing
            .get_or_init(|| standing(&self.main))
            .as_ref()
            .map_err(Clone::clone)?;
        if holds.is_empty() {
            return Ok(None);
        }
        let Some(hold) = self.covering(holds, address, holder)? else {
            return Ok(None);
        };
        let claimed = self
            .view
            .get_or_init(|| {
                backlog_host::view(&self.main, "hold-check").map_err(|e| PortError {
                    port: "items",
                    detail: e.code,
                })
            })
            .as_ref()
            .map_err(Clone::clone)?
            .claim_of(address)
            .is_some()
            // Origin may hold a claim the record does not: a write was cut off between the two.
            || self.claimed_at_origin(address);
        Ok((!claimed).then_some(hold))
    }

    fn claimed_at_origin(&self, address: &str) -> bool {
        match &self.origin {
            Origin::ByAddress => head_claim::claimed_at_origin(&self.main, address),
            Origin::Listed(claims) => claims
                .get_or_init(|| head_claim::claims_at_origin(&self.main))
                .holds(address),
        }
    }

    /// Why a machine must not open a new entry on `address`, by these facts.
    pub fn start_refusal(&self, address: &str, holder: &str) -> Option<String> {
        match self.bars(address, holder) {
            Ok(hold) => hold.as_ref().map(refusal),
            Err(why) => Some(format!("held-holds-unreadable: {why}")),
        }
    }
}

/// The first of `holds` that covers the phase a claim of `address` by `holder` stands for, on this machine.
pub fn covering(
    main: &Path,
    holds: &[Hold],
    address: &str,
    holder: &str,
) -> Result<Option<Hold>, PortError> {
    Facts::fresh(main).covering(holds, address, holder)
}

/// The refusal text of a start the hold `hold` bars.
pub fn refusal(hold: &Hold) -> String {
    format!("{HELD}:{}", hold.hold)
}

/// Whether a start by hand passes a hold: a person at a shell, or the secretary carrying the owner's order.
pub fn may_pass(persona: &str, is_agent: bool) -> bool {
    !is_agent || persona == "secretary"
}

/// What a start by hand of `address` is told: `Ok(None)` when nothing bars it, the hold's words when its caller may
/// pass, `Err` with the refusal text for any other agent. Holds that cannot be read bar any other agent too.
pub fn by_hand(
    root: &Path,
    address: &str,
    holder: &str,
    persona: &str,
    is_agent: bool,
) -> Result<Option<String>, String> {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    match Facts::fresh(&main).bars(address, holder) {
        Ok(None) => Ok(None),
        Ok(Some(hold)) if may_pass(persona, is_agent) => Ok(Some(words::hold(&hold))),
        Ok(Some(hold)) => Err(refusal(&hold)),
        Err(why) if may_pass(persona, is_agent) => {
            Ok(Some(format!("The holds could not be read: {why}")))
        }
        Err(why) => Err(format!("held-holds-unreadable: {why}")),
    }
}

/// Why a machine must not open a new entry on `address` now: read immediately before it does.
pub fn machine_start(main: &Path, address: &str, holder: &str) -> Option<String> {
    Facts::fresh(main).start_refusal(address, holder)
}

// ---- the daily recall -----------------------------------------------------------------------------

/// The holds with no end, each with the instant its recall is due.
pub fn recalls(main: &Path) -> Result<Vec<(String, u64)>, String> {
    let holds = standing(main).map_err(|e| e.to_string())?;
    Ok(holds
        .iter()
        .filter_map(|hold| Some((hold.hold.clone(), recall_instant(hold, now())?)))
        .collect())
}

/// The owner notice of the recall of hold `id`, one per `due` event; `None` once it is released.
pub fn recall_notice(main: &Path, id: &str, due: &str) -> Result<Option<Notice>, String> {
    let holds = standing(main).map_err(|e| e.to_string())?;
    Ok(holds.iter().find(|h| h.hold == id).map(|hold| Notice {
        subject: format!("work:hold-{id}#allocator-hold"),
        reason: words::hold(hold),
        key: due.to_owned(),
    }))
}

// ---- the verbs ------------------------------------------------------------------------------------

/// The scope as it is recorded; refuses one that names nothing this project knows.
fn known(main: &Path, scope: &HoldScope) -> Result<HoldScope, Refused> {
    let unknown = |what: &str, name: &str| {
        Err((
            "hold-name-unknown",
            format!("this project knows no {what} {name}"),
        ))
    };
    let view = || -> Result<View, Refused> {
        backlog_host::view(main, "hold-names").map_err(|e| ("hold-ledger-unreadable", e.code))
    };
    match scope {
        HoldScope::All | HoldScope::NeedsPerson => {}
        HoldScope::Item(id) => {
            if !view()?.items.get(id).is_some_and(pull_order::is_open) {
                return unknown("open item", id);
            }
        }
        HoldScope::Goal(goal) => {
            let view = view()?;
            let named = view.items.get(goal).is_some_and(|i| i.goal_rank.is_some())
                || view.items.values().any(|i| i.goal.as_ref() == Some(goal));
            if !named {
                return unknown("goal", goal);
            }
        }
        HoldScope::Domain(domain) => {
            let named = domain == DEFAULT_DOMAIN
                || view()?.items.values().any(|i| i.domain == *domain)
                || supervision::domain_routes(main, domain).is_ok();
            if !named {
                return unknown("domain", domain);
            }
        }
        HoldScope::Workflow(workflow) => {
            let payload = crate::active_payload_root().unwrap_or_else(|_| main.to_path_buf());
            let catalog = fgos_workflow::definition::workflow_catalog(Some(main), &payload, None)
                .map_err(|e| ("hold-ledger-unreadable", e.message))?;
            if !catalog.iter().any(|entry| entry.id == *workflow) {
                return unknown("workflow", workflow);
            }
        }
        HoldScope::Machine(word) => {
            if supervision::machine_id().is_ok_and(|me| me == *word) {
                return Ok(scope.clone());
            }
            let (state, _) = fgos_holder_lock::state_root();
            return backlog_host::resolve_machine(main, &state, word)
                .map(HoldScope::Machine)
                .map_err(|why| ("hold-name-unknown", why));
        }
    }
    Ok(scope.clone())
}

/// The flags that place the same hold in another project.
fn flags_of(scope: &HoldScope, level: HoldLevel, until: Option<&str>, reason: &str) -> Vec<String> {
    let (flag, value) = match scope {
        HoldScope::All => ("--all", None),
        HoldScope::NeedsPerson => ("--needs-person", None),
        HoldScope::Domain(v) => ("--domain", Some(v)),
        HoldScope::Workflow(v) => ("--workflow", Some(v)),
        HoldScope::Goal(v) => ("--goal", Some(v)),
        HoldScope::Item(v) => ("--item", Some(v)),
        HoldScope::Machine(v) => ("--machine", Some(v)),
    };
    let mut flags = vec![flag.to_owned()];
    flags.extend(value.cloned());
    let level = match level {
        HoldLevel::NoNew => "no-new",
        HoldLevel::Pause => "pause",
    };
    flags.extend(["--level", level, "--reason", reason].map(str::to_owned));
    if let Some(until) = until {
        flags.extend(["--until".to_owned(), until.to_owned()]);
    }
    flags
}

fn elsewhere(main: &Path, sent: Sent, flags: &[String]) -> Result<Vec<Value>, Refused> {
    let home = fgos_process::facts::account_home()
        .ok_or(("hold-ledger-unreadable", "no account home".to_owned()))?;
    let releases = fgos_holder_lock::state_root::release_root();
    Ok(
        relay::write_elsewhere(&home, &releases, main, sent, flags, relay::WRITE_TIMEOUT)
            .into_iter()
            .map(|w| {
                let mut line = json!({ "directory": w.directory, "written": w.why.is_none() });
                if let Some(why) = w.why {
                    line["why"] = json!(why);
                }
                line
            })
            .collect(),
    )
}

/// Places or releases holds in the ledger of the project at `main`, and with `--every-project` in each other one.
/// Only a person, or the secretary carrying the owner's order, may.
pub fn run(main: &Path, command: &HoldCommand) -> Result<Value, Refused> {
    let caller = super::super::portfolio::resolve_caller()
        .map_err(|e| ("hold-not-allowed", format!("{}: {}", e.code, e.detail)))?;
    if !may_pass(&caller.persona, caller.is_agent) {
        return Err((
            "hold-not-allowed",
            "a hold and its release are the owner's: a person runs them, or the secretary carrying the owner's order"
                .to_owned(),
        ));
    }
    let unreadable = |e: PortError| ("hold-ledger-unreadable", e.detail);
    let ledger = open(main).map_err(unreadable)?.ok_or((
        "hold-ledger-unreadable",
        "there is no repository to hold the ledger".to_owned(),
    ))?;
    let mut answer = match &command.change {
        Change::Place {
            scope,
            level,
            until,
            reason,
            id,
        } => {
            if let Some(until) = until {
                if fgos_identity::text::iso_utc_secs(until).is_none_or(|at| at <= now()) {
                    return Err((
                        "hold-time-invalid",
                        format!("--until takes a coming UTC instant such as 2030-01-31T06:00:00Z, not {until}"),
                    ));
                }
            }
            let scope = known(main, scope)?;
            let machine = supervision::machine_id().map_err(|e| ("hold-ledger-unreadable", e))?;
            let id = id.clone().unwrap_or_else(|| {
                let millis = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis());
                format!("h-{machine}.{millis}")
            });
            let by = match caller.persona.as_str() {
                "secretary" => format!("secretary {}", caller.handle),
                _ => format!("owner ({})", caller.handle),
            };
            let hold = Hold {
                hold: id.clone(),
                scope: scope.clone(),
                level: *level,
                reason: reason.clone(),
                until: until.clone(),
                by: Some(by),
                since: Some(fgos_identity::text::iso_utc_now()),
            };
            ledger
                .append(&mut |state: &State| {
                    vec![Body::Hold(HoldOpened {
                        step: state.next_step(),
                        hold: hold.clone(),
                    })]
                })
                .map_err(unreadable)?;
            // A hold that was released stays released: its name places nothing again until the seat forgets it.
            if !standing(main)
                .map_err(unreadable)?
                .iter()
                .any(|h| h.hold == id)
            {
                return Err((
                    "hold-name-taken",
                    format!("the name {id} stands for a hold that ended; use another"),
                ));
            }
            let mut answer = json!({ "hold": id, "said": words::hold(&hold) });
            if command.every_project {
                let mut flags = flags_of(&scope, *level, until.as_deref(), reason);
                flags.extend(["--id".to_owned(), id.clone()]);
                answer["projects"] = json!(elsewhere(main, Sent::Hold, &flags)?);
            }
            answer
        }
        Change::Release { id } => {
            let standing = standing_of(&ledger.read().map_err(unreadable)?);
            let released: Vec<String> = standing
                .iter()
                .filter(|h| id.as_ref().is_none_or(|id| h.hold == *id))
                .map(|h| h.hold.clone())
                .collect();
            // Another project may still hold what this one no longer does.
            if let Some(id) = id.as_ref().filter(|_| released.is_empty()) {
                if !command.every_project {
                    return Err(("hold-unknown", format!("no hold {id} stands here")));
                }
            }
            ledger
                .append(&mut |state: &State| {
                    released
                        .iter()
                        .map(|hold| {
                            Body::HoldEnded(HoldClosed {
                                step: state.next_step(),
                                hold: hold.clone(),
                            })
                        })
                        .collect()
                })
                .map_err(unreadable)?;
            let mut answer = json!({ "released": released });
            if command.every_project {
                let flags = [id.clone().unwrap_or_else(|| "--all".to_owned())];
                answer["projects"] = json!(elsewhere(main, Sent::Release, &flags)?);
            }
            answer
        }
    };
    answer["standing"] = json!(standing(main).map_err(unreadable)?.len());
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::may_pass;

    #[test]
    fn a_hold_is_passed_by_a_person_or_the_secretary_and_by_no_other_agent() {
        assert!(may_pass("agent", false));
        assert!(may_pass("secretary", true));
        for persona in ["agent", "lead", "planner", "shaper", "supervisor"] {
            assert!(!may_pass(persona, true), "{persona}");
        }
    }
}
