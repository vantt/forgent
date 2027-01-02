//! Pause, resume and the waits, on this machine: what holds a running head back, the steps a direction asks of it
//! (the table is `allocator::pause` of supervision; the stop and start doors are the ones heads already have) and
//! the `supervisor wait` verb.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fgos_supervision::allocator::pause::{next, Head, Step};
use fgos_supervision::allocator::ports::{Conditions, Ledger, PortError};
use fgos_supervision::allocator::waits::waiting_on_purpose;
use fgos_supervision::ledger::{
    Action, Body, Condition, Entry, Filters, Hold, HoldLevel, Report, Reported, State, Status,
    Wait, WaitClosed, WaitOpened, Waiting,
};
use fgos_work_item::model::view::same_artifact;

use super::super::{backlog_host, supervision};
use super::ledger::AllocationLedger;
use super::{entries, holds, items, words, Adapters};

fn failed(port: &'static str, detail: impl ToString) -> PortError {
    PortError {
        port,
        detail: detail.to_string(),
    }
}

/// The ledger of the project at `main`, read: its open entries under the record's claims, its open waits, and the
/// role that holds each entry's claim.
pub struct Open {
    pub ledger: AllocationLedger,
    pub entries: Vec<Entry>,
    pub waits: Vec<Wait>,
    pub holds: Vec<Hold>,
    holders: BTreeMap<String, String>,
    /// Each item of the record with the open items it depends on or waits for.
    blocked: BTreeMap<String, Vec<String>>,
}

impl Open {
    /// `None` outside a repository, and where nothing was ever started.
    pub fn read(main: &Path, writer: &str) -> Result<Option<Open>, PortError> {
        let (state, _) = fgos_holder_lock::state_root();
        let Some(ledger) = AllocationLedger::open(main, &state, writer)? else {
            return Ok(None);
        };
        let recorded = ledger.read()?;
        let started = recorded.started();
        if started.is_empty() {
            return Ok(None);
        }
        let view =
            backlog_host::view(main, "allocation-entries").map_err(|e| failed("items", e.code))?;
        let (claims, holders) = entries::claims(&view);
        let mut present = BTreeMap::new();
        let mut roles = BTreeMap::new();
        for entry in &started {
            let artifact = &entry.phase.artifact;
            if let Some(at) = claims
                .iter()
                .position(|c| same_artifact(&c.artifact, artifact))
            {
                present.insert(artifact.clone(), claims[at].claim.clone());
                roles.insert(artifact.clone(), holders[at].clone());
            }
        }
        let read = recorded.view(&Filters {
            seat_epoch: recorded.highest_seat_epoch(),
            claims: &present,
            now: u64::try_from(supervision::now_secs()).unwrap_or(0),
            keep_secs: 0,
        });
        Ok(Some(Open {
            ledger,
            entries: read.entries,
            waits: read.waits,
            holds: read.holds,
            holders: roles,
            blocked: view
                .items
                .values()
                .map(|row| (row.id.clone(), items::blocked_by(&view, row)))
                .collect(),
        }))
    }

    pub fn role(&self, entry: &Entry) -> Option<&str> {
        self.holders.get(&entry.phase.artifact).map(String::as_str)
    }

    /// The items `item` waits for, as a mail names them; empty when the record names none.
    fn awaited_by(&self, item: &str) -> String {
        let waits = self.waits.iter().filter(|w| w.item == item);
        let named: BTreeSet<&str> = waits
            .map(|w| w.on.as_str())
            .chain(
                self.blocked
                    .get(item)
                    .into_iter()
                    .flatten()
                    .map(String::as_str),
            )
            .collect();
        match named.is_empty() {
            true => String::new(),
            false => format!(" ({})", Vec::from_iter(named).join(", ")),
        }
    }
}

/// An entry of this machine that is paused, or carries a pause or a resume.
#[derive(Debug, Clone)]
pub struct Halted {
    pub entry: Entry,
    pub action: Action,
    /// The head that holds the entry's claim.
    pub role: Option<String>,
}

impl Halted {
    /// Whether the head waits: it is paused, or told to pause.
    pub fn waits(&self) -> bool {
        self.entry.status == Status::Paused || self.action == Action::Pause
    }

    pub fn plan(&self) -> Option<&str> {
        self.entry.phase.artifact.strip_prefix("plan:")
    }
}

fn halted_of(open: &Open, machine: &str) -> Vec<Halted> {
    open.entries
        .iter()
        .filter(|e| e.machine == machine && matches!(e.status, Status::Running | Status::Paused))
        .filter_map(|e| {
            let action = e.directed.as_ref().map(|d| d.action)?;
            Some(Halted {
                entry: e.clone(),
                action,
                role: open.role(e).map(str::to_owned),
            })
        })
        .collect()
}

/// The entries of this machine that a direction of the seat stands on.
pub fn halted(main: &Path) -> Result<Vec<Halted>, PortError> {
    let Ok(machine) = supervision::machine_id() else {
        return Ok(Vec::new());
    };
    Ok(Open::read(main, &supervision::writer())?
        .map(|open| halted_of(&open, &machine))
        .unwrap_or_default())
}

/// The roles of this machine that stopped on purpose, which no rule that tends idle heads disturbs: every head that
/// is paused or told to pause, and every lead whose item has an open wait. Not a lead one of whose waits never ends
/// by itself (on a failed item, or in a circle); when the waits cannot be judged, every lead on an open wait counts.
/// `Err` when the ledger cannot be read: then nobody can tell.
pub fn stopped_on_purpose(main: &Path) -> Result<BTreeSet<String>, PortError> {
    let Ok(machine) = supervision::machine_id() else {
        return Ok(BTreeSet::new());
    };
    let Some(open) = Open::read(main, &supervision::writer())? else {
        return Ok(BTreeSet::new());
    };
    let mut stopped: BTreeSet<String> = halted_of(&open, &machine)
        .into_iter()
        .filter(Halted::waits)
        .filter_map(|halted| halted.role)
        .collect();
    let waiting: Vec<(&str, &str)> = open
        .entries
        .iter()
        .filter(|e| e.machine == machine && matches!(e.status, Status::Running | Status::Paused))
        .filter(|e| open.waits.iter().any(|w| w.item == e.phase.item))
        .filter_map(|e| Some((e.phase.item.as_str(), open.role(e)?)))
        .filter(|(_, role)| supervision::is_lead_role(role))
        .collect();
    if waiting.is_empty() {
        return Ok(stopped);
    }
    let phases = open.entries.iter().map(|e| e.phase.clone()).collect();
    // Only looks: an origin that does not answer must not read as an unreadable ledger.
    let judged = Adapters::viewing(main, phases, false)
        .and_then(|adapters| adapters.judge(&open.waits))
        .ok();
    let on_waits = waiting_on_purpose(
        &waiting,
        &open.entries,
        &open.waits,
        judged.as_ref(),
        &open.blocked,
    );
    stopped.extend(on_waits.into_iter().map(str::to_owned));
    Ok(stopped)
}

// ---- the steps ----------------------------------------------------------------------------------

/// The heads this machine mailed to stop, by entry: so a direction is mailed once.
const ASKED: &str = ".fgos/runtime/keeper/pause-asked.json";

/// Where a head reads how to pause; a mail states the facts and leaves the procedure to the skill.
const PAUSING: &str =
    "How to pause: skill fgos-leading, \"Waiting on other work, and being told to pause\".";

fn asked(main: &Path) -> BTreeSet<String> {
    std::fs::read(main.join(ASKED))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// What the host does for one step; a failure says why and ends the entry's steps for this run.
pub trait Hands {
    fn head(&self, role: &str) -> Head;
    fn mail(&self, role: &str, text: &str) -> Result<(), String>;
    fn sleep(&self, halted: &Halted, role: &str) -> Result<(), String>;
    /// `Ok(false)`: no slot is free for it now.
    fn wake(&self, halted: &Halted, role: &str) -> Result<bool, String>;
}

fn report(
    ledger: &AllocationLedger,
    entry: &Entry,
    status: Reported,
    waiting: Waiting,
) -> Result<(), PortError> {
    ledger
        .append(&mut |state: &State| {
            vec![Body::Report(Report {
                step: state.next_step(),
                entry: entry.entry.clone(),
                phase: entry.phase.clone(),
                machine: entry.machine.clone(),
                status,
                reason: None,
                waiting: (status == Reported::Paused).then_some(waiting),
                run: entry.run.clone(),
                claim: entry.claim.clone(),
                adopted: entry.adopted,
            })]
        })
        .map(drop)
}

/// Carries out the pauses and resumes that stand on this machine, and says whether a slot was given up. A step that
/// fails is tried again by the next run; `raise` is told of it.
pub fn tend(main: &Path, hands: &dyn Hands, raise: &dyn Fn(&str, &str)) -> Result<bool, PortError> {
    let mut freed = false;
    let machine = supervision::machine_id().map_err(|e| failed("seat", e))?;
    let Some(open) = Open::read(main, &supervision::writer())? else {
        return Ok(false);
    };
    let before = asked(main);
    let mut mailed = before.clone();
    for halted in halted_of(&open, &machine) {
        // A run with no head has no session to stop.
        let Some(role) = halted.role.as_deref().filter(|r| r.starts_with("head:")) else {
            continue;
        };
        let id = &halted.entry.entry;
        let phase = &halted.entry.phase;
        // Why the head is told to stop: the owner's hold that covers it, else an item it waits for.
        let held = match halted.action {
            Action::Pause => {
                holds::covering(main, &open.holds, &halted.entry.phase.artifact, role)?
                    .filter(|hold| hold.level == HoldLevel::Pause)
            }
            _ => None,
        };
        let waiting = match &held {
            Some(hold) if hold.until.is_some() => Waiting::Time,
            Some(_) => Waiting::Person,
            None => Waiting::Item,
        };
        let stop = match &held {
            Some(hold) => format!(
                "allocator: the owner's hold stops {}. {} You are woken when the hold is released. {PAUSING}",
                phase.item,
                words::hold(hold)
            ),
            None => format!(
                "allocator: {} must pause: it gives up its room to an item it waits for{}. You are woken when the wait ends. {PAUSING}",
                phase.item,
                open.awaited_by(&phase.item)
            ),
        };
        let steps = next(
            halted.entry.status,
            halted.action,
            hands.head(role),
            mailed.contains(id),
        );
        for step in steps {
            let done = match step {
                Step::AskToStop => hands.mail(role, &stop).map(|()| mailed.insert(id.clone())),
                Step::GoOn => hands
                    .mail(
                        role,
                        &format!("allocator: {} no longer has to stop. Go on.", phase.item),
                    )
                    .map(|()| mailed.remove(id)),
                Step::Sleep => hands.sleep(&halted, role).map(|()| true),
                Step::Wake => match hands.wake(&halted, role) {
                    Ok(true) => Ok(true),
                    Ok(false) => break,
                    Err(why) => Err(why),
                },
                Step::SayPaused => report(&open.ledger, &halted.entry, Reported::Paused, waiting)
                    .map(|()| {
                        freed = true;
                        true
                    })
                    .map_err(|e| e.detail),
                Step::SayRunning => report(&open.ledger, &halted.entry, Reported::Running, waiting)
                    .map(|()| mailed.remove(id))
                    .map_err(|e| e.detail),
            };
            if let Err(why) = done {
                raise(&phase.artifact, &why);
                break;
            }
        }
    }
    if mailed != before {
        let path: PathBuf = main.join(ASKED);
        let dir = path.parent().ok_or_else(|| failed("conditions", ASKED))?;
        std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::write(&path, serde_json::to_vec(&mailed)?))
            .map_err(|e| failed("conditions", e))?;
    }
    Ok(freed)
}

/// Closes each open wait of an entry this machine holds whose condition is met. Closing twice is harmless.
pub fn close_met_waits(main: &Path, machine: &str) -> Result<(), PortError> {
    let Some(open) = Open::read(main, &supervision::writer())? else {
        return Ok(());
    };
    let mine: Vec<Wait> = open
        .waits
        .iter()
        .filter(|w| {
            open.entries.iter().any(|e| {
                e.phase.item == w.item
                    && e.machine == machine
                    && matches!(e.status, Status::Running | Status::Paused)
            })
        })
        .cloned()
        .collect();
    if mine.is_empty() {
        return Ok(());
    }
    let phases = open.entries.iter().map(|e| e.phase.clone()).collect();
    let met = Adapters::new(main, phases)?.judge(&mine)?.met_waits;
    if met.is_empty() {
        return Ok(());
    }
    open.ledger
        .append(&mut |state: &State| close(state, met.iter()))
        .map(drop)
}

fn close<'a>(state: &State, waits: impl Iterator<Item = &'a String>) -> Vec<Body> {
    waits
        .map(|wait| {
            Body::WaitEnded(WaitClosed {
                step: state.next_step(),
                wait: wait.clone(),
            })
        })
        .collect()
}

// ---- `supervisor wait` ----------------------------------------------------------------------------

/// `fgos supervisor wait <item> --for <item> --until main|released`, or `--end`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitCommand {
    pub item: String,
    /// The awaited item; with `end`, only the waits for it.
    pub on: Option<String>,
    /// `None` ends waits.
    pub until: Option<Condition>,
}

/// Who asks: a head writes a wait only for the item its own role is bound to; the supervisor, the secretary and a
/// person at a shell write any.
pub struct Caller {
    pub role: Option<String>,
    pub persona: Option<String>,
}

impl Caller {
    fn any_item(&self) -> bool {
        self.role.is_none()
            || matches!(
                self.persona.as_deref(),
                Some("supervisor") | Some("secretary")
            )
    }
}

/// The refusal as `(code, detail)`.
pub type Refused = (&'static str, String);

/// Opens or ends waits in the ledger. A circle of waits is accepted: the allocator raises it.
pub fn wait(
    main: &Path,
    caller: &Caller,
    command: &WaitCommand,
) -> Result<serde_json::Value, Refused> {
    let unreadable = |e: PortError| ("wait-ledger-unreadable", e.detail);
    let machine = supervision::machine_id().map_err(|e| ("wait-ledger-unreadable", e))?;
    let item = command.item.as_str();
    let open = Open::read(main, &supervision::writer()).map_err(unreadable)?;
    let entry = open.as_ref().and_then(|open| {
        open.entries
            .iter()
            .find(|e| e.phase.item == item && matches!(e.status, Status::Running | Status::Paused))
    });
    if !caller.any_item() {
        let own = open.as_ref().zip(entry).is_some_and(|(open, _)| {
            open.entries
                .iter()
                .any(|e| e.phase.item == item && open.role(e) == caller.role.as_deref())
        });
        if !own {
            return Err((
                "wait-item-not-own",
                format!(
                    "{item} is not the item {} is bound to",
                    caller.role.as_deref().unwrap_or_default()
                ),
            ));
        }
    }
    let (Some(open), Some(_)) = (&open, entry) else {
        return Err((
            "wait-item-has-no-entry",
            format!("{item} runs nowhere: nothing of it can wait"),
        ));
    };
    let of_item = open.waits.iter().filter(|w| w.item == item);
    let Some(condition) = command.until else {
        let ended: Vec<String> = of_item
            .filter(|w| command.on.as_ref().is_none_or(|on| *on == w.on))
            .map(|w| w.wait.clone())
            .collect();
        if !ended.is_empty() {
            open.ledger
                .append(&mut |state: &State| close(state, ended.iter()))
                .map_err(unreadable)?;
        }
        return Ok(serde_json::json!({"item": item, "ended": ended}));
    };
    let on = command.on.clone().unwrap_or_default();
    if let Some(known) = of_item
        .clone()
        .find(|w| w.on == on && w.condition == condition)
    {
        return Ok(serde_json::json!({"item": item, "wait": known.wait, "opened": false}));
    }
    let view = backlog_host::view(main, "allocation-wait")
        .map_err(|e| ("wait-ledger-unreadable", e.code))?;
    if !view.items.contains_key(&on) {
        return Err(("wait-item-unknown", format!("no item {on} in the record")));
    }
    if condition == Condition::Released
        && super::conditions::Release::of(main, &fgos_holder_lock::state_root::release_root())
            .is_none()
    {
        return Err((
            "wait-release-unmeasurable",
            "no release of this project runs here, so `released` could never be seen".to_owned(),
        ));
    }
    let mut id = String::new();
    open.ledger
        .append(&mut |state: &State| {
            id = format!("{machine}.{}/{item}/{on}", state.next_step());
            vec![Body::Wait(WaitOpened {
                step: state.next_step(),
                wait: Wait {
                    wait: id.clone(),
                    item: item.to_owned(),
                    on: on.clone(),
                    condition,
                },
            })]
        })
        .map_err(unreadable)?;
    Ok(serde_json::json!({"item": item, "wait": id, "opened": true}))
}
