//! The board (shape: `contracts/board.v1.json`): every open item in one value order, with its phase, its machine and
//! what it waits for. A view of one snapshot and of the decisions on it, never a second store.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::holds;
use super::policy::Policies;
use super::snapshot::{Item, Machine, PersonLoad, Phase, Project, RoomKind, Snapshot, WithPerson};
use super::{decide, Decisions, Reason};
use crate::ledger::{Body, Condition, Entry, FailReason, Hold, PhaseKey, Status, Waiting};

/// The size one answer stays under, in bytes of the pretty JSON a verb prints; the rest is room for its envelope.
pub const ANSWER_BYTES: usize = 56_000;

/// Why the portfolio holds a ready plan of an item before the allocator is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanHold {
    pub artifact: String,
    pub code: String,
}

/// What the board shows beside the snapshot and its decisions.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    pub titles: BTreeMap<String, String>,
    /// By item.
    pub plan_holds: BTreeMap<String, PlanHold>,
    /// What [`would_place`] answers.
    pub would: BTreeMap<PhaseKey, Would>,
    /// What the last run or this look says of a policy that did not decide.
    pub fell_back: Vec<String>,
    /// The reason word when the seat could not be read.
    pub seat_unread: Option<String>,
}

/// A placement this machine would write if it held the seat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Would {
    pub machine: String,
    pub rule: String,
}

/// The placements [`decide`] would make on `snapshot` if the machine that took it held the seat: what a clone that
/// does not hold it can be read for without a write. Empty when it holds the seat, where the ledger says it.
pub fn would_place(
    snapshot: &Snapshot,
    project: &str,
    policies: &Policies,
) -> BTreeMap<PhaseKey, Would> {
    if snapshot.seat.holder.as_deref() == Some(snapshot.machine.as_str()) {
        return BTreeMap::new();
    }
    let mut seated = snapshot.clone();
    seated.seat.holder = Some(snapshot.machine.clone());
    let bodies = decide(&seated, project, policies).bodies;
    bodies
        .into_iter()
        .filter_map(|body| {
            let (phase, machine, rule) = match body {
                Body::Assigned(a) => (a.phase, a.machine, a.decision.rule),
                Body::Directed(d) => {
                    let entry = snapshot
                        .ledger
                        .entries
                        .iter()
                        .find(|e| e.entry == d.entry)?;
                    (entry.phase.clone(), d.machine?, d.decision.rule)
                }
                _ => return None,
            };
            Some((phase, Would { machine, rule }))
        })
        .collect()
}

/// What one answer is asked to hold.
#[derive(Debug, Clone, Default)]
pub struct Page {
    pub machine: Option<String>,
    pub phase: Option<String>,
    /// The most items.
    pub limit: Option<usize>,
    /// Only the items after this one.
    pub after: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowStatus {
    Open,
    Next,
    Running,
    Paused,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WaitsFor {
    pub item: String,
    pub condition: Condition,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub order: u32,
    pub item: String,
    pub domain: String,
    pub status: RowStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifact: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Waiting>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub waits_for: Vec<WaitsFor>,
    /// The named reason, or the hold, that keeps it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_reason: Option<FailReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
    /// Where it would go, on a machine that does not hold the seat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub would: Option<Would>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PhaseLine {
    pub workflow: String,
    pub running: u32,
    pub queued: u32,
    /// The first reason, in value order, that keeps a queued one from starting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineLine {
    pub id: String,
    pub fresh: bool,
    pub age_secs: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rooms: Option<BTreeMap<RoomKind, u32>>,
    /// The age of the newest report of that machine this clone's ledger holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ledger_age_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectLine {
    pub id: String,
    pub readable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub working: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatLine {
    pub epoch: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub succeeded_at: Option<u64>,
    /// The reason word when the seat could not be read: `holder` is then unknown, not empty, and `epoch` is the
    /// ledger's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub v: u32,
    pub taken_at: u64,
    pub machine: String,
    pub seat: SeatLine,
    pub rows: Vec<Row>,
    pub phases: Vec<PhaseLine>,
    pub machines: Vec<MachineLine>,
    pub projects: Vec<ProjectLine>,
    pub holds: Vec<Hold>,
    /// Policies that did not decide: their default did.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fell_back: Vec<String>,
    pub left_out: usize,
    /// The command that answers the rows left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more: Option<String>,
}

fn started(entry: &Entry) -> bool {
    matches!(entry.status, Status::Running | Status::Paused)
}

/// How many entries of this ledger are being worked on with the person: what this project answers for itself.
pub fn working_with_person(snapshot: &Snapshot) -> u32 {
    let entries = snapshot.ledger.entries.iter().filter(|e| started(e));
    let during = entries.filter(|e| {
        snapshot
            .phases
            .iter()
            .any(|p| p.key == e.phase && p.person == Some(WithPerson::During))
    });
    snapshot.places(during.map(|e| e.claim.as_ref()))
}

/// What a reason waits on; a claim elsewhere and a missing phase wait on nothing that has a word.
fn waiting_of(reason: &Reason) -> Option<Waiting> {
    match reason {
        Reason::DependsOnOpen => Some(Waiting::Item),
        Reason::NotTriaged
        | Reason::NotApproved
        | Reason::RoundsUsedUp
        | Reason::PersonRunning
        | Reason::PersonWaiting => Some(Waiting::Person),
        Reason::PersonYielded
        | Reason::MachineQueue
        | Reason::PlannerCap
        | Reason::NoRoom
        | Reason::PinnedSilent
        | Reason::PinnedFull
        | Reason::OlderMachine => Some(Waiting::Room),
        Reason::Held(_) | Reason::ClaimedElsewhere | Reason::NoPhase => None,
    }
}

fn limiting(reason: &Reason) -> bool {
    matches!(
        reason,
        Reason::PersonRunning
            | Reason::PersonYielded
            | Reason::PersonWaiting
            | Reason::MachineQueue
            | Reason::PlannerCap
            | Reason::NoRoom
            | Reason::PinnedFull
    )
}

struct Builder<'a> {
    snapshot: &'a Snapshot,
    decisions: &'a Decisions,
    facts: &'a Facts,
}

impl Builder<'_> {
    fn blank(&self, order: u32, id: &str, item: Option<&Item>, status: RowStatus) -> Row {
        let waits_for = self.waits_for(id);
        Row {
            order,
            item: id.to_owned(),
            domain: item.map_or("unknown", |i| &i.domain).to_owned(),
            status,
            title: self.facts.titles.get(id).cloned(),
            workflow: None,
            artifact: None,
            machine: None,
            rule: None,
            pin: item.and_then(|i| i.pin.clone()),
            hint: item.and_then(|i| i.hint.clone()),
            waiting: (!waits_for.is_empty()).then_some(Waiting::Item),
            waits_for,
            held_by: None,
            fail_reason: None,
            since: None,
            would: None,
        }
    }

    fn waits_for(&self, item: &str) -> Vec<WaitsFor> {
        let met = &self.snapshot.conditions.met_waits;
        self.snapshot
            .ledger
            .waits
            .iter()
            .filter(|w| w.item == item && !met.contains(&w.wait))
            .map(|w| WaitsFor {
                item: w.on.clone(),
                condition: w.condition,
            })
            .collect()
    }

    /// Whether the item waits behind another at a heavy step.
    fn queued_at_heavy_step(&self, item: &str) -> bool {
        self.snapshot
            .conditions
            .heavy_queues
            .iter()
            .any(|q| q.items.iter().skip(1).any(|i| i == item))
    }

    fn of_entry(&self, order: u32, item: Option<&Item>, entry: &Entry) -> Row {
        let status = match entry.status {
            Status::Next => RowStatus::Next,
            Status::Running => RowStatus::Running,
            Status::Paused => RowStatus::Paused,
            Status::Done | Status::Failed => RowStatus::Failed,
        };
        let mut row = self.blank(order, &entry.phase.item, item, status);
        row.workflow = Some(entry.phase.workflow.clone());
        row.artifact = Some(entry.phase.artifact.clone());
        row.machine = Some(entry.machine.clone());
        row.rule = entry.decision.as_ref().map(|d| d.rule.clone());
        row.fail_reason = entry.reason;
        row.since = Some(entry.at);
        row.would = self.facts.would.get(&entry.phase).cloned();
        if let Some(waiting) = entry.waiting {
            row.waiting = Some(waiting);
        }
        if started(entry) && self.queued_at_heavy_step(&entry.phase.item) {
            row.waiting = Some(Waiting::HeavyStep);
        }
        // The owner's hold: it says why running work is, or is about to be, stopped, and why a listed item's entry
        // was taken back.
        if started(entry) {
            if let Some(hold) = holds::pausing(self.snapshot, entry) {
                row.held_by = Some(hold.hold.clone());
            }
        } else if row.status == RowStatus::Failed {
            let held = self.decisions.held.iter();
            row.held_by =
                held.filter(|h| h.item == entry.phase.item)
                    .find_map(|h| match &h.reason {
                        Reason::Held(hold) => Some(hold.clone()),
                        _ => None,
                    });
        }
        row
    }

    /// The row of an item nothing of which is listed, running or paused.
    fn of_item(&self, order: u32, item: &Item) -> Row {
        let mut row = self.blank(order, &item.id, Some(item), RowStatus::Open);
        let would = self.facts.would.iter().find(|(k, _)| k.item == item.id);
        if let Some((key, would)) = would {
            if !self.facts.plan_holds.contains_key(&item.id) {
                row.workflow = Some(key.workflow.clone());
                row.artifact = Some(key.artifact.clone());
                row.would = Some(would.clone());
                return row;
            }
        }
        let held = self.decisions.held.iter().find(|h| h.item == item.id);
        let phase = held.and_then(|h| h.phase.as_ref()).or_else(|| {
            let rows = self.snapshot.phases.iter();
            rows.map(|p: &Phase| &p.key).find(|k| k.item == item.id)
        });
        if let Some(key) = phase {
            row.workflow = Some(key.workflow.clone());
            row.artifact = Some(key.artifact.clone());
        }
        if let Some(plan) = self.facts.plan_holds.get(&item.id) {
            row.artifact = Some(plan.artifact.clone());
            row.held_by = Some(plan.code.clone());
            return row;
        }
        let Some(held) = held else {
            return row;
        };
        row.held_by = Some(match &held.reason {
            Reason::Held(hold) => hold.clone(),
            reason => reason.code().to_owned(),
        });
        row.waiting = match &held.reason {
            Reason::Held(hold) => {
                let holds = &self.snapshot.ledger.holds;
                let until = holds.iter().any(|h| h.hold == *hold && h.until.is_some());
                until.then_some(Waiting::Time)
            }
            reason => waiting_of(reason),
        }
        .or(row.waiting);
        row
    }

    /// The rows in value order, those of one item together: what is listed, running or paused; else its failure;
    /// else one row saying why it is open. An entry of an item no longer open follows the open ones.
    fn rows(&self) -> Vec<Row> {
        let entries = &self.snapshot.ledger.entries;
        let of = |id: &str| -> Vec<&Entry> {
            let mine = || entries.iter().filter(|e| e.phase.item == id);
            let live: Vec<&Entry> = mine()
                .filter(|e| matches!(e.status, Status::Next) || started(e))
                .collect();
            if !live.is_empty() {
                return live;
            }
            mine()
                .filter(|e| e.status == Status::Failed)
                .max_by_key(|e| e.at)
                .into_iter()
                .collect()
        };
        let mut rows = Vec::new();
        let mut order = 0;
        for item in &self.snapshot.items {
            order += 1;
            let found = of(&item.id);
            if found.is_empty() {
                rows.push(self.of_item(order, item));
            }
            rows.extend(
                found
                    .into_iter()
                    .map(|e| self.of_entry(order, Some(item), e)),
            );
        }
        let open: BTreeSet<&str> = self.snapshot.items.iter().map(|i| i.id.as_str()).collect();
        let closed: BTreeSet<&str> = entries
            .iter()
            .filter(|e| !open.contains(e.phase.item.as_str()) && started(e))
            .map(|e| e.phase.item.as_str())
            .collect();
        for id in closed {
            order += 1;
            rows.extend(of(id).into_iter().map(|e| self.of_entry(order, None, e)));
        }
        rows
    }

    fn phase_lines(&self, rows: &[Row]) -> Vec<PhaseLine> {
        let mut lines: BTreeMap<&str, PhaseLine> = BTreeMap::new();
        for row in rows {
            let Some(workflow) = row.workflow.as_deref() else {
                continue;
            };
            let line = lines.entry(workflow).or_insert_with(|| PhaseLine {
                workflow: workflow.to_owned(),
                running: 0,
                queued: 0,
                limit: None,
            });
            match row.status {
                RowStatus::Running => line.running += 1,
                RowStatus::Next | RowStatus::Open | RowStatus::Paused => line.queued += 1,
                RowStatus::Failed => {}
            }
            if line.limit.is_none() && row.status == RowStatus::Open {
                line.limit = self
                    .decisions
                    .held
                    .iter()
                    .find(|h| h.item == row.item && limiting(&h.reason))
                    .map(|h| h.reason.code().to_owned());
            }
        }
        lines.into_values().collect()
    }

    fn machine_line(&self, machine: &Machine) -> MachineLine {
        let reported = self
            .snapshot
            .ledger
            .entries
            .iter()
            .filter(|e| e.machine == machine.id && e.status != Status::Next)
            .map(|e| e.at)
            .max();
        MachineLine {
            id: machine.id.clone(),
            fresh: machine.fresh,
            age_secs: machine.age_secs,
            name: machine.name.clone(),
            rooms: machine.rooms.clone(),
            ledger_age_secs: reported
                .filter(|_| machine.id != self.snapshot.machine)
                .map(|at| self.snapshot.taken_at.saturating_sub(at)),
        }
    }
}

fn project_line(project: &Project) -> ProjectLine {
    let load: Option<PersonLoad> = project.load;
    ProjectLine {
        id: project.id.clone(),
        readable: load.is_some(),
        working: load.map(|l| l.working),
        waiting: load.map(|l| l.waiting),
    }
}

/// The board of `snapshot` under `decisions`, as `page` asks for it. `here` is this project's id: its working count
/// is the ledger's own.
pub fn board(
    snapshot: &Snapshot,
    decisions: &Decisions,
    facts: &Facts,
    here: &str,
    page: &Page,
) -> Board {
    let builder = Builder {
        snapshot,
        decisions,
        facts,
    };
    let all = builder.rows();
    let phases = builder.phase_lines(&all);
    let mut rows: Vec<Row> = match &page.after {
        Some(after) => {
            let last = all.iter().rposition(|r| r.item == *after);
            all.into_iter().skip(last.map_or(0, |at| at + 1)).collect()
        }
        None => all,
    };
    rows.retain(|r| {
        page.machine
            .as_ref()
            .is_none_or(|m| r.machine.as_ref() == Some(m))
            && page
                .phase
                .as_ref()
                .is_none_or(|w| r.workflow.as_ref() == Some(w))
    });
    let mut board = Board {
        v: 1,
        taken_at: snapshot.taken_at,
        machine: snapshot.machine.clone(),
        seat: SeatLine {
            epoch: snapshot.seat.epoch,
            holder: snapshot.seat.holder.clone(),
            succeeded_at: snapshot.seat.succeeded_at,
            unread: facts.seat_unread.clone(),
        },
        rows: Vec::new(),
        phases,
        machines: snapshot
            .machines
            .iter()
            .map(|m| builder.machine_line(m))
            .collect(),
        projects: snapshot
            .projects
            .iter()
            .map(|p| {
                let mut line = project_line(p);
                if p.id == here {
                    line.working = line.working.map(|w| w.max(working_with_person(snapshot)));
                }
                line
            })
            .collect(),
        holds: snapshot.ledger.holds.clone(),
        fell_back: facts.fell_back.clone(),
        left_out: 0,
        more: None,
    };
    cut(&mut board, rows, page);
    board
}

/// The printed size of `value` where it stands in an answer, three levels in.
fn size(value: &impl Serialize) -> usize {
    serde_json::to_string_pretty(value).map_or(0, |text| {
        let lines = text.lines().count();
        text.len() + lines * 6 + 2
    })
}

/// Puts into `board` the rows of whole items, in order, while the page's limit and the size allow.
fn cut(board: &mut Board, rows: Vec<Row>, page: &Page) {
    let total = rows.len();
    let mut used = size(board);
    let mut items = 0;
    let mut rest = rows.into_iter().peekable();
    while let Some(first) = rest.next() {
        let mut group = vec![first];
        while let Some(row) = rest.next_if(|r| r.item == group[0].item) {
            group.push(row);
        }
        used += group.iter().map(size).sum::<usize>();
        items += 1;
        // The first item is always answered, so a page can always be turned.
        let too_big = used > ANSWER_BYTES && !board.rows.is_empty();
        if too_big || page.limit.is_some_and(|limit| items > limit) {
            break;
        }
        board.rows.append(&mut group);
    }
    board.left_out = total - board.rows.len();
    if board.left_out > 0 {
        let mut more = "fgos supervisor board".to_owned();
        for (flag, value) in [("--machine", &page.machine), ("--phase", &page.phase)] {
            if let Some(value) = value {
                more.push_str(&format!(" {flag} {value}"));
            }
        }
        let last = board.rows.last().map(|r| r.item.as_str());
        if let Some(last) = last.or(page.after.as_deref()) {
            more.push_str(&format!(" --after {last}"));
        }
        more.push_str(" --json");
        board.more = Some(more);
    }
}
