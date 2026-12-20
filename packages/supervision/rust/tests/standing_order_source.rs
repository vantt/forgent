//! Owning proofs of the standing-order scheduling source: which step is next, when it starts a planner, and why it
//! starts none.
use fgos_supervision::{
    keeper::{
        Action, ActorState, Caps, Decision, History, Input, Need, NeedKind, Players, Ports, Raise,
        Record, Snapshot,
    },
    portfolio::{head_name, planner_claim, read_plan, Plan, PlannerClaim, ROW_INPUT},
    sources::{collect_records, source_status_decisions, Resolver, Source},
    standing_order_source::*,
    wake::run_keeper,
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
};

const ROW_A: &str = "p-aaaaaaaaaa";
const ROW_B: &str = "p-bbbbbbbbbb";
const ROW_C: &str = "p-cccccccccc";
const DISCUSSION: &str = "ds-dddddddddd-demo";

const ORDER: &str = "# Standing owner orders\n\nNewest first.\n\n\
## 2026-12-07 10:40: the newest order\n\nWords.\n\n**Order.**\n\
1. Clear the blockages first: `p-aaaaaaaaaa` and `p-bbbbbbbbbb`.\n\
2. Then `p-cccccccccc`, in step\n   with its discussion ds-dddddddddd.\n\
3. Then one rc release and a split across the two machines.\n\n\
## 2026-12-06 07:22: an older order\n\n**Order.**\n1. Old step for `p-oooooooooo`.\n";

fn plan(dir: &str, status: &str, source: &[&str]) -> Plan {
    let sources: String = source.iter().map(|s| format!("  - {s}\n")).collect();
    read_plan(
        dir,
        &format!("---\ntitle: T\npriority: P1\nstatus: {status}\nsource:\n{sources}---\n| id | title | depends-on | footprint | wave | status |\n|---|---|---|---|---|---|\n| 1 | One | - | src/x | 1 | ready |\n"),
    )
    .unwrap()
}

struct World {
    order: &'static str,
    plans: Vec<Plan>,
    rows: BTreeMap<String, String>,
    settled: Vec<String>,
    live_planners: Vec<String>,
    lead_load: usize,
    max_leads: usize,
}
impl World {
    fn new() -> Self {
        let mut rows = BTreeMap::new();
        for id in [ROW_A, ROW_B, ROW_C] {
            rows.insert(id.to_owned(), "proposed".to_owned());
        }
        Self {
            order: ORDER,
            plans: vec![],
            rows,
            settled: vec![],
            live_planners: vec![],
            lead_load: 0,
            max_leads: 4,
        }
    }
    fn verdict(&self) -> Standing {
        self.source().verdict()
    }
    fn source(&self) -> StandingOrders<'_> {
        StandingOrders {
            order: self.order,
            plans: &self.plans,
            rows: &self.rows,
            settled: &self.settled,
            live_planners: &self.live_planners,
            lead_load: self.lead_load,
            max_leads: self.max_leads,
            project_handle: "demo",
        }
    }
}

fn start(item: &str) -> Standing {
    Standing::Start { item: item.into() }
}

#[test]
fn the_first_step_with_no_plan_starts_the_planner_of_its_first_unplanned_row() {
    let w = World::new();
    assert_eq!(w.verdict(), start(ROW_A));
    let records = w.source().records().unwrap();
    assert_eq!(records.len(), 1);
    let need = records[0].needs.as_ref().unwrap();
    assert_eq!(
        (records[0].item.as_str(), records[0].step.as_str()),
        (ROW_A, "plan")
    );
    assert_eq!(need.kind, NeedKind::Role);
    assert_eq!(
        need.reference,
        format!("head:planner-{}", head_name("demo", ROW_A))
    );
    assert_eq!(need.max_rounds, Some(1));
}

#[test]
fn a_row_named_by_a_plan_source_or_done_is_planned_and_the_next_row_starts() {
    let mut w = World::new();
    w.plans = vec![plan("261201-0000-one", "running", &[ROW_A])];
    assert_eq!(w.verdict(), start(ROW_B));
    w.rows.insert(ROW_B.into(), "done".into());
    // Step 1 is planned; step 2 names a row and a discussion that is not settled.
    assert_eq!(w.verdict(), start(ROW_C));
    assert!(w.source().closed(ROW_A));
    assert!(w.source().closed(ROW_B));
    assert!(!w.source().closed(ROW_C));
}

#[test]
fn a_withdrawn_plan_does_not_plan_the_row_it_names() {
    let mut w = World::new();
    w.plans = vec![plan("261201-0000-one", "withdrawn", &[ROW_A])];
    assert_eq!(w.verdict(), start(ROW_A));
}

#[test]
fn a_settled_discussion_in_a_step_starts_its_planner_by_its_directory() {
    let mut w = World::new();
    w.rows.insert(ROW_A.into(), "done".into());
    w.rows.insert(ROW_B.into(), "done".into());
    w.rows.insert(ROW_C.into(), "done".into());
    w.settled = vec![DISCUSSION.into()];
    assert_eq!(w.verdict(), start(DISCUSSION));
    w.plans = vec![plan(
        "261201-0000-one",
        "ready",
        &[&format!("plans/discussions/{DISCUSSION}/DISCUSSION.md")],
    )];
    // Planned through its source; step 3 names no item.
    assert!(matches!(w.verdict(), Standing::Hold { number: 3, .. }));
}

#[test]
fn a_draft_plan_in_a_step_starts_a_planner_that_takes_it_to_ready() {
    let mut w = World::new();
    w.order = "## 2026-12-07 10:40: o\n1. Finish `261201-0000-draft` now.\n";
    w.plans = vec![plan("261201-0000-draft", "draft", &[])];
    assert_eq!(w.verdict(), start("261201-0000-draft"));
    w.plans = vec![plan("261201-0000-draft", "ready", &[])];
    assert_eq!(w.verdict(), Standing::Idle(Idle::Exhausted));
}

#[test]
fn nothing_starts_when_every_step_is_planned_or_the_order_has_no_steps() {
    let mut w = World::new();
    for id in [ROW_A, ROW_B, ROW_C] {
        w.rows.insert(id.into(), "done".into());
    }
    w.settled = vec![];
    // Step 3 names nothing, so the order is not exhausted: it is held.
    assert!(matches!(w.verdict(), Standing::Hold { number: 3, .. }));
    w.order = "## 2026-12-07 10:40: o\n1. Only `p-aaaaaaaaaa`.\n";
    assert_eq!(w.verdict(), Standing::Idle(Idle::Exhausted));
    assert!(w.source().records().unwrap().is_empty());
    w.order = "# Orders\n\nNo dated section.\n";
    assert_eq!(w.verdict(), Standing::Idle(Idle::NoOrder));
}

#[test]
fn only_the_newest_dated_section_counts_whatever_its_place_in_the_file() {
    let mut w = World::new();
    assert_eq!(newest_steps(ORDER).unwrap().0, "2026-12-07 10:40");
    // The older section's row is never read.
    assert_eq!(named_rows(ORDER), [ROW_A, ROW_B, ROW_C]);
    w.order = "## 2026-12-01 09:00: old\n1. Old `p-oooooooooo`.\n\n## 2026-12-08 08:00: new\n1. New `p-aaaaaaaaaa`.\n";
    assert_eq!(w.verdict(), start(ROW_A));
    assert_eq!(newest_steps(w.order).unwrap().1, ["1. New `p-aaaaaaaaaa`."]);
}

#[test]
fn nothing_starts_when_the_lead_load_and_live_planners_reach_the_tighter_cap() {
    let mut w = World::new();
    w.max_leads = 4;
    w.lead_load = 2;
    assert_eq!(w.verdict(), Standing::Idle(Idle::AtCap));
    w.lead_load = 1;
    assert_eq!(w.verdict(), start(ROW_A));
    // A live planner of another item counts against the same cap.
    w.live_planners = vec!["head:planner-demo-other".into()];
    assert_eq!(w.verdict(), Standing::Idle(Idle::AtCap));
    // A cap below two is the tighter one.
    w.live_planners.clear();
    w.lead_load = 0;
    w.max_leads = 1;
    assert_eq!(w.verdict(), start(ROW_A));
    w.lead_load = 1;
    assert_eq!(w.verdict(), Standing::Idle(Idle::AtCap));
    assert!(w.source().records().unwrap().is_empty());
    assert_eq!(Idle::AtCap.reason(), "at-cap");
}

#[test]
fn an_idle_keeper_records_why_once_per_change_and_never_repeats_an_unchanged_reason() {
    let names = vec!["standing-orders".to_string()];
    let mut w = World::new();
    let mut past: Vec<Decision> = vec![];
    // One keeper wake: collect the source's state, record only the edge.
    let mut wake = |w: &World, past: &mut Vec<Decision>| {
        let src = w.source();
        let h = KeeperHarness::new(vec![], None);
        let collected = collect_records(&[("standing-orders", Ok(&src))], &h, 2, 100).unwrap();
        let edge = source_status_decisions(&names, &collected.states, past);
        past.extend(edge.clone());
        edge.into_iter().map(|d| d.reason).collect::<Vec<_>>()
    };
    w.lead_load = 2;
    assert_eq!(wake(&w, &mut past), ["idle:at-cap"]);
    assert!(wake(&w, &mut past).is_empty(), "same reason, no repeat");
    w.order = "# Orders\n\nNo dated section.\n";
    assert_eq!(wake(&w, &mut past), ["idle:no-order"]);
    assert!(wake(&w, &mut past).is_empty());
    // Work resumes, then the same idle reason is a new change and is recorded again.
    w.order = ORDER;
    w.lead_load = 0;
    assert_eq!(wake(&w, &mut past), ["source-active"]);
    w.lead_load = 2;
    assert_eq!(wake(&w, &mut past), ["idle:at-cap"]);
}

#[test]
fn nothing_starts_when_a_planner_for_the_item_is_already_live() {
    let mut w = World::new();
    w.live_planners = vec![format!("head:planner-{}", head_name("demo", ROW_A))];
    w.max_leads = 4;
    assert_eq!(w.verdict(), Standing::Idle(Idle::PlannerLive(ROW_A.into())));
    assert!(w.source().records().unwrap().is_empty());
}

#[test]
fn a_step_that_names_no_planner_input_is_held_for_judgement_and_starts_nothing() {
    let mut w = World::new();
    w.order = "## 2026-12-07 10:40: o\n1. Then one rc release, no row named.\n";
    assert!(matches!(w.verdict(), Standing::Hold { number: 1, .. }));
    let records = w.source().records().unwrap();
    assert_eq!(records.len(), 1);
    assert!(records[0].needs.is_none());
    assert_eq!(records[0].item, "standing-order-2026-12-07-10-40-step-1");
    // A row the backlog does not hold is no planner input either.
    w.order = "## 2026-12-07 10:40: o\n1. Plan `p-eeeeeeeeee`.\n";
    assert!(matches!(w.verdict(), Standing::Hold { number: 1, .. }));
}

#[test]
fn a_planner_started_earlier_in_the_same_keeper_pass_counts_toward_the_cap() {
    let mut w = World::new();
    w.max_leads = 4;
    w.lead_load = 1;
    // The planner the workflow seam starts for another settled discussion earlier in the same pass.
    let earlier_planner = format!("head:planner-{}", head_name("demo", "ds-1111111111-other"));

    // Counting the planner emitted/started earlier in the same pass reaches the cap of 2.
    w.live_planners = vec![earlier_planner.clone()];
    assert_eq!(w.verdict(), Standing::Idle(Idle::AtCap));
    assert!(w.source().records().unwrap().is_empty());

    // Duplicate entries of the same role in live_planners are not double-counted against the cap.
    w.lead_load = 0;
    w.live_planners = vec![earlier_planner.clone(), earlier_planner];
    assert_eq!(w.verdict(), start(ROW_A));
}

struct KeeperHarness {
    source_records: RefCell<Vec<Record>>,
    actor_state: Cell<ActorState>,
    claim_target: RefCell<Option<String>>,
    decisions: RefCell<Vec<Decision>>,
    started: RefCell<Vec<String>>,
    raised: RefCell<Vec<String>>,
}

impl KeeperHarness {
    fn new(records: Vec<Record>, claim_target: Option<String>) -> Self {
        Self {
            source_records: RefCell::new(records),
            actor_state: Cell::new(ActorState::NotLive),
            claim_target: RefCell::new(claim_target),
            decisions: RefCell::new(Vec::new()),
            started: RefCell::new(Vec::new()),
            raised: RefCell::new(Vec::new()),
        }
    }
}

impl Resolver for KeeperHarness {
    fn actor(&self, _: &Record) -> ActorState {
        self.actor_state.get()
    }
    fn answered(&self, _: &str) -> bool {
        false
    }
    fn start_hold(&self, _: &Record) -> Result<Option<String>, String> {
        Ok(None)
    }
}

impl Snapshot for KeeperHarness {
    fn read(&self) -> Result<(Vec<Input>, Caps), String> {
        let records = self.source_records.borrow().clone();
        let src = SingleSource(records);
        let collected = collect_records(&[("standing-orders", Ok(&src))], self, 2, 100)?;
        Ok((collected.inputs, collected.caps))
    }
}

struct SingleSource(Vec<Record>);
impl Source for SingleSource {
    fn records(&self) -> Result<Vec<Record>, fgos_supervision::sources::SourceError> {
        Ok(self.0.clone())
    }
    fn closed(&self, _: &str) -> bool {
        false
    }
}

impl History for KeeperHarness {
    fn read(&self) -> Result<Vec<Decision>, String> {
        Ok(self.decisions.borrow().clone())
    }
    fn record(&self, decision: &Decision) -> Result<(), String> {
        self.decisions.borrow_mut().push(decision.clone());
        Ok(())
    }
}

impl Players for KeeperHarness {
    fn start(&self, _: &Decision, need: &Need) -> Result<(), String> {
        if let Some(text) = self.claim_target.borrow().as_deref() {
            if let PlannerClaim::Refused(code) =
                planner_claim(text, &need.reference, "m1", &ROW_INPUT)
            {
                return Err(code);
            }
        }
        self.started.borrow_mut().push(need.reference.clone());
        Ok(())
    }
    fn wake(&self, _: &Decision, _: &Need) -> Result<(), String> {
        Ok(())
    }
}

impl Raise for KeeperHarness {
    fn raise(&self, decision: &Decision, _: i64) -> Result<(), String> {
        self.raised.borrow_mut().push(decision.reason.clone());
        Ok(())
    }
}

fn run_harness(h: &KeeperHarness, now: i64) -> Result<Vec<Decision>, String> {
    run_keeper(
        &Ports {
            snapshot: h,
            history: h,
            players: h,
            raise: h,
        },
        now,
    )
}

#[test]
fn a_claim_held_by_another_holder_starts_no_planner() {
    let w = World::new();
    let records = w.source().records().unwrap();
    let held = "---\nid: p-aaaaaaaaaa\nstatus: proposed\nhost: m1\nplanner: head:planner-other\n---\n# Done when\n- ok\n";
    let h = KeeperHarness::new(records, Some(held.into()));

    let err = run_harness(&h, 100).unwrap_err();
    assert_eq!(err, "held-claimed:head:planner-other");
    assert!(h.started.borrow().is_empty(), "no planner started");

    // Next tick sees the recorded start attempt hit max_rounds=1 and raises once without starting.
    let second = run_harness(&h, 160).unwrap();
    assert!(h.started.borrow().is_empty());
    assert_eq!(*h.raised.borrow(), ["round-cap"]);
    assert!(second.iter().all(|d| d.action != Action::Start));
}

#[test]
fn a_claim_held_by_another_machine_starts_no_planner() {
    let w = World::new();
    let records = w.source().records().unwrap();
    let held = "---\nid: p-aaaaaaaaaa\nstatus: proposed\nhost: m2\nplanner: head:planner-demo-p-aaaaaaaaaa\n---\n# Done when\n- ok\n";
    let h = KeeperHarness::new(records, Some(held.into()));

    let err = run_harness(&h, 100).unwrap_err();
    assert_eq!(err, "held-other-machine:m2");
    assert!(h.started.borrow().is_empty(), "no planner started");

    let second = run_harness(&h, 160).unwrap();
    assert!(h.started.borrow().is_empty());
    assert_eq!(*h.raised.borrow(), ["round-cap"]);
    assert!(second.iter().all(|d| d.action != Action::Start));
}

#[test]
fn a_restart_tick_after_a_planner_start_starts_no_planner() {
    let mut w = World::new();
    let records = w.source().records().unwrap();
    let h = KeeperHarness::new(records, None);
    run_harness(&h, 100).unwrap();
    assert_eq!(h.started.borrow().len(), 1);
    let persisted_history = h.decisions.borrow().clone();

    // Restart with the planner live in Identity: the source is idle and no second planner starts.
    w.live_planners = vec![format!("head:planner-{}", head_name("demo", ROW_A))];
    assert_eq!(w.verdict(), Standing::Idle(Idle::PlannerLive(ROW_A.into())));
    let restart_live = KeeperHarness::new(w.source().records().unwrap(), None);
    *restart_live.decisions.borrow_mut() = persisted_history.clone();
    run_harness(&restart_live, 200).unwrap();
    assert!(restart_live.started.borrow().is_empty());

    // Restart while registration is pending (Identity Unknown) or after ending: round-cap raises, no second start.
    w.live_planners.clear();
    let restart_pending = KeeperHarness::new(w.source().records().unwrap(), None);
    restart_pending.actor_state.set(ActorState::Unknown);
    *restart_pending.decisions.borrow_mut() = persisted_history.clone();
    let decisions = run_harness(&restart_pending, 200).unwrap();
    assert!(restart_pending.started.borrow().is_empty());
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].reason, "round-cap");
    assert!(decisions.iter().all(|d| d.action != Action::Start));

    // Restart after the planner ended without landing a plan: round-cap raises once, no second start.
    let restart_ended = KeeperHarness::new(w.source().records().unwrap(), None);
    *restart_ended.decisions.borrow_mut() = persisted_history;
    let raised = run_harness(&restart_ended, 300).unwrap();
    assert!(restart_ended.started.borrow().is_empty());
    assert_eq!(*restart_ended.raised.borrow(), ["round-cap"]);
    assert!(raised.iter().all(|d| d.action != Action::Start));
    let next = run_harness(&restart_ended, 360).unwrap();
    assert!(next.is_empty());
}
